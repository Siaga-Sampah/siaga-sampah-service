#![allow(dead_code)]

use std::{collections::HashMap, sync::Arc, sync::Mutex};

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use siaga_sampah_service::config::Settings;
use siaga_sampah_service::shared::auth::password::hash_password;
use siaga_sampah_service::shared::clock::{Clock, FixedClock};
use siaga_sampah_service::shared::error::AppError;
use siaga_sampah_service::state::AppState;
use siaga_sampah_service::storage::ObjectStore;

pub fn settings() -> Settings {
    Settings {
        app_host: "127.0.0.1".to_owned(),
        app_port: 0,
        app_env: "test".to_owned(),
        app_log_level: "warn".to_owned(),
        app_timezone: "Asia/Jakarta".to_owned(),
        public_base_url: Some("http://127.0.0.1:8080".to_owned()),
        database_url: "postgres://unused".to_owned(),
        database_max_connections: 1,
        database_run_migrations: false,
        jwt_secret: "test-secret-that-is-at-least-32-characters".to_owned(),
        jwt_ttl_seconds: 604_800,
        storage_endpoint: None,
        storage_bucket: None,
        storage_access_key: None,
        storage_secret_key: None,
        storage_public_base_url: None,
        aws_access_key_id: None,
        aws_secret_access_key: None,
        aws_endpoint_url_s3: None,
        aws_region: None,
    }
}

pub fn clock() -> Arc<dyn Clock> {
    let now = DateTime::parse_from_rfc3339("2026-12-11T02:00:00Z")
        .expect("timestamp")
        .with_timezone(&Utc);
    Arc::new(FixedClock::new(now))
}

pub fn app_state(pool: PgPool) -> AppState {
    AppState {
        pool,
        settings: Arc::new(settings()),
        clock: clock(),
        storage: None,
        media: siaga_sampah_service::shared::media::MediaUrl::new("http://127.0.0.1:8080"),
    }
}

pub fn app_state_with_storage(pool: PgPool, storage: Arc<dyn ObjectStore>) -> AppState {
    AppState {
        storage: Some(storage),
        ..app_state(pool)
    }
}

#[derive(Default)]
pub struct FakeStorage {
    objects: Mutex<HashMap<String, (Vec<u8>, String)>>,
}

impl FakeStorage {
    pub fn object(&self, key: &str) -> Option<Vec<u8>> {
        self.objects
            .lock()
            .expect("storage lock")
            .get(key)
            .map(|(body, _)| body.clone())
    }
}

#[async_trait]
impl ObjectStore for FakeStorage {
    fn bucket(&self) -> &str {
        "uploads"
    }

    async fn health(&self) -> Result<(), AppError> {
        Ok(())
    }

    async fn put(&self, key: &str, body: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects
            .lock()
            .expect("storage lock")
            .insert(key.to_owned(), (body, content_type.to_owned()));
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Vec<u8>, AppError> {
        self.objects
            .lock()
            .expect("storage lock")
            .get(key)
            .map(|(body, _)| body.clone())
            .ok_or(AppError::NotFound)
    }

    async fn list(&self, prefix: &str) -> Result<Vec<String>, AppError> {
        Ok(self
            .objects
            .lock()
            .expect("storage lock")
            .keys()
            .filter(|key| key.starts_with(prefix))
            .cloned()
            .collect())
    }
}

async fn role_id(pool: &PgPool, code: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM roles WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
        .expect("role exists")
}

pub async fn seed_admin(pool: &PgPool) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (role_id, email, password)
         VALUES ($1, 'admin@siaga-sampah.id', $2)
         RETURNING id",
    )
    .bind(role_id(pool, "admin").await)
    .bind(hash_password("admin").expect("hash"))
    .fetch_one(pool)
    .await
    .expect("insert admin");

    sqlx::query("INSERT INTO user_admins (user_id, name) VALUES ($1, 'Super Admin')")
        .bind(user_id)
        .execute(pool)
        .await
        .expect("insert admin profile");

    user_id
}

pub async fn seed_area(pool: &PgPool, rt_no: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO areas (area_qr_id, rt_no, rw_no, sub_district, district, city)
         VALUES ($1, $2, '02', 'Melati', 'Sukamaju', 'Kota Bekasi')
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(rt_no)
    .fetch_one(pool)
    .await
    .expect("insert area")
}

pub async fn seed_leader(pool: &PgPool, area_id: Uuid, login_qr_id: Uuid) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users (role_id) VALUES ($1) RETURNING id")
        .bind(role_id(pool, "leader").await)
        .fetch_one(pool)
        .await
        .expect("insert leader user");

    sqlx::query(
        "INSERT INTO user_leaders (user_id, area_id, login_qr_id)
         VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(area_id)
    .bind(login_qr_id)
    .execute(pool)
    .await
    .expect("insert leader profile");

    user_id
}

pub async fn seed_resident(pool: &PgPool, area_id: Uuid, login_qr_id: Uuid) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users (role_id) VALUES ($1) RETURNING id")
        .bind(role_id(pool, "resident").await)
        .fetch_one(pool)
        .await
        .expect("insert resident user");

    sqlx::query(
        "INSERT INTO user_residents (user_id, area_id, login_qr_id)
         VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(area_id)
    .bind(login_qr_id)
    .execute(pool)
    .await
    .expect("insert resident profile");

    user_id
}

pub async fn seed_collector(pool: &PgPool, area_id: Uuid, login_qr_id: Uuid) -> Uuid {
    let user_id: Uuid = sqlx::query_scalar("INSERT INTO users (role_id) VALUES ($1) RETURNING id")
        .bind(role_id(pool, "collector").await)
        .fetch_one(pool)
        .await
        .expect("insert collector user");

    sqlx::query(
        "INSERT INTO user_collectors (user_id, area_id, login_qr_id)
         VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(area_id)
    .bind(login_qr_id)
    .execute(pool)
    .await
    .expect("insert collector profile");

    user_id
}

pub async fn seed_named_leader(
    pool: &PgPool,
    area_id: Uuid,
    login_qr_id: Uuid,
    name: &str,
) -> Uuid {
    let user_id = seed_leader(pool, area_id, login_qr_id).await;
    sqlx::query("UPDATE user_leaders SET name = $2 WHERE user_id = $1")
        .bind(user_id)
        .bind(name)
        .execute(pool)
        .await
        .expect("name leader");
    user_id
}

pub async fn seed_named_collector(
    pool: &PgPool,
    area_id: Uuid,
    login_qr_id: Uuid,
    name: &str,
) -> Uuid {
    let user_id = seed_collector(pool, area_id, login_qr_id).await;
    sqlx::query("UPDATE user_collectors SET name = $2 WHERE user_id = $1")
        .bind(user_id)
        .bind(name)
        .execute(pool)
        .await
        .expect("name collector");
    user_id
}

pub async fn seed_named_resident(
    pool: &PgPool,
    area_id: Uuid,
    login_qr_id: Uuid,
    name: &str,
    address: &str,
) -> Uuid {
    let user_id = seed_resident(pool, area_id, login_qr_id).await;
    sqlx::query("UPDATE user_residents SET name = $2, address = $3 WHERE user_id = $1")
        .bind(user_id)
        .bind(name)
        .bind(address)
        .execute(pool)
        .await
        .expect("name resident");
    user_id
}
