//! Project AST, seeder, and aesthetic presets.
#![forbid(unsafe_code)]

use crate::level::{Level, CURRENT_FILE_FORMAT};
use crate::palette::Palette;
use crate::xsheet::XSheet;
use cel_render::{BlendMode, MultiplaneCamera, ParticleConfig, PostFxConfig};
use cel_tlv::{ColorRgba, TlvCanvas};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Project preset aesthetics.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProjectPreset {
    /// Soft pencil line rules, multi-tone pastoral watercolor palettes, multiplane parallax
    #[serde(alias = "GhibliPastoral")] // legacy-alias
    Pastoral,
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

/// Source content of a depth-sorted scene layer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LayerSource {
    Plate(Plate),
    CelColumn { column: String },
}

/// Depth-sorted multiplane compositing layer with blend mode and opacity.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneLayer {
    pub name: String,
    /// Depth from camera (higher = farther away, e.g. sky 2000, midground 1000, cel 500, fg 250).
    pub z_depth: f32,
    /// Layer opacity 0.0..=1.0.
    pub opacity: f32,
    /// Compositing blend mode (`normal`, `multiply`, `screen`, `add`, `overlay`).
    pub blend: BlendMode,
    pub visible: bool,
    pub source: LayerSource,
}

/// Interpolation curve between two camera keyframes.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CameraEasing {
    Linear,
    #[default]
    EaseInOut,
    Cubic,
}

impl CameraEasing {
    pub fn parse_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "linear" => Self::Linear,
            "cubic" => Self::Cubic,
            _ => Self::EaseInOut,
        }
    }

    pub fn eval(self, t: f32) -> f32 {
        let u = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => u,
            Self::EaseInOut => u * u * (3.0 - 2.0 * u),
            Self::Cubic => {
                if u < 0.5 {
                    4.0 * u * u * u
                } else {
                    1.0 - (-2.0 * u + 2.0).powi(3) / 2.0
                }
            }
        }
    }
}

/// Camera pose pinned to a timeline frame.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CameraKeyframe {
    pub frame: u32,
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    pub focal_distance: f32,
    pub aperture: f32,
    #[serde(default)]
    pub easing: CameraEasing,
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
    /// Scene cast: independent animation levels (Plan 02). Empty on pre-v3 files until migrated.
    #[serde(default)]
    pub levels: Vec<Level>,
    pub canvases: HashMap<String, TlvCanvas>,
    /// File format marker. 2 is compact RLE canvases; 3 adds `levels` and typed `Column` fields.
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
    /// Multi-layer Z-stack (sky, clouds, midground, character cels, foreground).
    /// When empty, delivery uses the legacy single `plate` + active character cel.
    #[serde(default)]
    pub layers: Vec<SceneLayer>,
    /// Keyframed multiplane camera poses sorted by `frame`.
    #[serde(default)]
    pub camera_keyframes: Vec<CameraKeyframe>,
    /// post-FX (bloom, sun shafts, 2.5D rim light, color grade, grain).
    #[serde(default)]
    pub post_fx: PostFxConfig,
    /// Procedural atmospheric particles (rain, snow, cherry blossoms, sunlit dust motes).
    #[serde(default)]
    pub particles: ParticleConfig,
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
            levels: Vec::new(),
            canvases: HashMap::new(),
            file_format: CURRENT_FILE_FORMAT,
            plate: None,
            matte: None,
            shots: vec![Shot::opening()],
            active_shot: 0,
            camera: sharp_camera(),
            dialogue_path: String::new(),
            layers: Vec::new(),
            camera_keyframes: Vec::new(),
            post_fx: PostFxConfig::default(),
            particles: ParticleConfig::default(),
        }
    }

    /// Evaluate the interpolated multiplane camera at `frame`.
    /// Falls back to `self.camera` when no camera keyframes are defined.
    pub fn camera_at(&self, frame: u32) -> MultiplaneCamera {
        if self.camera_keyframes.is_empty() {
            return self.camera;
        }
        let mut sorted = self.camera_keyframes.clone();
        sorted.sort_by_key(|k| k.frame);
        let Some(first) = sorted.first() else {
            return self.camera;
        };
        if frame <= first.frame {
            return MultiplaneCamera {
                pos_x: first.pos_x,
                pos_y: first.pos_y,
                pos_z: first.pos_z,
                focal_distance: first.focal_distance,
                aperture: first.aperture,
                fov_deg: self.camera.fov_deg,
            };
        }
        let Some(last) = sorted.last() else {
            return self.camera;
        };
        if frame >= last.frame {
            return MultiplaneCamera {
                pos_x: last.pos_x,
                pos_y: last.pos_y,
                pos_z: last.pos_z,
                focal_distance: last.focal_distance,
                aperture: last.aperture,
                fov_deg: self.camera.fov_deg,
            };
        }
        for pair in sorted.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            if frame >= a.frame && frame <= b.frame {
                let span = b.frame.saturating_sub(a.frame).max(1) as f32;
                let t = a.easing.eval((frame.saturating_sub(a.frame) as f32) / span);
                let lerp = |u: f32, v: f32| u + (v - u) * t;
                return MultiplaneCamera {
                    pos_x: lerp(a.pos_x, b.pos_x),
                    pos_y: lerp(a.pos_y, b.pos_y),
                    pos_z: lerp(a.pos_z, b.pos_z),
                    focal_distance: lerp(a.focal_distance, b.focal_distance),
                    aperture: lerp(a.aperture, b.aperture),
                    fov_deg: self.camera.fov_deg,
                };
            }
        }
        self.camera
    }

    /// Seed a project based on production aesthetic presets.
    pub fn seed(preset: ProjectPreset) -> Self {
        match preset {
            ProjectPreset::Pastoral => {
                let mut proj = Self::new("Pastoral Meadow", 1920, 1080, 24.0);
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
