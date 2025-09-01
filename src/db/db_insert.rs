use rusqlite::{params, Connection, Result};


use crate::db::db_init::db_init;

use super::*;

pub fn db_insert(key: &str, value: &str) ->Result<()> {
    let mut conn = db_init().unwrap();
    let tx = conn.transaction()?;
    // 避免主键冲突，使用replace
    tx.execute("insert or replace into config (key, value) values (?1, ?2)",
     params![key, value])?;
    tx.commit()?;
    return Ok(());
}

// 没有开启事务
// pub fn db_insert(key: &str, value: &str) ->Result<()> {
//     let mut conn = db_init().unwrap();
//     conn.execute("insert into config (key, value) values (?1, ?2)",
//      params![key, value])?;
//     return Ok(());
// }
