use crate::doc::{IconDocument, Shape};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LintSeverity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintIssue {
    pub layer_id: Option<String>,
    pub code: String,
    pub severity: LintSeverity,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LintReport {
    pub passed: bool,
    pub issues: Vec<LintIssue>,
}

fn is_aligned(val: f32, step: f32) -> bool {
    if step <= 0.0 {
        return true;
    }
    let snapped = (val / step).round() * step;
    (val - snapped).abs() < 0.01
}

pub fn run_linter(doc: &IconDocument) -> LintReport {
    let mut issues = Vec::new();
    let max = doc.size as f32;

    if doc.layers.is_empty() {
        issues.push(LintIssue {
            layer_id: None,
            code: "EMPTY_ARTBOARD".into(),
            severity: LintSeverity::Warning,
            message: "Artboard has no vector layers yet.".into(),
        });
    }

    for layer in &doc.layers {
        if !layer.visible {
            continue;
        }
        if layer.style.stroke.is_some() && layer.style.stroke_width < 1.0 && doc.size <= 24 {
            issues.push(LintIssue {
                layer_id: Some(layer.id.clone()),
                code: "THIN_STROKE_16PX".into(),
                severity: LintSeverity::Warning,
                message: format!(
                    "Layer '{}': stroke ({:.2}px) may lose sharpness at 16px.",
                    layer.name, layer.style.stroke_width
                ),
            });
        }

        match &layer.shape {
            Shape::Rect { x, y, w, h, .. } => {
                if !is_aligned(*x, doc.snap_step) || !is_aligned(*y, doc.snap_step) {
                    issues.push(LintIssue {
                        layer_id: Some(layer.id.clone()),
                        code: "OFF_GRID".into(),
                        severity: LintSeverity::Warning,
                        message: format!("Layer '{}' is off the {}px grid.", layer.name, doc.snap_step),
                    });
                }
                if *x < 0.0 || *y < 0.0 || *x + *w > max || *y + *h > max {
                    issues.push(LintIssue {
                        layer_id: Some(layer.id.clone()),
                        code: "OUT_OF_BOUNDS".into(),
                        severity: LintSeverity::Error,
                        message: format!("Layer '{}' overflows the {}x{} artboard.", layer.name, doc.size, doc.size),
                    });
                }
            }
            Shape::Circle { cx, cy, r } => {
                if *cx - *r < 0.0 || *cy - *r < 0.0 || *cx + *r > max || *cy + *r > max {
                    issues.push(LintIssue {
                        layer_id: Some(layer.id.clone()),
                        code: "OUT_OF_BOUNDS".into(),
                        severity: LintSeverity::Error,
                        message: format!("Circle '{}' overflows the artboard.", layer.name),
                    });
                }
            }
            Shape::Line { x1, y1, x2, y2 } => {
                if (*x1 - *x2).abs() < 0.01 && (*y1 - *y2).abs() < 0.01 {
                    issues.push(LintIssue {
                        layer_id: Some(layer.id.clone()),
                        code: "ZERO_LENGTH_LINE".into(),
                        severity: LintSeverity::Error,
                        message: format!("Line '{}' has zero length.", layer.name),
                    });
                }
            }
            Shape::Polyline { points, .. } => {
                for pair in points.windows(2) {
                    if pair[0].distance_to(pair[1]) < 0.01 {
                        issues.push(LintIssue {
                            layer_id: Some(layer.id.clone()),
                            code: "DUPLICATE_NODE".into(),
                            severity: LintSeverity::Warning,
                            message: format!("Layer '{}' contains duplicate consecutive nodes.", layer.name),
                        });
                        break;
                    }
                }
            }
            Shape::Path { d } => {
                if d.trim().is_empty() {
                    issues.push(LintIssue {
                        layer_id: Some(layer.id.clone()),
                        code: "EMPTY_PATH".into(),
                        severity: LintSeverity::Error,
                        message: format!("Path layer '{}' has empty path data.", layer.name),
                    });
                }
            }
        }
    }

    let passed = !issues.iter().any(|i| i.severity == LintSeverity::Error);
    LintReport { passed, issues }
}
