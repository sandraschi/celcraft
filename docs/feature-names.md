# Feature Names & Trademark Audit (RFC-0029)

User-facing feature names, presets, skins, file names and documentation in CelCraft use generic descriptive animation terms, not the names of studios, directors or franchises.

The rule is enforced by a test: `crates/cel-core/tests/naming.rs` (runs in `cargo test` and `cargo xtask ci`) fails if one of the banned names appears outside a line marked `legacy-alias` or one of the history files listed below.

## Audit of 2026-12-01

Renamed across 29 files (engine, CLI, MCP, workstation, skills, docs, scripts):

| Before | After |
|---|---|
| grade preset `shinkai_golden_hour` | `golden_hour` |
| grade preset `shinkai_twilight` | `twilight` |
| grade preset `ghibli_pastoral` | `pastoral` |
| project preset `GhibliPastoral`, "Ghibli Pastoral Meadow" | `Pastoral`, "Pastoral Meadow" |
| "Shinkai Post-FX", "Shinkai lighting", "Shinkai particles" | "Post-FX", "lighting", "particles" |
| plate `ghibli-meadow` (`demo:ghibli-meadow`) | `pastoral-meadow` (`demo:pastoral-meadow`) |
| script `demo-ghibli.ps1` | `demo-pipeline.ps1` |
| skin `LcarsStarfleet`, label "Star Trek LCARS" | `StarshipConsole`, "Starship Console" |
| card decoration `LcarsBracket` | `PillBracket` |
| PRD: a studio named as a past user of the legacy toolchain | "a well-known Japanese feature studio" |

## Old names that still load

Saved projects, settings and scripts written before the scrub keep working. Each of these is a single line marked `legacy-alias` in the source:

- `GradePreset`: the three old preset strings parse and deserialize to the new variants (`cel-render/src/postfx.rs`, with a regression test). New files are written with the new names only.
- `ProjectPreset::Pastoral` and `SkinId::StarshipConsole` accept their old serialized names.
- `demo:ghibli-meadow` (the v2.4.0 plate path) resolves to the meadow plate, and saved depots that reference it or the older file name are migrated on load.
- CLI and MCP: `demo-scene --preset ghibli` still seeds the pastoral preset, because any unknown preset name falls back to it.

## History that is not rewritten

`CHANGELOG.md`, `CHANGELOG_LATEST.md`, the dated `HANDOVER_*.md` files and `docs/TIERED_PLAN.md` record what was shipped under the old names and keep them. The v2.4.0 release notes on GitHub also use the old preset names.

## Factual interoperability statements (permitted)

- File formats: OpenToonz `.tnz` scene XML and `.tlv` level files, GIMP/Krita `.gpl` palettes, OpenEXR, ProRes 4444 through FFmpeg, WAV, PNG/JPEG/TIFF/WebP/BMP.
- Peg bar standards: Acme and Oxberry registration.
- Platform APIs: Windows Ink (`WM_POINTER`), DirectML, Vulkan, Metal.
- Model names for the optional cutout runners: SkyTNT ISNet, BiRefNet ToonOut.

## Not audited here

- Whether the skin names "Synthwave Outrun" and "Shocking Pink Club" need to change. They are genre and colour terms; they were left alone.
- The app name itself and its overlap with AniCraft / RFC-0067 (ToonCraft). That is the positioning question, deliberately out of scope on 2026-12-01.
