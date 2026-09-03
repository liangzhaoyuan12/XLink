/// 使用sqlite进行数据存储
/// 
/// 表结构
///"CREATE TABLE IF NOT EXISTS config (
///   key TEXT PRIMARY KEY,
///    value TEXT
///)",
///
/// 
pub mod db_init;
pub mod db_insert;
pub mod db_select;
pub mod db_delete;
pub mod db_cache;

#[derive(Debug)]
pub struct Config {
    pub key: String,
    pub value: String,
}