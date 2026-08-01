use std::time::{SystemTime, UNIX_EPOCH};
use webr::prelude::*;

use tokio::sync::broadcast;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;

use crate::entity::message::Message;

/// SSE broadcast channel holder. Registered as a DI component.
pub struct ChatRoom {
    pub tx: broadcast::Sender<String>,
}

impl Clone for ChatRoom {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
        }
    }
}

impl Component for ChatRoom {
    fn component_name() -> &'static str {
        "ChatRoom"
    }
}

#[component]
pub struct ChatService {
    pool: Inject<db::DbPool>,
    chat_room: Inject<ChatRoom>,
}

impl ChatService {
    pub async fn send_message(&self, username: &str, content: &str) -> Result<Message> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64;

        let msg = Message {
            id: None,
            username: Some(username.to_string()),
            content: Some(content.to_string()),
            timestamp: Some(now),
        };
        msg.save().await?;

        let json = serde_json::to_string(&msg).unwrap();
        let _ = self.chat_room.tx.send(json);

        Ok(msg)
    }

    pub async fn get_history(&self) -> Result<Vec<Message>> {
        Message::find_all_ordered(&self.pool).await
    }

    pub fn subscribe(&self) -> SseResponse {
        let rx = self.chat_room.tx.subscribe();
        let stream = BroadcastStream::new(rx).filter_map(|result| match result {
            Ok(data) => Some(SseEvent::new(data)),
            Err(_) => None,
        });
        SseResponse::new(stream).keep_alive(std::time::Duration::from_secs(15))
    }
}
