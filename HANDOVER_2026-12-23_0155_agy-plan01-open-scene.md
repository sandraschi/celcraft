# Handover 2026-12-23 01:55 - Agy - Plan 01 Step 5 (`OpenScene` end-to-end `.tnz` loader + CLI/MCP)

Continues `HANDOVER_2026-12-21_1203_agy-plan01-toonz-tlv.md`.

**Clean-room status:** Clean session (never read OpenToonz/Tahoma2D source code or sealed commit `b392e70`).

## State

- `master` holds everything; `v2.6.0` is the latest published release.
- Local gate `cargo xtask ci` green (all 7 steps: fmt, clippy, test, assets, layers, wasm, deny).
- `cargo test -p cel-core --test oracle -- --ignored`: **4 passed, 0 failed** (`reference_frames_exist_for_every_sample_scene`, `real_sample_tnz_and_tpl_parse_cleanly`, `every_sample_tlv_decodes_all_frames_cleanly`, `open_scene_loads_real_dwanko_run_and_renders_frames`).
- MCP surface is now **77 tools** (updated across all 6 documented files checked by `documented_tool_counts_match_the_server`).

## Done in this session

1. **Plan 01 Step 5 (`crates/cel-core/src/open_scene.rs`):**
   - Implemented `open_scene(path: &Path) -> Result<(Project, OpenSceneReport), String>` opening real `.tnz` scenes on disk, resolving `$scenefolder`/`+drawings`/`+inputs`/`+extras` level paths, decoding `TLV14B1a` (and legacy `TLV\x01`) `.tlv` levels + sibling `.tpl` palettes, importing full-colour image plates (`.tif`, `.png`, `.jpg`, `.bmp`, `.webp`) into depth-sorted `SceneLayer`s, and skipping `.pli` vector levels with warnings.
   - Added unit test `open_scene_loads_synthetic_tnz_tlv_tpl_and_skips_pli_with_warning`.
2. **Command / CLI / MCP wiring (`dispatch.rs`, `cel-mcp/src/main.rs`, `cel-mcp/src/mcp.rs`):**
   - Added `Command::OpenScene { path }`, `cel-mcp open-scene --path <scene.tnz> --json`, and `cel_open_scene` MCP tool (77 tools total).
3. **Real-sample oracle verification (`crates/cel-core/tests/oracle.rs`):**
   - Added `open_scene_loads_real_dwanko_run_and_renders_frames` (`#[ignore]`), verified opening real `dwanko_run.tnz` (1920x1080 @ 24 fps, 1 `.tlv` level / 6 drawings, 1 `.tpl` palette, 7 `BG/*.tif` plates, 2 `.pli` warnings) and compositing frame 1 via `compose_delivery_rgba`.

## Next

- **Plan 01 Steps 6-8:** Compare `open_scene` rendered frames against `demo-output/oracle/ref/` frames via `cargo xtask oracle --diff`, align camera/savebox placement for pixel-level parity, and verify Tahoma2D opens scenes/levels written by CelCraft (`write_level` + `write_tpl` + `export_tnz_v2`).
