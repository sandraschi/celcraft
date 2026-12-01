# CelCraft parity plans: start here

**Written:** 2026-12-01 by Claude (Fable 5.2) for whichever model continues. **Read this file completely before touching code.** Then read `AGENTS.md`, the newest `HANDOVER_*.md` in the repo root, and the one plan you are about to execute.

These are plans. Nothing in them is built unless a plan's "Current state" section says so. Where a statement is from memory and not checked, it is marked **UNVERIFIED** and the plan's first step is to check it.

## The goal

Make CelCraft behave like the target application (OpenToonz; the fork Tahoma2D is the installed reference) for the hand-drawn raster workflow: scan or draw, clean, paint, time, composite, render. "Behave like" means: it opens the same files, shows the same frames, and an animator who knows the target finds the same operations.

## The method (why this order)

1. **Oracle before features (plan 00).** The reference is installed at `C:\Program Files (x86)\Tahoma2D` with `tcomposer.exe` (headless scene render), `tconverter.exe` (level conversion), `tcleanup.exe` (cleanup). A parity claim without an oracle comparison is a guess. Build the harness first.
2. **Files before tools (plan 01).** If CelCraft opens a real scene and renders the same frames, every later feature has real test material. Today's `.tnz` and `.tlv` support is a subset tested only on fixtures written by hand for CelCraft.
3. **Data model before UI (plan 02).** Levels, typed columns and per-column drawings must exist in `cel-core` before panels are built on them. The UI crate only mirrors the engine.
4. **Then the manual, chapter by chapter (plans 03 to 08).** Each plan names the manual chapter it covers. Work through the chapter's operations as a checklist.
5. **Deferred items stay deferred (plan 11)** until Sandra says otherwise.

## Plan index and order

| # | File | Depends on | Size (sessions) |
|---|---|---|---|
| 00 | `00-oracle-harness.md` | nothing | 1 to 2 |
| 01 | `01-file-interop.md` | 00 | 3 to 4 |
| 02 | `02-levels-columns-layers.md` | 01 (level model) | 3 |
| 03 | `03-xsheet-timeline.md` | 02 | 3 |
| 04 | `04-drawing-painting-palette.md` | 02 | 4 |
| 05 | `05-scan-cleanup.md` | 00, 02 | 2 to 3 |
| 06 | `06-stage-schematic-function-editor.md` | 02 | 4 |
| 07 | `07-fx-schematic.md` | 06 | 4 to 5 |
| 08 | `08-shell-rooms-shortcuts.md` | can start any time; step 1 (window defects) should go first of all | 2 to 3 |
| 10 | `10-demo-characters.md` | independent, needs Sandra's choice of route | 1 to 2 |
| 11 | `11-deferred.md` | not scheduled | - |

A "session" is one sitting of a few hours of agent work ending in green gates, commits, a push and a handover. Recommended sequence: 08 step 1, 10 (if Sandra has chosen), 00, 01, 02, then 03, 04, 05 in any order, then 06, 07, rest of 08.

## Decisions that are Sandra's (ask, do not assume)

**Decided by Sandra on 2026-12-02:** D1 yes, the reference's source may be read. D2 route A, the character is drawn by code. D3 yes, sample scenes may be downloaded for local tests (still never committed). D4 is unchanged: releases, paid generation and driving the window need a yes each time. The original wording of each decision is kept below for context.

Consequences of D1: read the upstream repository `opentoonz/opentoonz` (BSD 3-Clause; first read at commit `7dc554613a3a`). File-format facts learned from it are recorded in the plans' Findings sections with file and line references. **Before any code is ported or closely adapted, add the upstream copyright notice and licence text to `NOTICE`** and say in the source file which upstream file it follows. Three things in that repository are not under the BSD licence and must not be copied: the `thirdparty` directory, the bundled brush library, and the portions adapted from the fork (see its own licence file). The LZO compression library is GPL, which is why the reference runs it as a separate executable; see plan 01 Findings.

- **D1. May the reference's source be read?** It is under the modified BSD licence, so reading and porting with attribution is legal. `docs/target-app-parity.md` currently says clean-room. Default until she decides: black box only (run the binaries, read the manual, inspect files). If she allows reading source, add the licence text to `NOTICE` before porting anything.
- **D2. Character route** for plan 10 (code-drawn, generated, or hand-drawn).
- **D3. Sample scenes.** The official sample data repository (`opentoonz/opentoonz_sample`) says it is released for trial use, tutorials and bug reports. Using it locally as test input is within that; committing it to this repo is not decided. Default: download to `demo-output/oracle/` (git-ignored), never commit.
- **D4. Releases, paid generation, driving the app window.** Each needs an explicit yes, every time.

