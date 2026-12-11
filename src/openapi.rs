use utoipa::{
    Modify, OpenApi,
    openapi::{
        Components, OpenApi as OpenApiDoc,
        security::{Http, HttpAuthScheme, SecurityScheme},
    },
};

use crate::app::{HealthStatus, StorageHealth};
use crate::modules::analytics::dto::{
    AnalyticsEnvelope, AnalyticsQuery, AnalyticsResponse, AreaBreakdown, TrendPoint,
};
use crate::modules::areas::dto::{
    AreaCreatedEnvelope, AreaCreatedResponse, AreaEnvelope, AreaListResponse, AreaResponse,
    AreaValidationEnvelope, AreaValidationResponse, CreateAreaRequest, ListAreasQuery,
    UpdateAreaRequest, ValidateAreaQuery,
};
use crate::modules::auth::dto::{
    AdminLoginData, AdminLoginRequest, AdminLoginResponse, AdminProfileResponse,
    CollectorProfileResponse, LeaderProfileResponse, ProfileResponse, QrLoginData, QrLoginRequest,
    QrLoginResponse, ResidentProfileResponse, UpdateProfileRequest, UserEnvelope, UserResponse,
};
use crate::modules::collections::domain::{CollectionStatus, EstimatedVolume, WasteCategory};
use crate::modules::collections::dto::{
    ActiveCollectionScanEnvelope, ActiveCollectionScanQuery, CollectionScanEnvelope,
    CollectionScanListResponse, CollectionScanResponse, CompleteCollectionScanRequest,
    ListCollectionScansQuery, StartCollectionScanRequest,
};
use crate::modules::handovers::domain::HandoverStatus;
use crate::modules::handovers::dto::{
    CreateHandoverRequest, HandoverEnvelope, HandoverListResponse, HandoverResponse,
    ListHandoversQuery, PendingHandoverEnvelope, PendingHandoversQuery,
};
use crate::modules::media::dto::{MediaEnvelope, MediaResponse, MediaUploadRequest};
use crate::modules::payments::domain::{PaymentMethod, PaymentStatus};
use crate::modules::payments::dto::{
    ByTokenQuery, ListPaymentsQuery, MinePaymentsQuery, PaymentEnvelope, PaymentListResponse,
    PaymentResponse, PendingPaymentsQuery, ReceiptEnvelope, ReceiptResponse, RejectPaymentRequest,
    SubmitPaymentRequest,
};
use crate::modules::pickups::domain::PickupStatus;
use crate::modules::pickups::dto::{
    CountPickupsQuery, CreatePickupRequest, ListPickupsQuery, MinePickupsQuery, PickupCountData,
    PickupCountEnvelope, PickupEnvelope, PickupListResponse, PickupResponse, RejectPickupRequest,
    TodayPickupsQuery,
};
use crate::modules::residents::dto::{
    CreateResidentRequest, ListResidentsQuery, ResidentEnvelope, ResidentListResponse,
    ResidentResponse, UpdateResidentRequest,
};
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
    paths(
        crate::app::health_live,
        crate::app::health_ready,
        crate::app::health_storage,
        crate::modules::auth::api::admin_login,
        crate::modules::auth::api::qr_login,
        crate::modules::auth::api::get_me,
        crate::modules::auth::api::update_me,
        crate::modules::auth::api::logout,
        crate::modules::areas::api::list_areas,
        crate::modules::areas::api::get_area,
        crate::modules::areas::api::validate_area,
        crate::modules::areas::api::create_area,
        crate::modules::areas::api::update_area,
        crate::modules::areas::api::delete_area,
        crate::modules::areas::api::regenerate_area_qr,
        crate::modules::residents::api::list_residents,
        crate::modules::residents::api::get_resident,
        crate::modules::residents::api::create_resident,
        crate::modules::residents::api::update_resident,
        crate::modules::residents::api::delete_resident,
        crate::modules::pickups::api::list_pickup_requests,
        crate::modules::pickups::api::mine_pickup_requests,
        crate::modules::pickups::api::today_pickup_requests,
        crate::modules::pickups::api::count_pickup_requests,
        crate::modules::pickups::api::create_pickup_request,
        crate::modules::pickups::api::approve_pickup_request,
        crate::modules::pickups::api::reject_pickup_request,
        crate::modules::pickups::api::complete_pickup_request,
        crate::modules::collections::api::list_collection_scans,
        crate::modules::collections::api::active_collection_scan,
        crate::modules::collections::api::start_collection_scan,
        crate::modules::collections::api::complete_collection_scan,
        crate::modules::payments::api::list_payments,
        crate::modules::payments::api::mine_payments,
        crate::modules::payments::api::pending_payments,
        crate::modules::payments::api::by_token_payment,
        crate::modules::payments::api::submit_payment,
        crate::modules::payments::api::confirm_payment,
        crate::modules::payments::api::reject_payment,
        crate::modules::payments::api::payment_receipt,
        crate::modules::handovers::api::list_handovers,
        crate::modules::handovers::api::pending_handovers,
        crate::modules::handovers::api::submit_handover,
        crate::modules::handovers::api::confirm_handover,
        crate::modules::analytics::api::get_analytics,
        crate::modules::media::api::upload_media,
        crate::modules::media::api::download_media
    ),
    components(schemas(
        HealthStatus,
        StorageHealth,
        ErrorEnvelope,
        PaginationQuery,
        Role,
        AdminLoginRequest,
        QrLoginRequest,
        UpdateProfileRequest,
        UserResponse,
        ProfileResponse,
        AdminProfileResponse,
        LeaderProfileResponse,
        ResidentProfileResponse,
        CollectorProfileResponse,
        AdminLoginData,
        AdminLoginResponse,
        QrLoginData,
        QrLoginResponse,
        UserEnvelope,
        ListAreasQuery,
        ValidateAreaQuery,
        CreateAreaRequest,
        UpdateAreaRequest,
        AreaResponse,
        AreaEnvelope,
        AreaListResponse,
        AreaCreatedResponse,
        AreaCreatedEnvelope,
        AreaValidationResponse,
        AreaValidationEnvelope,
        ListResidentsQuery,
        CreateResidentRequest,
        UpdateResidentRequest,
        ResidentResponse,
        ResidentEnvelope,
        ResidentListResponse,
        PickupStatus,
        ListPickupsQuery,
        MinePickupsQuery,
        TodayPickupsQuery,
        CountPickupsQuery,
        CreatePickupRequest,
        RejectPickupRequest,
        PickupResponse,
        PickupEnvelope,
        PickupListResponse,
        PickupCountData,
        PickupCountEnvelope,
        CollectionStatus,
        EstimatedVolume,
        WasteCategory,
        ListCollectionScansQuery,
        ActiveCollectionScanQuery,
        StartCollectionScanRequest,
        CompleteCollectionScanRequest,
        CollectionScanResponse,
        CollectionScanEnvelope,
        ActiveCollectionScanEnvelope,
        CollectionScanListResponse,
        PaymentStatus,
        PaymentMethod,
        ListPaymentsQuery,
        MinePaymentsQuery,
        PendingPaymentsQuery,
        ByTokenQuery,
        SubmitPaymentRequest,
        RejectPaymentRequest,
        PaymentResponse,
        PaymentEnvelope,
        PaymentListResponse,
        ReceiptResponse,
        ReceiptEnvelope,
        HandoverStatus,
        ListHandoversQuery,
        PendingHandoversQuery,
        CreateHandoverRequest,
        HandoverResponse,
        HandoverEnvelope,
        PendingHandoverEnvelope,
        HandoverListResponse,
        AnalyticsQuery,
        AnalyticsResponse,
        AnalyticsEnvelope,
        TrendPoint,
        AreaBreakdown,
        MediaUploadRequest,
        MediaResponse,
        MediaEnvelope
    )),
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
        (name = "analytics", description = "Operational and financial snapshots"),
        (name = "medias", description = "Shared media upload and download")
    )
)]
pub struct ApiDoc;
