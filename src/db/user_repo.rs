use serde::{Deserialize, Serialize};
use sqlx::{PgPool, types::Json};

#[derive(Serialize, Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerClan {
    tag: String,
    icon: String,
    server_id: String,
}

#[derive(Serialize, Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    bio: Option<String>,

    bg_color_one: Option<String>,
    bg_color_two: Option<String>,
    primary_color: Option<String>,
    font: Option<u32>,
    clan: Option<ServerClan>,
}

#[derive(Serialize, Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicUser {
    pub id: String,
    pub username: String,
    pub tag: String,

    pub hex_color: Option<String>,
    pub badges: u32,
    pub bot: Option<bool>,

    pub avatar: Option<String>,
    pub banner: Option<String>,

    pub profile: Option<UserProfile>,
}

impl From<&User> for PublicUser {
    fn from(u: &User) -> Self {
        Self {
            id: u.id.clone(),
            username: u.username.clone(),
            tag: u.tag.clone(),
            avatar: u.avatar.clone(),
            badges: u.badges.clone(),
            banner: u.banner.clone(),
            bot: u.bot.clone(),
            hex_color: u.hex_color.clone(),
            profile: u.profile.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: String,
    pub username: String,
    pub hex_color: Option<String>,
    pub tag: String,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub badges: u32,
    pub bot: Option<bool>,
    pub account: Option<Account>,
    pub application: Option<Application>,
    pub shadow_banned: Option<bool>,
    pub profile: Option<UserProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub email_confirmed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Application {
    pub id: String,
}

pub async fn find_for_cache_by_id(
    pool: &PgPool,
    user_id: &str,
) -> Result<Option<User>, sqlx::Error> {
    let row: Option<Json<User>> = sqlx::query_scalar!(
        r#"
        SELECT to_jsonb(u) || jsonb_build_object(
            'account', (
                SELECT jsonb_build_object(
                    'id', a.id,
                    'emailConfirmed', a."emailConfirmed"
                )
                FROM accounts a
                WHERE a."userId" = u.id
                LIMIT 1
            ),
            'application', (
                SELECT jsonb_build_object('id', app.id)
                FROM applications app
                WHERE app."botUserId" = u.id
                LIMIT 1
            ),
            'ip', (
                SELECT ud."ipAddress"
                FROM user_devices ud
                WHERE ud."userId" = u.id
                ORDER BY ud."lastSeenAt" DESC
                LIMIT 1
            ),
            'shadowBanned', EXISTS(
                SELECT 1
                FROM shadow_bans sb
                WHERE sb."userId" = u.id
            )
        ) AS "user!: Json<User>"
        FROM users u
        WHERE u.id = $1
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|Json(user)| user))
}

pub async fn find_public_user_by_id(
    pool: &PgPool,
    user_id: &str,
) -> Result<Option<PublicUser>, sqlx::Error> {
    let row = sqlx::query_scalar!(
        r#"
        SELECT data AS "data!: Json<PublicUser>"
        FROM full_public_users
        WHERE id = $1
        "#,
        user_id
    )
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|Json(user)| user))
}
