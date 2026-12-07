# Plan 00: oracle harness

**Goal:** a repeatable way to ask "what does the reference do with this file?" and compare CelCraft's answer, from a test or one command. Everything else leans on this.

**Depends on:** nothing. **Size:** 1 to 2 sessions. **Decisions:** D1, D3 in `README.md`.

## What is on the machine (checked 2026-12-01)

`C:\Program Files (x86)\Tahoma2D\` contains `Tahoma2D.exe`, `tcomposer.exe`, `tconverter.exe`, `tcleanup.exe`, `tfarmserver.exe`, `lzocompress.exe`, `lzodecompress.exe`, a `tahomastuff` folder and `rhubarb` (lip-sync). No `.tnz` scene ships in the install folder.

**UNVERIFIED** (step 1 checks all of these): the command-line arguments of `tcomposer`, `tconverter` and `tcleanup`; whether they run without a display and without the stuff folder registered; where the stuff folder with sample projects lives (often under the user's documents or `C:\Tahoma2D stuff`).

## Steps

1. **Probe the tools.** Run each exe with no arguments and with `-help`, capture stdout and stderr to `demo-output/oracle/probe/*.txt`. Find the stuff folder (search for `tahomastuff`, `*.tnz` under the user profile and `C:\`). Write what you learn into the "Findings" section at the end of this file. If a tool needs a GUI session or hangs, record that and fall back to step 6.
2. **Get real scenes.** With Sandra's yes on D3, fetch the official sample data repository into `demo-output/oracle/samples/` (git-ignored; never commit). The cloud workspace can reach GitHub; the Windows side can use `git clone`. Record the commit hash in Findings. If refused, make three small scenes by hand in the reference GUI (needs D4) or skip to step 4 with synthetic scenes only.
3. **Reference renders.** For each sample scene, run `tcomposer` to render PNG frames into `demo-output/oracle/ref/<scene>/`. Record the exact command line in Findings.
4. **xtask command.** Add `cargo xtask oracle <scene.tnz>`: runs the reference render (if the exe exists), runs CelCraft's `render-animation` on the same scene once plan 01 can open it, and prints per-frame difference. Until plan 01 lands it only produces the reference frames and a manifest. Missing reference exe is a clear message, not a failure, because CI machines do not have it.
5. **Image comparison in Rust.** `xtask/src/oracle.rs`: decode two PNGs (the `image` crate is already a dependency of `cel-core`; check before adding it to `xtask`), report mean absolute difference per channel, percentage of pixels over a threshold, and write a difference image. Two thresholds: `exact` (file-format work, must be 0 on ink and paint indices) and `visual` (compositing, small tolerance for filtering).
6. **Structure oracle without rendering.** Independent of tcomposer: `tconverter` to turn a `.tlv` into a PNG sequence gives ground truth for level decoding. Add `cargo xtask oracle-level <level.tlv>`.
7. **Ignored tests.** `crates/cel-core/tests/oracle.rs` with `#[ignore]` tests that run only when `CELCRAFT_ORACLE_DIR` points at prepared data. Document how to run them: `cargo test -p cel-core --test oracle -- --ignored`.
8. **Doc:** update `docs/target-app-parity.md` section 5 (oracle loop) from "not set up" to how it works.

## Tests to write first

- `xtask`: `image_difference_is_zero_for_identical_images`, `image_difference_counts_changed_pixels`, `missing_reference_tool_is_reported_not_fatal`.
- `cel-core/tests/oracle.rs` (ignored): `reference_frames_exist_for_every_sample_scene`.

## Acceptance

- `cargo xtask oracle --list` shows the tools found and the sample scenes.
- For at least three real scenes there are reference frames on disk and a manifest (scene, frame count, size, command used).
- `cargo xtask ci` still green on a machine without the reference installed.

## Traps

- Do not put reference binaries, sample scenes or reference frames in git.
- Long renders drop the tool connection; run in the background and poll.
- The reference may write into its own stuff folder on first run; note any files it creates outside `demo-output/`.

## Findings

Clean room: steps 1, 3 and 6 (the tools' arguments, and anything that interprets file bytes) must be done by a clean session; see `docs/CLEAN_ROOM.md`. Tool arguments come from each program's own usage output, nothing else. Source-derived notes that stood here on 2026-12-02 were removed on 2026-12-03.

### From running the tools

Observed black-box by a clean session on 2026-12-04 (probe outputs saved under `demo-output/oracle/probe/`, git-ignored):

- **Reference version:** `tcomposer.exe -version` -> `Tahoma2D  v1.6.1`.
- **Stuff folder:** `C:\Program Files (x86)\Tahoma2D\tahomastuff` (also `C:\Users\sandr\AppData\Local\Tahoma2D` exists on this host).
- **`tcomposer.exe -help`:**
  `tcomposer.exe srcName [ -o dstName ] [ -range from to | -frame fr ] [ -step n ] [ -shrink n ] [ -multimedia n ] [ -renderkeysonly n ] [ -rendertofolders n ] [ -farm data ] [ -id n ] [ -nthreads n ] [ -maxtilesize n ] [ -tmsg val ] [ -TAHOMA2DROOT folderpath ] [ -TAHOMA2DCONFIG folderpath ] ...`
- **`tconverter.exe -help`:**
  `tconverter.exe srcName dstName [ -w width ] [ -s sceneName ] [ -range from to | -frame fr ]`
- **`tcleanup.exe -help` / no args:** exited with status 0 and printed no output.
- **Sample scenes (`opentoonz/opentoonz_sample`, cloned locally under `demo-output/oracle/samples/`, never committed):**
  - Commit: `ff0c39d431ee68014f91d7527582c88a02fc8c04`
  - Scenes (`.tnz`): `cleanup.tnz`, `dwanko_run.tnz`, `tga_paint.tnz`
  - Levels (`.tlv`): `dwanko/A_colormodel.tlv`, `dwanko/A_erased.tlv`, `dwanko/A_painted.tlv`, `dwanko/tga/A_converted.tlv`
- **Reference renders (`tcomposer.exe <src> -o <out>\frame.png -TAHOMA2DROOT "C:\Program Files (x86)\Tahoma2D\tahomastuff"`):**
  - `cleanup.tnz`: 6 PNG frames in 1.95s (`demo-output/oracle/ref/cleanup/manifest.json`)
  - `dwanko_run.tnz`: 72 PNG frames in 7.99s (`demo-output/oracle/ref/dwanko_run/manifest.json`)
  - `tga_paint.tnz`: 6 PNG frames in 0.21s (`demo-output/oracle/ref/tga_paint/manifest.json`)
- **`tconverter.exe` observation:** Loading `dwanko/A_painted.tlv` succeeded (`Level loaded`, 6 frames), but converting frames to `.png` or `.tif` (`frame.png`, `frame..png`, `frame..tif`, and `-s dwanko_run.tnz`) reported `Frame 1..6: conversion failed!` and wrote 0 files. Scene-level rendering via `tcomposer.exe` works cleanly and serves as the primary pixel oracle.
- **Harness commands added:** `cargo xtask oracle --list`, `cargo xtask oracle <scene.tnz>`, `cargo xtask oracle --diff <a.png> <b.png> [--exact|--visual] [--out <diff.png>]`, `cargo xtask oracle-level <level.tlv>`, and `cargo test -p cel-core --test oracle -- --ignored`.
