use webr::prelude::*;

use crate::service::ChatService;

#[derive(serde::Deserialize)]
pub struct SendMessageRequest {
    username: String,
    content: String,
}

#[controller]
pub struct ChatController {
    chat_service: Inject<ChatService>,
}

#[controller]
impl ChatController {
    #[get("/")]
    async fn index(&self) -> axum::response::Html<&'static str> {
        axum::response::Html(include_str!("../../index.html"))
    }

    #[get("/api/chat/sse")]
    async fn sse(&self) -> SseResponse {
        self.chat_service.subscribe()
    }

    #[post("/api/chat/send")]
    async fn send(
        &self,
        webr::Json(body): webr::Json<SendMessageRequest>,
    ) -> webr::Result<webr::Json<crate::db::Message>> {
        let msg = self
            .chat_service
            .send_message(&body.username, &body.content)
            .await?;
        Ok(webr::Json(msg))
    }

    #[get("/api/chat/history")]
    async fn history(&self) -> webr::Result<webr::Json<Vec<crate::db::Message>>> {
        let messages = self.chat_service.get_history().await?;
        Ok(webr::Json(messages))
    }
}
