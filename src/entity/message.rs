use webr::sql;

#[webr::entity(table = "messages")]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Message {
    #[column(pk)]
    pub id: Option<i64>,
    pub username: Option<String>,
    pub content: Option<String>,
    pub timestamp: Option<i64>,
}


impl Message {
    /// 按时间升序查询全部消息
    #[sql("SELECT * FROM messages ORDER BY id ASC")]
    pub async fn find_all_ordered(pool: &webr::db::DbPool) -> webr::Result<Vec<Self>> {
        unreachable!()
    }
}