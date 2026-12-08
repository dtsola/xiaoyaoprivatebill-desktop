//! MCP 生命周期：回环监听、优雅停止、端口占用处理。

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bill_api::Runtime;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::auth::Auth;
use crate::router_with_auth;

/// 停止服务的最长等待时间。
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(3);

/// 启动失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpStartError {
    /// 端口被其他进程占用。
    PortInUse(u16),
    /// 其他启动错误。
    Server(String),
}

impl fmt::Display for McpStartError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PortInUse(port) => write!(formatter, "MCP 端口 {port} 已被占用"),
            Self::Server(message) => write!(formatter, "MCP 启动失败: {message}"),
        }
    }
}

impl std::error::Error for McpStartError {}

struct McpHandle {
    port: u16,
    shutdown: oneshot::Sender<()>,
    join: JoinHandle<()>,
}

/// MCP 服务管理器：端口可改、重复启动幂等、停止后释放端口。
pub struct McpManager {
    runtime: Arc<Runtime>,
    port: Mutex<u16>,
    running: Mutex<Option<McpHandle>>,
}

impl McpManager {
    /// 以共享运行时与指定端口构造（测试用 `0` 表示由系统分配）。
    pub fn new(runtime: Arc<Runtime>, port: u16) -> Self {
        Self {
            runtime,
            port: Mutex::new(port),
            running: Mutex::new(None),
        }
    }

    /// 配置的端口。
    pub fn port(&self) -> u16 {
        self.port.lock().map(|guard| *guard).unwrap_or(0)
    }

    /// 修改端口；调用方负责先 [`Self::stop`]，下一次 [`Self::start`] 生效。
    pub fn set_port(&self, port: u16) {
        if let Ok(mut guard) = self.port.lock() {
            *guard = port;
        }
    }

    /// 实际监听端口；未运行时为 `None`。
    pub fn local_port(&self) -> Option<u16> {
        self.running
            .lock()
            .ok()
            .and_then(|guard| guard.as_ref().map(|handle| handle.port))
    }

    /// 是否正在运行。
    pub fn is_running(&self) -> bool {
        self.running
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
    }

    /// 启动服务；已在运行时直接返回成功。
    pub async fn start(&self, auth: Auth) -> Result<(), McpStartError> {
        if self.is_running() {
            return Ok(());
        }

        let configured = self.port();
        let listener = TcpListener::bind(("127.0.0.1", configured))
            .await
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AddrInUse {
                    McpStartError::PortInUse(configured)
                } else {
                    McpStartError::Server(error.to_string())
                }
            })?;
        let port = listener
            .local_addr()
            .map_err(|error| McpStartError::Server(error.to_string()))?
            .port();

        let app = router_with_auth(self.runtime.clone(), auth);
        let (shutdown, receiver) = oneshot::channel();
        let join = tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async {
                    let _ = receiver.await;
                })
                .await;
        });

        if let Ok(mut guard) = self.running.lock() {
            *guard = Some(McpHandle {
                port,
                shutdown,
                join,
            });
        }
        Ok(())
    }

    /// 优雅停止；未运行时为空操作。
    pub async fn stop(&self) {
        let handle = self.running.lock().ok().and_then(|mut guard| guard.take());
        if let Some(handle) = handle {
            let _ = handle.shutdown.send(());
            let _ = tokio::time::timeout(SHUTDOWN_TIMEOUT, handle.join).await;
        }
    }
}
