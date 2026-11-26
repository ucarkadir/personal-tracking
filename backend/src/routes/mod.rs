pub mod activities;
pub mod analytics;
pub mod auth;
pub mod habits;
pub mod settings;

use crate::database::AppState;
use axum::{response::Json, routing::get, Router};
use serde_json::{json, Value};

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health_handler))
        .nest("/api/auth", auth::auth_routes())
        .nest("/api/activities", activities::activity_routes())
        .nest("/api/habits", habits::habit_routes())
        .nest("/api/dashboard", analytics::analytics_routes())
        .nest("/api/analytics", analytics::analytics_routes())
        .nest("/api/settings", settings::settings_routes())
        .with_state(state)
}

async fn health_handler() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "personal-tracking-backend",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}
