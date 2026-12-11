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

use siaga_sampah_service::app::configure;
use siaga_sampah_service::shared::trace::trace_middleware;

macro_rules! init_app {
    ($pool:expr) => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(common::app_state($pool.clone())))
                .wrap(from_fn(trace_middleware))
                .configure(configure),
        )
        .await
    };
}

fn bearer(token: &str) -> (header::HeaderName, String) {
    (header::AUTHORIZATION, format!("Bearer {token}"))
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_login_returns_token_and_user(pool: PgPool) {
    common::seed_admin(&pool).await;
    let app = init_app!(pool);

    let request = test::TestRequest::post()
        .uri("/v1/auth/admin/login")
        .set_json(json!({"email": "admin@siaga-sampah.id", "password": "admin"}))
        .to_request();

    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["user"]["role"], "admin");
    assert_eq!(body["data"]["user"]["profile_complete"], true);
    assert_eq!(body["data"]["token_type"], "Bearer");
    assert_eq!(body["data"]["expires_in"], 604_800);
    assert!(
        body["data"]["access_token"]
            .as_str()
            .is_some_and(|token| !token.is_empty())
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_login_rejects_invalid_input_and_credentials(pool: PgPool) {
    let admin_id = common::seed_admin(&pool).await;
    let app = init_app!(pool);

    let both = test::TestRequest::post()
        .uri("/v1/auth/admin/login")
        .set_json(json!({
            "email": "admin@siaga-sampah.id",
            "phone": "081234567890",
            "password": "admin"
        }))
        .to_request();
    let response = test::call_service(&app, both).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");

    let wrong_password = test::TestRequest::post()
        .uri("/v1/auth/admin/login")
        .set_json(json!({"email": "admin@siaga-sampah.id", "password": "nope"}))
        .to_request();
    let response = test::call_service(&app, wrong_password).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "auth_error");

    let unknown = test::TestRequest::post()
        .uri("/v1/auth/admin/login")
        .set_json(json!({"email": "missing@siaga-sampah.id", "password": "admin"}))
        .to_request();
    let response = test::call_service(&app, unknown).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "not_found");

    sqlx::query("UPDATE users SET active = false WHERE id = $1")
        .bind(admin_id)
        .execute(&pool)
        .await
        .expect("deactivate admin");

    let inactive = test::TestRequest::post()
        .uri("/v1/auth/admin/login")
        .set_json(json!({"email": "admin@siaga-sampah.id", "password": "admin"}))
        .to_request();
    let response = test::call_service(&app, inactive).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "permission_denied");
}

#[sqlx::test(migrations = "./migrations")]
async fn leader_qr_login_then_profile_completion(pool: PgPool) {
    let area_id = common::seed_area(&pool, "03").await;
    let login_qr_id = Uuid::new_v4();
    common::seed_leader(&pool, area_id, login_qr_id).await;
    let app = init_app!(pool);

    let request = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("leader:{login_qr_id}"), "role": "leader"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);

    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["is_new_user"], true);
    assert_eq!(body["data"]["user"]["profile_complete"], false);
    assert_eq!(
        body["data"]["user"]["profile"]["area_id"],
        area_id.to_string()
    );

    let token = body["data"]["access_token"]
        .as_str()
        .expect("access token")
        .to_owned();

    let request = test::TestRequest::get()
        .uri("/v1/auth/me")
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["profile_complete"], false);

    let request = test::TestRequest::patch()
        .uri("/v1/auth/me")
        .insert_header(bearer(&token))
        .set_json(json!({"name": "Hendra Wijaya"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["profile_complete"], true);
    assert_eq!(body["data"]["profile"]["name"], "Hendra Wijaya");

    let request = test::TestRequest::post()
        .uri("/v1/auth/logout")
        .insert_header(bearer(&token))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test(migrations = "./migrations")]
async fn resident_first_login_requires_name_and_address(pool: PgPool) {
    let area_id = common::seed_area(&pool, "04").await;
    let login_qr_id = Uuid::new_v4();
    common::seed_resident(&pool, area_id, login_qr_id).await;
    let app = init_app!(pool);

    let request = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("resident:{login_qr_id}"), "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["is_new_user"], true);
    assert_eq!(body["data"]["user"]["profile_complete"], false);
    let token = body["data"]["access_token"]
        .as_str()
        .expect("access token")
        .to_owned();

    let request = test::TestRequest::patch()
        .uri("/v1/auth/me")
        .insert_header(bearer(&token))
        .set_json(json!({"name": "Budi Santoso"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["profile_complete"], false);

    let request = test::TestRequest::patch()
        .uri("/v1/auth/me")
        .insert_header(bearer(&token))
        .set_json(json!({"address": "Blok A2 No. 05", "family_count": 4}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["profile_complete"], true);
    assert_eq!(body["data"]["profile"]["family_count"], 4);

    let request = test::TestRequest::patch()
        .uri("/v1/auth/me")
        .insert_header(bearer(&token))
        .set_json(json!({"family_count": 0}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");
    assert!(body["error"]["details"]["family_count"].is_array());

    let request = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("resident:{login_qr_id}"), "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, request).await;
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["data"]["is_new_user"], false);
    assert_eq!(body["data"]["user"]["profile_complete"], true);
}

#[sqlx::test(migrations = "./migrations")]
async fn qr_login_rejects_wrong_type_unknown_and_inactive(pool: PgPool) {
    let area_id = common::seed_area(&pool, "05").await;
    let login_qr_id = Uuid::new_v4();
    let leader_id = common::seed_leader(&pool, area_id, login_qr_id).await;
    let app = init_app!(pool);

    let wrong_type = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("leader:{login_qr_id}"), "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, wrong_type).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "auth_error");

    let admin_role = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("leader:{login_qr_id}"), "role": "admin"}))
        .to_request();
    let response = test::call_service(&app, admin_role).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "auth_error");

    let unknown = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("resident:{}", Uuid::new_v4()), "role": "resident"}))
        .to_request();
    let response = test::call_service(&app, unknown).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "not_found");

    let malformed = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": "not-a-qr", "role": "leader"}))
        .to_request();
    let response = test::call_service(&app, malformed).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");

    sqlx::query("UPDATE users SET active = false WHERE id = $1")
        .bind(leader_id)
        .execute(&pool)
        .await
        .expect("deactivate leader");

    let inactive = test::TestRequest::post()
        .uri("/v1/auth/qr/login")
        .set_json(json!({"qr_code": format!("leader:{login_qr_id}"), "role": "leader"}))
        .to_request();
    let response = test::call_service(&app, inactive).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "permission_denied");
}

#[sqlx::test(migrations = "./migrations")]
async fn protected_endpoints_require_a_valid_bearer_token(pool: PgPool) {
    let app = init_app!(pool);

    for (method, uri) in [
        (test::TestRequest::get(), "/v1/auth/me"),
        (test::TestRequest::patch(), "/v1/auth/me"),
        (test::TestRequest::post(), "/v1/auth/logout"),
    ] {
        let request = method.uri(uri).to_request();
        let response = test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{uri}");
        let body: Value = test::read_body_json(response).await;
        assert_eq!(body["error"]["code"], "unauthorized");
    }

    let request = test::TestRequest::get()
        .uri("/v1/auth/me")
        .insert_header(bearer("not-a-jwt"))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
