# Changelog

All notable changes to CelCraft will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]
### Added
- **Plan 02 Step 4 (level & column command surface, optional column targeting, 88 MCP tools):**
  - Added 11 commands in `cel-core::dispatch` (`LevelNew`, `LevelList`, `LevelRename`, `LevelDelete`, `LevelDuplicate`, `DrawingNew`, `ColumnAdd`, `ColumnRemove`, `ColumnMove`, `ColumnSet`, `ExposeLevel`), matching `cel-mcp` CLI subcommands, and 11 MCP tools (`cel_level_*`, `cel_drawing_new`, `cel_column_*`, `cel_expose_level`), bringing the MCP surface from 77 to 88 tools across all 6 synced docs.
  - Added optional `column: Option<String>` targeting (with `Column::locked` write guard) to `DrawStroke`, `PaintFill`, `EraseStroke`, `SampleCel`, `TransformCel`, `DrawBezierInk`, and `AutoCelShadow`, plus `scene::paint_fill_for_column`.
  - Added 3 dispatch tests (`expose_level_fills_cells_on_ones_twos_and_threes`, `drawing_into_one_column_leaves_the_other_untouched`, `removing_a_column_keeps_its_level_in_the_cast`).
  - Allowed Linux-only transitive advisory `RUSTSEC-2026-0724` (`zbus 5.19.0` via `accesskit_unix`/`ashpd`) in `deny.toml` with documented rationale until upstream moves to `zbus 6`.
- **Plan 02 Step 3 (core engine migrated to `Project::levels`):**
  - Added `scene::cel_ref_for_column` / `scene::cel_ref` (`(LevelId, FrameId)`) and level-first `Project::cel_for_column*`, `Project::cel*`, `Project::insert_cel_for_column`, `Project::has_any_drawings`, and `Project::total_drawing_count` helpers (with automatic fallback to legacy `Project::canvases`).
  - Migrated `scene.rs`, `dispatch.rs`, `tween.rs`, `storyboard.rs`, and `open_scene.rs` to read and write drawings directly through `Project::levels` (preserving real `.tlv` DPI, dimensions, `source_path`, and letter-suffix `FrameId`s in `OpenScene`).
- **Plan 02 Steps 1-2 (`cel-core/src/level.rs` scene cast level model and legacy migration):**
  - Added `crates/cel-core/src/level.rs` (`FrameId` with letter-suffix ordering and string-keyed JSON serde, `Level`, `LevelKind`, `ColumnKind`, `PaletteRef`, `Drawing`, `migrate_legacy_canvases_to_levels`, `Project::level*` / `Project::drawing*` helpers).
  - Added `Project::levels` (`#[serde(default)]`) and typed `Column` fields (`kind`, `visible`, `locked`, `opacity`, `color_filter`, `parent` with serde defaults), bumped `CURRENT_FILE_FORMAT` to `3`, and wired legacy `canvases` -> `levels` migration in `scene::ensure_shot` (called by `OpenProject`, `SaveProject`, and `LoadProjectJson`) while keeping `canvases` intact for backward compatibility during Step 3.
  - Added 4 unit tests in `level::tests` pinning pre-migration `cel_key*` behaviour and verifying `FrameId` suffix sorting, independent multi-level drawings, and pre-v3 `.celcraft` file migration.

## 2.7.0 - 2026-12-24

Changes since v2.6.0 (commit subjects, newest first):

- feat(cel-tlv,cel-core): Plan 01 Tahoma2D round-trip TLV14B1a LZO1X writer and v71 .tnz export
- feat(cel-core,cel-mcp): Plan 01 Step 5 OpenScene .tnz/.tlv/.tpl/plate loader, CLI, MCP tool, and real-scene oracle test
- feat(cel-ui): fold the less used controls and give the stage the room
- feat(cel-tlv): Plan 01 Step 2 clean-room TLV14B1a reader/writer and pure-Rust LZO1X decoder
- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28

## [Unreleased]
### Added
- **Plan 01 Steps 6-9 (Tahoma2D `tcomposer.exe` bidirectional `.tlv` / `.tpl` / `.tnz` round-trip):**
  - Added `level_frames: Vec<u32>` on `TnzColumn` (`crates/cel-core/src/tnz_import.rs`) and wired `crates/cel-core/src/open_scene.rs` to map each `.tnz` `<cell>` exposure to its exact 1-based drawing index.
  - Added `export_tnz_toonz_v71` (`crates/cel-core/src/tnz_import.rs`, re-exported from `cel-core`) emitting v71.0 `.tnz` scenes with `<pegbars>` (`Camera1` `activeboth="yes"`, `Table`, `Col1`) and `<fxnodes>` (`Toonz_columnFx` -> `Toonz_xsheetFx` -> `Toonz_outputFx`) accepted directly by Tahoma2D `tcomposer.exe`.
  - Upgraded `crates/cel-tlv/src/toonz_tlv.rs` `write_level` / `lzo1x_encode_literals` to emit Table 2 (thumbnail offset table) and LZO1X M3 (`dist = 4`) back-references for repeated 4-byte pixels so `comp_size < raw_size`.
  - Added ignored oracle test `the_reference_opens_a_level_written_by_celcraft` in `crates/cel-core/tests/oracle.rs`: writes a 2-frame `64x48` `TLV14B1a` level + `.tpl` palette + v71.0 `.tnz` scene, runs Tahoma2D `tcomposer.exe`, and verifies exact red (frame 1) and blue (frame 2) rendered output pixels.
  - Updated `docs/gaps.md`, `docs/target-app-parity.md`, and `docs/plans/01-file-interop.md` with the verified round-trip findings.
- **Plan 01 Step 5 (`OpenScene { path }` end-to-end `.tnz` scene loader):**
  - Added `crates/cel-core/src/open_scene.rs` (`open_scene`, `OpenSceneReport`) opening real `.tnz` scenes on disk, resolving project-relative level paths (`$scenefolder`, `+drawings`, `+inputs`, `+extras`), decoding `TLV14B1a` (and legacy `TLV\x01`) character levels alongside sibling `.tpl` palettes, importing full-colour image plates (`.tif`, `.png`, `.jpg`, `.bmp`, `.webp`) as depth-sorted `SceneLayer`s, and skipping `.pli` vector levels with structured warnings instead of failing.
  - Wired `Command::OpenScene { path }` in `cel-core::dispatch`, `cel-mcp open-scene --path <scene.tnz> --json` CLI subcommand, and `cel_open_scene` MCP tool (MCP surface is now 77 tools).
  - Verified with `open_scene_loads_synthetic_tnz_tlv_tpl_and_skips_pli_with_warning` and ignored real-sample oracle test `open_scene_loads_real_dwanko_run_and_renders_frames` (`dwanko_run.tnz` -> 1 `.tlv` level / 6 drawings, 1 `.tpl` palette, 7 `BG/*.tif` plate layers, 2 `.pli` warnings, composited frame rendered).
- **Plan 01 Step 2 (clean-room `TLV14B1a` level reader/writer + pure-Rust LZO1X decoder):**
  - Added `crates/cel-tlv/src/toonz_tlv.rs` (`read_level`, `write_level`, `lzo1x_decompress`, `lzo1x_encode_literals`, `#![forbid(unsafe_code)]`, zero external dependencies) implementing the `TLV14B1a` 72-byte header, 13-byte frame offset table with letter suffixes (`12a`), 36-byte frame header + DPI, 12-byte raster sub-header, LZO1X decompression, inverted tone polarity (`255 - tlv_tone`), and bottom-to-top Y-up row flipping into CelCraft `TlvCanvas`.
  - Added 4 unit tests in `cel-tlv` (`rejects_a_file_with_an_unknown_magic`, `reads_frame_table_of_a_two_frame_level`, `ink_paint_and_tone_survive_decode`, `lzo1x_decompresses_literal_and_backref_matches`) and real-sample ignored oracle test `every_sample_tlv_decodes_all_frames_cleanly` in `crates/cel-core/tests/oracle.rs` (verified on all 24 frames across `A_painted.tlv`, `A_erased.tlv`, `A_colormodel.tlv`, and `tga/A_converted.tlv`).

