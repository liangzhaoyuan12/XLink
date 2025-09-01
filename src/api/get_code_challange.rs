use rand::{Rng, RngCore};
use sha2::{Sha256, Digest};
use base64::{engine::general_purpose::URL_SAFE, Engine};

#[derive(Debug)]
pub struct code_challenge{
    value: String,
    method: String,
    verifier: String
}

impl code_challenge{
    pub fn new() -> Self{
    // 生成32字节的伪随机字节序列
    let mut code_verifier_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut code_verifier_bytes);
    
    // 转换为base64url编码（无填充）
    let code_verifier = URL_SAFE.encode(&code_verifier_bytes);
    
    // 使用SHA-256哈希算法对code_verifier进行哈希运算
    let mut hasher = Sha256::new();
    hasher.update(code_verifier.as_bytes());
    let code_challenge_bytes = hasher.finalize();
    
    // 将哈希结果转换为base64url编码
    let code_challenge = URL_SAFE.encode(&code_challenge_bytes);
    
    println!("Code Verifier: {}", code_verifier);
    println!("Code Challenge: {}", code_challenge);

    return code_challenge{
        value: code_challenge,
        method: "S256".to_string(),
        verifier: code_verifier
    };
    }
}

