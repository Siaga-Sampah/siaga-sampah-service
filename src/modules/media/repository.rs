use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::Media;

#[derive(Debug, FromRow)]
struct MediaRow {
    id: Uuid,
    object_key: String,
    original_name: Option<String>,
    content_type: String,
    size_bytes: i64,
}

impl From<MediaRow> for Media {
    fn from(row: MediaRow) -> Self {
        Self {
            id: row.id,
            object_key: row.object_key,
            original_name: row.original_name,
            content_type: row.content_type,
            size_bytes: row.size_bytes,
        }
    }
}

pub struct NewMedia<'a> {
    pub object_key: &'a str,
    pub original_name: Option<&'a str>,
    pub content_type: &'a str,
    pub size_bytes: i64,
}

pub async fn insert(pool: &PgPool, media: &NewMedia<'_>) -> Result<Media, sqlx::Error> {
    let row = sqlx::query_as::<_, MediaRow>(
        "INSERT INTO medias (object_key, original_name, content_type, size_bytes)
         VALUES ($1, $2, $3, $4)
         RETURNING id, object_key, original_name, content_type, size_bytes",
    )
    .bind(media.object_key)
    .bind(media.original_name)
    .bind(media.content_type)
    .bind(media.size_bytes)
    .fetch_one(pool)
    .await?;

    Ok(row.into())
}

pub async fn find_by_key(pool: &PgPool, object_key: &str) -> Result<Option<Media>, sqlx::Error> {
    let row = sqlx::query_as::<_, MediaRow>(
        "SELECT id, object_key, original_name, content_type, size_bytes
         FROM medias
         WHERE object_key = $1 AND deleted = false
         LIMIT 1",
    )
    .bind(object_key)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(Media::from))
}
