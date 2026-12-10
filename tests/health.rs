use actix_web::{App, test};
use siaga_sampah_service::app::configure;

#[actix_web::test]
async fn live_health_returns_ok() {
    let app = test::init_service(App::new().configure(configure)).await;
    let request = test::TestRequest::get().uri("/health/live").to_request();

    let response = test::call_service(&app, request).await;
    assert!(response.status().is_success());

    let body: serde_json::Value = test::read_body_json(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["service"], "siaga-sampah-service");
}
