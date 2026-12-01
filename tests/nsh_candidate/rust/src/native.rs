use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use keex_wasm_core::core::Vault;
use nsh_core::prelude::*;

use crate::controls::{ClipboardPolicy, DeliveryGate};
use crate::{fixture, PageResult, Summary, Ticket, BUDGET, LIMIT, NEXT_BINDING, SENTINEL};

// 宿主撤权代数。测试里按线程隔离，避免并行用例互相撤权。
#[cfg(not(test))]
static HOST_REVOCATION: std::sync::LazyLock<Arc<AtomicU32>> =
    std::sync::LazyLock::new(|| Arc::new(AtomicU32::new(0)));
#[cfg(test)]
thread_local!(static HOST_REVOCATION: Arc<AtomicU32> = Arc::new(AtomicU32::new(0)));

fn host_generation() -> Arc<AtomicU32> {
    #[cfg(not(test))]
    return HOST_REVOCATION.clone();
    #[cfg(test)]
    HOST_REVOCATION.with(Arc::clone)
}

fn host_revocation() -> u32 {
    host_generation().load(Ordering::SeqCst)
}

/// 宿主原生线程直接撤权（K092 Windows 最小实验）：不经 JS，此前发出的票据全部失效。
/// 只让后续校验失败；已解密的库要等下一次操作或 `lock` 才丢弃，界面状态也不会自己更新。
pub fn host_revoke() {
    host_generation().fetch_add(1, Ordering::SeqCst);
}

#[derive(Clone)]
struct OutputPermit {
    generation: Arc<AtomicU32>,
    epoch: u32,
    host: Arc<AtomicU32>,
    revocation: u32,
}

struct PendingCopy {
    path: PathBuf,
    created: bool,
    directories: Vec<PathBuf>,
    receipt: Option<(PathBuf, Option<Vec<u8>>, Vec<u8>)>,
}

// 发布、恢复与副本清理共用锁，避免检查后的引用被另一次回滚删除。
static RECEIPT_IO: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn atomic_receipt(path: &Path, bytes: &[u8], check: impl Fn() -> Result<(), String>) -> Result<(), String> {
    use std::io::Write;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| "CLOCK")?.as_nanos();
    let temporary = path.with_extension(format!("{}-{stamp}.tmp", std::process::id()));
    check()?;
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temporary)
        .map_err(|_| "SAVE_IO".to_owned())?;
    let result = (|| {
        check()?;
        file.write_all(bytes).map_err(|_| "SAVE_IO".to_owned())?;
        check()?;
        file.sync_all().map_err(|_| "SAVE_IO".to_owned())?;
        drop(file);
        check()?;
        fs::rename(&temporary, path).map_err(|_| "SAVE_IO".to_owned())
    })();
    if result.is_err() && fs::remove_file(&temporary).is_err() {
        eprintln!("save-copy receipt temporary cleanup failed: SAVE_IO");
    }
    result
}

