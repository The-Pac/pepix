use serde::{Deserialize, Serialize};

pub const SESSION_TTL_SECS: u64 = 60 * 60 * 24 * 7;

#[derive(Debug, Clone)]
pub struct SessionData {
    pub user_id:    i64,
    pub username:   String,
    pub expires_at: u64,
}



#[derive(Serialize, Deserialize)]
pub struct Token {
    pub value: String,
}