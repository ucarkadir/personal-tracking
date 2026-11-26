use crate::{
    database::AppState,
    middleware::auth::AuthUser,
    routes::{activities::bson_to_activity, habits::bson_to_habit},
};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use bson::{doc, Document};
use chrono::{Datelike, Duration, Local, NaiveDate};
use futures_util::stream::StreamExt;
use serde::Deserialize;
use serde_json::json;
use shared::models::{
    DailyStat, DashboardSummary, HabitDurationStat, HabitMonthlyStat, MonthlyAnalytics,
    WeeklyAnalytics,
};
use std::collections::HashMap;

pub fn analytics_routes() -> Router<AppState> {
    Router::new()
        .route("/summary", get(get_dashboard_summary))
        .route("/weekly", get(get_weekly_analytics))
        .route("/monthly", get(get_monthly_analytics))
        .route("/history", get(get_history_heatmap))
}

#[derive(Debug, Deserialize)]
pub struct DateParam {
    pub date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct MonthParam {
    pub month: Option<String>, // YYYY-MM
}

fn analytics_filter() -> Document {
    doc! {
        "isSample": { "$ne": true },
        "excludeFromAnalytics": { "$ne": true }
    }
}

async fn get_dashboard_summary(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(param): Query<DateParam>,
) -> Result<Json<DashboardSummary>, (StatusCode, Json<serde_json::Value>)> {
    let today = param.date.unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());

    let habits_col = state.db.collection::<Document>(&state.config.habits_collection);
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    // Fetch active habits
    let mut habits_cursor = habits_col
        .find(doc! { "isActive": true })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let mut active_habits = Vec::new();
    while let Some(Ok(doc)) = habits_cursor.next().await {
        if let Ok(h) = bson_to_habit(doc) {
            active_habits.push(h);
        }
    }
    let active_habits_count = active_habits.len();

    // Today's activities
    let mut today_filter = analytics_filter();
    today_filter.insert("date", &today);

    let mut today_cursor = activities_col.find(today_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut today_activities = Vec::new();
    let mut today_total_minutes = 0u32;
    let mut completed_habits_count = 0usize;
    let mut total_score = 0.0f64;
    let mut score_count = 0usize;

    while let Some(Ok(doc)) = today_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            today_total_minutes += act.duration_minutes;
            if act.is_completed {
                completed_habits_count += 1;
            }
            if let Some(s) = act.overall_score {
                total_score += s;
                score_count += 1;
            }
            today_activities.push(act);
        }
    }

    let remaining_habits_count = if active_habits_count > completed_habits_count {
        active_habits_count - completed_habits_count
    } else {
        0
    };

    let today_progress_percentage = if active_habits_count > 0 {
        ((completed_habits_count as f64 / active_habits_count as f64) * 100.0).round()
    } else {
        0.0
    };

    // Calculate this week total minutes (last 7 days up to today)
    let parsed_today = NaiveDate::parse_from_str(&today, "%Y-%m-%d").unwrap_or_else(|_| Local::now().date_naive());
    let week_start = (parsed_today - Duration::days(6)).format("%Y-%m-%d").to_string();

    let mut week_filter = analytics_filter();
    week_filter.insert("date", doc! { "$gte": &week_start, "$lte": &today });

    let mut week_cursor = activities_col.find(week_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut weekly_total_minutes = 0u32;
    while let Some(Ok(doc)) = week_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            weekly_total_minutes += act.duration_minutes;
        }
    }

    // Recent 10 activities overall
    let recent_options = mongodb::options::FindOptions::builder()
        .sort(doc! { "date": -1, "createdAt": -1 })
        .limit(10)
        .build();
    let mut recent_cursor = activities_col
        .find(analytics_filter())
        .with_options(recent_options)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() }))))?;

    let mut recent_activities = Vec::new();
    while let Some(Ok(doc)) = recent_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            recent_activities.push(act);
        }
    }

    let average_score = if score_count > 0 {
        Some((total_score / score_count as f64 * 100.0).round() / 100.0)
    } else {
        None
    };

    Ok(Json(DashboardSummary {
        today_date: today,
        today_progress_percentage,
        active_habits_count,
        completed_habits_count,
        remaining_habits_count,
        today_total_minutes,
        weekly_total_minutes,
        average_score,
        recent_activities,
        today_activities,
    }))
}

