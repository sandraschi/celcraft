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

## Findings

### From the upstream source, read 2026-12-02 (commit `7dc554613a3a`, paths under `toonz/sources/`)

These replace the UNVERIFIED section above where they differ. They are read from code, not yet confirmed against a real file; step 1 still dissects real files.

**Painted raster level `.tlv`** (`image/tzl/tiio_tzl.cpp`). All integers 32-bit little-endian, doubles 64-bit.

1. Magic, 8 bytes: `TLV10` to `TLV15` followed by `B1a` (current writers emit `TLV14B1a` or `TLV15B1a`). Version history from the source comments: 11 added frame ids, 12 incremental writing, 13 thumbnails, 14 a creator string, 15 multi-character frame suffixes.
2. Creator string, 40 bytes, zero padded (version 14 and later only).
3. `hdrSize`, `lx`, `ly` (level size in pixels), `frameCount`.
4. Version 11 and later: `offsetTablePos`, `iconOffsetTablePos` (absolute file offsets).
5. Codec tag, 4 bytes: `LZO ` (with the trailing space).
6. Frame table at `offsetTablePos`, `frameCount` entries: frame number; then the suffix (version 15: a length and that many bytes; earlier: one byte, a letter or zero); then the frame's offset; then its length (version 12 and later). Version 10 has no table and frames follow each other.
7. Icon (thumbnail) table at `iconOffsetTablePos`, same entry shape with thumbnail offset and length. A reader can ignore it; a writer must produce it (see `TLevelWriterTzl`).
8. Frame record at its offset: savebox `x0, y0, lx, ly`; `actualBuffSize`; `xdpi`, `ydpi`; then `actualBuffSize` bytes.
9. Those bytes are a 12-byte codec header (`lx`, `ly`, raster type; type 2 is the colour-mapped 32-bit raster; `common/trasterimage/tcodec.cpp`, class `Header`) followed by LZO-compressed pixels that decompress to `4 * lx * ly` bytes. Confirm on a real file that this raster is the savebox, not the full level size, and its row order (the stage is y-up).
10. Pixel (`include/tpixelcm.h`): bits 31..20 ink style, bits 19..8 paint style, bits 7..0 tone. **Tone 0 is pure ink, tone 255 is pure paint.** CelCraft's `PackedPixel` has the same widths (12, 12, 8), but its demos draw full ink with `ink_tone: 255`, so the tone sense looks inverted. Check `PackedPixel::composite` and convert on import and export; do not change CelCraft's internal sense.

**LZO.** The reference does not link an LZO library: it runs `lzocompress` and `lzodecompress` as child processes (`tcodec.cpp`, `lzoCompress` / `lzoDecompress`), and both executables are in the install folder. The well-known LZO library is GPL, which is incompatible with this repo's licence allowlist. For CelCraft: search crates.io for a permissively licensed pure-Rust LZO1X decoder and encoder and check it with `cargo deny` before adding it (**UNVERIFIED** which crates qualify; do not assume). Which LZO variant the helper uses is not yet read: find the helper's source in the upstream tree or test against a real frame. Shelling out to the reference's helper is acceptable only inside the oracle tests, never in the shipped app.

**Palette `.tpl`** (`common/tvrender/tpalette.cpp`, save and load around lines 630 to 920). XML: `version` (71 0), optional `refImgPath`, `styles` holding `style` elements, `stylepages` holding `page` elements each with `name` and `indices`, optional `animation` (keyframed styles), `shortcuts`, `lock`. Style content is written by the style classes; read those next (`tcolorstyles.cpp`).

**Scene `.tnz`** (`toonzlib/toonzscene.cpp` around line 640): root `tnz` with attributes, then `generator`, `properties`, `levelSet`, `xsheet`, optional `history`. A level column (`toonzlib/txshlevelcolumn.cpp` around lines 180 to 240) writes `status`, `camerastand_opacity`, `filter_color_id`, a `cells` block of `cell` entries each holding start row, row count, a level reference, the first frame id and an increment, and then `fx`. Other column kinds have their own files (`txshsoundcolumn.cpp`, `txshzeraryfxcolumn.cpp`, and so on).

### Not yet read

Scene properties and camera (`sceneproperties.cpp`, `tcamera.cpp`), the stage-object tree and channels (`tstageobject*.cpp`, `tdoubleparam*.cpp`), level set and path resolution (`levelset.cpp`, `toonzscene.cpp` `decodeFilePath`), full-colour and vector levels.

### From real files

(Empty.)
