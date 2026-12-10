use std::sync::Arc;

use anyhow::Context;
use siaga_sampah_service::{
    app,
    config::Settings,
    shared::{clock::SystemClock, db, telemetry},
    state::AppState,
};

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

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

    let state = AppState {
        pool,
        settings: Arc::new(settings),
        clock: Arc::new(SystemClock),
    };

    app::run(state).await.context("HTTP server error")
}
