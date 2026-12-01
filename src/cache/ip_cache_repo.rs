use redis::{AsyncCommands, aio::ConnectionManager};

use crate::cache::cache_keys::allowed_ip_set_key;

pub async fn check_ip_allowed_from_cache(
    redis: &ConnectionManager,
    ip: &String,
) -> redis::RedisResult<bool> {
    let mut conn = redis.clone();

    conn.sismember(allowed_ip_set_key(), ip).await
}
