use crate::models::authentication::Credentials;
use leptos::prelude::*;
use leptos::server;

#[server]
pub async fn check_login(credentials: Credentials) -> Result<(i64, String), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;
        use crate::services::session::SessionStore;
        use axum::Extension;
        use axum_extra::extract::cookie::{Cookie, SameSite};
        use http::header::{HeaderValue, SET_COOKIE};
        use http::StatusCode;
        use leptos_axum::{extract, ResponseOptions};

        let database = get_database();
        let Extension(sessions): Extension<SessionStore> = extract().await?;

        let result =
            services::authentication::check_login(credentials, database, &sessions)
                .await;

        let (token, username) = match result {
            Ok(pair) => pair,
            Err(e) => {
                let response = expect_context::<ResponseOptions>();
                response.set_status(StatusCode::UNAUTHORIZED);
                return Err(e);
            }
        };

        let session = services::session::get_session(&sessions, &token)
            .await?
            .ok_or_else(|| ServerFnError::new("Session introuvable après création"))?;

        let is_production = std::env::var("LEPTOS_SITE_ENV")
            .map(|v| v == "PROD")
            .unwrap_or(false);

        let cookie = Cookie::build(("session_token", token))
            .path("/")
            .http_only(true)
            .secure(is_production)
            .same_site(SameSite::Lax)
            .max_age(time::Duration::days(7))
            .build();

        let response = expect_context::<ResponseOptions>();
        response.insert_header(SET_COOKIE, HeaderValue::from_str(&cookie.to_string()).unwrap());

        Ok((session.user_id, username))
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}
#[server]
pub async fn check_logout() -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::services;
        use crate::services::session::SessionStore;
        use axum::Extension;
        use axum_extra::extract::cookie::CookieJar;
        use http::header::{HeaderValue, SET_COOKIE};
        use leptos_axum::{extract, ResponseOptions};

        let Extension(sessions): Extension<SessionStore> = extract().await?;
        let jar: CookieJar = extract().await?;

        if let Some(cookie) = jar.get("session_token") {
            let token = cookie.value().to_string();
            services::authentication::logout(&token, &sessions)
                .await?;
        }

        let response = expect_context::<ResponseOptions>();
        response.insert_header(
            SET_COOKIE,
            HeaderValue::from_str("session_token=; Path=/; Max-Age=0").unwrap(),
        );
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn get_current_user() -> Result<Option<(i64, String)>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::services;
        use crate::services::session::SessionStore;
        use axum::Extension;
        use axum_extra::extract::cookie::CookieJar;
        use leptos_axum::extract;

        let Extension(sessions): Extension<SessionStore> = extract().await?;
        let jar: CookieJar = extract().await?;

        let Some(cookie) = jar.get("session_token") else {
            return Ok(None);
        };

        services::authentication::verify_token(cookie.value(), &sessions)
            .await
            .map_err(ServerFnError::from)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn register(credentials: Credentials) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;
        let database = get_database();
        services::authentication::register(credentials, database)
            .await
            .map_err(ServerFnError::from)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}