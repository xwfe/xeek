//! 宿主自己的系统事件监视线程，独立于 NSH 的 `lifecycle()`。
//!
//! 收到会话锁定或断开、挂起或恢复、前台切到别的进程、本进程窗口最小化时调用 `revoke`；
//! 并让本进程的顶层窗口排除出截屏与录屏。`revoke` 由 `main.rs` 给出：直调 Rust 让票据失效，
//! 再经 `keex.revoke` 事件通知界面 JS 锁库；后一步在 JS 不执行时不会生效。实验补位，不是生产撤权路径。

use std::sync::{Mutex, OnceLock};

use nsh_platform_windows::windows::{
    Win32::{
        Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM},
        System::{
            Power::RegisterSuspendResumeNotification,
            RemoteDesktop::{NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification},
            Threading::GetCurrentProcessId,
        },
        UI::{
            Accessibility::{HWINEVENTHOOK, SetWinEventHook},
            WindowsAndMessaging::{
                CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DispatchMessageW,
                EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZESTART, EnumWindows, GetMessageW, GetWindowDisplayAffinity,
                GetWindowThreadProcessId, HWND_MESSAGE, MSG, PBT_APMRESUMEAUTOMATIC,
                PBT_APMRESUMESUSPEND, PBT_APMSUSPEND, RegisterClassW, SetTimer,
                SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WINDOW_EX_STYLE, WINDOW_STYLE,
                WINEVENT_OUTOFCONTEXT, WM_POWERBROADCAST, WM_TIMER, WM_WTSSESSION_CHANGE,
                WNDCLASSW, WTS_CONSOLE_CONNECT, WTS_CONSOLE_DISCONNECT, WTS_REMOTE_CONNECT,
                WTS_REMOTE_DISCONNECT, WTS_SESSION_LOCK, WTS_SESSION_UNLOCK,
            },
        },
    },
    core::{BOOL, w},
};

static REVOKE: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();
static FAILED: Mutex<Vec<isize>> = Mutex::new(Vec::new());
#[cfg(feature = "trace")]
const TEST_REVOKE: u32 = 0x8001;

/// 启动监视线程；`revoke` 在该线程上被调用。
pub fn start(revoke: impl Fn() + Send + Sync + 'static) {
    if REVOKE.set(Box::new(revoke)).is_err() {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("keex-watch".into())
        .spawn(run);
}

fn revoke(reason: &str) {
    trace(reason);
    if let Some(revoke) = REVOKE.get() {
        revoke();
    }
}

#[cfg(feature = "trace")]
fn trace(reason: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("keex-k092-host-trace.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis());
        let _ = writeln!(file, "{now} {reason}");
    }
}

#[cfg(not(feature = "trace"))]
fn trace(_: &str) {}

fn run() {
    // SAFETY: 本线程自己的消息窗口、通知登记和消息循环；窗口随进程结束。
    unsafe {
        let class = w!("KeexK092Watch");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            lpszClassName: class,
            ..Default::default()
        });
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            w!(""),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        ) else {
            trace("watch-window-failed");
            return;
        };
        if WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION).is_err() {
            trace("session-notification-failed");
        }
        if RegisterSuspendResumeNotification(HANDLE(hwnd.0), DEVICE_NOTIFY_WINDOW_HANDLE).is_err() {
            trace("power-notification-failed");
        }
        // 进程外回调：事件在本线程的消息循环里送达。
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        SetWinEventHook(
            EVENT_SYSTEM_MINIMIZESTART,
            EVENT_SYSTEM_MINIMIZESTART,
            None,
            Some(win_event),
            GetCurrentProcessId(),
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        // `run_app` 不交出窗口句柄：轮询本进程的顶层窗口，补上排除捕获。
        protect_windows();
        SetTimer(Some(hwnd), 1, 10, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_TIMER => protect_windows(),
        WM_WTSSESSION_CHANGE => match wparam.0 as u32 {
            WTS_SESSION_LOCK => revoke("session-lock"),
            WTS_SESSION_UNLOCK => revoke("session-unlock"),
            WTS_CONSOLE_DISCONNECT | WTS_REMOTE_DISCONNECT => revoke("session-disconnect"),
            WTS_CONSOLE_CONNECT | WTS_REMOTE_CONNECT => revoke("session-connect"),
            _ => {}
        },
        WM_POWERBROADCAST => match wparam.0 as u32 {
            PBT_APMSUSPEND => revoke("power-suspend"),
            PBT_APMRESUMEAUTOMATIC | PBT_APMRESUMESUSPEND => revoke("power-resume"),
            _ => {}
        },
        // 仅 trace 构建：外部向本消息窗口投递 WM_APP+1，窗口在前台时单独验证 `keex.revoke` 这条路。
        #[cfg(feature = "trace")]
        TEST_REVOKE => revoke("test-message"),
        _ => {}
    }
    // SAFETY: 未处理的消息交回系统默认过程。
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

unsafe extern "system" fn win_event(
    _: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if event == EVENT_SYSTEM_MINIMIZESTART {
        revoke("minimize");
    } else if !ours(hwnd) {
        revoke("foreground-lost");
    }
}

fn ours(hwnd: HWND) -> bool {
    let mut process = 0u32;
    // SAFETY: 只查询窗口所属进程。
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut process));
        process == GetCurrentProcessId()
    }
}

fn protect_windows() {
    // SAFETY: 回调只在本次枚举期间被调用。
    let _ = unsafe { EnumWindows(Some(protect_window), LPARAM(0)) };
}

unsafe extern "system" fn protect_window(hwnd: HWND, _: LPARAM) -> BOOL {
    if ours(hwnd) {
        let mut affinity = 0u32;
        // SAFETY: 查询并设置本进程窗口的显示亲和性。
        unsafe {
            let read = GetWindowDisplayAffinity(hwnd, &mut affinity).is_ok();
            if !read || affinity != WDA_EXCLUDEFROMCAPTURE.0 {
                // 失败的多是系统给进程建的隐藏辅助窗口；只在 trace 里记一次。
                match SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) {
                    Ok(()) => trace("capture-excluded"),
                    Err(_) => {
                        let mut failed = FAILED.lock().unwrap_or_else(|error| error.into_inner());
                        if !failed.contains(&(hwnd.0 as isize)) {
                            failed.push(hwnd.0 as isize);
                            trace("capture-exclude-failed");
                        }
                    }
                }
            }
        }
    }
    true.into()
}