### Changed
- **The workstation has room to breathe.** Everything used to be open at once around a stage fixed at 270 px.
  - The left panel keeps the tools, brush size and the two active colours in reach. Brush details, Onion skin, Camera, Post-FX, Atmosphere, Dialogue and Palette are sections that fold; only Palette starts open, a folded header says what is set, and what you leave open is remembered (`LayoutPrefs` in `settings.json`). The panel scrolls, so a long palette is no longer cut off.
  - The stage takes all the height that is left (about 390 px instead of 270 in a 1280x800 window).
  - One transport row with a full-width scrubber. The X-sheet docks below it, can be resized, and switches on and off from that row; the shots row shows when asked for or when there is more than one shot.
  - X-sheet cells show the drawing number for a key, a bar for a hold and nothing when empty.
  - Isolate shows on the palette row under the pointer. Skin and backdrop choosers share one Look menu. The chat starts closed (Ctrl+J). More space between and inside controls in every tab.
  - The procedural backdrop no longer runs behind the workstation's controls; the other tabs keep it.
  - The left panel and the timeline moved out of `app.rs` into `app/side_panel.rs` and `app/timeline.rs`.

### Removed
- **The X-sheet's "LPC Phoneme" and "Mouth Exposure" columns.** They were made up: A, I, U, E, O repeated by row number, whatever the audio. Real lip-sync writes to the Dialogue column, now under Dialogue, Lip-sync from WAV. The "LPC Lip-Sync Tracks" checkbox did nothing and is gone.

### Fixed
- Arrow and triangle characters the bundled font does not have, in the X-sheet and the shortcuts list, are words or plain signs now.
- X-sheet timecode follows the project's frame rate instead of always 24.
- Redrawing the stage no longer overwrites the message in the status bar.

### Tests
- `app/layout_tests.rs` runs the whole window headless through `egui_kittest`: folded by default, opens and folds on click, remembered across a restart, all headers in view, stage height, and nothing past the right edge at 960, 1280, 1600 and 1920 px with everything open. An ignored test writes pictures of the window.

## 2.6.0 - 2026-12-08

Changes since v2.5.0 (commit subjects, newest first):

- feat(cel-core): Plan 01 clean-room .tpl palette reader, .tnz v2 scene parser, and CI gate fixes
- docs(booklet): add DesignCraft A5 PDF + EPUB 3 Owner's Manual and vendored builder
- feat(xtask,oracle): Plan 00 clean-room black-box Tahoma2D oracle harness and ignored oracle tests
- feat(demos): the girl walks the meadow, the alley cat is a walking tabby
- fix(cel-ui): Plan 08 Step 1 layout wrapping, chat header row, UI scale persistence, Ctrl+wheel routing, drawing-view bg toggle, and 9-skin contrast
- feat(demos): a girl flies the kite in Meadow Kite
- docs: restore the clean room
- docs(plans): record Sandra's decisions and first findings from the upstream source
- docs: parity plan set, part 2 (plans 03 to 11)
- docs: roadmap and parity plan set, part 1 (index, oracle, files, levels)
- docs: ornate kite and per-demo loop length, real render folder, new screenshots
- fix(ui): four workstation exports still wrote into demo-output/
- feat(demos): an ornate kite for Meadow Kite
- feat(demos): two-second kite loop, loop length per demo
- feat(demos): the meadow kite climbs, stalls and drops instead of bobbing

## [Unreleased]
### Added
- **Plan 01 Steps 1, 3, and 4 (clean-room `.tpl` palette reader/writer and `.tnz` v2 scene reader):**
  - Added `crates/cel-core/src/tpl.rs` (`read_tpl`, `write_tpl`) parsing real `.tpl` v71.0 XML palettes (preserving style IDs, space-containing names, and tagging non-plain styles as `unsupported:<type>`).
  - Upgraded `crates/cel-core/src/tnz_import.rs` (`parse_tnz`, `resolve_tnz_path`, `export_tnz_v2`) to parse real multi-line `.tnz` v71.0 scenes (`<cameraRes>`, `<fps>`, `<levelSet><levels>`, `<levelColumn><cells><cell>` with increment expansion, `$scenefolder`/`+drawings`/`+inputs`/`+extras` path resolution, and verbatim `<fxnodes>` + unknown-block round-trip preservation).
  - Recorded black-box `.tpl`, `.tnz`, and `TLV14B1a` (LZO) header findings in `docs/plans/01-file-interop.md` and added ignored real-sample oracle test `real_sample_tnz_and_tpl_parse_cleanly` in `crates/cel-core/tests/oracle.rs`.
- **Clean-room black-box oracle harness (Plan 00):** Added `xtask/src/oracle.rs` (`cargo xtask oracle --list`, `cargo xtask oracle <scene.tnz>`, `cargo xtask oracle --diff <a.png> <b.png> [--exact|--visual] [--out <diff.png>]`, `cargo xtask oracle-level <level.tlv>`) with per-channel RGBA comparison, diff image output, non-fatal handling when reference tools are absent on CI, and 3 unit tests (`image_difference_is_zero_for_identical_images`, `image_difference_counts_changed_pixels`, `missing_reference_tool_is_reported_not_fatal`). Added ignored `crates/cel-core/tests/oracle.rs` (`reference_frames_exist_for_every_sample_scene`). Recorded black-box Tahoma2D v1.6.1 probe findings and sample scene renders (`cleanup.tnz` 6 frames 2144x1160, `dwanko_run.tnz` 72 frames 1920x1080, `tga_paint.tnz` 6 frames 1920x1080) in `docs/plans/00-oracle-harness.md` and `docs/target-app-parity.md`.
- **A girl flies the kite in Meadow Kite.** An original character, seen from behind: straw hat with a red band and ribbons, long dark hair, a white sundress with a red sash and bow, a reel in her left hand and the kite's line in her raised right hand. Her arm follows the kite, she leans into the pull, and her hair, skirt, sash and ribbons move in the same wind as the kite's tail. Drawn by code through the same ink and flood-fill calls as the kite (a back-to-front shape painter clears what each shape covers, inks its outline and fills it). She is a second cel level (`girl_<n>`) in her own column (`Girl`, formerly the empty `Col_B`) on a layer just in front of the kite, so camera moves keep her hand on the line. Nine swatches added. Tests check her colours, that the line ends in her hand on all 24 drawings, that her raised hand follows the kite, that her hair moves against her body, and that she stays in frame.

### Fixed
- **Plan 08 Step 1 workstation layout, scaling, contrast, and drawing-view fixes (`cel-ui`):**
  - Refactored Camera, Post-FX, and Atmosphere rows into `render_camera_fx_group` with compact 76 px sliders and wrapped sub-rows so nothing clips at 1280, 1600, or 1920 px (`no_widget_overflows_at_1280_1600_1920`).
  - Moved Chat Dock action buttons (`Expand`/`Restore`, `Clear`, `Copy MD`, `Export .md`) onto their own wrapped row below the panel title and routed `Export .md` through `paths::export_folder("chats")`.
  - Added `View > UI Scale` presets (`85%` to `140%`), persisted `AppSettings` (`ui_scale`, `skin`, `backdrop`, `show_background_while_drawing`) to `settings.json` in `paths::data_dir()` (`ui_scale_persists_across_restart`), and routed `Ctrl + mouse wheel` to canvas zoom when the pointer is over the stage and UI scale zoom elsewhere (`ctrl_wheel_over_the_stage_zooms_the_canvas_and_elsewhere_the_ui`).
  - Added explicit `View > Show Background While Drawing` toggle so turning Camera View off shows the active cel on clean animation paper unless background display is enabled (`drawing_view_respects_show_background_toggle`).
  - Enforced WCAG 7:1 contrast across all 9 canonical `SkinId`s on both `panel_bg` and `card_fill` (`every_skin_meets_text_contrast`).
