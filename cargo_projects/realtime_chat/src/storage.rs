use crate::models::ChatMessage;
use std::fs;
use std::sync::{Arc, Mutex};

const FILE: &str = "messages.json";

pub type MessageStore = Arc<Mutex<Vec<ChatMessage>>>;

pub fn load_messages() -> MessageStore {
    let data = fs::read_to_string(FILE).unwrap_or("[]".into());
    let messages: Vec<ChatMessage> = serde_json::from_str(&data).unwrap_or_default();
    Arc::new(Mutex::new(messages))
}

pub fn save_messages(store: &MessageStore) {
    let data = serde_json::to_string_pretty(&*store.lock().unwrap()).unwrap();
    fs::write(FILE, data).unwrap();
}
