//! cel-ui: L3 Pure-Rust desktop animation workstation.
//!
//! `--smoke` executes headless verification (no window) and exits 0/1.
#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod chat_dock;
mod depot;
mod kanban;
mod paths;
mod sections;
mod skins;
mod tofu_guard;
mod viewport;
mod welcome;

use app::CelApp;
use std::sync::OnceLock;
use tokio::runtime::Runtime;

fn rt() -> &'static Runtime {
    static RT: OnceLock<Runtime> = OnceLock::new();
    RT.get_or_init(|| match Runtime::new() {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("failed to initialize tokio runtime: {e}");
            std::process::exit(1);
        }
    })
}

/// Window, taskbar and Alt-Tab icon, decoded from the checked-in PNG.
/// A bad asset can never prevent the window from opening: callers skip
/// the icon when decoding fails, and `bundled_window_icon_decodes` pins
/// the bytes in CI.
fn app_icon() -> Option<eframe::egui::IconData> {
    let png: &[u8] = include_bytes!("../assets/icon-256.png");
    eframe::icon_data::from_png_bytes(png).ok()
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--smoke") {
        let code = CelApp::smoke(rt());
        std::process::exit(code);
    }

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 800.0])
        .with_min_inner_size([960.0, 600.0])
        .with_title("CelCraft - Animation Workstation")
        .with_app_id("ai.sandraschi.celcraft");
    if let Some(icon) = app_icon() {
        viewport = viewport.with_icon(icon);
    }
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "CelCraft",
        native_options,
        Box::new(|cc| Ok(Box::new(CelApp::new(cc)))),
    )
}

#[cfg(test)]
mod icon_tests {
    #[test]
    fn bundled_window_icon_decodes() {
        let png: &[u8] = include_bytes!("../assets/icon-256.png");
        assert!(eframe::icon_data::from_png_bytes(png).is_ok());
    }
}