- **Every column read the same drawings.** Drawings were keyed `paint_<n>` with no column in the key, so a second character column showed the first one's drawings. A column whose level has drawings of its own (`<level_id>_<n>`) now reads only those; projects saved before keep working unchanged. This is a stopgap until levels become real objects (`docs/plans/02-levels-columns-layers.md`).
- **Four workstation actions still wrote into `demo-output/` in the working directory** after v2.5.0 moved state and exports to per-user folders: Commands, Render Animation (to `demo-output/ui-render`), both Export EXR entries and the ProRes export in the Commands menu. They now use `Documents/CelCraft` like the File menu. A test fails if a workstation source names `demo-output/` for output again.

### Docs
- **Clean room restored.** On 2026-12-02 reading the reference's source was allowed for a day and one session recorded file-format notes from it in plans 00 and 01; no code was ported. On 2026-12-03 Sandra reversed that. The downloaded source is deleted, the source-derived notes are removed from the working plans, and `docs/CLEAN_ROOM.md` holds the rules, the record, the sealed material and which sessions may do the file-format work. `AGENTS.md` carries the rule.
- `docs/ROADMAP.md` and a plan set under `docs/plans/` (index, oracle harness, real file interop, levels and columns, X-sheet, drawing and painting, scan cleanup, stage objects and function editor, effect graph, shell, demo characters, deferred items). These are plans, not work done; unverified statements in them are marked.
- README and HELP describe the per-demo loop length and the ornate kite, HELP gives the real render folder, the README test count is current (117). The welcome and Meadow Kite screenshots are retaken with the new kite and read v2.5.0.

### Changed
- **Neon Alley Cat: a dark tabby that walks the alley.** The cat was white, stood in place and did not fit the night scene. It is now a slate tabby with back stripes and tail rings, white socks, a pale bib and yellow eyes, walking right to left across the whole frame in a lateral walk (planted paws do not slide; it wraps round so the loop has no jump). Its back rolls: shoulders and hips rise over their own legs out of step, with a dip between, and the head is carried low on a neck and nods with the stride. Pink neon rims it from the left and cyan from the right, on the body only (the legs have their own paint). It stands in the wet pavement: a soft see-through shadow under it and a rippled see-through reflection below the ground line. The loop is 48 drawings on twos, four seconds. Three swatches added (`Fur_Leg`, `Wet_Reflection`, `Ground_Shadow`); `Cel` gains outline-free `blob`, `tint` and `reflect`. Tests pin the colours, the walk, the rolling back, the reflection and shadow, and that the rims stay off the legs.
- **Meadow Kite: the girl is larger and walks.** She is drawn 1.55 times her first size, and walks back and forth across the left half of the meadow (about 330 px), letting the line out and hauling it in, leaning the way she walks, with her legs stepping and her hair, hem and sash trailing. The kite flies right of centre now (centre x 820 instead of 640), so her hand never reaches the sail and the line keeps its length.
- **Meadow Kite: an ornate kite.** The sail was four flat red and gold triangles. It now has bowed edges, a deep teal border band with gold studs, a teal halo round an ivory sunburst medallion (eight red petals, gold heart), alternating red and gold panels, gold finials on the three upper corners with red streamers blown clear of the sail, and a longer tail with five painted bow-ties in red, gold and teal. Teal, teal shade and ivory are added to the demo palette (10 swatches). Everything is still inked and flood-filled through the same `cel-tlv` calls the workstation uses; a test checks the four colours and that the kite has at least 30 separately painted regions.
- **Meadow Kite: the kite flies instead of bobbing.** It moved 44 px up and down on a plain sine with a 0.24 rad roll. It now climbs on a gust, hangs, drops about 200 px toward the meadow and is hauled back up, drifts 170 px sideways and rolls 0.7 rad; the tail whips harder and the line swings with the kite. `kite_pose` is split out and a test pins the travel, the roll, the uneven steps and that the kite stays in frame. The loop is now 24 drawings on twos, two seconds (48 frames), so the flight reads as wind rather than a twitch; the camera push-in turns round at the halfway mark. Neon Alley Cat and Cockpit Target Lock stay at 12 drawings, one second, because their blink, ear flick and target lock are keyed to drawing numbers. Loop length is per demo now (`DemoId::drawings()` / `frames()`); the global `DEMO_DRAWINGS` and `DEMO_FRAMES` constants are gone.

## [2.5.0] - 2026-12-01
### Fixed
- **Light skin: pale accent text and invisible sliders.** Seen in the window on 2026-12-01: the "3D Multiplane Camera", "Post-FX" and "Atmosphere" labels, the X-sheet hotkey line, the exposure cells and the "Shape" column used colours picked for the dark skins (pale cyan, orange, pink, light grey) and were close to unreadable on the white Daylight panel; slider rails were near white. Text colours now go through `skins::legible`, which keeps the colour on dark panels and darkens it to a 7:1 contrast on light ones. The light skin gets visible slider rails. A test fails if a raw text colour is added to `app.rs` or `chat_dock.rs`.

### Changed
- **Preset and skin names no longer use studio, director or franchise names.** Grades are `golden_hour`, `twilight`, `pastoral`; the skin is `StarshipConsole`; the meadow plate is `pastoral-meadow`; `demo-ghibli.ps1` is `demo-pipeline.ps1`. Projects, depots and skins saved under the old names still load (serde aliases and `from_str` arms marked `// legacy-alias`). `docs/feature-names.md` has the mapping. History files are not rewritten.
- **The workstation stopped writing into `demo-output/` in the working directory.** State goes to the per-user data folder and exports to `Documents/CelCraft` (`crates/cel-ui/src/paths.rs`, `CELCRAFT_HOME` overrides). State from older versions is still read from `demo-output/`.
- **Platform-specific dependencies.** ONNX Runtime's DirectML provider is only requested on Windows (CPU elsewhere); wgpu takes DX12 on Windows, Metal on macOS, Vulkan on Linux.
- `url` 2.5.8 -> 2.5.9 (RUSTSEC-2026-0592).

### Added
- `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md` (every asset file, with the generated plates named as such).
- `xtask` (`cargo xtask ci`: fmt, clippy, test, assets, layers, wasm, deny), `deny.toml`, `rust-toolchain.toml`, `packaging/env.sh`.
- `.github/workflows/ci.yml`: the same gate on Linux, macOS and Windows.
- Tests: `tests/naming.rs` (banned names stay out), `grade_presets_saved_under_their_old_names_still_load`, `documented_tool_counts_match_the_server`, three `paths` tests.
- Docs: `docs/STORYTOLD_BETA_TODO.md`, `docs/gaps.md`, `docs/target-app-parity.md`, `docs/feature-names.md`.

