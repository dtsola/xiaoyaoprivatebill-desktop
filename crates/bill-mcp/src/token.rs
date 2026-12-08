//! Token 生成与短 ID。
//!
//! 2026-12-08（小遥Claw 集成）起，**不再单独写 `mcp_token` 文件**：token 只
//! 存在于约定文件里（见 [`crate::ecosystem`]）。这里只留随机数生成。
//!
//! Token 不得进入日志、审计或错误信息。

/// Token 随机字节数；十六进制表示后固定 64 字符。
pub const TOKEN_BYTES: usize = 32;

const HEX: [u8; 16] = *b"0123456789abcdef";

/// 生成 16 位十六进制短 ID，用于审计 `request_id`。
pub fn short_id() -> String {
    let mut bytes = [0u8; 8];
    if getrandom::fill(&mut bytes).is_err() {
        return "0000000000000000".to_owned();
    }
    let mut id = String::with_capacity(16);
    for byte in bytes {
        id.push(HEX[(byte >> 4) as usize] as char);
        id.push(HEX[(byte & 0x0f) as usize] as char);
    }
    id
}

/// 生成 64 位十六进制 token（32 字节随机数）。
pub(crate) fn random_hex() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; TOKEN_BYTES];
    getrandom::fill(&mut bytes)?;
    let mut token = String::with_capacity(TOKEN_BYTES * 2);
    for byte in bytes {
        token.push(HEX[(byte >> 4) as usize] as char);
        token.push(HEX[(byte & 0x0f) as usize] as char);
    }
    Ok(token)
}
