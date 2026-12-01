# CelCraft Pastoral anime-look demo (no external assets).
# Runs the full ink-and-paint pipeline headlessly via cel-mcp CLI (--json).
# NOTE: each `cargo run` is a fresh stateless process (ACTIVE_PROJECT resets),
# so every step below proves its own subsystem. The cumulative visual state
# lives in cel-ui in-process dispatch: run `cargo run --release -p cel-ui`
# and open Palette Studio / Stage viewport to SEE the anime look.
# Proves: seed -> palette -> fill -> normal-map rim light -> multiplane render.
# Usage: pwsh -NoProfile -File demo-pipeline.ps1
$ErrorActionPreference = 'Stop'

$OutDir = Join-Path $PSScriptRoot 'demo-output\pastoral'
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null

function Invoke-Cel {
    param([string]$Step, [string]$CliArgs)
    Write-Host "`n=== $Step ===" -ForegroundColor Cyan
    $out = Join-Path $OutDir "$Step.json"
    # --quiet keeps cargo build chatter off stdout; JSON goes to file + console.
    Invoke-Expression "cargo run -q -p cel-mcp -- $CliArgs --json" | Tee-Object -FilePath $out
    if ($LASTEXITCODE -ne 0) { throw "step $Step failed (exit $LASTEXITCODE)" }
}

# 1. Engine proof: v1.1.0 Tier 5, zero unsafe, deterministic oracles on.
Invoke-Cel '01-status' 'status'
# 2. The cel: 1920x1080 pastoral canvas at 24fps.
Invoke-Cel '02-project-new' 'project-new --name PastoralDemo --width 1920 --height 1080 --fps 24'
# 3. The anime look lives here: Graphite_Line ink + Meadow_Grass / Sky_Haze / Sunlight_Warm paint.
Invoke-Cel '03-palette-list' 'palette-list'
# 4. Deterministic Pastoral oracle seed (4 swatches, 3 columns).
Invoke-Cel '04-demo-scene' 'demo-scene --preset pastoral'
# 5. Memory proof: 1920x1080 x 32-bit packed pixels.
Invoke-Cel '05-canvas-info' 'canvas-info --width 1920 --height 1080'
# 6. Close the sketch gaps so paint cannot leak (directional autogap barriers).
Invoke-Cel '06-autogap-bridge' 'autogap-bridge'
# 7. THE MONEY SHOT: flood Meadow_Grass (style 2) from inside the ink box with autogap on.
Invoke-Cel '07-flood-fill' 'flood-fill --seed-x 20 --seed-y 20 --paint-style 2 --use-autogap'
# 8. Non-destructive Bezier tape guide rasterized into the barrier mask.
Invoke-Cel '08-vector-tape' 'vector-tape-add --x0 10 --y0 70 --x1 35 --y1 90 --x2 60 --y2 70'
# 9. Scanner registration: Acme/Oxberry peg deskew for paper cels.
Invoke-Cel '09-peg-align' 'peg-align --center-x 960 --center-y 540 --angle-deg 0.5'
# 10. Pencil -> ink: O(1) Sauvola binarization over a synthetic scan.
Invoke-Cel '10-binarize-scan' 'binarize-scan --width 200 --height 200'
# 11. 2.5D rim light: distance-field normals + cel lighting (warm sun from upper-left).
Invoke-Cel '11-normal-map' 'normal-map --width 200 --height 200'
# 12. Render frame 1 through the DAG as OpenEXR 16F with the normal-lighting node on.
Invoke-Cel '12-render-frame' 'render-frame --frame 1 --format exr --enable-normal-map'
# 13. Dialogue: LPC formant lip-sync -> A/I/U/E/O mouth exposures for the X-sheet.
Invoke-Cel '13-lip-sync' 'lip-sync --sample-rate 16000 --fps 24 --duration 1'
# 14. In-betweens: propagate the fill seed across keyframes via optical flow.
Invoke-Cel '14-optical-flow' 'optical-flow --seed-x 10 --seed-y 10'
# 15. Depth: multiplane camera (foreground 2x + heavy bokeh, background 0.5x soft).
Invoke-Cel '15-camera-multiplane' 'camera-multiplane --pos-x 50 --pos-y 20 --pos-z 0 --focal-distance 1000 --aperture 12'
# 16. Bulk paper path: ingest 5 scanned cels (peg warp + Sauvola) into level PastoralDemo.
Invoke-Cel '16-scan-batch' 'scan-batch --level-name PastoralDemo --width 100 --height 100 --frames 5'
# 17. Exposure: read the sheet, hold frame 5 on Col_A, read it back.
Invoke-Cel '17-xsheet-get' 'xsheet-get'
Invoke-Cel '18-xsheet-set-cell' 'xsheet-set-cell --column Col_A --frame 5 --level-frame 2'
# 19. REAL PIXELS: render the bundled meadow-kite demo (plate + 12-drawing kite cel on twos,
#     camera, post-FX) as 24 frames + MP4/GIF. This is the one you can watch.
#     Steps 1-18 are per-subsystem receipts on synthetic input; they do not feed this render.
Invoke-Cel '19-render-animation' 'render-animation --demo meadow-kite --out demo-output\demos\meadow-kite'

Write-Host "`nDemo complete: 19 JSON receipts in $OutDir, frames in demo-output\demos\meadow-kite" -ForegroundColor Green
Write-Host 'To SEE it: cargo run --release -p cel-ui  (Stage viewport + Palette Studio + X-sheet)' -ForegroundColor Yellow
