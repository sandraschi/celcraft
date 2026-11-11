//! Spreadsheet Exposure Sheet (X-Sheet) matrix model.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Exposure cell content.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CellExposure {
    /// Level frame number (e.g. Drawing 1, 2, 3...)
    pub level_frame: u32,
    /// Whether this frame is an extended hold from a previous keyframe
    pub is_hold: bool,
}

/// An X-Sheet column representing an animation level or layer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Column {
    pub name: String,
    pub level_id: String,
    /// Map from frame number (1-based) to exposure
    pub cells: HashMap<u32, CellExposure>,
}

impl Column {
    pub fn new(name: impl Into<String>, level_id: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            level_id: level_id.into(),
            cells: HashMap::new(),
        }
    }

    pub fn get_cell(&self, frame: u32) -> Option<&CellExposure> {
        self.cells.get(&frame)
    }

    pub fn set_cell(&mut self, frame: u32, level_frame: u32, is_hold: bool) {
        self.cells.insert(
            frame,
            CellExposure {
                level_frame,
                is_hold,
            },
        );
    }

    pub fn clear_cell(&mut self, frame: u32) {
        self.cells.remove(&frame);
    }
}

/// The entire X-Sheet matrix.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct XSheet {
    pub total_frames: u32,
    pub columns: Vec<Column>,
}

impl Default for XSheet {
    fn default() -> Self {
        Self::new(24)
    }
}

impl XSheet {
    /// Create an empty X-Sheet with no default columns.
    pub fn empty(total_frames: u32) -> Self {
        Self {
            total_frames,
            columns: Vec::new(),
        }
    }

    pub fn new(total_frames: u32) -> Self {
        Self {
            total_frames,
            columns: vec![
                Column::new("Col_A", "level_a"),
                Column::new("Col_B", "level_b"),
                Column::new("BG", "level_bg"),
            ],
        }
    }

    pub fn find_column_mut(&mut self, name: &str) -> Option<&mut Column> {
        self.columns.iter_mut().find(|c| c.name == name)
    }

    pub fn find_column(&self, name: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.name == name)
    }

    pub fn set_exposure(
        &mut self,
        column_name: &str,
        frame: u32,
        level_frame: u32,
        is_hold: bool,
    ) -> bool {
        if let Some(col) = self.find_column_mut(column_name) {
            col.set_cell(frame, level_frame, is_hold);
            if frame > self.total_frames {
                self.total_frames = frame;
            }
            true
        } else {
            false
        }
    }

    pub fn clear_exposure(&mut self, column_name: &str, frame: u32) -> bool {
        if let Some(col) = self.find_column_mut(column_name) {
            col.clear_cell(frame);
            true
        } else {
            false
        }
    }

    /// Number of active columns in the X-Sheet.
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// Read cell exposure by frame number and column index.
    pub fn get_cell(&self, frame: u32, col_idx: usize) -> Option<&CellExposure> {
        self.columns.get(col_idx).and_then(|c| c.get_cell(frame))
    }

    /// Set cell exposure by frame number and column index.
    pub fn set_cell_at(&mut self, frame: u32, col_idx: usize, level_frame: u32, is_hold: bool) {
        if let Some(col) = self.columns.get_mut(col_idx) {
            col.set_cell(frame, level_frame, is_hold);
            if frame > self.total_frames {
                self.total_frames = frame;
            }
        }
    }

    /// Ensure a column with the given name exists, appending if absent.
    pub fn ensure_column(&mut self, name: &str, level_id: &str) -> usize {
        if let Some(idx) = self.columns.iter().position(|c| c.name == name) {
            idx
        } else {
            self.columns.push(Column::new(name, level_id));
            self.columns.len().saturating_sub(1)
        }
    }
}
