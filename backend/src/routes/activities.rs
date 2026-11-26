use crate::{
    database::AppState,
    middleware::auth::AuthUser,
};
use axum::{
    extract::{Path, Query, State},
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
use shared::{
    models::{Activity, AppSettings, CreateActivityRequest, UpdateActivityRequest},
    scoring::calculate_overall_score,
};

#[derive(Debug, Deserialize)]
pub struct ActivityFilterQuery {
    pub date: Option<String>,
    #[serde(rename = "startDate")]
    pub start_date: Option<String>,
    #[serde(rename = "endDate")]
    pub end_date: Option<String>,
    #[serde(rename = "habitId")]
    pub habit_id: Option<String>,
    pub limit: Option<i64>,
}

pub fn activity_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_activities))
        .route("/", post(create_activity))
        .route("/:id", get(get_activity))
        .route("/:id", put(update_activity))
        .route("/:id", delete(delete_activity))
}

async fn get_app_settings(db: &mongodb::Database) -> AppSettings {
    let settings_col = db.collection::<Document>("settings");
    if let Ok(Some(doc)) = settings_col.find_one(doc! { "_id": "app_settings" }).await {
        AppSettings {
            personal_score_weight: doc.get_f64("personalScoreWeight").unwrap_or(0.5),
            chatgpt_score_weight: doc.get_f64("chatgptScoreWeight").unwrap_or(0.5),
        }
    } else {
        AppSettings::default()
    }
}

async fn list_activities(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ActivityFilterQuery>,
) -> Result<Json<Vec<Activity>>, (StatusCode, Json<serde_json::Value>)> {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    let mut query = doc! {};

    if let Some(date) = filter.date {
        query.insert("date", date);
    } else {
        let mut date_query = doc! {};
        if let Some(start) = filter.start_date {
            date_query.insert("$gte", start);
        }
        if let Some(end) = filter.end_date {
            date_query.insert("$lte", end);
        }
        if !date_query.is_empty() {
            query.insert("date", date_query);
        }
    }

    if let Some(habit_id) = filter.habit_id {
        query.insert("habitId", habit_id);
    }

    let find_options = mongodb::options::FindOptions::builder()
        .sort(doc! { "date": -1, "createdAt": -1 })
        .limit(filter.limit.unwrap_or(1000))
        .build();

    let mut cursor = activities_col.find(query).with_options(find_options).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Sorgu hatası: {}", e) })),
        )
    })?;

    let mut results = Vec::new();
    while let Some(Ok(doc)) = cursor.next().await {
        if let Ok(activity) = bson_to_activity(doc) {
            results.push(activity);
        }
    }

    Ok(Json(results))
}

async fn get_activity(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Activity>, (StatusCode, Json<serde_json::Value>)> {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    let oid = ObjectId::parse_str(&id).map_err(|_| {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" })))
    })?;

    let doc = activities_col
        .find_one(doc! { "_id": oid })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    match doc {
        Some(d) => Ok(Json(bson_to_activity(d).map_err(|e| {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e })))
        })?)),
        None => Err((StatusCode::NOT_FOUND, Json(json!({ "error": "Kayıt bulunamadı" })))),
    }
}

async fn create_activity(
    _auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateActivityRequest>,
) -> Result<(StatusCode, Json<Activity>), (StatusCode, Json<serde_json::Value>)> {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    // Prevent duplicate activity for same date and habit
    let existing = activities_col
        .find_one(doc! {
            "date": &payload.date,
            "habitId": &payload.habit_id
        })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    if existing.is_some() {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({
                "error": "Bu tarih için seçilen alışkanlık kaydı zaten mevcut. Lütfen mevcut kaydı düzenleyin."
            })),
        ));
    }

    let settings = get_app_settings(&state.db).await;
    let overall_score = calculate_overall_score(payload.personal_score, payload.chatgpt_score, &settings);

    let now = bson::DateTime::now();
    let mut new_doc = doc! {
        "date": &payload.date,
        "habitId": &payload.habit_id,
        "habitName": &payload.habit_name,
        "durationMinutes": payload.duration_minutes as i64,
        "isCompleted": payload.is_completed,
        "createdAt": now,
        "updatedAt": now,
    };

    if let Some(amt) = payload.output_amount {
        new_doc.insert("outputAmount", amt);
    }
    if let Some(ref unit) = payload.output_unit {
        new_doc.insert("outputUnit", unit);
    }
    if let Some(ps) = payload.personal_score {
        new_doc.insert("personalScore", ps);
    }
    if let Some(cs) = payload.chatgpt_score {
        new_doc.insert("chatgptScore", cs);
    }
    if let Some(os) = overall_score {
        new_doc.insert("overallScore", os);
    }
    if let Some(ref notes) = payload.notes {
        new_doc.insert("notes", notes);
    }
    if let Some(is_sample) = payload.is_sample {
        new_doc.insert("isSample", is_sample);
    }
    if let Some(exclude) = payload.exclude_from_analytics {
        new_doc.insert("excludeFromAnalytics", exclude);
    }

    let insert_res = activities_col
        .insert_one(new_doc.clone())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let inserted_id = insert_res.inserted_id.as_object_id().map(|o| o.to_hex());

    let activity = Activity {
        id: inserted_id,
        date: payload.date,
        habit_id: payload.habit_id,
        habit_name: payload.habit_name,
        duration_minutes: payload.duration_minutes,
        output_amount: payload.output_amount,
        output_unit: payload.output_unit,
        is_completed: payload.is_completed,
        personal_score: payload.personal_score,
        chatgpt_score: payload.chatgpt_score,
        overall_score,
        notes: payload.notes,
        is_sample: payload.is_sample,
        exclude_from_analytics: payload.exclude_from_analytics,
        created_at: Some(Utc::now()),
        updated_at: Some(Utc::now()),
    };

    Ok((StatusCode::CREATED, Json(activity)))
}

