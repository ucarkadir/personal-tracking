use crate::{database::AppState, middleware::auth::AuthUser};
use axum::{
    extract::State,
    http::StatusCode,
    routing::{get, put},
    Json, Router,
};
use bson::{doc, Document};
use serde::Deserialize;
use serde_json::json;
use shared::models::AppSettings;

pub fn settings_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_settings))
        .route("/", put(update_settings))
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsRequest {
    #[serde(rename = "personalScoreWeight")]
    pub personal_score_weight: f64,
    #[serde(rename = "chatgptScoreWeight")]
    pub chatgpt_score_weight: f64,
}

async fn get_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<AppSettings>, (StatusCode, Json<serde_json::Value>)> {
    let settings_col = state.db.collection::<Document>("settings");
    let doc = settings_col
        .find_one(doc! { "_id": "app_settings" })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    if let Some(d) = doc {
        Ok(Json(AppSettings {
            personal_score_weight: d.get_f64("personalScoreWeight").unwrap_or(0.5),
            chatgpt_score_weight: d.get_f64("chatgptScoreWeight").unwrap_or(0.5),
        }))
    } else {
        Ok(Json(AppSettings::default()))
    }
}

async fn update_settings(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingsRequest>,
) -> Result<Json<AppSettings>, (StatusCode, Json<serde_json::Value>)> {
    let settings_col = state.db.collection::<Document>("settings");

    let doc = doc! {
        "$set": {
            "personalScoreWeight": payload.personal_score_weight,
            "chatgptScoreWeight": payload.chatgpt_score_weight,
            "updatedAt": bson::DateTime::now(),
        }
    };

    let options = mongodb::options::UpdateOptions::builder().upsert(true).build();
    settings_col
        .update_one(doc! { "_id": "app_settings" }, doc)
        .with_options(options)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    Ok(Json(AppSettings {
        personal_score_weight: payload.personal_score_weight,
        chatgpt_score_weight: payload.chatgpt_score_weight,
    }))
}