async fn get_weekly_analytics(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(param): Query<DateParam>,
) -> Result<Json<WeeklyAnalytics>, (StatusCode, Json<serde_json::Value>)> {
    let today = param.date.unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string());
    let parsed_today = NaiveDate::parse_from_str(&today, "%Y-%m-%d").unwrap_or_else(|_| Local::now().date_naive());

    // Current 7 days: [today - 6, today]
    let week_start_date = (parsed_today - Duration::days(6)).format("%Y-%m-%d").to_string();
    let week_end_date = today.clone();

    // Previous 7 days: [today - 13, today - 7]
    let prev_start = (parsed_today - Duration::days(13)).format("%Y-%m-%d").to_string();
    let prev_end = (parsed_today - Duration::days(7)).format("%Y-%m-%d").to_string();

    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    // Current week query
    let mut curr_filter = analytics_filter();
    curr_filter.insert("date", doc! { "$gte": &week_start_date, "$lte": &week_end_date });
    let mut curr_cursor = activities_col.find(curr_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut total_minutes = 0u32;
    let mut completed_count = 0u32;
    let mut total_count = 0u32;
    let mut score_sum = 0.0f64;
    let mut score_count = 0usize;

    let mut habit_map: HashMap<String, (u32, u32)> = HashMap::new(); // habit_name -> (minutes, count)
    let mut daily_map: HashMap<String, (u32, u32)> = HashMap::new(); // date -> (minutes, completed_count)

    while let Some(Ok(doc)) = curr_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            total_minutes += act.duration_minutes;
            total_count += 1;
            if act.is_completed {
                completed_count += 1;
            }
            if let Some(s) = act.overall_score {
                score_sum += s;
                score_count += 1;
            }

            let entry = habit_map.entry(act.habit_name.clone()).or_insert((0, 0));
            entry.0 += act.duration_minutes;
            entry.1 += 1;

            let d_entry = daily_map.entry(act.date.clone()).or_insert((0, 0));
            d_entry.0 += act.duration_minutes;
            if act.is_completed {
                d_entry.1 += 1;
            }
        }
    }

    // Previous week query for comparison
    let mut prev_filter = analytics_filter();
    prev_filter.insert("date", doc! { "$gte": &prev_start, "$lte": &prev_end });
    let mut prev_cursor = activities_col.find(prev_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut previous_week_minutes = 0u32;
    while let Some(Ok(doc)) = prev_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            previous_week_minutes += act.duration_minutes;
        }
    }

    let completion_rate = if total_count > 0 {
        ((completed_count as f64 / total_count as f64) * 100.0).round()
    } else {
        0.0
    };

    let average_score = if score_count > 0 {
        Some((score_sum / score_count as f64 * 100.0).round() / 100.0)
    } else {
        None
    };

    let mut habit_minutes: Vec<HabitDurationStat> = habit_map
        .into_iter()
        .map(|(habit_name, (minutes, count))| HabitDurationStat {
            habit_name,
            minutes,
            count,
        })
        .collect();
    habit_minutes.sort_by(|a, b| b.minutes.cmp(&a.minutes));

    // Fill all 7 days in order
    let mut daily_stats = Vec::new();
    for i in 0..7 {
        let d = (parsed_today - Duration::days(6 - i)).format("%Y-%m-%d").to_string();
        let (minutes, completed) = daily_map.get(&d).copied().unwrap_or((0, 0));
        daily_stats.push(DailyStat {
            date: d,
            minutes,
            completed_count: completed,
        });
    }

    Ok(Json(WeeklyAnalytics {
        week_start_date,
        week_end_date,
        total_minutes,
        previous_week_minutes,
        completion_rate,
        average_score,
        habit_minutes,
        daily_stats,
    }))
}

