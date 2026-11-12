# CelCraft — Session Handover

**Date:** 2026-11-12
**Version:** 1.3.0
**Status:** engine and desktop UI are both real; a few file/edit actions are still unimplemented (and say so)

---

## 1. What is real

- **Engine crates** (`cel-tlv`, `cel-dsp`, `cel-audio`, `cel-render`, `cel-core`): real, unit-tested, zero unsafe, clippy clean. Ink/paint raster, autogap fill, Sauvola binarize, peg warp, normal maps, optical flow, LPC lip-sync, `.tlv`/`.tnz` parse/export, multiplane math.
- **CLI + MCP**: every subcommand runs engine code and returns data. `cel-mcp mcp` speaks JSON-RPC 2024-11-05 over stdio (25 tools).
- **`render-animation`**: writes real `frame_NNNN.png` and assembles `animation.mp4` / `animation.gif` with ffmpeg.
- **Desktop UI (`cel-ui`, since 1.3.0)**: menu actions dispatch real `Command`s; the Stage viewport renders engine frames; the timeline plays at the project fps; onion skin and zoom work.

## 2. What is still NOT real (do not claim otherwise)

- **Edit menu**: Undo / Redo / Cut / Copy / Paste / Select All are not implemented. They still only set a status string.
- **File menu**: Open Project, Save, Save As, Import TNZ / TLV have no file dialog or project file format. They require a path and are not implemented in the UI (the CLI can do TNZ/TLV via `--path` / `--hex`).
- **X-sheet grid cells** still edit the UI mirror; the engine is updated when you use the menu/hotkey exposure actions, not by clicking a cell.
- `render-frame` writes no pixels; it returns `metadata_only` (use `render-animation`).

## 3. Last concrete actions (2026-11-12)

- Committed the 1.2.0 work (renderer, honest render-frame, version single-source, docs, demo recipe, release artifacts).
- **1.3.0: wired the UI to the engine.**
  - New `CelApp::engine()` dispatches in-process via a lazy `Runtime`; menu actions report the command and result.
  - `refresh_stage()` renders the current frame through `cel_core::animation` into an egui texture; the old placeholder circle and fake onion ghosts are gone.
  - Timeline: play/pause, `|<` `<` `>` `>|`, frame slider, fps, timecode; playback advances the frame on `stable_dt` and calls `request_repaint`.
  - Real onion skin uses a second texture for the previous frame; zoom controls the stage image size.
  - Wired: Seed Preset ×3, New Project, Export TNZ, Zoom, all Commands-menu passes, Modify (autogap, flood fill, isolate), Insert (keyframe, inbetween, vector tape, audio, peg), X-sheet set/clear/hold.

## 4. Next step

- Implement a project file format (save/open) and undo/redo.
- Make X-sheet cell clicks dispatch `XSheetSetCell` / `XSheetClearCell` directly so the grid is the document.
- Optional: render the stage at the real project resolution with a GPU path instead of the fixed 560×315 CPU preview.

## 5. Deliberately not done

- No cloud/remote rendering; CelCraft stays 100% local.
- No external art assets. The fal.ai key is currently rejected (`bad_settings`); the $5 asset budget is untouched. The demo uses the deterministic in-engine composition only.
