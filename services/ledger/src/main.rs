use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "ledger" }))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(health));

    // Bind to localhost only. The ledger must never be reachable from the internet.
    let addr = "127.0.0.1:4000";
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("could not bind to address");

    println!("ledger listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error");
}