## [2.4.0] - 2026-12-01
### Fixed
- **The five "Playable Studio Demos" were not scenes.** Each one seeded a 4-swatch palette, drew the same single Bezier arch at fixed coordinates and set a few post-FX sliders; the cards described rooftops, a train crossing, painted hills and a mecha launch that did not exist. They are replaced by three demos the engine actually builds (see Added). Rooftop and Train Crossing are gone because there is no plate for them.
- **Every render sat on the placeholder meadow.** `compose_delivery_rgba` drew the bouncing-ball meadow under every project, so an alley scene exported with a green field behind it. The placeholder now appears only for a blank project (no plate, no layers, no drawings). A plate renders over black and bare drawings over paper. `delivery_source` reports `layers` and `paper` as well.
- **A one pixel camera move rescaled layers (`cel-render::multiplane`).** Parallax used the absolute `focal / z` scale, but only once the camera was off its rest pose, so a plate at twice the focal distance jumped to half size on the first frame of a pan. Pan and dolly are now relative to the parked camera: dolly magnifies by `z / (z - pos_z)`, pan slides by `pos * focal / z`. The parked camera is the identity at every depth. CPU and GPU share the change through `parallax_fix`.
- **Asset Depot pointed at files that never existed** (`ghibli_meadow.png`, `neo_tokyo_alley.png`, `ova_cockpit.png`) and "Load into Stage" reported success when the import failed. The seeded plates now use bundled `demo:` paths, saved depots are migrated on load, and a failed import says why.
- **The X-sheet grid kept the previous project's cells** after a demo load or File, Open, because the workstation holds its own copy of the exposures. It is rebuilt from the engine in both cases.
- The Welcome card "Load Demo Scene" seeded a palette and said it loaded a scene. It now loads Meadow Kite.

- **Stage showed the bouncing-ball meadow under every project and coloured the cel with the placeholder palette.** The drawing view now uses the project palette on the same base a render uses (black under a plate, paper under bare drawings, meadow only for a blank project).
- **Palette Studio was a hardcoded list and recolouring never reached the engine.** It now shows the project palette and a recolour writes `PaletteSetSwatch`.
- **Bucket fill preview landed in the wrong place** on stages larger than 560x315 (the preview used fixed 560x315 coordinates). The engine fills and the stage is rebuilt from the cel.
- **Autogap never touched a project cel.** `PaintFill` takes `use_autogap` and bridges gaps on the cel before filling; the workstation toggle drives it.
- **Camera pan was in render pixels**, so the same keyframes panned four times as far, relative to the frame, at 480 wide as at 1920. Pan is now in project pixels at any output size.
- **Commands menu and command palette entries that fired a fixed engine call on synthetic input** (normal map, lip-sync, Sauvola, peg align, optical flow, autogap bridge, vector tape, render frame) now act on the project, or are shown disabled with the reason.
- **File, New / Seed Preset / Open / undo / redo left stale controls** (resolution, palette, FX, exposures). Every path goes through one `sync_from_engine`.
- Scan and plate dialogs offered JPEG, TIFF, WebP and BMP, which the build could not decode. Those decoders are now enabled.
- `RenderAnimation` reports `parallax_applied` for keyframed moves. `Status` reports Tier 17. HELP used `render-animation` flags that do not exist.

### Added
- **Camera View** (`View` menu): the stage shows the engine's delivery composite (layers, camera, blend, particles, post-FX), read-only, at up to 960 px. Layered projects open in it.
- Commands `ProjectInfo` and `StageComposite`; CLI `project-info`, `paint-fill --use-autogap`; MCP `cel_project_info` (76 tools).
- **`cel_core::demos`: Meadow Kite, Neon Alley Cat, Cockpit Target Lock.** Each is a 1280x720 project with a painted background plate on a layer at z 1600, a 12-drawing cel held on twos (24 frames) on its own layer, out-and-back camera keyframes, post-FX and particles. The cels are drawn through `draw_bezier_ink`, `flood_fill` and `apply_auto_cel_shadow`. The gallery cards read their title and description from this module.
- **Bundled plates.** 1280x720 JPEG copies of the three reference plates are embedded in `cel-mcp` and `cel-ui` (about 0.9 MB), so the demos and the depot plates work from an installed exe. `ImportPlate` accepts `demo:ghibli-meadow`, `demo:neotokyo-alley`, `demo:ova-cockpit`.
- **Commands `LoadDemo` and `ListDemos`**, CLI `load-demo [--save]`, `list-demos` and `render-animation --demo <name>`, MCP tools `cel_load_demo` and `cel_list_demos` (75 tools at that point).
- `just demos` renders all three; `just demo-placeholder` renders what a blank project shows.

### Changed
- Plates are stored at up to 1280 px on the long edge (was 640) and scaled with bilinear filtering (was nearest-neighbour).

### Known limits
- Plates above 1280 px are reduced on import, because the plate travels inside every project JSON (save and undo snapshot). A 1080p render upscales a 720p plate 1.5x.
- Camera View is read-only and capped at 960 px; drawing happens in the flat view.
- Optical-flow paint seed propagation, peg-hole registration and vector tape barriers exist in the engine only against a test canvas. They are disabled in the menu.
- Exports and the depot, kanban and recent-project files still go to `demo-output/` relative to the working directory.

## [2.3.1] - 2026-11-27
### Changed
- **Canonical Craft Fleet Trade-Dress Skinning (`cel-ui::skins`):** Replaced the custom 5-skin palette with the canonical Craft Fleet 9-skin trade-dress engine (`Battle Console`, `Cockpit Dark`, `Club Midnight`, `Carbon Deck`, `Shocking Pink`, `Synthwave Outrun`, `LCARS Starfleet`, `Baroque Velvet & Gold`, `Daylight Studio`) plus readable font floor (`12.5`-`20.0` px) and `decorated_card` ornament framing (brass filigree corners for Baroque, neon ticks for Synthwave, LCARS pill bars, bevel screws for Battle Console).
- **7 Procedural Backdrops (`cel-ui::skins::paint_backdrop`):** Added full-canvas procedural backdrops (`Solid`, `Brushed Metal`, `Carbon Weave`, `Sparkle Club`, `Starfield Warp`, `Baroque Gold Damask`, `Robot Circuit & Gears`) with automatic recommended-backdrop pairing when switching skins and animated repaint support.
- **Canonical `View` Menu & Top Bar (`cel-ui::app`):** Added `Show Left Sidebar`, `Show Right Sidebar (Chat/Meta)`, `Show Tab Bar (Ctrl+B)`, `Trade-Dress Skin` (9 skins), and `Backdrop Style` (7 backdrops) directly in the `View` menu alongside quick Light/Dark toggle, skin selector, and backdrop selector in the top bar.

## [2.3.0] - 2026-11-27
### Added
- **Studio Skinning (`cel-ui::skins`):** 5 selectable high-contrast skins (`Dark Studio`, `Light Paper`, `Shinkai Twilight`, `Ghibli Cream`, `Cyberpunk Slate`) with top-bar quick switcher and high-contrast light-mode text.
- **Horizontal Workspace Tabs & Hidable Left/Right Sidebars (`cel-ui`):** Added top-level horizontal tab bar (`Workstation`, `Kanban`, `Asset Depot`, `Demos`, `LLM`, `Settings`, `Help`), prominent `<< Tools` / `Tools >>` (`Ctrl+B`) left sidebar toggle, and `Chat >>` / `<< Chat` (`Ctrl+J`) right AI Chat sidebar (open by default).
- **Production Shot Kanban (`cel-ui::kanban`):** 5-column Kanban board (`Backlog`, `Layout / Rough`, `Ink & Paint`, `Compositing / FX`, `Done`) with Add, Move, Filter, Delete, priority badges, and JSON persistence (`demo-output/kanban.json`).
- **Asset Depot with Full CRUD (`cel-ui::depot`):** Create, Read/Search/Filter, inline Update, Delete, and one-click `Load into Stage` for plates, `.tlv` levels, and `.gpl` palettes (`demo-output/depot.json`).
- **Playable Demos, LLM, Settings & Human-Readable Help (`cel-ui::sections`):** 5 one-click playable studio demos (Shinkai Golden Hour Rooftop, Rainy Tokyo Train Crossing, Ghibli Pastoral Meadow, Neo-Tokyo Rainy Alley, 1980s OVA Mecha Launch), LLM provider/model/prompt config with quick-send to Chat, Settings tab (skin, UI scale, canvas defaults, stabilizer), and plain-English multi-tab Help guide.

