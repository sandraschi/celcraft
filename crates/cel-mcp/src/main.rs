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
    /// Run directional autogap detection to bridge line art gaps
    AutogapBridge {
        #[arg(long)]
        max_gap: Option<f32>,
        #[arg(long)]
        cone_angle: Option<f32>,
        #[arg(long)]
        json: bool,
    },
    /// Execute anti-aliasing aware scanline flood fill
    FloodFill {
        #[arg(long)]
        seed_x: u32,
        #[arg(long)]
        seed_y: u32,
        #[arg(long)]
        paint_style: u16,
        #[arg(long)]
        use_autogap: bool,
        #[arg(long)]
        json: bool,
    },
    /// Place a non-destructive vector tape Bézier guide line
    VectorTapeAdd {
        #[arg(long)]
        x0: f32,
        #[arg(long)]
        y0: f32,
        #[arg(long)]
        x1: f32,
        #[arg(long)]
        y1: f32,
        #[arg(long)]
        x2: f32,
        #[arg(long)]
        y2: f32,
        #[arg(long)]
        json: bool,
    },
    /// Compute Acme/Oxberry peg alignment registration
    PegAlign {
        #[arg(long)]
        center_x: f64,
        #[arg(long)]
        center_y: f64,
        #[arg(long)]
        angle_deg: f64,
        #[arg(long)]
        json: bool,
    },
    /// Run Sauvola adaptive binarization on pencil line scan
    BinarizeScan {
        #[arg(long, default_value_t = 100)]
        width: usize,
        #[arg(long, default_value_t = 100)]
        height: usize,
        #[arg(long)]
        window_radius: Option<u32>,
        #[arg(long)]
        k: Option<f64>,
        #[arg(long)]
        json: bool,
    },
    /// Render a frame with DAG nodes and optional 2.5D normal mapping
    RenderFrame {
        #[arg(long, default_value_t = 1)]
        frame: u32,
        #[arg(long, default_value = "exr")]
        format: String,
        #[arg(long)]
        enable_normal_map: bool,
        #[arg(long)]
        json: bool,
    },
    /// Synthesize 2.5D normal maps and rim lighting
    NormalMap {
        #[arg(long, default_value_t = 100)]
        width: usize,
        #[arg(long, default_value_t = 100)]
        height: usize,
        #[arg(long, default_value_t = 0.577)]
        lx: f32,
        #[arg(long, default_value_t = 0.577)]
        ly: f32,
        #[arg(long, default_value_t = 0.577)]
        lz: f32,
        #[arg(long)]
        json: bool,
    },
    /// Run Levinson-Durbin LPC formant lip-sync analysis
    LipSync {
        #[arg(long, default_value_t = 16000)]
        sample_rate: u32,
        #[arg(long, default_value_t = 24.0)]
        fps: f32,
        #[arg(long, default_value_t = 1.0)]
        duration: f32,
        #[arg(long)]
        json: bool,
    },
    /// Propagate region fill seeds using dense optical flow
    OpticalFlow {
        #[arg(long)]
        seed_x: u32,
        #[arg(long)]
        seed_y: u32,
        #[arg(long, default_value_t = 2)]
        shift_x: i32,
        #[arg(long, default_value_t = 1)]
        shift_y: i32,
        #[arg(long)]
        json: bool,
    },
    /// Clear an exposure cell at (column, frame) in the X-Sheet
    XsheetClear {
        #[arg(long)]
        column: String,
        #[arg(long)]
        frame: u32,
        #[arg(long)]
        json: bool,
    },
    /// Isolate a swatch index for audit inspection
    PaletteIsolate {
        #[arg(long)]
        index: Option<u16>,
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
        Cmd::AutogapBridge {
            max_gap,
            cone_angle,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AutogapBridge {
                max_gap_distance: max_gap,
                cone_angle_deg: cone_angle,
            }));
            print_output(&res, json);
        }
        Cmd::FloodFill {
            seed_x,
            seed_y,
            paint_style,
            use_autogap,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::FloodFill {
                seed_x,
                seed_y,
                paint_style,
                use_autogap,
            }));
            print_output(&res, json);
        }
        Cmd::VectorTapeAdd {
            x0,
            y0,
            x1,
            y1,
            x2,
            y2,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::VectorTapeAdd {
                p0: (x0, y0),
                p1: (x1, y1),
                p2: (x2, y2),
            }));
            print_output(&res, json);
        }
        Cmd::PegAlign {
            center_x,
            center_y,
            angle_deg,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::PegAlign {
                center_x,
                center_y,
                angle_deg,
            }));
            print_output(&res, json);
        }
        Cmd::BinarizeScan {
            width,
            height,
            window_radius,
            k,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::BinarizeScan {
                width,
                height,
                window_radius,
                k,
            }));
            print_output(&res, json);
        }
        Cmd::RenderFrame {
            frame,
            format,
            enable_normal_map,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::RenderFrame {
                frame_number: frame,
                format,
                enable_normal_map,
            }));
            print_output(&res, json);
        }
        Cmd::NormalMap {
            width,
            height,
            lx,
            ly,
            lz,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::NormalMapSynthesize {
                width,
                height,
                light_dir: [lx, ly, lz],
                ambient: None,
            }));
            print_output(&res, json);
        }
        Cmd::LipSync {
            sample_rate,
            fps,
            duration,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::AudioLipSync {
                sample_rate: Some(sample_rate),
                fps: Some(fps),
                duration_sec: Some(duration),
            }));
            print_output(&res, json);
        }
        Cmd::OpticalFlow {
            seed_x,
            seed_y,
            shift_x,
            shift_y,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::OpticalFlowPropagate {
                seed_x,
                seed_y,
                shift_x,
                shift_y,
            }));
            print_output(&res, json);
        }
        Cmd::XsheetClear {
            column,
            frame,
            json,
        } => {
            let res = rt().block_on(dispatch(Command::XSheetClearCell { column, frame }));
            print_output(&res, json);
        }
        Cmd::PaletteIsolate { index, json } => {
            let res = rt().block_on(dispatch(Command::PaletteIsolateSwatch { index }));
            print_output(&res, json);
        }
    }

    Ok(())
}
