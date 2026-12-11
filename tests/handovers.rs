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

#[sqlx::test(migrations = "./migrations")]
async fn handover_submit_pending_confirm_flow(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    let leader_id = common::seed_named_leader(&pool, area_id, leader_qr, "Hendra").await;
    let collector_qr = Uuid::new_v4();
    let collector_id = common::seed_named_collector(&pool, area_id, collector_qr, "Joko").await;

    let app = init_app!(pool);
    let leader_token = role_token!(app, "leader", leader_qr);
    let collector_token = role_token!(app, "collector", collector_qr);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_token))
        .set_json(json!({
            "area_id": area_id,
            "recipient_id": collector_id,
            "amount": 650000,
            "proof_photo_key": "proofs/2026-12/handover-01.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    let handover_id = body["data"]["id"].as_str().expect("handover id").to_owned();
    assert_eq!(body["data"]["status"], "waiting_confirmation");
    assert_eq!(body["data"]["giver_id"], json!(leader_id.to_string()));
    assert_eq!(
        body["data"]["recipient_id"],
        json!(collector_id.to_string())
    );
    assert_eq!(body["data"]["confirmed_at"], Value::Null);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers/pending?area_id={area_id}"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["id"], handover_id.as_str());

    let request = test::TestRequest::post()
        .uri(&format!("/v1/cash-handovers/{handover_id}/confirm"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "confirmed");
    assert!(body["data"]["confirmed_at"].is_string());

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers/pending?area_id={area_id}"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"], Value::Null);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/cash-handovers/{handover_id}/confirm"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/cash-handovers?area_id={area_id}&status=confirmed"
        ))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);
}

#[sqlx::test(migrations = "./migrations")]
async fn handover_validation_and_scope(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;

    let leader_a_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_a, leader_a_qr, "Hendra").await;
    let collector_a_qr = Uuid::new_v4();
    common::seed_named_collector(&pool, area_a, collector_a_qr, "Joko").await;
    let collector_b_qr = Uuid::new_v4();
    let collector_b_id = common::seed_named_collector(&pool, area_b, collector_b_qr, "Andi").await;
    let resident_qr = Uuid::new_v4();
    let resident_id =
        common::seed_named_resident(&pool, area_a, resident_qr, "Budi Santoso", "Blok A2 No. 05")
            .await;
    common::seed_admin(&pool).await;

    let app = init_app!(pool);
    let leader_a_token = role_token!(app, "leader", leader_a_qr);
    let collector_a_token = role_token!(app, "collector", collector_a_qr);
    let collector_b_token = role_token!(app, "collector", collector_b_qr);
    let resident_token = role_token!(app, "resident", resident_qr);
    let admin_token = admin_token!(app);

    let base = json!({
        "area_id": area_a,
        "recipient_id": collector_b_id,
        "amount": 650000,
        "proof_photo_key": "proofs/handover.jpg"
    });

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": area_a,
            "recipient_id": resident_id,
            "amount": 650000,
            "proof_photo_key": "proofs/handover.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(base.clone())
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": area_b,
            "recipient_id": collector_b_id,
            "amount": 650000,
            "proof_photo_key": "proofs/handover.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": Uuid::new_v4(),
            "recipient_id": collector_b_id,
            "amount": 650000,
            "proof_photo_key": "proofs/handover.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": area_a,
            "recipient_id": collector_b_id,
            "amount": 0,
            "proof_photo_key": "proofs/handover.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": area_a,
            "recipient_id": collector_b_id,
            "amount": 650000,
            "proof_photo_key": ""
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri("/v1/cash-handovers")
        .insert_header(bearer(&leader_a_token))
        .set_json(json!({
            "area_id": area_a,
            "recipient_id": common::seed_named_collector(&pool, area_a, Uuid::new_v4(), "Joko").await,
            "amount": 650000,
            "proof_photo_key": "proofs/handover.jpg"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    let handover_id = body["data"]["id"].as_str().expect("handover id").to_owned();

    let request = test::TestRequest::post()
        .uri(&format!("/v1/cash-handovers/{handover_id}/confirm"))
        .insert_header(bearer(&collector_b_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers/pending?area_id={area_b}"))
        .insert_header(bearer(&collector_a_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers?area_id={area_b}"))
        .insert_header(bearer(&leader_a_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers?area_id={area_a}"))
        .insert_header(bearer(&admin_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/cash-handovers?area_id={area_a}"))
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
