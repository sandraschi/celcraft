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
