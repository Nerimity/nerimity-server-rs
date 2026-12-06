use std::net::SocketAddr;

use axum::{
    Json, Router,
    extract::{ConnectInfo, Path, State},
    http::HeaderMap,
    routing::get,
};
// use serde::Deserialize;

use crate::{
    AppState, api_error::ApiError, auth::auth_from_headers, db::user_repo::PublicUser,
    services::user_service,
};

// #[derive(Deserialize)]
// struct CreateMessageRequest {
//     content: String,
// }

// impl CreateMessageRequest {
//     fn validate(&self) -> Result<(), ApiError> {
//         if self.content.trim().is_empty() {
//             return Err(ApiError::unprocessable("content is required"));
//         }
//         Ok(())
//     }
// }

async fn get_user(
    Path(user_id): Path<String>,
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    // Json(body): Json<CreateMessageRequest>,
) -> Result<Json<PublicUser>, ApiError> {
    // body.validate()?;

    auth_from_headers(&headers, &addr, &state).await?;

    let user = user_service::get_user(&state, user_id).await?;

    match user {
        Some(user) => Ok(Json(user)),
        None => Err(ApiError::not_found("User not found.")),
    }
}

pub fn router() -> Router<AppState> {
    Router::new().route("/users/{user_id}", get(get_user))
}
