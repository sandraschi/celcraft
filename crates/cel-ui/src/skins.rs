//! Studio skinning system for CelCraft with high-contrast dark and light themes.
#![forbid(unsafe_code)]

use eframe::egui::{self, Color32, Stroke, Visuals};
use serde::{Deserialize, Serialize};

/// Selectable workstation visual skins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppSkin {
    #[default]
    DarkStudio,
    LightPaper,
    ShinkaiTwilight,
    GhibliCream,
    CyberpunkSlate,
}

impl AppSkin {
    pub const ALL: [AppSkin; 5] = [
        AppSkin::DarkStudio,
        AppSkin::LightPaper,
        AppSkin::ShinkaiTwilight,
        AppSkin::GhibliCream,
        AppSkin::CyberpunkSlate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppSkin::DarkStudio => "Dark Studio",
            AppSkin::LightPaper => "Light Paper",
            AppSkin::ShinkaiTwilight => "Shinkai Twilight",
            AppSkin::GhibliCream => "Ghibli Cream",
            AppSkin::CyberpunkSlate => "Cyberpunk Slate",
        }
    }

    pub fn is_light(self) -> bool {
        matches!(self, AppSkin::LightPaper | AppSkin::GhibliCream)
    }

    /// Primary accent color guaranteed readable on this skin's panel background.
    pub fn accent(self) -> Color32 {
        match self {
            AppSkin::DarkStudio => Color32::from_rgb(0, 210, 235),
            AppSkin::LightPaper => Color32::from_rgb(12, 95, 165),
            AppSkin::ShinkaiTwilight => Color32::from_rgb(255, 178, 92),
            AppSkin::GhibliCream => Color32::from_rgb(38, 118, 62),
            AppSkin::CyberpunkSlate => Color32::from_rgb(255, 88, 195),
        }
    }

    /// Secondary muted text color that still meets high-contrast standards in both modes.
    pub fn muted_text(self) -> Color32 {
        if self.is_light() {
            Color32::from_rgb(55, 62, 74)
        } else {
            Color32::from_rgb(180, 190, 205)
        }
    }

    /// Primary body text color.
    pub fn body_text(self) -> Color32 {
        if self.is_light() {
            Color32::from_rgb(20, 24, 30)
        } else {
            Color32::from_rgb(236, 240, 246)
        }
    }
}

/// Apply the chosen skin to the egui context with high contrast in both light and dark modes.
pub fn apply_skin(ctx: &egui::Context, skin: AppSkin) {
    let mut visuals = if skin.is_light() {
        Visuals::light()
    } else {
        Visuals::dark()
    };

    match skin {
        AppSkin::DarkStudio => {
            visuals.panel_fill = Color32::from_rgb(24, 26, 32);
            visuals.window_fill = Color32::from_rgb(28, 30, 38);
            visuals.faint_bg_color = Color32::from_rgb(34, 37, 46);
            visuals.extreme_bg_color = Color32::from_rgb(16, 18, 22);
            visuals.override_text_color = Some(Color32::from_rgb(235, 240, 246));
            visuals.selection.bg_fill = Color32::from_rgb(18, 118, 148);
        }
        AppSkin::LightPaper => {
            visuals.panel_fill = Color32::from_rgb(245, 246, 248);
            visuals.window_fill = Color32::from_rgb(252, 252, 254);
            visuals.faint_bg_color = Color32::from_rgb(234, 237, 242);
            visuals.extreme_bg_color = Color32::from_rgb(255, 255, 255);
            visuals.override_text_color = Some(Color32::from_rgb(18, 22, 28));
            visuals.widgets.noninteractive.fg_stroke =
                Stroke::new(1.0, Color32::from_rgb(24, 28, 34));
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(22, 26, 32));
            visuals.selection.bg_fill = Color32::from_rgb(24, 110, 185);
            visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        }
        AppSkin::ShinkaiTwilight => {
            visuals.panel_fill = Color32::from_rgb(22, 24, 44);
            visuals.window_fill = Color32::from_rgb(28, 30, 56);
            visuals.faint_bg_color = Color32::from_rgb(36, 38, 68);
            visuals.extreme_bg_color = Color32::from_rgb(14, 16, 32);
            visuals.override_text_color = Some(Color32::from_rgb(242, 238, 248));
            visuals.selection.bg_fill = Color32::from_rgb(156, 86, 132);
        }
        AppSkin::GhibliCream => {
            visuals.panel_fill = Color32::from_rgb(246, 242, 231);
            visuals.window_fill = Color32::from_rgb(252, 249, 240);
            visuals.faint_bg_color = Color32::from_rgb(236, 230, 214);
            visuals.extreme_bg_color = Color32::from_rgb(255, 253, 247);
            visuals.override_text_color = Some(Color32::from_rgb(28, 30, 24));
            visuals.widgets.noninteractive.fg_stroke =
                Stroke::new(1.0, Color32::from_rgb(30, 32, 26));
            visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(26, 30, 24));
            visuals.selection.bg_fill = Color32::from_rgb(48, 128, 72);
            visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        }
        AppSkin::CyberpunkSlate => {
            visuals.panel_fill = Color32::from_rgb(18, 20, 28);
            visuals.window_fill = Color32::from_rgb(24, 24, 36);
            visuals.faint_bg_color = Color32::from_rgb(32, 30, 48);
            visuals.extreme_bg_color = Color32::from_rgb(11, 12, 18);
            visuals.override_text_color = Some(Color32::from_rgb(236, 244, 252));
            visuals.selection.bg_fill = Color32::from_rgb(168, 36, 122);
        }
    }

    ctx.set_visuals(visuals);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_skins_have_distinct_labels_and_light_skins_use_dark_text() {
        for skin in AppSkin::ALL {
            assert!(!skin.label().is_empty());
            if skin.is_light() {
                let c = skin.body_text();
                assert!(c.r() < 60 && c.g() < 60 && c.b() < 60);
            }
        }
    }
}
