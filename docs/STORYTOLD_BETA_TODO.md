# Storytold Beta Readiness TODO - CelCraft

**Target:** https://getartcraft.com/beta
**Audited:** 2026-12-01 against `mcp-central-docs/integrations/storytold-artcraft/BETA_CANDIDATES.md` (filter of 2026-11-21) and giscraft's checklist as the reference implementation.
**Standing in that document:** Tier B, conditional. The condition is the collision question below, which Sandra set aside on 2026-12-01 ("ignore collision problem for now").
**Limit of this audit:** the Storytold standards themselves (`craft-contrib/standards/*.md`) are not vendored in this fleet. Items marked "not checked against the source text" were done from the fleet's summary of them, not from the standard.

---

## Open question that decides the rest

- [ ] **Collision with first-party `AniCraft` and RFC-0067 (`ToonCraft`).** The candidate assessment says celcraft is only viable if positioned strictly as hand-drawn raster ink-and-paint cel animation. Not addressed. `packaging/env.sh` and `NOTICE` already use that description, but nobody has compared feature sets with AniCraft.

## Done on 2026-12-01

- [x] `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md` (every asset file listed; `cargo xtask assets` enforces it).
- [x] RFC-0029 naming scrub and `docs/feature-names.md`; `crates/cel-core/tests/naming.rs` keeps the names out. Old names still load.
- [x] `xtask` (vendored template: `ci`, `assets`, `layers`, `wasm`, `deny`, `version`, `ico`), `deny.toml` (22-SPDX allowlist), `rust-toolchain.toml`, `.cargo/config.toml` alias.
- [x] `cargo deny check`: licences, bans and sources pass. One advisory (`url` 2.5.8, RUSTSEC-2026-0592) fixed by updating to 2.5.9.
- [x] `.github/workflows/ci.yml`: `cargo xtask ci` on ubuntu, macOS and Windows.
- [x] Cross-platform build changes: DirectML only on Windows (ONNX Runtime CPU elsewhere), one wgpu backend per platform (DX12 / Metal / Vulkan). `cel-ink` was already inert off Windows.
- [x] `packaging/env.sh`.
- [x] Workstation state and exports moved out of `demo-output/` into per-user folders (`crates/cel-ui/src/paths.rs`), old files still read.
- [x] `docs/target-app-parity.md` and `docs/gaps.md`.
- [x] Zero sibling path dependencies (was already true).
- [x] `SHA256SUMS.txt` on releases (since v2.4.0).

## P0 - Hard submission blockers

- [x] **CI green on all three platforms.** Run 46651967092 (commit `07bc246`, 2026-12-01): `cargo xtask ci` passed all 7 steps on ubuntu-latest, macos-latest and windows-latest, 110 tests each. This proves build and headless tests; nobody has opened the window on macOS or Linux, and CI runners have no GPU, so the wgpu path is untested there.
- [ ] **Generated background plates.** The three plates under `assets/reference/` and their three demo copies are machine-generated (fal.ai), with unrecorded prompts. `ATTRIBUTION.md` says so. If the licence standard requires original or openly licensed work, replace them with hand-painted or CC0/CC-BY plates. Not checked against the source text.
- [ ] **Release artifacts for macOS and Linux.** `scripts/release.ps1` builds Windows only. giscraft has a `release.yml` that publishes all three; celcraft has none.
- [ ] **AGENTS.md against RFC-0072 (`standards/app-agents.md`).** Not checked against the source text.

## P1 - Desktop UX

- [x] **Look at the window** (2026-12-01, driven in the background, video at `demo-output/walkthrough/celcraft-walkthrough-2026-12-01.mp4`, not in git). Seen working: welcome screen, all three demos load and play with plate and cel, pen stroke lands on the cel, swatch recolour changes the cel live, Demos tab, dark/light switch. Found and fixed: pale accent text and invisible sliders in the light skin.
- [ ] **Not covered by that pass:** save and reopen (native file dialogs), keyboard shortcuts, Ctrl+wheel zoom, the bucket fill result (the click was sent, the result was not checked pixel by pixel), Kanban, Asset Depot, LLM, Settings and Help tabs.
- [ ] **Layout defects seen in that pass:** (1) the camera and Post-FX rows run off the right edge at 1920 px wide, the last controls are cut off ("pas...", "gol...") with no wrap or scroll; (2) in the chat sidebar the "Export .md" and "Copy MD" buttons are drawn over the panel title; (3) with View, Camera View unchecked the stage still shows the plate under the cel, check whether that is intended; (4) the default UI scale is large, a 1600 px window already clips the stage behind the sidebar.
- [x] **Real UI screenshots, dark and light,** under `docs/images/`, linked from the README, each listed in `ATTRIBUTION.md`.
- [ ] **Features shown disabled:** optical-flow paint seed propagation, peg-hole registration. Build them against project cels or remove the menu entries. Vector tape barriers are not wired to project cels either.
- [ ] **Seed Presets** seed a palette and a few X-sheet cells only.
- [ ] **Binary size:** `cel-ui.exe` 65.6 MB, `cel-mcp.exe` 57 MB. Most of it is expected to be ONNX Runtime; not measured.
- [ ] **Undo snapshots the whole project** on every stroke.

## P2 - Final verification

- [ ] **Accessibility (RFC-0014):** keyboard reachability of every stage and X-sheet command, numeric entry for brush and camera values, contrast in the light skin. Not checked against the source text.
- [ ] **Clean-machine install** of the Windows setup exe.
- [ ] **Submit** the four-field form (app name, email, repo URL, description).
