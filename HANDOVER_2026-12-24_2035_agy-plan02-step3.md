# Handover: 2026-12-24 20:35 - agy - Plan 02 Step 3 (Core Engine Level Migration)

**Clean-room status:** Clean session (`docs/CLEAN_ROOM.md`). No OpenToonz or Tahoma2D source code and no sealed commit (`b392e70`) were read.

## What was completed

- **Level-first lookup & mutation API (`crates/cel-core/src/level.rs`, `crates/cel-core/src/scene.rs`):**
  - Added `scene::cel_ref_for_column` and `scene::cel_ref` returning `(LevelId, FrameId)`.
  - Added `Project::cel_for_column`, `Project::cel`, `Project::cel_for_column_mut`, `Project::cel_mut`, `Project::insert_cel_for_column`, `Project::has_any_drawings`, and `Project::total_drawing_count` (reading/writing `Project::levels` first, falling back to legacy `Project::canvases` for unmigrated fixtures/demos).
  - Updated `scene::cel_key_for_column` to check `Project::levels` before falling back to `paint_{frame}`.
- **Core engine modules migrated to `Project::levels`:**
  - `crates/cel-core/src/scene.rs`: `paint_fill`, `trace_contour`, `stage_preview`, `delivery_source`, `is_blank`, `compose_delivery_rgba`.
  - `crates/cel-core/src/dispatch.rs`: `DrawStroke`, `DrawSoftStroke`, `DrawBezierInk`, `EraseStroke`, `SampleCel`, `TransformCel`, `AutoCelShadow`, `NewDrawing`, `ImportScan`, `ImportTlvFile`, `ExportTlv`, `CasIndex`, `ProjectInfo`, `LoadProjectJson`, `SaveProject`, `OpenProject`.
  - `crates/cel-core/src/tween.rs`: `generate_inbetweens`, `export_sprite_sheet`, and `inbetweens_and_gpl_palette_roundtrip`.
  - `crates/cel-core/src/storyboard.rs`: `onion_skin_rgba`.
  - `crates/cel-core/src/open_scene.rs`: `open_scene` now populates `Project::levels` directly with real `TLV14B1a` dimensions, DPI, `source_path`, and `FrameId { number, suffix }`.

## Verification (measured 2026-12-24)

- `cargo test -p cel-core --test oracle open_scene_loads_real_dwanko_run_and_renders_frames -- --ignored`: **1 passed, 0 failed** (real `dwanko_run.tnz` loaded into `Project::levels` and composited).
- `cargo xtask ci`: **all 7 steps passed** (`fmt`, `clippy`, `test`, `assets`, `layers`, `wasm`, `deny`) - **160 passed, 0 failed, 8 ignored** across 19 workspace test targets.

## What was deliberately NOT done

- `demos.rs` and `layered_ingest.rs` still write to `Project::canvases` (seamlessly read via fallback; scheduled for Step 8).
- Plan 02 Step 4 new commands (`LevelNew`, `LevelList`, `LevelRename`, `LevelDelete`, `LevelDuplicate`, `DrawingNew`, `ColumnAdd`, `ColumnRemove`, `ColumnMove`, `ColumnSet`, `ExposeLevel`) + CLI + MCP tools + doc count sync.

## Next steps

- **Plan 02 Step 4:** Add the level & column command surface (`Level*`, `Column*`, `DrawingNew`, `ExposeLevel`, optional `column` on drawing commands) in `cel-core::dispatch`, `cel-mcp`, and synced docs, with the required dispatch tests (`expose_level_fills_cells_on_ones_twos_and_threes`, `drawing_into_one_column_leaves_the_other_untouched`, `removing_a_column_keeps_its_level_in_the_cast`).
- **Plan 02 Step 5:** Generalize `compose_delivery_rgba` to composite visible columns in stack order with DPI-centred cel placement (`columns_composite_in_stack_order`, `a_hidden_column_is_not_rendered`, `a_cel_smaller_than_the_camera_is_centred_by_dpi`).
