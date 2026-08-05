use leptos::serde_json;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct Gauge {
    pub id: i64,
    pub x: f64,
    pub y: f64,
    pub rotation: i64,
    pub name: Option<String>,
    pub category: String,
    pub number: i64,
    pub width_px: i64,
    pub height_px: i64,
    pub user_id: Option<i64>,
    pub shape: String,

    pub custom_points: Option<String>,
}

impl Gauge {
    pub fn code(&self) -> String {
        format!("{}{:03}", self.category, self.number)
    }

    pub fn custom_points_parsed(&self) -> Option<Vec<(f64, f64)>> {
        self.custom_points
            .as_deref()
            .and_then(|s| serde_json::from_str::<Vec<(f64, f64)>>(s).ok())
    }

    pub fn effective_points_frac(&self) -> Option<Vec<(f64, f64)>> {
        self.custom_points_parsed()
            .or_else(|| GaugeShape::parse(&self.shape).default_points_frac())
    }

    pub fn points_attr(&self) -> String {
        let w = self.width_px as f64;
        let h = self.height_px as f64;
        self.effective_points_frac()
            .unwrap_or_default()
            .iter()
            .map(|(fx, fy)| format!("{:.2},{:.2}", fx * w, fy * h))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn set_point(&mut self, index: usize, nx: f64, ny: f64) {
        let shape = GaugeShape::parse(&self.shape);
        let mut pts = self.effective_points_frac().unwrap_or_default();
        if index >= pts.len() {
            return;
        }

        let (nx, ny) = if shape == GaugeShape::Triangle {
            (nx, ny)
        } else {
            (nx.clamp(0.02, 0.98), ny.clamp(0.02, 0.98))
        };

        pts[index] = (nx, ny);

        let (x_links, y_links) = shape.point_links(index);
        for i in x_links {
            if let Some(p) = pts.get_mut(i) {
                p.0 = nx;
            }
        }
        for i in y_links {
            if let Some(p) = pts.get_mut(i) {
                p.1 = ny;
            }
        }

        self.custom_points = serde_json::to_string(&pts).ok();
    }

    pub fn reset_points(&mut self) {
        self.custom_points = None;
    }

    pub fn rotate_90(&mut self) {
        self.rotation = (self.rotation + 90).rem_euclid(360);
    }

    pub fn flip_horizontal(&mut self) {
        let flipped: Vec<(f64, f64)> = self
            .effective_points_frac()
            .unwrap_or_default()
            .iter()
            .map(|(x, y)| (1.0 - x, *y))
            .collect();
        self.custom_points = serde_json::to_string(&flipped).ok();
    }

    pub fn flip_vertical(&mut self) {
        let flipped: Vec<(f64, f64)> = self
            .effective_points_frac()
            .unwrap_or_default()
            .iter()
            .map(|(x, y)| (*x, 1.0 - y))
            .collect();
        self.custom_points = serde_json::to_string(&flipped).ok();
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaugeShape {
    Rectangle,
    Circle,
    Triangle,
    LShape,
    TShape,
}

impl GaugeShape {
    pub const ALL: [Self; 5] = [
        Self::Rectangle,
        Self::Circle,
        Self::Triangle,
        Self::LShape,
        Self::TShape,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rectangle => "rectangle",
            Self::Circle => "circle",
            Self::Triangle => "triangle",
            Self::LShape => "l_shape",
            Self::TShape => "t_shape",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Rectangle => "Rectangle",
            Self::Circle => "Cercle",
            Self::Triangle => "Triangle",
            Self::LShape => "Forme en L",
            Self::TShape => "Forme en T",
        }
    }

    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|s| s.as_str() == value)
            .unwrap_or(Self::Rectangle)
    }

    pub fn outline_points(&self, w: f64, h: f64) -> Option<Vec<(f64, f64)>> {
        match self {
            Self::Rectangle | Self::Circle => None,

            Self::Triangle => Some(vec![(w / 2.0, 0.0), (0.0, h), (w, h)]),

            Self::LShape => {
                let tw = w * 0.4;
                let th = h * 0.4;
                Some(vec![
                    (0.0, 0.0),
                    (tw, 0.0),
                    (tw, h - th),
                    (w, h - th),
                    (w, h),
                    (0.0, h),
                ])
            }

            Self::TShape => {
                let th = h * 0.35;
                let tw = w * 0.35;
                let (sl, sr) = (w / 2.0 - tw / 2.0, w / 2.0 + tw / 2.0);
                Some(vec![
                    (0.0, 0.0),
                    (w, 0.0),
                    (w, th),
                    (sr, th),
                    (sr, h),
                    (sl, h),
                    (sl, th),
                    (0.0, th),
                ])
            }
        }
    }

    pub fn points_attr(&self, w: f64, h: f64) -> String {
        self.outline_points(w, h)
            .unwrap_or_default()
            .iter()
            .map(|(x, y)| format!("{:.2},{:.2}", x, y))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn default_points_frac(&self) -> Option<Vec<(f64, f64)>> {
        match self {
            Self::Rectangle | Self::Circle => None,

            Self::Triangle => Some(vec![(0.5, 0.0), (0.0, 1.0), (1.0, 1.0)]),

            Self::LShape => Some(vec![
                (0.0, 0.0),
                (0.4, 0.0),
                (0.4, 0.6),
                (1.0, 0.6),
                (1.0, 1.0),
                (0.0, 1.0),
            ]),

            Self::TShape => {
                let (tw, th) = (0.35, 0.35);
                let (sl, sr) = (0.5 - tw / 2.0, 0.5 + tw / 2.0);
                Some(vec![
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0, th),
                    (sr, th),
                    (sr, 1.0),
                    (sl, 1.0),
                    (sl, th),
                    (0.0, th),
                ])
            }
        }
    }

    pub fn control_point_indices(&self) -> Vec<usize> {
        match self {
            Self::Rectangle | Self::Circle => vec![],
            Self::Triangle => vec![0, 1, 2],
            Self::LShape => vec![2],
            Self::TShape => vec![3, 6],
        }
    }

    pub fn point_links(&self, control_index: usize) -> (Vec<usize>, Vec<usize>) {
        match (self, control_index) {
            (Self::LShape, 2) => (vec![1], vec![3]),

            (Self::TShape, 3) => (vec![4], vec![2]),

            (Self::TShape, 6) => (vec![5], vec![7]),

            _ => (vec![], vec![]),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct GaugeCategory {
    pub code: String,
    pub label: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewGauge {
    pub x: f64,
    pub y: f64,
    pub name: Option<String>,
    pub category: String,
    pub number: i64,
    pub width_px: i64,
    pub height_px: i64,
    pub shape: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GaugeTransform {
    pub id: i64,
    pub x: f64,
    pub y: f64,
    pub rotation: i64,
    pub width_px: i64,
    pub height_px: i64,
}
