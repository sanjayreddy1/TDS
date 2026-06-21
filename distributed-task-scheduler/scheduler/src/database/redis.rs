use redis::{aio::ConnectionManager, Client};

pub async fn create_redis_client(redis_url: &str) -> Result<ConnectionManager, String> {
    let client = Client::open(redis_url).map_err(|e| format!("Redis client error: {}", e))?;
    ConnectionManager::new(client)
        .await
        .map_err(|e| format!("Redis connection error: {}", e))
}
