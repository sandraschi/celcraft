# Scans, background plates and character cutout

Bring paper pencil drawings, painted backgrounds and legacy OpenToonz files straight into your CelCraft project.

## Paper scan ingest and cleanup (`cel-dsp`)

- **Sauvola adaptive binarization (`import-scan`)**: $O(1)$ Summed-Area Table thresholding separates crisp pencil lines from uneven paper lighting.
- **3-peg registration (`cel_peg_align`)**: aligns scanned sheets on Acme/Oxberry 3-peg holes with affine bilinear warping.

## Background plates and character cutout (`cel-cutout`)

- **Plate import (`import-plate`)**: supports PNG, JPEG, BMP, TIFF and WebP (stored up to 1280 px on the long edge with bilinear scaling).
- **Character cutout (`cutout-character`)**: separates a character figure from a still plate and traces a 1-pixel ink contour (`trace-contour`):
  - `foreground-v1` (default, weight-free): corner-color foreground mask for clean backgrounds.
  - `--runner isnet`: SkyTNT ISNet ONNX model.
  - `--runner toonout`: BiRefNet ToonOut ONNX model (DirectML GPU first on Windows).
  - *Note:* ONNX weights (`isnetis.onnx` / `birefnet-toonout-fp16.onnx`) live in `%LOCALAPPDATA%\CelCraft\models\` and are not bundled in git or the installer.

## OpenToonz and palette interop

- Import and export `.tlv` levels, `.tnz` scenes, `.gpl` palettes, sprite sheets and storyboards directly from the File menu or CLI/MCP.
