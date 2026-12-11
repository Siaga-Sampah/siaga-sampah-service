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

macro_rules! submit_payment {
    ($app:expr, $token:expr, $body:expr) => {{
        let request = test::TestRequest::post()
            .uri("/v1/dues-payments")
            .insert_header(bearer($token))
            .set_json($body)
            .to_request();
        test::call_service(&$app, request).await
    }};
}

fn bearer(token: &str) -> (header::HeaderName, String) {
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_submit_confirm_receipt_flow(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(
        &pool,
        area_id,
        resident_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;
    let other_resident_qr = Uuid::new_v4();
    common::seed_named_resident(
        &pool,
        area_id,
        other_resident_qr,
        "Siti Aminah",
        "Blok B1 No. 12",
    )
    .await;
    let leader_qr = Uuid::new_v4();
    let leader_id = common::seed_named_leader(&pool, area_id, leader_qr, "Hendra").await;

    let app = init_app!(pool);
    let resident_token = role_token!(app, "resident", resident_qr);
    let other_resident_token = role_token!(app, "resident", other_resident_qr);
    let leader_token = role_token!(app, "leader", leader_qr);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000})
    );
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    let payment_id = body["data"]["id"].as_str().expect("payment id").to_owned();
    let token = body["data"]["token"].as_str().expect("token").to_owned();
    assert_eq!(token, "TUN-2612-001");
    assert_eq!(body["data"]["status"], "pending");
    assert!(body["data"]["paid_at"].is_string());

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000})
    );
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/by-token?token={token}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["user_name"], "Budi Santoso");
    assert_eq!(body["data"]["status"], "pending");

    let request = test::TestRequest::post()
        .uri(&format!("/v1/dues-payments/{payment_id}/confirm"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "paid");
    assert_eq!(body["data"]["confirmed_by"], json!(leader_id.to_string()));
    assert!(body["data"]["confirmed_at"].is_string());

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/by-token?token={token}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/{payment_id}/receipt"))
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["period_label"], "Desember 2026");
    assert_eq!(body["data"]["transaction_id"], payment_id.as_str());

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/{payment_id}/receipt"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/{payment_id}/receipt"))
        .insert_header(bearer(&other_resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri("/v1/dues-payments/mine")
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["period"], "2026-12");

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/dues-payments?area_id={area_id}&period=2026-12&status=paid"
        ))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2027-01", "amount": 25000})
    );
    let body: Value = test::read_body_json(response).await;
    let pending_id = body["data"]["id"].as_str().expect("payment id").to_owned();

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/{pending_id}/receipt"))
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_reject_then_resubmit_uses_new_token(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(
        &pool,
        area_id,
        resident_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;
    let leader_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_id, leader_qr, "Hendra").await;

    let app = init_app!(pool);
    let resident_token = role_token!(app, "resident", resident_qr);
    let leader_token = role_token!(app, "leader", leader_qr);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000})
    );
    let body: Value = test::read_body_json(response).await;
    let payment_id = body["data"]["id"].as_str().expect("payment id").to_owned();
    let first_token = body["data"]["token"].as_str().expect("token").to_owned();

    let request = test::TestRequest::post()
        .uri(&format!("/v1/dues-payments/{payment_id}/reject"))
        .insert_header(bearer(&leader_token))
        .set_json(json!({"reason": "Uang tidak sesuai nominal."}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "rejected");
    assert_eq!(
        body["data"]["rejection_reason"],
        "Uang tidak sesuai nominal."
    );

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000})
    );
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    let second_token = body["data"]["token"].as_str().expect("token").to_owned();
    assert_ne!(first_token, second_token);
    assert_eq!(body["data"]["status"], "pending");
    assert_eq!(body["data"]["rejection_reason"], Value::Null);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/dues-payments/{payment_id}/confirm"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2027-01", "amount": 25000})
    );
    assert_eq!(response.status(), StatusCode::CREATED);

    let request = test::TestRequest::get()
        .uri("/v1/dues-payments/mine")
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 2);
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_validation_and_scope(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;

    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_a, resident_qr, "Budi Santoso", "Blok A2 No. 05").await;
    let leader_a_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_a, leader_a_qr, "Hendra").await;
    let leader_b_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_b, leader_b_qr, "Rina").await;

    let app = init_app!(pool);
    let resident_token = role_token!(app, "resident", resident_qr);
    let leader_a_token = role_token!(app, "leader", leader_a_qr);
    let leader_b_token = role_token!(app, "leader", leader_b_qr);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 0})
    );
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert!(body["error"]["details"]["amount"].is_array());

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-13", "amount": 25000})
    );
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000, "method": "bank_transfer"})
    );
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let response = submit_payment!(
        app,
        &resident_token,
        json!({"period": "2026-12", "amount": 25000})
    );
    let body: Value = test::read_body_json(response).await;
    let payment_id = body["data"]["id"].as_str().expect("payment id").to_owned();
    let token = body["data"]["token"].as_str().expect("token").to_owned();

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/by-token?token={token}"))
        .insert_header(bearer(&leader_b_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/dues-payments/{payment_id}/confirm"))
        .insert_header(bearer(&leader_b_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/dues-payments/pending?area_id={area_b}"))
        .insert_header(bearer(&leader_a_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri("/v1/dues-payments/by-token?token=")
        .insert_header(bearer(&leader_a_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::get()
        .uri("/v1/dues-payments/by-token?token=TUN-9999-999")
        .insert_header(bearer(&leader_a_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn payment_tokens_are_unique_under_concurrency(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let first_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_id, first_qr, "Budi", "Blok A2").await;
    let second_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_id, second_qr, "Siti", "Blok B1").await;

    let app = init_app!(pool);
    let first_token = role_token!(app, "resident", first_qr);
    let second_token = role_token!(app, "resident", second_qr);

    let first_request = test::TestRequest::post()
        .uri("/v1/dues-payments")
        .insert_header(bearer(&first_token))
        .set_json(json!({"period": "2026-12", "amount": 25000}))
        .to_request();
    let second_request = test::TestRequest::post()
        .uri("/v1/dues-payments")
        .insert_header(bearer(&second_token))
        .set_json(json!({"period": "2026-12", "amount": 25000}))
        .to_request();

    let (first_response, second_response) = tokio::join!(
        test::call_service(&app, first_request),
        test::call_service(&app, second_request)
    );
    assert_eq!(first_response.status(), StatusCode::CREATED);
    assert_eq!(second_response.status(), StatusCode::CREATED);

    let first_body: Value = test::read_body_json(first_response).await;
    let second_body: Value = test::read_body_json(second_response).await;
    let first = first_body["data"]["token"].as_str().expect("token");
    let second = second_body["data"]["token"].as_str().expect("token");

    assert_ne!(first, second);
    assert!(first.starts_with("TUN-2612-"));
    assert!(second.starts_with("TUN-2612-"));

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM dues_payments WHERE period_year = 2026 AND period_month = 12",
    )
    .fetch_one(&pool)
    .await
    .expect("count payments");
    assert_eq!(count, 2);
}
