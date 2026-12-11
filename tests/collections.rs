mod common;

use actix_web::{
    App,
    http::{StatusCode, header},
    middleware::from_fn,
    test, web,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use siaga_sampah_service::app::{configure, json_config, query_config};
use siaga_sampah_service::shared::trace::trace_middleware;

macro_rules! init_app {
    ($pool:expr) => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(common::app_state($pool.clone())))
                .app_data(json_config())
                .app_data(query_config())
                .wrap(from_fn(trace_middleware))
                .configure(configure),
        )
        .await
    };
}

macro_rules! role_token {
    ($app:expr, $role:literal, $qr:expr) => {{
        let request = test::TestRequest::post()
            .uri("/v1/auth/qr/login")
            .set_json(json!({
                "qr_code": format!("{}:{}", $role, $qr),
                "role": $role
            }))
            .to_request();
        let response = test::call_service(&$app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = test::read_body_json(response).await;
        body["data"]["access_token"]
            .as_str()
            .expect("access token")
            .to_owned()
    }};
}

macro_rules! admin_token {
    ($app:expr) => {{
        let request = test::TestRequest::post()
            .uri("/v1/auth/admin/login")
            .set_json(json!({"email": "admin@siaga-sampah.id", "password": "admin"}))
            .to_request();
        let response = test::call_service(&$app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = test::read_body_json(response).await;
        body["data"]["access_token"]
            .as_str()
            .expect("admin token")
            .to_owned()
    }};
}

fn bearer(token: &str) -> (header::HeaderName, String) {
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

async fn area_qr_id(pool: &PgPool, area_id: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT area_qr_id FROM areas WHERE id = $1")
        .bind(area_id)
        .fetch_one(pool)
        .await
        .expect("area qr id")
}

#[sqlx::test(migrations = "./migrations")]
async fn collection_scan_two_stage_flow(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let area_qr = area_qr_id(&pool, area_id).await;
    let collector_qr = Uuid::new_v4();
    let collector_id = common::seed_named_collector(&pool, area_id, collector_qr, "Joko").await;

    let app = init_app!(pool);
    let token = role_token!(app, "collector", collector_qr);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_id,
            "area_qr_code": format!("area:{area_qr}"),
            "start_photo_key": "proofs/2026-12/arrival-01.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    let scan_id = body["data"]["id"].as_str().expect("scan id").to_owned();
    assert_eq!(body["data"]["status"], "in_progress");
    assert_eq!(body["data"]["user_id"], json!(collector_id.to_string()));
    assert_eq!(body["data"]["estimated_volume"], Value::Null);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/collection-scans/active?area_id={area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["id"], scan_id.as_str());

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_id,
            "start_photo_key": "proofs/2026-12/arrival-02.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{scan_id}/complete"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/2026-12/completion-01.jpg",
            "estimated_volume": "large",
            "dominant_category": "organic"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "completed");
    assert_eq!(body["data"]["volume_liters"], 450);
    assert!(body["data"]["completed_at"].is_string());
    let scan_date = body["data"]["started_at"].as_str().expect("started_at")[..10].to_owned();

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{scan_id}/complete"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/2026-12/completion-01.jpg",
            "estimated_volume": "large"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/collection-scans/active?area_id={area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"], Value::Null);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_id,
            "start_photo_key": "proofs/2026-12/arrival-03.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    let second_scan_id = body["data"]["id"].as_str().expect("scan id").to_owned();

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{second_scan_id}/complete"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/2026-12/completion-03.jpg",
            "estimated_volume": "extra_large",
            "volume_liters": 780,
            "dominant_category": "mixed"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["volume_liters"], 780);

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/collection-scans?area_id={area_id}&date={scan_date}&status=completed"
        ))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn collection_scan_validates_inputs_and_scope(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;

    let collector_qr = Uuid::new_v4();
    common::seed_named_collector(&pool, area_a, collector_qr, "Joko").await;
    let other_collector_qr = Uuid::new_v4();
    common::seed_named_collector(&pool, area_a, other_collector_qr, "Andi").await;

    let app = init_app!(pool);
    let token = role_token!(app, "collector", collector_qr);
    let other_token = role_token!(app, "collector", other_collector_qr);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({"area_id": area_a}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_a,
            "area_qr_code": format!("area:{}", Uuid::new_v4()),
            "start_photo_key": "proofs/arrival.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": Uuid::new_v4(),
            "start_photo_key": "proofs/arrival.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_b,
            "start_photo_key": "proofs/arrival.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/collection-scans/active?area_id={area_b}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::post()
        .uri("/v1/collection-scans/start")
        .insert_header(bearer(&token))
        .set_json(json!({
            "area_id": area_a,
            "start_photo_key": "proofs/arrival.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    let scan_id = body["data"]["id"].as_str().expect("scan id").to_owned();

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{}/complete", Uuid::new_v4()))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/done.jpg",
            "estimated_volume": "small"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{scan_id}/complete"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/done.jpg",
            "estimated_volume": "small",
            "volume_liters": 0
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{scan_id}/complete"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "completion_photo_key": "proofs/done.jpg",
            "estimated_volume": "small",
            "area_qr_code": format!("area:{}", Uuid::new_v4())
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/collection-scans/{scan_id}/complete"))
        .insert_header(bearer(&other_token))
        .set_json(json!({
            "completion_photo_key": "proofs/done.jpg",
            "estimated_volume": "small"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "./migrations")]
async fn collection_scan_list_roles(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;

    let leader_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_a, leader_qr, "Hendra").await;
    let collector_qr = Uuid::new_v4();
    common::seed_named_collector(&pool, area_a, collector_qr, "Joko").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_a, resident_qr, "Budi", "Blok A2").await;
    common::seed_admin(&pool).await;

    let app = init_app!(pool);
    let leader_token = role_token!(app, "leader", leader_qr);
    let collector_token = role_token!(app, "collector", collector_qr);
    let resident_token = role_token!(app, "resident", resident_qr);
    let admin_token = admin_token!(app);

    for token in [&leader_token, &collector_token, &admin_token] {
        let request = test::TestRequest::get()
            .uri(&format!("/v1/collection-scans?area_id={area_a}"))
            .insert_header(bearer(token))
            .to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    let request = test::TestRequest::get()
        .uri(&format!("/v1/collection-scans?area_id={area_a}"))
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/collection-scans?area_id={area_b}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
