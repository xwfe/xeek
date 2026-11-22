//! K092 Windows 实验宿主（不是生产宿主）。
//!
//! 与 NSH 默认 release runner（`nsh-windows-app`）的差别：
//! - 界面字节码在编译期编入 exe，不读 `NSH_APP_DIR`，也不读 exe 旁的 `nsh\` 目录；
//! - 不调用 `nsh_engine::updates::launch`，下载的包不能替换界面；
//! - declared 与 granted 都显式设为仓库里的空 grants；
//! - 窗口排除出截屏与录屏；系统会话、电源、前台变化时主动撤权（见 `watch.rs`）：
//!   先直调 Rust `host_revoke`，再发 `keex.revoke` 让界面锁库。
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod watch;

/// `build.py` 用同一固定 NSH 提交从仓库 TSX 编译出的字节码。
#[cfg(windows)]
static BUNDLE: &[u8] = include_bytes!(env!("KEEX_NSH_BUNDLE"));

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use nsh_core::access::Capabilities;
    use nsh_platform_windows::{AppOptions, AppSource, Bundle, Limits, run_app, set_ui_sets};

    set_ui_sets(vec![
        nsh_base::registry(),
        keex_nsh_slice::__nsh_native_module(),
    ]);

    let grants = serde_json::from_str(include_str!("../../host-grants.json"))
        .map_err(|error| error.to_string())
        .and_then(|json| Capabilities::from_json(&json));
    let grants = match grants {
        Ok(grants) => grants,
        Err(error) => {
            nsh_platform_windows::fatal_error(&format!("host-grants.json: {error}"));
            return std::process::ExitCode::FAILURE;
        }
    };
    // SAFETY: 字节码是本 exe 自身的只读数据，由同一 NSH 提交的 `nsh build` 生成；
    // 运行时不从文件、环境变量或网络取界面代码。
    let mut bundle = unsafe { Bundle::bytecode(BUNDLE.to_vec()) };
    bundle.policy.declared = Some(grants.clone());
    bundle.policy.granted = Some(grants);
    bundle.app_id = Some(APP_ID.into());

    let mut options = AppOptions::default();
    options.app_id = APP_ID.into();
    options.title = "keex 实验宿主".into();
    options.limits = Limits::standalone();
    let host = options.host.clone();
    watch::start(move || {
        // 先在本线程直接让 Rust 侧票据失效，再通知界面锁库并清显示；后者要等 JS 执行。
        keex_nsh_slice::host_revoke();
        if !cfg!(feature = "native-only") {
            let _ = host.send("keex.revoke", serde_json::Value::Null);
        }
    });
    run_app(AppSource::Bundle(bundle), options)
}

#[cfg(windows)]
const APP_ID: &str = "dev.keex.nshcandidate.host";

#[cfg(not(windows))]
fn main() {}
