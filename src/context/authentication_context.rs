use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct AuthenticationContext {
    pub user: RwSignal<Option<(i64, String)>>,
}

impl AuthenticationContext {
    pub fn new() -> Self {
        Self {
            user: RwSignal::new(None),
        }
    }

    pub fn is_logged_in(&self) -> bool {
        self.user.get().is_some()
    }

    pub fn clear(&self) {
        self.user.set(None);
    }
}

pub fn provide_authentication_context() {
    provide_context(AuthenticationContext::new());
}

pub fn use_authentication() -> AuthenticationContext {
    use_context::<AuthenticationContext>().expect("AuthenticationContext not found")
}