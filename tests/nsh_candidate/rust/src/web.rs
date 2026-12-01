//! Web 端的 `VaultSession`：密码库只在 K070 的 Worker（`kdbx-worker.js`）里打开，
//! 这里保留票据和 epoch，把最小请求转给 Worker；锁库就是终止整个 Worker。
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    sync::atomic::Ordering,
};

use futures_channel::oneshot;
use futures_util::future::{select, Either};
use gloo_timers::future::TimeoutFuture;
use js_sys::{Array, Object, Reflect, Uint8Array};
use nsh_core::prelude::*;
use wasm_bindgen::{closure::Closure, JsCast, JsValue as Js};
use web_sys::{Blob, HtmlAnchorElement, MessageEvent, Url, Worker, WorkerOptions, WorkerType};

use crate::controls::ClipboardPolicy;
use crate::{fixture, PageResult, Summary, Ticket, BUDGET, LIMIT, NEXT_BINDING, SENTINEL};

const UNSUPPORTED: &str = "UNSUPPORTED_WEB";

enum Failure {
    /// Worker 正常运行，核心拒绝了这次请求。
    Refused,
    /// Worker 没起来、崩溃或已被终止，实例不能再用。
    Gone,
    Timeout,
}

struct Answer {
    value: Js,
    ms: f64,
}

type Reply = Result<Answer, Failure>;
type Waiting = Rc<RefCell<HashMap<u32, oneshot::Sender<Reply>>>>;

/// Worker 就绪消息不带 id，用 0 等它。
const READY: u32 = 0;

struct Link {
    worker: Worker,
    waiting: Waiting,
    next: Cell<u32>,
    closed: Rc<Cell<bool>>,
    ready: RefCell<Option<oneshot::Receiver<Reply>>>,
    _message: Closure<dyn FnMut(MessageEvent)>,
    _error: Closure<dyn FnMut(web_sys::Event)>,
}

fn get(object: &Js, key: &str) -> Js {
    Reflect::get(object, &key.into()).unwrap_or(Js::UNDEFINED)
}

fn set(object: &Object, key: &str, value: impl Into<Js>) {
    Reflect::set(object, &key.into(), &value.into()).expect("plain object");
}

impl Link {
    fn spawn(failure: Option<Callback<String>>) -> Result<Self, String> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker =
            Worker::new_with_options("./kdbx-worker.js", &options).map_err(|_| "WORKER_FAILED")?;
        let waiting = Waiting::default();
        let (ready, receiver) = oneshot::channel();
        waiting.borrow_mut().insert(READY, ready);

        let message = Closure::<dyn FnMut(MessageEvent)>::new({
            let waiting = waiting.clone();
            move |event: MessageEvent| {
                let data = event.data();
                let id = get(&data, "id").as_f64().map_or(READY, |id| id as u32);
                let Some(sender) = waiting.borrow_mut().remove(&id) else {
                    return;
                };
                let reply = if id == READY || get(&data, "ok").is_truthy() {
                    Ok(Answer {
                        value: get(&data, "value"),
                        ms: get(&data, "ms").as_f64().unwrap_or(0.0),
                    })
                } else if get(&data, "trapped").is_truthy() {
                    Err(Failure::Gone)
                } else {
                    Err(Failure::Refused)
                };
                let _ = sender.send(reply);
            }
        });
        let closed = Rc::new(Cell::new(false));
        let error = Closure::<dyn FnMut(web_sys::Event)>::new({
            let waiting = waiting.clone();
            let closed = closed.clone();
            let worker = worker.clone();
            move |event: web_sys::Event| {
                event.prevent_default();
                if closed.replace(true) {
                    return;
                }
                worker.terminate();
                for (_, sender) in waiting.borrow_mut().drain() {
                    let _ = sender.send(Err(Failure::Gone));
                }
                if let Some(callback) = &failure {
                    callback.post("WORKER_FAILED".to_owned());
                }
            }
        });
        worker.set_onmessage(Some(message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(error.as_ref().unchecked_ref()));
        if worker
            .add_event_listener_with_callback("messageerror", error.as_ref().unchecked_ref())
            .is_err()
        {
            worker.terminate();
            worker.set_onmessage(None);
            worker.set_onerror(None);
            return Err("WORKER_FAILED".into());
        }
        Ok(Self {
            worker,
            waiting,
            next: Cell::new(READY + 1),
            closed,
            ready: RefCell::new(Some(receiver)),
            _message: message,
            _error: error,
        })
    }

    async fn ready(&self) -> Result<(), Failure> {
        let receiver = self.ready.borrow_mut().take().ok_or(Failure::Gone)?;
        self.receive(READY, receiver, 10_000).await.map(|_| ())
    }

    async fn receive(&self, id: u32, receiver: oneshot::Receiver<Reply>, timeout_ms: u32) -> Reply {
        match select(receiver, TimeoutFuture::new(timeout_ms)).await {
            Either::Left((reply, _)) => reply.unwrap_or(Err(Failure::Gone)),
            Either::Right((_, _)) => {
                self.waiting.borrow_mut().remove(&id);
                self.close();
                Err(Failure::Timeout)
            }
        }
    }

