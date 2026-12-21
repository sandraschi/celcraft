# Handover 2026-12-21 12:03 - Agy - Plan 01 Step 2 (clean-room TLV14B1a + pure-Rust LZO1X decoder)

Continues `HANDOVER_2026-12-07_1200_agy-plan01-tpl-tnz.md`.

**Clean-room status:** Clean session (never read OpenToonz/Tahoma2D source code or sealed commit `b392e70`). All `TLV14B1a` header, frame-table, savebox, DPI, pixel bitfield, tone polarity, and Y-up row-order facts were derived strictly from black-box inspection of `demo-output/oracle/samples/dwanko/*.tlv` and black-box `lzodecompress.exe` verification.

## State

- `master` holds everything; `v2.6.0` is the latest published release.
- Local gate `cargo xtask ci` green (all 7 steps: fmt, clippy, test, assets, layers, wasm, deny).
- Measured workspace tests: **150 passed, 0 failed, 5 ignored** (155 total; `cel-tlv` 17/17).
- `cargo test -p cel-core --test oracle -- --ignored`: **3 passed, 0 failed** (`reference_frames_exist_for_every_sample_scene`, `real_sample_tnz_and_tpl_parse_cleanly`, `every_sample_tlv_decodes_all_frames_cleanly`).

## Done in this session

1. **Plan 01 Step 2 binary dissection (`docs/plans/01-file-interop.md`):**
   - Verified 13-byte frame offset table entries (`frame_num: u32 LE`, `letter: u8`, `offset: u32 LE`, `size: u32 LE`), 36-byte frame header (`x0, y0, sb_w, sb_h, comp_size: u32 LE`, `dpi_x, dpi_y: f64 LE`), 12-byte raster sub-header (`sb_w, sb_h, 2: u32 LE`), and `LZO ` LZO1X payload.
   - Verified 32-bit LE pixel layout (`ink = (w >> 20) & 0xfff`, `paint = (w >> 8) & 0xfff`, `tone = w & 0xff` with inverted polarity `0 = full ink, 255 = full paint`) and bottom-to-top (Y-up) row order (eye/cheek/nose centroid Y = 503.3 vs clothes centroid Y = 194.0 in `A_painted.tlv`).
2. **Pure-Rust `TLV14B1a` + LZO1X implementation (`crates/cel-tlv/src/toonz_tlv.rs`):**
   - `#![forbid(unsafe_code)]`, zero new crate dependencies, zero GPL code.
   - Implements `read_level`, `write_level`, `lzo1x_decompress`, and `lzo1x_encode_literals`.
   - 4 new unit tests (`rejects_a_file_with_an_unknown_magic`, `reads_frame_table_of_a_two_frame_level`, `ink_paint_and_tone_survive_decode`, `lzo1x_decompresses_literal_and_backref_matches`).
3. **Real-sample oracle test (`crates/cel-core/tests/oracle.rs`):**
   - `every_sample_tlv_decodes_all_frames_cleanly` decodes all 24 frames across `A_painted.tlv`, `A_erased.tlv`, `A_colormodel.tlv` (`1237x807`), and `tga/A_converted.tlv` (`1738x1100`) and verifies upright top-down orientation (`eye_avg < clothes_avg`).

## Next

- **Plan 01 Step 5 (`OpenScene { path }`):** Wire `.tnz` + `.tlv` + `.tpl` + full-colour image sequence loading into a `Project` (with `Command::OpenScene`, CLI subcommand, and MCP tool) and compare CelCraft renders against `demo-output/oracle/ref/` frames via `cargo xtask oracle --diff`.
