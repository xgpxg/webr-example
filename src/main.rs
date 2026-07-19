mod api;
mod db;
mod service;

use webr::prelude::*;

use crate::service::ChatRoom;

#[webr::main]
async fn main(app: &mut AppBuilder) -> Result<()> {
    let pool = app.context().resolve::<webr::db::DbPool>()?;
    db::init(&pool).await?;

    let (tx, _) = tokio::sync::broadcast::channel(100);
    app.provide(ChatRoom { tx })?;

    Ok(())
}