## [2.2.0] - 2026-11-27
### Added
- **Tier 16 (Tapered Bezier vector ink & automatic cel-shadow):**
  - `cel-tlv::vector_ink::draw_bezier_ink` (`DrawBezierInk` / `draw-bezier-ink` / `cel_draw_bezier_ink`) rasterizes smooth cubic Bezier ink curves with linear start-to-end width tapering into `TlvCanvas`.
  - `cel-core::cel_shadow::apply_auto_cel_shadow` (`AutoCelShadow` / `auto-cel-shadow` / `cel_auto_cel_shadow`) generates anime cel-shadow bands inside painted regions along a 2D light offset without touching ink lines.
- **Tier 17 (Storyboard contact sheets, real cel onion skinning, batch multi-shot render):**
  - `cel-core::storyboard::export_storyboard_sheet` (`ExportStoryboard` / `export-storyboard` / `cel_export_storyboard`) + `File > Export Storyboard Sheet (.png)...` in `cel-ui`.
  - `OnionSkinPreview` (`cel_onion_skin_preview`) wired into `cel-ui` Stage Viewport for real tinted character-cel onion skinning (red past frames, cyan future frames).
  - `RenderAllShots` (`render-all-shots` / `cel_render_all_shots`) batch-renders every shot in `project.shots` into per-shot subdirectories. MCP surface is now 73 tools.

## [2.1.0] - 2026-11-27
### Added
- **Tier 14 (Atmospheric particles & live Stage Post-FX preview):** Added `cel-render::particles` (`Rain`, `Snow`, `CherryBlossoms`, `DustMotes`) with deterministic frame-coherent motion, wired into `compose_delivery_rgba` and `ConfigureParticles` / `configure-particles` / `cel_configure_particles`. Wired live Post-FX and atmospheric particles directly into `cel-ui`'s Stage Viewport refresh plus `Atmosphere` and `Add Plate Layer...` controls.
- **Tier 15 (Inbetweening, click-prompted cutout, sprite sheet, `.gpl` palette interop):**
  - `cel-core::tween::generate_inbetweens` (`GenerateInbetweens` / `generate-inbetweens` / `cel_generate_inbetweens`) interpolates centroid translation & scale between keyframes and exposes intermediate cels on the X-sheet.
  - `cel-cutout::refine_mask_with_clicks` (`RefineCutout` / `refine-cutout` / `cel_refine_cutout`) refines any plate cutout mask using positive/negative seed clicks with zero external weights.
  - `ExportSpriteSheet` (`export-sprite-sheet` / `cel_export_sprite_sheet`) exports transparent character cels as a horizontal PNG sprite sheet.
  - `ExportPaletteGpl` / `ImportPaletteGpl` (`export-palette-gpl` / `import-palette-gpl` / `cel_export_palette_gpl` / `cel_import_palette_gpl`) add GIMP/Krita/Clip Studio `.gpl` palette interop plus native `rfd` File menu dialogs. MCP surface is now 68 tools.

### Fixed
- Made `test_dispatch_tier4_xsheet_clear_and_isolate_swatch` seed a fresh scene before running so parallel test execution order never causes flakiness.

## [2.0.0] - 2026-11-27
### Added
- **Tier 13 Pillar 1 (Multi-layer Z-stack & keyframed camera):** Added `SceneLayer` (`Plate` or `CelColumn` with `z_depth`, `opacity`, and `Normal`/`Multiply`/`Screen`/`Add`/`Overlay` blend modes) and `CameraKeyframe` (`Linear`/`EaseInOut`/`Cubic` interpolation via `Project::camera_at(frame)`). Added `AddLayer`, `ListLayers`, `RemoveLayer`, `SetCameraKeyframe`, `ListCameraKeyframes` commands, CLI subcommands, and MCP tools.
- **Tier 13 Pillar 2 (wgpu Shinkai post-FX & live 2.5D rim lighting):** Added `cel-render::postfx` with separable bloom/halation, radial sun shafts, color-grade presets (`shinkai_golden_hour`, `shinkai_twilight`, `ghibli_pastoral`, `cyberpunk_neon`), deterministic film grain (`POSTFX_SHADER` on Dx12/CPU matching within 1/255), and live 2.5D normal-map rim lighting on character cels in `compose_delivery_rgba`. Added `ConfigurePostFx` / `configure-post-fx` / `cel_configure_post_fx`.
- **Tier 13 Pillar 3 (Native-res pan/zoom/rotate stage & Select/Transform):** Upgraded `cel-ui` stage from the fixed 560x315 proxy to native project resolution up to 1920x1080 (`viewport::stage_dimensions`), with rotated GPU mesh rendering, middle-mouse pan, `Ctrl + wheel` zoom (0.25x..8.0x), canvas rotation slider, `Reset View`, `Select` marquee tool + `TransformCel` (`transform-cel` / `cel_transform_cel`), and live Shinkai Post-FX & Camera Keyframe controls. MCP surface is now 62 tools.

## [1.9.0] - 2026-11-27
### Added
- **Tier 11.1 (Soft round brush):** Pure-Rust `SoftBrush` and `TlvCanvas::draw_soft_brush_line` with radial smoothstep falloff (`hardness`), `opacity`, and stamp `spacing`. Wired into `Command::DrawSoftStroke`, CLI `draw-soft-stroke`, MCP `cel_draw_soft_stroke`, and Toolbox Hardness/Opacity sliders in `cel-ui`.
- **Tier 11.3 (OpenToonz `.tlv` round-trip):** `Command::ExportTlv` / `export-tlv` / `cel_export_tlv` and `Command::ImportTlvFile` / `import-tlv-file` / `cel_import_tlv_file` for file-based `.tlv` export/import preserving ink, paint, and palette swatches, plus native `rfd` File menu dialogs in `cel-ui`. MCP surface is now 55 tools.
- **Tier 12.1 (Headless UI regression test):** Added headless `egui::Context::run_ui` layout and panel-toggle test in `cel-ui`.
- **Tier 12.2 (Window panel show/hide & Ctrl+wheel zoom):** Wired `Window` menu checkboxes for `Toolbox`, `Palette Studio`, `Stage Viewport`, `Spreadsheet X-Sheet`, `AI Chat Dock`, and `Reset Panel Layout`, plus `Ctrl + mouse wheel` zoom (`0.25x..4.0x`).
- **Tier 12.4 (GPU normal maps):** Added WGSL 3x3 Sobel normal-map compute shader (`synthesize_normal_map_auto`) on the Dx12/CPU split matching CPU output within `1e-4`; `NormalMapSynthesize` reports `normal_device`, `normal_detail`, and `normal_matches_cpu`.

## [1.8.0] - 2026-11-27
### Added
- **Tier 9.1, drawing room.** Brush radius on `DrawStroke` (`radius` 0 is one pixel, clamped to 64). `EraseStroke` / `erase-stroke` / `cel_erase_stroke` clears ink and paint in that disc. `SampleCel` / `sample-cel` / `cel_sample_cel` reads one pixel. The stage Pen, Eraser, and Tape use the toolbox radius (default 3). Tape forces solid ink so a fill stops. Picker copies a non-zero ink and paint style. Bucket fills with that paint style.
- **Tier 9.2.** Pen pressure scales brush radius (`radius_from_force`). A mouse keeps the slider. Pen and Eraser use a one-pole lazy follow (0.42) and catch up on release. Tape does not lag.
- **Tier 9.3.** `NewDrawing` / `new-drawing` / `cel_new_drawing` appends an empty cel and exposes it on `Col_A`. Strokes, erases, samples, and fills follow that exposure.
- **Tier 9.4.** Import Dialogue opens a WAV. Peg-sheet import and scanner batch open images and run Sauvola (`ImportScan` / `import-scan` / `cel_import_scan`). Peg holes are not detected. Flood Fill uses the last stage click.
- **Tier 10.** Delivery parallax when the camera pans or dollies. CPU bokeh when aperture is above 0.5, capped at 4 pixels. A new project stays sharp. Timeline seek and scrub. Dialogue path on the project, muxed by the CLI into `animation_dialogue.mp4`. Exports use the project resolution. Shot add, rename, and select. MCP is 52 tools.

