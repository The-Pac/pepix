
pub mod app;
pub mod components;
pub mod context;
pub mod error_template;
pub mod libs;

pub mod models;

pub mod server;
#[cfg(feature = "ssr")]
pub mod services;


#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
