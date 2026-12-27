# Plan 02: levels, columns and a layer panel

**Goal:** a scene holds several independent levels, each exposed in its own column, each editable on the stage. This is the data-model change everything after it needs.

**Manual chapters:** "Working in Xsheet/Timeline" (Exposing Levels, Editing Level Settings, Working with Columns/Layers), "Using the Scene Cast". **Depends on:** plan 01's level reader for real data (steps 1 to 4 can start without it). **Size:** 3 sessions.

## Current state (checked 2026-12-01)

- `Project.canvases: HashMap<String, TlvCanvas>` keyed `paint_<n>`. `scene::cel_key(project, frame)` and `scene::cel_key_for_column(project, column, frame)` turn an exposure into a key. **Step 1 must establish** whether two columns exposing drawing 3 share one canvas (suspected: yes, the key has no level in it).
- `XSheet.columns: Vec<Column { name, level_id, cells }>` exists and `Column.level_id` is a string nobody resolves to a level object.
- `Project.layers: Vec<SceneLayer>` (plate or cel column) is separate from `XSheet.columns`; a column is only composited if a layer points at it, otherwise the "active shot's character column" path is used (`scene::delivery_source` tells which).
- The workstation edits one column: `app.rs` has `columns`, `selected_column`, `exposures: HashMap<(frame, col_idx), (level_frame, is_hold)>`, and the stage paints into the cel for the current frame of the shot's character column.
- All canvases are project-sized.
- **Stopgap since 2026-12-03** (step 1's question is answered): two columns exposing drawing 3 did share one canvas. Now `scene::cel_key_for_column` gives a column its own drawings when its `level_id` has canvases keyed `<level_id>_<n>`; otherwise it reads the shared `paint_<n>` as before. The Meadow Kite girl uses this (`girl_<n>` in column `Girl`). Step 2 replaces it with real levels; keep its test `a_column_with_its_own_level_shows_its_own_drawings` passing through the migration.

## Target model

```
Project
  levels: Vec<Level>                 // the scene cast
  xsheet.columns: Vec<Column>        // order = stacking order unless depth says otherwise
Level { id, name, kind: LevelKind, size: (u32,u32), dpi, palette: PaletteRef,
        drawings: BTreeMap<FrameId, Drawing>, source_path: Option<String> }
LevelKind = ToonzRaster | FullColor | Sound | (Vector, Mesh: placeholders)
Drawing   = Cel(TlvCanvas) | Image(rgba) 
FrameId   = { number: u32, suffix: Option<char> }
Column { name, kind: ColumnKind, level_id, cells, visible, locked, opacity, color_filter, parent: StageObjectId }
```

`SceneLayer` stays as the compositor's view but is derived from columns (depth, opacity, blend live on the column's stage object, plan 06). Keep reading old `.celcraft` files: migrate `canvases["paint_n"]` into one level named after the shot's character column.

## Steps

