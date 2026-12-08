//! 小遥Claw 集成契约测试（改进点 32 · 账单侧 B3/B5）。
//!
//! 覆盖三件事：
//! 1. 约定文件是真源：token 从文件读，`initialize` + `tools/list` 走通；
//! 2. 轮换后**下一次请求**就用新 token（按 mtime 重读，不重启服务）；
//! 3. 账号头被接受；401 文案跟随 `Accept-Language`。

use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, HeaderMap, Request, StatusCode};
use bill_api::Runtime;
use bill_core::{DataPaths, Dataset};
use bill_mcp::ecosystem;
use bill_mcp::router_with_auth;
use bill_mcp::Auth;
use serde_json::{json, Value};
use tower::ServiceExt;

fn runtime(paths: &DataPaths) -> Arc<Runtime> {
    Arc::new(Runtime::with_dataset(
        paths.clone(),
        Dataset::default(),
    ))
}

async fn post(
    app: &axum::Router,
    token: &str,
    session: Option<&str>,
    extra: &[(&str, &str)],
    body: Value,
) -> (StatusCode, HeaderMap, String) {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(header::HOST, "127.0.0.1:18101")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ACCEPT, "application/json, text/event-stream");
    if let Some(session) = session {
        builder = builder.header("mcp-session-id", session);
    }
    for (name, value) in extra {
        builder = builder.header(*name, *value);
    }

    let response = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).expect("请求"))
        .await
        .expect("响应");

    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("读取响应体");

    (status, headers, String::from_utf8_lossy(&bytes).into_owned())
}

fn parse_message(text: &str) -> Value {
    for line in text.lines() {
        let line = line.trim();
        if let Some(data) = line.strip_prefix("data:") {
            if let Ok(value) = serde_json::from_str::<Value>(data.trim()) {
                return value;
            }
        }
        if line.starts_with('{') {
            if let Ok(value) = serde_json::from_str::<Value>(line) {
                return value;
            }
        }
    }
    panic!("无法解析 MCP 响应: {text}");
}

fn initialize_body() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": {"name": "ecosystem-test", "version": "0"}
        }
    })
}

#[tokio::test]
async fn initialize_and_list_tools_with_contract_token() {
    let dir = tempfile::tempdir().expect("临时目录");
    let paths = DataPaths::from_data_root(dir.path());
    paths.ensure_layout().expect("创建布局");

    let token = ecosystem::ensure_token(&paths, 18101, "1.3.0").expect("写约定文件");
    let app = router_with_auth(
        runtime(&paths),
        Auth::from_file(ecosystem::file_path(&paths)),
    );

    let (status, headers, text) = post(
        &app,
        &token,
        None,
        &[("x-xiaoyao-account-id", "openid-test")],
        initialize_body(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "initialize 失败: {text}");
    let session = headers
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .expect("initialize 应返回 mcp-session-id");

    let (status, _, text) = post(
        &app,
        &token,
        Some(&session),
        &[("x-xiaoyao-account-id", "openid-test")],
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "tools/list 失败: {text}");
    let message = parse_message(&text);
    let tools = message["result"]["tools"].as_array().expect("工具列表");
    assert_eq!(tools.len(), 14, "账单应暴露 14 个工具");
    let list_bills = tools
        .iter()
        .find(|tool| tool["name"] == "list_bills")
        .expect("list_bills");
    assert_eq!(list_bills["annotations"]["readOnlyHint"], json!(true));
}

#[tokio::test]
async fn wrong_token_is_rejected_with_localized_message() {
    let dir = tempfile::tempdir().expect("临时目录");
    let paths = DataPaths::from_data_root(dir.path());
    paths.ensure_layout().expect("创建布局");
    ecosystem::ensure_token(&paths, 18101, "1.3.0").expect("写约定文件");
    let app = router_with_auth(
        runtime(&paths),
        Auth::from_file(ecosystem::file_path(&paths)),
    );

    let (status, _, text) = post(&app, "deadbeef", None, &[], initialize_body()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(text.contains("没有允许这次调用"), "中文文案: {text}");

    let (status, _, text) = post(
        &app,
        "deadbeef",
        None,
        &[("accept-language", "en-US,en;q=0.9")],
        initialize_body(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(text.contains("did not allow this call"), "英文文案: {text}");
}

#[tokio::test]
async fn rotate_takes_effect_on_next_request() {
    let dir = tempfile::tempdir().expect("临时目录");
    let paths = DataPaths::from_data_root(dir.path());
    paths.ensure_layout().expect("创建布局");

    let first = ecosystem::ensure_token(&paths, 18101, "1.3.0").expect("写约定文件");
    let app = router_with_auth(
        runtime(&paths),
        Auth::from_file(ecosystem::file_path(&paths)),
    );

    let (status, _, _) = post(&app, &first, None, &[], initialize_body()).await;
    assert_eq!(status, StatusCode::OK);

    // 应用里点「重新生成密钥」：约定文件换 token，服务不重启
    let rotated = ecosystem::rotate_token(&paths, 18101, "1.3.0").expect("轮换");

    let (status, _, _) = post(&app, &first, None, &[], initialize_body()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "旧 token 应立即失效");

    let (status, _, text) = post(&app, &rotated, None, &[], initialize_body()).await;
    assert_eq!(status, StatusCode::OK, "新 token 应直接生效: {text}");
}

#[tokio::test]
async fn removing_contract_rejects_everything() {
    let dir = tempfile::tempdir().expect("临时目录");
    let paths = DataPaths::from_data_root(dir.path());
    paths.ensure_layout().expect("创建布局");
    let token = ecosystem::ensure_token(&paths, 18101, "1.3.0").expect("写约定文件");
    let app = router_with_auth(
        runtime(&paths),
        Auth::from_file(ecosystem::file_path(&paths)),
    );

    ecosystem::remove(&paths).expect("删除约定文件");
    let (status, _, _) = post(&app, &token, None, &[], initialize_body()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "未允许时一切都拒绝");
}
