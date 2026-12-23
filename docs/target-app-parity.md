# Target-app parity assessment (stub v0.1, 2026-12-01)

**Target:** the traditional scan / ink / paint / X-sheet / camera workflow of raster cel animation, as embodied by OpenToonz observed as a black box. CelCraft is a clean-room implementation: no code from that project, only its openly documented `.tnz` and `.tlv` file formats for interoperability.

**Goal:** an animator who knows that workflow can finish one cut (scan or draw, clean, paint, time, composite over a background, render) without leaving CelCraft.

This is a stub. It lists what parity means and where CelCraft stands today; it is not a measured parity report. `docs/gaps.md` has the detail per area.

## 1. Workflow parity

| Step | Target behaviour | CelCraft today |
|---|---|---|
| Scan in | Batch scan, autocentre on peg holes, line cleanup | Batch import with adaptive binarisation. No peg registration. |
| Draw | Raster and vector levels, pressure brushes | Raster only; hard, soft and tapered ink with pressure. |
| Paint | Palette-indexed fill, gap closing, style editor, recolour everywhere by editing a style | Palette-indexed fill with autogap; recolouring a swatch recolours every cel that uses it. |
| Time | X-sheet with holds, cycles, sub-sheets | X-sheet with holds, copy and paste. No cycles or sub-sheets. |
| Composite | Camera stand with depth, pegbars, effects schematic | Depth layers, keyframed camera with parallax and depth of field, fixed effect chain. No schematic. |
| Render | Sequence and movie output | PNG, EXR, ProRes, MP4/GIF preview. |

## 2. Shell parity

- Menu bar follows the Craft eight-menu standard (File, Edit, View, Insert, Modify, Commands, Window, Help), not the target's menu layout. This is deliberate.
- Rooms or workspaces per task (drawing, timeline, palette, schematic): CelCraft has one workstation plus tabs for Kanban, Asset Depot, Demos, LLM, Settings and Help.

## 3. Data parity

- `.tnz` v71.0 scene import/export (`parse_tnz`, `export_tnz_v2`, `export_tnz_toonz_v71`), `.tlv` (`TLV14B1a` LZO1X + legacy `TLV\x01`) level import/export, `.tpl` palette import/export, and `OpenScene { path }` end-to-end loader. Verified via ignored black-box oracle tests (`crates/cel-core/tests/oracle.rs`) against real `opentoonz_sample` files (all 24 frames across 4 `.tlv` levels decode; `dwanko_run.tnz` opens and composites; Tahoma2D `tcomposer.exe` opens and renders a CelCraft-written `.tlv` + `.tpl` + `.tnz` round-trip scene). `.pli` vector levels are skipped with structured warnings.
- `.gpl` palette import and export.

## 4. Non-goals

- Vector levels and vector inbetweening.
- A scripting runtime; automation goes through the CLI and MCP command surface instead.
- Plastic or mesh deformation, particle systems beyond the four built-in kinds.

## 5. Oracle loop

**Update 2026-12-01:** the reference (the Tahoma2D fork) is installed on the development machine with headless render, convert and cleanup tools. The plan for the harness is `docs/plans/00-oracle-harness.md`; the full plan set starts at `docs/plans/README.md` and the overview is `docs/ROADMAP.md`. Also noted then: the reference's source is under the modified BSD licence, so the clean-room rule stated at the top of this file is CelCraft's own choice, not a legal requirement; whether to keep it is an open decision (D1 in the plans).

**Update 2026-12-02:** Sandra decided D1: the reference's source may be read. From this date CelCraft is no longer a clean-room implementation. As of this note no upstream code has been ported; only file-format facts have been recorded (`docs/plans/01-file-interop.md`, Findings). Any ported code needs the upstream notice in `NOTICE` first.

**Update 2026-12-03:** Sandra reversed D1. CelCraft is clean-room again: no code was ported during the day the source was allowed, the source-derived notes were removed from the working documents, and the rules and the record are in `docs/CLEAN_ROOM.md`. The statement at the top of this file holds again, with the limit stated there.

**Update 2026-12-07:** The black-box oracle harness is set up (`xtask/src/oracle.rs` and `crates/cel-core/tests/oracle.rs`). Use `cargo xtask oracle --list` to inspect detected Tahoma2D tools and local sample scenes under `demo-output/oracle/samples/` (git-ignored), `cargo xtask oracle <scene.tnz>` to render reference PNG frames + `manifest.json` via `tcomposer.exe`, `cargo xtask oracle --diff <a.png> <b.png> [--exact|--visual] [--out <diff.png>]` to measure pixel differences, and `cargo test -p cel-core --test oracle -- --ignored` to verify prepared reference frames. Missing reference binaries are reported non-fatally so CI stays green.
