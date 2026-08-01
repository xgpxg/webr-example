pub async fn init_db(pool: &webr::db::DbPool) -> webr::Result<()> {
    pool.execute(
        "CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL,
            content TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        )",
        |b| b
    )
    .await
    .map_err(|e| webr::Error::Database(Box::new(e)))?;
    Ok(())
}

