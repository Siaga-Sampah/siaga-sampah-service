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

async fn insert_dues(
    pool: &PgPool,
    area_id: Uuid,
    user_id: Uuid,
    name: &str,
    status: &str,
    token: &str,
) {
    sqlx::query(
        "INSERT INTO dues_payments
            (area_id, user_id, user_name, user_address, period_month, period_year,
             amount, method, status, token, paid_at, confirmed_at)
         VALUES ($1, $2, $3, 'Blok A2', 12, 2026, 25000, 'cash', $4, $5, now(),
             CASE WHEN $4 = 'paid' THEN now() ELSE NULL END)",
    )
    .bind(area_id)
    .bind(user_id)
    .bind(name)
    .bind(status)
    .bind(token)
    .execute(pool)
    .await
    .expect("insert dues");
}

async fn insert_scan(
    pool: &PgPool,
    area_id: Uuid,
    user_id: Uuid,
    volume_liters: i32,
    category: &str,
    completed: bool,
) {
    sqlx::query(
        "INSERT INTO collection_scans
            (area_id, user_id, start_photo_key, completed_at, completion_photo_key,
             volume_liters, dominant_category, status)
         VALUES ($1, $2, 'arrival.jpg',
             CASE WHEN $5 THEN '2026-12-10T10:00:00+07:00'::timestamptz END,
             CASE WHEN $5 THEN 'done.jpg' END,
             $3, $4, CASE WHEN $5 THEN 'completed' ELSE 'in_progress' END)",
    )
    .bind(area_id)
    .bind(user_id)
    .bind(volume_liters)
    .bind(category)
    .bind(completed)
    .execute(pool)
    .await
    .expect("insert scan");
}

