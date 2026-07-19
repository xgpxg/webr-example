mod api;
mod db;
mod service;

use webr::prelude::*;

use crate::service::ChatRoom;

#[webr::main]
async fn main(app: &mut AppBuilder) -> webr::Result<()> {
    let ds_config = app
        .config()
        .get::<webr::db::DatasourceConfig>("datasource")
        .map_err(|e| Error::Internal(e.to_string()))?;
    let pool = webr::db::DbPool::from_config(&ds_config)
        .await
        .map_err(|e| Error::Database(Box::new(e)))?;

    db::init(&pool).await?;

    webr::db::set_pool(pool.inner().clone());
    app.provide(pool)?;

    let (tx, _) = tokio::sync::broadcast::channel(100);
    app.provide(ChatRoom { tx })?;

    Ok(())
}