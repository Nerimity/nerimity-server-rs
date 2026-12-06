use crate::{
    AppState,
    api_error::ApiError,
    db::user_repo::{PublicUser, find_public_user_by_id},
};

pub async fn get_user(state: &AppState, user_id: String) -> Result<Option<PublicUser>, ApiError> {
    let user = find_public_user_by_id(&state.db, &user_id).await?;
    Ok(user)
}
