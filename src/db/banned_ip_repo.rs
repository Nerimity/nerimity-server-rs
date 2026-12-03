use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::chrono::Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedIp {
    pub expire_at: i64,
}

// finds and returns banned ip.
// if expired. delete.
pub async fn is_ip_banned(pool: &PgPool, ip: &str) -> Result<bool, sqlx::Error> {
    let row = sqlx::query_scalar!(
        r#"
    SELECT "expireAt"
    FROM banned_ips
    WHERE "ipAddress" = $1
    "#,
        ip
    )
    .fetch_optional(pool)
    .await?;

    let Some(expire_at) = row else {
        return Ok(false);
    };

    if expire_at <= Utc::now().naive_utc() {
        sqlx::query!(r#"DELETE FROM banned_ips WHERE "ipAddress" = $1"#, ip)
            .execute(pool)
            .await?;

        return Ok(false);
    }

    Ok(true)
}
