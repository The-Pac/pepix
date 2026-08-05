use crate::error_template::{AppError, ErrorTemplate};
use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Link, Meta, MetaTags, Script, Style, Stylesheet, Title};
use leptos_router::components::RoutingProgress;
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};
use std::time::Duration;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="fr">
            <head>
                <Meta name="description" content="Développeur Full Stack à Montpellier, je crée des applications modernes et des sites web sur mesure. Disponible en CDI, freelance ou pour votre projet digital."/>

                <Meta http_equiv="Content-Type" content="charset=utf-8"/>
                <Meta name="viewport" content="width=device-width, initial-scale=1"/>
                <Meta name="author" content="Arsac Baptiste"/>
                <Meta name="theme-color" content="#214f46"/>
                <Meta name="robots" content="index, follow"/>

                <Meta property="og:title" content="Pépix"/>
                <Meta property="og:description" content="Développeur Full Stack à Montpellier, \
                spécialisé en applications web modernes et sites sur mesure. Découvrez mes projets." />
                <Meta property="og:type" content="website"/>
                <Meta property="og:url" content="https://www.pepix.arsac-baptiste.dev"/>
                <Meta property="og:image" content="https://www.pepix.arsac-baptiste.dev/image/me.webp"/>

                <Link rel="icon" href="/favicon.ico" type_="image/x-icon"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
                <Script type_="application/ld+json">
                    {r#"
                    [
                        {
                            "@context": "https://schema.org",
                            "@type": "Person",
                            "name": "Arsac Baptiste",
                            "url": "https://pepix.arsac-baptiste.dev",
                            "image": "https://pepix.arsac-baptiste.dev/image/me.webp",
                            "address": {
                                "@type": "PostalAddress",
                                "addressLocality": "Montpellier",
                                "addressCountry": "FR"
                            },
                        },
                        {
                          "@context": "https://schema.org",
                          "@type": "Organization",
                          "name": "Arsac Baptiste",
                          "url": "https://arsac-baptiste.dev",
                          "logo": {
                            "@type": "ImageObject",
                            "url": "https://arsac-baptiste.dev/favicon.ico"
                          },
                          "founder": {
                            "@type": "Person",
                            "name": "Arsac Baptiste"
                          },
                          "sameAs": [
                            "https://fr.linkedin.com/in/baptiste-arsac",
                            "https://github.com/baptiste-arsac"
                          ]
                        },
                        {
                            "@context": "https://schema.org",
                            "@type": "WebSite",
                            "name": "Portfolio de Arsac Baptiste",
                            "url": "https://arsac-baptiste.dev",
                            "author": {
                                "@type": "Person",
                                "name": "Arsac Baptiste"
                            },
                            "publisher": {
                                "@type": "Organization",
                                "name": "Arsac Baptiste",
                                "url": "https://arsac-baptiste.dev",
                                "logo": {
                                    "@type": "ImageObject",
                                    "url": "https://arsac-baptiste.dev/favicon.ico"
                                }
                            }
                        },
                        {
                            "@context": "https://schema.org",
                            "@type": "BreadcrumbList",
                            "itemListElement": [
                                {
                                    "@type": "ListItem",
                                    "position": 1,
                                    "name": "Accueil",
                                    "item": "https://arsac-baptiste.dev"
                                }
                            ]
                        }
                    ]
                    "#}
                </Script>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    stylance::import_style!(#[allow(dead_code)]style, "app.module.scss");
    provide_meta_context();
    crate::context::authentication_context::provide_authentication_context();

    let (is_routing, set_is_routing) = signal(false);

    view! {
        <Stylesheet id="leptos" href="/pkg/pepix.css"/>
        <Style>{include_str!("critical.css")}</Style>
        <Script defer="true" src="https://pepix.arsac-baptiste.dev/umami/script.js" attr:data-website-id="c7984f0-327c-49d1-a80e-8ede81a16fe6"></Script>
        <Title text="Pépix"/>
        <Link
            rel="canonical"
            href="https://pepix.arsac-baptiste.dev/"
        />
        <Router set_is_routing>
            <div class=style::routing_progress>
                <RoutingProgress is_routing max_time=Duration::from_millis(250)/>
            </div>
            <main>
                <Routes fallback=|| {
                    let mut outside_errors = Errors::default();
                    outside_errors.insert_with_default_key(AppError::NotFound);
                    view! {
                        <ErrorTemplate outside_errors/>
                    }
                }>
                    <Route path=StaticSegment("") view=HomePage/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    use crate::components::authentication::Authentication;
    use crate::components::plan_view::PlanEditor;
    use crate::context::authentication_context::use_authentication;
    use crate::server::authentication::get_current_user;

    let auth = use_authentication();
    let session_check = Resource::new(|| (), |_| async move { get_current_user().await });

    Effect::new(move |_| {
        if let Some(Ok(Some((user_id, username)))) = session_check.get() {
            auth.user.set(Some((user_id, username)));
        }
    });

    view! {
        <Suspense fallback=|| view! { <p>"Chargement..."</p> }>
            {move || {
                session_check.get().map(|_| {
                    view! {
                        <Show
                            when=move || auth.is_logged_in()
                            fallback=|| view! { <Authentication/> }
                        >
                            <PlanEditor/>
                        </Show>
                    }
                })
            }}
        </Suspense>
    }
}