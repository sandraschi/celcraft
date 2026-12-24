# Handover: 2026-12-24 20:00 - agy - Plan 02 Steps 1-2 (Level Model and Migration)

**Clean-room status:** Clean session (`docs/CLEAN_ROOM.md`). No OpenToonz or Tahoma2D source code and no sealed commit (`b392e70`) were read.

## What was completed

1. **Plan 02 Step 1 (pinned pre-migration behaviour):**
   - Added `legacy_columns_without_own_prefix_share_paint_canvas_and_stage_edits_active_shot_column` in `crates/cel-core/src/level.rs` and recorded findings in `docs/plans/02-levels-columns-layers.md`.
2. **Plan 02 Step 2 (`crates/cel-core/src/level.rs` + `Project` / `Column` schema + migration):**
   - Added `crates/cel-core/src/level.rs` with `FrameId` (`number: u32`, `suffix: Option<char>`, custom string-keyed serde for `BTreeMap<FrameId, Drawing>`, `Ord` sorting `12 < 12a < 12b < 13`), `Level`, `LevelKind`, `ColumnKind`, `PaletteRef`, `Drawing`, and `Project::level*` / `Project::drawing*` lookup methods.
   - Extended `Column` in `crates/cel-core/src/xsheet.rs` with `kind`, `visible`, `locked`, `opacity`, `color_filter`, and `parent` (all `#[serde(default)]`).
   - Added `Project::levels` (`#[serde(default)]`) in `crates/cel-core/src/project.rs`, bumped `CURRENT_FILE_FORMAT` to `3`, and wired `migrate_legacy_canvases_to_levels` into `scene::ensure_shot` (invoked on `OpenProject`, `SaveProject`, and `LoadProjectJson`).
   - Kept `Project::canvases` intact so existing callers and v2.7.0 files remain compatible while Step 3 migrates call sites one file at a time.

## Verification (measured 2026-12-24)

- `cargo test -p cel-core level::tests`: **4 passed, 0 failed** (`frame_ids_with_suffix_sort_after_their_number`, `two_levels_keep_separate_drawings_with_the_same_frame_number`, `a_project_saved_before_levels_opens_with_one_level_holding_its_drawings`, `legacy_columns_without_own_prefix_share_paint_canvas_and_stage_edits_active_shot_column`).
- `cargo test -p cel-core a_column_with_its_own_level_shows_its_own_drawings`: **1 passed, 0 failed**.
- `cargo xtask ci`: **all 7 steps passed** (`fmt`, `clippy`, `test`, `assets`, `layers`, `wasm`, `deny`) - **160 passed, 0 failed, 8 ignored** across 19 workspace test targets.

## What was deliberately NOT done

- Step 3 (`cel_key*` -> `(LevelId, FrameId)` call-site migration across `scene.rs`, `dispatch.rs`, `demos.rs`, `tween.rs`) — intentionally deferred to per-file commits after this schema checkpoint.
- Step 4 (new `Level*` / `Column*` / `ExposeLevel` commands + CLI + MCP tools).

## Next steps

- **Plan 02 Step 3:** Migrate `scene.rs`, `dispatch.rs`, `demos.rs`, and `tween.rs` from flat `canvases` string keys to `project.drawing(level_id, frame_id)` one file per commit with `cargo xtask ci` green each time.
- **Plan 02 Step 4:** Add `LevelNew`, `LevelList`, `LevelRename`, `LevelDelete`, `LevelDuplicate`, `DrawingNew`, `ColumnAdd`, `ColumnRemove`, `ColumnMove`, `ColumnSet`, `ExposeLevel` commands + CLI + MCP tools + doc tool-count sync.
