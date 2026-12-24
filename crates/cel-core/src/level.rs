//! Scene cast level model, frame identifiers, and legacy canvas migration (Plan 02).
#![forbid(unsafe_code)]

use crate::project::{Plate, Project};
use crate::scene;
use cel_tlv::TlvCanvas;
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

/// Identifier of a level in `Project::levels` (matches `Column::level_id`).
pub type LevelId = String;

/// Identifier of a stage object in the scene hierarchy (e.g. `"Table"`, `"Col1"`).
pub type StageObjectId = String;

/// Current `.celcraft` project file format version (3 adds `Project::levels` and typed `Column` fields).
pub const CURRENT_FILE_FORMAT: u32 = 3;

/// Default DPI for raster levels when none is specified.
pub const DEFAULT_LEVEL_DPI: (f32, f32) = (120.0, 120.0);

fn default_dpi() -> (f32, f32) {
    DEFAULT_LEVEL_DPI
}

/// A drawing identifier inside a level, supporting optional letter suffixes (e.g. `12`, `12a`).
///
/// Serializes as a compact string (`"12"`, `"12a"`) so it works directly as a JSON map key
/// in `BTreeMap<FrameId, Drawing>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameId {
    pub number: u32,
    pub suffix: Option<char>,
}

impl FrameId {
    /// Create a plain numeric frame identifier (e.g. `1`, `12`).
    pub const fn new(number: u32) -> Self {
        Self {
            number,
            suffix: None,
        }
    }

    /// Create a frame identifier with a single ASCII letter suffix (e.g. `12a`).
    pub const fn with_suffix(number: u32, suffix: char) -> Self {
        Self {
            number,
            suffix: Some(suffix),
        }
    }

    /// Parse a frame identifier such as `"1"`, `"0012"`, or `"12a"`.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("empty frame id".into());
        }
        let digit_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digit_len == 0 {
            return Err(format!("frame id '{trimmed}' does not start with a number"));
        }
        let (num_part, rest) = trimmed.split_at(digit_len);
        let number = num_part
            .parse::<u32>()
            .map_err(|e| format!("invalid frame number '{num_part}': {e}"))?;
        let suffix = if rest.is_empty() {
            None
        } else {
            let mut chars = rest.chars();
            let Some(ch) = chars.next() else {
                return Err(format!("invalid suffix in frame id '{trimmed}'"));
            };
            if chars.next().is_some() || !ch.is_ascii_alphabetic() {
                return Err(format!(
                    "frame id suffix '{rest}' must be a single ASCII letter"
                ));
            }
            Some(ch.to_ascii_lowercase())
        };
        Ok(Self { number, suffix })
    }
}

impl Ord for FrameId {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.number
            .cmp(&other.number)
            .then_with(|| self.suffix.cmp(&other.suffix))
    }
}

impl PartialOrd for FrameId {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for FrameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.suffix {
            Some(ch) => write!(f, "{}{}", self.number, ch),
            None => write!(f, "{}", self.number),
        }
    }
}

impl FromStr for FrameId {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for FrameId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for FrameId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(de::Error::custom)
    }
}

/// Kind of animation level stored in the scene cast.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LevelKind {
    /// Dual-channel palette-indexed cel raster (`TlvCanvas`).
    #[default]
    ToonzRaster,
    /// Full-colour RGBA image sequence (`Plate`).
    FullColor,
    /// Audio track level.
    Sound,
    /// Vector stroke level placeholder (out of scope until Plan 11).
    Vector,
    /// Mesh deformation level placeholder (out of scope until Plan 11).
    Mesh,
}

/// Kind of column in the exposure sheet.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    /// Standard drawable level column (ToonzRaster, FullColor, or Vector).
    #[default]
    Level,
    /// Audio track column.
    Sound,
    /// Palette override column.
    Palette,
    /// Mesh column placeholder.
    Mesh,
}

/// Palette association for a level.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PaletteRef {
    /// Uses the project's shared palette.
    #[default]
    Project,
    /// References an external `.tpl` or `.gpl` palette file on disk.
    External { path: String },
}

/// A single drawing stored inside a `Level`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Drawing {
    /// Palette-indexed dual-channel ink/paint cel.
    Cel(TlvCanvas),
    /// Full-colour RLE-compressed RGBA image.
    Image(Plate),
}

