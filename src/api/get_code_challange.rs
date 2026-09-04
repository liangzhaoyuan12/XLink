use rand::RngCore;
use sha2::{Sha256, Digest};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};

use crate::db::{db_insert::db_insert, db_select::db_select};
use tracing::debug;

#[derive(Debug)]
pub struct CodeChallenge {
    pub value: String,
    pub method: String,
    pub verifier: String,
}

impl CodeChallenge {
    pub async fn new() -> Self {
        tracing::debug!("CodeChallenge::new: 开始生成 code challenge");
        // 尝试从数据库读取已有的 code_challenge
        if let Ok(config) = db_select("code_challenge_value").await {
            tracing::debug!("CodeChallenge: 从数据库加载已有 challenge");
            let verifier = db_select("code_challenge_verifier").await
                .expect("Failed to load code_challenge_verifier").value;
            return CodeChallenge {
                value: config.value,
                method: "S256".to_string(),
                verifier,
            };
        }

        // 生成32字节的伪随机字节序列
        let mut code_verifier_bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut code_verifier_bytes);

        // 转换为 base64url 编码（无填充）
        let code_verifier = URL_SAFE_NO_PAD.encode(&code_verifier_bytes);

        // 使用 SHA-256 对编码后的字符串进行哈希
        let mut hasher = Sha256::new();
        hasher.update(code_verifier.as_bytes()); // ✅ 关键修改点
        let code_challenge_bytes = hasher.finalize();

        // 将哈希结果转换为 base64url 编码
        let code_challenge = URL_SAFE_NO_PAD.encode(&code_challenge_bytes);

        debug!(verifier = %code_verifier, challenge = %code_challenge, "Code Challenge 已生成");

        // 写入数据库
        db_insert("code_challenge_value", &code_challenge).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save code_challenge_value"));
        db_insert("code_challenge_method", "S256").await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save code_challenge_method"));
        db_insert("code_challenge_verifier", &code_verifier).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save code_challenge_verifier"));

        CodeChallenge {
            value: code_challenge,
            method: "S256".to_string(),
            verifier: code_verifier,
        }
    }
}