async fn update_activity(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateActivityRequest>,
) -> Result<Json<Activity>, (StatusCode, Json<serde_json::Value>)> {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    let oid = ObjectId::parse_str(&id).map_err(|_| {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" })))
    })?;

    let current = activities_col
        .find_one(doc! { "_id": oid })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let current = match current {
        Some(d) => d,
        None => return Err((StatusCode::NOT_FOUND, Json(json!({ "error": "Kayıt bulunamadı" })))),
    };

    let settings = get_app_settings(&state.db).await;

    let personal_score = payload
        .personal_score
        .or_else(|| current.get_f64("personalScore").ok());
    let chatgpt_score = payload
        .chatgpt_score
        .or_else(|| current.get_f64("chatgptScore").ok());
    let overall_score = calculate_overall_score(personal_score, chatgpt_score, &settings);

    let mut update_doc = doc! {
        "updatedAt": bson::DateTime::now(),
    };

    if let Some(ref date) = payload.date {
        update_doc.insert("date", date);
    }
    if let Some(ref habit_id) = payload.habit_id {
        update_doc.insert("habitId", habit_id);
    }
    if let Some(ref habit_name) = payload.habit_name {
        update_doc.insert("habitName", habit_name);
    }
    if let Some(duration) = payload.duration_minutes {
        update_doc.insert("durationMinutes", duration as i64);
    }
    if let Some(amt) = payload.output_amount {
        update_doc.insert("outputAmount", amt);
    }
    if let Some(ref unit) = payload.output_unit {
        update_doc.insert("outputUnit", unit);
    }
    if let Some(is_completed) = payload.is_completed {
        update_doc.insert("isCompleted", is_completed);
    }
    if let Some(ps) = personal_score {
        update_doc.insert("personalScore", ps);
    }
    if let Some(cs) = chatgpt_score {
        update_doc.insert("chatgptScore", cs);
    }
    if let Some(os) = overall_score {
        update_doc.insert("overallScore", os);
    }
    if let Some(ref notes) = payload.notes {
        update_doc.insert("notes", notes);
    }
    if let Some(is_sample) = payload.is_sample {
        update_doc.insert("isSample", is_sample);
    }
    if let Some(exclude) = payload.exclude_from_analytics {
        update_doc.insert("excludeFromAnalytics", exclude);
    }

    activities_col
        .update_one(doc! { "_id": oid }, doc! { "$set": update_doc })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let updated = activities_col
        .find_one(doc! { "_id": oid })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?
        .unwrap();

    Ok(Json(bson_to_activity(updated).map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e })))
    })?))
}

async fn delete_activity(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    let oid = match ObjectId::parse_str(&id) {
        Ok(o) => o,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": "Geçersiz ID" }))),
    };

    match activities_col.delete_one(doc! { "_id": oid }).await {
        Ok(res) if res.deleted_count > 0 => (StatusCode::OK, Json(json!({ "success": true }))),
        Ok(_) => (StatusCode::NOT_FOUND, Json(json!({ "error": "Kayıt bulunamadı" }))),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": e.to_string() })),
        ),
    }
}

pub fn bson_to_activity(doc: Document) -> Result<Activity, String> {
    let id = doc.get_object_id("_id").ok().map(|o| o.to_hex());
    let date = doc.get_str("date").unwrap_or_default().to_string();
    let habit_id = doc.get_str("habitId").unwrap_or_default().to_string();
    let habit_name = doc.get_str("habitName").unwrap_or_default().to_string();
    let duration_minutes = doc.get_i64("durationMinutes").unwrap_or(0) as u32;
    let output_amount = doc.get_f64("outputAmount").ok();
    let output_unit = doc.get_str("outputUnit").ok().map(String::from);
    let is_completed = doc.get_bool("isCompleted").unwrap_or(true);
    let personal_score = doc.get_f64("personalScore").ok();
    let chatgpt_score = doc.get_f64("chatgptScore").ok();
    let overall_score = doc.get_f64("overallScore").ok();
    let notes = doc.get_str("notes").ok().map(String::from);
    let is_sample = doc.get_bool("isSample").ok();
    let exclude_from_analytics = doc.get_bool("excludeFromAnalytics").ok();

    let created_at = doc
        .get_datetime("createdAt")
        .ok()
        .map(|dt| chrono::DateTime::<Utc>::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default());
    let updated_at = doc
        .get_datetime("updatedAt")
        .ok()
        .map(|dt| chrono::DateTime::<Utc>::from_timestamp_millis(dt.timestamp_millis()).unwrap_or_default());

    Ok(Activity {
        id,
        date,
        habit_id,
        habit_name,
        duration_minutes,
        output_amount,
        output_unit,
        is_completed,
        personal_score,
        chatgpt_score,
        overall_score,
        notes,
        is_sample,
        exclude_from_analytics,
        created_at,
        updated_at,
    })
}
