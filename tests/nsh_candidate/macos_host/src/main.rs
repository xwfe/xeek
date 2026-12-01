//! keex 的 macOS 实验宿主（K092）：只用 NSH 公开接口，不是生产宿主。
//!
//! 与默认 release runner（`nsh_macos_app::main`）的差别：只读应用包内的
//! `Contents/Resources/nsh`，不读 `NSH_APP_DIR`、`NSH_CHUNK_DIR` 和命令行参数；不走
//! `nsh_engine::updates::launch`；显式给空 grants；窗口不参与截屏和录屏共享；
//! 在系统事件的原生通知里撤权。

use std::{path::PathBuf, process::ExitCode, sync::OnceLock};

use keex_nsh_slice as app;
use nsh_core::access::Capabilities;
use nsh_engine::HostChannel;
use nsh_platform_macos::{
    objc2::{
        class, define_class, msg_send, rc::Retained, runtime::AnyObject, sel, MainThreadMarker,
        MainThreadOnly,
    },
    objc2_app_kit::{
        NSApplication, NSApplicationDidHideNotification, NSApplicationDidResignActiveNotification,
        NSApplicationDidUpdateNotification, NSWindowDidMiniaturizeNotification,
        NSWindowDidResignKeyNotification, NSWindowSharingType, NSWorkspace,
        NSWorkspaceActiveSpaceDidChangeNotification, NSWorkspaceScreensDidSleepNotification,
        NSWorkspaceSessionDidResignActiveNotification, NSWorkspaceWillSleepNotification,
    },
    objc2_foundation::{NSNotification, NSNotificationCenter, NSObject, NSString},
    run_app, set_ui_sets, AppOptions, AppSource, AssetBase, Bundle, Limits,
};

static HOST: OnceLock<HostChannel> = OnceLock::new();

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KeexHostObserver"]
    struct Observer;

    impl Observer {
        /// 系统事件：先同步直调 Rust 撤权，再通知 JS 锁库并清界面。
        #[unsafe(method(revoke:))]
        fn revoke(&self, notification: &NSNotification) {
            eprintln!("keex-host: revoke {}", notification.name());
            #[cfg(feature = "direct-revoke")]
            app::host_revoke();
            #[cfg(feature = "js-revoke")]
            if let Some(host) = HOST.get() {
                let _ = host.send("keex.revoke", serde_json::Value::Null);
            }
        }

        /// 窗口由 `run_app` 创建，宿主拿不到创建时机：每轮事件后把本应用的窗口设为不共享。
        #[unsafe(method(shield:))]
        fn shield(&self, _notification: &NSNotification) {
            for window in NSApplication::sharedApplication(self.mtm()).windows().iter() {
                if window.sharingType() != NSWindowSharingType::None {
                    window.setSharingType(NSWindowSharingType::None);
                }
            }
        }
    }
);

fn observe(mtm: MainThreadMarker) -> Retained<Observer> {
    // SAFETY: 无实例变量的 NSObject 子类。
    let observer: Retained<Observer> = unsafe { msg_send![Observer::alloc(mtm), init] };
    let app_center = NSNotificationCenter::defaultCenter();
    let workspace_center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: AppKit 的不可变常量；观察者活到进程结束，选择子签名为 (NSNotification*)。
    unsafe {
        for name in [
            NSApplicationDidResignActiveNotification,
            NSApplicationDidHideNotification,
            NSWindowDidMiniaturizeNotification,
            NSWindowDidResignKeyNotification,
        ] {
            app_center.addObserver_selector_name_object(
                &observer,
                sel!(revoke:),
                Some(name),
                None,
            );
        }
        for name in [
            NSWorkspaceWillSleepNotification,
            NSWorkspaceScreensDidSleepNotification,
            NSWorkspaceSessionDidResignActiveNotification,
            NSWorkspaceActiveSpaceDidChangeNotification,
        ] {
            workspace_center.addObserver_selector_name_object(
                &observer,
                sel!(revoke:),
                Some(name),
                None,
            );
        }
        app_center.addObserver_selector_name_object(
            &observer,
            sel!(shield:),
            Some(NSApplicationDidUpdateNotification),
            None,
        );
        // 锁屏与屏保只在分布式通知中心里有。
        let distributed: Retained<AnyObject> =
            msg_send![class!(NSDistributedNotificationCenter), defaultCenter];
        for name in ["com.apple.screenIsLocked", "com.apple.screensaver.didstart"] {
            let _: () = msg_send![
                &*distributed,
                addObserver: &*observer,
                selector: sel!(revoke:),
                name: &*NSString::from_str(name),
                object: std::ptr::null::<AnyObject>(),
            ];
        }
    }
    observer
}

/// 应用包内的 `Contents/Resources/nsh`，只由可执行文件自身位置决定。
fn resources() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    Some(exe.parent()?.parent()?.join("Resources/nsh"))
}

fn fail(reason: &str) -> ExitCode {
    eprintln!("keex-host: {reason}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let Some(mtm) = MainThreadMarker::new() else {
        return fail("not on the main thread");
    };
    let Some(dir) = resources() else {
        return fail("no bundled resources");
    };
    // 缺声明文件在 NSH 里等于全部放开：这里直接拒绝启动。
    if !dir.join("capabilities.json").is_file() {
        return fail("bundled capabilities.json missing");
    }
    // SAFETY: 字节码只来自本应用包内的资源目录。
    let mut bundle = match unsafe { Bundle::read_trusted(&dir.join("bundle.nshc")) } {
        Ok(bundle) => bundle,
        Err(_) => return fail("bundled app unreadable"),
    };
    bundle.policy.granted = Some(Capabilities::default());

    set_ui_sets(vec![nsh_base::registry(), ui_set()]);

    let options = AppOptions {
        asset_base: Some(AssetBase::Directory(dir.join("assets"))),
        limits: Limits::standalone(),
        login_item: false,
        app_id: bundle.app_id.clone().unwrap_or_default(),
        title: "keex 宿主实验".into(),
        ..AppOptions::default()
    };
    let _ = HOST.set(options.host.clone());
    let _observer = observe(mtm);
    run_app(AppSource::Bundle(bundle), options)
}

/// 实验 crate 的 UI 集合（`#[native_module]` 生成的入口），写法与 NSH 生成的 runner 相同。
fn ui_set() -> nsh_core::element::Registry {
    #[allow(unused_imports)]
    use app::*;
    __nsh_native_module()
}

#[allow(unused_imports)]
use nsh_core::element::__private::no_native_module as __nsh_native_module;
