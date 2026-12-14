use crate::theme::GlassPalette;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, Vec2};
use icocraft_core::doc::{IconDocument, Layer, Shape, Style};
use icocraft_core::geom::{snap_value, ColorRgba, Point2D};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTool {
    Select,
    Rect,
    Circle,
    Line,
}

pub fn render_icon_in_rect(
    painter: &egui::Painter,
    rect: Rect,
    doc: &IconDocument,
    fallback_ink: Color32,
    selected_layer_id: Option<&str>,
    accent: Color32,
) {
    let scale = rect.width() / doc.size.max(1) as f32;
    let map = |x: f32, y: f32| Pos2::new(rect.left() + x * scale, rect.top() + y * scale);

    for layer in &doc.layers {
        if !layer.visible {
            continue;
        }
        let stroke_color = layer
            .style
            .stroke
            .map(|c| {
                if layer.style.use_current_color {
                    fallback_ink
                } else {
                    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
                }
            })
            .unwrap_or(Color32::TRANSPARENT);
        let fill_color = layer
            .style
            .fill
            .map(|c| {
                Color32::from_rgba_unmultiplied(
                    c.r,
                    c.g,
                    c.b,
                    ((c.a as f32) * layer.style.fill_opacity.clamp(0.0, 1.0)) as u8,
                )
            })
            .unwrap_or(Color32::TRANSPARENT);
        let stroke = Stroke::new((layer.style.stroke_width * scale).max(1.0), stroke_color);

        match &layer.shape {
            Shape::Rect { x, y, w, h, radius } => {
                let r = Rect::from_min_max(map(*x, *y), map(*x + *w, *y + *h));
                let cr = CornerRadius::same((*radius * scale).round().clamp(0.0, 255.0) as u8);
                painter.rect(r, cr, fill_color, stroke, egui::StrokeKind::Middle);
            }
            Shape::Circle { cx, cy, r } => {
                painter.circle(map(*cx, *cy), *r * scale, fill_color, stroke);
            }
            Shape::Line { x1, y1, x2, y2 } => {
                painter.line_segment([map(*x1, *y1), map(*x2, *y2)], stroke);
            }
            Shape::Polyline { points, closed } => {
                let pts: Vec<Pos2> = points.iter().map(|p| map(p.x, p.y)).collect();
                if pts.len() >= 2 {
                    if *closed {
                        painter.add(egui::Shape::convex_polygon(pts.clone(), fill_color, Stroke::NONE));
                        painter.add(egui::Shape::closed_line(pts.clone(), stroke));
                    } else {
                        painter.add(egui::Shape::line(pts.clone(), stroke));
                    }
                    // Precision jewel anchor nodes on selected layer
                    if selected_layer_id == Some(layer.id.as_str()) && scale >= 8.0 {
                        for pt in pts {
                            painter.circle(pt, 4.0, fallback_ink, Stroke::new(1.5, accent));
                        }
                    }
                }
            }
            Shape::Path { .. } => {}
        }
    }
}

