//! cel-core: Document AST, palette models, X-sheet matrix, and universal command bus.
#![forbid(unsafe_code)]

pub mod dispatch;
pub mod palette;
pub mod project;
pub mod xsheet;

pub use dispatch::{dispatch, Command};
pub use palette::{Palette, Swatch};
pub use project::{Project, ProjectPreset};
pub use xsheet::{CellExposure, Column, XSheet};
