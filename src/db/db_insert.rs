use anyhow::Result;

use crate::db::db_init::db_init;



pub async fn db_insert(key: &str, value: &str) ->Result<()> {
    let db_pool = db_init().await;
    let mut tx = db_pool.begin().await?; // 开启事务
    sqlx::query("insert or replace into config (key, value) values (?, ?)")
        .bind(key)
        .bind(value)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?; // 提交事务
    Ok(())
}

/// 批量插入/更新，单事务完成
pub async fn db_insert_batch(pairs: &[(&str, &str)]) -> Result<()> {
    let db_pool = db_init().await;
    let mut tx = db_pool.begin().await?;
    for (key, value) in pairs {
        sqlx::query("insert or replace into config (key, value) values (?, ?)")
            .bind(key)
            .bind(value)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}
