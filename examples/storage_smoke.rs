use siaga_sampah_service::{
    config::Settings,
    storage::{ObjectStorage, ObjectStore},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let environment = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_owned());
    let env_file = if environment == "local" {
        ".env".to_owned()
    } else {
        format!(".env.{environment}")
    };
    let _ = dotenvy::from_filename(&env_file);

    let settings = Settings::load()?;
    let storage_settings = settings
        .storage()
        .ok_or_else(|| anyhow::anyhow!("object storage is not configured"))?;
    let storage = ObjectStorage::new(&storage_settings);

    let key = "tests/rust-smoke.txt";
    let contents = "Hello from the Siaga Sampah Rust service!\n";

    storage
        .put(
            key,
            contents.as_bytes().to_vec(),
            "text/plain; charset=utf-8",
        )
        .await?;
    println!("uploaded: {key}");

    let listed = storage.list("tests/").await?;
    println!("listed: {listed:?}");

    let bytes = storage.get(key).await?;
    println!("contents:\n{}", String::from_utf8_lossy(&bytes));

    storage.health().await?;
    println!("storage health: ok");

    Ok(())
}
