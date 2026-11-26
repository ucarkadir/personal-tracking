use crate::{
    database::AppState,
    middleware::auth::{AuthUser, Claims},
};
use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use bson::{doc, Document};
use jsonwebtoken::{encode, EncodingKey, Header};
use serde_json::json;
use shared::models::{LoginRequest, LoginResponse};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(login_handler))
        .route("/me", get(me_handler))
}

async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, Json<serde_json::Value>)> {
    let users_col = state.db.collection::<Document>(&state.config.users_collection);

    let user_doc = users_col
        .find_one(doc! { "username": &payload.username })
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "Veritabanı hatası" })),
            )
        })?;

    let user_doc = match user_doc {
        Some(doc) => doc,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Kullanıcı adı veya parola hatalı" })),
            ));
        }
    };

    let password_hash = user_doc.get_str("passwordHash").unwrap_or_default();
    let is_valid = bcrypt::verify(&payload.password, password_hash).unwrap_or(false);

    if !is_valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Kullanıcı adı veya parola hatalı" })),
        ));
    }

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize;
    let exp = now + (state.config.jwt_expiration_hours as usize * 3600);

    let claims = Claims {
        sub: payload.username.clone(),
        exp,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    )
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "Jeton oluşturulamadı" })),
        )
    })?;

    Ok(Json(LoginResponse {
        token,
        username: payload.username,
    }))
}

async fn me_handler(
    auth_user: AuthUser,
) -> impl IntoResponse {
    Json(json!({
        "username": auth_user.username,
        "authenticated": true
    }))
}
