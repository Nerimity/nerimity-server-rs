use std::net::SocketAddr;

use axum::http::HeaderMap;

use crate::{
    AppState,
    api_error::ApiError,
    cache::{
        ip_cache_repo::{add_ip_allowed_to_cache, check_ip_allowed_from_cache},
        user_cache_repo::{
            AccountCache, ApplicationCache, UserCache, get_user_cache_by_session_id,
            store_user_cache, update_user_cache,
        },
    },
    db::{
        banned_ip_repo, suspension_repo,
        user_device_repo::{self},
        user_repo::{self},
    },
    jwt::decode_string_jwt,
    utils::http::{DeviceType, client_info},
};

pub struct AuthOptions<'a> {
    state: &'a AppState,
    token: Option<&'a str>,
    addr: &'a SocketAddr,
    headers: &'a HeaderMap,
}
pub async fn auth(opts: AuthOptions<'_>) -> Result<UserCache, ApiError> {
    let missing_token_err = || ApiError::unauthorized("Missing Token");
    let invalid_token_err = || ApiError::unauthorized("Invalid Token");

    let token = opts
        .token
        .or_else(|| opts.headers.get("Authorization")?.to_str().ok())
        .ok_or_else(missing_token_err)?;

    let decoded_token = decode_string_jwt(token, &opts.state.jwt_decode_key)?;

    let mut parts = decoded_token.split("-");

    let Some(session_id) = parts.next() else {
        return Err(missing_token_err());
    };

    let user_cache = get_user_cache_by_session_id(&opts.state.redis, session_id)
        .await
        .map_err(|_| ApiError::internal_server_error("Failed to authenticate. Try again later."))?;

    let info = client_info(&opts.headers, *opts.addr);

    let is_ip_allowed = check_ip_allowed_from_cache(&opts.state.redis, &info.ip)
        .await
        .map_err(|_| ApiError::internal_server_error("redis error"))?;

    if let Some(user_cache) = user_cache {
        if !is_ip_allowed && info.ip != user_cache.ip {
            check_and_update_user_ip(
                opts.state,
                &info.ip,
                &user_cache.id,
                session_id,
                info.device_type,
            )
            .await?;
        }
        return Ok(user_cache);
    }

    // database

    println!("{:#?}", info);

    println!("database checking...");

    let user_device = user_device_repo::find_by_session_id(&opts.state.db, session_id.to_string())
        .await?
        .ok_or_else(|| invalid_token_err())?;

    // check suspended
    let suspension = suspension_repo::find_by_user_id(&opts.state.db, &user_device.user_id)
        .await
        .map_err(|_| ApiError::internal_server_error("db error"))?;

    if let Some(suspension) = suspension {
        println!("{:#?}", suspension);
        return Err(ApiError::unauthorized("You are suspended."));
    }

    let user = user_repo::find_for_cache_by_id(&opts.state.db, &user_device.user_id)
        .await?
        .ok_or_else(|| invalid_token_err())?;

    let cache = UserCache {
        username: user.username,
        tag: user.tag,
        avatar: user.avatar,
        banner: user.banner,
        badges: user.badges,
        bot: user.bot,
        hex_color: user.hex_color,
        id: user.id,
        ip: info.ip,
        shadow_banned: user.shadow_banned,
        application: user.application.map(|a| ApplicationCache { id: a.id }),
        account: user.account.map(|a| AccountCache {
            id: a.id,
            email_confirmed: a.email_confirmed,
        }),
    };
    check_and_update_user_ip(
        opts.state,
        &cache.ip,
        &cache.id,
        session_id,
        info.device_type,
    )
    .await?;

    store_user_cache(&opts.state.redis, &cache, session_id.to_string())
        .await
        .map_err(|_| invalid_token_err())?;

    return Ok(cache);
}

pub async fn auth_from_headers(
    headers: &HeaderMap,
    addr: &SocketAddr,
    state: &AppState,
) -> Result<UserCache, ApiError> {
    auth(AuthOptions {
        token: None,
        state,
        addr: addr,
        headers: headers,
    })
    .await
}

pub async fn check_and_update_user_ip(
    state: &AppState,
    ip: &str,
    user_id: &str,
    session_id: &str,
    device_type: DeviceType,
) -> Result<(), ApiError> {
    let is_ip_banned = banned_ip_repo::is_ip_banned(&state.db, &ip).await?;
    user_device_repo::upsert(&state.db, user_id, session_id, ip, device_type).await?;

    if is_ip_banned {
        // TODO: THIS SHOULD BE added to the error too.
        //   data: {
        //     type: 'ip-ban',
        //     expire: ipBanned.expireAt,
        //   }
        print!("TODO: check_and_update_user_ip: implement missing data from json");
        return Err(ApiError::unauthorized("You are IP banned."));
    }

    add_ip_allowed_to_cache(&state.redis, &ip).await?;

    update_user_cache(&state.redis, user_id, |cache| cache.ip = ip.to_string()).await?;

    Ok(())
}
