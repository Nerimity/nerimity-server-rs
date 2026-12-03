use redis::{AsyncCommands, aio::ConnectionManager};

use crate::cache::cache_keys::allowed_ip_string_key;

const ALLOWED_IP_TTL_SECS: u64 = 60 * 60;

pub async fn check_ip_allowed_from_cache(
    redis: &ConnectionManager,
    ip: &str,
) -> redis::RedisResult<bool> {
    let mut conn = redis.clone();

    conn.exists(allowed_ip_string_key(ip)).await
}

pub async fn add_ip_allowed_to_cache(
    redis: &ConnectionManager,
    ip: &str,
) -> redis::RedisResult<()> {
    let mut conn = redis.clone();

    conn.set_ex(allowed_ip_string_key(ip), "1", ALLOWED_IP_TTL_SECS)
        .await
}
