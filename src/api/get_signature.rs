// 1.2 数字签名(signature)
// 对请求进行签名
use std::{io::Write, time::SystemTime};
use ecdsa::Signature;
use p256::ecdsa::signature::Signer;
use p256::NistP256;
use super::*;
use url::Url;
use crate::api::get_jwt::jwt_instance;

use super::get_jwt::jwt;
// 获得windows时间戳
fn get_windows_timestamp() -> u64 {
    let now = SystemTime::now();
    let duration_since_unix_epoch = now.duration_since(std::time::UNIX_EPOCH).unwrap();
    let windows_epoch_offset_seconds: u64 = 11644473600;
    
    // 将秒转换为 100 纳秒的单位 (1秒 = 10,000,000 * 100纳秒)
    (duration_since_unix_epoch.as_secs() + windows_epoch_offset_seconds) * 10_000_000
}
// 获得签名(base64url)
/**
 * @description: 获得签名(base64url)
 * @param {String} url 请求地址
 * @param {String} authorization_token 获取的sisu_token
 * @param {String} payload 请求体
 */
pub fn get_signature(url: &str, authorization_token: &str, payload: &str) -> String {
    let timestamp = get_windows_timestamp();
    let url_parsed = Url::parse(url).unwrap();
    let path_and_query = url_parsed.path();

    // 计算缓冲区大小：1 + 1 + 8 + 1 + 4 + 1 + path + 1 + auth + 1 + payload + 1
    let mut buf = Vec::with_capacity(5 + 9 + 5 + path_and_query.len() + 1 + authorization_token.len() + 1 + payload.len() + 1);
    
    // 写入版本和保留字节
    buf.write_all(&1u32.to_be_bytes()).unwrap(); // version (4字节)
    buf.write_all(&0u8.to_be_bytes()).unwrap(); // reserved (1字节)
    buf.write_all(&timestamp.to_be_bytes()).unwrap(); // timestamp (8字节)
    buf.write_all(&0u8.to_be_bytes()).unwrap(); // reserved (1字节)
    
    // 写入方法
    buf.write_all(b"POST").unwrap();
    buf.write_all(&0u8.to_be_bytes()).unwrap();
    
    // 写入路径
    buf.write_all(path_and_query.as_bytes()).unwrap();
    buf.write_all(&0u8.to_be_bytes()).unwrap();
    
    // 写入授权令牌
    buf.write_all(authorization_token.as_bytes()).unwrap();
    buf.write_all(&0u8.to_be_bytes()).unwrap();
    
    // 写入payload
    buf.write_all(payload.as_bytes()).unwrap();
    buf.write_all(&0u8.to_be_bytes()).unwrap();

    // 使用私钥签名
    let signature: Signature<NistP256> = jwt_instance.signing_key.sign(&buf);
    let signature_bytes = signature.to_bytes();
    
    // 构建最终头部
    let mut header = Vec::with_capacity(4 + 8 + signature_bytes.len());
    
    // 写入头部版本
    header.write_all(&1u32.to_be_bytes()).unwrap();
    
    // 写入时间戳
    header.write_all(&timestamp.to_be_bytes()).unwrap();
    
    // 写入签名
    header.write_all(&signature_bytes).unwrap();

    // Base64编码
    URL_SAFE.encode(header)
}