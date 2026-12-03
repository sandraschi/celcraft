# Plan 10: people in the demos

**Goal:** a human character in the bundled demos, starting with a girl flying the kite in Meadow Kite. Sandra asked for this on 2026-12-01: young women in a soft, pastoral, hand-painted anime look.

**Depends on:** nothing technical. **Decision D2 is made (2026-12-02): route A, drawn by code.**

**Progress 2026-12-03:** the Kite Girl (route A) is built, in `crates/cel-core/src/demos.rs` (`draw_girl`, `girl_rig`, `kite_hand`, and a back-to-front painter `Cel::shape`). Done as designed below, with these differences: her layer is at depth 880, not 600, because at 600 the camera's push-in would pull her hand about 10 px off the kite's line; she is a separate level through a stopgap in `scene::cel_key_for_column` (a column reads `<level_id>_<n>` when its level has such drawings), not through plan 02. The six tests listed below exist (one renamed). Checked by eye at 1280x720 on drawings 1, 7, 13 and 19: the hand stays on the line, the silhouette reads as a person at thumbnail size, no fill leaks. Not done: walk cycle, a face, characters for the other two demos, retaken README screenshots. Sandra has not yet judged whether it is good enough to ship. **Size:** 1 to 2 sessions for route A.

## Rules that apply

- **Original characters only.** No existing character, no recognisable design from any film or series, and no studio, director or franchise name anywhere in code, docs, commit messages or swatch names (the naming gate fails the build).
- Tasteful, ordinary clothing and poses; this is a meadow scene for a public repository.
- Route B spends money and adds machine-generated assets: needs Sandra's explicit yes each time, and `ATTRIBUTION.md` must say so.

## Routes

- **A. Drawn by code (recommended first).** Same route as the kite and cat in `crates/cel-core/src/demos.rs`: Bezier ink through `Cel::curve/line/arc/ellipse`, `Cel::fill`, `Cel::shade`. No cost, no licence question, exercises the real ink and fill code. The result is clean and simple, like the cat; it will not look like a painted feature film. Be honest about that in the changelog.
- **B. Generated drawings** traced or imported as full-colour levels. Closer to painterly; costs credit; worsens the open "generated assets" beta question.
- **C. Hand-drawn in the app** by a person. Best story for a drawing tool; needs plans 02 and 04 first.

## Route A design: "Kite Girl"

Scene facts (`demos.rs`): project 1280x720, plate at depth 1600, kite cel layer at depth 900, kite loop 24 drawings on twos (48 frames), `kite_phase(drawing)` gives the loop angle, `kite_pose(drawing) -> (centre, tilt)`, the flying line is a cubic from the kite's bridle to the fixed point `(540, 760)` below the frame with a control point that follows the kite.

1. **Staging.** The girl stands lower left, seen from behind in three-quarter view, feet out of frame or in the grass at about y 700, head near y 430, about 260 px tall, at x about 400 to 470. Seen from behind avoids the hardest part (a face) and reads naturally for someone watching a kite. The line ends in her raised hand instead of `(540, 760)`.
2. **Her own level and layer.** A second cel column `Col_B` (the X-sheet already has it) with its own `SceneLayer` at depth about 600 (in front of the kite's 900), so parallax separates her from the kite and plate. If plan 02 is not done, check whether a second cel column composites today (`LayerSource::CelColumn { column }` suggests yes); add a test `two_cel_columns_composite_as_separate_layers` first.
3. **Construction** (all in the character's local frame, then translated):
   - Torso and dress: a bell-shaped dress from four curves, a waist sash; short sleeves; two legs below the hem, simple shoes or bare feet hidden by grass (draw a few grass-blade ink strokes in front, painted the plate's green, on her layer so she sits in the meadow).
   - Head: ellipse; neck; a straw hat with a wide brim (ellipse plus crown) and a ribbon is a strong silhouette and hides the hairline.
   - Hair: shoulder-length, three or four locks as closed curve shapes below the hat.
   - Arms: right arm raised toward the kite (upper arm, forearm as tapered curves from shoulder to hand), left arm lower holding the reel; hands as small rounded shapes.
   - Palette (new swatches, added after the kite's ten; give them plain names): skin, skin shade, dress (soft white or pale blue), dress shade, sash and hat ribbon (reuse kite red), hair (dark brown), hair shade, hat straw, hat shade, shoe.
4. **Animation, driven by the same phase as the kite** so one wind moves everything:
   - Raised hand follows the line: aim the forearm at the kite's bridle point; move the hand a few pixels along that direction with the line tension (use the kite's vertical speed: pulling when it drops, giving when it climbs).
   - Body sway: lean the torso 2 to 4 degrees toward the pull, with a small delay (phase offset about 0.4 rad) so it reads as reaction.
   - Secondary motion with further delays: hem and sash flutter (control points on sine of phase with 2x and 3x harmonics, like the kite tail's `sway`), hair locks and hat ribbon blowing to the side the wind pushes the kite, hat brim tilt.
   - On twos, like the kite, so both columns are 24 drawings.
5. **Line attachment.** Replace the fixed endpoint in `draw_kite` with the hand position function shared by both drawings: `fn kite_hand(drawing) -> Pt`. Keep the line on the kite's cel (it is behind her hand) or split it: upper part on the kite layer, the last short stretch on her layer.
6. **Fill safety.** Every closed shape gets its seed from its own geometry (centroid of its control polygon, as the kite does). The test `every_demo_drawing_is_inked_and_painted_without_leaking` catches a leaked fill (paint over one eighth of the sheet) but it currently counts canvases as `demo.drawings()`; with two columns the canvas count doubles. Update that test deliberately.
7. **Look at it.** Render at 1280x720 (`--width 1280 --height 720`), cut close-ups of four drawings, check: silhouette reads as a person at thumbnail size, no fill leaks, no ink gaps, hand meets line in every drawing, nothing leaves the frame. Iterate on proportions; the first attempt at any figure drawn by coordinates looks wrong.
8. **Docs:** demo summary and meta strings (tested), README demo paragraph, HELP, changelog, screenshots (`docs/images`, gate requires attribution rows).

## Tests to write first

- `the_kite_line_ends_in_her_hand_on_every_drawing` (distance between line endpoint and `kite_hand` under 2 px).
- `the_girl_has_skin_dress_hair_and_hat_painted` (pixel counts per swatch, each with its shade, like `the_kite_is_ornate_not_four_flat_triangles`).
- `her_arm_follows_the_kite` (forearm angle correlates with kite position: assert the hand's x moves the same direction as the kite's x across the loop).
- `hair_and_hem_move_more_than_the_torso` (secondary motion amplitude larger than body sway).
- `two_cel_columns_composite_as_separate_layers`.
- `she_stays_inside_the_frame`.

## After the first character

- A second pose demo: the girl walking through the meadow needs a walk cycle (contact, down, passing, up for each leg: 8 key poses, 12 drawings on twos is a brisk walk). Do it with a small 2D limb rig in code (hip, knee, ankle angles from a table of key poses, interpolated) rather than hand-typed coordinates per drawing.
- A face (front view) needs eyes, brows, nose hint, mouth: plan mouth shapes A I U E O so the existing lip-sync column can drive it.
- Characters for the alley and cockpit demos.

## Acceptance

Sandra looks at the render and says it is good enough to ship in the demo. Until then it stays unreleased.