/// One animation level in `Project::levels` (the scene cast).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Level {
    pub id: LevelId,
    pub name: String,
    #[serde(default)]
    pub kind: LevelKind,
    pub size: (u32, u32),
    #[serde(default = "default_dpi")]
    pub dpi: (f32, f32),
    #[serde(default)]
    pub palette: PaletteRef,
    #[serde(default)]
    pub drawings: BTreeMap<FrameId, Drawing>,
    #[serde(default)]
    pub source_path: Option<String>,
}

impl Level {
    /// Create a new empty palette-indexed raster level.
    pub fn new_cel(
        id: impl Into<LevelId>,
        name: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: LevelKind::ToonzRaster,
            size: (width.max(1), height.max(1)),
            dpi: DEFAULT_LEVEL_DPI,
            palette: PaletteRef::Project,
            drawings: BTreeMap::new(),
            source_path: None,
        }
    }

    /// Create a new empty full-colour image level.
    pub fn new_full_color(
        id: impl Into<LevelId>,
        name: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: LevelKind::FullColor,
            size: (width.max(1), height.max(1)),
            dpi: DEFAULT_LEVEL_DPI,
            palette: PaletteRef::Project,
            drawings: BTreeMap::new(),
            source_path: None,
        }
    }

    /// Look up a drawing by `FrameId`.
    pub fn drawing(&self, frame: FrameId) -> Option<&Drawing> {
        self.drawings.get(&frame)
    }

    /// Look up a mutable drawing by `FrameId`.
    pub fn drawing_mut(&mut self, frame: FrameId) -> Option<&mut Drawing> {
        self.drawings.get_mut(&frame)
    }

    /// Look up a `TlvCanvas` drawing by `FrameId`.
    pub fn cel(&self, frame: FrameId) -> Option<&TlvCanvas> {
        match self.drawings.get(&frame) {
            Some(Drawing::Cel(canvas)) => Some(canvas),
            _ => None,
        }
    }

    /// Look up a mutable `TlvCanvas` drawing by `FrameId`.
    pub fn cel_mut(&mut self, frame: FrameId) -> Option<&mut TlvCanvas> {
        match self.drawings.get_mut(&frame) {
            Some(Drawing::Cel(canvas)) => Some(canvas),
            _ => None,
        }
    }

    /// Insert or replace a `TlvCanvas` drawing at `frame`.
    pub fn insert_cel(&mut self, frame: FrameId, canvas: TlvCanvas) {
        self.drawings.insert(frame, Drawing::Cel(canvas));
    }
}

impl Project {
    /// Look up a level in the scene cast by its id.
    pub fn level(&self, id: &str) -> Option<&Level> {
        self.levels.iter().find(|lvl| lvl.id == id)
    }

    /// Look up a mutable level in the scene cast by its id.
    pub fn level_mut(&mut self, id: &str) -> Option<&mut Level> {
        self.levels.iter_mut().find(|lvl| lvl.id == id)
    }

    /// Look up a drawing by `(level_id, FrameId)`.
    pub fn drawing(&self, level_id: &str, frame: FrameId) -> Option<&Drawing> {
        self.level(level_id).and_then(|lvl| lvl.drawing(frame))
    }

    /// Look up a mutable drawing by `(level_id, FrameId)`.
    pub fn drawing_mut(&mut self, level_id: &str, frame: FrameId) -> Option<&mut Drawing> {
        self.level_mut(level_id)
            .and_then(|lvl| lvl.drawing_mut(frame))
    }

    /// Read the cel canvas for `(column, frame)` from `self.levels`, falling back
    /// to legacy `self.canvases` when the level cast does not yet hold that drawing.
    pub fn cel_for_column(&self, column: &str, frame: u32) -> Option<&TlvCanvas> {
        let (level_id, frame_id) = scene::cel_ref_for_column(self, column, frame);
        if let Some(canvas) = self.level(&level_id).and_then(|lvl| lvl.cel(frame_id)) {
            return Some(canvas);
        }
        let legacy_key = scene::cel_key_for_column(self, column, frame);
        self.canvases.get(&legacy_key)
    }

    /// Read the active shot character column's cel canvas for `frame`.
    pub fn cel(&self, frame: u32) -> Option<&TlvCanvas> {
        let col = scene::active_shot(self)
            .map(|s| s.character_column.as_str())
            .unwrap_or("Col_A");
        self.cel_for_column(col, frame)
    }

