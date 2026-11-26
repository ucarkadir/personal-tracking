use crate::config::Config;
use bson::{doc, Document};
use mongodb::{
    options::{ClientOptions, IndexOptions},
    Client, Database, IndexModel,
};
use tracing::info;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: Config,
}

pub async fn init_db(config: &Config) -> Result<Database, mongodb::error::Error> {
    let mut client_options = ClientOptions::parse(&config.mongodb_uri).await?;
    client_options.app_name = Some("PersonalTrackingApp".to_string());

    let client = Client::with_options(client_options)?;
    let db = client.database(&config.db_name);

    info!("Connected to MongoDB Atlas database: {}", config.db_name);

    // Ensure collections and indexes
    ensure_indexes(&db, config).await?;

    // Seed default admin user if not exists
    seed_admin_user(&db, config).await?;

    // Seed default habits if collection is empty
    seed_default_habits(&db, config).await?;

    Ok(db)
}

async fn ensure_indexes(db: &Database, config: &Config) -> Result<(), mongodb::error::Error> {
    let activities_col = db.collection::<Document>(&config.activities_collection);

    // Index on date
    let date_index = IndexModel::builder()
        .keys(doc! { "date": 1 })
        .options(IndexOptions::builder().name("date_idx".to_string()).build())
        .build();
    let _ = activities_col.create_index(date_index).await;

    // Compound index on date + habitId for fast duplicate checks and queries
    let compound_index = IndexModel::builder()
        .keys(doc! { "date": 1, "habitId": 1 })
        .options(IndexOptions::builder().name("date_habit_idx".to_string()).build())
        .build();
    let _ = activities_col.create_index(compound_index).await;

    // Users index on username
    let users_col = db.collection::<Document>(&config.users_collection);
    let user_index = IndexModel::builder()
        .keys(doc! { "username": 1 })
        .options(IndexOptions::builder().unique(true).name("unique_username_idx".to_string()).build())
        .build();
    let _ = users_col.create_index(user_index).await;

    info!("MongoDB indexes ensured.");
    Ok(())
}

async fn seed_admin_user(db: &Database, config: &Config) -> Result<(), mongodb::error::Error> {
    let users_col = db.collection::<Document>(&config.users_collection);
    let existing = users_col.find_one(doc! { "username": &config.admin_username }).await?;

    if existing.is_none() {
        if let Some(ref pass) = config.admin_password {
            if let Ok(hashed) = bcrypt::hash(pass, bcrypt::DEFAULT_COST) {
                let doc = doc! {
                    "username": &config.admin_username,
                    "passwordHash": hashed,
                    "role": "admin",
                    "createdAt": bson::DateTime::now(),
                };
                users_col.insert_one(doc).await?;
                info!("Initial admin user seeded: {}", config.admin_username);
            }
        }
    }
    Ok(())
}

async fn seed_default_habits(db: &Database, config: &Config) -> Result<(), mongodb::error::Error> {
    let habits_col = db.collection::<Document>(&config.habits_collection);
    let count = habits_col.count_documents(doc! {}).await?;

    if count == 0 {
        info!("Seeding initial 5 habit categories...");
        let initial_habits = vec![
            doc! {
                "name": "Kitap Okuma",
                "description": "Günlük kitap okuma alışkanlığı",
                "category": "Gelişim",
                "targetType": "daily",
                "targetFrequency": 7,
                "defaultUnit": "sayfa",
                "isPositive": true,
                "isActive": true,
                "order": 1,
                "createdAt": bson::DateTime::now(),
            },
            doc! {
                "name": "Egzersiz",
                "description": "Fiziksel antrenman ve sağlık",
                "category": "Sağlık",
                "targetType": "weekly",
                "targetFrequency": 4,
                "defaultUnit": "dakika",
                "isPositive": true,
                "isActive": true,
                "order": 2,
                "createdAt": bson::DateTime::now(),
            },
            doc! {
                "name": "İngilizce",
                "description": "Kelime, dinleme ve konuşma pratiği",
                "category": "Dil",
                "targetType": "daily",
                "targetFrequency": 7,
                "defaultUnit": "ders",
                "isPositive": true,
                "isActive": true,
                "order": 3,
                "createdAt": bson::DateTime::now(),
            },
            doc! {
                "name": "Dans Pratiği",
                "description": "Dans teknik ve koreografi çalışmaları",
                "category": "Sanat & Hareket",
                "targetType": "weekly",
                "targetFrequency": 3,
                "defaultUnit": "dakika",
                "isPositive": true,
                "isActive": true,
                "order": 4,
                "createdAt": bson::DateTime::now(),
            },
            doc! {
                "name": "Teknik Gelişim",
                "description": "Yazılım, mimari ve Rust projeleri",
                "category": "Kariyer",
                "targetType": "daily",
                "targetFrequency": 6,
                "defaultUnit": "dakika",
                "isPositive": true,
                "isActive": true,
                "order": 5,
                "createdAt": bson::DateTime::now(),
            },
        ];

        habits_col.insert_many(initial_habits).await?;
        info!("Initial habit categories seeded successfully.");
    }
    Ok(())
}
