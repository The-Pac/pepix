use crate::models::authentication::Credentials;
use crate::services::session::{create_session, delete_session, delete_sessions_for_user, SessionStore};
use crate::services::user::{create_user, get_user_from_credentials};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use leptos::prelude::ServerFnError;
use rand_core::OsRng;
use sqlx::SqlitePool;


pub async fn register(
    credentials: Credentials,
    pool: &SqlitePool,
) -> Result<(), ServerFnError> {
    let hash = hash_password(&credentials.password)?;
    create_user(&credentials.username, &hash, pool).await?;
    Ok(())
}

pub async fn check_login(
    credentials: Credentials,
    pool: &SqlitePool,
    sessions: &SessionStore,
) -> Result<(String, String), ServerFnError> {
    let user = get_user_from_credentials(&credentials.username, pool).await?;
    verify_password(&credentials.password, &user.argon2id)?;
    delete_sessions_for_user(sessions, user.id).await?;
    let token = create_session(sessions, user.id, user.username.clone()).await?;
    Ok((token, user.username))
}

pub async fn logout(token: &str, sessions: &SessionStore) -> Result<(), ServerFnError> {
    delete_session(sessions, token).await
}

pub async fn verify_token(
    token: &str,
    sessions: &SessionStore,
) -> Result<Option<(i64, String)>, ServerFnError> {
    let session = crate::services::session::get_session(sessions, token).await?;
    Ok(session.map(|s| (s.user_id, s.username)))
}

fn hash_password(password: &str) -> Result<String, ServerFnError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| ServerFnError::new(e.to_string()))
}

fn verify_password(password: &str, hash: &str) -> Result<(), ServerFnError> {
    let parsed_hash = PasswordHash::new(hash).map_err(|e| ServerFnError::new(e.to_string()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|e| ServerFnError::new(e.to_string()))
}