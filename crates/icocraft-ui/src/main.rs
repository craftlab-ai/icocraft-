mod canvas;
mod gallery;
mod i18n;
mod theme;

use canvas::{draw_interactive_artboard, render_icon_in_rect, ActiveTool};
use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, RichText, Stroke, Vec2};
use gallery::{render_gallery_view, GalleryState};
use i18n::Language;
use icocraft_core::catalog::search_catalog;
use icocraft_core::commands::Command;
use icocraft_core::doc::{IconDocument, StrokeCap};
use icocraft_core::export::{to_png_bytes, to_react_tsx, to_svg};
use icocraft_core::geom::{ColorRgba, Point2D};
use icocraft_core::linter::run_linter;
use icocraft_mcp::{sample_mcp_config_json, McpRuntime};
use serde_json::json;
use std::fs;
use theme::{AccentTint, GlassPalette, GlassSurface};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppMode {
    Manual,
    AgentMcp,
    Gallery,
}

struct IcoCraftApp {
    lang: Language,
    mode: AppMode,
    surface: GlassSurface,
    tint: AccentTint,
    tool: ActiveTool,
    show_catalog: bool,
    catalog_query: String,
    selected_layer_id: Option<String>,
    drag_start: Option<Point2D>,
    runtime: McpRuntime,
    gallery: GalleryState,
    toast: Option<String>,
    agent_perm_read: bool,
    agent_perm_edit: bool,
    agent_perm_export: bool,
}

impl Default for IcoCraftApp {
    fn default() -> Self {
        let doc = IconDocument::starter_shield();
        let selected_layer_id = doc.layers.last().map(|l| l.id.clone());
        let mut runtime = McpRuntime::new(doc);
        runtime.call_tool("search_reference_icons", &json!({ "query": "shield" }));
        runtime.call_tool("run_linter", &json!({}));

        Self {
            lang: Language::En,
            mode: AppMode::Manual,
            // Default approved design: Model A — Obsidian Liquid Glass · Honey Tint
            surface: GlassSurface::Obsidian,
            tint: AccentTint::Mel,
            tool: ActiveTool::Select,
            show_catalog: false,
            catalog_query: String::new(),
            selected_layer_id,
            drag_start: None,
            runtime,
            gallery: GalleryState::default(),
            toast: None,
            agent_perm_read: true,
            agent_perm_edit: true,
            agent_perm_export: true,
        }
    }
}

impl IcoCraftApp {
    fn accent_rgba(&self) -> ColorRgba {
        match self.tint {
            AccentTint::Mel => ColorRgba::HONEY,
            AccentTint::Amarelo => ColorRgba::YELLOW,
            AccentTint::Verde => ColorRgba::EMERALD,
            AccentTint::Cristal => ColorRgba::WHITE,
        }
    }

    fn export_all_formats(&mut self) {
        let doc = &self.runtime.engine.doc;
        let _ = fs::create_dir_all("exports");
        let base = format!("exports/{}", doc.name);
        let svg = to_svg(doc);
        let tsx = to_react_tsx(doc, "IcoCraftIcon");
        let _ = fs::write(format!("{base}.svg"), svg);
        let _ = fs::write(format!("{base}.tsx"), tsx);
        if let Ok(png) = to_png_bytes(doc, 256) {
            let _ = fs::write(format!("{base}_256.png"), png);
        }
        self.toast = Some(self.lang.exported_toast(&doc.name));
    }
}

