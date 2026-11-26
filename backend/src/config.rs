use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub mongodb_uri: String,
    pub db_name: String,
    pub activities_collection: String,
    pub habits_collection: String,
    pub users_collection: String,
    pub jwt_secret: String,
    pub jwt_expiration_hours: i64,
    pub admin_username: String,
    pub admin_password: Option<String>,
    pub cors_origins: Vec<String>,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080);

        let mongodb_uri = env::var("MONGODB_URI").unwrap_or_else(|_| {
            "mongodb://localhost:27017".to_string()
        });

        let db_name = env::var("MONGODB_DB_NAME").unwrap_or_else(|_| "personal_tracking".to_string());
        let activities_collection = env::var("MONGODB_ACTIVITIES_COLLECTION").unwrap_or_else(|_| "activities".to_string());
        let habits_collection = env::var("MONGODB_HABITS_COLLECTION").unwrap_or_else(|_| "habits".to_string());
        let users_collection = env::var("MONGODB_USERS_COLLECTION").unwrap_or_else(|_| "users".to_string());

        let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_jwt_secret_personal_tracking_key_12345".to_string());
        let jwt_expiration_hours = env::var("JWT_EXPIRATION_HOURS")
            .ok()
            .and_then(|h| h.parse().ok())
            .unwrap_or(72);

        let admin_username = env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
        let admin_password = env::var("ADMIN_PASSWORD").ok();

        let cors_origins_raw = env::var("CORS_ORIGIN").unwrap_or_else(|_| "*".to_string());
        let cors_origins = cors_origins_raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Self {
            host,
            port,
            mongodb_uri,
            db_name,
            activities_collection,
            habits_collection,
            users_collection,
            jwt_secret,
            jwt_expiration_hours,
            admin_username,
            admin_password,
            cors_origins,
        }
    }
}
