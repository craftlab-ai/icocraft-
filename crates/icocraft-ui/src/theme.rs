use eframe::egui::{self, Color32, CornerRadius, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentTint {
    Mel,
    Amarelo,
    Verde,
    Cristal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassSurface {
    Obsidian,
    LightFrost,
}

#[derive(Debug, Clone, Copy)]
pub struct GlassPalette {
    pub canvas_bg: Color32,
    pub panel_fill: Color32,
    pub panel_rim: Color32,
    pub hairline: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub ink_dim: Color32,
    pub tint: Color32,
    pub tint_soft: Color32,
    pub tint_rim: Color32,
    pub keyline: Color32,
    pub grid_line: Color32,
}

impl GlassPalette {
    pub fn build(surface: GlassSurface, tint_kind: AccentTint) -> Self {
        let (tint, tint_soft, tint_rim, keyline) = match (surface, tint_kind) {
            (GlassSurface::Obsidian, AccentTint::Mel) => (
                Color32::from_rgb(245, 166, 35),
                Color32::from_rgba_unmultiplied(245, 166, 35, 38),
                Color32::from_rgba_unmultiplied(245, 166, 35, 105),
                Color32::from_rgba_unmultiplied(245, 166, 35, 65),
            ),
            (GlassSurface::Obsidian, AccentTint::Amarelo) => (
                Color32::from_rgb(250, 204, 21),
                Color32::from_rgba_unmultiplied(250, 204, 21, 36),
                Color32::from_rgba_unmultiplied(250, 204, 21, 100),
                Color32::from_rgba_unmultiplied(250, 204, 21, 60),
            ),
            (GlassSurface::Obsidian, AccentTint::Verde) => (
                Color32::from_rgb(16, 185, 129),
                Color32::from_rgba_unmultiplied(16, 185, 129, 38),
                Color32::from_rgba_unmultiplied(16, 185, 129, 105),
                Color32::from_rgba_unmultiplied(16, 185, 129, 65),
            ),
            (GlassSurface::Obsidian, AccentTint::Cristal) => (
                Color32::from_rgb(226, 232, 240),
                Color32::from_rgba_unmultiplied(255, 255, 255, 28),
                Color32::from_rgba_unmultiplied(255, 255, 255, 85),
                Color32::from_rgba_unmultiplied(255, 255, 255, 52),
            ),
            (GlassSurface::LightFrost, AccentTint::Verde) => (
                Color32::from_rgb(5, 150, 105),
                Color32::from_rgba_unmultiplied(16, 185, 129, 34),
                Color32::from_rgba_unmultiplied(5, 150, 105, 92),
                Color32::from_rgba_unmultiplied(5, 150, 105, 65),
            ),
            (GlassSurface::LightFrost, AccentTint::Mel) => (
                Color32::from_rgb(217, 119, 6),
                Color32::from_rgba_unmultiplied(245, 158, 11, 34),
                Color32::from_rgba_unmultiplied(217, 119, 6, 90),
                Color32::from_rgba_unmultiplied(217, 119, 6, 62),
            ),
            (GlassSurface::LightFrost, AccentTint::Amarelo) => (
                Color32::from_rgb(202, 138, 4),
                Color32::from_rgba_unmultiplied(250, 204, 21, 38),
                Color32::from_rgba_unmultiplied(202, 138, 4, 90),
                Color32::from_rgba_unmultiplied(202, 138, 4, 60),
            ),
            (GlassSurface::LightFrost, AccentTint::Cristal) => (
                Color32::from_rgb(51, 65, 85),
                Color32::from_rgba_unmultiplied(15, 23, 42, 20),
                Color32::from_rgba_unmultiplied(15, 23, 42, 65),
                Color32::from_rgba_unmultiplied(15, 23, 42, 48),
            ),
        };

        match surface {
            GlassSurface::Obsidian => Self {
                canvas_bg: Color32::from_rgb(12, 13, 16),
                panel_fill: Color32::from_rgba_unmultiplied(24, 25, 31, 218),
                panel_rim: Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                hairline: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                ink: Color32::from_rgb(245, 245, 247),
                ink_muted: Color32::from_rgba_unmultiplied(245, 245, 247, 155),
                ink_dim: Color32::from_rgba_unmultiplied(245, 245, 247, 92),
                tint,
                tint_soft,
                tint_rim,
                keyline,
                grid_line: Color32::from_rgba_unmultiplied(255, 255, 255, 13),
            },
            GlassSurface::LightFrost => Self {
                canvas_bg: Color32::from_rgb(238, 241, 245),
                panel_fill: Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                panel_rim: Color32::from_rgba_unmultiplied(15, 23, 42, 24),
                hairline: Color32::from_rgba_unmultiplied(15, 23, 42, 18),
                ink: Color32::from_rgb(17, 24, 39),
                ink_muted: Color32::from_rgba_unmultiplied(17, 24, 39, 150),
                ink_dim: Color32::from_rgba_unmultiplied(17, 24, 39, 92),
                tint,
                tint_soft,
                tint_rim,
                keyline,
                grid_line: Color32::from_rgba_unmultiplied(15, 23, 42, 14),
            },
        }
    }

    pub fn apply_egui_visuals(self, ctx: &egui::Context, surface: GlassSurface) {
        let mut visuals = match surface {
            GlassSurface::Obsidian => egui::Visuals::dark(),
            GlassSurface::LightFrost => egui::Visuals::light(),
        };
        visuals.panel_fill = self.canvas_bg;
        visuals.window_fill = self.panel_fill;
        visuals.window_stroke = Stroke::new(1.0, self.panel_rim);
        visuals.window_corner_radius = CornerRadius::same(18);
        visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.ink_muted);
        visuals.widgets.hovered.weak_bg_fill = self.tint_soft;
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.ink);
        visuals.widgets.active.weak_bg_fill = self.tint_soft;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, self.tint_rim);
        visuals.selection.bg_fill = self.tint_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.tint);
        ctx.set_visuals(visuals);
    }

    pub fn glass_frame(self, radius: u8, margin: i8) -> egui::Frame {
        egui::Frame::NONE
            .fill(self.panel_fill)
            .stroke(Stroke::new(1.0, self.panel_rim))
            .corner_radius(CornerRadius::same(radius))
            .inner_margin(egui::Margin::same(margin))
    }
}
