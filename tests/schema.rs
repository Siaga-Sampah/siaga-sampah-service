use sqlx::PgPool;
use uuid::Uuid;

async fn insert_user(pool: &PgPool, email: &str, role: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (role_id, email, password)
         SELECT id, $1, 'test-hash' FROM roles WHERE code = $2
         RETURNING id",
    )
    .bind(email)
    .bind(role)
    .fetch_one(pool)
    .await
    .expect("insert user")
}

async fn insert_area(pool: &PgPool, rt_no: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO areas (area_qr_id, rt_no, rw_no, sub_district, district, city)
         VALUES ($1, $2, '02', 'Melati', 'Sukamaju', 'Kota Bekasi')
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(rt_no)
    .fetch_one(pool)
    .await
    .expect("insert area")
}

#[sqlx::test(migrations = "./migrations")]
async fn roles_are_seeded(pool: PgPool) {
    let codes: Vec<String> =
        sqlx::query_scalar("SELECT code FROM roles WHERE deleted = false ORDER BY code")
            .fetch_all(&pool)
            .await
            .expect("select roles");

    assert_eq!(
        codes,
        vec![
            "admin".to_owned(),
            "collector".to_owned(),
            "leader".to_owned(),
            "resident".to_owned()
        ]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn soft_deleted_email_can_be_reused(pool: PgPool) {
    let first = insert_user(&pool, "same@example.com", "resident").await;

    let duplicate = sqlx::query(
        "INSERT INTO users (role_id, email) SELECT id, $1 FROM roles WHERE code = 'resident'",
    )
    .bind("same@example.com")
    .execute(&pool)
    .await;
    assert!(
        duplicate.is_err(),
        "duplicate active email must be rejected"
    );

    sqlx::query("UPDATE users SET deleted = true, deleted_at = now() WHERE id = $1")
        .bind(first)
        .execute(&pool)
        .await
        .expect("soft delete user");

    insert_user(&pool, "same@example.com", "resident").await;
}

#[sqlx::test(migrations = "./migrations")]
async fn area_address_is_unique(pool: PgPool) {
    insert_area(&pool, "03").await;

    let duplicate = sqlx::query(
        "INSERT INTO areas (area_qr_id, rt_no, rw_no, sub_district, district, city)
         VALUES ($1, '03', '02', 'Melati', 'Sukamaju', 'Kota Bekasi')",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await;

    assert!(
        duplicate.is_err(),
        "duplicate area address must be rejected"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn only_one_in_progress_scan_per_user_and_area(pool: PgPool) {
    let area_id = insert_area(&pool, "04").await;
    let collector_id = insert_user(&pool, "collector@example.com", "collector").await;

    let first: Uuid = sqlx::query_scalar(
        "INSERT INTO collection_scans (area_id, user_id, start_photo_key)
         VALUES ($1, $2, 'arrival-01.jpg') RETURNING id",
    )
    .bind(area_id)
    .bind(collector_id)
    .fetch_one(&pool)
    .await
    .expect("insert first scan");

    let second = sqlx::query(
        "INSERT INTO collection_scans (area_id, user_id, start_photo_key)
         VALUES ($1, $2, 'arrival-02.jpg')",
    )
    .bind(area_id)
    .bind(collector_id)
    .execute(&pool)
    .await;
    assert!(second.is_err(), "second in-progress scan must be rejected");

    sqlx::query(
        "UPDATE collection_scans
         SET status = 'completed', completed_at = now(), completion_photo_key = 'done.jpg',
             estimated_volume = 'small', volume_liters = 120
         WHERE id = $1",
    )
    .bind(first)
    .execute(&pool)
    .await
    .expect("complete first scan");

    sqlx::query(
        "INSERT INTO collection_scans (area_id, user_id, start_photo_key)
         VALUES ($1, $2, 'arrival-03.jpg')",
    )
    .bind(area_id)
    .bind(collector_id)
    .execute(&pool)
    .await
    .expect("a new scan is allowed after completion");
}
