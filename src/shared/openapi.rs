use utoipa::OpenApi;

use crate::app::HealthStatus;
use crate::shared::error::ErrorEnvelope;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Siaga Sampah Service API",
        version = "0.1.0",
        description = "Backend REST API for Siaga Sampah (SMPKL). The HTTP contract lives in `docs/api/`."
    ),
    paths(crate::app::health_live, crate::app::health_ready),
    components(schemas(HealthStatus, ErrorEnvelope)),
    tags((name = "health", description = "Liveness and readiness probes"))
)]
pub struct ApiDoc;