    /// Return a mutable reference to the cel canvas for `(column, frame)` inside `self.levels`,
    /// creating the level and drawing if absent (seeding from legacy `self.canvases` if present).
    pub fn cel_for_column_mut(&mut self, column: &str, frame: u32) -> Option<&mut TlvCanvas> {
        let (level_id, frame_id) = scene::cel_ref_for_column(self, column, frame);
        let default_w = self.width.max(1);
        let default_h = self.height.max(1);
        let seed_legacy = if self
            .level(&level_id)
            .and_then(|lvl| lvl.cel(frame_id))
            .is_none()
        {
            let legacy_key = scene::cel_key_for_column(self, column, frame);
            self.canvases.get(&legacy_key).cloned()
        } else {
            None
        };

        let level_idx = if let Some(idx) = self.levels.iter().position(|lvl| lvl.id == level_id) {
            idx
        } else {
            let (w, h) = seed_legacy
                .as_ref()
                .map(|c| (c.width(), c.height()))
                .unwrap_or((default_w, default_h));
            self.levels
                .push(Level::new_cel(level_id, column.to_string(), w, h));
            self.levels.len().saturating_sub(1)
        };

        let lvl = self.levels.get_mut(level_idx)?;
        match lvl.drawings.entry(frame_id) {
            std::collections::btree_map::Entry::Occupied(mut occ) => {
                if !matches!(occ.get(), Drawing::Cel(_)) {
                    let canvas =
                        seed_legacy.unwrap_or_else(|| TlvCanvas::new(default_w, default_h));
                    occ.insert(Drawing::Cel(canvas));
                }
                match occ.into_mut() {
                    Drawing::Cel(canvas) => Some(canvas),
                    Drawing::Image(_) => None,
                }
            }
            std::collections::btree_map::Entry::Vacant(vac) => {
                let canvas = seed_legacy.unwrap_or_else(|| TlvCanvas::new(default_w, default_h));
                match vac.insert(Drawing::Cel(canvas)) {
                    Drawing::Cel(canvas) => Some(canvas),
                    Drawing::Image(_) => None,
                }
            }
        }
    }

    /// Return a mutable reference to the active shot character column's cel canvas for `frame`.
    pub fn cel_mut(&mut self, frame: u32) -> Option<&mut TlvCanvas> {
        let col = scene::active_shot(self)
            .map(|s| s.character_column.clone())
            .unwrap_or_else(|| "Col_A".into());
        self.cel_for_column_mut(&col, frame)
    }

    /// Insert or replace a cel canvas for `(column, frame)` in `self.levels`.
    pub fn insert_cel_for_column(&mut self, column: &str, frame: u32, canvas: TlvCanvas) {
        let (level_id, frame_id) = scene::cel_ref_for_column(self, column, frame);
        let (w, h) = (canvas.width(), canvas.height());
        if let Some(lvl) = self.level_mut(&level_id) {
            lvl.insert_cel(frame_id, canvas);
        } else {
            let mut lvl = Level::new_cel(level_id, column.to_string(), w, h);
            lvl.insert_cel(frame_id, canvas);
            self.levels.push(lvl);
        }
    }

    /// True if the project holds at least one drawing in `self.levels` or legacy `self.canvases`.
    pub fn has_any_drawings(&self) -> bool {
        self.levels.iter().any(|lvl| !lvl.drawings.is_empty()) || !self.canvases.is_empty()
    }

    /// Count of drawings in the project (`self.levels` if populated, else legacy `self.canvases`).
    pub fn total_drawing_count(&self) -> usize {
        let level_count: usize = self.levels.iter().map(|lvl| lvl.drawings.len()).sum();
        if level_count > 0 {
            level_count
        } else {
            self.canvases.len()
        }
    }
}

