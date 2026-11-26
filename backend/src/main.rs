mod config;
mod database;
mod middleware;
mod routes;

use config::Config;
use database::{init_db, AppState};
use routes::app_router;
use std::net::SocketAddr;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    info!("Starting Personal Tracking Backend with config for port {}", config.port);

    // Initialize MongoDB
    let db = match init_db(&config).await {
        Ok(database) => database,
        Err(e) => {
            tracing::warn!("Warning: Could not connect to MongoDB on startup ({e}). Continuing so server can serve health checks...");
            // Create fallback mock/empty client or retry in background
            let client = mongodb::Client::with_uri_str(&config.mongodb_uri).await?;
            client.database(&config.db_name)
        }
    };

    let state = AppState {
        db,
        config: config.clone(),
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = app_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    info!("🚀 Server running and listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
