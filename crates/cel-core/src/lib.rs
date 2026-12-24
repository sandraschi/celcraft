//! cel-core: Document AST, palette models, X-sheet matrix, and universal command bus.
#![forbid(unsafe_code)]

pub mod animation;
pub mod cel_shadow;
pub mod demos;
pub mod dispatch;
pub mod layered_ingest;
pub mod level;
pub mod open_scene;
pub mod palette;
pub mod project;
pub mod scene;
pub mod skills;
pub mod storyboard;
pub mod tnz_import;
pub mod tpl;
pub mod tween;
pub mod xsheet;

pub use dispatch::{dispatch, Command};
pub use layered_ingest::{import_layered_slices, LayerSlice};
pub use level::{
    migrate_legacy_canvases_to_levels, ColumnKind, Drawing, FrameId, Level, LevelId, LevelKind,
    PaletteRef, StageObjectId, CURRENT_FILE_FORMAT,
};
pub use open_scene::{open_scene, OpenSceneReport};
pub use palette::{Palette, Swatch};
pub use project::{CharacterMatte, Plate, Project, ProjectPreset, Shot};
pub use tnz_import::{
    export_project_to_tnz, export_tnz_toonz_v71, export_tnz_v2, import_tnz_to_project, parse_tnz,
    resolve_tnz_path, TnzScene,
};
pub use tpl::{read_tpl, write_tpl};
pub use xsheet::{CellExposure, Column, XSheet};
