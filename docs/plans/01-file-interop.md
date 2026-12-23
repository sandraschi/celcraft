# Plan 01: open and save real scene, level and palette files

**Goal:** CelCraft opens a scene saved by the reference, with its levels and palettes, and renders frames that match the reference render. Then saves a scene the reference opens.

**Manual chapters:** "Managing Projects", "Setting Up a Scene", "Saving and Loading Scenes", "Importing and Exporting Scenes". **Depends on:** plan 00. **Size:** 3 to 4 sessions.

## Current state (checked 2026-12-01)

- `crates/cel-core/src/tnz_import.rs` (337 lines): `parse_tnz(&str) -> TnzScene { name, width, height, fps, levels: Vec<TnzLevel { id, name, path }>, columns: Vec<TnzColumn { level_id, exposures: Vec<(u32, u32)> }> }`, `import_tnz_to_project`, `export_project_to_tnz`. Covers a subset of the scene XML. Tested on `assets/fixtures/sample.tnz`, which was written by hand for CelCraft.
- `crates/cel-tlv/src/legacy_tlv.rs` (223 lines): `decode_tlv` / `encode_tlv` for a container with magic `TLV\x01`, little-endian dimensions, a palette and RLE runs. **This is CelCraft's own container, not the reference's level format.** `docs/gaps.md` already says interop is untested against real files; this plan is where that becomes true or false.
- Commands: `ImportTnz`, `ExportTnz`, `ImportTlv`, `ImportTlvFile`, `ExportTlv`, `ImportPaletteGpl`, `ExportPaletteGpl`.

## What the real formats are (**UNVERIFIED**, from memory; step 1 checks with real files)

