# Handover 2026-12-07 12:00 - Agy - Plan 01 Steps 1, 3, 4 (dissection, .tpl palette, .tnz v2) + CI gate fixes

Continues `HANDOVER_2026-12-07_0932_agy-plan00-oracle.md`.

**Clean-room status:** Clean session (never read OpenToonz/Tahoma2D source code or sealed commit `b392e70`). All format facts were derived strictly from black-box inspection of `demo-output/oracle/samples/` (`dwanko_run.tnz`, `dwanko/A_painted.tpl`, and hex dumps of the four `.tlv` files saved in `demo-output/oracle/dissect/`).

## State

- `master` holds everything; `v2.5.0` remains the latest published release (now includes `celcraft-manual-v2.5.0.pdf` and `celcraft-manual-v2.5.0.epub` from commit `1008484`).
- Local gate `cargo xtask ci` green (all 7 steps: fmt, clippy, test, assets, layers, wasm, deny).
- `cargo test -p cel-core --test oracle -- --ignored`: 2/2 passed (`reference_frames_exist_for_every_sample_scene` and `real_sample_tnz_and_tpl_parse_cleanly`).

## Done in this session

1. **Plan 01 Step 1 (dissection):** Hex-dumped the first 128 bytes of all 4 sample `.tlv` files (`TLV14B1a`, 40-byte generator string, width/height/framecount/table offsets, `LZO ` marker at offset 72), dissected `dwanko_run.tnz` (v71.0) and `dwanko/A_painted.tpl`, and recorded all findings with byte offsets/evidence in `docs/plans/01-file-interop.md`.
2. **Plan 01 Step 3 (`crates/cel-core/src/tpl.rs`):** Implemented `read_tpl` and `write_tpl` with 3 unit tests (`plain_colour_styles_become_swatches_with_their_ids`, `unsupported_style_types_are_imported_and_tagged`, `tpl_roundtrip_preserves_swatches`).
3. **Plan 01 Step 4 (`crates/cel-core/src/tnz_import.rs`):** Extended `parse_tnz` for real multi-line v71.0 `.tnz` scenes while keeping full backwards compatibility with legacy CelCraft fixtures; added `resolve_tnz_path` (`$scenefolder`, `+drawings`, `+inputs`, `+extras`, `+outputs`) and `export_tnz_v2` preserving `<fxnodes>` and unknown XML blocks verbatim; added 3 unit tests (`cell_ranges_with_increment_expand_to_exposures`, `project_relative_level_paths_resolve`, `unknown_elements_survive_a_round_trip`).
4. **Real-sample oracle verification (`crates/cel-core/tests/oracle.rs`):** Added ignored test `real_sample_tnz_and_tpl_parse_cleanly`, verified passing against real `dwanko_run.tnz` (10 levels, 1920x1080 @ 24 fps, `<fxnodes>`, resolved `A_painted.tlv`) and `A_painted.tpl`.
5. **Pre-existing CI gate fixes from commit `1008484`:** Replaced banned franchise term in `scripts/build_booklet.py` (`naming.rs` gate) and added `ATTRIBUTION.md` entries for `docs/booklet/celcraft-manual-v2.5.0.pdf`, `.epub`, and `cover_preview.png` (`assets` gate).

## Next

- **Plan 01 Step 2 (`crates/cel-tlv/src/toonz_tlv.rs`):** Clean-room `TLV14B1a` frame-table + LZO decoder using a permissively licensed Rust LZO crate (verify licence against `deny.toml` via `cargo xtask deny`) and pixel-exact verification against `tcomposer` reference renders.
- **Plan 01 Step 5 (`OpenScene { path }`):** Load real `.tnz` + `.tlv` + `.tpl` into a `Project`.