pub fn draw_interactive_artboard(
    ui: &mut egui::Ui,
    doc: &IconDocument,
    pal: GlassPalette,
    tool: ActiveTool,
    selected_layer_id: Option<&str>,
    drag_start: &mut Option<Point2D>,
    accent_color_rgba: ColorRgba,
) -> Option<Layer> {
    let artboard_px = 420.0;
    let (rect, response) = ui.allocate_exact_size(
        Vec2::splat(artboard_px),
        egui::Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);

    // Artboard translucent plate
    painter.rect(
        rect,
        CornerRadius::same(24),
        Color32::from_rgba_unmultiplied(pal.panel_fill.r(), pal.panel_fill.g(), pal.panel_fill.b(), 140),
        Stroke::new(1.0, pal.panel_rim),
        egui::StrokeKind::Inside,
    );

    // 24x24 pixel grid
    let step_px = rect.width() / doc.size.max(1) as f32;
    for i in 1..doc.size {
        let offset = i as f32 * step_px;
        painter.line_segment(
            [Pos2::new(rect.left() + offset, rect.top()), Pos2::new(rect.left() + offset, rect.bottom())],
            Stroke::new(1.0, pal.grid_line),
        );
        painter.line_segment(
            [Pos2::new(rect.left(), rect.top() + offset), Pos2::new(rect.right(), rect.top() + offset)],
            Stroke::new(1.0, pal.grid_line),
        );
    }

    // Optical keylines (Material/Apple safe zone)
    if doc.show_keylines {
        let margin = 2.0 * step_px;
        let safe = rect.shrink(margin);
        painter.rect_stroke(safe, CornerRadius::same(14), Stroke::new(1.0, pal.keyline), egui::StrokeKind::Middle);
        painter.circle_stroke(rect.center(), safe.width() * 0.5, Stroke::new(1.0, pal.keyline));
        painter.line_segment(
            [Pos2::new(rect.center().x, rect.top()), Pos2::new(rect.center().x, rect.bottom())],
            Stroke::new(0.8, pal.keyline),
        );
        painter.line_segment(
            [Pos2::new(rect.left(), rect.center().y), Pos2::new(rect.right(), rect.center().y)],
            Stroke::new(0.8, pal.keyline),
        );
    }

    // Render all vector layers
    render_icon_in_rect(&painter, rect, doc, pal.ink, selected_layer_id, pal.tint);

    // Interactive drawing for Rect / Circle / Line
    let to_doc = |pos: Pos2| -> Point2D {
        let x = ((pos.x - rect.left()) / step_px).clamp(0.0, doc.size as f32);
        let y = ((pos.y - rect.top()) / step_px).clamp(0.0, doc.size as f32);
        Point2D::new(snap_value(x, doc.snap_step), snap_value(y, doc.snap_step))
    };

    if tool != ActiveTool::Select {
        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                *drag_start = Some(to_doc(pos));
            }
        }
        if let (Some(start), Some(cur_pos)) = (*drag_start, response.interact_pointer_pos()) {
            let end = to_doc(cur_pos);
            let preview_stroke = Stroke::new(1.5, pal.tint);
            let p1 = Pos2::new(rect.left() + start.x * step_px, rect.top() + start.y * step_px);
            let p2 = Pos2::new(rect.left() + end.x * step_px, rect.top() + end.y * step_px);
            match tool {
                ActiveTool::Rect => {
                    painter.rect_stroke(Rect::from_two_pos(p1, p2), CornerRadius::same(6), preview_stroke, egui::StrokeKind::Middle);
                }
                ActiveTool::Circle => {
                    let r = p1.distance(p2);
                    painter.circle_stroke(p1, r, preview_stroke);
                }
                ActiveTool::Line => {
                    painter.line_segment([p1, p2], preview_stroke);
                }
                ActiveTool::Select => {}
            }

            if response.drag_stopped() {
                *drag_start = None;
                let id = doc.next_layer_id();
                let shape = match tool {
                    ActiveTool::Rect => {
                        let x = start.x.min(end.x);
                        let y = start.y.min(end.y);
                        let w = (end.x - start.x).abs().max(1.0);
                        let h = (end.y - start.y).abs().max(1.0);
                        Shape::Rect { x, y, w, h, radius: 2.0 }
                    }
                    ActiveTool::Circle => {
                        let r = start.distance_to(end).max(1.0);
                        Shape::Circle { cx: start.x, cy: start.y, r: snap_value(r, doc.snap_step) }
                    }
                    ActiveTool::Line => Shape::Line { x1: start.x, y1: start.y, x2: end.x, y2: end.y },
                    ActiveTool::Select => unreachable!(),
                };
                let label = match tool {
                    ActiveTool::Rect => "rect",
                    ActiveTool::Circle => "circle",
                    ActiveTool::Line => "line",
                    ActiveTool::Select => "layer",
                };
                return Some(Layer {
                    id: id.clone(),
                    name: format!("{label}_{}", doc.layers.len() + 1),
                    visible: true,
                    locked: false,
                    shape,
                    style: Style {
                        stroke: Some(ColorRgba::WHITE),
                        stroke_width: 1.5,
                        fill: if matches!(tool, ActiveTool::Rect | ActiveTool::Circle) {
                            Some(accent_color_rgba)
                        } else {
                            None
                        },
                        fill_opacity: 0.16,
                        ..Style::default()
                    },
                });
            }
        }
    }

    None
}