    async fn call(&self, op: &str, args: Object, transfer: &Array) -> Reply {
        if self.closed.get() {
            return Err(Failure::Gone);
        }
        let id = self.next.get();
        let Some(next) = id.checked_add(1) else {
            self.close();
            return Err(Failure::Gone);
        };
        self.next.set(next);
        let (sender, receiver) = oneshot::channel();
        self.waiting.borrow_mut().insert(id, sender);
        let message = Object::new();
        set(&message, "id", id);
        set(&message, "op", op);
        set(&message, "args", args);
        if self
            .worker
            .post_message_with_transfer(&message, transfer)
            .is_err()
        {
            self.waiting.borrow_mut().remove(&id);
            return Err(Failure::Gone);
        }
        // 发送端被丢弃说明 Worker 已被终止。
        self.receive(id, receiver, if op == "open" { 60_000 } else { 10_000 }).await
    }

    /// 终止 Worker：在途 KDF 和已解密的库随它的内存一起丢弃，等待中的请求全部落空。
    fn close(&self) {
        self.closed.set(true);
        self.worker.terminate();
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        let _ = self.worker.remove_event_listener_with_callback(
            "messageerror", self._error.as_ref().unchecked_ref(),
        );
        self.waiting.borrow_mut().clear();
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.worker.terminate();
    }
}

#[class]
/// 仅连接固定 L0 样本的合成会话。
pub struct VaultSession {
    failure: Option<Callback<String>>,
    binding: u32,
    epoch: u32,
    link: Option<Rc<Link>>,
    open: bool,
    edited: Option<String>,
    sample: String,
    clipboard: ClipboardPolicy,
    active: bool,
    download: Option<String>,
}

