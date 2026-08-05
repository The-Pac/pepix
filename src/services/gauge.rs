use leptos::lazy;
use crate::models::gauge::{Gauge, GaugeTransform, NewGauge};
use sqlx::SqlitePool;
use leptos::prelude::ServerFnError;
use crate::models::gauge::GaugeCategory;
use std::collections::HashMap;

#[lazy]
pub async fn load_gauges(pool: &SqlitePool) -> Result<Vec<Gauge>, ServerFnError> {
    let gauges = sqlx::query_as::<_, Gauge>(
        "SELECT id, x, y, rotation, name, category, number, width_px, height_px, shape,custom_points, user_id FROM gauge",
    )
        .fetch_all(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(gauges)
}

#[lazy]
pub async fn create_gauge(pool: &SqlitePool, new_gauge: NewGauge) -> Result<Gauge, ServerFnError> {
    let gauge = sqlx::query_as::<_, Gauge>(
        r#"
        INSERT INTO gauge (x, y, rotation, name, category, number, width_px, height_px, shape)
        VALUES (?, ?, 0, ?, ?, ?, ?, ?, ?)
        RETURNING id, x, y, rotation, name, category, number, width_px, height_px,shape,custom_points, user_id
        "#,
    )
        .bind(new_gauge.x)
        .bind(new_gauge.y)
        .bind(new_gauge.name)
        .bind(new_gauge.category)
        .bind(new_gauge.number)
        .bind(new_gauge.width_px)
        .bind(new_gauge.height_px)
        .bind(new_gauge.shape)
        .fetch_one(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(gauge)
}

#[lazy]
pub async fn update_gauge_transform(pool: &SqlitePool, gauge_tranform: GaugeTransform) -> Result<(), ServerFnError> {
    sqlx::query("UPDATE gauge SET x = ?, y = ?, rotation = ?, width_px = ?, height_px = ? WHERE id = ?")
        .bind(gauge_tranform.x).bind(gauge_tranform.y).bind(gauge_tranform.rotation).bind(gauge_tranform.width_px).bind(gauge_tranform.height_px).bind(gauge_tranform.id)
        .execute(pool).await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}

#[lazy]
pub async fn update_gauge_points(pool: &SqlitePool,id : i64, custom_points: Option<String>) -> Result<(), ServerFnError> {
    sqlx::query("UPDATE gauge SET custom_points = ? WHERE id = ?")
        .bind(custom_points).bind(id)
        .execute(pool).await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}

#[lazy]
pub async fn load_gauge_categories(
    pool: &SqlitePool,
) -> Result<HashMap<String, GaugeCategory>, ServerFnError> {
    let categories = sqlx::query_as::<_, GaugeCategory>(
        "SELECT code, label, color FROM gauge_category",
    )
        .fetch_all(pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(categories
        .into_iter()
        .map(|c| (c.code.clone(), c))
        .collect())
}

#[lazy]
pub async fn update_gauge_properties(
    pool: &SqlitePool, id: i64, name: Option<String>, category: String, number: i64,shape: String,
) -> Result<(), ServerFnError> {
    sqlx::query("UPDATE gauge SET name = ?, category = ?, number = ?, shape = ? WHERE id = ?")
        .bind(name).bind(category).bind(number).bind(shape).bind(id)
        .execute(pool).await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}

#[lazy]
pub async fn delete_gauge(pool: &SqlitePool, id: i64) -> Result<(), ServerFnError> {
    sqlx::query("DELETE FROM gauge WHERE id = ?")
        .bind(id).execute(pool).await
        .map_err(|e| ServerFnError::new(e.to_string()))?;
    Ok(())
}