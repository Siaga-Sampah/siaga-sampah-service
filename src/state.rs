use std::sync::Arc;

use sqlx::PgPool;

use crate::config::Settings;
use crate::shared::clock::Clock;
use crate::shared::media::MediaUrl;
use crate::storage::ObjectStore;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub settings: Arc<Settings>,
    pub clock: Arc<dyn Clock>,
    pub storage: Option<Arc<dyn ObjectStore>>,
    pub media: MediaUrl,
}
