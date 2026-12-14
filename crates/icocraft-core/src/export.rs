use crate::doc::{IconDocument, Shape, StrokeCap, StrokeJoin};
use thiserror::Error;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

#[derive(Debug, Error)]
pub enum ExportError {
    #[error("tamanho de saída inválido: {0}")]
    InvalidSize(u32),
    #[error("falha ao codificar PNG: {0}")]
    PngEncode(String),
}

pub fn to_svg(doc: &IconDocument) -> String {
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{s}\" height=\"{s}\" viewBox=\"0 0 {s} {s}\" fill=\"none\">\n",
        s = doc.size
    );

    for layer in &doc.layers {
        if !layer.visible {
            continue;
        }
        let stroke_attr = match (layer.style.use_current_color, layer.style.stroke) {
            (true, Some(_)) => "currentColor".to_string(),
            (false, Some(c)) => c.to_hex(),
            (_, None) => "none".to_string(),
        };
        let fill_attr = match layer.style.fill {
            Some(c) => c.to_hex(),
            None => "none".to_string(),
        };
        let fill_op = if layer.style.fill.is_some() && layer.style.fill_opacity < 0.999 {
            format!(" fill-opacity=\"{:.2}\"", layer.style.fill_opacity)
        } else {
            String::new()
        };
        let common = format!(
            "fill=\"{fill_attr}\"{fill_op} stroke=\"{stroke_attr}\" stroke-width=\"{:.2}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
            layer.style.stroke_width,
            layer.style.cap.as_svg(),
            layer.style.join.as_svg()
        );

        match &layer.shape {
            Shape::Rect { x, y, w, h, radius } => {
                out.push_str(&format!(
                    "  <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" rx=\"{radius:.2}\" {common} />\n"
                ));
            }
            Shape::Circle { cx, cy, r } => {
                out.push_str(&format!(
                    "  <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" {common} />\n"
                ));
            }
            Shape::Line { x1, y1, x2, y2 } => {
                out.push_str(&format!(
                    "  <line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" {common} />\n"
                ));
            }
            Shape::Polyline { points, closed } => {
                if let Some((first, rest)) = points.split_first() {
                    let mut d = format!("M{:.2} {:.2}", first.x, first.y);
                    for p in rest {
                        d.push_str(&format!(" L{:.2} {:.2}", p.x, p.y));
                    }
                    if *closed {
                        d.push_str(" Z");
                    }
                    out.push_str(&format!("  <path d=\"{d}\" {common} />\n"));
                }
            }
            Shape::Path { d } => {
                out.push_str(&format!("  <path d=\"{d}\" {common} />\n"));
            }
        }
    }

    out.push_str("</svg>\n");
    out
}

pub fn to_react_tsx(doc: &IconDocument, component_name: &str) -> String {
    let svg = to_svg(doc)
        .replace("stroke-width=", "strokeWidth=")
        .replace("stroke-linecap=", "strokeLinecap=")
        .replace("stroke-linejoin=", "strokeLinejoin=")
        .replace("fill-opacity=", "fillOpacity=");

    format!(
        "import type {{ SVGProps }} from 'react';\n\nexport function {component_name}(props: SVGProps<SVGSVGElement>) {{\n  return (\n    {}\n  );\n}}\n",
        svg.trim().replace("<svg ", "<svg {...props} ")
    )
}

pub fn to_png_bytes(doc: &IconDocument, pixel_size: u32) -> Result<Vec<u8>, ExportError> {
    if pixel_size == 0 || pixel_size > 2048 {
        return Err(ExportError::InvalidSize(pixel_size));
    }
    let mut pixmap = Pixmap::new(pixel_size, pixel_size).ok_or(ExportError::InvalidSize(pixel_size))?;
    let scale = pixel_size as f32 / doc.size.max(1) as f32;
    let transform = Transform::from_scale(scale, scale);

    for layer in &doc.layers {
        if !layer.visible {
            continue;
        }
        let mut pb = PathBuilder::new();
        match &layer.shape {
            Shape::Rect { x, y, w, h, .. } => {
                if let Some(r) = Rect::from_xywh(*x, *y, *w, *h) {
                    pb.push_rect(r);
                }
            }
            Shape::Circle { cx, cy, r } => {
                pb.push_circle(*cx, *cy, *r);
            }
            Shape::Line { x1, y1, x2, y2 } => {
                pb.move_to(*x1, *y1);
                pb.line_to(*x2, *y2);
            }
            Shape::Polyline { points, closed } => {
                if let Some((first, rest)) = points.split_first() {
                    pb.move_to(first.x, first.y);
                    for p in rest {
                        pb.line_to(p.x, p.y);
                    }
                    if *closed {
                        pb.close();
                    }
                }
            }
            Shape::Path { .. } => {
                // Full Bezier path rasterization scheduled for v0.5 kurbo/tiny-skia integration
                continue;
            }
        }
        let Some(path) = pb.finish() else {
            continue;
        };

        if let Some(fill) = layer.style.fill {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(Color::from_rgba8(
                fill.r,
                fill.g,
                fill.b,
                ((fill.a as f32) * layer.style.fill_opacity.clamp(0.0, 1.0)) as u8,
            ));
            pixmap.fill_path(&path, &paint, FillRule::Winding, transform, None);
        }

        if let Some(stroke_col) = layer.style.stroke {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(Color::from_rgba8(
                stroke_col.r,
                stroke_col.g,
                stroke_col.b,
                stroke_col.a,
            ));
            let stroke = Stroke {
                width: layer.style.stroke_width,
                line_cap: match layer.style.cap {
                    StrokeCap::Round => LineCap::Round,
                    StrokeCap::Butt => LineCap::Butt,
                    StrokeCap::Square => LineCap::Square,
                },
                line_join: match layer.style.join {
                    StrokeJoin::Round => LineJoin::Round,
                    StrokeJoin::Miter => LineJoin::Miter,
                    StrokeJoin::Bevel => LineJoin::Bevel,
                },
                ..Stroke::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, transform, None);
        }
    }

    pixmap
        .encode_png()
        .map_err(|e| ExportError::PngEncode(e.to_string()))
}
