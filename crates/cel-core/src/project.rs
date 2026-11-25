//! Project AST, seeder, and aesthetic presets.
#![forbid(unsafe_code)]

use crate::palette::Palette;
use crate::xsheet::XSheet;
use cel_render::MultiplaneCamera;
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

/// One edited shot: a frame range, the character column, and the background column.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shot {
    pub name: String,
    pub start_frame: u32,
    pub end_frame: u32,
    pub character_column: String,
    pub background: String,
}

impl Shot {
    /// The shot every new project starts with.
    pub fn opening() -> Self {
        Self {
            name: "Shot 01".into(),
            start_frame: 1,
            end_frame: 24,
            character_column: "Col_A".into(),
            background: "BG".into(),
        }
    }
}

/// Figure mask aligned to a plate. `rle` is base64 RLE of `u32` words,
/// `0` for background and `255` for the figure.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CharacterMatte {
    pub width: u32,
    pub height: u32,
    pub rle: String,
    pub runner: String,
}

/// Full-color background plate. Pixels are RLE+base64 `u32` words
/// (`r | g<<8 | b<<16 | a<<24`), resampled on import so a 1080p source
/// does not land in the project as an uncompressed JSON array.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Plate {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub rle: String,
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
    /// File format marker. 2 is the compact RLE canvas format.
    #[serde(default = "default_file_format")]
    pub file_format: u32,
    /// Background plate, when one has been imported.
    #[serde(default)]
    pub plate: Option<Plate>,
    /// Figure mask for the plate. Same pixel grid as the plate. `0` is
    /// background, `255` is the figure. Absent on projects saved before 8.10.
    #[serde(default)]
    pub matte: Option<CharacterMatte>,
    /// Shots. Empty on legacy files; open fills in `Shot::opening`.
    #[serde(default)]
    pub shots: Vec<Shot>,
    /// Which shot `cel_key` reads. Legacy files use the first shot.
    #[serde(default)]
    pub active_shot: usize,
    /// Multiplane camera. Aperture 0 keeps delivery sharp.
    #[serde(default = "sharp_camera")]
    pub camera: MultiplaneCamera,
    /// WAV used by render mux and timeline seek. Empty when none is loaded.
    #[serde(default)]
    pub dialogue_path: String,
}

fn sharp_camera() -> MultiplaneCamera {
    MultiplaneCamera {
        aperture: 0.0,
        ..MultiplaneCamera::default()
    }
}

fn default_file_format() -> u32 {
    2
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
            file_format: 2,
            plate: None,
            matte: None,
            shots: vec![Shot::opening()],
            active_shot: 0,
            camera: sharp_camera(),
            dialogue_path: String::new(),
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
