//! Tauri IPC 命令。

use std::sync::Arc;

use serde_json::{json, Value};
use tauri::State;

use crate::mcp_state::McpState;

/// 通用 API 入口：前端通过 `invoke('api_request', { req })` 调用。
///
/// 业务失败以 `{ success: false, error }` 返回；只有传输级错误才返回 `Err`。
#[tauri::command]
pub async fn api_request(
    runtime: State<'_, Arc<bill_api::Runtime>>,
    req: bill_api::ApiRequest,
) -> Result<Value, String> {
    bill_api::handle(runtime.inner().as_ref(), &req)
}

/// MCP 状态。
#[tauri::command]
pub async fn mcp_status(state: State<'_, McpState>) -> Result<Value, String> {
    Ok(state.status())
}

/// 允许 / 禁止小遥Claw 使用。
///
/// 允许：写约定文件（含 token）→ 起服务；
/// 禁止：停服务 → 删约定文件（小遥Claw 侧随即显示「未允许」）。
#[tauri::command]
pub async fn mcp_set_enabled(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
    enabled: bool,
) -> Result<Value, String> {
    if enabled {
        let port = state.mcp_settings().port;
        bill_mcp::ecosystem::ensure_token(&state.runtime.paths, port, &state.app_version)?;
        state.update_mcp(|mcp| mcp.enabled = true)?;
        match state
            .manager
            .start(bill_mcp::Auth::from_file(bill_mcp::ecosystem::file_path(
                &state.runtime.paths,
            )))
            .await
        {
            Ok(()) => {
                state.update_mcp(|mcp| mcp.last_error = None)?;
            }
            Err(error) => {
                // 允许状态保留：小遥Claw 侧显示「未运行」，用户重试即可；
                // 悄悄改回「未允许」会让两边状态对不上。
                let message = error.to_string();
                state.update_mcp(|mcp| mcp.last_error = Some(message))?;
            }
        }
    } else {
        state.manager.stop().await;
        bill_mcp::ecosystem::remove(&state.runtime.paths)?;
        state.update_mcp(|mcp| {
            mcp.enabled = false;
            mcp.last_error = None;
        })?;
    }
    state.sync_tray_label();
    let status = state.status();
    let _ = tauri::Emitter::emit(&app, "desktop://mcp-status", status.clone());
    Ok(status)
}

/// 修改端口；运行中则按新端口重启，并同步约定文件里的地址。
#[tauri::command]
pub async fn mcp_set_port(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
    port: u16,
) -> Result<Value, String> {
    if !(1024..=65535).contains(&port) {
        return Err("端口需要在 1024-65535 之间".to_owned());
    }

    let was_running = state.manager.is_running();
    if was_running {
        state.manager.stop().await;
    }

    state.update_mcp(|mcp| {
        mcp.port = port;
        mcp.last_error = None;
    })?;
    state.manager.set_port(port);
    bill_mcp::ecosystem::sync_port(&state.runtime.paths, port)?;

    if was_running {
        let outcome = state
            .manager
            .start(bill_mcp::Auth::from_file(bill_mcp::ecosystem::file_path(
                &state.runtime.paths,
            )))
            .await;
        if let Err(error) = outcome {
            let message = error.to_string();
            state.update_mcp(|mcp| mcp.last_error = Some(message))?;
        }
    }

    let status = state.status();
    let _ = tauri::Emitter::emit(&app, "desktop://mcp-status", status.clone());
    Ok(status)
}

/// 轮换密钥；运行中则重启服务。
///
/// 小遥Claw 侧按 mtime 重读约定文件，下一次调用自动用新 token。
#[tauri::command]
pub async fn mcp_rotate_token(state: State<'_, McpState>) -> Result<Value, String> {
    let was_running = state.manager.is_running();
    if was_running {
        state.manager.stop().await;
    }
    let port = state.mcp_settings().port;
    bill_mcp::ecosystem::rotate_token(&state.runtime.paths, port, &state.app_version)?;
    if was_running {
        state
            .manager
            .start(bill_mcp::Auth::from_file(bill_mcp::ecosystem::file_path(
                &state.runtime.paths,
            )))
            .await
            .map_err(|error| error.to_string())?;
    }
    Ok(state.status())
}

/// 桌面设置：关闭行为与数据目录。
#[tauri::command]
pub async fn desktop_settings(state: State<'_, McpState>) -> Result<Value, String> {
    let desktop = state.desktop_settings();
    Ok(json!({
        "close_to_tray": desktop.close_to_tray,
        "language": desktop.language,
        "auto_start": desktop.auto_start,
        "data_dir": state.data_dir(),
    }))
}