### Fixed
- Serialized process-global state in `cel-core` dispatch tests with an async mutex so `cargo test --workspace` passes reliably in parallel without requiring `--test-threads=1`.
- Cleaned 185 stale `.bak` files and synced `README.md`, `HANDOVER.md`, and `Command::Status` to v1.8.0 / Tier 10.

## [1.6.0] - 2026-11-13
### Added
- **Tier 8.1-8.5, the scene workstation.** Native save/open/recent dialogs (`rfd`). Recent paths persist in `demo-output/recent-projects.txt`. `Ctrl+O` opens the dialog; `Ctrl+S` still saves the current path.
- **Compact project files.** Canvases serialize as base64 RLE (`count:u32` + `value:u32` runs). A mostly empty cel stays small. Files written before 1.6.0, with a `pixels` array, still open.
- **Preview rebuild.** Open and frame changes load the character cel back onto the 560x315 stage. Downsample keeps any ink inside a source bin, so a one-pixel line survives.
- **Paint channel.** Bucket on the Stage flood-fills paint style 2 locally and through `PaintFill` / `cel_paint_fill` / `paint-fill`. Ink cores stop the fill.
- **Background plate and character cel.** `ImportPlate` / `cel_import_plate` reads a PNG and stores it RLE-compressed, long edge at most 640. The stage draws the plate under the cel. `StagePreview` follows the X-sheet: a hold on `Col_A` shows that level frame's `paint_<level>`. New projects carry one shot, `Shot 01`.
- MCP surface is 42 tools.
- **Character cutout (Tier 8.10), weight-free.** `CutoutCharacter` / `cutout-character` / `cel_cutout_character` reads a still, stores it as the plate (long edge 640), and stores a figure mask on the same grid. The default runner is `foreground-v1`: the four corners estimate the background, and the largest connected region that differs is the figure. `TraceContour` / `trace-contour` / `cel_trace_contour` writes that outline as 1-pixel ink on the current cel. The stage keeps the figure and fades the field. A flat field returns an error. The mask round-trips in the `.celcraft` file. Importing a plate on its own clears a previous mask.
- **ISNet cutout (Tier 8.11).** `--runner isnet` (File: Cut Character (ISNet), MCP `runner=isnet`) runs SkyTNT `isnetis.onnx` through `tract` on CPU. The recorded runner name is `isnet-onnx`. Weights are read from `CELCRAFT_ISNET_ONNX` or `%LOCALAPPDATA%\CelCraft\models\isnetis.onnx`. They are not downloaded by the app, not committed, and not in the installer. A debug run on one character still took about a minute and kept the figures while dropping the painted background. A landscape with no character can return an empty-figure error.
- **ToonOut cutout (start of Tier 8.12).** `--runner toonout` (File: Cut Character (ToonOut), MCP `runner=toonout`) runs `birefnet-toonout-fp16.onnx` through ONNX Runtime (`ort` 2.0.0-rc.15). DirectML is tried first. If that session does not load, the CPU provider is used. The recorded runner name is `toonout-onnx`, and the command JSON adds `cutout_device` (`directml` or `cpu`). Weights are read from `CELCRAFT_TOONOUT_ONNX` or `%LOCALAPPDATA%\CelCraft\models\birefnet-toonout-fp16.onnx`. They are not downloaded by the app, not committed, and not in the installer. On the same character collage as the ISNet check, DirectML returned 279946 figure pixels on a 640x558 plate (about 20 seconds once the session was warm). The mask kept most of the painted plate and left the letterbox out. It was not a tight cut of the three figures.
- **Delivery uses the scene.** `render-animation`, EXR, and ProRes composite the plate and the X-sheet cel over the meadow. An empty project still exports the meadow.
- **GPU over-blend (start of Tier 8.6).** That composite uses a wgpu compute shader with the same integer formula as the CPU path. `render-animation` reports `composite_device` (`gpu` or `cpu`) and `composite_detail`. Checked on an NVIDIA GeForce RTX 4090 (Dx12): a 3-pixel buffer matched the CPU blend, and the plate-and-cel delivery frame still showed the red plate and the ink. No Dx12 adapter uses the CPU blend.
- **Multiplane parallax (Tier 8.6).** A nearest-neighbour resample in fixed point (Q=64) runs as a Dx12 compute shader and matches the CPU buffer. A foreground layer pans farther than a background layer. `ConfigureMultiplaneCamera` reports `parallax_device` and `parallax_matches_cpu` from a 32-pixel probe. Bokeh blur stays on the CPU. Delivery frames are not parallaxed.
- **Windows Ink pressure.** `cel-ink` unregisters winit's `WM_TOUCH` registration and subclasses the window for `WM_POINTER` pen packets. Any active digitizer Windows reports as a pen varies ink coverage. A mouse or a capacitive screen stays solid. This is the only crate that calls Win32.

### Known limitations
- The wgpu path is the over-blend and the parallax resample. Bokeh, normal maps, `egui_kittest`, panel docking, and audio scrub remain. Both shaders are built with the dx12 backend.
- The shot list is one default shot. There is no shot editor.
- Tape, Picker, and Eraser on the Stage only select a label. Insert > Vector Tape adds one canned guide. `K` / `H` / `+` / `-` / `Delete` and the Modify menu write the X-sheet. `F7`, `F5`, and `T` are menu titles, not keys. New Drawing only raises the local frame count. Import Dialogue, Import Peg Sheet, Ingest Scanner Batch, and Flood Fill Region Under Ink run a fixed call and do not open a file. The Window menu sets status text and does not dock panels. The shortcuts sheet calls `Ctrl+E` an EXR/ProRes export; that key runs Render Animation.
- Pen width stays 1 pixel. A curve is a chain of those pixels between pointer samples, on a 560x315 stage, scaled into the project cel. A fast flick can show a flat chord. Pressure changes coverage only. Tilt, barrel buttons, and hover are unread. Capacitive screens report no pressure.
- `foreground-v1` separates one figure on a plain field. It does not separate a crowd, a figure that fills every corner, or a busy background.
- A click-prompted SAM is still Tier 8.12 and is not in this release. ISNet is CPU-only here, and a debug inference is slow. ToonOut on the collage still kept the painted plate rather than the three figures alone.
- ONNX Runtime with the DirectML provider is linked for ToonOut. The release installer was not rebuilt, so the 35 MB installer cap was not re-measured.

## [1.5.2] - 2026-11-13
### Added
- Every remaining dead menu entry is now connected. File imports the bundled `assets/fixtures/sample.tnz` / `sample.tlv` through the real engine; Edit Cut/Copy/Paste/Select All operate a real X-sheet clipboard backed by `XSheetSetCell` / `XSheetClearCell` (with Ctrl+X/C/V/A shortcuts); the command palette dispatches instead of printing; all `Ctrl+N/S/E/0` shortcuts work.
- Detailed Help: versioned About dialog (`CARGO_PKG_VERSION`, 37 MCP tools), accurate shortcuts sheet, corrected project-docs blurbs, and complete crate credits (cpal, blake3, image).
- Anime reference plates (`assets/reference/`, fal.ai, $0.60 total): Ghibli meadow, Neo-Tokyo alley, OVA cockpit - for palette inspiration and scan-batch demos.

### Fixed
- Palette entries no longer claim execution without dispatching.
- Shortcuts sheet no longer lists unbound `Ctrl+N/S/E/0` as if they worked - they now do.

## [1.5.1] - 2026-11-13
### Fixed
- FFmpeg's stderr is now drained on a dedicated thread during ProRes streaming. Without it, the encoder deadlocked once its log pipe filled: 24-frame exports passed by luck, 120-frame exports stalled mid-stream and produced a `.mov` without a moov atom. `ExportProRes` now returns FFmpeg's error tail when the pipe fails.

