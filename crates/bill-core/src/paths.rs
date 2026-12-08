//! 数据目录布局。
//!
//! `<app_data_dir>` 是唯一根目录，布局见技术方案 03 §8.1。

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::CoreError;

/// 应用数据目录名（位于平台数据目录之下）。
///
/// 与安装包 `identifier`（`com.dtsola.xiaoyaobill.desktop`）解耦：
/// 目录名可独立调整，不影响安装与升级。
pub const APP_DIR_NAME: &str = "xiaoyaobill-desktop";

/// 应用数据目录及其派生路径。
#[derive(Debug, Clone)]
pub struct DataPaths {
    base: PathBuf,
}

impl DataPaths {
    /// 以应用数据根目录构造。
    pub fn new(base: PathBuf) -> Self {
        Self { base }
    }

    /// 以平台数据目录构造：`<data_dir>/xiaoyaobill-desktop`。
    ///
    /// Windows 为 `%APPDATA%`，macOS 为 `~/Library/Application Support`。
    pub fn from_data_root(data_dir: &Path) -> Self {
        Self::new(data_dir.join(APP_DIR_NAME))
    }

    /// 根目录。
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// `bills/`：账单唯一真源。
    pub fn bills_dir(&self) -> PathBuf {
        self.base.join("bills")
    }

    /// `trash/`：回收站，永不自动清理。
    pub fn trash_dir(&self) -> PathBuf {
        self.base.join("trash")
    }

    /// `snapshots/`：快照，永不自动清理。
    pub fn snapshots_dir(&self) -> PathBuf {
        self.base.join("snapshots")
    }

    /// `tmp/`：导入暂存与原子写。
    pub fn tmp_dir(&self) -> PathBuf {
        self.base.join("tmp")
    }

    /// `logs/`：日志目录。
    pub fn logs_dir(&self) -> PathBuf {
        self.base.join("logs")
    }

    /// `settings.json`。
    pub fn settings_file(&self) -> PathBuf {
        self.base.join("settings.json")
    }

    /// `session.json`。
    pub fn session_file(&self) -> PathBuf {
        self.base.join("session.json")
    }

    /// `meta.json`。
    pub fn meta_file(&self) -> PathBuf {
        self.base.join("meta.json")
    }

    /// 小遥Claw 集成约定文件：`<用户应用数据根>/xiaoyao-ecosystem/xiaoyaoprivatebill.json`。
    ///
    /// 注意它**不在**应用自己的数据目录里，而是平台公共目录——小遥Claw 只认
    /// 这一个固定位置（见小遥Claw 侧「约定文件」契约）：
    /// - Windows `%APPDATA%`（Tauri data_dir 就是它）
    /// - macOS `~/Library/Application Support`（同上）
    /// - Linux 按契约走 `$XDG_CONFIG_HOME`，而 Tauri data_dir 是
    ///   `~/.local/share`，所以这里显式改道
    pub fn ecosystem_contract_file(&self) -> PathBuf {
        let root = ecosystem_root(self.base.as_path());
        root.join("xiaoyao-ecosystem")
            .join("xiaoyaoprivatebill.json")
    }

    /// `audit.jsonl`。
    pub fn audit_file(&self) -> PathBuf {
        self.base.join("audit.jsonl")
    }

    /// 创建目录布局，幂等。
    pub fn ensure_layout(&self) -> Result<(), CoreError> {
        for dir in [
            self.base.clone(),
            self.bills_dir(),
            self.trash_dir(),
            self.snapshots_dir(),
            self.tmp_dir(),
            self.logs_dir(),
        ] {
            fs::create_dir_all(&dir).map_err(|error| {
                CoreError::DataDir(format!("创建目录 {} 失败: {error}", dir.display()))
            })?;
        }
        Ok(())
    }
}

/// 约定文件所在的平台根目录。
///
/// Windows / macOS 直接用应用数据目录的父目录（`%APPDATA%` /
/// `~/Library/Application Support`）；Linux 按契约走配置根。
fn ecosystem_root(base: &Path) -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        let _ = base;
        if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
            let config = PathBuf::from(config);
            if !config.as_os_str().is_empty() {
                return config;
            }
        }
        return PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config");
    }
    #[cfg(not(target_os = "linux"))]
    {
        base.parent().unwrap_or(base).to_path_buf()
    }
}
