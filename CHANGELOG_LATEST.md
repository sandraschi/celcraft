# CelCraft v2.7.1 (2026-12-31)

- Added task-oriented 8-chapter User Guide (`docs/guide/`), `Help -> User Guide...` menu item, and rebuilt offline PDF/EPUB 3 Owner's Manual (`docs/booklet/`).

---

# CelCraft v2.7.0

Changes since v2.6.0:

- feat(cel-tlv,cel-core): Plan 01 Tahoma2D round-trip TLV14B1a LZO1X writer and v71 .tnz export
- feat(cel-core,cel-mcp): Plan 01 Step 5 OpenScene .tnz/.tlv/.tpl/plate loader, CLI, MCP tool, and real-scene oracle test
- feat(cel-ui): fold the less used controls and give the stage the room
- feat(cel-tlv): Plan 01 Step 2 clean-room TLV14B1a reader/writer and pure-Rust LZO1X decoder
- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28

## Install

Download the per-user `celcraft-2.7.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# CelCraft v2.6.0

Changes since v2.5.0:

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

## Install

Download the per-user `celcraft-2.6.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

# CelCraft v2.5.0 (2026-12-01)

## Highlights (beta compliance, cross-platform build, and a first look at the window)
- **Neutral names:** grades are `golden_hour`, `twilight`, `pastoral`; the skin is `StarshipConsole`; the meadow plate is `pastoral-meadow`. No studio, director or franchise names remain in code or current docs. Projects, depots and skins saved under the old names still load. Mapping: `docs/feature-names.md`.
- **Per-user folders:** the workstation no longer writes into `demo-output/` wherever it was started. State lives in the local app data folder (`CELCRAFT_HOME` overrides), exports go to `Documents/CelCraft`. Older state is still read.
- **Light skin fixed:** accent labels, X-sheet cells and the hotkey line kept their dark-skin colours and were close to unreadable on white; slider rails were near white. Text colours are now darkened to a 7:1 contrast on light panels and the rails are visible.
- **Builds on Linux and macOS:** DirectML is requested on Windows only, wgpu takes one backend per OS. CI runs the gate on ubuntu, macOS and Windows.
- **Licence and attribution:** `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, and an `ATTRIBUTION.md` that lists every asset file, the generated demo plates named as such.
- **One gate:** `cargo xtask ci` (fmt, clippy, test, assets, layers, wasm, cargo-deny). `url` bumped for RUSTSEC-2026-0592.
- **Screenshots** of the dark and light workstation in the README.
- **Verification:** 113 passed / 0 failed / 2 ignored, `cargo xtask ci` green locally and on ubuntu-latest and windows-latest for the release commit's parent. The app was opened and driven: welcome screen, all three demos, pen stroke, swatch recolour, Demos tab, dark and light skins.

## Known limits
- Downloads are Windows only. Linux and macOS build and pass the headless tests in CI; nobody has opened the window there. The macOS CI job for the last commits was still waiting for a GitHub runner when this was written; the previous code commit passed on all three.
- The window pass did not cover save and reopen, keyboard shortcuts, Ctrl+wheel zoom, or the Kanban, Asset Depot, LLM, Settings and Help tabs. The installer was not tried on a clean machine.
- Layout defects seen and not fixed: the camera and Post-FX rows are cut off at the right edge at 1920 px wide; chat sidebar buttons overlap its title; the default UI scale is large.
- Optical-flow seed propagation and peg-hole registration are still shown disabled. Demo plates are generated stills.

Full list: `CHANGELOG.md`, section 2.5.0. Open items: `docs/STORYTOLD_BETA_TODO.md`.