impl PendingCopy {
    fn cleanup(&mut self) -> Result<(), String> {
        if self.receipt.is_none() && !self.created && self.directories.is_empty() {
            return Ok(());
        }
        let _guard = RECEIPT_IO.lock().map_err(|_| "SAVE_IO".to_owned())?;
        let mut failed = false;
        if let Some((path, previous, installed)) = self.receipt.take() {
            let result = (|| {
                let current = match fs::read(&path) {
                    Ok(bytes) => Some(bytes),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                    Err(_) => return Err("SAVE_IO".into()),
                };
                if current.as_deref() != Some(installed.as_slice()) {
                    return Ok(());
                }
                let missing_copy = previous.as_ref()
                    .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(bytes).ok())
                    .and_then(|value| value.get("copy").and_then(|copy| copy.as_str())
                        .map(|name| path.with_file_name(name)))
                    .is_some_and(|copy| !copy.is_file());
                match previous {
                    Some(bytes) if !missing_copy => atomic_receipt(&path, &bytes, || Ok(())),
                    _ => fs::remove_file(path).or_else(|error| {
                        if error.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(error) }
                    }).map_err(|_| "SAVE_IO".into()),
                }
            })();
            failed |= result.is_err();
        }
        if self.created {
            if let Err(error) = fs::remove_file(&self.path) {
                failed |= error.kind() != std::io::ErrorKind::NotFound;
            }
            self.created = false;
        }
        for directory in self.directories.drain(..).rev() {
            if let Err(error) = fs::remove_dir(directory) {
                failed |= error.kind() != std::io::ErrorKind::NotFound;
            }
        }
        if failed { Err("SAVE_IO".into()) } else { Ok(()) }
    }

    fn discard(mut self) -> Result<(), String> {
        self.cleanup()
    }

    fn rollback(&mut self, error: String) -> String {
        if self.cleanup().is_err() {
            eprintln!("save-copy rollback failed: SAVE_IO");
        }
        error
    }

    fn commit(&mut self, permit: &OutputPermit, receipt_path: &Path, receipt: &[u8]) -> Result<(), String> {
        let result = (|| {
            let _guard = RECEIPT_IO.lock().map_err(|_| "SAVE_IO".to_owned())?;
            let previous = match fs::read(receipt_path) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(_) => return Err("SAVE_IO".into()),
            };
            atomic_receipt(receipt_path, receipt, || permit.run(|| Ok(())))?;
            self.receipt = Some((receipt_path.to_owned(), previous, receipt.to_vec()));
            permit.run(|| Ok(()))
        })();
        if let Err(error) = result {
            return Err(self.rollback(error));
        }
        Ok(())
    }

    fn finish(&mut self, permit: &OutputPermit) -> Result<(), String> {
        permit.run(|| Ok(()))?;
        self.receipt = None;
        self.created = false;
        self.directories.clear();
        Ok(())
    }
}

impl Drop for PendingCopy {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

impl OutputPermit {
    fn write_copy(
        &self,
        copy: &Path,
        bytes: &[u8],
        prepare: impl FnOnce() -> std::io::Result<()>,
    ) -> Result<PendingCopy, String> {
        use std::io::Write;
        let mut pending = PendingCopy { path: copy.to_owned(), created: false, directories: Vec::new(), receipt: None };
        let result = (|| {
            let mut missing = Vec::new();
            let mut directory = copy.parent().ok_or("SAVE_IO")?;
            while !directory.is_dir() {
                missing.push(directory.to_owned());
                directory = directory.parent().ok_or("SAVE_IO")?;
            }
            for directory in missing.into_iter().rev() {
                self.run(|| match fs::create_dir(&directory) {
                    Ok(()) => { pending.directories.push(directory); Ok(()) }
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && directory.is_dir() => Ok(()),
                    Err(_) => Err("SAVE_IO".into()),
                })?;
            }
            self.run(|| prepare().map_err(|_| "SAVE_IO".into()))?;
            let mut file = self.run(|| fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(copy)
                .map_err(|_| "SAVE_IO".into()))?;
            pending.created = true;
            self.run(|| file.write_all(bytes).map_err(|_| "SAVE_IO".into()))?;
            self.run(|| Ok(()))
        })();
        if let Err(error) = result {
            return Err(pending.rollback(error));
        }
        Ok(pending)
    }

    fn run<T>(&self, write: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        if self.generation.load(Ordering::SeqCst) != self.epoch
            || self.host.load(Ordering::SeqCst) != self.revocation
        {
            return Err("STALE_SESSION".into());
        }
        write()
    }
}

#[class]
/// 仅连接固定 L0 样本的合成会话。
pub struct VaultSession {
    binding: u32,
    epoch: u32,
    vault: Option<Vault>,
    edited: Option<String>,
    generation: Arc<AtomicU32>,
    host_revocation: u32,
    sample: String,
    clipboard: ClipboardPolicy,
    barrier: Option<(String, Arc<DeliveryGate>)>,
    active: bool,
}

impl VaultSession {
    fn check(&self, ticket: &Ticket) -> Result<(), String> {
        if self.binding != ticket.binding
            || self.epoch != ticket.epoch
            || self.host_revocation != host_revocation()
        {
            return Err("STALE_SESSION".into());
        }
        if !self.active {
            return Err("SESSION_INACTIVE".into());
        }
        Ok(())
    }