/// Migrate a pre-level project's flat `canvases` map (`paint_<n>` and `<level_id>_<n>`)
/// into `Project::levels`.
///
/// No-op when `project.levels` is already populated or `project.canvases` is empty.
/// Leaves `project.canvases` intact so older callers continue working during the Plan 02 migration.
pub fn migrate_legacy_canvases_to_levels(project: &mut Project) {
    if !project.levels.is_empty() || project.canvases.is_empty() {
        return;
    }

    let char_col_name = scene::active_shot(project)
        .map(|s| s.character_column.clone())
        .unwrap_or_else(|| "Col_A".into());
    let char_level_id = project
        .xsheet
        .find_column(&char_col_name)
        .map(|c| c.level_id.clone())
        .filter(|id| !id.is_empty())
        .unwrap_or_else(|| "level_a".into());

    // 1. Collect legacy shared `paint_<n>` drawings into the active character column's level.
    let mut char_level = Level::new_cel(
        char_level_id.clone(),
        char_col_name.clone(),
        project.width,
        project.height,
    );
    let mut char_sized = false;
    for (key, canvas) in &project.canvases {
        if let Some(rest) = key.strip_prefix("paint_") {
            if let Ok(frame_id) = FrameId::parse(rest) {
                if !char_sized {
                    char_level.size = (canvas.width(), canvas.height());
                    char_sized = true;
                }
                char_level.insert_cel(frame_id, canvas.clone());
            }
        }
    }
    if !char_level.drawings.is_empty() {
        project.levels.push(char_level);
    }

    // 2. Collect any column-scoped `<level_id>_<n>` drawings (e.g. Meadow Kite's `girl_<n>`).
    let columns_snapshot: Vec<(String, String)> = project
        .xsheet
        .columns
        .iter()
        .filter(|c| !c.level_id.is_empty())
        .map(|c| (c.level_id.clone(), c.name.clone()))
        .collect();

    for (lvl_id, col_name) in columns_snapshot {
        let prefix = format!("{lvl_id}_");
        let mut drawings: Vec<(FrameId, TlvCanvas)> = Vec::new();
        for (key, canvas) in &project.canvases {
            if let Some(rest) = key.strip_prefix(&prefix) {
                if let Ok(frame_id) = FrameId::parse(rest) {
                    drawings.push((frame_id, canvas.clone()));
                }
            }
        }
        if drawings.is_empty() {
            continue;
        }
        if let Some(existing) = project.level_mut(&lvl_id) {
            for (frame_id, canvas) in drawings {
                existing.insert_cel(frame_id, canvas);
            }
        } else {
            let (w, h) = drawings
                .first()
                .map(|(_, c)| (c.width(), c.height()))
                .unwrap_or((project.width, project.height));
            let mut lvl = Level::new_cel(lvl_id, col_name, w, h);
            for (frame_id, canvas) in drawings {
                lvl.insert_cel(frame_id, canvas);
            }
            project.levels.push(lvl);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;
    use cel_tlv::TlvCanvas;

    #[test]
    fn frame_ids_with_suffix_sort_after_their_number() {
        let mut ids = vec![
            FrameId::new(13),
            FrameId::with_suffix(12, 'b'),
            FrameId::new(12),
            FrameId::with_suffix(12, 'a'),
            FrameId::new(1),
        ];
        ids.sort();
        assert_eq!(
            ids,
            vec![
                FrameId::new(1),
                FrameId::new(12),
                FrameId::with_suffix(12, 'a'),
                FrameId::with_suffix(12, 'b'),
                FrameId::new(13),
            ]
        );

        // Verify JSON serialization works as BTreeMap keys.
        let mut lvl = Level::new_cel("lvl_a", "A", 8, 8);
        lvl.insert_cel(FrameId::new(12), TlvCanvas::new(8, 8));
        lvl.insert_cel(FrameId::with_suffix(12, 'a'), TlvCanvas::new(8, 8));
        let encoded = serde_json::to_string(&lvl);
        assert!(
            encoded.is_ok(),
            "level with FrameId map keys must serialize"
        );
        let Ok(json_str) = encoded else { return };
        let decoded: Result<Level, _> = serde_json::from_str(&json_str);
        assert!(
            decoded.is_ok(),
            "level with FrameId map keys must deserialize"
        );
        let Ok(roundtrip) = decoded else { return };
        let keys: Vec<FrameId> = roundtrip.drawings.keys().copied().collect();
        assert_eq!(keys, vec![FrameId::new(12), FrameId::with_suffix(12, 'a')]);
    }

    #[test]
    fn two_levels_keep_separate_drawings_with_the_same_frame_number() -> Result<(), String> {
        let mut project = Project::new("TwoLevels", 16, 16, 24.0);
        let mut lvl_a = Level::new_cel("level_a", "Col_A", 16, 16);
        let mut c_a = TlvCanvas::new(16, 16);
        let _ = c_a.set_ink(2, 2, 1, 255);
        lvl_a.insert_cel(FrameId::new(1), c_a);

        let mut lvl_b = Level::new_cel("level_b", "Col_B", 16, 16);
        let mut c_b = TlvCanvas::new(16, 16);
        let _ = c_b.set_paint(5, 5, 2);
        lvl_b.insert_cel(FrameId::new(1), c_b);

        project.levels.push(lvl_a);
        project.levels.push(lvl_b);

        let Some(Drawing::Cel(got_a)) = project.drawing("level_a", FrameId::new(1)) else {
            return Err("expected Cel in level_a frame 1".into());
        };
        let Some(Drawing::Cel(got_b)) = project.drawing("level_b", FrameId::new(1)) else {
            return Err("expected Cel in level_b frame 1".into());
        };

        assert_eq!(got_a.get_pixel(2, 2).map(|p| p.ink_style()), Ok(1));
        assert_eq!(got_a.get_pixel(5, 5).map(|p| p.paint_style()), Ok(0));
        assert_eq!(got_b.get_pixel(5, 5).map(|p| p.paint_style()), Ok(2));
        assert_eq!(got_b.get_pixel(2, 2).map(|p| p.ink_style()), Ok(0));
        Ok(())
    }

    #[test]
    fn a_project_saved_before_levels_opens_with_one_level_holding_its_drawings(
    ) -> Result<(), String> {
        // Build a pre-Plan-02 project JSON (no `levels` field, file_format = 2).
        let mut legacy = Project::new("LegacyScene", 32, 24, 24.0);
        let mut c1 = TlvCanvas::new(32, 24);
        let _ = c1.set_ink(4, 4, 1, 255);
        let mut c2 = TlvCanvas::new(32, 24);
        let _ = c2.set_paint(10, 10, 2);
        legacy.canvases.insert("paint_1".into(), c1);
        legacy.canvases.insert("paint_2".into(), c2);
        legacy.file_format = 2;

        let mut val = serde_json::to_value(&legacy).map_err(|e| e.to_string())?;
        if let Some(obj) = val.as_object_mut() {
            obj.remove("levels");
        }
        let raw_json = serde_json::to_string(&val).map_err(|e| e.to_string())?;

        let mut opened: Project = serde_json::from_str(&raw_json).map_err(|e| e.to_string())?;
        assert!(
            opened.levels.is_empty(),
            "levels starts empty before migration"
        );
        scene::ensure_shot(&mut opened);

        assert_eq!(opened.levels.len(), 1);
        assert_eq!(opened.levels[0].id, "level_a");
        assert_eq!(opened.levels[0].name, "Col_A");
        assert_eq!(opened.levels[0].size, (32, 24));
        assert_eq!(opened.levels[0].drawings.len(), 2);
        assert_eq!(
            opened.levels[0]
                .cel(FrameId::new(1))
                .and_then(|c| c.get_pixel(4, 4).ok())
                .map(|p| p.ink_style()),
            Some(1)
        );
        assert_eq!(
            opened.levels[0]
                .cel(FrameId::new(2))
                .and_then(|c| c.get_pixel(10, 10).ok())
                .map(|p| p.paint_style()),
            Some(2)
        );
        assert_eq!(opened.file_format, CURRENT_FILE_FORMAT);
        Ok(())
    }

    #[test]
    fn legacy_columns_without_own_prefix_share_paint_canvas_and_stage_edits_active_shot_column() {
        // Plan 02 Step 1 pinning test: documents pre-migration behaviour of `cel_key*`.
        let mut project = Project::new("PinStep1", 16, 16, 24.0);
        project
            .canvases
            .insert("paint_3".into(), TlvCanvas::new(16, 16));
        project.xsheet.set_exposure("Col_A", 1, 3, false);
        project.xsheet.set_exposure("Col_B", 1, 3, false);

        // Without `<level_id>_<n>` canvases, both columns resolve to the same `paint_3` key.
        assert_eq!(scene::cel_key_for_column(&project, "Col_A", 1), "paint_3");
        assert_eq!(scene::cel_key_for_column(&project, "Col_B", 1), "paint_3");

        // Stage (`cel_key`) always resolves against `active_shot.character_column` (`Col_A`).
        assert_eq!(scene::cel_key(&project, 1), "paint_3");

        // Once Col_B has a `<level_id>_<n>` canvas, it is isolated from Col_A.
        project
            .canvases
            .insert("level_b_3".into(), TlvCanvas::new(16, 16));
        assert_eq!(scene::cel_key_for_column(&project, "Col_A", 1), "paint_3");
        assert_eq!(scene::cel_key_for_column(&project, "Col_B", 1), "level_b_3");
    }
}