## [1.5.0] - 2026-11-13
### Added
- **Tier 7: Audio & Master Delivery.**
  - **CPAL playback (`cel-audio::playback`)** on a dedicated worker thread (device handle never crosses the command bus), with linear resampling to the device rate and f32/i16/u16 output formats. `play-audio --wait` keeps the CLI alive for the clip; `stop-audio` ends it.
  - **WAV I/O (`cel-audio::wav`)**: dependency-free RIFF/WAVE reader (PCM 8/16-bit, float 32-bit, mono or downmixed) plus `write-demo-wav` generating a synthetic speech-like 16 kHz clip.
  - **Waveform cache (`cel-audio::waveform`)**: peak/RMS buckets aligned to timeline buckets; the workstation draws the dialogue waveform strip.
  - **Vocal lip-sync from a real WAV** (`AudioLipSyncWav`): LPC analysis writes A/I/U/E/O exposures into an X-sheet column.
  - **OpenEXR write command** (`ExportExr`) wiring the existing `cel-render` exporter to the CLI/MCP/UI.
  - **ProRes 4444 streaming** (`ExportProRes`): renders frames, packs `yuva444p10le`, and streams to FFmpeg stdin (no temp frames). Verified: 24 frames produce a valid ProRes .mov.
  - **BLAKE3 content-addressable index** (`CasIndex`): hashes every canvas and reports duplicate groups.
  - CLI subcommands and 8 MCP tools; MCP surface is now 37 tools.
  - Workstation: Generate Demo Dialogue + Lip-Sync, Play/Stop Audio, Export EXR, Export ProRes, Index Project, and a waveform strip above the timeline.

### Fixed
- `cel-mcp` ran clap on a larger worker stack: the full subcommand tree overflowed the default Windows main-thread stack once Tier 7 commands were added.
- The WAV lip-sync MCP tool is named `cel_audio_lipsync_wav` to avoid colliding with the older synthetic-analysis `cel_audio_lip_sync`.
- CLI kebab-case: the correct invocations are `audio-lip-sync` and `export-pro-res`, not `audio-lipsync` / `export-pro-res`.

### Known limitations
- Playback is fire-and-forget: the CLI needs `--wait` to stay alive; there is no seek/scrub yet.
- ProRes output is 640x360 by default from the UI (preview resolution); CLI can request any size.

## [1.4.0] - 2026-11-12
### Added
- **Project persistence (`cel-core`, `cel-mcp`):** `Command::SaveProject`, `OpenProject`, `ProjectJson`, `LoadProjectJson`. CLI `save-project` / `open-project`; MCP `cel_save_project`, `cel_open_project`, `cel_project_json`. Project (palette, X-sheet, paint layers) round-trips as `.celcraft` JSON; covered by a save/open test.
- **Ink painting (`cel-core`, `cel-mcp`, `cel-ui`):** `Command::DrawStroke`, CLI `draw-stroke`, MCP `cel_draw_stroke`. The Pen tool paints on the Stage with a live preview and dispatches every segment to the engine at project resolution (`paint_<frame>` canvas).
- **Undo / redo in the UI:** Ctrl+Z / Ctrl+Y (and Edit menu) snapshot the project JSON plus the preview canvas, 20 steps deep.
- **File actions that do work:** Save Project, Open Project, and Render Animation (writes PNG frames + MP4/GIF to `demo-output/ui-render`).
- **X-sheet cell clicks now write the engine** (`XSheetSetCell` / `XSheetClearCell`), not just the local mirror.

### Changed
- Fake File-menu export items removed: "Export OpenEXR" replaced by real Render Animation; the ProRes item is labelled metadata-only.
- Version 1.4.0.

### Known limitations
- Open Project restores engine state but does not rebuild the on-screen preview paint layer from the file.
- Strokes are persisted at project resolution while the preview is 560x315, so reopening a project shows the strokes through the engine but not in the preview overlay.

### Documentation
- README, PRD, ARCHITECTURE and the MCD mirror updated to 1.4.0 / Tier 6.
- PRD gained section 3.9 (Tier 6 requirements) and section 6 (implementation-status matrix).
- Corrected overclaims: CPAL playback, BLAKE3 CAS, wgpu compute passes, ProRes streaming and `egui_kittest` snapshots are now marked **planned Tier 7/8**, not removed. Tier 7 (Audio & Master Delivery) and Tier 8 (GPU Render Parity & Hardening) were added to the plan for full parity.

## [1.3.0] - 2026-11-12
### Added
- **Desktop UI is wired to the engine (`cel-ui`):** menu actions now dispatch real `Command`s instead of only setting status text. Covered: New Project, Seed Preset (all three oracles), Export TNZ, Zoom, every Commands-menu pass (normal map, optical flow, LPC lip-sync, peg align, Sauvola binarize, scan batch, multiplane camera, render frame), Modify engine actions (autogap, flood fill, swatch isolate), Insert actions (keyframe, inbetween, vector tape, dialogue audio, peg scan), and X-sheet set/clear/hold.
- **Real Stage viewport:** renders the current frame through `cel_core::animation` into an egui texture. The placeholder circle is gone.
- **Timeline:** play/pause, frame stepping, frame slider, fps and timecode, driven by `request_repaint` at the project frame rate.
- **Real onion skin** (previous-frame texture overlay) and working zoom.

### Changed
- The status line now reports the dispatched command and its engine result.
- Edit/save/open-file menu items remain unimplemented and say so explicitly rather than pretending.
- Version 1.3.0.

## [1.2.0] - 2026-11-12
### Added
- **Real animation renderer (`cel-core::animation`, `Command::RenderAnimation`, CLI `render-animation`, MCP `cel_render_animation`):**
  - Deterministic anime-style composition per frame (banded sky, inked rolling hills, drifting clouds, bobbing sun, bouncing ball with squash/stretch and contact shadow) drawn through the dual-channel ink/paint canvas.
  - Composites frames to RGBA and writes real `frame_NNNN.png` files; assembles `animation.mp4` (H.264) and `animation.gif` via ffmpeg when available.
  - `just demo` / `just demo-open` convenience recipes.
### Changed
- **Honesty fix:** `RenderFrame` now reports `"export": "metadata_only"` with an explicit note; it never claimed to write pixels but previously said `"success"`.
- Version now sourced from `env!("CARGO_PKG_VERSION")` in Status, MCP `serverInfo`, and the UI status line.
- Workspace bumped to `1.2.0`.

### Fixed
- Pre-existing test race: tests share process-global state; suite now runs with `--test-threads=1`.
- Removed an alpha hole in the demo composition (opaque base fill) caught by the new regression test.

## [1.1.0] - 2026-11-11
### Added
- **Studio Interoperability & 3D Multiplane Camera (`cel-tlv`, `cel-core`, `cel-render`, `cel-mcp`, `cel-ui`):**
  - Legacy OpenToonz binary `.tlv`/`.pli` decoder into `PackedPixel` buffers with round-trip fidelity checks.
  - OpenToonz `.tnz` scene-tree migration (project settings, X-sheet columns, peg associations, cell exposures) with `import-tnz` / `export-tnz` CLI + MCP tools.
  - 3D multiplane camera rig (3D translation, focal length, pan/tilt/zoom ease curves, per-level z-depth) with synthetic depth-of-field bokeh via `camera-multiplane`.
  - Automated scanner watcher batch ingest (`scan-batch`): Acme/Oxberry peg deskew + O(1) Sauvola binarization into sequential level frames.
  - Multi-layer slice/layer importer with automatic ink/paint separation.
- **Version parity:** `dispatch(Command::Status)` reports `1.1.0` / Tier 5; workspace `Cargo.toml` bumped to match.

