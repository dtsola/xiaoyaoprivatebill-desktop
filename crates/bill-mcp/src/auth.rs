//! Bearer Token、Origin 与账号头校验。
//!
//! 规则见技术方案 03 §9.1：原生客户端可以不带 Origin；带 Origin 时只放行
//! 回环地址。Token 使用常量时间比较。
//!
//! 2026-12-08（小遥Claw 集成）起：
//! - Token 的来源是**约定文件**，不再是一次性读进内存——小遥账单里点
//!   「重新生成密钥」后，下一次请求就用新 token（按 mtime 重读，1 次 stat）；
//! - 请求需要带 `x-xiaoyao-account-id`（小遥Claw 的登录账号 openId），当前
//!   免费版**只接收不比对**，放进请求上下文供付费版/审计使用；
//! - 401 的说明跟随 `Accept-Language`（缺省中文）。

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use axum::extract::{Request, State};
use axum::http::{header, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

/// 小遥Claw 登录账号 openId 的请求头。
pub const ACCOUNT_HEADER: &str = "x-xiaoyao-account-id";

/// 放进请求上下文的账号标识（免费版不校验，付费版按它比对登录账号）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountId(pub String);

/// Token 来源：固定值（测试 / 旧路径）或约定文件（生产）。
#[derive(Clone)]
enum TokenSource {
    Fixed(Arc<str>),
    File {
        path: Arc<PathBuf>,
        cache: Arc<Mutex<CachedToken>>,
    },
}

impl TokenSource {
    /// 取当前生效的 token；文件缺失或解析失败返回 `None`。
    fn current(&self) -> Option<String> {
        match self {
            Self::Fixed(token) => Some(token.to_string()),
            Self::File { path, cache } => read_cached(path.as_path(), cache),
        }
    }
}

struct CachedToken {
    mtime: Option<SystemTime>,
    token: Option<String>,
}

/// 鉴权状态。
#[derive(Clone)]
pub struct Auth {
    source: TokenSource,
}

impl Auth {
    /// 以固定 Token 构造（测试与兼容路径）。
    pub fn new(token: &str) -> Self {
        Self {
            source: TokenSource::Fixed(Arc::from(token)),
        }
    }

    /// 以约定文件构造：每次请求按 mtime 判断是否需要重读。
    pub fn from_file(path: impl Into<PathBuf>) -> Self {
        Self {
            source: TokenSource::File {
                path: Arc::new(path.into()),
                cache: Arc::new(Mutex::new(CachedToken {
                    mtime: None,
                    token: None,
                })),
            },
        }
    }

    fn current_token(&self) -> Option<String> {
        self.source.current()
    }
}

/// 按 mtime 重读约定文件里的 token。
fn read_cached(path: &Path, cache: &Arc<Mutex<CachedToken>>) -> Option<String> {
    let mtime = std::fs::metadata(path).and_then(|meta| meta.modified()).ok();
    let mtime = mtime?;

    if let Ok(guard) = cache.lock() {
        if guard.mtime == Some(mtime) {
            return guard.token.clone();
        }
    }

    let token = parse_token(path);
    if let Ok(mut guard) = cache.lock() {
        guard.mtime = Some(mtime);
        guard.token = token.clone();
    }
    token
}

/// 从约定文件里取 `token` 字段（不看 `allowed`：允许与否由端口是否在听决定）。
fn parse_token(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let token = value.get("token")?.as_str()?.trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_owned())
    }
}

/// 中间件：先校验 Origin，再校验 Bearer Token，最后记录账号头。
pub async fn bearer_check(State(auth): State<Auth>, mut request: Request, next: Next) -> Response {
    let english = prefers_english(&request);

    if let Some(origin) = request.headers().get(header::ORIGIN) {
        let origin = origin.to_str().unwrap_or_default();
        if !origin_allowed(origin) {
            return error_response(StatusCode::FORBIDDEN, pick(english, "Origin 不被允许", "Origin not allowed"));
        }
    }

    let provided = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(bearer_value);
    let Some(provided) = provided else {
        return unauthorized(english);
    };

    let Some(expected) = auth.current_token() else {
        // 约定文件缺失 = 小遥账单没有允许小遥Claw 使用
        return unauthorized(english);
    };
    if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
        return unauthorized(english);
    }

    let account = request
        .headers()
        .get(ACCOUNT_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    if let Some(account) = account {
        request.extensions_mut().insert(AccountId(account));
    }

    next.run(request).await
}

/// 只放行回环 Origin：`http://127.0.0.1:<port>` / `http://localhost:<port>`。
pub fn origin_allowed(origin: &str) -> bool {
    ["http://127.0.0.1", "http://localhost"]
        .iter()
        .any(|prefix| {
            origin == *prefix
                || origin
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with(':'))
        })
}

fn prefers_english(request: &Request) -> bool {
    request
        .headers()
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.trim_start().to_ascii_lowercase().starts_with("en"))
}

fn pick(english: bool, zh: &'static str, en: &'static str) -> &'static str {
    if english {
        en
    } else {
        zh
    }
}

fn bearer_value(value: &HeaderValue) -> Option<&str> {
    let value = value.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("Bearer") {
        return None;
    }
    let token = token.trim();
    if token.is_empty() {
        None
    } else {
        Some(token)
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

fn unauthorized(english: bool) -> Response {
    let mut response = error_response(
        StatusCode::UNAUTHORIZED,
        pick(
            english,
            "小遥账单没有允许这次调用（缺少或无效的密钥）",
            "Xiaoyao Bill did not allow this call (missing or invalid key)",
        ),
    );
    response
        .headers_mut()
        .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
    response
}

fn error_response(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({ "error": message }))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_whitelist_only_accepts_loopback() {
        assert!(origin_allowed("http://127.0.0.1:3000"));
        assert!(origin_allowed("http://localhost:5173"));
        assert!(origin_allowed("http://localhost"));
        assert!(!origin_allowed("https://evil.example"));
        assert!(!origin_allowed("http://localhost.evil.example"));
        assert!(!origin_allowed("http://127.0.0.2:3000"));
    }

    #[test]
    fn constant_time_compare_matches_exact_bytes() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }

    #[test]
    fn file_source_reloads_after_rotate() {
        use std::fs::FileTimes;

        let dir = tempfile::tempdir().expect("临时目录");
        let path = dir.path().join("xiaoyaoprivatebill.json");
        std::fs::write(&path, r#"{"token":"first","allowed":true}"#).expect("首次");
        let auth = Auth::from_file(&path);
        assert_eq!(auth.current_token().as_deref(), Some("first"));

        std::fs::write(&path, r#"{"token":"second","allowed":true}"#).expect("轮换");
        // 显式推后 mtime：不依赖文件系统时间粒度，测试稳定
        let file = std::fs::File::options()
            .write(true)
            .open(&path)
            .expect("打开文件");
        let future = SystemTime::now() + std::time::Duration::from_secs(5);
        file.set_times(FileTimes::new().set_modified(future))
            .expect("设置 mtime");
        assert_eq!(auth.current_token().as_deref(), Some("second"));
    }

    #[test]
    fn missing_file_has_no_token() {
        let dir = tempfile::tempdir().expect("临时目录");
        let auth = Auth::from_file(dir.path().join("missing.json"));
        assert!(auth.current_token().is_none());
    }
}
