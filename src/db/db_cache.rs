use anyhow::Result;
use chrono::{DateTime, Utc};
use std::str::FromStr;

use crate::db::db_select::db_select;

/// 检查缓存的 token 是否有效（未过期）
/// 返回 Some(value) 如果缓存有效，None 如果需要刷新
pub async fn check_cache_valid(key: &str, not_after_key: &str) -> Option<String> {
    if let Ok(not_after_str) = db_select(not_after_key).await {
        if let Ok(not_after) = DateTime::<Utc>::from_str(&not_after_str.value) {
            if Utc::now() < not_after {
                if let Ok(cached) = db_select(key).await {
                    tracing::debug!(key = key, "cache hit, token not expired");
                    return Some(cached.value);
                }
            }
        }
    }
    None
}
