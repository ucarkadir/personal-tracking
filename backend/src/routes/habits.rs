use crate::{
    database::AppState,
    middleware::auth::AuthUser,
};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use bson::{doc, oid::ObjectId, Document};
use chrono::Utc;
use futures_util::stream::StreamExt;
use serde::Deserialize;
use serde_json::json;
use shared::models::Habit;

pub fn habit_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_habits))
        .route("/", post(create_habit))
        .route("/:id", get(get_habit))
        .route("/:id", put(update_habit))
        .route("/:id", delete(delete_habit))
}

#[derive(Debug, Deserialize)]
pub struct CreateHabitRequest {
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(rename = "targetType", default = "default_target_type")]
    pub target_type: String,
    #[serde(rename = "targetFrequency", default = "default_target_frequency")]
    pub target_frequency: u32,
    #[serde(rename = "defaultUnit")]
    pub default_unit: Option<String>,
    #[serde(rename = "isPositive", default = "default_true")]
    pub is_positive: bool,
    #[serde(default)]
    pub order: i32,
}

fn default_target_type() -> String {
    "daily".to_string()
}
fn default_target_frequency() -> u32 {
    7
}
fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct UpdateHabitRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(rename = "targetType")]
    pub target_type: Option<String>,
    #[serde(rename = "targetFrequency")]
    pub target_frequency: Option<u32>,
    #[serde(rename = "defaultUnit")]
    pub default_unit: Option<String>,
    #[serde(rename = "isPositive")]
    pub is_positive: Option<bool>,
    #[serde(rename = "isActive")]
    pub is_active: Option<bool>,
    pub order: Option<i32>,
}

async fn list_habits(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Habit>>, (StatusCode, Json<serde_json::Value>)> {
    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);

    let find_options = mongodb::options::FindOptions::builder()
        .sort(doc! { "order": 1, "createdAt": 1 })
        .build();

    let mut cursor = habits_col.find(doc! {}).with_options(find_options).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Alışkanlıklar getirilemedi: {}", e) })),
        )
    })?;

    let mut habits = Vec::new();
    while let Some(Ok(doc)) = cursor.next().await {
        if let Ok(habit) = bson_to_habit(doc) {
            habits.push(habit);
        }
    }

    Ok(Json(habits))
}

async fn get_habit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Habit>, (StatusCode, Json<serde_json::Value>)> {
    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);
    let oid = ObjectId::parse_str(&id).map_err(|_| {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" })))
    })?;

    let doc = habits_col
        .find_one(doc! { "_id": oid })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    match doc {
        Some(d) => Ok(Json(bson_to_habit(d).map_err(|e| {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e })))
        })?)),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "error": "Alışkanlık bulunamadı" })))),
    }
}

async fn create_habit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateHabitRequest>,
) -> Result<(StatusCode, Json<Habit>), (StatusCode, Json<serde_json::Value>)> {
    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);

    let now = bson::DateTime::now();
    let mut new_doc = doc! {
        "name": &payload.name,
        "targetType": &payload.target_type,
        "targetFrequency": payload.target_frequency as i64,
        "isPositive": payload.is_positive,
        "isActive": true,
        "order": payload.order as i64,
        "createdAt": now,
        "updatedAt": now,
    };

    if let Some(ref desc) = payload.description {
        new_doc.insert("description", desc);
    }
    if let Some(ref cat) = payload.category {
        new_doc.insert("category", cat);
    }
    if let Some(ref unit) = payload.default_unit {
        new_doc.insert("defaultUnit", unit);
    }

    let insert_res = habits_col
        .insert_one(new_doc)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let id = insert_res.inserted_id.as_object_id().map(|o| o.to_hex());

    Ok((
        StatusCode::CREATED,
        Json(Habit {
            id,
            name: payload.name,
            description: payload.description,
            category: payload.category,
            target_type: payload.target_type,
            target_frequency: payload.target_frequency,
            default_unit: payload.default_unit,
            is_positive: payload.is_positive,
            is_active: true,
            order: payload.order,
            created_at: Some(Utc::now()),
            updated_at: Some(Utc::now()),
        }),
    ))
}

async fn update_habit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateHabitRequest>,
) -> Result<Json<Habit>, (StatusCode, Json<serde_json::Value>)> {
    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);
    let oid = ObjectId::parse_str(&id).map_err(|_| {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" })))
    })?;

    let mut update_doc = doc! {
        "updatedAt": bson::DateTime::now(),
    };

    if let Some(ref name) = payload.name {
        update_doc.insert("name", name);
    }
    if let Some(ref desc) = payload.description {
        update_doc.insert("description", desc);
    }
    if let Some(ref cat) = payload.category {
        update_doc.insert("category", cat);
    }
    if let Some(ref tt) = payload.target_type {
        update_doc.insert("targetType", tt);
    }
    if let Some(tf) = payload.target_frequency {
        update_doc.insert("targetFrequency", tf as i64);
    }
    if let Some(ref unit) = payload.default_unit {
        update_doc.insert("defaultUnit", unit);
    }
    if let Some(pos) = payload.is_positive {
        update_doc.insert("isPositive", pos);
    }
    if let Some(act) = payload.is_active {
        update_doc.insert("isActive", act);
    }
    if let Some(ord) = payload.order {
        update_doc.insert("order", ord as i64);
    }

    habits_col
        .update_one(doc! { "_id": oid }, doc! { "$set": update_doc })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let updated = habits_col
        .find_one(doc! { "_id": oid })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?
        .unwrap();

    Ok(Json(bson_to_habit(updated).map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e })))
    })?))
}

async fn delete_habit(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);
    let oid = match ObjectId::parse_str(&id) {
        Ok(o) => o,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" }))),
    };

    match habits_col.delete_one(doc! { "_id": oid }).await {
        Ok(res) if res.deleted_count > 0 => (StatusCode::OK, Json(json!({ "success": true }))),
        Ok(_) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Alışkanlık bulunamadı" }))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        ),
    }
}

pub fn bson_to_habit(doc: Document) -> Result<Habit, String> {
    let id = doc.get_object_id("_id").ok().map(|o| o.to_hex());
    let name = doc.get_str("name").unwrap_or_default().to_string();
    let description = doc.get_str("description").ok().map(String::from);
    let category = doc.get_str("category").ok().map(String::from);
    let target_type = doc.get_str("targetType").unwrap_or("daily").to_string();
    let target_frequency = doc.get_i64("targetFrequency").unwrap_or(7) as u32;
    let default_unit = doc.get_str("defaultUnit").ok().map(String::from);
    let is_positive = doc.get_bool("isPositive").unwrap_or(true);
    let is_active = doc.get_bool("isActive").unwrap_or(true);
    let order = doc.get_i64("order").unwrap_or(0) as i32;

    let created_at = doc
        .get_datetime("createdAt")
        .ok()
        .map(|dt| chrono::DateTime::<Utc>::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default());
    let updated_at = doc
        .get_datetime("updatedAt")
        .ok()
        .map(|dt| chrono::DateTime::<Utc>::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default());

    Ok(Habit {
        id,
        name,
        description,
        category,
        target_type,
        target_frequency,
        default_unit,
        is_positive,
        is_active,
        order,
        created_at,
        updated_at,
    })
}