impl eframe::App for IcoCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let pal = GlassPalette::build(self.surface, self.tint);
        pal.apply_egui_visuals(ctx, self.surface);

        // Global shortcuts: Ctrl+Z / Ctrl+Y
        ctx.input(|i| {
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Z) {
                self.runtime.engine.undo();
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Y) {
                self.runtime.engine.redo();
            }
        });

        // Background canvas
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(pal.canvas_bg))
            .show(ctx, |ui| {
                let full_rect = ui.max_rect();
                let bg_painter = ui.painter_at(full_rect);

                // Subtle studio dot grid
                let spacing = 24.0;
                let dot_color = Color32::from_rgba_unmultiplied(pal.ink.r(), pal.ink.g(), pal.ink.b(), 16);
                let mut y = full_rect.top() + 12.0;
                while y < full_rect.bottom() {
                    let mut x = full_rect.left() + 12.0;
                    while x < full_rect.right() {
                        bg_painter.circle_filled(Pos2::new(x, y), 1.0, dot_color);
                        x += spacing;
                    }
                    y += spacing;
                }

                // Ambient tint glow (top-left subtle liquid glass reflection)
                bg_painter.circle_filled(
                    Pos2::new(full_rect.left() + 140.0, full_rect.top() + 90.0),
                    240.0,
                    Color32::from_rgba_unmultiplied(pal.tint.r(), pal.tint.g(), pal.tint.b(), 14),
                );

                // CENTER HERO ARTBOARD (hidden when in Gallery Showcase Mode)
                if self.mode != AppMode::Gallery {
                    ui.vertical_centered(|ui| {
                        ui.add_space((full_rect.height() - 470.0).max(76.0) * 0.5);
                        let status_text = match self.mode {
                            AppMode::Manual => format!(
                                "{}×{} px  ·  Keylines {}  ·  Snap {}px",
                                self.runtime.engine.doc.size,
                                self.runtime.engine.doc.size,
                                if self.runtime.engine.doc.show_keylines { "ON" } else { "OFF" },
                                self.runtime.engine.doc.snap_step
                            ),
                            AppMode::AgentMcp => format!(
                                "{}×{} px  ·  ● Antigravity via icocraft-mcp",
                                self.runtime.engine.doc.size, self.runtime.engine.doc.size
                            ),
                            AppMode::Gallery => String::new(),
                        };
                        ui.label(RichText::new(status_text).size(11.5).color(pal.ink_dim));
                        ui.add_space(10.0);

                        let active_tool = if self.mode == AppMode::Manual {
                            self.tool
                        } else {
                            ActiveTool::Select
                        };
                        let accent_rgba = self.accent_rgba();
                        if let Some(new_layer) = draw_interactive_artboard(
                            ui,
                            &self.runtime.engine.doc,
                            pal,
                            active_tool,
                            self.selected_layer_id.as_deref(),
                            &mut self.drag_start,
                            accent_rgba,
                        ) {
                            let id = new_layer.id.clone();
                            let name = new_layer.name.clone();
                            self.runtime.engine.execute("manual", format!("add_{name}"), Command::AddLayer { layer: new_layer });
                            self.selected_layer_id = Some(id);
                        }
                    });
                }
            });

        // FLOATING TOP CAPSULE BAR (Zero heavy full-width box!)
        egui::Area::new(egui::Id::new("top_left_brand"))
            .anchor(Align2::LEFT_TOP, Vec2::new(20.0, 16.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 8).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new("IcoCraft").strong().size(13.0).color(pal.ink));
                        ui.label(RichText::new("·").color(pal.ink_dim));
                        ui.label(
                            RichText::new(format!("{}.icocraft", self.runtime.engine.doc.name))
                                .size(12.0)
                                .color(pal.ink_muted),
                        );
                        ui.add_space(4.0);
                    });
                });
            });

        egui::Area::new(egui::Id::new("top_center_mode"))
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 16.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 4).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let manual_active = self.mode == AppMode::Manual;
                        let manual_btn = egui::Button::new(
                            RichText::new(self.lang.manual())
                                .size(12.5)
                                .color(if manual_active { pal.tint } else { pal.ink_muted }),
                        )
                        .fill(if manual_active { pal.tint_soft } else { Color32::TRANSPARENT })
                        .stroke(if manual_active { Stroke::new(1.0_f32, pal.tint_rim) } else { Stroke::NONE })
                        .corner_radius(CornerRadius::same(16));
                        if ui.add(manual_btn).clicked() {
                            self.mode = AppMode::Manual;
                        }

                        let agent_active = self.mode == AppMode::AgentMcp;
                        let agent_btn = egui::Button::new(
                            RichText::new(self.lang.ai_agent())
                                .size(12.5)
                                .color(if agent_active { pal.tint } else { pal.ink_muted }),
                        )
                        .fill(if agent_active { pal.tint_soft } else { Color32::TRANSPARENT })
                        .stroke(if agent_active { Stroke::new(1.0_f32, pal.tint_rim) } else { Stroke::NONE })
                        .corner_radius(CornerRadius::same(16));
                        if ui.add(agent_btn).clicked() {
                            self.mode = AppMode::AgentMcp;
                        }

                        let gallery_active = self.mode == AppMode::Gallery;
                        let gallery_btn = egui::Button::new(
                            RichText::new(self.lang.gallery_tab())
                                .size(12.5)
                                .color(if gallery_active { pal.tint } else { pal.ink_muted }),
                        )
                        .fill(if gallery_active { pal.tint_soft } else { Color32::TRANSPARENT })
                        .stroke(if gallery_active { Stroke::new(1.0_f32, pal.tint_rim) } else { Stroke::NONE })
                        .corner_radius(CornerRadius::same(16));
                        if ui.add(gallery_btn).clicked() {
                            self.mode = AppMode::Gallery;
                        }
                    });
                });
            });

        egui::Area::new(egui::Id::new("top_right_actions"))
            .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 16.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (idx, (t, col)) in [
                            (AccentTint::Mel, Color32::from_rgb(245, 166, 35)),
                            (AccentTint::Amarelo, Color32::from_rgb(250, 204, 21)),
                            (AccentTint::Verde, Color32::from_rgb(16, 185, 129)),
                            (AccentTint::Cristal, Color32::from_rgb(226, 232, 240)),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::click());
                            ui.painter().circle_filled(r.center(), 6.0, col);
                            if self.tint == t {
                                ui.painter().circle_stroke(r.center(), 8.0, Stroke::new(1.2_f32, pal.ink));
                            }
                            if resp.on_hover_text(self.lang.tint_name(idx)).clicked() {
                                self.tint = t;
                            }
                        }

                        if ui
                            .add(
                                egui::Button::new(RichText::new(self.lang.code()).size(11.0).strong().color(pal.ink_muted))
                                    .frame(false),
                            )
                            .on_hover_text("Switch Language: English / Português (BR)")
                            .clicked()
                        {
                            self.lang = self.lang.toggle();
                        }

                        let surface_label = match self.surface {
                            GlassSurface::Obsidian => "☀",
                            GlassSurface::LightFrost => "☾",
                        };
                        if ui
                            .add(egui::Button::new(RichText::new(surface_label).color(pal.ink_muted)).frame(false))
                            .on_hover_text(self.lang.toggle_glass_tip())
                            .clicked()
                        {
                            self.surface = match self.surface {
                                GlassSurface::Obsidian => GlassSurface::LightFrost,
                                GlassSurface::LightFrost => GlassSurface::Obsidian,
                            };
                        }

                        let exp = egui::Button::new(
                            RichText::new(self.lang.export()).size(12.0).strong().color(pal.canvas_bg),
                        )
                        .fill(pal.ink)
                        .corner_radius(CornerRadius::same(14));
                        if ui.add(exp).clicked() {
                            self.export_all_formats();
                        }
                    });
                });
            });

        // MODE-SPECIFIC FLOATING PANELS
        match self.mode {
            AppMode::Manual => self.render_manual_panels(ctx, pal),
            AppMode::AgentMcp => self.render_agent_panels(ctx, pal),
            AppMode::Gallery => {
                let dt = ctx.input(|i| i.unstable_dt).min(0.1);
                self.gallery.tick(ctx, dt);
                if let Some(doc) = render_gallery_view(ctx, &mut self.gallery, pal, self.lang, &mut self.toast) {
                    self.selected_layer_id = doc.layers.last().map(|l| l.id.clone());
                    self.runtime.engine.execute("gallery", "open_in_manual", Command::ReplaceDocument { doc });
                    self.mode = AppMode::Manual;
                }
            }
        }

        // BOTTOM FLOATING MULTI-SCALE PREVIEW + ICON LINTER CAPSULE (Manual & Agent modes)
        if self.mode != AppMode::Gallery {
            let report = run_linter(&self.runtime.engine.doc);
            egui::Area::new(egui::Id::new("bottom_preview"))
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0))
                .show(ctx, |ui| {
                    pal.glass_frame(22, 8).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for sz in [16.0_f32, 24.0, 32.0] {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(sz), egui::Sense::hover());
                                render_icon_in_rect(ui.painter(), r, &self.runtime.engine.doc, pal.ink, None, pal.tint);
                                ui.label(RichText::new(format!("{}", sz as u32)).size(10.5).color(pal.ink_dim));
                                ui.add_space(6.0);
                            }
                            ui.label(RichText::new("|").color(pal.hairline));
                            ui.add_space(4.0);
                            if report.passed {
                                ui.label(
                                    RichText::new(self.lang.pixel_perfect(report.issues.len()))
                                        .size(11.5)
                                        .color(Color32::from_rgb(52, 211, 153)),
                                );
                            } else {
                                ui.label(
                                    RichText::new(self.lang.linter_issues(report.issues.len()))
                                        .size(11.5)
                                        .color(pal.tint),
                                );
                            }
                            if let Some(msg) = &self.toast {
                                ui.label(RichText::new("·").color(pal.ink_dim));
                                ui.label(RichText::new(msg).size(11.0).color(pal.tint));
                            }
                        });
                    });
                });
        }
    }
}