    fn ticket(&self) -> Ticket {
        Ticket {
            binding: self.binding,
            epoch: self.epoch,
        }
    }

    fn accept(&mut self, ticket: &Ticket, vault: Vault) -> Result<Ticket, String> {
        self.check(ticket)?;
        self.vault = Some(vault);
        Ok(self.ticket())
    }

    fn take(&mut self, ticket: &Ticket) -> Result<Vault, String> {
        self.check(ticket)?;
        self.vault.take().ok_or_else(|| "LOCKED_OR_BUSY".into())
    }

    /// 桌面、headless 和 iOS 模拟器写到实验 crate 的 target/outputs；Android 设备上没有构建目录，
    /// 写到 NSH 给应用的私有数据目录。iOS 真机同样没有构建目录，尚未验证，暂不改。
    fn output_dir() -> Result<PathBuf, String> {
        if cfg!(target_os = "android") {
            return data_dir()
                .map(|dir| dir.join("outputs"))
                .ok_or_else(|| "SAVE_IO".into());
        }
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/outputs"))
    }

    fn gate(&self, operation: &str) -> Option<Arc<DeliveryGate>> {
        self.barrier
            .as_ref()
            .filter(|(name, _)| name == operation)
            .map(|(_, gate)| gate.clone())
    }
}

#[class]
impl VaultSession {
    /// 创建已锁定的独立绑定。
    pub fn new() -> Self {
        Self {
            binding: NEXT_BINDING.fetch_add(1, Ordering::Relaxed),
            epoch: 0,
            vault: None,
            edited: None,
            generation: Arc::new(AtomicU32::new(0)),
            host_revocation: host_revocation(),
            sample: "baseline".into(),
            clipboard: ClipboardPolicy::default(),
            barrier: None,
            active: true,
        }
    }

    /// 撤销当前授权与全部旧 epoch。
    pub fn lock(&mut self) {
        self.epoch = self
            .epoch
            .checked_add(1)
            .expect("synthetic epoch exhausted");
        self.generation.store(self.epoch, Ordering::SeqCst);
        self.host_revocation = host_revocation();
        self.vault = None;
        self.edited = None;
        self.clipboard.clear_owned();
    }

    /// 同步登记解锁请求，使尚未调度的任务也可被取消。
    pub fn begin_unlock(&mut self) -> Ticket {
        self.lock();
        self.ticket()
    }

