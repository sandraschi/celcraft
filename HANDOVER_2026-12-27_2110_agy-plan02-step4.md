# Handover: 2026-12-27 21:10 - agy - Plan 02 Step 4 (Level & Column Commands, 88 MCP Tools)

**Clean-room status:** Clean session (`docs/CLEAN_ROOM.md`). No OpenToonz or Tahoma2D source code and no sealed commit (`b392e70`) were read.

## What was completed

1. **11 new level & column commands (`crates/cel-core/src/dispatch.rs`):**
   - `LevelNew`, `LevelList`, `LevelRename`, `LevelDelete`, `LevelDuplicate`, `DrawingNew` (supports `12a` suffixes; `NewDrawing` kept as alias), `ColumnAdd`, `ColumnRemove` (keeps level in `Project::levels`), `ColumnMove`, `ColumnSet` (`visible`, `locked`, `opacity`), `ExposeLevel` (fills ones/twos/threes with holds).
2. **Optional `column` targeting on all 7 drawing commands:**
   - Added `#[serde(default)] column: Option<String>` to `DrawStroke`, `PaintFill` (+ `scene::paint_fill_for_column`), `EraseStroke`, `SampleCel`, `TransformCel`, `DrawBezierInk`, and `AutoCelShadow`, with `Column::locked` write protection.
3. **CLI + MCP + 6 docs synced (`crates/cel-mcp/src/main.rs`, `crates/cel-mcp/src/mcp.rs`):**
   - Added all 11 CLI subcommands and 11 MCP tools (`cel_level_*`, `cel_drawing_new`, `cel_column_*`, `cel_expose_level`), bringing the MCP surface from 77 to **88 tools**.
   - Synced tool count in `README.md`, `HELP.md`, `docs/README.md`, `docs/ARCHITECTURE.md`, `docs/PRD.md`, and `mcpb/manifest.json`.
4. **CI gate fix (`deny.toml`):**
   - Added documented allowlist entry for `RUSTSEC-2026-0724` (`zbus 5.19.0` Linux-only transitive dep via `accesskit_unix`/`ashpd` pinned to `^5.x`).

## Verification (measured 2026-12-27)

- `cargo test -p cel-core`: 3 new dispatch tests (`expose_level_fills_cells_on_ones_twos_and_threes`, `drawing_into_one_column_leaves_the_other_untouched`, `removing_a_column_keeps_its_level_in_the_cast`) passed; full workspace test suite: **163 passed, 0 failed, 8 ignored** across 19 test targets.
- `cargo test -p cel-mcp`: **3 passed, 0 failed** (including `documented_tool_counts_match_the_server` at 88 tools).
- `cargo test -p cel-core --test naming`: **1 passed, 0 failed**.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo deny check`: `advisories ok, bans ok, licenses ok, sources ok`.

## What was deliberately NOT done

- Plan 02 Step 5 (generalized multi-column stack compositing with DPI-centred cel placement in `compose_delivery_rgba`).
- Plan 02 Steps 6-7 (workstation column header row, Level Strip panel, and right-sidebar Layer panel).

## Next steps

- **Plan 02 Step 5:** Update `compose_delivery_rgba` in `crates/cel-core/src/scene.rs` to composite every visible X-sheet column in stack order with DPI-centred placement for cels smaller than the camera, with required tests (`columns_composite_in_stack_order`, `a_hidden_column_is_not_rendered`, `a_cel_smaller_than_the_camera_is_centred_by_dpi`).
- **Plan 02 Steps 6-8:** Workstation column header + Level Strip + Layer panel + migrate `demos.rs` to `Project::levels`.
