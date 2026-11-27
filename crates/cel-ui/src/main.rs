//! cel-ui: L3 Pure-Rust desktop animation workstation.
//!
//! `--smoke` executes headless verification (no window) and exits 0/1.
#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod chat_dock;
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

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--smoke") {
        let code = CelApp::smoke(rt());
        std::process::exit(code);
    }

    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([960.0, 600.0])
            .with_title("CelCraft — Animation Workstation"),
        ..Default::default()
    };

    eframe::run_native(
        "CelCraft",
        native_options,
        Box::new(|cc| Ok(Box::new(CelApp::new(cc)))),
    )
}
