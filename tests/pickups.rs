mod common;

use actix_web::{
    App,
    http::{StatusCode, header},
    middleware::from_fn,
    test, web,
};
use chrono::NaiveDate;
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

fn bearer(token: &str) -> (header::HeaderName, String) {
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

fn today() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 11).expect("today")
}

fn tomorrow() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 12).expect("tomorrow")
}

async fn insert_pickup(
    pool: &PgPool,
    area_id: Uuid,
    user_id: Uuid,
    date: NaiveDate,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO pickup_requests
            (area_id, user_id, user_name, user_address, event_type, pickup_date, status)
         VALUES ($1, $2, 'Budi Santoso', 'Blok A2 No. 05', 'Acara', $3, $4)
         RETURNING id",
    )
    .bind(area_id)
    .bind(user_id)
    .bind(date)
    .bind(status)
    .fetch_one(pool)
    .await
    .expect("insert pickup")
}

#[sqlx::test(migrations = "./migrations")]
async fn pickup_lifecycle_from_resident_to_completed(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    let leader_id = common::seed_named_leader(&pool, area_id, leader_qr, "Hendra").await;
    let collector_qr = Uuid::new_v4();
    let collector_id = common::seed_named_collector(&pool, area_id, collector_qr, "Joko").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(
        &pool,
        area_id,
        resident_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;

    let app = init_app!(pool);
    let resident_token = role_token!(app, "resident", resident_qr);
    let leader_token = role_token!(app, "leader", leader_qr);
    let collector_token = role_token!(app, "collector", collector_qr);

    let request = test::TestRequest::post()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&resident_token))
        .set_json(json!({
            "event_type": "  Pernikahan ",
            "pickup_date": tomorrow(),
            "notes": "  5 kantong  "
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(response).await;
    let pickup_id = body["data"]["id"].as_str().expect("pickup id").to_owned();
    assert_eq!(body["data"]["status"], "submitted");
    assert_eq!(body["data"]["event_type"], "Pernikahan");
    assert_eq!(body["data"]["notes"], "5 kantong");
    assert_eq!(body["data"]["user_name"], "Budi Santoso");
    assert_eq!(body["data"]["user_address"], "Blok A2 No. 05");

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/pickup-requests?area_id={area_id}&status=submitted"
        ))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/approve"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "scheduled");
    assert_eq!(body["data"]["reviewed_by"], json!(leader_id.to_string()));

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/approve"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    // Move the approved task to today so it appears in the Collector's Today list.
    sqlx::query("UPDATE pickup_requests SET pickup_date = $2 WHERE id = $1")
        .bind(Uuid::parse_str(&pickup_id).expect("uuid"))
        .bind(today())
        .execute(&pool)
        .await
        .expect("move pickup to today");

    let request = test::TestRequest::get()
        .uri(&format!("/v1/pickup-requests/today?area_id={area_id}"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/complete"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["status"], "completed");
    assert_eq!(
        body["data"]["completed_by"],
        json!(collector_id.to_string())
    );

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/complete"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let request = test::TestRequest::get()
        .uri("/v1/pickup-requests/mine")
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["status"], "completed");
}

#[sqlx::test(migrations = "./migrations")]
async fn pickup_h1_and_quota_rules(pool: PgPool) {
    let area_id = common::seed_area(&pool, "04").await;
    let resident_qr = Uuid::new_v4();
    let resident_id = common::seed_named_resident(
        &pool,
        area_id,
        resident_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;

    let app = init_app!(pool);
    let token = role_token!(app, "resident", resident_qr);

    for date in [today(), today() - chrono::Days::new(1)] {
        let request = test::TestRequest::post()
            .uri("/v1/pickup-requests")
            .insert_header(bearer(&token))
            .set_json(json!({"event_type": "Acara", "pickup_date": date}))
            .to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["error"]["code"], "validation_error");
        assert!(body["error"]["details"]["pickup_date"].is_array());
    }

    for index in 0..5 {
        let status = if index == 0 { "rejected" } else { "submitted" };
        insert_pickup(&pool, area_id, resident_id, tomorrow(), status).await;
    }

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/pickup-requests/count?area_id={area_id}&date={}",
            tomorrow()
        ))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["count"], 5);
    assert_eq!(body["data"]["limit"], 5);
    assert_eq!(body["data"]["remaining"], 0);

    let request = test::TestRequest::post()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&token))
        .set_json(json!({"event_type": "Acara", "pickup_date": tomorrow()}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "quota_exceeded");
}

#[sqlx::test(migrations = "./migrations")]
async fn pickup_area_scope_and_roles(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;

    let leader_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_a, leader_qr, "Hendra").await;
    let collector_qr = Uuid::new_v4();
    common::seed_named_collector(&pool, area_a, collector_qr, "Joko").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_b, resident_qr, "Siti", "Blok B1 No. 02").await;

    let app = init_app!(pool);
    let leader_token = role_token!(app, "leader", leader_qr);
    let collector_token = role_token!(app, "collector", collector_qr);
    let resident_token = role_token!(app, "resident", resident_qr);

    let request = test::TestRequest::post()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&resident_token))
        .set_json(json!({"event_type": "Acara", "pickup_date": tomorrow()}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: Value = test::read_body_json(response).await;
    let pickup_id = body["data"]["id"].as_str().expect("pickup id").to_owned();

    let request = test::TestRequest::get()
        .uri(&format!("/v1/pickup-requests?area_id={area_b}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/approve"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/pickup-requests/today?area_id={area_b}"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    sqlx::query("UPDATE pickup_requests SET status = 'scheduled' WHERE id = $1")
        .bind(Uuid::parse_str(&pickup_id).expect("uuid"))
        .execute(&pool)
        .await
        .expect("schedule pickup");

    let request = test::TestRequest::post()
        .uri(&format!("/v1/pickup-requests/{pickup_id}/complete"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/pickup-requests?area_id={area_b}"))
        .insert_header(bearer(&resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "./migrations")]
async fn pickup_quota_is_atomic_under_concurrency(pool: PgPool) {
    let area_id = common::seed_area(&pool, "05").await;
    let resident_qr = Uuid::new_v4();
    let resident_id = common::seed_named_resident(
        &pool,
        area_id,
        resident_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;

    for _ in 0..4 {
        insert_pickup(&pool, area_id, resident_id, tomorrow(), "submitted").await;
    }

    let app = init_app!(pool);
    let token = role_token!(app, "resident", resident_qr);

    let first = test::TestRequest::post()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&token))
        .set_json(json!({"event_type": "Acara", "pickup_date": tomorrow()}))
        .to_request();
    let second = test::TestRequest::post()
        .uri("/v1/pickup-requests")
        .insert_header(bearer(&token))
        .set_json(json!({"event_type": "Acara", "pickup_date": tomorrow()}))
        .to_request();

    let (first_response, second_response) = tokio::join!(
        test::call_service(&app, first),
        test::call_service(&app, second)
    );
    let statuses = [first_response.status(), second_response.status()];

    assert_eq!(
        statuses
            .iter()
            .filter(|status| **status == StatusCode::CREATED)
            .count(),
        1,
        "{statuses:?}"
    );
    assert_eq!(
        statuses
            .iter()
            .filter(|status| **status == StatusCode::UNPROCESSABLE_ENTITY)
            .count(),
        1,
        "{statuses:?}"
    );

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM pickup_requests
         WHERE area_id = $1 AND pickup_date = $2 AND deleted = false",
    )
    .bind(area_id)
    .bind(tomorrow())
    .fetch_one(&pool)
    .await
    .expect("count pickups");
    assert_eq!(count, 5);
}
