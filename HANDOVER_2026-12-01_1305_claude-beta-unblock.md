# HANDOVER_2026-12-01_1305_claude-beta-unblock

Follows `HANDOVER_2026-12-01_1240_claude-real-demos.md`. That file listed nine things between celcraft and a community beta; Sandra said "unblock it all".

## Claim info
- **Repo**: `celcraft` (`D:\Dev\repos\celcraft`), branch `master`
- **Agent**: Claude (Fable 5.2), chat session with Sandra
- **Date**: 2026-12-01 13:05 CET

## Corrections to the previous handover
Two of its nine items were taken from the README, which was stale. Reading the code showed:
- **Item 1 (canned menu actions)** was half wrong. Import Dialogue Audio, Import Scanned Peg Sheet, Ingest Scanner Batch and Flood Fill already used file dialogs or a real stage click. The canned ones were in the Commands menu and the command palette: normal map, optical flow, LPC lip-sync, peg align, Sauvola, autogap bridge, vector tape, render frame.
- **Item 6 (pen draws 1-pixel links on a 560x315 grid)** was wrong. The pen already draws soft and hard brush segments at project resolution with radius, hardness, opacity and pressure. The 560x315 leftover was in the bucket fill preview, which was a real bug.

## What I found that was not on the list
- The stage always drew the bouncing-ball meadow under the project and coloured the cel with the placeholder palette, not the project palette.
- Palette Studio was a hardcoded four-swatch list; recolouring a swatch never reached the engine.
- Autogap ("Bridge Linework") only ever ran on a 100x100 test canvas, never on a project cel.
- The scan and plate dialogs offered JPEG, TIFF, WebP and BMP, but the `image` crate was built with PNG only.
- HELP documented `render-animation --frame-count/--output-dir`; the flags are `--frames/--out`.

## The nine items
1. **Canned menu actions**: done. Rim light toggles real rim lighting, lip-sync runs on the loaded WAV (or asks for one), Sauvola is the scan import, autogap is a toggle that drives the engine fill, render frame writes an EXR. Optical-flow seed propagation and peg alignment are shown disabled with the reason; vector tape no longer fires a fixed call.
2. **Workstation state is a second copy**: done. `sync_from_engine()` reads name, size, fps, timeline, palette, exposures, FX, particles and camera; `replace_project()` / `after_project_replaced()` are the only way new, seed, open and demo load swap the project; undo and redo sync too.
3. **Stage is not the render**: done as Camera View (`View` menu). It shows `Command::StageComposite`, which is `compose_delivery_rgba`, cached per frame, read-only, long edge capped at 960. Layered projects open in it.
4. **Plates capped at 640 px, nearest-neighbour**: done. 1280 px and bilinear. Demo plates re-embedded as 1280x720 JPEG.
5. **Camera pan in render pixels**: done. Project pixels at any output size.
6. **Pen**: was already fine; README corrected. Bucket preview bug fixed instead.
7. **Docs drift**: done for `Status`, README, HELP, ARCHITECTURE, PRD, docs/README, mcpb manifest (76 tools, counted from `tools/list`). `docs/TIERED_PLAN.md` keeps its dated historical counts on purpose.
8. **`parallax_applied`**: done.
9. **Release**: see "Dry release" below.

## Verification (run 2026-12-01 13:02 CET)
- `cargo test --workspace -- --test-threads=1`: 104 passed, 2 ignored, 0 failed.
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean. `cargo fmt --all --check`: clean. `cargo run -p cel-ui -- --smoke`: green.
- Release `cel-mcp` rendered all three demos at 1280x720 (24 frames each in 10 to 11.5 s including MP4/GIF, CPU path). I looked at frame 13 of meadow-kite and alley-cat: plates are sharp, cel shadow and rim paint read correctly, no black edges at the peak of the camera move.
- `load-demo --save`: 0.27 s for the whole process; the saved project is 9.5 MB.

## Not verified
- **The egui window, by eye.** Camera View, the View menu checkbox, the disabled Commands items and Palette Studio recolouring are wired and covered by `camera_view_shows_exactly_what_the_engine_would_render`, `drawing_view_uses_the_project_palette_on_paper` and `opening_a_project_reads_its_size_look_and_palette`, which drive `CelApp` headless. Nobody has looked at the window.
- **Autogap speed on a full-size cel.** Correct on the 100x100 test; not timed at 1280x720 or 1920x1080.
- **Camera View playback speed.** One 960x540 composite costs roughly 0.2 s on the CPU path, so the first pass of a loop is slow and later passes come from the cache. On the 4090 the post-FX should run on the GPU; in this session wgpu reported "Parent device is lost", so the GPU path was not exercised.
- The three new workstation tests were written before the code but could not compile until it existed, so they were never seen failing.

## Still open
- **Output paths.** Exports, `depot.json`, `kanban.json` and the recent-project list go to `demo-output/` relative to the working directory. An installed build should use a per-user folder.
- **Whole-project undo.** Every stroke serialises the full project JSON (now up to about 10 MB with a 720p plate) into a 20-deep stack. It is fast enough here, but it is the reason plates are not kept at source resolution.
- **Not built, shown disabled:** optical-flow paint seed propagation, peg-hole registration, vector tape barriers on project cels.
- **Seed Presets** still seed only a palette and a few X-sheet cells.
- **Binary size.** `cel-mcp.exe` is 58.7 MB and `cel-ui.exe` 65.6 MB in release. The plates account for under 1 MB of that; I did not look into the rest.
- **Rooftop and Train Crossing demos** need two new plates (about $0.30 of fal.ai credit) and Sandra's go-ahead.

## Dry release
See the end of this session's chat reply for the result of `scripts/release.ps1` without `-Publish`. Nothing was tagged, pushed as a tag or uploaded. The version is still 2.3.1 and `CHANGELOG_LATEST.md` still describes 2.3.1; both need a bump before a real release.