/// 更新「关闭到托盘」开关。
#[tauri::command]
pub async fn set_close_to_tray(state: State<'_, McpState>, enabled: bool) -> Result<Value, String> {
    state.update_desktop(|desktop| desktop.close_to_tray = enabled)?;
    Ok(json!({ "close_to_tray": enabled }))
}

/// 更新「开机自启动」开关。
///
/// 先改系统登记，再落盘：系统侧失败时不留下「界面显示已开启但实际没开」的假象。
#[tauri::command]
pub async fn set_auto_start(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
    enabled: bool,
) -> Result<Value, String> {
    crate::autostart::set_enabled(&app, enabled)?;
    state.update_desktop(|desktop| desktop.auto_start = enabled)?;
    Ok(json!({ "auto_start": enabled }))
}

/// 用系统文件管理器打开数据目录。
#[tauri::command]
pub async fn open_data_dir(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
) -> Result<(), String> {
    tauri_plugin_opener::OpenerExt::opener(&app)
        .open_path(state.data_dir(), None::<&str>)
        .map_err(|error| error.to_string())
}

/// 打开回收站或快照目录。
#[tauri::command]
pub async fn open_storage_dir(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
    kind: String,
) -> Result<(), String> {
    let paths = &state.runtime.paths;
    let dir = match kind.as_str() {
        "trash" => paths.trash_dir(),
        "snapshots" => paths.snapshots_dir(),
        _ => return Err("未知目录类型".to_owned()),
    };
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    tauri_plugin_opener::OpenerExt::opener(&app)
        .open_path(dir.display().to_string(), None::<&str>)
        .map_err(|error| error.to_string())
}

/// 存储概览：回收站条目、快照数、审计日志大小。
#[tauri::command]
pub async fn storage_status(state: State<'_, McpState>) -> Result<Value, String> {
    let paths = &state.runtime.paths;
    let count_entries = |dir: std::path::PathBuf| {
        std::fs::read_dir(dir)
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok())
                    .filter(|entry| entry.path().is_dir())
                    .count()
            })
            .unwrap_or(0)
    };
    let audit_bytes = std::fs::metadata(paths.audit_file())
        .map(|meta| meta.len())
        .unwrap_or(0);

    Ok(json!({
        "trash_count": count_entries(paths.trash_dir()),
        "snapshot_count": count_entries(paths.snapshots_dir()),
        "audit_bytes": audit_bytes,
        "audit_path": paths.audit_file().display().to_string(),
    }))
}

/// 生成产品官网二维码（SVG），供分享海报在离线环境下绘制。
#[tauri::command]
pub fn share_qr_svg() -> Result<String, String> {
    bill_core::share::qr_svg(360).map_err(|error| error.to_string())
}

/// 把前端 Canvas 导出的海报 PNG 保存到用户选择的路径。
///
/// 路径与 PNG 校验在 `bill_core::share` 内完成；写盘走 spawn_blocking。
#[tauri::command]
pub async fn save_share_poster(path: String, png_base64: String) -> Result<Value, String> {
    let saved = tauri::async_runtime::spawn_blocking(move || {
        bill_core::share::save_poster(&path, &png_base64)
    })
    .await
    .map_err(|error| format!("保存海报失败: {error}"))?
    .map_err(|error| error.to_string())?;

    Ok(json!({ "path": saved.to_string_lossy() }))
}

/// 保存界面语言偏好，并同步托盘菜单与窗口标题。
#[tauri::command]
pub async fn set_language(
    app: tauri::AppHandle,
    state: State<'_, McpState>,
    preference: String,
    locale: String,
) -> Result<Value, String> {
    if !matches!(preference.as_str(), "system" | "zh-CN" | "en-US") {
        return Err("不支持的语言偏好".to_owned());
    }
    state.update_desktop(|desktop| desktop.language = preference.clone())?;
    crate::tray::apply_shell_language(&app, &locale);
    Ok(json!({ "language": preference }))
}

/// 启动时按前端解析出的系统语言刷新托盘与窗口标题（不改偏好）。
#[tauri::command]
pub fn apply_shell_language(app: tauri::AppHandle, locale: String) -> Result<(), String> {
    crate::tray::apply_shell_language(&app, &locale);
    Ok(())
}
