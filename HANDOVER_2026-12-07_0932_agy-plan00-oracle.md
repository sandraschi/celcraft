# Handover 2026-12-07 09:32 - Agy - Plan 00 (clean-room black-box oracle harness)

Continues `HANDOVER_2026-12-04_1053_agy-plan08-step1.md`.

**Clean-room status:** Clean session (never read OpenToonz/Tahoma2D source code or sealed commit `b392e70`). All tool findings came strictly from running the installed Tahoma2D v1.6.1 binaries (`-help`, `-version`, headless renders) and inspecting local sample scenes in `demo-output/oracle/samples/` (git-ignored).

## State

- `master` holds everything; `v2.5.0` remains the latest published release.
- Local gate `cargo xtask ci` green (all 7 steps: fmt, clippy, test, assets, layers, wasm, deny).
- `cargo test -p cel-core --test oracle -- --ignored` passed (`reference_frames_exist_for_every_sample_scene`).
- Local reference frames + manifests generated under `demo-output/oracle/ref/` (git-ignored) for all 3 `opentoonz_sample` scenes (`ff0c39d431ee68014f91d7527582c88a02fc8c04`):
  - `cleanup.tnz`: 6 frames (`2144x1160`)
  - `dwanko_run.tnz`: 72 frames (`1920x1080`)
  - `tga_paint.tnz`: 6 frames (`1920x1080`)

## Done in this session

1. **Plan 00 Step 1-3 (black-box probe + sample renders):** Probed `tcomposer.exe`, `tconverter.exe`, and `tcleanup.exe` (`Tahoma2D v1.6.1`, stuff dir `C:\Program Files (x86)\Tahoma2D\tahomastuff`), cloned `opentoonz/opentoonz_sample` into `demo-output/oracle/samples/` (git-ignored), and rendered all 3 `.tnz` scenes headlessly. Recorded all findings in `docs/plans/00-oracle-harness.md` (including that `tconverter.exe` loads `.tlv` levels but fails per-frame `.png`/`.tif` conversion, so `tcomposer.exe` is the primary pixel oracle).
2. **Plan 00 Step 4-6 (`xtask/src/oracle.rs`):** Added `cargo xtask oracle --list`, `cargo xtask oracle <scene.tnz>`, `cargo xtask oracle --diff <a.png> <b.png> [--exact|--visual] [--out <diff.png>]`, and `cargo xtask oracle-level <level.tlv>`, plus `compare_rgba`/`compare_pngs` and the 3 required unit tests (`image_difference_is_zero_for_identical_images`, `image_difference_counts_changed_pixels`, `missing_reference_tool_is_reported_not_fatal`).
3. **Plan 00 Step 7 (`crates/cel-core/tests/oracle.rs`):** Added `#[ignore]` integration test `reference_frames_exist_for_every_sample_scene`, verified passing locally with `--ignored`.
4. **Plan 00 Step 8 (docs):** Updated `docs/target-app-parity.md` Section 5 and `CHANGELOG.md` under `[Unreleased]`.

## Next

- **Plan 01 (`docs/plans/01-file-interop.md`):** Real `.tnz` / `.tlv` / `.tpl` interop verified directly against the Plan 00 oracle frames (must be executed by a clean session).
- **Plan 08 Step 1.7:** Splitting `crates/cel-ui/src/app.rs` (~4,500 lines) into focused UI modules.
