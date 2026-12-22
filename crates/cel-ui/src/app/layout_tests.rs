//! The whole workstation window, run headless through `egui_kittest`: what is
//! on screen by default, what is folded away, and how much room the stage gets.

use super::CelApp;
use eframe::egui::Vec2;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_kittest::Harness;

/// The window with default settings and no welcome screen over it.
fn window(size: Vec2, setup: impl FnOnce(&mut CelApp)) -> Harness<'static, CelApp> {
    window_with(Harness::builder(), size, setup)
}

fn window_with(
    builder: egui_kittest::HarnessBuilder<CelApp>,
    size: Vec2,
    setup: impl FnOnce(&mut CelApp),
) -> Harness<'static, CelApp> {
    let mut app = CelApp {
        settings: crate::sections::AppSettings::default(),
        ..Default::default()
    };
    app.welcome.open = false;
    app.chat_dock.open = app.settings.layout.chat;
    setup(&mut app);
    let mut harness = builder.with_size(size).build_eframe(move |_cc| app);
    harness.run_steps(4);
    harness
}

fn on_screen(h: &Harness<'_, CelApp>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

/// Sandra, 2026-12-22: the UI is too dense, fold the less used features away.
#[test]
fn less_used_controls_start_folded() {
    let _guard = super::ui_tests::engine_lock();
    let h = window(Vec2::new(1280.0, 800.0), |_| {});
    for label in ["Hardness", "Focal", "Bloom", "Density", "Backward:"] {
        assert!(
            !on_screen(&h, label),
            "{label} is on screen before anyone asked for it"
        );
    }
    for label in ["Pen", "Bucket", "Eraser", "Play"] {
        assert!(on_screen(&h, label), "{label} is missing");
    }
}

#[test]
fn the_stage_is_the_biggest_thing_in_the_window() {
    let _guard = super::ui_tests::engine_lock();
    for (w, h) in [(1280.0_f32, 800.0_f32), (1920.0, 1080.0)] {
        let win = window(Vec2::new(w, h), |_| {});
        let stage = win.state().last_stage_rect.map_or(0.0, |r| r.height());
        assert!(stage >= 0.42 * h, "stage is {stage} px high in {w}x{h}");
    }
}

/// A folded section opens on a click, shows its controls, and folds again.
#[test]
fn a_section_opens_and_folds_on_click() {
    let _guard = super::ui_tests::engine_lock();
    let mut h = window(Vec2::new(1280.0, 800.0), |_| {});
    for (header, control) in [
        ("Brush details", "Hardness"),
        ("Onion skin", "Backward:"),
        ("Camera", "Focal"),
        ("Post-FX", "Bloom"),
        ("Atmosphere", "Density"),
    ] {
        h.get_by_label(header).click();
        h.run_steps(3);
        assert!(on_screen(&h, control), "{header} did not open");
        h.get_by_label(header).click();
        h.run_steps(3);
        assert!(!on_screen(&h, control), "{header} did not fold");
    }
}

/// A long palette must not push the folded headers out of sight.
#[test]
fn every_section_header_is_visible_without_scrolling() {
    let _guard = super::ui_tests::engine_lock();
    let h = window(Vec2::new(1280.0, 720.0), |app| {
        app.load_rich_demo(cel_core::demos::DemoId::MeadowKite);
        app.playing = false;
    });
    assert!(h.state().swatches.len() > 15);
    for header in [
        "Brush details",
        "Onion skin",
        "Camera",
        "Post-FX",
        "Atmosphere",
        "Dialogue",
        "Palette",
    ] {
        let bottom = h.get_by_label(header).rect().bottom();
        assert!(bottom < 650.0, "{header} ends at y {bottom}");
    }
    // Redrawing the stage does not wipe the message about the demo.
    assert!(h.state().status_text.starts_with("Loaded demo"));
}

#[test]
fn open_sections_survive_a_restart() {
    use crate::sections::{AppSettings, Section};
    let name = "layout-persist-test.json";
    let mut s = AppSettings::default();
    s.layout.toggle(Section::Camera);
    s.layout.toggle(Section::Palette);
    s.save_to(name);
    let back = AppSettings::load_from(name);
    assert!(back.layout.is_open(Section::Camera));
    assert!(!back.layout.is_open(Section::Palette));
    assert!(!back.layout.is_open(Section::Brush));
    let _ = std::fs::remove_file(crate::paths::data_dir().join(name));
}

/// With every section and the chat open, nothing runs off the right edge and
/// the side panel and chat leave the stage its place.
#[test]
fn no_widget_overflows_at_960_1280_1600_1920() {
    let _guard = super::ui_tests::engine_lock();
    for (w, h) in [
        (960.0_f32, 600.0_f32),
        (1280.0, 720.0),
        (1600.0, 900.0),
        (1920.0, 1080.0),
    ] {
        let win = window(Vec2::new(w, h), |app| {
            app.settings.layout = crate::sections::LayoutPrefs {
                brush: true,
                palette: true,
                onion: true,
                camera: true,
                post_fx: true,
                atmosphere: true,
                sound: true,
                shots: true,
                chat: true,
            };
            app.chat_dock.open = true;
            app.selected_tool = "Select".into();
        });
        for node in win.query_all(egui_kittest::kittest::By::new()) {
            // The root of the tree has no rectangle of its own.
            let Some(r) = node.accesskit_node().bounding_box() else {
                continue;
            };
            assert!(
                r.x1 <= f64::from(w) + 1.0,
                "{:?} ends at {} in a {w} px window",
                node.accesskit_node().label(),
                r.x1
            );
        }
        let stage = win.state().last_stage_rect;
        assert!(
            stage.is_some_and(|r| r.width() > 200.0 && r.height() >= 160.0),
            "stage {stage:?} in {w}x{h}"
        );
    }
}

/// The harness prefers a software adapter, which on Windows (WARP) loses its
/// device at once. Pictures want the real one.
fn real_gpu() -> eframe::egui_wgpu::WgpuSetup {
    use eframe::egui_wgpu::{wgpu::DeviceType, WgpuSetup};
    let mut setup = egui_kittest::wgpu::default_wgpu_setup();
    if let WgpuSetup::CreateNew(new) = &mut setup {
        new.native_adapter_selector = Some(std::sync::Arc::new(|adapters, _surface| {
            adapters
                .iter()
                .find(|a| a.get_info().device_type != DeviceType::Cpu)
                .cloned()
                .ok_or_else(|| "no GPU adapter".to_owned())
        }));
    }
    setup
}

/// Not a check: writes pictures of the window for a person to look at.
/// `CELCRAFT_SHOTS=<folder> cargo test -p cel-ui window_pictures -- --ignored`
#[test]
#[ignore = "needs a GPU adapter and a folder in CELCRAFT_SHOTS"]
fn window_pictures() {
    let _guard = super::ui_tests::engine_lock();
    let Some(dir) = std::env::var_os("CELCRAFT_SHOTS").map(std::path::PathBuf::from) else {
        return;
    };
    let _ = std::fs::create_dir_all(&dir);
    for (name, size, light, open) in [
        ("dark-1280", Vec2::new(1280.0, 800.0), false, false),
        ("dark-1920", Vec2::new(1920.0, 1080.0), false, false),
        ("light-1280", Vec2::new(1280.0, 800.0), true, false),
        ("open-1920", Vec2::new(1920.0, 1080.0), false, true),
    ] {
        let gpu = Harness::builder().wgpu_setup(real_gpu());
        let mut h = window_with(gpu, size, |app| {
            if light {
                app.settings.skin = crate::skins::SkinId::DaylightStudio;
            }
            app.load_rich_demo(cel_core::demos::DemoId::MeadowKite);
            app.playing = false;
            if open {
                app.settings.layout.camera = true;
                app.settings.layout.post_fx = true;
                app.settings.layout.shots = true;
                app.chat_dock.open = true;
            }
        });
        let image = h.render();
        assert!(image.is_ok(), "{name}: {:?}", image.as_ref().err());
        if let Ok(image) = image {
            assert!(image.save(dir.join(format!("{name}.png"))).is_ok());
        }
    }
}
