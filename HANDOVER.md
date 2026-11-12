# CelCraft — Session Handover

**Date:** 2026-11-12
**Version:** 1.2.0
**Status:** engine real; desktop UI is a prototype shell (see README "Status")

---

## 1. What is actually real

- **Engine crates** (`cel-tlv`, `cel-dsp`, `cel-audio`, `cel-render`, `cel-core`): real, unit-tested, zero unsafe, clippy clean. Ink/paint raster, autogap fill, Sauvola binarize, peg warp, normal maps, optical flow, LPC lip-sync, `.tlv`/`.tnz` parse/export, multiplane math.
- **CLI + MCP**: every subcommand runs engine code and returns data. `cel-mcp mcp` speaks JSON-RPC 2024-11-05 over stdio.
- **`render-animation`** (new in 1.2.0): renders genuine pixels. Writes `frame_NNNN.png` and assembles `animation.mp4` + `animation.gif` with ffmpeg.

## 2. What is NOT real (do not claim otherwise)

- **`cel-ui` menus are theatre.** Every item in all 8 menus only sets `status_text`. None call `dispatch`. The only `dispatch` calls in the UI are in `CelApp::smoke()` (the `--smoke` headless check).
- **No timeline, no playback, no render loop.** There is no `request_repaint`, no clock, no playhead. "Playback FPS" is a static label. The X-sheet grid edits a UI-local `HashMap`, not `cel_core::XSheet`.
- **The Stage viewport is a placeholder circle**, not the document.
- **`render-frame` writes no pixels.** It returns `"export": "metadata_only"` and says so.

## 3. Last concrete actions (2026-11-12)

- Bumped workspace to **1.2.0**. Version now comes from `env!("CARGO_PKG_VERSION")` in Status, MCP `serverInfo`, and the UI status line — no more drift (MCP previously advertised `0.3.0`).
- Added `crates/cel-core/src/animation.rs` + `Command::RenderAnimation` + CLI `render-animation` + MCP tool `cel_render_animation`.
- Added `just demo` and `just demo-open`.
- Made `RenderFrame` honest: `export: "metadata_only"` with a note pointing at `render-animation`.
- Fixed a pre-existing test race: tests share process-global `ACTIVE_PROJECT`/`ACTIVE_CANVAS`, so `cargo test` now runs `-- --test-threads=1` (a shared lock hangs across per-test tokio runtimes — documented in the justfile).
- Deleted stale `docs/*.bak` files; documented `demo-output/` in `.gitignore`.

## 4. Next step (the actual work)

Wire the UI to the engine. Until then it remains a shell:

1. Menu items call `dispatch(Command::…)` instead of setting a string.
2. Viewport renders the current frame: `render_frame` -> RGBA -> `egui` texture.
3. Add a real timeline: play/pause, frame stepping, `ctx.request_repaint()` driven by fps.
4. X-sheet edits call `Command::XSheetSetCell` so the document is the source of truth.

## 5. Deliberately not done

- No cloud/remote rendering; CelCraft stays 100% local.
- No external art assets. The fal.ai key is currently rejected (`bad_settings`); the $5 asset budget is untouched. The demo therefore uses the deterministic in-engine composition only.
