# Camera, normal maps, post-FX and delivery

Composite multi-layer Z-stacks with camera moves, 2.5D character rim lighting and broadcast-grade master exports.

![CelCraft workstation in light theme showing Meadow Kite](../images/workstation-light-meadow-kite.png)

## Multi-layer Z-stack, camera and post-FX

- **Depth-sorted Z-stack**: supports `Normal`, `Multiply`, `Screen`, `Add` and `Overlay` blend modes across background plates and character cel columns.
- **Keyframed multiplane camera**: animate 3D parallax and bokeh depth-of-field across layers.
- **2.5D normal-map rim lighting**: synthesizes surface normals from Euclidean Distance Transforms on the GPU for crisp anime character rim lighting.
- **wgpu Post-FX & atmospheric particles**: bloom, sun shafts, color-grade presets, film grain and procedural rain/snow/dust particles.

## Delivery formats

- **PNG sequence, MP4 and GIF (`Ctrl+E` / `render-animation`)**: renders at project resolution and assembles MP4/GIF (plus `animation_dialogue.mp4` when dialogue WAV is loaded) via `ffmpeg` on `PATH` into `Documents\CelCraft\render`.
- **OpenEXR 16F (`File -> Export OpenEXR 16F` / `export-exr`)**: bit-exact 16-bit half-float frames for finishing in FilmCraft or compositors.
- **ProRes 4444 (`File -> Export ProRes 4444` / `export-pro-res`)**: streams `yuva444p10le` directly to `ffmpeg` stdin with zero temporary disk frames.
