use rusqlite::{params,Connection,Result};
use serde::{Serialize,Deserialize};
use std::path::{Path,PathBuf};
use std::env;
use std::error::Error;
use std::fs;

use super::*;

pub fn db_init() -> Result<Connection,Box<dyn Error>>{

    let db_path = env::current_exe()?.parent().unwrap().to_path_buf();
    let db_path = db_path.join("data").join("app.db");

    if(!db_path.parent().unwrap().exists())
    {
        fs::create_dir_all(db_path.clone().parent().unwrap()).unwrap();
    }

    let mut conn = Connection::open(db_path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS config (
            key TEXT PRIMARY KEY,
            value TEXT
        )",
        [],
    )?;
    return Ok(conn);
}