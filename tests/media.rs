mod common;

use std::sync::Arc;

use actix_web::{
    App,
    http::{StatusCode, header},
    middleware::from_fn,
    test, web,
};
use serde_json::Value;
use sqlx::PgPool;

use siaga_sampah_service::app::{configure, json_config, payload_config, query_config};
use siaga_sampah_service::shared::trace::trace_middleware;

use common::FakeStorage;

const BOUNDARY: &str = "----siaga-test-boundary";

macro_rules! init_app {
    ($pool:expr, $storage:expr) => {
        test::init_service(
            App::new()
                .app_data(web::Data::new(common::app_state_with_storage(
                    $pool.clone(),
                    $storage.clone(),
                )))
                .app_data(json_config())
                .app_data(query_config())
                .app_data(payload_config())
                .wrap(from_fn(trace_middleware))
                .configure(configure),
        )
        .await
    };
}

fn multipart_field(
    name: &str,
    filename: Option<&str>,
    content_type: Option<&str>,
    bytes: &[u8],
) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());

    let disposition = match filename {
        Some(filename) => {
            format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\n")
        }
        None => format!("Content-Disposition: form-data; name=\"{name}\"\r\n"),
    };
    body.extend_from_slice(disposition.as_bytes());

    if let Some(content_type) = content_type {
        body.extend_from_slice(format!("Content-Type: {content_type}\r\n").as_bytes());
    }
    body.extend_from_slice(b"\r\n");
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());

    body
}

macro_rules! upload_request {
    ($body:expr) => {
        test::TestRequest::post()
            .uri("/v1/medias")
            .insert_header((
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={BOUNDARY}"),
            ))
            .set_payload($body)
            .to_request()
    };
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_and_download_media(pool: PgPool) {
    let storage = Arc::new(FakeStorage::default());
    let app = init_app!(pool, storage);
    let bytes = b"fake png bytes";

    let request = upload_request!(multipart_field(
        "file",
        Some("photo.png"),
        Some("image/png"),
        bytes,
    ));
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let body: Value = test::read_body_json(response).await;
    let key = body["data"]["key"].as_str().expect("key").to_owned();
    let url = body["data"]["url"].as_str().expect("url").to_owned();

    assert!(key.starts_with("media/"));
    assert_eq!(url, format!("http://127.0.0.1:8080/v1/medias/{key}"));
    assert_eq!(body["data"]["content_type"], "image/png");
    assert_eq!(body["data"]["size_bytes"], bytes.len() as i64);

    assert_eq!(storage.object(&key), Some(bytes.to_vec()));

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM medias WHERE object_key = $1")
        .bind(&key)
        .fetch_one(&pool)
        .await
        .expect("media row");
    assert_eq!(count, 1);

    let request = test::TestRequest::get()
        .uri(&format!("/v1/medias/{key}"))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("image/png")
    );
    let downloaded = test::read_body(response).await;
    assert_eq!(downloaded.as_ref(), bytes);
}

#[sqlx::test(migrations = "./migrations")]
async fn upload_media_validates_type_size_and_presence(pool: PgPool) {
    let storage = Arc::new(FakeStorage::default());
    let app = init_app!(pool, storage);

    let request = upload_request!(multipart_field(
        "file",
        Some("note.txt"),
        Some("text/plain"),
        b"hello",
    ));
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value = test::read_body_json(response).await;
    assert_eq!(body["error"]["code"], "validation_error");
    assert!(body["error"]["details"]["file"].is_array());

    let request = upload_request!(multipart_field(
        "file",
        Some("photo.txt"),
        Some("image/png"),
        b"png bytes",
    ));
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let oversized = vec![0_u8; 2 * 1024 * 1024 + 1];
    let request = upload_request!(multipart_field(
        "file",
        Some("photo.jpg"),
        Some("image/jpeg"),
        &oversized,
    ));
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = upload_request!(multipart_field("other", None, None, b"not a file"));
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let request = test::TestRequest::get()
        .uri("/v1/medias/media/missing.png")
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
