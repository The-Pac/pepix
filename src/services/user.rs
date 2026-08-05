use crate::models::user::User;
use leptos::prelude::ServerFnError;
use sqlx::SqlitePool;

pub async fn get_users(pool: &SqlitePool) -> Result<Vec<User>, ServerFnError> {
    sqlx::query_as::<_, User>("SELECT * FROM user")
        .fetch_all(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

pub async fn get_user_from_credentials(
    username: &str,
    pool: &SqlitePool,
) -> Result<User, ServerFnError> {
    sqlx::query_as::<_, User>("SELECT * FROM user WHERE username = ?")
        .bind(username)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

pub async fn get_user_from_id(user_id: i64, pool: &SqlitePool) -> Result<User, ServerFnError> {
    sqlx::query_as::<_, User>("SELECT * FROM user WHERE id = ?")
        .bind(user_id)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

pub async fn create_user(
    username: &str,
    argon2id: &str,
    pool: &SqlitePool,
) -> Result<User, ServerFnError> {
    sqlx::query_as::<_, User>(
        "INSERT INTO user (username, argon2id) VALUES (?, ?) RETURNING *",
    )
        .bind(username)
        .bind(argon2id)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}