use std::time::{SystemTime, UNIX_EPOCH};
use crate::models::gauge::Gauge;

pub fn snap(value: i64, step: i64) -> i64 {
    (value as f64 / step as f64).round() as i64 * step
}

pub fn content_to_local(content_x: f64, content_y: f64, g: &Gauge) -> (f64, f64) {
    let w = g.width_px as f64;
    let h = g.height_px as f64;
    let (cx, cy) = (w / 2.0, h / 2.0);

    let dx = content_x - g.x - cx;
    let dy = content_y - g.y - cy;

    let theta = -(g.rotation as f64).to_radians();
    let (sin_t, cos_t) = theta.sin_cos();

    (dx * cos_t - dy * sin_t + cx, dx * sin_t + dy * cos_t + cy)
}


pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}