# CelCraft assets

Reference plates and import fixtures. The fal.ai image key lives in the OS
keychain (Settings -> AI -> Game assets) and is never stored in this repo.

## reference/ - anime background plates (generated, fal.ai Nano Banana Pro)

| File | Style | Cost |
|---|---|---|
| `pastoral-meadow.png` | Pastoral pastoral meadow, wide | $0.15 |
| `neotokyo-alley.png` | Neo-Tokyo cyberpunk alley at night, wide | $0.15 |
| `ova-cockpit.png` | Retro 80s OVA mecha cockpit, wide | $0.15 |

Total spend so far: $0.60 of a $5.00 budget ($4.40 left). These are style
references for scan-batch ingest demos and palette inspiration; these
full-size originals are not shipped inside the installer.

Since 2026-12-01 a 1280x720 JPEG copy of each (centre-cropped to 16:9) lives in
`crates/cel-core/assets/demo-plates/` and is embedded in `cel-mcp` and `cel-ui`
as the background of the three bundled demos (`meadow-kite`, `alley-cat`,
`cockpit-lock`). `ImportPlate` and the Asset Depot reach them by the paths
`demo:pastoral-meadow`, `demo:neotokyo-alley` and `demo:ova-cockpit`.

## fixtures/ - OpenToonz import fixtures (hand-written, deterministic)

| File | Format | Content |
|---|---|---|
| `sample.tnz` | OpenToonz scene XML | "Fixture Shot 01", 1920x1080, 24 fps, 1 level, 2 exposure cells |
| `sample.tlv` | Binary TLV (`TLV\x01`, u32 LE dims, u16 palette, RLE runs) | 64x64, 2 swatches, 1 frame, diagonal ink stroke |

Both files are imported by `import-tnz` / `import-tlv` in CI and by the
File menu's bundled-fixture import path. Regenerate `sample.tlv` with
`make-sample-tlv.ps1` (kept outside the repo in the scratch dir) if the
decoder layout ever changes.
