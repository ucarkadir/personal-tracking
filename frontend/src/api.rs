use gloo_net::http::{Request, RequestBuilder};
use serde_json::json;
use shared::models::*;
use web_sys::window;

const TOKEN_KEY: &str = "pt_jwt_token";
const USER_KEY: &str = "pt_username";

pub fn get_token() -> Option<String> {
    window()?
        .local_storage()
        .ok()??
        .get_item(TOKEN_KEY)
        .ok()?
}

pub fn set_token(token: &str, username: &str) {
    if let Some(storage) = window().and_then(|w| w.local_storage().ok()).flatten() {
        let _ = storage.set_item(TOKEN_KEY, token);
        let _ = storage.set_item(USER_KEY, username);
    }
}

pub fn remove_token() {
    if let Some(storage) = window().and_then(|w| w.local_storage().ok()).flatten() {
        let _ = storage.remove_item(TOKEN_KEY);
        let _ = storage.remove_item(USER_KEY);
    }
}

pub fn get_username() -> Option<String> {
    window()?
        .local_storage()
        .ok()??
        .get_item(USER_KEY)
        .ok()?
}

fn api_base() -> String {
    "".to_string()
}

fn auth_request(method: &str, path: &str) -> RequestBuilder {
    let url = format!("{}{}", api_base(), path);
    let req = match method {
        "POST" => Request::post(&url),
        "PUT" => Request::put(&url),
        "DELETE" => Request::delete(&url),
        _ => Request::get(&url),
    };

    if let Some(token) = get_token() {
        req.header("Authorization", &format!("Bearer {}", token))
    } else {
        req
    }
}

pub async fn check_health() -> Result<bool, String> {
    let url = format!("{}/api/health", api_base());
    let resp = Request::get(&url).send().await.map_err(|e| e.to_string())?;
    Ok(resp.ok())
}

pub async fn login(req: &LoginRequest) -> Result<LoginResponse, String> {
    let url = format!("{}/api/auth/login", api_base());
    let body = serde_json::to_string(req).map_err(|e| e.to_string())?;
    let resp = Request::post(&url)
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        let err_json: serde_json::Value = resp.json().await.unwrap_or(json!({ "error": "Giriş başarısız" }));
        let msg = err_json.get("error").and_then(|v| v.as_str()).unwrap_or("Giriş başarısız");
        return Err(msg.to_string());
    }

    let login_res: LoginResponse = resp.json().await.map_err(|e| e.to_string())?;
    set_token(&login_res.token, &login_res.username);
    Ok(login_res)
}

pub async fn get_dashboard_summary(date: Option<&str>) -> Result<DashboardSummary, String> {
    let path = match date {
        Some(d) => format!("/api/dashboard/summary?date={}", d),
        None => "/api/dashboard/summary".to_string(),
    };
    let resp = auth_request("GET", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("Hata: HTTP {}", resp.status()));
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn get_activities(
    date: Option<&str>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    habit_id: Option<&str>,
) -> Result<Vec<Activity>, String> {
    let mut params = Vec::new();
    if let Some(d) = date {
        params.push(format!("date={}", d));
    }
    if let Some(s) = start_date {
        params.push(format!("startDate={}", s));
    }
    if let Some(e) = end_date {
        params.push(format!("endDate={}", e));
    }
    if let Some(h) = habit_id {
        params.push(format!("habitId={}", h));
    }

    let query_str = if params.is_empty() {
        "".to_string()
    } else {
        format!("?{}", params.join("&"))
    };

    let path = format!("/api/activities{}", query_str);
    let resp = auth_request("GET", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err(format!("Hata: HTTP {}", resp.status()));
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn create_activity(req: &CreateActivityRequest) -> Result<Activity, String> {
    let body = serde_json::to_string(req).map_err(|e| e.to_string())?;
    let resp = auth_request("POST", "/api/activities")
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        let err: serde_json::Value = resp.json().await.unwrap_or_default();
        let msg = err.get("error").and_then(|v| v.as_str()).unwrap_or("Aktivite kaydedilemedi");
        return Err(msg.to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn update_activity(id: &str, req: &UpdateActivityRequest) -> Result<Activity, String> {
    let path = format!("/api/activities/{}", id);
    let body = serde_json::to_string(req).map_err(|e| e.to_string())?;
    let resp = auth_request("PUT", &path)
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        let err: serde_json::Value = resp.json().await.unwrap_or_default();
        let msg = err.get("error").and_then(|v| v.as_str()).unwrap_or("Aktivite güncellenemedi");
        return Err(msg.to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn delete_activity(id: &str) -> Result<(), String> {
    let path = format!("/api/activities/{}", id);
    let resp = auth_request("DELETE", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Aktivite silinemedi".to_string());
    }
    Ok(())
}

pub async fn get_habits() -> Result<Vec<Habit>, String> {
    let resp = auth_request("GET", "/api/habits").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Alışkanlıklar yüklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn create_habit(payload: &serde_json::Value) -> Result<Habit, String> {
    let body = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let resp = auth_request("POST", "/api/habits")
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err("Alışkanlık eklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn update_habit(id: &str, payload: &serde_json::Value) -> Result<Habit, String> {
    let path = format!("/api/habits/{}", id);
    let body = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let resp = auth_request("PUT", &path)
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err("Alışkanlık güncellenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn delete_habit(id: &str) -> Result<(), String> {
    let path = format!("/api/habits/{}", id);
    let resp = auth_request("DELETE", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Alışkanlık silinemedi".to_string());
    }
    Ok(())
}

pub async fn get_weekly_analytics(date: Option<&str>) -> Result<WeeklyAnalytics, String> {
    let path = match date {
        Some(d) => format!("/api/analytics/weekly?date={}", d),
        None => "/api/analytics/weekly".to_string(),
    };
    let resp = auth_request("GET", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Haftalık analitik yüklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn get_monthly_analytics(month: Option<&str>) -> Result<MonthlyAnalytics, String> {
    let path = match month {
        Some(m) => format!("/api/analytics/monthly?month={}", m),
        None => "/api/analytics/monthly".to_string(),
    };
    let resp = auth_request("GET", &path).send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Aylık analitik yüklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn get_history_heatmap() -> Result<serde_json::Value, String> {
    let resp = auth_request("GET", "/api/analytics/history").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Geçmiş analitik yüklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn get_settings() -> Result<AppSettings, String> {
    let resp = auth_request("GET", "/api/settings").send().await.map_err(|e| e.to_string())?;
    if !resp.ok() {
        return Err("Ayarlar yüklenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}

pub async fn update_settings(settings: &AppSettings) -> Result<AppSettings, String> {
    let body = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    let resp = auth_request("PUT", "/api/settings")
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.ok() {
        return Err("Ayarlar güncellenemedi".to_string());
    }
    resp.json().await.map_err(|e| e.to_string())
}
