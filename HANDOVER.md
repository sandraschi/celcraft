# CelCraft - Session Handover

**Date:** 2026-11-27
**Version:** 2.3.1 (Canonical Craft Fleet UI parity: 9 trade-dress skins including Baroque Velvet & Gold, 7 procedural backdrops including Baroque Gold Damask & Robot Circuit, canonical View menu sidebar/tab-bar/skin/backdrop controls)
**Status:** Shipped v1.8.0 through v2.3.1. `cel-ui` now matches the canonical Craft Fleet workstation standard (`sleepcraft`/`devcraft`/`djcraft`) with 9 trade-dress skins, 7 procedural backdrops, `View` menu toggles for Left Sidebar, Right Sidebar (Chat/Meta), and Tab Bar (`Ctrl+B`), plus horizontal workspace tabs (`Workstation`, `Kanban`, `Asset Depot`, `Demos`, `LLM`, `Settings`, `Help`), persisted Kanban & Asset Depot CRUD, 5 one-click playable Shinkai/Ghibli/Cyberpunk/OVA demos, and a tabbed plain-English User Guide. Parallel `cargo test --workspace` passes (84 passed, 0 failed, 2 ignored; 86 total). MCP surface is 73 tools.

---

## 1. What is real

- **Engine crates** (`cel-tlv`, `cel-dsp`, `cel-audio`, `cel-render`, `cel-core`, `cel-cutout`): real, unit-tested, zero unsafe, clippy clean. `cel-ink` is the Win32 pressure shim.
- **CLI + MCP**: every command runs engine code. MCP has **42 tools** at v1.6.0 (`cel_paint_fill`, `cel_import_plate`, `cel_stage_preview`, `cel_cutout_character`, `cel_trace_contour`).
- **Character cutout.** `CutoutCharacter` stores the still as the plate and a mask beside it. Default runner `foreground-v1` (corner color). `--runner isnet` runs SkyTNT `isnetis.onnx` with `tract` and records `isnet-onnx`. `--runner toonout` runs `birefnet-toonout-fp16.onnx` with ONNX Runtime and records `toonout-onnx`. DirectML is tried first. The command JSON reports `cutout_device` (`directml` or `cpu`). Weights stay in `%LOCALAPPDATA%\CelCraft\models\` (or `CELCRAFT_ISNET_ONNX` / `CELCRAFT_TOONOUT_ONNX`), not in git. The stage fades the field and keeps the figure. `TraceContour` writes 1-pixel ink. A red blob on a blue field is the foreground regression. One character still kept the figures under ISNet and dropped the painted background. The same collage under ToonOut, on DirectML, kept most of the painted plate (279946 of 357120 pixels on a 640x558 plate) and left the letterbox out. A warm debug run took about 20 seconds.
- **Persistence**: `.celcraft` JSON save/open, ink strokes, undo/redo.
- **Audio (Tier 7)**: dependency-free WAV reader, synthetic demo WAV writer, CPAL playback on a worker thread, waveform peak/RMS cache, LPC lip-sync from a real WAV into an X-sheet column.
- **Master delivery (Tier 7)**: `export-exr` writes OpenEXR 16F; `export-pro-res` streams yuva444p10le into FFmpeg (verified: 120-frame 5 s ProRes master, valid moov); `cas-index` BLAKE3-hashes canvases and reports duplicates.
- **GPU over-blend (start of 8.6).** `composite_over` runs a wgpu compute shader with the same integer formula as the CPU path. Delivery uses it. `render-animation` JSON includes `composite_device` and `composite_detail`. This machine reported `gpu` / `NVIDIA GeForce RTX 4090 / Dx12`. No adapter returns the CPU buffer. The compute backend compiled here is dx12.
- **Multiplane parallax.** Nearest-neighbour resample in fixed point (Q=64). The GPU buffer matches the CPU buffer. A foreground layer pans farther than a background layer. `ConfigureMultiplaneCamera` runs a 32-pixel probe and reports `parallax_device` and `parallax_matches_cpu`. Bokeh blur stays the CPU box filter. Delivery frames are not parallaxed.
- **Desktop UI**: File, Edit, and the drawing tools that are real do dispatch. That includes TNZ/TLV import, Cut/Copy/Paste/Select All, the command palette, `Ctrl+N/S/O/E/0` and `Ctrl+X/C/V/A`, Seed Preset (Ghibli, Neo-Tokyo, OVA Mecha Cockpit), Stage playback, Pen, Bucket, save/open, Render Animation, the waveform strip, Generate/Play/Stop audio, preview EXR/ProRes, Index Project, and the Help dialogs. `K` / `H` / `+` / `-` / `Delete` write the X-sheet. Tape, Picker, and Eraser only change the label, except Insert > Vector Tape, which drops one canned guide. Several Insert and Commands items run a fixed call instead of a file dialog. The Window menu sets status text and does not hide panels. `Ctrl+E` renders PNG/MP4. The shortcuts sheet still calls that key an EXR/ProRes export.
- **Pen.** A curve is a chain of discs on the 560x315 stage. Toolbox radius defaults to 3. A pen scales that radius. A mouse keeps it. Pen and Eraser lag at follow 0.42 and catch up on release. Tape stays direct at tone 255. Strokes write the cel `Col_A` exposes at the playhead.
- **Assets**: three fal.ai anime plates (`assets/reference/`: Ghibli meadow, Neo-Tokyo alley, OVA cockpit) plus deterministic TNZ/TLV fixtures (`assets/fixtures/`).
- **First short**: `demo-output/short/` - 120 PNG frames, `short_with_dialogue.mp4` (h264 + AAC mux, 5 s), `lipsync.json` (120 exposures), `master.mov` (ProRes), `master_0060.exr`.

## 2. What is still NOT real (Tier 8.6-8.9)

- **Rest of the wgpu evaluator DAG.** Over-blend and parallax resample match the CPU on Dx12. Bokeh, normal maps, and the other graph nodes stay on the CPU. A machine with no Dx12 adapter uses the CPU path for both shaders.
- **`egui_kittest` golden snapshots.** Only `--smoke` exists.
- **Window panel docking/show-hide.** Window menu items report intent.
- **Audio scrub/seek.** Playback is still fire-and-forget.
- **Multi-shot editor.** The project stores one `Shot 01`. There is no UI to add shots.
- **Insert > Vector Tape** still adds one canned guide on the demo barrier, separate from the stage Tape tool. `F7`, `F5`, and `T` are menu titles, not keys. Peg-hole detection is not in the scan import. The Window menu still does not hide panels.
- **Pen width, tilt, barrel buttons, and hover.** Pressure changes coverage only. Win32 reports at most 1024 levels. A capacitive panel has no pressure to report.
- **SAM (Tier 8.12).** Not linked. ToonOut is in, and on the collage still it kept the painted plate rather than the three figures alone. `foreground-v1` still fails on a crowd, a busy background, and a figure that touches every corner. ISNet is CPU-only and slow in a debug build. A still with no character can return an empty figure.

Also known: audio playback is fire-and-forget (no seek/scrub); CLI needs `play-audio --wait` to stay alive. UI ProRes/EXR export uses preview resolution (640x360). `render-animation` MP4s are silent; dialogue is muxed afterwards with FFmpeg.

## 3. Last concrete actions (2026-11-13)

- **1.6.0: ToonOut, 2026-11-14.** `test_toonout_sample_when_present` (ignored unless the ONNX and the still are on disk) passed. `cutout_device` was `directml`. Figure pixels were 279946 on a 640x558 plate. The mask was not a tight three-figure cut. Clippy `-D warnings` was clean on `cel-cutout`, `cel-core`, `cel-mcp`, and `cel-ui`. Default lib tests stayed green (the ToonOut and ISNet sample tests stay ignored). Smoke was re-run after this slice.
- **1.6.0: Tier 8.6 parallax, 2026-11-14.** `gpu_parallax_matches_the_cpu_and_foreground_shifts_more` matched on NVIDIA GeForce RTX 4090 / Dx12, and the foreground pan was larger than the background pan. `test_dispatch_tier5_tnz_and_multiplane` saw `parallax_matches_cpu`. Bokeh was left on the CPU. Smoke is green.
- **1.6.0: Tier 8.6 over-blend, 2026-11-14.** Delivery blends plate and cel through a wgpu compute shader. `gpu_over_matches_the_cpu_blend` matched on NVIDIA GeForce RTX 4090 / Dx12. `test_delivery_uses_plate_and_cel` still saw the red plate and the ink, and the JSON reported `composite_device` as `gpu` or `cpu`. Clippy `-D warnings` was clean on `cel-render` and `cel-core`.
- **1.6.0: Tier 8.1-8.5, 8.10, and 8.11.** Native file dialog and recent list, base64 RLE canvases (legacy `pixels` still load), stage preview rebuild, Bucket `PaintFill`, PNG plate under the character cel, X-sheet level-frame lookup, one default shot, a weight-free figure mask, and SkyTNT ISNet ONNX on CPU. Default suite stays off the ONNX (an ignored test runs when the cache file and a still are present). Clippy `-D warnings` clean. MCP is 42 tools. Smoke is green. A real pen was not clicked. One character still was cut with ISNet.
- **First short film rendered** (`demo-output/short/`): 120 frames via release binary, WAV dialogue, 120 lip-sync exposures, AAC mux, ProRes master, EXR master frame.
- **1.5.1: fixed the ProRes stderr deadlock.** An undrained FFmpeg stderr pipe stalled 120-frame streams mid-write (24-frame case passed by luck, wrote a moov-less file). stderr now drains on a thread and surfaces on failure. Verified: 120-frame valid ProRes master.
- **1.5.2: connected every dead menu entry.**
  - File imports the bundled `assets/fixtures/sample.tnz` / `sample.tlv` through the real engine (both fixtures verified via CLI first).
  - Edit Cut/Copy/Paste/Select All operate a real X-sheet clipboard backed by `XSheetSetCell` / `XSheetClearCell`, plus `Ctrl+X/C/V/A` hotkeys.
  - The command palette dispatches instead of printing; `Ctrl+N/S/E/0` now work (new/save/export-render/fit).
  - Help is detailed and honest: versioned About, accurate shortcuts, corrected project-docs blurbs, complete crate credits.
- **Assets:** three fal.ai anime plates ($0.60 of $5.00, key in OS keychain, never in the repo) plus deterministic TNZ/TLV fixtures with documented formats. Key is now configured and verified working.
- **Tier 7 implemented**: `cel-audio` (`wav.rs`, `waveform.rs`, CPAL worker-thread `playback.rs`); `cel-core` (`ExportExr`, `ExportProRes`, `WriteDemoWav`, `AudioWaveform`, `AudioLipSyncWav`, `PlayAudio`, `StopAudio`, `CasIndex`); 8 CLI subcommands and 8 MCP tools (37 total). 12 core tests green, including EXR size, WAV lip-sync and BLAKE3 duplicate detection.
- **Fixed** a debug-only clap stack overflow: the full subcommand tree exceeded the default Windows main-thread stack; `cel-mcp` now runs its body on a 32 MB worker stack.
  - Naming to remember: clap kebab-cases multi-word subcommands, so use `audio-lip-sync` and `export-pro-res`. The WAV lip-sync MCP tool is `cel_audio_lipsync_wav` to avoid colliding with the older synthetic `cel_audio_lip_sync`.
- **Docs**: corrected all overclaims (CPAL, BLAKE3, wgpu compute, ProRes streaming, kittest are Tier 7-done / Tier 8-planned, not missing); PRD gained section 3.9 and an implementation-status matrix; all touched docs are ASCII-clean.
- **Shipped**: private repo `sandraschi/celcraft` created, `master` pushed, releases v1.5.1 and v1.5.2 published with NSIS installers (`celcraft-v1.5.1-setup.exe` 5.1 MB, `celcraft-v1.5.2-setup.exe` 5.1 MB).

## 4. Next step

Delivery composites the plate and the character cel with the Dx12 over-blend. Parallax resample matches the CPU on the same adapter. The weight-free cutout, the ISNet ONNX runner, and ToonOut (DirectML, CPU if that session does not load) are in. The next slice is the rest of Tier 8.

1. A click-prompted SAM behind `CutoutCharacter` when the automatic mask grabs the wrong region. Weights stay in the user cache.
2. `egui_kittest` golden snapshots.
3. Panel docking / Window menu show-hide.
4. Audio scrub/seek (deferred from 7.1).
5. A shot editor beyond the single default `Shot 01`.

## 5. Deliberately not done

- No cloud/remote rendering; CelCraft stays 100% local. ISNet and ToonOut weights stay in the user cache. The app does not download them and does not call out at draw time.
- fal.ai key is configured and working ($0.60 spent, $4.40 left). No further asset generation without asking.