1. **Pin current behaviour with tests** before changing it: two columns, same drawing number, do they share pixels? Which column does the stage edit? Record answers at the end of this file.
2. **`cel-core/src/level.rs`:** the types above, `Project.levels`, serde with `#[serde(default)]`, bump `file_format`, migration on load, save keeps writing a form the previous release opens if that is cheap (else note the break in the changelog).
3. **Replace key strings.** `scene::cel_key*` return `(LevelId, FrameId)`; every `canvases.get(&key)` goes through `project.drawing(level, frame)`. There are many call sites in `dispatch.rs`, `scene.rs`, `demos.rs`, `tween.rs`; do it mechanically, one file per commit, gate green each time.
4. **Commands:** `LevelNew { name, kind, width, height }`, `LevelList`, `LevelRename`, `LevelDelete`, `LevelDuplicate`, `DrawingNew { level, frame }` (existing `NewDrawing` becomes an alias), `ColumnAdd`, `ColumnRemove`, `ColumnMove { from, to }`, `ColumnSet { visible, locked, opacity }`, `ExposeLevel { level, column, start_frame, step }`. All drawing commands (`DrawStroke`, `PaintFill`, `EraseStroke`, `SampleCel`, `TransformCel`, `DrawBezierInk`, `AutoCelShadow`) gain an optional `column`; default is the current one so old calls keep working.
5. **Compositor:** `compose_delivery_rgba` draws every visible column in order, cel drawings positioned by level size and DPI inside the camera. Remove the special "character column" path once demos and tests pass through the general one.
6. **Workstation:** a column header row with eye, lock and name; click selects the column the stage edits; Insert menu gains New Level and New Column; the stage shows other columns dimmed (use the existing onion compositing path). A **Level Strip** panel (the target's name) listing the current level's drawings as thumbnails.
7. **Layer panel:** the right sidebar lists columns top to bottom with drag reorder, opacity slider, blend mode. It replaces the "Add Plate Layer..." button's hidden state.
8. **Demos** build through the new model (`demos.rs`), with their tests unchanged in meaning.
9. **Docs:** architecture, HELP, gaps, changelog, handover.

## Tests to write first

- `level.rs`: `a_project_saved_before_levels_opens_with_one_level_holding_its_drawings`, `two_levels_keep_separate_drawings_with_the_same_frame_number`, `frame_ids_with_suffix_sort_after_their_number`.
- `dispatch`: `expose_level_fills_cells_on_ones_twos_and_threes`, `drawing_into_one_column_leaves_the_other_untouched`, `removing_a_column_keeps_its_level_in_the_cast`.
- `scene`: `columns_composite_in_stack_order`, `a_hidden_column_is_not_rendered`, `a_cel_smaller_than_the_camera_is_centred_by_dpi`.
- `cel-ui`: `selecting_a_column_changes_which_cel_the_pen_edits`, `the_grid_shows_every_column_of_the_project`.

## Acceptance

A project with three cel levels and a plate: each column edits independently in the window, renders in order, survives save and reopen, and the three demos still render the same frames as before (compare against frames rendered before starting; keep them under `demo-output/before-plan-02/`).

## Traps

- `dispatch.rs` holds a global `ACTIVE_PROJECT`; tests take a lock. New tests must too.
- `app.rs` keeps its own copy of exposures and palette; anything added to the engine needs `sync_from_engine` to mirror it or the grid goes stale (this bug has happened once).
- Undo snapshots the whole project; more levels make it heavier. Do not fix here (plan 04 step 9), but do not make it worse than linear.

## Findings

- **Step 1 (pinned 2026-12-24 in `crates/cel-core/src/level.rs` `legacy_columns_without_own_prefix_share_paint_canvas_and_stage_edits_active_shot_column`):**
  - Two columns exposing the same drawing number share `paint_<n>` whenever neither column has `<level_id>_<n>` canvases in `Project::canvases`. Once a column has any `<level_id>_<n>` key, `scene::cel_key_for_column` isolates it to `<level_id>_<level_frame>`.
  - The stage (`scene::cel_key`) always edits `active_shot(project).character_column` (default `"Col_A"`).
- **Step 2 (2026-12-24):** Added `crates/cel-core/src/level.rs` (`FrameId`, `LevelId`, `StageObjectId`, `LevelKind`, `ColumnKind`, `PaletteRef`, `Drawing`, `Level`, `migrate_legacy_canvases_to_levels`), added `Project::levels` and typed `Column` fields (`kind`, `visible`, `locked`, `opacity`, `color_filter`, `parent`) with serde defaults, bumped `CURRENT_FILE_FORMAT` to `3`, and kept `Project::canvases` intact so v2.7.0 projects remain readable and writable during Step 3.
- **Step 3 (2026-12-24):** Added `scene::cel_ref_for_column` / `scene::cel_ref` and level-first `Project::cel*` / `insert_cel_for_column` / `has_any_drawings` / `total_drawing_count` helpers (with legacy `canvases` fallback). Migrated `scene.rs`, `dispatch.rs`, `tween.rs`, `storyboard.rs`, and `open_scene.rs` to read and write `Project::levels` directly (`demos.rs` and `layered_ingest.rs` still use `canvases` via the fallback and will move in Step 8).
- **Step 4 (2026-12-27):** Added 11 commands (`LevelNew`/`List`/`Rename`/`Delete`/`Duplicate`, `DrawingNew`, `ColumnAdd`/`Remove`/`Move`/`Set`, `ExposeLevel`) across `cel-core::dispatch`, `cel-mcp` CLI, and MCP (77 -> 88 tools, all 6 docs synced), plus optional `column` targeting (with locked-column guard) on all 7 drawing commands and the 3 required dispatch tests.
