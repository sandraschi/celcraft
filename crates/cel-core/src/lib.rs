//! cel-core: Document AST, palette models, X-sheet matrix, and universal command bus.
#![forbid(unsafe_code)]

pub mod animation;
pub mod cel_shadow;
pub mod demos;
pub mod dispatch;
pub mod layered_ingest;
pub mod palette;
pub mod project;
pub mod scene;
pub mod skills;
pub mod storyboard;
pub mod tnz_import;
pub mod tween;
pub mod xsheet;

pub use dispatch::{dispatch, Command};
pub use layered_ingest::{import_layered_slices, LayerSlice};
pub use palette::{Palette, Swatch};
pub use project::{CharacterMatte, Plate, Project, ProjectPreset, Shot};
pub use tnz_import::{export_project_to_tnz, import_tnz_to_project, parse_tnz, TnzScene};
pub use xsheet::{CellExposure, Column, XSheet};
