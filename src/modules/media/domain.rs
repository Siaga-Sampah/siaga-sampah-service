use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Media {
    pub id: Uuid,
    pub object_key: String,
    pub original_name: Option<String>,
    pub content_type: String,
    pub size_bytes: i64,
}
