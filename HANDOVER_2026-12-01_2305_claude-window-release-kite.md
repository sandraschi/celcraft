# Handover 2026-12-01 23:05 - Claude - window pass, v2.5.0, kite

Continues `HANDOVER_2026-12-01_1415_claude-beta-gaps.md`.

## State

- `master` holds everything; v2.5.0 is the latest release (published 16:13, six assets, Windows only). Everything after it is under `[Unreleased]` in `CHANGELOG.md`.
- Local gate `cargo xtask ci` green, 117 tests passed, 2 ignored.

## Done since the last handover

1. **First look at the window.** Driven in the background (PostMessage clicks, PrintWindow captures; scripts in `d:\dev\repos\temp\cel_bg.ps1`, `cel_step.ps1`, `cel_win.ps1`, `cel_rec.ps1`, not in the repo). Video kept outside git at `demo-output/walkthrough/celcraft-walkthrough-2026-12-01.mp4`.
2. **Light skin fixed** (pale accent text, invisible sliders). `skins::legible` darkens text to 7:1 on light panels; a test bans raw text colours in `app.rs` / `chat_dock.rs`.
3. **Screenshots** in `docs/images/`, attributed, linked from the README. Welcome and both kite shots retaken at 23:03 with the new kite.
4. **Released v2.5.0** at Sandra's request.
5. **Kite flight:** climbs, stalls, drops about 200 px, rolls 0.7 rad (`kite_pose`, tested).
6. **Two-second kite loop:** loop length is per demo now (`DemoId::drawings()` / `frames()`): kite 24 drawings, cat and HUD 12 (their blink, flick and lock are keyed to drawing numbers).
7. **Ornate kite:** bowed sail, teal studded border, sunburst medallion in a teal halo, finials with streamers, five painted bows. Palette has 10 swatches.
8. **Bug found while updating docs:** four workstation actions (Commands menu render, EXR, ProRes) still wrote into `demo-output/`. Fixed, with a test in `paths.rs`.

## Not done

- No release for anything after v2.5.0.
- The Neon Alley Cat screenshot still shows v2.5.0 (unchanged demo, so still accurate).
- Window pass gaps: save and reopen, keyboard shortcuts, Ctrl+wheel zoom, the non-workstation tabs, the bucket result checked by pixel, clean-machine install.
- Layout defects seen: camera and Post-FX rows cut off at 1920 px, chat sidebar buttons over its title, large default UI scale.
- Still parked: AniCraft collision, machine-generated plates.

## Traps

- Background input to the egui window only works after the window has been foreground once (`cel_win.ps1 -Do front`); otherwise clicks are ignored without error.
- The default `render-animation` size is 640x360; pass `--width 1280 --height 720` to judge detail.
- `cargo fmt` reflows long lines, so an edit anchored on text written before a format run may not match.
- GitHub macOS runners were short this afternoon: two runs show cancelled jobs that never started. Not test failures.