impl IcoCraftApp {
    fn render_manual_panels(&mut self, ctx: &egui::Context, pal: GlassPalette) {
        // Slim floating left tool capsule
        egui::Area::new(egui::Id::new("left_tool_rail"))
            .anchor(Align2::LEFT_CENTER, Vec2::new(20.0, 0.0))
            .show(ctx, |ui| {
                pal.glass_frame(24, 8).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        for (idx, (tool, sym)) in [
                            (ActiveTool::Select, "➤"),
                            (ActiveTool::Rect, "▢"),
                            (ActiveTool::Circle, "○"),
                            (ActiveTool::Line, "╱"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let active = self.tool == tool;
                            let btn = egui::Button::new(
                                RichText::new(sym)
                                    .size(16.0)
                                    .color(if active { pal.tint } else { pal.ink_muted }),
                            )
                            .min_size(Vec2::splat(34.0))
                            .fill(if active { pal.tint_soft } else { Color32::TRANSPARENT })
                            .stroke(if active { Stroke::new(1.0_f32, pal.tint_rim) } else { Stroke::NONE })
                            .corner_radius(CornerRadius::same(17));
                            if ui.add(btn).on_hover_text(self.lang.tool_tip(idx)).clicked() {
                                self.tool = tool;
                            }
                            ui.add_space(4.0);
                        }

                        ui.separator();
                        let cat_btn = egui::Button::new(
                            RichText::new("⊞")
                                .size(16.0)
                                .color(if self.show_catalog { pal.tint } else { pal.ink_muted }),
                        )
                        .min_size(Vec2::splat(34.0))
                        .fill(if self.show_catalog { pal.tint_soft } else { Color32::TRANSPARENT })
                        .corner_radius(CornerRadius::same(17));
                        if ui.add(cat_btn).on_hover_text(self.lang.tool_tip(4)).clicked() {
                            self.show_catalog = !self.show_catalog;
                        }
                    });
                });
            });

        // Optional Free Catalog Drawer
        if self.show_catalog {
            egui::Area::new(egui::Id::new("free_catalog"))
                .anchor(Align2::LEFT_TOP, Vec2::new(82.0, 76.0))
                .show(ctx, |ui| {
                    pal.glass_frame(20, 14).show(ui, |ui| {
                        ui.set_width(215.0);
                        ui.label(RichText::new(self.lang.free_catalog_title()).size(10.5).strong().color(pal.ink_dim));
                        ui.add_space(6.0);
                        ui.add(egui::TextEdit::singleline(&mut self.catalog_query).hint_text(self.lang.search_hint()));
                        ui.add_space(8.0);

                        for item in search_catalog(&self.catalog_query) {
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                                render_icon_in_rect(ui.painter(), r, &item.document, pal.ink, None, pal.tint);
                                if ui
                                    .add(egui::Button::new(RichText::new(&item.name).size(12.0).color(pal.ink)).frame(false))
                                    .clicked()
                                {
                                    let doc = item.document.clone();
                                    self.selected_layer_id = doc.layers.last().map(|l| l.id.clone());
                                    self.runtime.engine.execute(
                                        "catalog",
                                        format!("load_{}", item.name),
                                        Command::ReplaceDocument { doc },
                                    );
                                    self.toast = Some(self.lang.loaded_toast(&item.name, &item.library));
                                }
                            });
                            ui.add_space(4.0);
                        }
                    });
                });
        }

        // Minimalist Right Floating Contextual Inspector (Zero nested box clutter!)
        egui::Area::new(egui::Id::new("right_inspector"))
            .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 76.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 16).show(ui, |ui| {
                    ui.set_width(228.0);
                    ui.label(RichText::new(self.lang.stroke_geometry()).size(10.5).strong().color(pal.ink_dim));
                    ui.add_space(8.0);

                    if let Some(sel_id) = self.selected_layer_id.clone() {
                        if let Some(layer) = self.runtime.engine.doc.layers.iter().find(|l| l.id == sel_id).cloned() {
                            let mut style = layer.style.clone();
                            let mut changed = false;

                            ui.horizontal(|ui| {
                                ui.label(RichText::new(self.lang.thickness()).size(12.0).color(pal.ink_muted));
                                changed |= ui
                                    .add(egui::Slider::new(&mut style.stroke_width, 0.5..=4.0).suffix("px"))
                                    .changed();
                            });

                            ui.horizontal(|ui| {
                                ui.label(RichText::new(self.lang.caps()).size(12.0).color(pal.ink_muted));
                                for (cap, lbl) in [(StrokeCap::Round, "Round"), (StrokeCap::Butt, "Butt"), (StrokeCap::Square, "Sq")] {
                                    if ui.selectable_label(style.cap == cap, lbl).clicked() {
                                        style.cap = cap;
                                        changed = true;
                                    }
                                }
                            });

                            if style.fill.is_some() {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(self.lang.opacity()).size(12.0).color(pal.ink_muted));
                                    changed |= ui.add(egui::Slider::new(&mut style.fill_opacity, 0.0..=1.0)).changed();
                                });
                            }

                            if changed {
                                self.runtime.engine.execute(
                                    "manual",
                                    "update_style",
                                    Command::UpdateStyle { id: sel_id, style },
                                );
                            }
                        }
                    } else {
                        ui.label(RichText::new(self.lang.select_layer_hint()).size(12.0).color(pal.ink_dim));
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new(self.lang.grid_keylines()).size(10.5).strong().color(pal.ink_dim));
                        ui.checkbox(&mut self.runtime.engine.doc.show_keylines, "Keylines");
                    });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.label(
                        RichText::new(format!("{} ({})", self.lang.layers_label(), self.runtime.engine.doc.layers.len()))
                            .size(10.5)
                            .strong()
                            .color(pal.ink_dim),
                    );
                    ui.add_space(6.0);

                    let layers_snapshot = self.runtime.engine.doc.layers.clone();
                    for layer in layers_snapshot.iter().rev() {
                        let is_sel = self.selected_layer_id.as_deref() == Some(layer.id.as_str());
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(
                                    is_sel,
                                    RichText::new(&layer.name)
                                        .size(12.0)
                                        .color(if is_sel { pal.tint } else { pal.ink_muted }),
                                )
                                .clicked()
                            {
                                self.selected_layer_id = Some(layer.id.clone());
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("×").on_hover_text(self.lang.remove_layer_tip()).clicked() {
                                    self.runtime.engine.execute(
                                        "manual",
                                        format!("remove_{}", layer.name),
                                        Command::RemoveLayer { id: layer.id.clone() },
                                    );
                                }
                                let eye = if layer.visible { "◉" } else { "○" };
                                if ui.small_button(eye).on_hover_text(self.lang.visibility_tip()).clicked() {
                                    self.runtime.engine.execute(
                                        "manual",
                                        "toggle_visibility",
                                        Command::ToggleVisibility { id: layer.id.clone() },
                                    );
                                }
                            });
                        });
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(self.runtime.engine.can_undo(), egui::Button::new("↶ Undo")).clicked() {
                            self.runtime.engine.undo();
                        }
                        if ui.add_enabled(self.runtime.engine.can_redo(), egui::Button::new("↷ Redo")).clicked() {
                            self.runtime.engine.redo();
                        }
                    });
                });
            });
    }

    fn render_agent_panels(&mut self, ctx: &egui::Context, pal: GlassPalette) {
        // Left floating panel: Connected Subscriptions (No API Key Required)
        egui::Area::new(egui::Id::new("agent_left_subs"))
            .anchor(Align2::LEFT_TOP, Vec2::new(20.0, 76.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 16).show(ui, |ui| {
                    ui.set_width(226.0);
                    ui.label(RichText::new(self.lang.subs_title()).size(10.5).strong().color(pal.ink_dim));
                    ui.add_space(8.0);

                    for (name, status, active) in [
                        ("Antigravity", self.lang.status_active(), true),
                        ("Claude Code", self.lang.status_pair(), false),
                        ("OpenAI / Codex", self.lang.status_pair(), false),
                        ("Gemini / Local", self.lang.status_optional(), false),
                    ] {
                        ui.horizontal(|ui| {
                            let dot = if active { Color32::from_rgb(52, 211, 153) } else { pal.ink_dim };
                            ui.label(RichText::new("●").size(10.0).color(dot));
                            ui.label(
                                RichText::new(name)
                                    .size(12.5)
                                    .color(if active { pal.ink } else { pal.ink_muted }),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(status).size(11.0).color(if active { dot } else { pal.ink_dim }));
                            });
                        });
                        ui.add_space(3.0);
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.label(RichText::new(self.lang.authorized_access()).size(10.5).strong().color(pal.ink_dim));
                    ui.checkbox(&mut self.agent_perm_read, self.lang.perm_read());
                    ui.checkbox(&mut self.agent_perm_edit, self.lang.perm_edit());
                    ui.checkbox(&mut self.agent_perm_export, self.lang.perm_export());

                    ui.add_space(10.0);
                    let copy_btn = egui::Button::new(RichText::new(self.lang.copy_mcp_json()).size(12.0).color(pal.tint))
                        .min_size(Vec2::new(220.0, 30.0))
                        .fill(pal.tint_soft)
                        .stroke(Stroke::new(1.0_f32, pal.tint_rim))
                        .corner_radius(CornerRadius::same(10));
                    if ui.add(copy_btn).clicked() {
                        ctx.copy_text(sample_mcp_config_json());
                        self.toast = Some(self.lang.copied_mcp_toast().into());
                    }
                });
            });

        // Right floating panel: Live MCP Timeline & Quick Handoff
        egui::Area::new(egui::Id::new("agent_right_console"))
            .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 76.0))
            .show(ctx, |ui| {
                pal.glass_frame(20, 16).show(ui, |ui| {
                    ui.set_width(240.0);
                    ui.label(RichText::new(self.lang.mcp_activity_title()).size(10.5).strong().color(pal.ink_dim));
                    ui.add_space(8.0);

                    for log in self.runtime.logs.iter().rev().take(6).rev() {
                        let col = if log.ok { pal.tint } else { Color32::from_rgb(248, 113, 113) };
                        ui.label(RichText::new(&log.tool).monospace().size(11.5).color(col));
                        ui.label(RichText::new(&log.summary).size(11.0).color(pal.ink_muted));
                        ui.add_space(6.0);
                    }

                    ui.separator();
                    ui.add_space(8.0);

                    if ui
                        .add(
                            egui::Button::new(RichText::new(self.lang.test_agent_spark()).size(11.5).color(pal.ink))
                                .min_size(Vec2::new(234.0, 28.0)),
                        )
                        .clicked()
                    {
                        self.runtime.call_tool("demo_generate_spark", &json!({}));
                        self.selected_layer_id = self.runtime.engine.doc.layers.last().map(|l| l.id.clone());
                    }

                    ui.add_space(6.0);
                    let handoff = egui::Button::new(RichText::new(self.lang.take_over_manual()).size(12.0).color(pal.tint))
                        .min_size(Vec2::new(234.0, 30.0))
                        .fill(pal.tint_soft)
                        .stroke(Stroke::new(1.0_f32, pal.tint_rim))
                        .corner_radius(CornerRadius::same(10));
                    if ui.add(handoff).clicked() {
                        self.mode = AppMode::Manual;
                    }
                });
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 780.0])
            .with_min_inner_size([960.0, 620.0])
            .with_title("IcoCraft 2D — Obsidian Liquid Glass"),
        ..Default::default()
    };
    eframe::run_native(
        "IcoCraft 2D",
        options,
        Box::new(|_cc| Ok(Box::new(IcoCraftApp::default()))),
    )
}
