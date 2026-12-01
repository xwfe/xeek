//! keex 的 iOS 实验宿主（K092，只在模拟器上跑过）：只用 NSH 公开接口，不是生产宿主。
//!
//! 与默认 release runner（`nsh_ios_app::main`）的差别：不走 `nsh_engine::updates::launch`；
//! 显式给空 grants；数据目录标记为不备份；失去活动状态时盖住窗口；在系统通知里同步直调
//! Rust 撤权。iOS 的 `AppOptions` 没有宿主通道，`keex.revoke` 在这里发不出去。

use std::{path::PathBuf, process::ExitCode};

use keex_nsh_slice as app;
use nsh_core::access::Capabilities;
use nsh_platform_ios::{run_app, set_ui_sets, AppOptions, AppSource, AssetBase, Bundle};
use objc2::{define_class, msg_send, rc::Retained, sel, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSNumber, NSObject, NSString,
    NSURLIsExcludedFromBackupKey, NSURL,
};
use objc2_ui_kit::{
    UIApplication, UIApplicationDidBecomeActiveNotification,
    UIApplicationDidEnterBackgroundNotification,
    UIApplicationProtectedDataWillBecomeUnavailable,
    UIApplicationUserDidTakeScreenshotNotification, UIApplicationWillResignActiveNotification,
    UIColor, UIView,
};

/// 遮罩视图的 tag。
const COVER: isize = 0x6b65_6578;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KeexHostObserver"]
    struct Observer;

    impl Observer {
        #[unsafe(method(revoke:))]
        fn revoke(&self, notification: &NSNotification) {
            revoke(notification);
        }

        /// 系统在进后台后给切换器拍快照：失去活动状态时先盖住窗口。
        #[unsafe(method(cover:))]
        fn cover(&self, notification: &NSNotification) {
            revoke(notification);
            for window in windows(self.mtm()) {
                if window.viewWithTag(COVER).is_none() {
                    let cover = UIView::new(self.mtm());
                    cover.setFrame(window.bounds());
                    cover.setBackgroundColor(Some(&UIColor::systemBackgroundColor()));
                    cover.setTag(COVER);
                    window.addSubview(&cover);
                }
            }
        }

        #[unsafe(method(uncover:))]
        fn uncover(&self, _notification: &NSNotification) {
            for window in windows(self.mtm()) {
                if let Some(cover) = window.viewWithTag(COVER) {
                    cover.removeFromSuperview();
                }
            }
        }
    }
);

/// 同步直调 Rust 撤权，不经 JS。
fn revoke(notification: &NSNotification) {
    eprintln!("keex-host: revoke {}", notification.name());
    app::host_revoke();
}

#[allow(deprecated)] // 窗口由 `run_app` 创建，宿主只能从应用取。
fn windows(mtm: MainThreadMarker) -> Vec<Retained<objc2_ui_kit::UIWindow>> {
    UIApplication::sharedApplication(mtm).windows().to_vec()
}

fn observe(mtm: MainThreadMarker) -> Retained<Observer> {
    // SAFETY: 无实例变量的 NSObject 子类。
    let observer: Retained<Observer> = unsafe { msg_send![Observer::alloc(mtm), init] };
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: UIKit 的不可变常量；观察者活到进程结束，选择子签名为 (NSNotification*)。
    unsafe {
        for (selector, name) in [
            (sel!(cover:), UIApplicationWillResignActiveNotification),
            (sel!(revoke:), UIApplicationDidEnterBackgroundNotification),
            (sel!(revoke:), UIApplicationProtectedDataWillBecomeUnavailable),
            (sel!(revoke:), UIApplicationUserDidTakeScreenshotNotification),
            (sel!(uncover:), UIApplicationDidBecomeActiveNotification),
        ] {
            center.addObserver_selector_name_object(&observer, selector, Some(name), None);
        }
    }
    observer
}

/// 自有数据目录，创建后标记为不进 iCloud 和电脑备份。
fn support_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/keex");
    std::fs::create_dir_all(&dir).ok()?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(dir.to_str()?));
    // SAFETY: 键是 Foundation 的常量，值是它要求的 NSNumber 布尔。
    unsafe {
        url.setResourceValue_forKey_error(
            Some(&NSNumber::new_bool(true)),
            NSURLIsExcludedFromBackupKey,
        )
    }
    .ok()?;
    Some(dir)
}

fn fail(reason: &str) -> ExitCode {
    eprintln!("keex-host: {reason}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let Some(mtm) = MainThreadMarker::new() else {
        return fail("not on the main thread");
    };
    // 应用包内可执行文件旁的 `nsh`。
    let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|parent| parent.join("nsh")))
    else {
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
    let Some(support_dir) = support_dir() else {
        return fail("data directory not excluded from backup");
    };

    set_ui_sets(vec![nsh_base::registry(), ui_set()]);

    let options = AppOptions {
        asset_base: Some(AssetBase::Directory(dir.join("assets"))),
        support_dir: Some(support_dir),
        ..AppOptions::default()
    };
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
