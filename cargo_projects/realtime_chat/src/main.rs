mod chat;
mod models;
mod storage;

use axum::{
    extract::{Query, State, ws::WebSocketUpgrade},
    response::IntoResponse,
    routing::get,
    Router,
};
use std::collections::HashMap;
use std::sync::Arc;
use storage::load_messages;

#[tokio::main]
async fn main() {
    let store = load_messages();

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(store);

    println!("🚀 Chat server running at ws://localhost:3000/ws?user=name");
    axum::Server::bind(&"0.0.0.0:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<HashMap<String, String>>,
    State(store): State<Arc<std::sync::Mutex<Vec<models::ChatMessage>>>>,
) -> impl IntoResponse {
    let user = params.get("user").cloned().unwrap_or("guest".into());
    ws.on_upgrade(move |socket| chat::handle_socket(socket, user, store))
}
