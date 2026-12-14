use crate::geom::{ColorRgba, Point2D};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrokeCap {
    Round,
    Butt,
    Square,
}

impl StrokeCap {
    pub fn as_svg(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::Butt => "butt",
            Self::Square => "square",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrokeJoin {
    Round,
    Miter,
    Bevel,
}

impl StrokeJoin {
    pub fn as_svg(self) -> &'static str {
        match self {
            Self::Round => "round",
            Self::Miter => "miter",
            Self::Bevel => "bevel",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Style {
    pub stroke: Option<ColorRgba>,
    pub stroke_width: f32,
    pub cap: StrokeCap,
    pub join: StrokeJoin,
    pub fill: Option<ColorRgba>,
    pub fill_opacity: f32,
    pub use_current_color: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            stroke: Some(ColorRgba::WHITE),
            stroke_width: 1.5,
            cap: StrokeCap::Round,
            join: StrokeJoin::Round,
            fill: None,
            fill_opacity: 1.0,
            use_current_color: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Shape {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    Polyline {
        points: Vec<Point2D>,
        closed: bool,
    },
    Path {
        d: String,
    },
}

impl Shape {
    pub fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Self::Rect { x, y, .. } => {
                *x += dx;
                *y += dy;
            }
            Self::Circle { cx, cy, .. } => {
                *cx += dx;
                *cy += dy;
            }
            Self::Line { x1, y1, x2, y2 } => {
                *x1 += dx;
                *y1 += dy;
                *x2 += dx;
                *y2 += dy;
            }
            Self::Polyline { points, .. } => {
                for p in points {
                    p.x += dx;
                    p.y += dy;
                }
            }
            Self::Path { .. } => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub shape: Shape,
    pub style: Style,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconDocument {
    pub name: String,
    pub size: u32,
    pub snap_step: f32,
    pub show_keylines: bool,
    pub layers: Vec<Layer>,
}

impl IconDocument {
    pub fn new(name: impl Into<String>, size: u32) -> Self {
        Self {
            name: name.into(),
            size,
            snap_step: 0.5,
            show_keylines: true,
            layers: Vec::new(),
        }
    }

    /// Starter 24x24 shield-check icon matching Modelo A (Obsidian Liquid Glass · Mel)
    pub fn starter_shield() -> Self {
        let mut doc = Self::new("shield-check", 24);
        doc.layers.push(Layer {
            id: "layer_shield".into(),
            name: "shield_outline".into(),
            visible: true,
            locked: false,
            shape: Shape::Polyline {
                points: vec![
                    Point2D::new(12.0, 3.0),
                    Point2D::new(5.0, 6.0),
                    Point2D::new(5.0, 11.5),
                    Point2D::new(7.0, 16.5),
                    Point2D::new(12.0, 21.0),
                    Point2D::new(17.0, 16.5),
                    Point2D::new(19.0, 11.5),
                    Point2D::new(19.0, 6.0),
                ],
                closed: true,
            },
            style: Style {
                stroke: Some(ColorRgba::WHITE),
                stroke_width: 1.5,
                cap: StrokeCap::Round,
                join: StrokeJoin::Round,
                fill: Some(ColorRgba::HONEY),
                fill_opacity: 0.16,
                use_current_color: false,
            },
        });
        doc.layers.push(Layer {
            id: "layer_check".into(),
            name: "check_mark".into(),
            visible: true,
            locked: false,
            shape: Shape::Polyline {
                points: vec![
                    Point2D::new(9.0, 12.0),
                    Point2D::new(11.0, 14.0),
                    Point2D::new(15.0, 10.0),
                ],
                closed: false,
            },
            style: Style {
                stroke: Some(ColorRgba::HONEY),
                stroke_width: 1.5,
                cap: StrokeCap::Round,
                join: StrokeJoin::Round,
                fill: None,
                fill_opacity: 1.0,
                use_current_color: false,
            },
        });
        doc
    }

    pub fn next_layer_id(&self) -> String {
        format!("layer_{}", self.layers.len() + 1)
    }
}
