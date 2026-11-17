//! 开机自启动（autostart）。
//!
//! 参考 xiaoyaotime 的实现：
//! - 依赖 `tauri-plugin-autostart`，macOS 用 `MacosLauncher::AppleScript`，
//!   登录项里显示应用名而不是 Unix 可执行文件。
//! - 注册时附带 `--autostart` 参数，Windows 注册表 Run 项据此识别「开机拉起」。
//! - 开机拉起时不弹主窗口，直接进托盘。

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// 开机自启时传给进程的标记参数。
pub const AUTOSTART_ARG: &str = "--autostart";

/// 当前进程是否由开机自启拉起。
///
/// Windows / Linux：注册表 Run 项（或 .desktop）会带上 `--autostart`。
/// macOS：AppleScript 登录项无法携带参数，改由系统事件判断。
#[cfg(not(target_os = "macos"))]
pub fn launched_by_autostart() -> bool {
    std::env::args().any(|arg| arg == AUTOSTART_ARG)
}

/// 当前进程是否由 macOS 登录项拉起。
///
/// 登录项启动时，系统会在 `kAEOpenApplication` 事件上打上
/// `keyAELaunchedAsLogInItem` 标记；据此区分「用户手动打开」与「开机拉起」。
///
/// 必须在 setup 闭包里同步调用：事件只在启动回调期间可读。
#[cfg(target_os = "macos")]
pub fn launched_by_autostart() -> bool {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};

    // AppleEvents.h / AERegistry.h 里的四字符码。
    const K_AE_OPEN_APPLICATION: u32 = u32::from_be_bytes(*b"oapp");
    const KEY_AE_PROP_DATA: u32 = u32::from_be_bytes(*b"prdt");
    const KEY_AE_LAUNCHED_AS_LOGIN_ITEM: u32 = u32::from_be_bytes(*b"lgit");

    let Some(cls) = AnyClass::get(c"NSAppleEventManager") else {
        return false;
    };
    // SAFETY: 选择器在 NSAppleEventManager / NSAppleEventDescriptor 上存在且签名匹配，
    // 返回的可空对象用 Option 处理。
    unsafe {
        let mgr: Option<Retained<AnyObject>> = msg_send![cls, sharedAppleEventManager];
        let Some(mgr) = mgr else { return false };
        let event: Option<Retained<AnyObject>> = msg_send![&*mgr, currentAppleEvent];
        let Some(event) = event else { return false };
        let event_id: u32 = msg_send![&*event, eventID];
        if event_id != K_AE_OPEN_APPLICATION {
            return false;
        }
        let prop: Option<Retained<AnyObject>> =
            msg_send![&*event, paramDescriptorForKeyword: KEY_AE_PROP_DATA];
        let Some(prop) = prop else { return false };
        let code: u32 = msg_send![&*prop, enumCodeValue];
        code == KEY_AE_LAUNCHED_AS_LOGIN_ITEM
    }
}

/// 系统是否已登记开机自启。
pub fn is_enabled(app: &AppHandle) -> Result<bool, String> {
    app.autolaunch()
        .is_enabled()
        .map_err(|error| error.to_string())
}

/// 开启或关闭系统开机自启。
pub fn set_enabled(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable()
    } else {
        manager.disable()
    }
    .map_err(|error| error.to_string())
}

/// 启动时对账：设置里记着开启，但系统登记可能被用户或清理工具删掉。
///
/// 此时重新登记一次，保证「设置显示已开启」与实际行为一致。
pub fn reconcile(app: &AppHandle, desired: bool) {
    if !desired {
        return;
    }
    match is_enabled(app) {
        Ok(true) => {}
        Ok(false) => {
            if let Err(error) = set_enabled(app, true) {
                eprintln!("[autostart] 重新登记失败: {error}");
            }
        }
        Err(error) => eprintln!("[autostart] 读取系统状态失败: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autostart_argument_is_stable() {
        assert_eq!(AUTOSTART_ARG, "--autostart");
    }

    #[test]
    fn detects_autostart_argument() {
        let args = vec!["app.exe".to_owned(), AUTOSTART_ARG.to_owned()];
        assert!(args.iter().any(|arg| arg == AUTOSTART_ARG));
    }

    #[test]
    fn ignores_normal_launch() {
        let args = vec!["app.exe".to_owned(), "--other".to_owned()];
        assert!(!args.iter().any(|arg| arg == AUTOSTART_ARG));
    }
}
