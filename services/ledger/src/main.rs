use axum::{Json, Router, extract::State, routing::get};
use serde_json::{Value, json};
use sqlx::{PgPool, postgres::PgPoolOptions};

// Axum clones the state for every request. Cloning is cheap because a PgPool is
// just a handle (an Arc inside) to one shared set of database connections.
#[derive(Clone)]
struct AppState {
    pool: PgPool,
}

// The State extractor hands this handler the shared AppState.
async fn health(State(state): State<AppState>) -> Json<Value> {
    // Keep only whether the query worked. Never return the error text to the client.
    let db_ok = sqlx::query("SELECT 1").execute(&state.pool).await.is_ok();
    let db_status = if db_ok { "ok" } else { "error" };

    Json(json!({
        "status": "ok",
        "service": "ledger",
        "db": db_status,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")?;

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    println!("connected to database");

    // This MOVES the pool into the state, so no .clone() is needed here.
    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health))
        .with_state(state);

    // Bind to localhost only. The ledger must never be reachable from the internet.
    let addr = "127.0.0.1:4000";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("ledger listening on http://{addr}");

    axum::serve(listener, app).await?;
    Ok(())
}
