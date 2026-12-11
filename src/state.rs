use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Settings;
use crate::shared::clock::Clock;
use crate::storage::ObjectStorage;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub settings: Arc<Settings>,
    pub clock: Arc<dyn Clock>,
    pub storage: Option<Arc<ObjectStorage>>,
}
