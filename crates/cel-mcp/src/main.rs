//! cel-mcp: CLI-first binary and pure-stdio MCP JSON-RPC 2024-11-05 server.
//!
//! Subcommands support human-readable and machine-readable `--json` output.
//! In `mcp` mode, stdout carries exclusively JSON-RPC line framing.
#![forbid(unsafe_code)]

mod mcp;

use cel_core::{dispatch, Command};
use clap::{Parser, Subcommand};
use serde_json::Value;
use std::sync::OnceLock;
use tokio::runtime::Runtime;

#[derive(Parser)]
#[command(
    name = "cel-mcp",
    version,
    about = "CelCraft CLI and FastMCP JSON-RPC server"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show animation engine status and memory metrics
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Create a new project
    ProjectNew {
        #[arg(long)]
        name: String,
        #[arg(long, default_value_t = 1920)]
        width: u32,
        #[arg(long, default_value_t = 1080)]
        height: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long)]
        json: bool,
    },
    /// List all swatches in the active palette
    PaletteList {
        #[arg(long)]
        json: bool,
    },
    /// Set or update a color swatch in the active palette
    PaletteSet {
        #[arg(long)]
        index: u16,
        #[arg(long)]
        name: String,
        #[arg(long)]
        r: f32,
        #[arg(long)]
        g: f32,
        #[arg(long)]
        b: f32,
        #[arg(long, default_value_t = 1.0)]
        a: f32,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect exposure matrix
    XsheetGet {
        #[arg(long)]
        column: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Set an exposure cell in the X-Sheet
    XsheetSetCell {
        #[arg(long)]
        column: String,
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        level_frame: u32,
        #[arg(long)]
        is_hold: bool,
        #[arg(long)]
        json: bool,
    },
    /// Inspect dual-channel 32-bit canvas memory metrics
    CanvasInfo {
        #[arg(long, default_value_t = 1920)]
        width: u32,
        #[arg(long, default_value_t = 1080)]
        height: u32,
        #[arg(long)]
        json: bool,
    },
    /// Seed a deterministic demo scene preset (ghibli, cyberpunk, retro80s)
    DemoScene {
        #[arg(long, default_value = "ghibli")]
        preset: String,
        #[arg(long)]
        json: bool,
    },
    /// Run as pure-stdio MCP JSON-RPC 2024-11-05 server
    Mcp,
}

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

fn print_output(val: &Value, json_mode: bool) {
    if json_mode {
        if let Ok(text) = serde_json::to_string_pretty(val) {
            println!("{text}");
        } else {
            println!("{{\"error\":\"failed to serialize json\"}}");
        }
    } else {
        if let Ok(text) = serde_json::to_string_pretty(val) {
            println!("{text}");
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.cmd {
        Cmd::Mcp => {
            mcp::run_stdio(rt())?;
        }
        Cmd::Status { json } => {
            let res = rt().block_on(dispatch(Command::Status));
            print_output(&res, json);
        }
        Cmd::ProjectNew {
            name,
            width,
            height,
            fps,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::ProjectNew {
                name,
                width,
                height,
                fps,
            }));
            print_output(&res, json);
        }
        Cmd::PaletteList { json } => {
            let res = rt().block_on(dispatch(Command::PaletteList));
            print_output(&res, json);
        }
        Cmd::PaletteSet {
            index,
            name,
            r,
            g,
            b,
            a,
            tag,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::PaletteSetSwatch {
                index,
                name,
                r,
                g,
                b,
                a,
                tag,
            }));
            print_output(&res, json);
        }
        Cmd::XsheetGet { column, json } => {
            let res = rt().block_on(dispatch(Command::XSheetGet { column }));
            print_output(&res, json);
        }
        Cmd::XsheetSetCell {
            column,
            frame,
            level_frame,
            is_hold,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::XSheetSetCell {
                column,
                frame,
                level_frame,
                is_hold,
            }));
            print_output(&res, json);
        }
        Cmd::CanvasInfo {
            width,
            height,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::CanvasInfo { width, height }));
            print_output(&res, json);
        }
        Cmd::DemoScene { preset, json } => {
            let res = rt().block_on(dispatch(Command::DemoScene { preset }));
            print_output(&res, json);
        }
    }

    Ok(())
}
