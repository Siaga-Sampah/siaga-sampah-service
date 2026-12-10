use actix_web::{App, middleware::from_fn, test};
use siaga_sampah_service::app::configure;
use siaga_sampah_service::shared::trace::{TRACE_ID_HEADER, trace_middleware};

#[actix_web::test]
async fn live_health_returns_ok() {
    let app = test::init_service(
        App::new()
            .wrap(from_fn(trace_middleware))
            .configure(configure),
    )
    .await;
    let request = test::TestRequest::get().uri("/health/live").to_request();

    let response = test::call_service(&app, request).await;
    assert!(response.status().is_success());
    assert!(response.headers().contains_key(TRACE_ID_HEADER));

    let body: serde_json::Value = test::read_body_json(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "siaga-sampah-service");
}