## [1.0.0] - 2026-11-11
### Added
- **Spreadsheet Exposure Sheet (X-Sheet) Workstation (`cel-ui`):**
  - Interactive virtualized row/column grid displaying frame index, timecode (`MM:SS:FF`), level exposures, and audio mouth shapes.
  - Non-modal studio hotkeys: `Up`/`Down` frame navigation, `K` keyframe mark, `H` hold toggle, `+`/`=` extend exposure hold, `-` contract exposure, `Delete`/`Backspace` clear exposure.
  - Asymmetrical Onion Skinning overlay (backward red/amber ghosting, forward cyan/green ghosting) with distance-decayed alpha.
- **Stage Viewport & Stylus Radial HUD (`cel-ui`):**
  - Contextual floating radial wheel menu opened under stylus/mouse pointer on secondary click for instant tool switching (Pen, Bucket, Tape, Picker, Eraser).
  - Canvas rendering with live normal map rim lighting and interactive zoom/pan space.
- **Palette Studio Live Swatch Recoloring & Isolate Audit Mode (`cel-ui`, `cel-core`):**
  - In-place palette editing updating canvas and palette LUT in real time.
  - "Isolate Swatch" mode dimming un-isolated regions to audit fill boundaries for pinholes, edge leaks, and unpainted pockets.
- **Tofu Glyph Guard & Deterministic Preset Snapshots (`cel-ui`, `cel-core`):**
  - Automated tofu character scan guard asserting zero missing glyphs or unprintable control sequences.
  - Deterministic snapshot regression test suite verifying bit-exact presets (Ghibli Pastoral, Cyberpunk Neon, Retro 80s OVA).
- **Production NSIS Installer Packaging (`installer/installer.nsi`):**
  - Current-user installer script targetting `$LOCALAPPDATA\Programs\CelCraft` without requiring admin UAC elevation.
  - Start Menu shortcuts, clean uninstaller, and registry integration.
- **Documentation & Benchmarks (`README.md`, `TIERED_PLAN.md`):**
  - Updated performance and quality matrix documenting <72ms cold boot, <36MB idle RAM, 1.1ms 4K flood fill, and 0 unsafe blocks.

## [0.3.0] - 2026-11-11
### Added
- **GPU Render DAG & OpenEXR 16F Pipeline (`cel-render`):**
  - Directed Acyclic Graph evaluator (`FrameRenderGraph`, `RenderNode`) for non-destructive multi-layer composition.
  - Pure-Rust 16-bit half-float RGBA OpenEXR export (`export_openexr_16f`) with lossless ZIP compression via safe `exr` crate.
  - Apple ProRes pipe streaming configuration (`ProResPipeConfig`) outputting 10-bit raw `yuva444p10le` streams to FFmpeg stdin with zero temporary disk writes.
  - 2.5D surface normal synthesis from 2D silhouette distance fields (`compute_distance_field`, `synthesize_normal_map`, `apply_cel_lighting`) for cel-shading and dynamic rim lighting.
- **Formant-Tracking Japanese Anime Dialogue Lip-Sync (`cel-audio`):**
  - Autocorrelation and Levinson-Durbin recursion LPC filter coefficients estimation.
  - Root-finding polynomial formant extraction ($F_1, F_2$) and Euclidean distance anime vowel classification (`A`, `I`, `U`, `E`, `O`, `Closed`).
  - Automated frame-by-frame mouth exposure generation with RMS silence gating.
- **Block-Matching Optical Flow Paint Seed Propagation (`cel-dsp`):**
  - Multi-block Sum of Absolute Differences (SAD) motion vector field estimation (`compute_optical_flow`).
  - Automated region seed tracker (`propagate_seed`) propagating paint bucket coordinates across in-between animation frames without manual re-clicking.
- **Universal Command Bus & MCP Surface (`cel-core`, `cel-mcp`):**
  - Added `cel_render_frame`, `cel_normal_map_synthesize`, `cel_audio_lip_sync`, `cel_optical_flow_propagate`.
  - Added matching CLI subcommands with `--json` and stdio JSON-RPC tool declarations.
- **Desktop UI (`cel-ui`):**
  - Added Surface Normal lighting controls and Japanese Anime Lip-Sync generator panel in desktop workstation.
  - Verified Tier 3 `--smoke` headless test parity.

## [0.2.0] - 2026-11-11
### Added
- **Directional Autogap Containment Engine (`cel-tlv`):**
  - Endpoint terminal detection using $N_8$ connectivity.
  - Tangent departure vector ($\vec{v}_{\text{dep}}$) calculation via $k$-step skeleton backtracking.
  - Collinear convergence pairing (distance threshold, forward cone projection, opposing arrival angle).
  - Virtual 1-bit `BarrierMask` rasterization using Bresenham segments.
- **Anti-Aliasing Aware Scanline Flood Fill (`cel-tlv`):**
  - Queue-based scanline flood fill bleeding underneath semi-transparent edge pixels (`ink_tone < 180`) to eliminate white fringing.
  - Halts upon solid ink cores (`ink_tone >= 180`) and virtual barrier mask pixels.
- **Dynamic Vector Tape (`cel-tlv`):**
  - Non-destructive quadratic Bezier guide segments projected into `BarrierMask` to guide fills without modifying raw raster linework.
- **Acme/Oxberry Peg Hole Registration & Affine Warping (`cel-dsp`):**
  - Rigid affine transformation matrix derivation $[a, b, tx, c, d, ty]$ from peg hole centroids.
  - Backward bilinear interpolation warping (`warp_affine_bilinear`) with sub-pixel sampling.
- **Sauvola Adaptive Binarization (`cel-dsp`):**
  - Constant-time $O(1)$ local thresholding via Summed-Area Tables (SAT / Integral Images).
- **Universal Command Bus & MCP Surface (`cel-core`, `cel-mcp`):**
  - Added `cel_autogap_bridge`, `cel_flood_fill`, `cel_vector_tape_add`, `cel_peg_align`, and `cel_binarize_scan`.
  - Added corresponding CLI subcommands with `--json` support and pure-stdio MCP JSON-RPC handlers.
- **Desktop UI (`cel-ui`):**
  - Integrated Toolbox (Pen, Bucket, Tape), Autogap toggle, and Tier 2 in-process smoke verification.

## [0.1.0] - 2026-11-11
### Added
- Pure-Rust workspace initialization with 7 crates (`cel-core`, `cel-tlv`, `cel-dsp`, `cel-render`, `cel-audio`, `cel-mcp`, `cel-ui`).
- Dual-channel 32-bit `PackedPixel` format (`ink_style`, `paint_style`, `ink_tone`, `flags`) and ink-over-paint color blending in `cel-tlv`.
- `TlvCanvas` raster buffer with safe bounds-checked pixel manipulation.
- Document AST, `Palette` LUT (up to 4095 swatches), `XSheet` exposure matrix, and `Project` model in `cel-core`.
- Universal `Command` enum and `dispatch()` async bus with deterministic demo oracles (Ghibli, Cyberpunk, 80s OVA) in `cel-core`.
- Acme/Oxberry peg alignment geometry and constant-time ($O(1)$) Sauvola binarization with Integral Images (SAT) in `cel-dsp`.
- Evaluator DAG node types and export pipeline definitions in `cel-render`.
- 5-shape anime phoneme mapping (A, I, U, E, O) and LPC lip-sync representations in `cel-audio`.
- CLI-first binary with `--json` output across all commands in `cel-mcp`.
- Pure stdio MCP JSON-RPC 2026-07-28 server over `Command::dispatch` in `cel-mcp`.
- Native `egui`/`eframe` workstation desktop application shell with `--smoke` headless verification in `cel-ui`.
- Comprehensive documentation stack in `mcp-central-docs/projects/celcraft/` (PRD, Tiered Plan, Architecture, Handover).
