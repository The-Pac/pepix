use crate::models::session::SessionData;
use crate::libs::tool::now_unix;
use leptos::prelude::ServerFnError;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

pub type SessionStore = Arc<RwLock<HashMap<String, SessionData>>>;

pub fn new_session_store() -> SessionStore {
    Arc::new(RwLock::new(HashMap::new()))
}

pub async fn create_session(
    store: &SessionStore,
    user_id: i64,
    username: String,
) -> Result<String, ServerFnError> {
    let token = Uuid::new_v4().to_string();
    let expires_at = now_unix() + crate::models::session::SESSION_TTL_SECS;
    store.write().await.insert(
        token.clone(),
        SessionData {
            user_id,
            username,
            expires_at,
        },
    );
    Ok(token)
}

pub async fn get_session(
    store: &SessionStore,
    token: &str,
) -> Result<Option<SessionData>, ServerFnError> {
    let guard = store.read().await;
    let session = match guard.get(token) {
        Some(s) => s,
        None => return Ok(None),
    };
    if session.expires_at < now_unix() {
        return Ok(None);
    }
    Ok(Some(session.clone()))
}

pub async fn delete_session(store: &SessionStore, token: &str) -> Result<(), ServerFnError> {
    store.write().await.remove(token);
    Ok(())
}

pub async fn delete_sessions_for_user(
    store: &SessionStore,
    user_id: i64,
) -> Result<(), ServerFnError> {
    store.write().await.retain(|_, s| s.user_id != user_id);
    Ok(())
}

pub async fn purge_expired(store: &SessionStore) -> Result<(), ServerFnError> {
    let now = now_unix();
    store.write().await.retain(|_, s| s.expires_at >= now);
    Ok(())
}