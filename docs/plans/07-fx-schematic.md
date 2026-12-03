# Plan 07: effects as a node graph

**Goal:** effects are nodes wired between columns and the output, each with animatable parameters, instead of one fixed chain applied to the whole frame.

**Manual chapters:** "Applying Effects" (FX schematic, FX settings, the effect list), "Using the Particles Effect", "Previewing and Rendering". **Depends on:** plan 06 (channels, node-graph widget). **Size:** 4 to 5 sessions for the graph and a first set of about 25 effects.

## Current state

- `PostFxConfig` on the project: bloom strength, sun shafts (with sun position), rim light, grain, grade preset (`golden_hour`, `twilight`, `pastoral`, `cyberpunk_neon`, `retro_80s`, none). Applied once to the composited frame in `cel-render/src/postfx.rs` (CPU) with a wgpu path in `gpu.rs`.
- `ParticleConfig`: kind (rain, snow, petals, dust motes), density, wind, fall speed, size, opacity; drawn over the frame (`particles.rs`).
- Layer blend modes: normal, multiply, screen, add, overlay.
- 2.5D rim light from normal maps synthesised from the cel silhouette (`normal_map.rs`).
- `animation.rs` has an older "evaluator DAG" for `RenderFrame` (metadata only). Read it before designing; reuse or retire it, do not leave two graphs.

## Target model

```
FxGraph { nodes: Vec<FxNode>, output: NodeId }
FxNode  { id, kind: Column(n) | Fx(FxKind) | Xsheet | Output | MacroIn..., inputs: Vec<Port -> NodeId>, params: map<name, Channel>, enabled }
```

Default graph for a new scene and for every old file: each column feeds an implicit over-composite ("xsheet" node) into the output, then the legacy `PostFxConfig` as one `LegacyLook` node so existing projects render identically. Evaluation is pull-based per frame with a per-node cache keyed by (node, frame, render size, upstream hash).

Images in the graph are premultiplied RGBA f32 at render size plus an optional depth value per layer (needed for the existing parallax and depth of field).

## First effect set (names follow the target's menu groups; exact list **UNVERIFIED**, take it from the manual's effect chapter)

- **Layer blending:** over, add, multiply, screen, overlay (exist as blend modes; become nodes), cross dissolve, matte in, matte out, visible matte in, erode/dilate.
- **Blur:** blur, directional blur, radial blur, spin blur, local blur (controlled by a second input), motion blur (from the object's movement, plan 06).
- **Light:** glow, backlit, body highlight, cast shadow, light spot, target spot, lens flare; the existing bloom, sun shafts and rim light become nodes here.
- **Gradient and background:** linear, radial, multi-radial, diamond, colour card, checkerboard.
- **Image adjust:** brightness/contrast, levels, tone curve, hue/saturation, colour balance, invert, channel mixer, gamma, posterise, despeckle, sharpen, transparency.
- **Distort:** free distort (corner pin), random wave, ripple, warp (displacement by a second input), perlin noise.
- **Noise and stylise:** noise, salt and pepper, grain (exists), emboss, mosaic, solarise.
- **Palette-aware (unique to painted levels):** palette filter, **ink and paint split effects** that act on chosen style indices only (art contour, external palette, colour by style). These need the cel's indices, so column nodes must expose an index image beside RGBA.
- **Particles:** the target's particle effect is a large system (birth rate, lifetime, gravity, wind, friction, size, rotation, animation of the source level, control images). Map the four built-in kinds onto a general emitter with those parameters; full parity is a plan of its own.

## Steps

1. **Read `animation.rs`'s DAG and the effect chapter;** write the real effect list and each effect's parameters into "Findings".
2. **Graph core** `cel-render/src/fxgraph.rs`: types, topological evaluation, cache, cycle detection, serde. No effects yet. The compositor calls the graph instead of the fixed chain.
3. **Migration node** `LegacyLook`; assert all three demos render byte-identical frames before and after.
4. **Effect trait:** `fn render(&self, inputs: &[Image], params: &Params, ctx: &FrameCtx) -> Image` and `fn bounds(...)` for effects that grow the image (blur, glow). CPU first; GPU versions only where measurement says so.
5. **Implement in groups** of about five effects per commit, each with a pixel test on a tiny synthetic image and, where the sample scenes use it, an oracle comparison.
6. **Commands:** `FxAdd { kind, after }`, `FxRemove`, `FxConnect { from, to, port }`, `FxSetParam { node, param, frame, value }`, `FxList`, `FxEnable`, `FxMacroCreate/Explode`, `FxPresetSave/Load`.
7. **Schematic panel** with the node widget from plan 06: add from a searchable browser, wire, group, macro, toggle; **FX Settings** panel with sliders bound to channels (key icon per parameter, as in plan 06); viewer shows the selected node's output ("preview FX").
8. **Function editor** tree gains the FX branch.
9. **Import:** plan 01 kept the scene's effect graph opaque; now parse it and map known effect ids to CelCraft kinds; unknown effects become pass-through nodes that keep their XML for round-trip and show a warning badge.
10. **Sub-frame and motion blur, render settings** (shrink, step, gamma, multi-threading, output formats) per "Previewing and Rendering".

## Tests to write first

`default_graph_equals_the_old_over_composite`, `legacy_look_node_reproduces_every_demo_frame`, `a_cycle_is_rejected_when_connecting`, `disabling_a_node_passes_its_first_input_through`, `the_cache_is_invalidated_by_an_upstream_parameter_change`, one `<effect>_on_a_known_image` test per effect, `matte_in_keeps_only_pixels_inside_the_matte`, `palette_filter_touches_only_the_chosen_style_indices`, `an_unknown_imported_effect_round_trips_unchanged`.

## Acceptance

A sample scene that uses effects renders within the visual threshold for every effect CelCraft claims to support, and the claim list in `docs/target-app-parity.md` names exactly those.

## Traps

- Two render paths (CPU and wgpu) must agree; the existing parity tests compare them. Add each effect to both or mark it CPU-only explicitly.
- CI machines have no GPU; anything GPU-only is untested there.
- Effects with names of studios, directors or franchises in the target's list must be renamed descriptively here (naming gate).
- Never port or read the reference's effect code (`docs/CLEAN_ROOM.md`). Parameter names and visible behaviour, observed by running the reference, are fair to match.

## Findings

(Empty.)
