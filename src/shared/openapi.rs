use utoipa::{
    Modify, OpenApi,
    openapi::{
        Components, OpenApi as OpenApiDoc,
        security::{Http, HttpAuthScheme, SecurityScheme},
    },
};

use crate::app::HealthStatus;
use crate::shared::error::ErrorEnvelope;
use crate::shared::pagination::PaginationQuery;
use crate::shared::role::Role;

pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut OpenApiDoc) {
        let components = openapi.components.get_or_insert_with(Components::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Siaga Sampah Service API",
        version = "0.1.0",
        description = "Backend REST API for Siaga Sampah (SMPKL). The HTTP contract lives in `docs/api/`."
    ),
    paths(crate::app::health_live, crate::app::health_ready),
    components(schemas(HealthStatus, ErrorEnvelope, PaginationQuery, Role)),
    modifiers(&SecurityAddon),
    tags(
        (name = "health", description = "Liveness and readiness probes"),
        (name = "auth", description = "Authentication and profile"),
        (name = "areas", description = "RT area management"),
        (name = "residents", description = "Resident onboarding"),
        (name = "pickup-requests", description = "Additional pickup requests"),
        (name = "collection-scans", description = "Routine collection scans"),
        (name = "dues-payments", description = "Monthly sanitation dues"),
        (name = "cash-handovers", description = "Cash deposit handovers"),
        (name = "analytics", description = "Operational and financial snapshots")
    )
)]
pub struct ApiDoc;
