use serde::Serialize;
use sqlx::{PgPool, prelude::FromRow};

use crate::utils::{flake_id::generate_id, http::DeviceType};

#[derive(Serialize, FromRow, Debug)]
#[sqlx(rename_all = "camelCase")]
pub struct UserDevice {
    pub id: String,
    pub user_id: String,
    pub session_id: Option<String>,
}

pub async fn find_by_session_id(
    pool: &PgPool,
    id: String,
) -> Result<Option<UserDevice>, sqlx::Error> {
    sqlx::query_as!(
        UserDevice,
        r#"SELECT id, "userId" AS user_id, "sessionId" AS session_id FROM user_devices WHERE "sessionId" = $1"#,
        id
    )
    .fetch_optional(pool)
    .await
}

pub async fn upsert(
    pool: &PgPool,
    user_id: &str,
    session_id: &str,
    ip_address: &str,
    device_type: DeviceType,
) -> Result<(), sqlx::Error> {
    let id = generate_id();
    sqlx::query!(
        r#"
        INSERT INTO user_devices (id, "userId", "sessionId", "ipAddress", "deviceType", "lastSeenAt")
        VALUES ($1, $2, $3, $4, $5, NOW() AT TIME ZONE 'UTC')
        ON CONFLICT ("userId", "ipAddress", "sessionId")
        DO UPDATE SET
            "lastSeenAt" = EXCLUDED."lastSeenAt",
            "deviceType" = EXCLUDED."deviceType"
        "#,
        id,
        user_id,
        session_id,
        ip_address,
        device_type as i32
    )
    .execute(pool)
    .await?;

    Ok(())
}
