# Asset attribution

Every non-code asset in this repository is listed here with its author, source and licence. `cargo xtask assets` (part of `cargo xtask ci`) fails if an asset file is missing from this table.

**Policy:** CelCraft contains no proprietary vendor iconography, images, templates, themes, sounds, fonts or other assets.

**Open point, stated plainly:** the three background plates are machine-generated images, not hand-made work and not material taken from an open-licence source. They were generated for this project through fal.ai (model: Nano Banana Pro) in November 2026; the prompts were not recorded in the repository. If the Storytold licence allowlist does not accept generated images as shipped assets, these three plates and the three demo plates derived from them have to be replaced with hand-made or openly licensed backgrounds before submission. See `docs/STORYTOLD_BETA_TODO.md`.

| Asset | Author | Source | Licence | Notes |
|---|---|---|---|---|
| `assets/reference/pastoral-meadow.png` | CelCraft contributors | generated with fal.ai (Nano Banana Pro), 2026-11 | MIT OR Apache-2.0 | machine-generated background plate, 1376x768; not shipped in installers |
| `assets/reference/neotokyo-alley.png` | CelCraft contributors | generated with fal.ai (Nano Banana Pro), 2026-11 | MIT OR Apache-2.0 | machine-generated background plate, 1376x768; not shipped in installers |
| `assets/reference/ova-cockpit.png` | CelCraft contributors | generated with fal.ai (Nano Banana Pro), 2026-11 | MIT OR Apache-2.0 | machine-generated background plate, 1376x768; not shipped in installers |
| `crates/cel-core/assets/demo-plates/pastoral-meadow.jpg` | CelCraft contributors | centre-cropped and resized from `assets/reference/pastoral-meadow.png` | MIT OR Apache-2.0 | 1280x720, embedded in the binaries for the Meadow Kite demo |
| `crates/cel-core/assets/demo-plates/neotokyo-alley.jpg` | CelCraft contributors | centre-cropped and resized from `assets/reference/neotokyo-alley.png` | MIT OR Apache-2.0 | 1280x720, embedded in the binaries for the Neon Alley Cat demo |
| `crates/cel-core/assets/demo-plates/ova-cockpit.jpg` | CelCraft contributors | centre-cropped and resized from `assets/reference/ova-cockpit.png` | MIT OR Apache-2.0 | 1280x720, embedded in the binaries for the Cockpit Target Lock demo |
| `assets/fixtures/sample.tnz` | CelCraft contributors | hand-written for CelCraft | MIT OR Apache-2.0 | scene fixture for the import tests |
| `assets/fixtures/sample.tlv` | CelCraft contributors | hand-written for CelCraft | MIT OR Apache-2.0 | 64x64 level fixture for the import tests |
| `crates/cel-ui/assets/celcraft-icon.svg` | CelCraft contributors | original mark drawn for CelCraft | MIT OR Apache-2.0 | application icon source |
| `crates/cel-ui/assets/icon-256.png` | CelCraft contributors | rendered from `crates/cel-ui/assets/celcraft-icon.svg` | MIT OR Apache-2.0 | window and taskbar icon |
| `crates/cel-ui/windows/app.ico` | CelCraft contributors | rendered from `crates/cel-ui/assets/celcraft-icon.svg` | MIT OR Apache-2.0 | Windows executable icon |
| `docs/images/welcome-dark.png` | CelCraft contributors | window capture of CelCraft, 2026-12-01 | MIT OR Apache-2.0 | welcome screen, dark skin |
| `docs/images/workstation-dark-meadow-kite.png` | CelCraft contributors | window capture of CelCraft, 2026-12-01 | MIT OR Apache-2.0 | workstation, dark skin; shows the machine-generated meadow plate |
| `docs/images/workstation-dark-alley-cat.png` | CelCraft contributors | window capture of CelCraft, 2026-12-01 | MIT OR Apache-2.0 | workstation, dark skin; shows the machine-generated alley plate |
| `docs/images/workstation-light-meadow-kite.png` | CelCraft contributors | window capture of CelCraft, 2026-12-01 | MIT OR Apache-2.0 | workstation, light skin; shows the machine-generated meadow plate |
| `docs/booklet/celcraft-manual-v2.5.0.pdf` | CelCraft contributors | generated from repo docs with `scripts/build_booklet.py`, 2026-12-07 | MIT OR Apache-2.0 | A5 Owner's Manual booklet |
| `docs/booklet/celcraft-manual-v2.5.0.epub` | CelCraft contributors | generated from repo docs with `scripts/epub_booklet_builder.py`, 2026-12-07 | MIT OR Apache-2.0 | Reflowable EPUB 3 Owner's Manual |
| `docs/booklet/cover_preview.png` | CelCraft contributors | rendered cover preview for the Owner's Manual booklet, 2026-12-07 | MIT OR Apache-2.0 | booklet cover thumbnail |

The demo cels (kite, cat, HUD) are not asset files. They are drawn by code in `crates/cel-core/src/demos.rs`.

## Release documentation assets

- `docs/booklet/celcraft-manual-v2.5.0.designcraft` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.6.0.designcraft` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.6.0.epub` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.6.0.pdf` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.7.0.designcraft` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.7.0.epub` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
- `docs/booklet/celcraft-manual-v2.7.0.pdf` -- Owner's manual generated from this repository's own Markdown docs and screenshots with Storytold DesignCraft (`designcraft-cli`) by Sandra Schipal (`MIT OR Apache-2.0`).