impl VaultSession {
    fn check(&self, ticket: &Ticket) -> Result<(), String> {
        if self.binding != ticket.binding || self.epoch != ticket.epoch {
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

    /// 向已解锁的 Worker 发一次请求；回复到达后再核对一次票据，在途结果不越过锁库。
    async fn request(
        this: &Instance<Self>,
        ticket: &Ticket,
        op: &str,
        args: Object,
        refused: &str,
    ) -> Result<Answer, String> {
        let link = this.with(|s| {
            s.check(ticket)?;
            s.link
                .clone()
                .filter(|_| s.open)
                .ok_or_else(|| "LOCKED_OR_BUSY".to_owned())
        })?;
        let reply = link.call(op, args, &Array::new()).await;
        this.with_mut(|s| {
            s.check(ticket)?;
            reply.map_err(|failure| match failure {
                Failure::Refused => refused.to_owned(),
                Failure::Gone => {
                    s.lock();
                    "WORKER_FAILED".to_owned()
                }
                Failure::Timeout => {
                    s.lock();
                    "WORKER_TIMEOUT".to_owned()
                }
            })
        })
    }

    /// 交给浏览器下载；地址留到锁库或下一次保存再撤销，立即撤销可能让下载落空。
    fn offer(&mut self, name: &str, bytes: &Js) -> Result<(), Js> {
        let blob = Blob::new_with_buffer_source_sequence(&Array::of1(bytes))?;
        let url = Url::create_object_url_with_blob(&blob)?;
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or(Js::NULL)?;
        let anchor: HtmlAnchorElement = document.create_element("a")?.unchecked_into();
        anchor.set_href(&url);
        anchor.set_download(name);
        anchor.click();
        self.revoke();
        self.download = Some(url);
        Ok(())
    }

    fn revoke(&mut self) {
        if let Some(url) = self.download.take() {
            let _ = Url::revoke_object_url(&url);
        }
    }
}

#[class]
impl VaultSession {
    /// 创建已锁定的独立绑定。
    pub fn new() -> Self {
        Self {
            failure: None,
            binding: NEXT_BINDING.fetch_add(1, Ordering::Relaxed),
            epoch: 0,
            link: None,
            open: false,
            edited: None,
            sample: "baseline".into(),
            clipboard: ClipboardPolicy::default(),
            active: true,
            download: None,
        }
    }

    /// 撤销当前授权与全部旧 epoch，并终止 Worker。
    pub fn lock(&mut self) {
        self.epoch = self
            .epoch
            .checked_add(1)
            .expect("synthetic epoch exhausted");
        if let Some(link) = self.link.take() {
            link.close();
        }
        self.open = false;
        self.edited = None;
        self.clipboard.clear_owned();
        self.revoke();
    }

    /// 同步登记解锁请求，使尚未调度的任务也可被取消。
    pub fn begin_unlock(&mut self) -> Ticket {
        self.lock();
        self.ticket()
    }

    /// 无在途请求时也向 UI 交付 Worker 失效状态。
    pub fn on_failure(&mut self, #[args(code)] listener: Callback<String>) {
        self.failure = Some(listener);
    }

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

    /// 每次解锁新起一个 Worker；锁库会终止它，在途 KDF 随之中断。
    pub async fn unlock(
        this: Instance<Self>,
        ticket: Ticket,
        password: String,
    ) -> Result<Ticket, String> {
        let link = this.with_mut(|s| {
            s.check(&ticket)?;
            if s.link.is_some() {
                return Err("LOCKED_OR_BUSY".to_owned());
            }
            let link = Rc::new(Link::spawn(s.failure.clone())?);
            s.link = Some(link.clone());
            Ok(link)
        })?;
        let data = this.with(|s| fixture(&s.sample))?;
        let opened = match link.ready().await {
            Ok(()) => {
                let bytes = Uint8Array::from(data).buffer();
                let args = Object::new();
                set(&args, "bytes", &bytes);
                set(&args, "password", password);
                set(&args, "memoryBudget", BUDGET as f64);
                link.call("open", args, &Array::of1(&bytes)).await
            }
            Err(failure) => Err(failure),
        };
        this.with_mut(|s| {
            s.check(&ticket)?;
            match opened {
                Ok(_) => {
                    s.open = true;
                    Ok(s.ticket())
                }
                Err(failure) => {
                    s.lock();
                    Err(match failure {
                        Failure::Refused => "UNLOCK_FAILED".to_owned(),
                        Failure::Gone => "WORKER_FAILED".to_owned(),
                        Failure::Timeout => "WORKER_TIMEOUT".to_owned(),
                    })
                }
            }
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
        let args = Object::new();
        set(&args, "query", query);
        set(&args, "offset", offset);
        set(&args, "limit", limit);
        let answer = Self::request(&this, &ticket, "page", args, "WORKER_FAILED").await?;
        let rows = Array::from(&answer.value)
            .iter()
            .map(|row| {
                Some(Summary {
                    id: get(&row, "id").as_string()?,
                    title: get(&row, "title").as_string()?,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or("WORKER_FAILED")?;
        Ok(PageResult {
            rows,
            core_ms: answer.ms,
        })
    }

    /// 按需读取一个字段；不返回整条或整库。
    pub async fn read_field(
        this: Instance<Self>,
        ticket: Ticket,
        entry: String,
        field: String,
    ) -> Result<String, String> {
        let args = Object::new();
        set(&args, "entry", entry);
        set(&args, "field", field);
        let answer = Self::request(&this, &ticket, "field", args, "FIELD_NOT_FOUND").await?;
        answer.value.as_string().ok_or("WORKER_FAILED".into())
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
        let args = Object::new();
        set(&args, "entry", entry.as_str());
        set(&args, "username", value);
        Self::request(&this, &ticket, "setUsername", args, "FIELD_NOT_FOUND").await?;
        this.with_mut(|s| s.edited = Some(entry));
        Ok(())
    }

    /// 浏览器没有固定输出目录：加密后的副本交给浏览器下载，不覆盖已有文件。
    pub async fn save_copy(
        this: Instance<Self>,
        ticket: Ticket,
        password: String,
    ) -> Result<String, String> {
        this.with(|s| s.edited.clone()).ok_or("NO_EDIT")?;
        let args = Object::new();
        set(&args, "password", password);
        let answer = Self::request(&this, &ticket, "save", args, "SAVE_FAILED").await?;
        let name = format!("copy-{}-{}.kdbx", ticket.binding, js_sys::Date::now() as u64);
        this.with_mut(|s| s.offer(&name, &answer.value))
            .map_err(|_| "SAVE_IO")?;
        Ok(name)
    }

    /// 线程屏障实验只在原生端有意义，Web 端未覆盖。
    pub fn arm_barrier(&mut self, _operation: String) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }

    pub async fn wait_barrier(_this: Instance<Self>) -> Result<(), String> {
        Err(UNSUPPORTED.into())
    }

    pub fn release_barrier(&mut self) {}

    /// 只把字段从 Worker 交给私有 MemoryClipboard，不经过应用 JS。
    pub async fn copy_secret(
        this: Instance<Self>,
        ticket: Ticket,
        entry: String,
    ) -> Result<u32, String> {
        let args = Object::new();
        set(&args, "entry", entry);
        set(&args, "field", "Password");
        let answer = Self::request(&this, &ticket, "field", args, "FIELD_NOT_FOUND").await?;
        let text = answer.value.as_string().ok_or("WORKER_FAILED")?;
        Ok(this.with_mut(|s| s.clipboard.copy(text)))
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

    /// 原生端同步问核心；Web 端核心在 Worker 里，同步接口问不到，未覆盖。
    pub fn sensitive_error(&self, ticket: Ticket) -> Result<(), String> {
        self.check(&ticket)?;
        Err(UNSUPPORTED.into())
    }

    pub fn copy_sentinel(&mut self, ticket: Ticket) -> Result<u32, String> {
        self.check(&ticket)?;
        if !self.open {
            return Err("LOCKED_OR_BUSY".into());
        }
        Ok(self.clipboard.copy(SENTINEL.into()))
    }
}
