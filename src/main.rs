mod api;
mod init;
mod service;
mod entity;

use webr::prelude::*;

use crate::service::ChatRoom;

#[webr::main]
async fn main(app: &mut AppBuilder) -> Result<()> {
    let pool = app.context().resolve::<db::DbPool>()?;
    init::init_db(&pool).await?;

    let (tx, _) = tokio::sync::broadcast::channel(100);
    app.provide(ChatRoom { tx })?;

    Ok(())
}