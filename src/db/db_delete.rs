use crate::db::db_init::db_init;
use anyhow::Result;
use tracing::info;

pub async fn db_delete(key: &str) -> Result<()> {
    info!(key = %key, "db_delete 入口");
    let db_pool = db_init().await;
    let mut tx = db_pool.begin().await?;

    sqlx::query("delete from config where key = ?")
        .bind(key)
        .execute(&mut *tx)
        .await?;
    return Ok(());
}
pub async fn db_delete_all() -> Result<()>{
    info!("db_delete_all 入口");
    let db_pool = db_init().await;
    sqlx::query("DELETE FROM config")
        .execute(&*db_pool)
        .await?;
    return Ok(());
}