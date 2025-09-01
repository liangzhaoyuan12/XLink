use rusqlite::{params, Connection, Result};

use crate::db::db_init::db_init;

use super::*;

pub fn db_select(key: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let conn = db_init().unwrap();
    let mut statement = conn.prepare("SELECT * FROM config WHERE key = ?1")?;
    let mut config_iter = statement.query_map(params![key], |row|{
        Ok(Config{
            key: row.get(0)?,
            value: row.get(1)?,
        })
    })?;

    // 只取第一个数据，因为key是主键，不会有多个数据
    let config = config_iter.next().ok_or("key doesn't exist")?.unwrap();
    return Ok(config);
}
