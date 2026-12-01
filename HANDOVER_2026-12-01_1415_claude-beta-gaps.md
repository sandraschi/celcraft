# Handover 2026-12-01 14:15 - Claude - Storytold beta compliance gaps

**Asked:** "fill the gaps, ignore collision problem for now". The gaps were the compliance items from the beta-maturity assessment earlier the same day.

## State

- `master` at the commit that adds this file; the seven commits before it (`8085b16` .. `07bc246`) carry the work. Nothing released: v2.4.0 is still the latest release, and these changes are under `[Unreleased]` in `CHANGELOG.md`.
- Local gate: `cargo xtask ci` green, 7 steps, 110 tests, 2 ignored.
- GitHub Actions run 46651967092: green on ubuntu-latest, macos-latest and windows-latest, same 7 steps and 110 tests on each. First run, no fixes needed.

## Done

1. **Licence files:** `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md` (all 11 asset files; `cargo xtask assets` fails on an unlisted one).
2. **Naming scrub (RFC-0029):** grade, skin, plate and script names no longer use studio, director or franchise names. Old names still load through lines marked `// legacy-alias`. `crates/cel-core/tests/naming.rs` enforces it. Mapping in `docs/feature-names.md`. History files (CHANGELOG, handovers, TIERED_PLAN) were not rewritten.
3. **Per-user folders:** `crates/cel-ui/src/paths.rs`. State under the local data folder, exports under `Documents/CelCraft`, `CELCRAFT_HOME` overrides, old `demo-output/` state still read.
4. **Cross-platform:** DirectML only on Windows, one wgpu backend per OS, CI workflow on three platforms.
5. **Tooling:** `xtask` (vendored from the craft-app template), `deny.toml`, `rust-toolchain.toml`, `packaging/env.sh`, `.cargo/config.toml` alias. `url` bumped for RUSTSEC-2026-0592.
6. **Docs:** `docs/STORYTOLD_BETA_TODO.md`, `docs/gaps.md`, `docs/target-app-parity.md`; README sections on file locations, platforms and licence; AGENTS.md rules for LF, single trunk, the gate and platform code.

## Not done, on purpose

- **Collision with AniCraft / RFC-0067 ToonCraft.** Parked by Sandra. It is still the condition on celcraft's Tier B standing.
- **The window has not been looked at.** No window automation without a request. Everything is verified by tests and rendered frames.
- **No release.** macOS and Linux have no release artifacts; `scripts/release.ps1` is Windows only.
- **No fal.ai spend.** The three plates are still the generated ones.

## Open, in order of weight

1. Generated plates as shipped assets: replace with hand-painted or openly licensed plates if the licence standard demands it. The standard's text is not in this fleet, so this is unverified either way.
2. Look at the app: each demo, Camera View, draw, fill, recolour, save, reopen. Then dark and light screenshots into `docs/images/` and `ATTRIBUTION.md`.
3. AGENTS.md against RFC-0072 and accessibility against RFC-0014: not checked against the source texts.
4. A `release.yml` that builds all three platforms.
5. Disabled menu items (paint seed propagation, peg registration), vector tape on project cels: build or remove.
6. Clean-machine install of the Windows setup exe.

## Traps

- `cargo xtask ci` takes about 2 minutes warm; through the winops tool run it in the background and poll a log file, calls over about 100 s drop.
- The naming test reads every tracked text file. A new doc that quotes an old name must either be a history file or be added to the test's exemption list with a reason.
- Tests in `cel-ui` use a temp data folder (`cfg!(test)` in `paths.rs`); do not "fix" that to the real folder.
