use std::sync::Arc;

use anyhow::Context;
use siaga_sampah_service::{
    app,
    config::Settings,
    shared::{clock::SystemClock, db, media::MediaUrl, telemetry},
    state::AppState,
    storage::ObjectStorage,
};

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    load_environment();

    let settings = Settings::load().context("failed to load configuration")?;
    telemetry::init(&settings.app_log_level);

    let pool = db::create_pool(&settings)
        .await
        .context("failed to connect to PostgreSQL")?;

    if settings.database_run_migrations {
        db::run_migrations(&pool)
            .await
            .context("failed to run database migrations")?;
    }

    let storage = settings.storage().map(|storage| {
        Arc::new(ObjectStorage::new(&storage))
            as Arc<dyn siaga_sampah_service::storage::ObjectStore>
    });
    let media = MediaUrl::from_settings(&settings);

    let state = AppState {
        pool,
        storage,
        media,
        settings: Arc::new(settings),
        clock: Arc::new(SystemClock),
    };

    app::run(state).await.context("HTTP server error")
}

/// Loads `.env` for local, or `.env.<APP_ENV>` for staging/production.
/// Real process environment variables always win over file values.
fn load_environment() {
    let environment = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_owned());
    let env_file = if environment == "local" {
        ".env".to_owned()
    } else {
        format!(".env.{environment}")
    };

    match dotenvy::from_filename(&env_file) {
        Ok(_) => {}
        Err(dotenvy::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => eprintln!("warning: failed to load {env_file}: {error}"),
    }
}
