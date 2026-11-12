# CelCraft - Session Handover

**Date:** 2026-11-12
**Version:** 1.4.0
**Status:** Tier 6 complete (persistence + paint). Engine, CLI, MCP and desktop UI are all real; one documented limitation remains around reopening the preview overlay.

---

## 1. What is real

- **Engine crates** (`cel-tlv`, `cel-dsp`, `cel-audio`, `cel-render`, `cel-core`): real, unit-tested, zero unsafe, clippy clean.
- **CLI + MCP**: every subcommand/tool runs engine code. MCP has 29 tools (incl. `cel_save_project`, `cel_open_project`, `cel_draw_stroke`, `cel_project_json`, `cel_render_animation`).
- **Persistence**: `.celcraft` JSON round-trips palette, X-sheet and paint layers (`SaveProject` / `OpenProject`, tested).
- **Painting**: `DrawStroke` writes ink into `paint_<frame>` at project resolution; the UI Pen previews and dispatches each segment.
- **Desktop UI**: menus dispatch real commands; Stage renders engine frames; timeline plays at project fps; undo/redo (project + preview, 20 deep); Save/Open; Render Animation writes PNG + MP4/GIF; X-sheet clicks write the engine.
- **`render-animation`**: writes real PNG frames and assembles MP4/GIF via ffmpeg.

## 2. What is still NOT real

- **Open Project does not rebuild the on-screen preview paint overlay.** Engine state (including strokes) is restored and persists on the next save, but the 560x315 preview canvas is cleared on open.
- **No file picker.** Save/Open use the fixed path `demo-output/project.celcraft`.
- **No layer system.** Painting writes one ink layer per frame at project resolution; there is no separate paint (colour) channel authored from the UI yet.
- **`render-frame`** writes no pixels (`metadata_only`); use `render-animation`.
- **Planned for full parity (Tier 7/8), not yet built:** CPAL playback + waveform cache, BLAKE3 CAS, ProRes 4444 streaming and an EXR write command (Tier 7); wgpu compute DAG, `egui_kittest` snapshots, panel docking, native file dialog, layer system + paint channel (Tier 8). These are required scope, not dropped. See `docs/TIERED_PLAN.md` and PRD section 6.

## 3. Last concrete actions (2026-11-12)

- Tier 6 (v1.4.0): added `ProjectJson`, `LoadProjectJson`, `SaveProject`, `OpenProject`, `DrawStroke` to the core command bus with tests; CLI and MCP surfaces for all of them.
- UI: Pen painting with live preview and engine dispatch; undo/redo snapshots; Save/Open; Render Animation; X-sheet cell writes.
- Fixed a README mojibake (middle dot) and version drift; README now states 1.4.0.
- **Docs sync (2026-11-12):** README, PRD, ARCHITECTURE, docs/README and the MCD mirror updated to 1.4.0/Tier 6. PRD gained section 3.9 (Tier 6 FRs) and section 6 (implementation-status matrix). Corrected overclaims: CPAL, BLAKE3, wgpu compute, ProRes streaming and kittest are explicitly marked not implemented. `docs/HANDOVER.md` is now a pointer to this file to stop drift.

## 4. Next step

- Rebuild the preview paint layer from a loaded project (read `paint_<frame>` through a lightweight canvas accessor instead of JSON).
- Add a real file dialog (e.g. `rfd`) so Save/Open stop using a fixed path.
- Split ink and paint channels in the UI: Bucket fills the paint channel, Pen writes ink.
- Multi-layer compositing per frame.

## 5. Deliberately not done

- No cloud/remote rendering; CelCraft stays 100% local.
- No external art assets. The fal.ai key is currently rejected (`bad_settings`); the $5 asset budget is untouched.
