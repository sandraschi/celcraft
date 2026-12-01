# HANDOVER_2026-12-01_1037_opencode-icon-fix

## Claim info
- **Repo**: `celcraft` (`D:\Dev\repos\celcraft`), branch `master`
- **Agent**: opencode (Muse Spark)
- **Date**: 2026-12-01 10:37 CET
- **Commit range**: `729112b..6a620a3` (3 commits)

## What I did
Fix the "celcraft exe has no icon" bug:

1. **New asset files** (no new dependency):
   - `crates/cel-ui/assets/celcraft-icon.svg` — original mark (indigo cel, cream C-ring, two coral peg-bar holes)
   - `crates/cel-ui/assets/icon-256.png` — runtime window/taskbar icon
   - `crates/cel-ui/assets/gen-cel-icon.py` — regenerates PNG + ICO from the SVG
   - `crates/cel-ui/assets/README.md` — documentation for the assets

2. **Wrapper resource** (no new dependency):
   - `crates/cel-ui/windows/app.ico` — Explorer exe icon (16/32/48/256)
   - `crates/cel-ui/windows/app.rc` — added `1 ICON "app.ico"` (reuses existing `embed-resource` path)
   - `crates/cel-ui/build.rs` — `rerun-if-changed` for `app.rc`/`app.ico`

3. **Runtime icon** (zero dependency):
   - `crates/cel-ui/src/main.rs` — `app_icon()` function decodes `icon-256.png` via `eframe::icon_data::from_png_bytes`, applied to `viewport.with_icon()` in `NativeOptions`.
   - Added `bundled_window_icon_decodes` test (runs in `--smoke`); icon failure silently degrades (window opens, no crash).
   - Window title em dash changed to hyphen on the touched lines (ASCII rule).

## Why it was cheap
`cel-ui` does not depend on `craft-biz-ui`, so no shared-kernel change was needed. Back-office crafts that run through `craft-biz-ui::Shell::run` will need the icon hook there (one place) plus the same per-app asset/build.rs pattern.

## Verification (measured)
- `cargo fmt --all --check`: clean
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`: clean
- `cargo test --workspace`: 72 passed / 2 ignored / 0 failed (cel-ui 6/6 including the new icon test)
- `cargo run -p cel-ui -- --smoke`: green
- Fresh `target/debug/cel-ui.exe`: `ExtractAssociatedIcon` returns the mark (indigo/cream pixels confirmed), so the ICON resource links.

## Back-office note
The shared `craft-biz-ui` hook is a separate task. This repo was the pilot.