    /// 原生后台任务通过请求的 Result 交付失败，没有独立 Worker 事件。
    pub fn on_failure(&mut self, #[args(code)] _listener: Callback<String>) {}

    pub fn set_active(&mut self, active: bool) {
        if !active && self.active {
            self.lock();
        }
        self.active = active;
    }

    /// 只允许三份编译时固定的公开合成样本，切换即撤销旧授权。
    pub fn select_sample(&mut self, sample: String) -> Result<(), String> {
        fixture(&sample)?;
        self.lock();
        self.sample = sample;
        Ok(())
    }

    /// 在后台解锁；交付前再次验证请求 epoch。
    pub async fn unlock(
        this: Instance<Self>,
        ticket: Ticket,
        password: String,
    ) -> Result<Ticket, String> {
        this.with(|s| s.check(&ticket))?;
        let data = this.with(|s| fixture(&s.sample))?;
        let gate = this.with(|s| s.gate("unlock"));
        let opened = blocking(move || {
            let opened = Vault::open(data, &password, None, BUDGET);
            if let Some(gate) = gate {
                gate.pause();
            }
            opened
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with_mut(|s| {
            s.check(&ticket)?;
            let vault = opened.map_err(|_| "UNLOCK_FAILED")?;
            s.accept(&ticket, vault)
        })
    }

    /// 只返回最多 50 条 ID 和标题，标题搜索不触及秘密字段。
    pub async fn page(
        this: Instance<Self>,
        ticket: Ticket,
        query: String,
        offset: u32,
        limit: u32,
    ) -> Result<PageResult, String> {
        if limit == 0 || limit > LIMIT || query.len() > 256 {
            return Err("INVALID_PAGE".into());
        }
        let vault = this.with_mut(|s| s.take(&ticket))?;
        let gate = this.with(|s| s.gate("page"));
        let (vault, rows) = blocking(move || {
            let started = Instant::now();
            let rows = vault
                .page(&query, offset as usize, limit as usize)
                .into_iter()
                .map(|row| Summary {
                    id: row.id,
                    title: row.title,
                })
                .collect::<Vec<_>>();
            let result = PageResult {
                rows,
                core_ms: started.elapsed().as_secs_f64() * 1000.0,
            };
            if let Some(gate) = gate {
                gate.pause();
            }
            (vault, result)
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with_mut(|s| {
            s.accept(&ticket, vault)?;
            Ok(rows)
        })
    }

    /// 按需读取一个字段；不返回整条或整库。
    pub async fn read_field(
        this: Instance<Self>,
        ticket: Ticket,
        entry: String,
        field: String,
    ) -> Result<String, String> {
        let vault = this.with_mut(|s| s.take(&ticket))?;
        let gate = this.with(|s| s.gate("read"));
        let (vault, value) = blocking(move || {
            let value = vault
                .field(&entry, &field)
                .map_err(|_| "FIELD_NOT_FOUND".to_owned());
            if let Some(gate) = gate {
                gate.pause();
            }
            (vault, value)
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with_mut(|s| {
            s.accept(&ticket, vault)?;
            value
        })
    }

    /// 沿用核心的 tracked UserName 编辑语义。
    pub async fn set_username(
        this: Instance<Self>,
        ticket: Ticket,
        entry: String,
        value: String,
    ) -> Result<(), String> {
        if value.len() > 1024 {
            return Err("INVALID_FIELD".into());
        }
        let vault = this.with_mut(|s| s.take(&ticket))?;
        let (vault, result) = blocking({
            let entry = entry.clone();
            move || {
                let mut vault = vault;
                let result = vault
                    .set_username(&entry, &value)
                    .map_err(|_| "FIELD_NOT_FOUND".to_owned());
                (vault, result)
            }
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with_mut(|s| {
            s.accept(&ticket, vault)?;
            result?;
            s.edited = Some(entry);
            Ok(())
        })
    }

    /// 只在固定实验输出目录新建副本，拒绝覆盖。
    pub async fn save_copy(
        this: Instance<Self>,
        ticket: Ticket,
        password: String,
    ) -> Result<String, String> {
        let edited = this.with(|s| s.edited.clone()).ok_or("NO_EDIT")?;
        let sample = this.with(|s| s.sample.clone());
        let dir = Self::output_dir()?;
        let vault = this.with_mut(|s| s.take(&ticket))?;
        let gate = this.with(|s| s.gate("save"));
        let (vault, bytes) = blocking(move || {
            let bytes = vault
                .save(&password, None)
                .map_err(|_| "SAVE_FAILED".to_owned());
            if let Some(gate) = gate {
                gate.pause();
            }
            (vault, bytes)
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with(|s| s.check(&ticket))?;
        let bytes = match bytes {
            Ok(bytes) => bytes,
            Err(error) => {
                this.with_mut(|s| s.accept(&ticket, vault))?;
                return Err(error);
            }
        };
        let permit = this.with(|s| OutputPermit {
            generation: s.generation.clone(),
            epoch: ticket.epoch,
            host: host_generation(),
            revocation: s.host_revocation,
        });
        let output_ticket = ticket.clone();
        let writer = permit.clone();
        let receipt_path = dir.join(format!("receipt-{sample}.json"));
        let prepared = blocking(move || {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| "CLOCK")?
                .as_nanos();
            let name = format!("copy-{}-{stamp}.kdbx", output_ticket.binding);
            let receipt = serde_json::json!({"copy": name, "entry": edited, "sample": sample});
            let pending = writer.write_copy(
                &dir.join(&name),
                &bytes,
                || Ok(()),
            )?;
            Ok::<_, String>((name, receipt.to_string(), pending))
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        let accepted = this.with_mut(|s| s.accept(&ticket, vault));
        let (name, receipt, pending) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                accepted?;
                return Err(error);
            }
        };
        if let Err(error) = accepted {
            let error = blocking(move || { let mut pending = pending; pending.rollback(error) })
                .await.map_err(|_| "WORKER_FAILED")?;
            return Err(error);
        }
        let writer = permit.clone();
        let mut pending = blocking(move || {
            let mut pending = pending;
            pending.commit(&writer, &receipt_path, receipt.as_bytes())?;
            Ok::<_, String>(pending)
        })
            .await
            .map_err(|_| "WORKER_FAILED")??;
        let delivered = this.with(|s| s.check(&ticket)).and_then(|_| pending.finish(&permit));
        if let Err(error) = delivered {
            let error = blocking(move || pending.rollback(error)).await.map_err(|_| "WORKER_FAILED")?;
            return Err(error);
        }
        Ok(name)
    }

    /// 仅实验：后台交付屏障不阻塞 UI 线程。
    pub fn arm_barrier(&mut self, operation: String) -> Result<(), String> {
        if !["unlock", "read", "page", "save", "copy"].contains(&operation.as_str()) {
            return Err("INVALID_BARRIER".into());
        }
        if self
            .barrier
            .as_ref()
            .is_some_and(|(_, gate)| !gate.released())
        {
            return Err("BARRIER_BUSY".into());
        }
        self.barrier = Some((operation, Arc::new(DeliveryGate::default())));
        Ok(())
    }

    pub async fn wait_barrier(this: Instance<Self>) -> Result<(), String> {
        let gate = this
            .with(|s| s.barrier.as_ref().map(|(_, gate)| gate.clone()))
            .ok_or("NO_BARRIER")?;
        blocking(move || gate.wait_entered())
            .await
            .map_err(|_| "WORKER_FAILED")?
    }

    pub fn release_barrier(&mut self) {
        if let Some((_, gate)) = &self.barrier {
            gate.release();
        }
    }

    /// 只把字段从核心交给私有 MemoryClipboard，不经过 JS。
    pub async fn copy_secret(
        this: Instance<Self>,
        ticket: Ticket,
        entry: String,
    ) -> Result<u32, String> {
        let vault = this.with_mut(|s| s.take(&ticket))?;
        let gate = this.with(|s| s.gate("copy"));
        let (vault, text) = blocking(move || {
            let text = vault
                .field(&entry, "Password")
                .map_err(|_| "FIELD_NOT_FOUND".to_owned());
            if let Some(gate) = gate {
                gate.pause();
            }
            (vault, text)
        })
        .await
        .map_err(|_| "WORKER_FAILED")?;
        this.with_mut(|s| {
            s.accept(&ticket, vault)?;
            Ok(s.clipboard.copy(text?))
        })
    }

    pub fn clipboard_status(&self) -> String {
        self.clipboard.status()
    }
    pub fn clipboard_external_copy(&mut self, same: bool) {
        self.clipboard.external_copy(same);
    }
    pub fn advance_clipboard_clock(&mut self, milliseconds: u32) -> Result<(), String> {
        self.clipboard.advance(milliseconds)
    }
    pub fn expire_clipboard_version(&mut self, version: u32) {
        self.clipboard.expire(version);
    }

    /// 故意让核心处理无效秘密标识，但仅交付固定错误码。
    pub fn sensitive_error(&self, ticket: Ticket) -> Result<(), String> {
        self.check(&ticket)?;
        let vault = self.vault.as_ref().ok_or("LOCKED_OR_BUSY")?;
        vault
            .field(SENTINEL, SENTINEL)
            .map(|_| ())
            .map_err(|_| "FIELD_NOT_FOUND".into())
    }

    pub fn copy_sentinel(&mut self, ticket: Ticket) -> Result<u32, String> {
        self.check(&ticket)?;
        self.vault.as_ref().ok_or("LOCKED_OR_BUSY")?;
        Ok(self.clipboard.copy(SENTINEL.into()))
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
