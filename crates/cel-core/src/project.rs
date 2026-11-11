//! Project AST, seeder, and aesthetic presets.
#![forbid(unsafe_code)]

use crate::palette::Palette;
use crate::xsheet::XSheet;
use cel_tlv::{ColorRgba, TlvCanvas};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Project preset aesthetics.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProjectPreset {
    /// Soft pencil line rules, multi-tone pastoral watercolor palettes, multiplane parallax
    GhibliPastoral,
    /// High-contrast lines, dark indexed swatches, 2.5D normal map lighting pipelines
    CyberpunkNeon,
    /// Classical film-grain noise nodes, standard Acme 3-peg alignments, saturated primary palettes
    Retro80sOva,
}

/// Project document root AST.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub palette: Palette,
    pub xsheet: XSheet,
    pub canvases: HashMap<String, TlvCanvas>,
}

impl Default for Project {
    fn default() -> Self {
        Self::new("Untitled Scene", 1920, 1080, 24.0)
    }
}

impl Project {
    pub fn new(name: impl Into<String>, width: u32, height: u32, fps: f32) -> Self {
        Self {
            name: name.into(),
            width,
            height,
            fps,
            palette: Palette::default(),
            xsheet: XSheet::default(),
            canvases: HashMap::new(),
        }
    }

    /// Seed a project based on production aesthetic presets.
    pub fn seed(preset: ProjectPreset) -> Self {
        match preset {
            ProjectPreset::GhibliPastoral => {
                let mut proj = Self::new("Ghibli Pastoral Meadow", 1920, 1080, 24.0);
                let _ = proj.palette.set_swatch(
                    1,
                    "Graphite_Line",
                    ColorRgba::new(0.2, 0.18, 0.15, 1.0),
                    Some("ink".into()),
                );
                let _ = proj.palette.set_swatch(
                    2,
                    "Meadow_Grass",
                    ColorRgba::new(0.45, 0.68, 0.32, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    3,
                    "Sky_Haze",
                    ColorRgba::new(0.68, 0.82, 0.95, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    4,
                    "Sunlight_Warm",
                    ColorRgba::new(0.99, 0.94, 0.82, 1.0),
                    Some("paint".into()),
                );
                proj.xsheet.set_exposure("Col_A", 1, 1, false);
                proj.xsheet.set_exposure("Col_A", 2, 1, true);
                proj.xsheet.set_exposure("Col_A", 3, 2, false);
                proj.xsheet.set_exposure("BG", 1, 1, false);
                proj
            }
            ProjectPreset::CyberpunkNeon => {
                let mut proj = Self::new("Neo-Tokyo Alley", 3840, 2160, 24.0);
                let _ = proj.palette.set_swatch(
                    1,
                    "Core_Ink",
                    ColorRgba::new(0.05, 0.05, 0.08, 1.0),
                    Some("ink".into()),
                );
                let _ = proj.palette.set_swatch(
                    2,
                    "Neon_Cyan",
                    ColorRgba::new(0.0, 0.95, 0.98, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    3,
                    "Neon_Magenta",
                    ColorRgba::new(1.0, 0.05, 0.65, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    4,
                    "Asphalt_Dark",
                    ColorRgba::new(0.12, 0.12, 0.16, 1.0),
                    Some("paint".into()),
                );
                proj.xsheet.set_exposure("Col_A", 1, 1, false);
                proj.xsheet.set_exposure("BG", 1, 1, false);
                proj
            }
            ProjectPreset::Retro80sOva => {
                let mut proj = Self::new("OVA Mecha Cockpit", 1920, 1080, 24.0);
                let _ = proj.palette.set_swatch(
                    1,
                    "Solid_Black_Ink",
                    ColorRgba::BLACK,
                    Some("ink".into()),
                );
                let _ = proj.palette.set_swatch(
                    2,
                    "Primary_Red",
                    ColorRgba::new(0.9, 0.1, 0.1, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    3,
                    "Primary_Blue",
                    ColorRgba::new(0.1, 0.2, 0.85, 1.0),
                    Some("paint".into()),
                );
                let _ = proj.palette.set_swatch(
                    4,
                    "Cell_Highlight",
                    ColorRgba::WHITE,
                    Some("paint".into()),
                );
                proj.xsheet.set_exposure("Col_A", 1, 1, false);
                proj.xsheet.set_exposure("Col_B", 1, 1, false);
                proj.xsheet.set_exposure("BG", 1, 1, false);
                proj
            }
        }
    }
}