## Rules for the executing agent (all of these have bitten already)

- **Test first.** Write the failing test, run it, see it fail for the right reason, then implement. Every plan lists its tests by name.
- **Every feature is a `cel_core::dispatch::Command`.** CLI (`crates/cel-mcp/src/main.rs`), MCP (`mcp.rs`) and UI only translate. A new command means: variant, dispatch arm, CLI subcommand, MCP tool, and the documented tool count in six files (the test `documented_tool_counts_match_the_server` names them).
- **Gate:** `cargo xtask ci` must be green before every commit that touches code. It takes about two minutes.
- **Commits:** at most 10 files each; message ends with the attribution lines your harness gives you; never `--no-verify`; single trunk `master`; LF only; no em dash character anywhere.
- **Docs are never deleted or shortened by a standard or a tidy-up.** A hook blocks large removals.
- **Names:** `crates/cel-core/tests/naming.rs` fails on studio, director or franchise names. Do not write them, even in plans.
- **Honesty:** say what was verified and how. "Tests pass" is not "it works in the window".
- **Update as you go:** tick the plan's steps, add to `CHANGELOG.md` under `[Unreleased]`, write a dated `HANDOVER_*.md` at the end of each session, update `docs/gaps.md` when a gap closes.

## Working on Goliath through the tools (practical)

- Windows-side work goes through the winops PowerShell tool. Calls over about 100 seconds drop: start long jobs with `Start-Process cmd.exe '/c','... > log 2>&1 & echo DONE >> log' -WindowStyle Hidden` and poll the log.
- The winops safety guard rejects any command text containing words such as `grep` or `tail`, even inside a string or a commit message. Write commit messages to a file with the file tool and use `git commit -F`.
- `cargo fmt` reflows long lines; an edit anchored on pre-format text may not match. Re-read before editing.
- File edits of three or more files leave `.bak` files; they are git-ignored.
- The default `render-animation` size is 640x360. Pass `--width 1280 --height 720` to judge detail.
- To look at pixels: write the image under the repo, stage it with the device file tool, read the staged copy.
- Driving the egui window in the background works only after the window has been foreground once. Scripts used on 2026-12-01 are in `d:\dev\repos\temp\` (`cel_bg.ps1`, `cel_step.ps1`, `cel_win.ps1`, `cel_rec.ps1`); they are not in the repo and may be gone. Needs Sandra's yes.

## Code map (2026-12-01)

| Crate | Role | Files to know |
|---|---|---|
| `cel-tlv` | Cel raster: `PackedPixel` (ink style, paint style, tone), `TlvCanvas`, brushes, `flood_fill`, autogap, `draw_bezier_ink`, own RLE and a private `.tlv` container | `lib.rs`, `fill.rs`, `autogap.rs`, `vector_ink.rs`, `legacy_tlv.rs` |
| `cel-dsp` | Peg geometry, adaptive binarisation | `lib.rs` |
| `cel-render` | Parallax, post effects, particles, normal maps, GPU path | `multiplane.rs`, `postfx.rs`, `particles.rs`, `gpu.rs` |
| `cel-audio` | WAV, playback, lip-sync | `lib.rs`, `wav.rs` |
| `cel-cutout` | Figure masks (ONNX) | `lib.rs` |
| `cel-core` | `Project`, `XSheet`, `Palette`, scene compositor, demos, `Command` bus (78 variants) | `project.rs`, `xsheet.rs`, `scene.rs`, `dispatch.rs` (4000 lines), `demos.rs`, `tnz_import.rs` |
| `cel-mcp` | CLI and MCP server | `main.rs`, `mcp.rs` |
| `cel-ui` | egui workstation; one 4400-line `app.rs` | `app.rs`, `skins.rs`, `paths.rs` |
| `xtask` | Gate | `src/main.rs` |

Model facts the plans build on: `Project { palette, xsheet, canvases: HashMap<String, TlvCanvas>, plate, layers: Vec<SceneLayer>, camera, camera_keyframes, post_fx, particles, shots, .. }`. `XSheet { total_frames, columns: Vec<Column> }`, `Column { name, level_id, cells: HashMap<u32, CellExposure { level_frame, is_hold }> }`. `SceneLayer { name, z_depth, opacity, blend, visible, source: LayerSource }` where the source is a plate or a cel column. Canvases are keyed `paint_<n>`; whether that key is per column is checked in plan 02 step 1.
