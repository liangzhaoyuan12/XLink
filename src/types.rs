use serde::{Serialize, Deserialize};

/// 共享的 ProofKey 结构体
/// 用于 Microsoft Xbox Live 认证流程中的 JWT 签名
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProofKey {
    #[serde(rename = "use")]
    pub key_use: String,
    pub alg: String,
    pub kty: String,
    pub crv: String,
    pub x: String,
    pub y: String,
}
