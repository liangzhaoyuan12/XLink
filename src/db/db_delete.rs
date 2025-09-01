use rusqlite::{params, Connection, Result};
use crate::db::db_init::db_init;

pub fn db_delete(key: &str) -> Result<()> {
    let mut conn = db_init().unwrap();
    let tx = conn.transaction()?;
    tx.execute("delete from config where key = ?1", params![key])?;
    tx.commit()?;
    return Ok(());
}