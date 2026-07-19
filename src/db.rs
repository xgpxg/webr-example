use webr::prelude::*;

#[webr::entity(table = "messages")]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Message {
    #[column(pk)]
    pub id: Option<i64>,
    pub username: Option<String>,
    pub content: Option<String>,
    pub timestamp: Option<i64>,
}

pub async fn init(pool: &webr::db::DbPool) -> webr::Result<()> {
    use webr::db::sqlx;
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS messages (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL,
            content TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        )",
    )
    .execute(pool.as_sq())
    .await
    .map_err(|e| webr::Error::Database(Box::new(e)))?;
    Ok(())
}

impl Message {
    /// 按时间升序查询全部消息
    #[sql("SELECT * FROM messages ORDER BY id ASC")]
    pub async fn find_all_ordered(pool: &webr::db::DbPool) -> webr::Result<Vec<Self>> {
        unreachable!()
    }
}