- `.tnz`: XML. Root `tnz` with `framerate`, a `properties` block (camera size in inches and pixels, output settings), a `levelSet` (each level: id, name, type, path relative to the scene's `+drawings`, `+inputs`, `+extras` project folders), and an `xsheet` with `columns` (level columns hold `cell` ranges: start row, count, level id, first frame id, increment), `pegbars` or a stage-object tree (table, cameras, columns, pegs, each with keyframed channels), an `fxnodes` graph and sound columns.
- `.tlv` (painted raster level): a binary file with a text magic that names the version and compression (several generations exist), a frame offset table, and per-frame blocks holding a bounding box and compressed 32-bit pixels packing ink index, paint index and tone. Palette is a separate `.tpl` file next to the level.
- `.tpl` palette: XML. Pages of styles; each style has an id, a name, a type tag and parameters. Plain colour is one type among many (textured, special vector strokes, raster styles).
- `.pli` vector level: binary. Out of scope here (plan 11); the importer must skip such columns with a warning, not fail.
- Full-colour levels are ordinary image sequences (`name.0001.tif`, `.png`).

## Steps

1. **Collect and dissect.** From plan 00's samples pick one scene with painted raster levels, one with full-colour levels, one with camera moves. Hex-dump the first 256 bytes of each `.tlv`, save each `.tnz` and `.tpl` beside it under `demo-output/oracle/dissect/`. Write the real structure into "Findings" below, correcting the section above. If D1 is "black box", derive the format from files plus `tconverter` output; if reading source is allowed, cite file and function names.
2. **New module `cel-tlv/src/toonz_tlv.rs`** (keep `legacy_tlv.rs`; rename nothing). `pub fn read_level(bytes: &[u8]) -> Result<ToonzLevel, TlvError>` returning frames as `(frame_id, TlvCanvas)` plus the level's pixel size and DPI. Map ink index, paint index and tone into `PackedPixel` (12 bit, 12 bit, 8 bit); if the real fields are wider, fail loudly on overflow and record the limit. Compression: use an existing crate (search crates.io first; `lz4_flex` and `flate2` are the likely ones) and check the licence against `deny.toml`.
3. **Palette reader `cel-core/src/tpl.rs`.** `read_tpl(&str) -> Result<Palette, String>`: plain colour styles map to swatches with the style id as index; other style types import as their main colour with `tag = Some("unsupported:<type>")` so nothing is silently lost.
4. **Scene reader v2.** Extend `parse_tnz` in place, keeping the old fields: level type and resolved path, cell ranges with increment, column order, camera size, frame rate, the stage-object tree (store raw channels for plan 06 even before they are evaluated), fx graph kept as an opaque string for round-trip. Resolve project-relative paths (`+drawings/...`) against the scene's folder and the project root file.
5. **`OpenScene { path }` command** that loads scene, levels and palettes into a `Project`. Needs the level model from plan 02 step 2; if plan 02 is not started, do its steps 1 and 2 here first.
6. **Oracle comparison.** For each sample scene: every drawing decoded by CelCraft equals `tconverter`'s PNG for that drawing (`exact` threshold after palette lookup); every rendered frame is within the `visual` threshold of `tcomposer`'s frame for scenes without effects.
7. **Writer.** `write_level`, `write_tpl`, scene export v2. Acceptance is the reference opening the result: run `tconverter` on a level CelCraft wrote and `tcomposer` on a scene CelCraft wrote; compare with CelCraft's own render.
8. **Round-trip safety.** Opening and saving a scene must not drop what CelCraft does not understand (effects, vector columns, unknown attributes). Keep unknown XML subtrees verbatim.
9. **Docs:** `docs/gaps.md` "Files and delivery", `docs/target-app-parity.md` section 3, README status table, HELP.

## Tests to write first

- `toonz_tlv`: `rejects_a_file_with_an_unknown_magic`, `reads_frame_table_of_a_two_frame_level` (build the bytes in the test once the format is known), `ink_paint_and_tone_survive_decode`.
- `tpl`: `plain_colour_styles_become_swatches_with_their_ids`, `unsupported_style_types_are_imported_and_tagged`.
- `tnz`: `cell_ranges_with_increment_expand_to_exposures`, `project_relative_level_paths_resolve`, `unknown_elements_survive_a_round_trip`.
- Oracle (ignored without data): `every_sample_drawing_matches_the_reference_decode`, `sample_scene_frames_match_the_reference_render`, `the_reference_opens_a_level_written_by_celcraft`.

## Acceptance

Three real scenes open; drawings match exactly; frames match visually; a saved scene and level open in the reference. Numbers (scenes, drawings, worst difference) go in the handover.

## Traps

- The existing `ImportTlv*` commands must keep working on the old container; add new commands or detect by magic.
- Real levels have DPI and a canvas smaller than the camera; drawings are positioned by their bounding box. Do not assume cel size equals project size (today every canvas is project-sized).
- Frame ids can have letter suffixes (`12a`). Keep them as strings in the model.
- Several files in this plan are over the 10-file commit limit together; commit per step.

## Clean room (read before step 1)

This plan is under `docs/CLEAN_ROOM.md`. It must be executed by a **clean session**: one that has not seen the reference's source and has not read the sealed material listed there. Derive every format fact from real files, the reference's tools run as black boxes, and the manual. Record each fact below with its evidence (file, byte offset, command and output).

Do not assume that any field's meaning, byte order, row order or value polarity matches CelCraft's own `PackedPixel` or canvas. Establish each one from a file whose pixels you know: draw a known shape in the reference, save it, read the bytes, and compare with `tconverter`'s PNG of the same drawing.

Observed before any source was read (directory listing on 2026-12-01): the install folder contains `lzocompress.exe` and `lzodecompress.exe`. That suggests LZO compression somewhere in the reference; confirm from a hex dump whether levels use it. The reference LZO library is under the GPL, which this repo's licence allowlist rejects. If levels need LZO, search crates.io for a permissively licensed implementation and run `cargo deny check` before adding it. Calling the reference's helper programs is acceptable inside the oracle tests only, never in the shipped app.

## Findings

Removed on 2026-12-03 when the clean room was restored (see `docs/CLEAN_ROOM.md`, "What happened"). Start again from real files.

### From real files

Observed black-box by a clean session on 2026-12-07 from `demo-output/oracle/samples/` (`opentoonz/opentoonz_sample` commit `ff0c39d431ee68014f91d7527582c88a02fc8c04`; hex dumps saved under `demo-output/oracle/dissect/`, git-ignored):

1. **`.tpl` palette (`dwanko/A_painted.tpl`, 80 lines):**
   - XML root `<palette name="">`, `<version> 71 0 </version>`, optional `<refImgPath>`, `<styles>`, `<stylepages>`, `<shortcuts>`.
   - Each `<style>` inside `<styles>` is 0-indexed in document order: `<name...> <type_id> <r> <g> <b> <a>` (observed: style 0 `color_0 3 255 255 255 0`, style 1 `solid_line 3 42 28 12 255`, style 2 `_1 color 3 255 0 0 255` showing spaces inside style names, style 15 `scarf 3 198 75 66 255`). Type `3` is plain RGBA colour.
   - Implemented in `crates/cel-core/src/tpl.rs` (`read_tpl`, `write_tpl`).
2. **`.tnz` scene (`dwanko_run.tnz`, 2325 lines, `<tnz framecount="72" version="71.0">`):**
   - Multi-line tag bodies for `<cameraRes>` (`1920 1080`), `<fps>` (`24` under `<output name="main">`), `<path>` (`"$scenefolder\\dwanko\\A_painted.tlv"`).
   - `<levelSet><levels>` defines 10 `<level id='N'>` blocks whose bare first line is the level name, followed by `<info .../>` and `<path>`. `<folder name="Cast"><levels>` repeats self-closing `<level id='N'/>` references.
   - `<xsheet><columns>` contains `<levelColumn id='N'>` blocks with `<cells><cell> <start_row_0> <count> <level id='L'/>(<frame_id>|"-") <increment> </cell></cells>`.
   - `<fxnodes>...</fxnodes>` holds the effect graph (lines 1811..2283).
   - Implemented in `crates/cel-core/src/tnz_import.rs` (`parse_tnz`, `resolve_tnz_path`, `export_tnz_v2`).
3. **`.tlv` level headers (hex-dumped first 128 bytes of all 4 `.tlv` samples):**
   - Bytes `0..8`: ASCII magic `TLV14B1a` (`54 4c 56 31 34 42 31 61`).
   - Bytes `8..48`: 40-byte null-padded generator string (`OpenToonz 1.2.0 CM(f1)` in `A_painted.tlv`, `A_erased.tlv`, `A_converted.tlv`; `OpenToonz 1.0 CM(f1)` in `A_colormodel.tlv`).
   - Bytes `48..52`: `u32 LE` = `16` (`0x10`).
   - Bytes `52..56`: `u32 LE` = width (`1237` = `0x04d5` in `A_painted.tlv`; `1738` = `0x06ca` in `A_converted.tlv`).
   - Bytes `56..60`: `u32 LE` = height (`807` = `0x0327` in `A_painted.tlv`; `1100` = `0x044c` in `A_converted.tlv`).
   - Bytes `60..64`: `u32 LE` = frame count (`6` in all 4 files).
   - Bytes `64..68` and `68..72`: two `u32 LE` near-EOF table offsets (`0x0007e114` and `0x0007e162` in 516,528-byte `A_painted.tlv`; `0x000357ad` and `0x000357fb` in 219,209-byte `A_converted.tlv`). Table 1 (`78 bytes = 6 * 13 bytes`) is the full-res frame offset table (`frame_num: u32 LE`, `letter: u8`, `offset: u32 LE`, `size: u32 LE`); Table 2 is the thumbnail offset table.
   - Bytes `72..76`: ASCII `LZO ` (`4c 5a 4f 20`).
   - Frame record (at `offset`, length `size`): 36-byte header (`x0, y0, sb_w, sb_h, comp_size: u32 LE`, `dpi_x, dpi_y: f64 LE`, e.g. `150.0` in `A_painted.tlv` and `72.0` in `A_converted.tlv`), followed by 12-byte raster sub-header (`sb_w, sb_h, 2: u32 LE`), followed by `comp_size - 12` bytes of LZO1X-compressed 32-bit LE pixels (`sb_w * sb_h * 4` bytes).
   - Verified via black-box `lzodecompress.exe 1354412 57534` on `A_painted.tlv` frame 1 (`571x593`): pixel bitfields are `ink = (w >> 20) & 0xfff`, `paint = (w >> 8) & 0xfff`, `tone = w & 0xff` with **inverted polarity** (`0` = full ink, `255` = full paint, background = `0x000000ff`). Row order is **bottom-to-top (Y-up)**: eye/cheek/nose centroid Y = `503.3`, clothes centroid Y = `194.0`.
   - Implemented in `crates/cel-tlv/src/toonz_tlv.rs` (`read_level`, `write_level`, clean-room pure-Rust `lzo1x_decompress` / `lzo1x_encode_literals`, zero external deps, `#![forbid(unsafe_code)]`). Verified on all 4 real `.tlv` files in `crates/cel-core/tests/oracle.rs` (`every_sample_tlv_decodes_all_frames_cleanly`).
4. **Tahoma2D `tcomposer.exe` write-side round-trip (verified black-box 2026-12-23):**
   - `tcomposer.exe` requires both `<pegbars>` (`Camera1` with `activeboth="yes"`, `Table`, `Col1`) and `<fxnodes>` (`Toonz_columnFx` -> `Toonz_xsheetFx` -> `Toonz_outputFx`) in the `.tnz` scene to composite a column. Implemented in `export_tnz_toonz_v71` (`crates/cel-core/src/tnz_import.rs`).
   - `TLV14B1a` requires Table 2 (thumbnail offset table, `frame_count * 13` bytes after `icon_table_off`) and an LZO1X payload smaller than the raw pixel buffer (`comp_size < raw_size`); literal-only LZO1X (`comp_size > raw_size`) was silently skipped by `tcomposer.exe` even though `lzodecompress.exe` decoded it. Emitting LZO1X M3 (`dist = 4`) back-references for repeated 4-byte pixels in `lzo1x_encode_literals` made `tcomposer.exe` decode and render CelCraft-written `CelTest.tlv` + `CelTest.tpl` + `celcraft_roundtrip.tnz` cleanly.
   - Verified in `crates/cel-core/tests/oracle.rs` (`the_reference_opens_a_level_written_by_celcraft`: 2-frame `64x48` level with red frame 1 and blue frame 2 rendered by `tcomposer.exe` to `out.0001.png` and `out.0002.png` with exact expected center-pixel colours).
