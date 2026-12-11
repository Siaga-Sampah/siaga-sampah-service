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
async fn area_crud_qr_and_validation_flow(pool: PgPool) {
    common::seed_admin(&pool).await;
    let app = init_app!(pool);
    let token = admin_token!(app);

    let request = test::TestRequest::post()
        .uri("/v1/areas")
        .insert_header(bearer(&token))
        .set_json(json!({
            "rt_no": "03",
            "rw_no": "02",
            "sub_district": "Melati",
            "district": "Sukamaju",
            "city": "Kota Bekasi"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(response).await;
    let area_id = body["data"]["id"].as_str().expect("area id").to_owned();
    let area_qr_id = body["data"]["area_qr_id"]
        .as_str()
        .expect("area qr")
        .to_owned();
    assert!(
        body["data"]["leader_login_qr"]
            .as_str()
            .is_some_and(|qr| qr.starts_with("leader:"))
    );
    assert!(
        body["data"]["collector_login_qr"]
            .as_str()
            .is_some_and(|qr| qr.starts_with("collector:"))
    );

    let request = test::TestRequest::get()
        .uri("/v1/areas?search=Melati&active=true&page=1&per_page=20")
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let status = response.status();
    let body: Value = test::read_body_json(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["id"], area_id);

    let request = test::TestRequest::patch()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .set_json(json!({"sub_district": "Melati Barat", "active": false}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["sub_district"], "Melati Barat");
    assert_eq!(body["data"]["active"], false);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/areas/validate?qr_code=area:{area_qr_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["reason"], "area_inactive");

    let request = test::TestRequest::patch()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .set_json(json!({"active": true}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let request = test::TestRequest::post()
        .uri(&format!("/v1/areas/{area_id}/qr/regenerate"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    let new_area_qr_id = body["data"]["area_qr_id"].as_str().expect("new qr");
    assert_ne!(new_area_qr_id, area_qr_id);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/areas/validate?qr_code=area:{area_qr_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["reason"], "qr_not_found");

    let request = test::TestRequest::get()
        .uri(&format!("/v1/areas/validate?qr_code=area:{new_area_qr_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["valid"], true);
    assert_eq!(body["data"]["qr_type"], "area");

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[sqlx::test(migrations = "./migrations")]
async fn create_area_rejects_duplicates_and_blank_fields(pool: PgPool) {
    common::seed_admin(&pool).await;
    let app = init_app!(pool);
    let token = admin_token!(app);

    let payload = json!({
        "rt_no": "03",
        "rw_no": "02",
        "sub_district": "Melati",
        "district": "Sukamaju",
        "city": "Kota Bekasi"
    });

    let request = test::TestRequest::post()
        .uri("/v1/areas")
        .insert_header(bearer(&token))
        .set_json(payload.clone())
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let request = test::TestRequest::post()
        .uri("/v1/areas")
        .insert_header(bearer(&token))
        .set_json(payload)
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "conflict");

    let request = test::TestRequest::post()
        .uri("/v1/areas")
        .insert_header(bearer(&token))
        .set_json(json!({
            "rt_no": "   ",
            "rw_no": "02",
            "sub_district": "Melati",
            "district": "Sukamaju",
            "city": "Kota Bekasi"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");
    assert!(body["error"]["details"]["rt_no"].is_array());
}

#[sqlx::test(migrations = "./migrations")]
async fn validate_area_reports_unsupported_and_malformed_qr(pool: PgPool) {
    common::seed_admin(&pool).await;
    let app = init_app!(pool);
    let token = admin_token!(app);

    let request = test::TestRequest::get()
        .uri(&format!(
            "/v1/areas/validate?qr_code=resident:{}",
            Uuid::new_v4()
        ))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["valid"], false);
    assert_eq!(body["data"]["qr_type"], "resident");
    assert_eq!(body["data"]["reason"], "unsupported_qr_type");

    let request = test::TestRequest::get()
        .uri("/v1/areas/validate?qr_code=not-a-qr")
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");

    let request = test::TestRequest::get()
        .uri("/v1/areas/validate")
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");
}

#[sqlx::test(migrations = "./migrations")]
async fn area_endpoints_require_admin(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let login_qr_id = Uuid::new_v4();
    common::seed_leader(&pool, area_id, login_qr_id).await;
    let app = init_app!(pool);

    let request = test::TestRequest::get().uri("/v1/areas").to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let login = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("leader:{login_qr_id}"), "role": "leader"}))
        .to_request();
    let response = test::call_service(&app, login).await;
    let body: Value = test::read_body_json(response).await;
    let leader_token = body["data"]["access_token"].as_str().expect("leader token");

    let request = test::TestRequest::get()
        .uri("/v1/areas")
        .insert_header(bearer(leader_token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "permission_denied");
}

#[sqlx::test(migrations = "./migrations")]
async fn delete_soft_deletes_an_unreferenced_area(pool: PgPool) {
    common::seed_admin(&pool).await;
    let area_id = common::seed_area(&pool, "09").await;
    let app = init_app!(pool);
    let token = admin_token!(app);

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let request = test::TestRequest::delete()
        .uri(&format!("/v1/areas/{area_id}"))
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
