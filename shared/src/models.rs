use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Habit {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub category: Option<String>,
    #[serde(rename = "targetType", default = "default_target_type")]
    pub target_type: String, // "daily", "weekly", "custom"
    #[serde(rename = "targetFrequency", default = "default_target_frequency")]
    pub target_frequency: u32, // e.g. 7 for daily, 3 for 3x/week
    #[serde(rename = "defaultUnit", skip_serializing_if = "Option::is_none")]
    pub default_unit: Option<String>, // "sayfa", "dakika", "ders", "adet"
    #[serde(rename = "isPositive", default = "default_true")]
    pub is_positive: bool, // true: positive habit, false: habit to reduce/quit
    #[serde(rename = "isActive", default = "default_true")]
    pub is_active: bool,
    #[serde(rename = "order", default)]
    pub order: i32,
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Activity {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub date: String, // YYYY-MM-DD
    #[serde(rename = "habitId")]
    pub habit_id: String,
    #[serde(rename = "habitName")]
    pub habit_name: String,
    #[serde(rename = "durationMinutes", default)]
    pub duration_minutes: u32,
    #[serde(rename = "outputAmount", skip_serializing_if = "Option::is_none")]
    pub output_amount: Option<f64>,
    #[serde(rename = "outputUnit", skip_serializing_if = "Option::is_none")]
    pub output_unit: Option<String>,
    #[serde(rename = "isCompleted", default = "default_true")]
    pub is_completed: bool,
    #[serde(rename = "personalScore", skip_serializing_if = "Option::is_none")]
    pub personal_score: Option<f64>, // 1-5
    #[serde(rename = "chatgptScore", skip_serializing_if = "Option::is_none")]
    pub chatgpt_score: Option<f64>, // 1-5
    #[serde(rename = "overallScore", skip_serializing_if = "Option::is_none")]
    pub overall_score: Option<f64>, // calculated hybrid score
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(rename = "isSample", default)]
    pub is_sample: Option<bool>,
    #[serde(rename = "excludeFromAnalytics", default)]
    pub exclude_from_analytics: Option<bool>,
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(rename = "updatedAt", skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateActivityRequest {
    pub date: String,
    #[serde(rename = "habitId")]
    pub habit_id: String,
    #[serde(rename = "habitName")]
    pub habit_name: String,
    #[serde(rename = "durationMinutes", default)]
    pub duration_minutes: u32,
    #[serde(rename = "outputAmount")]
    pub output_amount: Option<f64>,
    #[serde(rename = "outputUnit")]
    pub output_unit: Option<String>,
    #[serde(rename = "isCompleted", default = "default_true")]
    pub is_completed: bool,
    #[serde(rename = "personalScore")]
    pub personal_score: Option<f64>,
    #[serde(rename = "chatgptScore")]
    pub chatgpt_score: Option<f64>,
    pub notes: Option<String>,
    #[serde(rename = "isSample")]
    pub is_sample: Option<bool>,
    #[serde(rename = "excludeFromAnalytics")]
    pub exclude_from_analytics: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateActivityRequest {
    pub date: Option<String>,
    #[serde(rename = "habitId")]
    pub habit_id: Option<String>,
    #[serde(rename = "habitName")]
    pub habit_name: Option<String>,
    #[serde(rename = "durationMinutes")]
    pub duration_minutes: Option<u32>,
    #[serde(rename = "outputAmount")]
    pub output_amount: Option<f64>,
    #[serde(rename = "outputUnit")]
    pub output_unit: Option<String>,
    #[serde(rename = "isCompleted")]
    pub is_completed: Option<bool>,
    #[serde(rename = "personalScore")]
    pub personal_score: Option<f64>,
    #[serde(rename = "chatgptScore")]
    pub chatgpt_score: Option<f64>,
    pub notes: Option<String>,
    #[serde(rename = "isSample")]
    pub is_sample: Option<bool>,
    #[serde(rename = "excludeFromAnalytics")]
    pub exclude_from_analytics: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(rename = "personalScoreWeight", default = "default_half")]
    pub personal_score_weight: f64,
    #[serde(rename = "chatgptScoreWeight", default = "default_half")]
    pub chatgpt_score_weight: f64,
}

fn default_half() -> f64 {
    0.5
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            personal_score_weight: 0.5,
            chatgpt_score_weight: 0.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    #[serde(rename = "todayDate")]
    pub today_date: String,
    #[serde(rename = "todayProgressPercentage")]
    pub today_progress_percentage: f64,
    #[serde(rename = "activeHabitsCount")]
    pub active_habits_count: usize,
    #[serde(rename = "completedHabitsCount")]
    pub completed_habits_count: usize,
    #[serde(rename = "remainingHabitsCount")]
    pub remaining_habits_count: usize,
    #[serde(rename = "todayTotalMinutes")]
    pub today_total_minutes: u32,
    #[serde(rename = "weeklyTotalMinutes")]
    pub weekly_total_minutes: u32,
    #[serde(rename = "averageScore")]
    pub average_score: Option<f64>,
    #[serde(rename = "recentActivities")]
    pub recent_activities: Vec<Activity>,
    #[serde(rename = "todayActivities")]
    pub today_activities: Vec<Activity>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeeklyAnalytics {
    #[serde(rename = "weekStartDate")]
    pub week_start_date: String,
    #[serde(rename = "weekEndDate")]
    pub week_end_date: String,
    #[serde(rename = "totalMinutes")]
    pub total_minutes: u32,
    #[serde(rename = "previousWeekMinutes")]
    pub previous_week_minutes: u32,
    #[serde(rename = "completionRate")]
    pub completion_rate: f64,
    #[serde(rename = "averageScore")]
    pub average_score: Option<f64>,
    #[serde(rename = "habitMinutes")]
    pub habit_minutes: Vec<HabitDurationStat>,
    #[serde(rename = "dailyStats")]
    pub daily_stats: Vec<DailyStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyAnalytics {
    pub month: String, // YYYY-MM
    #[serde(rename = "totalMinutes")]
    pub total_minutes: u32,
    #[serde(rename = "previousMonthMinutes")]
    pub previous_month_minutes: u32,
    #[serde(rename = "totalCompletedActivities")]
    pub total_completed_activities: usize,
    #[serde(rename = "consistencyRate")]
    pub consistency_rate: f64,
    #[serde(rename = "habitStats")]
    pub habit_stats: Vec<HabitMonthlyStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitDurationStat {
    #[serde(rename = "habitName")]
    pub habit_name: String,
    pub minutes: u32,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStat {
    pub date: String,
    pub minutes: u32,
    pub completed_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HabitMonthlyStat {
    #[serde(rename = "habitName")]
    pub habit_name: String,
    #[serde(rename = "completedDays")]
    pub completed_days: u32,
    #[serde(rename = "missedDays")]
    pub missed_days: u32,
    #[serde(rename = "totalMinutes")]
    pub total_minutes: u32,
    #[serde(rename = "completionPercentage")]
    pub completion_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub username: String,
}
