//! 小遥Claw 集成约定文件。
//!
//! 小遥Claw 只认 `<平台数据目录>/xiaoyao-ecosystem/xiaoyaoprivatebill.json`
//! 这一个位置。文件里的 token / mcpUrl / allowed 就是两边唯一的连接凭据；
//! 应用侧打开/关闭「允许小遥Claw 使用」、改端口、重新生成密钥，都要重写它。
//!
//! 字段与路径是和另一个仓库的**硬契约**，改之前先改小遥Claw 侧同名字段。

use std::path::PathBuf;

use bill_core::{write_atomic, DataPaths};
use serde::{Deserialize, Serialize};

/// 应用标识（小遥Claw 内置清单里的 appId）。
pub const APP_ID: &str = "xiaoyaoprivatebill";
/// 应用展示名。
pub const APP_NAME: &str = "小遥账单";
/// 生态规划里给账单分配的默认端口（可被用户在设置里改掉）。
pub const DEFAULT_PORT: u16 = 18101;

/// 约定文件内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EcosystemContract {
    pub app_id: String,
    pub name: String,
    pub version: String,
    pub mcp_url: String,
    pub token: String,
    pub allowed: bool,
}

impl EcosystemContract {
    /// 按当前端口、token 与应用版本构造。
    pub fn new(token: String, allowed: bool, port: u16, version: &str) -> Self {
        Self {
            app_id: APP_ID.to_owned(),
            name: APP_NAME.to_owned(),
            version: version.to_owned(),
            mcp_url: mcp_url(port),
            token,
            allowed,
        }
    }
}

/// `http://127.0.0.1:<port>/mcp`（只监听回环）。
pub fn mcp_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}/mcp")
}

/// 约定文件路径。
pub fn file_path(paths: &DataPaths) -> PathBuf {
    paths.ecosystem_contract_file()
}

/// 读取约定文件；缺失或损坏返回 `None`。
pub fn read(paths: &DataPaths) -> Option<EcosystemContract> {
    let text = std::fs::read_to_string(file_path(paths)).ok()?;
    let contract: EcosystemContract = serde_json::from_str(&text).ok()?;
    if contract.token.trim().is_empty() {
        return None;
    }
    Some(contract)
}

/// 写入约定文件（原子写；目录不存在时创建）。
pub fn write(paths: &DataPaths, contract: &EcosystemContract) -> Result<(), String> {
    let path = file_path(paths);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("创建约定文件目录失败: {error}"))?;
    }
    let body = serde_json::to_vec_pretty(contract)
        .map_err(|error| format!("序列化约定文件失败: {error}"))?;
    write_atomic(&path, &body).map_err(|error| format!("写入约定文件失败: {error}"))
}

/// 删除约定文件（关闭「允许小遥Claw 使用」时调用）。
pub fn remove(paths: &DataPaths) -> Result<(), String> {
    match std::fs::remove_file(file_path(paths)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("删除约定文件失败: {error}")),
    }
}

/// 取 token：约定文件里有就复用，没有就生成一个新的并落盘。
///
/// 关闭状态下调用它创建的是一份 `allowed:true` 的文件——调用方只在
/// 「用户点了开启」或「服务启动」时用这个函数。
pub fn ensure_token(paths: &DataPaths, port: u16, version: &str) -> Result<String, String> {
    if let Some(contract) = read(paths) {
        if contract.allowed {
            return Ok(contract.token);
        }
        // 文件在但未允许：沿用旧 token 恢复允许状态
        let restored = EcosystemContract::new(contract.token, true, port, version);
        write(paths, &restored)?;
        return Ok(restored.token);
    }

    let token = crate::token::random_hex()
        .map_err(|error| format!("生成 MCP Token 失败: {error}"))?;
    let contract = EcosystemContract::new(token.clone(), true, port, version);
    write(paths, &contract)?;
    Ok(token)
}

/// 强制轮换 token（写约定文件，保持允许状态）。
pub fn rotate_token(paths: &DataPaths, port: u16, version: &str) -> Result<String, String> {
    let token = crate::token::random_hex()
        .map_err(|error| format!("生成 MCP Token 失败: {error}"))?;
    let contract = EcosystemContract::new(token.clone(), true, port, version);
    write(paths, &contract)?;
    Ok(token)
}

/// 端口变更后同步约定文件里的 `mcpUrl`；未允许（文件不存在）时为空操作。
pub fn sync_port(paths: &DataPaths, port: u16) -> Result<(), String> {
    let Some(contract) = read(paths) else {
        return Ok(());
    };
    if contract.mcp_url == mcp_url(port) {
        return Ok(());
    }
    let updated = EcosystemContract {
        mcp_url: mcp_url(port),
        ..contract
    };
    write(paths, &updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_paths() -> (tempfile::TempDir, DataPaths) {
        let dir = tempfile::tempdir().expect("临时目录");
        let paths = DataPaths::from_data_root(dir.path());
        (dir, paths)
    }

    #[test]
    fn contract_path_sits_beside_app_dir() {
        let (_dir, paths) = temp_paths();
        let path = file_path(&paths);
        assert!(path.ends_with("xiaoyao-ecosystem/xiaoyaoprivatebill.json"));
        assert!(!path.starts_with(paths.base()));
    }

    #[test]
    fn ensure_token_writes_and_reuses() {
        let (_dir, paths) = temp_paths();
        let first = ensure_token(&paths, DEFAULT_PORT, "1.3.0").expect("首次");
        assert_eq!(first.len(), 64);

        let contract = read(&paths).expect("文件存在");
        assert_eq!(contract.token, first);
        assert!(contract.allowed);
        assert_eq!(contract.app_id, APP_ID);
        assert_eq!(contract.mcp_url, mcp_url(DEFAULT_PORT));
        assert_eq!(contract.version, "1.3.0");

        let second = ensure_token(&paths, DEFAULT_PORT, "1.3.0").expect("再次");
        assert_eq!(first, second);
    }

    #[test]
    fn rotate_replaces_token() {
        let (_dir, paths) = temp_paths();
        let first = ensure_token(&paths, DEFAULT_PORT, "1.3.0").expect("首次");
        let rotated = rotate_token(&paths, DEFAULT_PORT, "1.3.0").expect("轮换");
        assert_ne!(first, rotated);
        assert_eq!(read(&paths).expect("文件").token, rotated);
    }

    #[test]
    fn sync_port_rewrites_url() {
        let (_dir, paths) = temp_paths();
        ensure_token(&paths, DEFAULT_PORT, "1.3.0").expect("首次");
        sync_port(&paths, 18200).expect("同步端口");
        assert_eq!(read(&paths).expect("文件").mcp_url, mcp_url(18200));
    }

    #[test]
    fn remove_is_idempotent() {
        let (_dir, paths) = temp_paths();
        ensure_token(&paths, DEFAULT_PORT, "1.3.0").expect("首次");
        remove(&paths).expect("删除");
        assert!(read(&paths).is_none());
        remove(&paths).expect("再次删除");
    }

    #[test]
    fn broken_file_reads_as_none() {
        let (_dir, paths) = temp_paths();
        let path = file_path(&paths);
        std::fs::create_dir_all(path.parent().expect("父目录")).expect("建目录");
        std::fs::write(&path, "{oops").expect("写坏文件");
        assert!(read(&paths).is_none());
    }
}
