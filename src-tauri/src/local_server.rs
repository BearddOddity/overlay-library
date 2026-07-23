// Minimal standalone local server for serving overlay HTML to OBS/Meld as a
// browser source, plus live-data updates for data-bound fields.
//
// StreamerSuite's integrated version serves this through StatusForge's
// existing widget/OAuth server (127.0.0.1:53735, server.rs) instead of a
// second server. This standalone build has no StatusForge to piggyback on,
// so it runs its own minimal equivalent on its own port: just the two
// routes overlay_manager.rs's generated HTML actually needs
// (/custom-overlay/{token}/{file}, /data-ws) — none of server.rs's other
// unrelated routes (StatusForge widgets, OAuth callbacks, chat).
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tokio::sync::broadcast;

pub const OVERLAY_SERVER_PORT: u16 = 61850;

static ALERT_TX: OnceLock<broadcast::Sender<Value>> = OnceLock::new();
static OVERLAY_DATA: OnceLock<Mutex<HashMap<String, Value>>> = OnceLock::new();

fn alert_tx() -> &'static broadcast::Sender<Value> {
    ALERT_TX.get_or_init(|| broadcast::channel(32).0)
}
fn overlay_data() -> &'static Mutex<HashMap<String, Value>> {
    OVERLAY_DATA.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn push_alert_event(event: Value) {
    let _ = alert_tx().send(event);
}

pub fn publish_overlay_data(key: String, value: Value) {
    overlay_data().lock().unwrap().insert(key, value);
    let snapshot = Value::Object(overlay_data().lock().unwrap().clone().into_iter().collect());
    let _ = alert_tx().send(snapshot);
}

pub fn overlay_data_keys() -> Vec<String> {
    overlay_data().lock().unwrap().keys().cloned().collect()
}

#[derive(Clone)]
struct ServerState {
    base_dir: std::path::PathBuf,
    token: String,
}

async fn custom_overlay_handler(
    State(state): State<ServerState>,
    Path((token, file)): Path<(String, String)>,
) -> Response {
    if token != state.token {
        return (axum::http::StatusCode::FORBIDDEN, "invalid token").into_response();
    }
    let path = state.base_dir.join("overlays").join("custom").join(&file);
    let Ok(canonical) = std::fs::canonicalize(&path) else {
        return (axum::http::StatusCode::NOT_FOUND, "not found").into_response();
    };
    let Ok(base_canonical) = std::fs::canonicalize(state.base_dir.join("overlays").join("custom")) else {
        return (axum::http::StatusCode::NOT_FOUND, "not found").into_response();
    };
    if !canonical.starts_with(&base_canonical) {
        return (axum::http::StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    match std::fs::read_to_string(&canonical) {
        Ok(html) => ([("content-type", "text/html; charset=utf-8")], html).into_response(),
        Err(_) => (axum::http::StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

async fn data_ws_handler(
    State(state): State<ServerState>,
    Query(params): Query<HashMap<String, String>>,
    ws: WebSocketUpgrade,
) -> Response {
    if params.get("token") != Some(&state.token) {
        return (axum::http::StatusCode::FORBIDDEN, "invalid token").into_response();
    }
    ws.on_upgrade(handle_data_ws)
}

async fn handle_data_ws(mut socket: WebSocket) {
    let snapshot = Value::Object(overlay_data().lock().unwrap().clone().into_iter().collect());
    if socket
        .send(Message::Text(snapshot.to_string().into()))
        .await
        .is_err()
    {
        return;
    }
    let mut rx = alert_tx().subscribe();
    while let Ok(event) = rx.recv().await {
        if socket
            .send(Message::Text(event.to_string().into()))
            .await
            .is_err()
        {
            break;
        }
    }
}

pub async fn start(base_dir: std::path::PathBuf, token: String) {
    let state = ServerState { base_dir, token };
    let app = Router::new()
        .route("/custom-overlay/{token}/{file}", get(custom_overlay_handler))
        .route("/data-ws", get(data_ws_handler))
        .with_state(state);

    let addr = format!("127.0.0.1:{OVERLAY_SERVER_PORT}");
    match tokio::net::TcpListener::bind(&addr).await {
        Ok(listener) => {
            let _ = axum::serve(listener, app).await;
        }
        Err(e) => log::error!("[overlay-library] couldn't bind local server on {addr}: {e}"),
    }
}

pub fn overlay_token(app_data_dir: &std::path::Path) -> String {
    let path = app_data_dir.join("overlay_token.txt");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim().to_string();
        if !trimmed.is_empty() {
            return trimmed;
        }
    }
    let token = generate_token();
    let _ = std::fs::create_dir_all(app_data_dir);
    let _ = std::fs::write(&path, &token);
    token
}

fn generate_token() -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..22).map(|_| CHARS[rng.random_range(0..CHARS.len())] as char).collect()
}
