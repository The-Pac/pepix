use std::collections::HashMap;
use crate::models::gauge::{Gauge, GaugeCategory, GaugeTransform, NewGauge};
use leptos::prelude::*;

#[server]
pub async fn load_gauges() -> Result<Vec<Gauge>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        services::gauge::load_gauges(database)
            .await
            .map_err(ServerFnError::from)
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn create_gauge(new_gauge: NewGauge) -> Result<Gauge, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        services::gauge::create_gauge(database, new_gauge)
            .await
            .map_err(ServerFnError::from)
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn update_gauge_transform(
    transform: GaugeTransform,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        services::gauge::update_gauge_transform(database, transform)
            .await
            .map_err(ServerFnError::from)
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn update_gauge_points(id: i64, custom_points: Option<String>) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        services::gauge::update_gauge_points(database,id, custom_points)
            .await
            .map_err(ServerFnError::from)
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn load_gauge_categories() -> Result<HashMap<String, GaugeCategory>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        return services::gauge::load_gauge_categories(database).await;
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server]
pub async fn update_gauge_properties(
    id: i64,
    name: Option<String>,
    category: String,
    number: i64,
    shape: String,
) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;
        services::gauge::update_gauge_properties(get_database(), id, name, category, number,shape)
            .await
            .map_err(ServerFnError::from)
    }
    #[cfg(not(feature = "ssr"))]
    { unreachable!() }
}

#[server]
pub async fn delete_gauge(id: i64) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use crate::libs::database::get_database;
        use crate::services;

        let database = get_database();
        services::gauge::delete_gauge(database, id)
            .await
            .map_err(ServerFnError::from)
    }

    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}