# HANDOVER_2026-12-01_1240_claude-real-demos

## Claim info
- **Repo**: `celcraft` (`D:\Dev\repos\celcraft`), branch `master`
- **Agent**: Claude (Fable 5.2), chat session with Sandra
- **Date**: 2026-12-01 12:40 CET
- **Trigger**: Sandra: "celcraft needs work. the demos are hallucinated" then "make celcraft actually working, useful and worthy of becoming a storytold community beta"

## What was wrong (measured, not assumed)
- The five gallery demos seeded a 4-swatch palette, drew one identical Bezier arch and set sliders. No scene artwork existed for any of them.
- Every delivery render had the bouncing-ball meadow under it.
- A 1 px camera pan shrank a far layer: test `pan_and_dolly_are_relative_to_the_rest_pose` failed with "a 1px pan left only 124 of 512 pixels covered" before the fix.
- Asset Depot seeded three plate paths that do not exist and reported success on a failed import.
- The X-sheet grid kept the previous project's cells after a demo load or File, Open.

## What I did
1. `crates/cel-core/src/demos.rs` (new): `DemoId` (MeadowKite, AlleyCat, CockpitLock), `build()`, `bundled_plate()`. Plate layer + cel layer, 12 drawings on twos, camera keyframes, post-FX, particles. Cels drawn with `draw_bezier_ink`, `flood_fill`, `apply_auto_cel_shadow`.
2. `crates/cel-core/assets/demo-plates/*.png` (new): 640x360 copies of the three reference plates, embedded with `include_bytes!`.
3. `cel-render/multiplane.rs`: `parallax_fix` is now relative to the parked camera.
4. `cel-core/scene.rs`: placeholder meadow only for a blank project; `plate_from_bytes`; `demo:` plate paths; `background_plate()` so the stage shows a plate that lives in the Z-stack.
5. `cel-core/dispatch.rs`: `Command::LoadDemo`, `Command::ListDemos`.
6. `cel-mcp`: `load-demo`, `list-demos`, `render-animation --demo`; MCP `cel_load_demo`, `cel_list_demos` (75 tools, counted from `tools/list`).
7. `cel-ui`: gallery cards read from `cel_core::demos`; `load_rich_demo` calls `LoadDemo`; Welcome card loads Meadow Kite; depot paths fixed and migrated; `sync_xsheet_from_engine()` on demo load and File, Open.
8. Docs: README, HELP, CHANGELOG (Unreleased), assets/README, justfile (`demos`, `demo-placeholder`), `demo-ghibli.ps1` step 19.

## Verification (run 2026-12-01 12:37 CET)
- `cargo test --workspace -- --test-threads=1`: 98 passed, 2 ignored, 0 failed (84 passed before this session).
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean.
- `cargo fmt --all --check`: clean.
- `cargo run -p cel-ui -- --smoke`: green.
- Rendered all three demos to `demo-output/demos/<name>/` (24 PNG + MP4 + GIF each, debug build, about 28 s per demo) and looked at frames 1, 3, 5, 9, 13, 17, 21 of them. The kite, the cat (blink on frames 17-18) and the HUD lock all read correctly over their plates.

## Not verified
- I did not open the egui window and look at the Demos tab or the stage. The UI path is covered by `loading_a_demo_puts_its_plate_cel_and_exposures_on_screen` (plate, cel and exposures reach the app state) and `--smoke`, not by eye.
- Release build and installer were not built. Version is still 2.3.1; nothing was tagged or released.
- GPU path: on this session wgpu reported "GPU device request failed: Parent device is lost", so every render above used the CPU path.

## Deliberately not done
- Rooftop and Train Crossing demos: no plate exists. New plates cost fal.ai credit and need Sandra's go-ahead.
- `DemoScene` / File, Seed Preset still seed a palette and a few X-sheet cells only. The names say "preset", so they stay, but HELP calls them "a deterministic production scene", which oversells them.

## Still between celcraft and a community beta (from reading the code, in priority order)
1. **Canned menu actions.** README "Canned menu calls" already admits it: Import Dialogue Audio Track, Import Scanned Peg Sheet, Ingest Scanner Batch, Flood Fill Region Under Ink and Insert, Vector Tape run a fixed engine call on synthetic input and open no file (`app.rs` around lines 979-1030 and 2519-2700). A beta user will click these first. Each needs a file dialog and real input, or to be removed from the menu.
2. **Workstation state is a second copy of the project.** `project_w/h`, `total_frames`, palette list, exposures and FX sliders live in `CelApp` and are synced by hand. `open_project_at` still does not read the opened project's resolution or FX. One `sync_from_engine()` that every load path calls would close this class of bug.
3. **Stage is not the render.** The stage shows plate + active cel; camera, layer blend and other layers only appear in a render. For a multiplane tool the stage should composite through `compose_delivery_rgba` at preview size.
4. **Plates capped at 640 px** (`PLATE_MAX_EDGE`) and scaled nearest-neighbour. Fine for preview, not for a 1080p delivery.
5. **Camera pan units are render pixels**, so the same keyframes pan three times as far, relative to the frame, at 640 wide as at 1920. Should be project pixels scaled to the render.
6. **Pen tool draws 1-pixel links on a 560x315 stage grid** scaled into the cel (README says so). No pressure-to-width on the default pen.
7. **Docs drift.** `Status` still reports "Tier 10" at v2.3.1; `docs/ARCHITECTURE.md`, `docs/PRD.md` and `docs/README.md` say 42 tools; `docs/TIERED_PLAN.md` says 52. Real count is 75.
8. **`RenderAnimation` reports `parallax_applied` from the static camera**, false for keyframed moves.
9. **No release since these fixes.** A beta needs `just release-dry`, an install on a clean machine and a look at the Demos tab from the installed exe.

## Next step for whoever picks this up
Item 1, then item 2. Both are in `crates/cel-ui/src/app.rs` and both are what a first-time beta user hits within a minute.
