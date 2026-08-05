use crate::context::authentication_context::use_authentication;
use crate::models::authentication::Credentials;
use crate::server::authentication::check_login;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::{component, view, IntoView};

#[component]
pub fn Authentication() -> impl IntoView {
    stylance::import_style!(#[allow(dead_code)]style, "style/authentication.module.scss");
    let auth = use_authentication();
    let credentials = RwSignal::new(Credentials {
        username: "".to_string(),
        password: "".to_string(),
    });
    let error_message = RwSignal::new(Option::<String>::None);
    let is_loading = RwSignal::new(false);
    let authenticate = move |_| {
        error_message.set(None);
        let creds = credentials.get_untracked();
        let username = creds.username.trim().to_lowercase();

        if username.is_empty() || creds.password.is_empty() {
            error_message.set(Some("Identifiant et mot de passe requis".to_string()));
            return;
        }
        if username.len() > 64 || creds.password.len() > 256 {
            error_message.set(Some("Champ trop long".to_string()));
            return;
        }
        is_loading.set(true);
        let creds = Credentials { username: username.to_string(), password: creds.password };
        spawn_local(async move {
            match check_login(creds).await {
                Ok((user_id, username)) => {
                    auth.user.set(Some((user_id, username)));
                    credentials.set(Credentials { username: "".to_string(), password: "".to_string() });
                }
                Err(_) => {
                    error_message.set(Some("Identifiant ou mot de passe incorrect".to_string()));
                }
            }
            is_loading.set(false);
        });
    };
    view! {
        <div class=style::credential_container>
            <div class=style::brand_block>
                <h1 class=style::brand>"PÉPIX"</h1>
                <p class=style::credit>
                    "Développé par "

                    <a    href="https://arsac-baptiste.dev"
                        target="_blank"
                        rel="noopener noreferrer"
                    >
                        "Baptiste Arsac"
                    </a>
                </p>
            </div>

            <label class=style::username>
                "Identifiant"
                <input
                    name="username"
                    id="username"
                    autocomplete="username"
                    type="text"
                    prop:value=move || credentials.get().username.clone()
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        credentials.update(|c| c.username = value);
                    }
                />
            </label>
            <label class=style::password>
                "Mot de passe"
                <input
                    type="password"
                    name="password"
                    id="password"
                    autocomplete="current-password"
                    prop:value=move || credentials.get().password.clone()
                    on:input=move |event| {
                        let value = event_target_value(&event);
                        credentials.update(|c| c.password = value);
                    }
                />
            </label>
            <Show when=move || error_message.get().is_some()>
                <p class=style::error>{move || error_message.get().unwrap_or_default()}</p>
            </Show>
            <button
                class=style::connect
                disabled=move || is_loading.get()
                on:click=authenticate
            >
                {move || if is_loading.get() { "Connexion..." } else { "Connexion" }}
            </button>
        </div>
    }
}