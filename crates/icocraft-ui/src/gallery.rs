use crate::canvas::render_icon_in_rect;
use crate::i18n::Language;
use crate::theme::GlassPalette;
use eframe::egui::{self, Align2, Color32, CornerRadius, RichText, Stroke, Vec2};
use icocraft_core::catalog::{builtin_catalog, CatalogItem};
use icocraft_core::doc::IconDocument;
use icocraft_core::export::to_png_bytes;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AspectPreset {
    Video16x9,
    Reels9x16,
    Feed1x1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionPreset {
    Carousel,
    LiveGrid,
    Zoom,
}

pub struct GalleryState {
    pub items: Vec<CatalogItem>,
    pub active_idx: usize,
    pub aspect: AspectPreset,
    pub motion: MotionPreset,
    pub playing: bool,
    pub recording: bool,
    pub elapsed_secs: f32,
    pub slide_timer: f32,
}

impl Default for GalleryState {
    fn default() -> Self {
        Self {
            items: builtin_catalog(),
            active_idx: 0,
            aspect: AspectPreset::Video16x9,
            motion: MotionPreset::Carousel,
            playing: true,
            recording: false,
            elapsed_secs: 0.0,
            slide_timer: 0.0,
        }
    }
}

impl GalleryState {
    pub fn tick(&mut self, ctx: &egui::Context, dt: f32) {
        if self.playing || self.recording {
            ctx.request_repaint();
            self.slide_timer += dt;
            if self.recording {
                self.elapsed_secs += dt;
            }
            if self.slide_timer >= 2.2 && !self.items.is_empty() {
                self.slide_timer = 0.0;
                self.active_idx = (self.active_idx + 1) % self.items.len();
            }
        }
    }

    pub fn export_storyboard_pngs(&self) -> usize {
        let _ = fs::create_dir_all("exports/gallery_showcase");
        let mut count = 0;
        for (i, item) in self.items.iter().enumerate() {
            if let Ok(bytes) = to_png_bytes(&item.document, 256) {
                let path = format!("exports/gallery_showcase/{:02}-{}.png", i + 1, item.name);
                if fs::write(path, bytes).is_ok() {
                    count += 1;
                }
            }
        }
        count
    }
}

/// Renders the Gallery Showcase Stage & Floating Recording Dock.
/// Returns `Some(IconDocument)` if the user clicks "Open in Manual".
pub fn render_gallery_view(
    ctx: &egui::Context,
    state: &mut GalleryState,
    pal: GlassPalette,
    lang: Language,
    toast: &mut Option<String>,
) -> Option<IconDocument> {
    let mut open_in_manual: Option<IconDocument> = None;
    let total = state.items.len().max(1);
    let idx = state.active_idx % total;

    // Recording status indicator (top-right inside gallery)
    if state.recording {
        egui::Area::new(egui::Id::new("gallery_rec_pill"))
            .anchor(Align2::CENTER_TOP, Vec2::new(0.0, 62.0))
            .show(ctx, |ui| {
                pal.glass_frame(16, 6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let secs = state.elapsed_secs as u32;
                        ui.label(RichText::new("●").color(Color32::from_rgb(239, 68, 68)));
                        ui.label(
                            RichText::new(format!("REC {:02}:{:02} · 60 FPS · MCP Auto-Cam", secs / 60, secs % 60))
                                .monospace()
                                .size(11.5)
                                .color(Color32::from_rgb(252, 165, 165)),
                        );
                    });
                });
            });
    }

    // Center Showcase Recording Stage
    let stage_size = match state.aspect {
        AspectPreset::Video16x9 => Vec2::new(820.0, 470.0),
        AspectPreset::Reels9x16 => Vec2::new(340.0, 500.0),
        AspectPreset::Feed1x1 => Vec2::new(490.0, 490.0),
    };

    egui::Area::new(egui::Id::new("gallery_stage"))
        .anchor(Align2::CENTER_CENTER, Vec2::new(0.0, -8.0))
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(pal.panel_fill.r(), pal.panel_fill.g(), pal.panel_fill.b(), 195))
                .stroke(Stroke::new(1.2_f32, pal.tint_rim))
                .corner_radius(CornerRadius::same(26))
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    ui.set_min_size(stage_size);
                    ui.set_max_size(stage_size);

                    // Stage Header
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(lang.gallery_stage_title()).size(11.5).strong().color(pal.tint));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{:02} / {:02} · 100% Rust", idx + 1, total))
                                    .monospace()
                                    .size(11.0)
                                    .color(pal.ink_dim),
                            );
                        });
                    });

                    ui.add_space(16.0);

                    // Main Visual Showcase Area
                    match state.motion {
                        MotionPreset::Carousel | MotionPreset::Zoom => {
                            let prev_idx = (idx + total - 1) % total;
                            let next_idx = (idx + 1) % total;
                            let hero_sz = if state.motion == MotionPreset::Zoom {
                                180.0 + (state.slide_timer * 1.4).sin().abs() * 20.0
                            } else {
                                172.0
                            };

                            ui.vertical_centered(|ui| {
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    let show_neighbors = state.aspect == AspectPreset::Video16x9 && total >= 3;
                                    if show_neighbors {
                                        ui.add_space(46.0);
                                        if let Some(prev) = state.items.get(prev_idx) {
                                            draw_mini_card(ui, prev, pal, 76.0, false);
                                        }
                                        ui.add_space(24.0);
                                    } else {
                                        let pad = ((stage_size.x - 260.0) * 0.5).max(8.0);
                                        ui.add_space(pad);
                                    }

                                    // Hero Active Card
                                    if let Some(hero) = state.items.get(idx) {
                                        egui::Frame::NONE
                                            .fill(pal.panel_fill)
                                            .stroke(Stroke::new(1.2_f32, pal.tint_rim))
                                            .corner_radius(CornerRadius::same(24))
                                            .inner_margin(egui::Margin::same(18))
                                            .show(ui, |ui| {
                                                ui.set_width(220.0);
                                                ui.vertical_centered(|ui| {
                                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(hero_sz), egui::Sense::hover());
                                                    render_icon_in_rect(ui.painter(), r, &hero.document, pal.ink, None, pal.tint);
                                                    ui.add_space(8.0);
                                                    ui.label(RichText::new(&hero.name).size(16.0).strong().color(pal.ink));
                                                    ui.label(RichText::new(format!("{} · {}", hero.library, hero.license)).size(11.0).color(pal.tint));
                                                });
                                            });
                                    }

                                    if show_neighbors {
                                        ui.add_space(24.0);
                                        if let Some(next) = state.items.get(next_idx) {
                                            draw_mini_card(ui, next, pal, 76.0, false);
                                        }
                                    }
                                });
                            });
                        }
                        MotionPreset::LiveGrid => {
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::splat(14.0);
                                for (i, item) in state.items.iter().enumerate() {
                                    let active = i == idx;
                                    if draw_mini_card(ui, item, pal, 74.0, active) {
                                        state.active_idx = i;
                                    }
                                }
                            });
                        }
                    }

                    // Clickable Filmstrip at bottom of Stage
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                        ui.horizontal(|ui| {
                            for (i, item) in state.items.iter().enumerate() {
                                let selected = i == idx;
                                let frame = egui::Frame::NONE
                                    .fill(if selected { pal.tint_soft } else { Color32::TRANSPARENT })
                                    .stroke(Stroke::new(1.0_f32, if selected { pal.tint_rim } else { pal.hairline }))
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(egui::Margin::same(6));
                                let resp = frame.show(ui, |ui| {
                                    let (r, r_click) = ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::click());
                                    render_icon_in_rect(ui.painter(), r, &item.document, pal.ink, None, pal.tint);
                                    r_click
                                });
                                if resp.inner.clicked() {
                                    state.active_idx = i;
                                    state.slide_timer = 0.0;
                                }
                            }
                        });
                    });
                });
        });

    // Bottom Floating Recording Control Bar
    egui::Area::new(egui::Id::new("gallery_controls"))
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0))
        .show(ctx, |ui| {
            pal.glass_frame(24, 8).show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Record toggle
                    let rec_col = if state.recording {
                        Color32::from_rgb(239, 68, 68)
                    } else {
                        pal.ink_muted
                    };
                    let rec_btn = egui::Button::new(
                        RichText::new(if state.recording { lang.gallery_stop_rec() } else { lang.gallery_rec() })
                            .size(12.0)
                            .strong()
                            .color(rec_col),
                    )
                    .fill(if state.recording {
                        Color32::from_rgba_unmultiplied(239, 68, 68, 38)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(CornerRadius::same(16));
                    if ui.add(rec_btn).clicked() {
                        state.recording = !state.recording;
                        if state.recording {
                            state.elapsed_secs = 0.0;
                            state.playing = true;
                        }
                    }

                    // Play / Pause
                    let play_lbl = if state.playing { "⏸" } else { "▶" };
                    if ui.add(egui::Button::new(RichText::new(play_lbl).color(pal.ink)).frame(false)).clicked() {
                        state.playing = !state.playing;
                    }

                    ui.label(RichText::new("|").color(pal.hairline));

                    // Aspect Ratio Presets
                    for (aspect, lbl) in [
                        (AspectPreset::Video16x9, "16:9"),
                        (AspectPreset::Reels9x16, "9:16"),
                        (AspectPreset::Feed1x1, "1:1"),
                    ] {
                        let on = state.aspect == aspect;
                        if ui
                            .selectable_label(on, RichText::new(lbl).size(11.5).color(if on { pal.tint } else { pal.ink_muted }))
                            .clicked()
                        {
                            state.aspect = aspect;
                        }
                    }

                    ui.label(RichText::new("|").color(pal.hairline));

                    // Motion Presets
                    for (motion, lbl) in [
                        (MotionPreset::Carousel, lang.gallery_carousel()),
                        (MotionPreset::LiveGrid, lang.gallery_grid()),
                        (MotionPreset::Zoom, "Zoom"),
                    ] {
                        let on = state.motion == motion;
                        if ui
                            .selectable_label(on, RichText::new(lbl).size(11.5).color(if on { pal.tint } else { pal.ink_muted }))
                            .clicked()
                        {
                            state.motion = motion;
                        }
                    }

                    ui.label(RichText::new("|").color(pal.hairline));

                    // Open selected icon in Manual Editor
                    if ui
                        .add(egui::Button::new(RichText::new(lang.gallery_edit_manual()).size(11.5).color(pal.tint)).frame(false))
                        .clicked()
                    {
                        if let Some(item) = state.items.get(idx) {
                            open_in_manual = Some(item.document.clone());
                        }
                    }

                    // Export PNG Storyboard
                    let exp_btn = egui::Button::new(
                        RichText::new(lang.gallery_export_pack()).size(11.5).strong().color(pal.canvas_bg),
                    )
                    .fill(pal.ink)
                    .corner_radius(CornerRadius::same(14));
                    if ui.add(exp_btn).clicked() {
                        let saved = state.export_storyboard_pngs();
                        *toast = Some(lang.gallery_exported_toast(saved));
                    }
                });
            });
        });

    open_in_manual
}

fn draw_mini_card(
    ui: &mut egui::Ui,
    item: &CatalogItem,
    pal: GlassPalette,
    icon_sz: f32,
    active: bool,
) -> bool {
    let mut clicked = false;
    egui::Frame::NONE
        .fill(if active { pal.tint_soft } else { Color32::from_rgba_unmultiplied(255, 255, 255, 8) })
        .stroke(Stroke::new(1.0_f32, if active { pal.tint_rim } else { pal.hairline }))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(126.0);
            ui.vertical_centered(|ui| {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(icon_sz), egui::Sense::click());
                render_icon_in_rect(ui.painter(), r, &item.document, pal.ink, None, pal.tint);
                ui.add_space(6.0);
                ui.label(RichText::new(&item.name).size(11.5).color(pal.ink_muted));
                clicked = resp.clicked();
            });
        });
    clicked
}
