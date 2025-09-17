// 1.4 CodeChallange
// 生成 code_challenge
// 存放code_challenge_value和code_challenge_verifier
use rand::{Rng, RngCore};
use sha2::{Sha256, Digest};
use base64::{engine::general_purpose::URL_SAFE, Engine};

use crate::db::{db_insert::db_insert, db_select::db_select};

#[derive(Debug)]
pub struct code_challenge{
    pub value: String,
    pub method: String,
    pub verifier: String
}

impl code_challenge{
    pub async fn new() -> Self{
        // 尝试从数据库读出,有则直接返回,没有则生成新的
        if let Ok(config) = db_select("code_challenge_value").await {
            let mut code_challenge_structure = code_challenge{
                value: String::new(),
                method: String::new(),
                verifier: String::new()
            };
            code_challenge_structure.value = config.value;
            code_challenge_structure.method = "S256".to_string();
            code_challenge_structure.verifier = db_select("code_challenge_verifier").await.unwrap().value;
            return code_challenge_structure;
        }
        
        // 生成32字节的伪随机字节序列
        let mut code_verifier_bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut code_verifier_bytes);
        
        // 转换为base64url编码（无填充）
        let code_verifier = URL_SAFE.encode(&code_verifier_bytes);
        
        // --- 核心修改在这里 ---
        // 使用SHA-256哈希算法对原始字节序列进行哈希运算
        let mut hasher = Sha256::new();
        hasher.update(&code_verifier_bytes); // <--- 将 code_verifier.as_bytes() 改为 &code_verifier_bytes
        let code_challenge_bytes = hasher.finalize();
        
        // 将哈希结果转换为base64url编码
        let code_challenge = URL_SAFE.encode(&code_challenge_bytes);
        
        println!("Code Verifier: {}", code_verifier);
        println!("Code Challenge: {}", code_challenge);
    
        //写入数据库
        db_insert("code_challenge_value", &code_challenge).await.unwrap();
        db_insert("code_challenge_method", "S256").await.unwrap();
        db_insert("code_challenge_verifier", &code_verifier).await.unwrap();
    
        return code_challenge{
            value: code_challenge,
            method: "S256".to_string(),
            verifier: code_verifier
        };
    }
}