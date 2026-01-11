use axum::extract::ws::{Message, WebSocket};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use crate::models::ChatMessage;
use crate::storage::{MessageStore, save_messages};

pub async fn handle_socket(mut socket: WebSocket, username: String, store: MessageStore) {
    // Send previous messages
    for msg in store.lock().unwrap().iter() {
        socket.send(Message::Text(serde_json::to_string(msg).unwrap())).await.ok();
    }

    while let Some(Ok(Message::Text(text))) = socket.next().await {
        let chat = ChatMessage {
            from: username.clone(),
            to: None,
            message: text,
            timestamp: Utc::now(),
        };

        store.lock().unwrap().push(chat.clone());
        save_messages(&store);

        socket
            .send(Message::Text(serde_json::to_string(&chat).unwrap()))
            .await
            .ok();
    }
}
