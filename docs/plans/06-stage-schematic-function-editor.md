# Plan 06: stage objects, movement and the function editor

**Goal:** every column, pegbar and camera is a stage object with animatable channels, parented in a tree, edited on the stage with the Animate tool and in a spreadsheet and curve editor.

**Manual chapters:** "Creating Movements", "Editing Using Spreadsheet and Curves", the stage half of the schematic chapter. **Depends on:** plan 02. **Size:** 4 sessions.

## Current state

- One camera: `MultiplaneCamera` with `pos_x, pos_y, pos_z, focal_distance, aperture`; `CameraKeyframe { frame, pos_*, focal_distance, aperture, easing }`; `Project::camera_at(frame)` interpolates with one easing per key (`CameraEasing`: linear, ease in, ease out, ease in-out).
- Layers have a static `z_depth`, `opacity`, `blend`. Nothing but the camera moves.
- Parallax: `cel-render/src/multiplane.rs` `parallax_fix` (rest-pose relative: scale `z/(z-pos_z)`, pan `pos*focal/z`). CPU and GPU share it.
- Commands: `ConfigureMultiplaneCamera`, `SetCameraKeyframe`, `ListCameraKeyframes`.

## Target model

```
StageObject { id, kind: Table | Camera(n) | Column(n) | Pegbar(n), name, parent: id, parent_handle, handle,
              channels: { x, y, z, so (stacking order), rotation, scale_x, scale_y, scale (global), shear, path_pos },
              centre: (x, y), status: XY | Path, path: Option<MotionPath> }
Channel   = Vec<Keyframe { frame, value, segment: SegmentKind, speed_in, speed_out, step }> plus default value
SegmentKind = Linear | SpeedInOut | EaseInOut | EaseInOutPercent | Exponential | Expression(String) | File | Constant | SimilarShape
```

World transform of an object = parent's transform times its own, evaluated at the frame. A column's cel is drawn with its object's transform, then the camera's inverse, then depth parallax from `z`. The existing camera keyframes migrate to the camera object's channels (x, y, z keep their meaning; `focal_distance` and `aperture` stay camera properties with channels of their own).

Units: the target uses inches or field units with a DPI; CelCraft uses project pixels. Store pixels; convert on import and export (plan 01).

## Steps

1. **Channel maths in `cel-core/src/channel.rs`,** pure functions, heavily tested: evaluate each segment kind at a frame. Linear, constant, ease in-out and speed in-out (cubic with handles) first; exponential; then expressions.
2. **Expressions.** The target supports mathematical expressions referring to other channels and the frame number. Search crates.io for a small expression evaluator before writing one (`evalexpr`, `meval` or `fasteval` are candidates; check licences and maintenance). Variables: `frame`, `t`, and `<object>.<channel>` references; detect cycles.
3. **Stage tree** in `Project`: default objects table, camera1, one per column, each column parented to the table. Migration from old files. `SceneLayer.z_depth` moves into the column object's `z` channel default.
4. **Compositor:** build each column's matrix from the tree; rotation and scale need resampling of cels (bilinear for full-colour, nearest for ink and paint indices then antialias from tone; decide and test). `parallax_fix` stays the depth step.
5. **Commands:** `StageObjectList`, `StageObjectSet { id, channel, frame, value }`, `StageKeyRemove`, `StageSegmentSet { id, channel, frame, kind, params }`, `StageParent { child, parent, handle }`, `PegbarAdd`, `CameraAdd`, `CameraActivate`, `StageCentreSet`. Keep `SetCameraKeyframe` as a wrapper.
6. **Animate tool** on the stage: with a column or pegbar selected, drag to move; modes position, rotation, scale, shear, centre; a key icon in the tool bar sets a key at the current frame on all channels; auto-key on change when a key already exists on the channel (the target's rule: editing a value on an animated channel creates a key). Show the motion path of the selected object with frame ticks.
7. **Motion paths.** A spline object; a column in `Path` status follows it by `path_pos` (0 to 100 percent), with "path + aim" rotating along the tangent. Do after everything else here.
8. **Function editor panel:** left a tree (Stage > objects > channels, later FX), a spreadsheet (frames by channels, editable cells, key cells highlighted) and a curve view (pan, zoom, select keys, drag handles, segment-kind dropdown, step). Toggle between spreadsheet and curve like the target.
9. **Stage schematic panel:** nodes for table, cameras, pegbars, columns; drag a wire to parent; the port picker chooses the handle (later, with hooks). Use an existing egui node-graph crate if one fits (search crates.io: `egui-snarl`, `egui_node_graph2`); it will be reused by plan 07.
10. **Camera view extras:** several cameras with one active; camera rotation; field guide and safe-area overlays; the stage's "Camera View" versus "3D View" (skip 3D view).
11. **Docs, demos:** use the new channels in one demo (for example the kite as a pegbar-parented group) so the feature is exercised by a bundled scene.

## Tests to write first

- Channels: `linear_segment_midpoint`, `ease_in_out_is_symmetric_and_monotone`, `speed_in_out_matches_cubic_with_given_handles`, `constant_segment_holds_until_next_key`, `step_two_updates_every_second_frame`, `expression_reads_another_channel_and_the_frame`, `expression_cycle_is_an_error_not_a_hang`.
- Tree: `child_inherits_parent_translation_and_rotation`, `reparenting_keeps_world_position_when_asked`, `old_camera_keyframes_migrate_to_channels_with_identical_frames` (render every frame of the three demos before and after; identical pixels).
- Compositor: `a_rotated_column_keeps_its_paint_inside_its_ink`.
- UI: `dragging_with_the_animate_tool_sets_a_key_only_if_the_channel_is_animated`.

## Acceptance

A sample scene from plan 00 with a camera move and a pegbar-parented column renders within the visual threshold of `tcomposer`'s frames across the whole move.

## Traps

- The demos' camera tests assert key frames at `1, n+1, 2n`; keep them passing through the wrapper.
- Camera pan is in project pixels and scaled by render size in `compose_delivery_rgba`; the same scaling must apply to every object channel.
- Sign conventions (y up in the target's stage, y down in CelCraft's canvas) and rotation direction: decide once, in the import and export code only.
