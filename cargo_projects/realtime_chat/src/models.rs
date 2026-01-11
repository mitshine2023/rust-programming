use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub from: String,
    pub to: Option<String>, // None = public chat
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Clone)]
pub struct User {
    pub username: String,
    pub last_seen: DateTime<Utc>,
}