#[sqlx::test(migrations = "./migrations")]
async fn analytics_snapshot_for_leader_admin_and_collector(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    let leader_id = common::seed_named_leader(&pool, area_id, leader_qr, "Hendra").await;
    let collector_qr = Uuid::new_v4();
    let collector_id = common::seed_named_collector(&pool, area_id, collector_qr, "Joko").await;
    let resident_one_qr = Uuid::new_v4();
    let resident_one = common::seed_named_resident(
        &pool,
        area_id,
        resident_one_qr,
        "Budi Santoso",
        "Blok A2 No. 05",
    )
    .await;
    let resident_two_qr = Uuid::new_v4();
    let resident_two = common::seed_named_resident(
        &pool,
        area_id,
        resident_two_qr,
        "Siti Aminah",
        "Blok B1 No. 12",
    )
    .await;
    common::seed_admin(&pool).await;

    insert_dues(
        &pool,
        area_id,
        resident_one,
        "Budi Santoso",
        "paid",
        "TUN-2612-001",
    )
    .await;
    insert_dues(
        &pool,
        area_id,
        resident_two,
        "Siti Aminah",
        "pending",
        "TUN-2612-002",
    )
    .await;
    insert_scan(&pool, area_id, collector_id, 120, "organic", true).await;
    insert_scan(&pool, area_id, collector_id, 320, "mixed", true).await;
    insert_scan(&pool, area_id, collector_id, 450, "inorganic", false).await;

    sqlx::query(
        "INSERT INTO pickup_requests
            (area_id, user_id, user_name, user_address, event_type, pickup_date, status, completed_at)
         VALUES ($1, $2, 'Budi Santoso', 'Blok A2', 'Acara', '2026-12-10', 'completed',
                 '2026-12-10T11:00:00+07:00'::timestamptz)",
    )
    .bind(area_id)
    .bind(resident_one)
    .execute(&pool)
    .await
    .expect("insert pickup");

    for (amount, status) in [(300_000, "confirmed"), (100_000, "waiting_confirmation")] {
        sqlx::query(
            "INSERT INTO cash_handovers
                (area_id, giver_id, recipient_id, amount, proof_photo_key, status,
                 submitted_at, confirmed_at)
             VALUES ($1, $2, $3, $4, 'proof.jpg', $5, '2026-12-09T16:00:00+07:00'::timestamptz,
                 CASE WHEN $5 = 'confirmed' THEN '2026-12-10T13:00:00+07:00'::timestamptz END)",
        )
        .bind(area_id)
        .bind(leader_id)
        .bind(collector_id)
        .bind(amount)
        .bind(status)
        .execute(&pool)
        .await
        .expect("insert handover");
    }

    let empty_area = common::seed_area(&pool, "09").await;
    let app = init_app!(pool);
    let leader_token = role_token!(app, "leader", leader_qr);
    let collector_token = role_token!(app, "collector", collector_qr);
    let admin_token = admin_token!(app);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/analytics?period=2026-12&area_id={area_id}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    let data = &body["data"];

    assert_eq!(data["resident_count"], 2);
    assert_eq!(data["paid_households"], 1);
    assert_eq!(data["unpaid_households"], 1);
    assert_eq!(data["dues_collected"], 25_000);
    assert_eq!(data["dues_target"], 50_000);
    assert_eq!(data["routine_pickups"], 2);
    assert_eq!(data["extra_pickups"], 1);
    assert!((data["total_volume"].as_f64().expect("volume") - 0.44).abs() < 1e-9);
    assert!((data["organic_volume"].as_f64().expect("volume") - 0.12).abs() < 1e-9);
    assert!((data["mixed_volume"].as_f64().expect("volume") - 0.32).abs() < 1e-9);
    assert_eq!(data["deposit_total"], 300_000);
    assert_eq!(data["area_breakdown"], json!([]));

    let trend = data["trend"].as_array().expect("trend");
    let december = trend
        .iter()
        .find(|point| point["period"] == "2026-12")
        .expect("december point");
    assert_eq!(december["pickup_count"], 3);
    assert_eq!(december["dues_collected"], 25_000);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/analytics?period=2026-12&area_id={area_id}"))
        .insert_header(bearer(&collector_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = test::TestRequest::get()
        .uri("/v1/analytics?period=2026-12")
        .insert_header(bearer(&admin_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    let breakdown = body["data"]["area_breakdown"]
        .as_array()
        .expect("breakdown");
    assert_eq!(breakdown.len(), 2);
    assert_eq!(breakdown[0]["rt_label"], "RT 03");
    assert_eq!(breakdown[0]["paid_households"], 1);
    assert_eq!(breakdown[0]["pickup_count"], 3);

    for uri in [
        format!("/v1/analytics?period=2026-12&area_id={area_id}"),
        format!("/v1/analytics?period=2026-12&area_id={empty_area}"),
    ] {
        let request = test::TestRequest::get()
            .uri(&uri)
            .insert_header(bearer(&admin_token))
            .to_request();
        let response = test::call_service(&app, request).await;
        let body: Value = test::read_body_json(response).await;
        if uri.contains(&empty_area.to_string()) {
            assert_eq!(body["data"]["resident_count"], 0);
            assert_eq!(body["data"]["trend"], json!([]));
            assert_eq!(body["data"]["area_breakdown"], json!([]));
            assert_eq!(body["data"]["predicted_volume"], Value::Null);
        } else {
            assert_eq!(
                body["data"]["area_breakdown"]
                    .as_array()
                    .expect("rows")
                    .len(),
                1
            );
        }
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn analytics_scope_and_validation(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;
    let leader_qr = Uuid::new_v4();
    common::seed_named_leader(&pool, area_a, leader_qr, "Hendra").await;
    let resident_qr = Uuid::new_v4();
    common::seed_named_resident(&pool, area_a, resident_qr, "Budi", "Blok A2").await;
    common::seed_admin(&pool).await;

    let app = init_app!(pool);
    let leader_token = role_token!(app, "leader", leader_qr);
    let resident_token = role_token!(app, "resident", resident_qr);
    let admin_token = admin_token!(app);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/analytics?period=2026-12&area_id={area_b}"))
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::get()
        .uri("/v1/analytics?period=2026-12")
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    for uri in [
        "/v1/analytics?period=2026-12",
        "/v1/analytics?period=2026-13",
    ] {
        let request = test::TestRequest::get()
            .uri(uri)
            .insert_header(bearer(&resident_token))
            .to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    let request = test::TestRequest::get()
        .uri("/v1/analytics?period=2026-13")
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::get()
        .uri("/v1/analytics")
        .insert_header(bearer(&leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::get()
        .uri("/v1/analytics?period=2026-12")
        .insert_header(bearer(&admin_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(
        body["data"]["area_breakdown"]
            .as_array()
            .expect("breakdown")
            .len(),
        2
    );
}
