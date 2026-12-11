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

macro_rules! leader_token {
    ($app:expr, $qr:expr) => {{
        let request = test::TestRequest::post()
            .uri("/v1/auth/qr/login")
            .set_json(json!({"qr_code": format!("leader:{}", $qr), "role": "leader"}))
            .to_request();
        let response = test::call_service(&$app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = test::read_body_json(response).await;
        body["data"]["access_token"]
            .as_str()
            .expect("leader token")
            .to_owned()
    }};
}

fn bearer(token: &str) -> (header::HeaderName, String) {
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

async fn seed_named_leader(pool: &PgPool, area_id: Uuid, login_qr_id: Uuid) -> Uuid {
    let user_id = common::seed_leader(pool, area_id, login_qr_id).await;
    sqlx::query("UPDATE user_leaders SET name = 'Hendra Wijaya' WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await
        .expect("name leader");
    user_id
}

#[sqlx::test(migrations = "./migrations")]
async fn resident_onboarding_and_crud_flow(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    seed_named_leader(&pool, area_id, leader_qr).await;
    let app = init_app!(pool);
    let token = leader_token!(app, leader_qr);

    let request = test::TestRequest::post()
        .uri("/v1/residents")
        .insert_header(bearer(&token))
        .set_json(json!({"area_id": area_id}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(response).await;
    let user_id = body["data"]["user_id"]
        .as_str()
        .expect("user id")
        .to_owned();
    let login_qr = body["data"]["login_qr"]
        .as_str()
        .expect("login qr")
        .to_owned();
    assert!(login_qr.starts_with("resident:"));
    assert_eq!(body["data"]["name"], Value::Null);
    assert_eq!(body["data"]["family_count"], 0);
    assert!(
        body["data"]["created_at"]
            .as_str()
            .is_some_and(|value| value.ends_with("+07:00"))
    );

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents?area_id={area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["user_id"], user_id.as_str());

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = test::TestRequest::patch()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .set_json(json!({
            "name": "Budi Santoso",
            "address": "Blok A2 No. 05",
            "family_count": 4,
            "photo_key": "avatar-budi.png"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["name"], "Budi Santoso");
    assert_eq!(body["data"]["family_count"], 4);
    assert_eq!(
        body["data"]["photo_key"],
        "http://127.0.0.1:8080/v1/medias/avatar-budi.png"
    );

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents?area_id={area_id}&search=Budi"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["meta"]["total"], 1);

    let request = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": login_qr, "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["user"]["profile_complete"], true);
    assert_eq!(body["data"]["is_new_user"], false);

    let request = test::TestRequest::patch()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .set_json(json!({"family_count": 0}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");

    let request = test::TestRequest::patch()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .set_json(json!({"address": null}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["address"], Value::Null);

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let deleted: bool = sqlx::query_scalar("SELECT deleted FROM users WHERE id = $1")
        .bind(Uuid::parse_str(&user_id).expect("uuid"))
        .fetch_one(&pool)
        .await
        .expect("user row");
    assert!(deleted);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents/{user_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn resident_endpoints_enforce_area_scope_and_role(pool: PgPool) {
    let area_a = common::seed_area(&pool, "03").await;
    let area_b = common::seed_area(&pool, "04").await;
    let leader_qr = Uuid::new_v4();
    seed_named_leader(&pool, area_a, leader_qr).await;

    let resident_qr = Uuid::new_v4();
    let resident_id = common::seed_resident(&pool, area_b, resident_qr).await;

    let app = init_app!(pool);
    let token = leader_token!(app, leader_qr);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents?area_id={area_b}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::post()
        .uri("/v1/residents")
        .insert_header(bearer(&token))
        .set_json(json!({"area_id": area_b}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);

    let request = test::TestRequest::post()
        .uri("/v1/residents")
        .insert_header(bearer(&token))
        .set_json(json!({"area_id": Uuid::new_v4()}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let uri = format!("/v1/residents/{resident_id}");
    for request in [
        test::TestRequest::get()
            .uri(&uri)
            .insert_header(bearer(&token))
            .to_request(),
        test::TestRequest::patch()
            .uri(&uri)
            .insert_header(bearer(&token))
            .set_json(json!({}))
            .to_request(),
        test::TestRequest::delete()
            .uri(&uri)
            .insert_header(bearer(&token))
            .to_request(),
    ] {
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    let request = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("resident:{resident_qr}"), "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    let resident_token = body["data"]["access_token"]
        .as_str()
        .expect("resident token");

    let request = test::TestRequest::get()
        .uri(&format!("/v1/residents?area_id={area_b}"))
        .insert_header(bearer(resident_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(migrations = "./migrations")]
async fn create_resident_validates_area_id(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    seed_named_leader(&pool, area_id, leader_qr).await;
    let app = init_app!(pool);
    let token = leader_token!(app, leader_qr);

    let request = test::TestRequest::post()
        .uri("/v1/residents")
        .insert_header(bearer(&token))
        .set_json(json!({}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");

    let request = test::TestRequest::post()
        .uri("/v1/residents")
        .insert_header(bearer(&token))
        .set_json(json!({"area_id": "not-a-uuid"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_resident_rejects_references(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let leader_qr = Uuid::new_v4();
    seed_named_leader(&pool, area_id, leader_qr).await;
    let resident_id = common::seed_resident(&pool, area_id, Uuid::new_v4()).await;

    sqlx::query(
        "INSERT INTO pickup_requests
            (area_id, user_id, user_name, user_address, event_type, pickup_date)
         VALUES ($1, $2, 'Budi', 'Blok A2', 'Pengajian', CURRENT_DATE + 1)",
    )
    .bind(area_id)
    .bind(resident_id)
    .execute(&pool)
    .await
    .expect("pickup reference");

    let app = init_app!(pool);
    let token = leader_token!(app, leader_qr);

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/residents/{resident_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "conflict");

    sqlx::query("UPDATE pickup_requests SET deleted = true, deleted_at = now() WHERE user_id = $1")
        .bind(resident_id)
        .execute(&pool)
        .await
        .expect("soft delete pickup");

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/residents/{resident_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}
