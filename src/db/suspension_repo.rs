use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};

use crate::db::user_repo::PublicUser;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Suspension {
    pub id: String,

    pub user_id: String,
    pub suspend_by: Option<PublicUser>,
    pub reason: Option<String>,
    pub expire_at: Option<i64>,
}

// finds and returns suspension.
// if date does not exist, expire forever,
// if expired. delete.
pub async fn find_by_user_id(
    pool: &PgPool,
    user_id: &str,
) -> Result<Option<Suspension>, sqlx::Error> {
    let row: Option<Json<Suspension>> = sqlx::query_scalar!(
        r#"
    SELECT to_jsonb(s) || jsonb_build_object(
        'suspendBy', (
            SELECT su.data
            FROM basic_public_users su
            WHERE id = s."suspendedById"
        ),
        'expireAt', (EXTRACT(EPOCH FROM s."expireAt") * 1000)::bigint
    ) AS "suspension!: Json<Suspension>"
    FROM suspensions s
    WHERE s."userId" = $1
    "#,
        user_id
    )
    .fetch_optional(pool)
    .await?;

    let Some(Json(suspension)) = row else {
        return Ok(None);
    };

    let Some(expire_at) = suspension.expire_at else {
        return Ok(Some(suspension));
    };

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_millis() as i64;

    if expire_at <= now {
        sqlx::query("DELETE FROM suspensions WHERE id = $1")
            .bind(&suspension.id)
            .execute(pool)
            .await?;

        return Ok(None);
    }

    Ok(Some(suspension))
}
