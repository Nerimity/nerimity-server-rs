const PREFIX: &str = "NERIMITY_";
pub fn user_cache_key(user_id: &str) -> String {
    format!("{PREFIX}USER:{user_id}")
}

pub fn session_id_to_user_id_key(session_id: &str) -> String {
    format!("{PREFIX}SESSION_USER_ID:{session_id}")
}

pub fn allowed_ip_string_key(ip: &str) -> String {
    format!("{PREFIX}ALLOWED_IP:{}", ip)
}
