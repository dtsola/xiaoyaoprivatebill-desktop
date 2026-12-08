//! 约定文件契约测试：token 生成、落盘、轮换与删除。
//!
//! 2026-12-08（小遥Claw 集成）起 token 不再单独写 `mcp_token` 文件，
//! 只存在于 `xiaoyao-ecosystem/xiaoyaoprivatebill.json`。

use bill_core::DataPaths;
use bill_mcp::ecosystem::{ensure_token, file_path, read, remove, rotate_token};

fn setup() -> (tempfile::TempDir, DataPaths) {
    let dir = tempfile::tempdir().expect("临时目录");
    let paths = DataPaths::from_data_root(dir.path());
    paths.ensure_layout().expect("创建布局");
    (dir, paths)
}

#[test]
fn ensure_token_creates_64_hex_chars() {
    let (_dir, paths) = setup();
    let token = ensure_token(&paths, 18101, "1.3.0").expect("生成 Token");

    assert_eq!(token.len(), 64, "32 字节随机数应为 64 位十六进制");
    assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(read(&paths).expect("文件").token, token);
}

#[test]
fn contract_file_lives_in_shared_ecosystem_dir() {
    let (_dir, paths) = setup();
    ensure_token(&paths, 18101, "1.3.0").expect("生成 Token");

    let path = file_path(&paths);
    assert!(path.ends_with("xiaoyao-ecosystem/xiaoyaoprivatebill.json"));
    assert_eq!(
        read(&paths).expect("文件").mcp_url,
        "http://127.0.0.1:18101/mcp"
    );
    assert!(read(&paths).expect("文件").allowed);
}

#[test]
fn ensure_token_is_stable_across_calls() {
    let (_dir, paths) = setup();
    let first = ensure_token(&paths, 18101, "1.3.0").expect("首次");
    let second = ensure_token(&paths, 18101, "1.3.0").expect("再次");

    assert_eq!(first, second, "已有 Token 不得被覆盖");
}

#[test]
fn ensure_token_refreshes_metadata_but_keeps_token() {
    let (_dir, paths) = setup();
    let token = rotate_token(&paths, 18101, "1.2.0").expect("先写一份");

    // 升级后端口 / 版本都变了：token 保持不变，其它字段刷新
    let again = ensure_token(&paths, 18200, "1.3.0").expect("刷新");
    assert_eq!(again, token);

    let contract = read(&paths).expect("文件");
    assert_eq!(contract.version, "1.3.0");
    assert_eq!(contract.mcp_url, "http://127.0.0.1:18200/mcp");
    assert!(contract.allowed);
}


#[test]
fn rotate_token_replaces_value() {
    let (_dir, paths) = setup();
    let first = ensure_token(&paths, 18101, "1.3.0").expect("首次");
    let rotated = rotate_token(&paths, 18101, "1.3.0").expect("轮换");

    assert_ne!(first, rotated);
    assert_eq!(read(&paths).expect("文件").token, rotated);
}

#[test]
fn read_returns_none_when_missing_or_blank() {
    let (_dir, paths) = setup();
    assert!(read(&paths).is_none());

    let path = file_path(&paths);
    std::fs::create_dir_all(path.parent().expect("父目录")).expect("建目录");
    std::fs::write(&path, r#"{"token":"  "}"#).expect("空白 token");
    assert!(read(&paths).is_none());
}

#[test]
fn remove_deletes_contract() {
    let (_dir, paths) = setup();
    ensure_token(&paths, 18101, "1.3.0").expect("首次");
    remove(&paths).expect("删除");
    assert!(read(&paths).is_none());
}