async fn get_monthly_analytics(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(param): Query<MonthParam>,
) -> Result<Json<MonthlyAnalytics>, (StatusCode, Json<serde_json::Value>)> {
    let month = param.month.unwrap_or_else(|| Local::now().format("%Y-%m").to_string());
    let prefix = format!("{}-", month);

    // Parse month to calculate previous month
    let first_day = NaiveDate::parse_from_str(&format!("{}-01", month), "%Y-%m-%d")
        .unwrap_or_else(|_| Local::now().date_naive());
    let prev_month_day = first_day - Duration::days(1);
    let prev_month = prev_month_day.format("%Y-%m").to_string();
    let prev_prefix = format!("{}-", prev_month);

    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    // Current month query
    let mut curr_filter = analytics_filter();
    curr_filter.insert("date", doc! { "$regex": format!("^{}", prefix) });

    let mut curr_cursor = activities_col.find(curr_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut total_minutes = 0u32;
    let mut total_completed = 0usize;
    let mut total_records = 0usize;

    // Per habit: habitName -> (completed_days, missed_days, minutes)
    let mut habit_map: HashMap<String, (u32, u32, u32)> = HashMap::new();

    while let Some(Ok(doc)) = curr_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            total_minutes += act.duration_minutes;
            total_records += 1;
            if act.is_completed {
                total_completed += 1;
            }

            let entry = habit_map.entry(act.habit_name.clone()).or_insert((0, 0, 0));
            entry.2 += act.duration_minutes;
            if act.is_completed {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }

    // Previous month total minutes
    let mut prev_filter = analytics_filter();
    prev_filter.insert("date", doc! { "$regex": format!("^{}", prev_prefix) });
    let mut prev_cursor = activities_col.find(prev_filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    let mut previous_month_minutes = 0u32;
    while let Some(Ok(doc)) = prev_cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            previous_month_minutes += act.duration_minutes;
        }
    }

    let consistency_rate = if total_records > 0 {
        ((total_completed as f64 / total_records as f64) * 100.0).round()
    } else {
        0.0
    };

    let mut habit_stats = Vec::new();
    for (name, (completed, missed, minutes)) in habit_map {
        let total_habit_days = completed + missed;
        let percentage = if total_habit_days > 0 {
            ((completed as f64 / total_habit_days as f64) * 100.0).round()
        } else {
            0.0
        };
        habit_stats.push(HabitMonthlyStat {
            habit_name: name,
            completed_days: completed,
            missed_days: missed,
            total_minutes: minutes,
            completion_percentage: percentage,
        });
    }
    habit_stats.sort_by(|a, b| b.completed_days.cmp(&a.completed_days));

    Ok(Json(MonthlyAnalytics {
        month,
        total_minutes,
        previous_month_minutes,
        total_completed_activities: total_completed,
        consistency_rate,
        habit_stats,
    }))
}

// History heatmap for Screen 4: GitHub style 365-day contributions
async fn get_history_heatmap(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let activities_col = state.db.collection::<Document>(&state.config.activities_collection);

    let today = Local::now().date_naive();
    let one_year_ago = (today - Duration::days(365)).format("%Y-%m-%d").to_string();

    let mut filter = analytics_filter();
    filter.insert("date", doc! { "$gte": &one_year_ago });

    let mut cursor = activities_col.find(filter).await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": e.to_string() })))
    })?;

    // Map: date -> (total_minutes, completed_count, total_count)
    let mut date_map: HashMap<String, (u32, u32, u32)> = HashMap::new();
    let mut day_of_week_counts: [u32; 7] = [0; 7]; // 0: Mon, 6: Sun
    let mut total_completed = 0u32;
    let mut total_recorded = 0u32;

    while let Some(Ok(doc)) = cursor.next().await {
        if let Ok(act) = bson_to_activity(doc) {
            let entry = date_map.entry(act.date.clone()).or_insert((0, 0, 0));
            entry.0 += act.duration_minutes;
            if act.is_completed {
                entry.1 += 1;
                total_completed += 1;
            }
            entry.2 += 1;
            total_recorded += 1;

            if let Ok(parsed) = NaiveDate::parse_from_str(&act.date, "%Y-%m-%d") {
                let weekday_idx = parsed.weekday().num_days_from_monday() as usize;
                if weekday_idx < 7 && act.is_completed {
                    day_of_week_counts[weekday_idx] += 1;
                }
            }
        }
    }

    // Calculate current streak
    let mut current_streak = 0u32;
    let mut check_day = today;
    loop {
        let date_str = check_day.format("%Y-%m-%d").to_string();
        if let Some((_, completed, _)) = date_map.get(&date_str) {
            if *completed > 0 {
                current_streak += 1;
                check_day -= Duration::days(1);
            } else {
                break;
            }
        } else {
            // If today has no records yet, don't break streak if yesterday was completed
            if check_day == today {
                check_day -= Duration::days(1);
                continue;
            }
            break;
        }
    }

    // Convert date map to list of daily cells
    let mut heatmap_cells = Vec::new();
    for (d, (minutes, completed, total)) in &date_map {
        let level = if *completed >= 4 {
            4
        } else if *completed >= 2 {
            3
        } else if *completed >= 1 {
            2
        } else if *total > 0 {
            1
        } else {
            0
        };

        heatmap_cells.push(json!({
            "date": d,
            "minutes": minutes,
            "completed": completed,
            "total": total,
            "level": level
        }));
    }

    let completion_rate = if total_recorded > 0 {
        ((total_completed as f64 / total_recorded as f64) * 100.0).round()
    } else {
        0.0
    };

    Ok(Json(json!({
        "currentStreak": current_streak,
        "totalCompleted": total_completed,
        "totalRecorded": total_recorded,
        "activeDaysCount": date_map.len(),
        "completionRate": completion_rate,
        "dayOfWeekCounts": day_of_week_counts,
        "heatmap": heatmap_cells
    })))
}
