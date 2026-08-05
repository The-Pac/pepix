use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct User {
    pub id: i64,
    pub username: String,
    pub argon2id: String,
    pub created_at: i64,
}
