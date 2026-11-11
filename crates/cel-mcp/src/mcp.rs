//! cel-mcp: Pure-stdio JSON-RPC MCP 2024-11-05 server implementation.
//!
//! Stdout carries strictly line-delimited JSON-RPC messages.
//! Diagnostics and logs go to stderr via eprintln!.
#![forbid(unsafe_code)]

use cel_core::{dispatch, Command};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};
use tokio::runtime::Runtime;

pub const PROTOCOL_VERSION: &str = "2024-11-05";

type Args = Map<String, Value>;

struct Tool {
    name: &'static str,
    description: &'static str,
    schema: fn() -> Value,
    build: fn(&Args) -> Result<Command, String>,
}

fn obj(props: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": props,
        "required": required
    })
}

fn req_str(a: &Args, key: &str) -> Result<String, String> {
    match a.get(key) {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s.clone()),
        Some(_) => Err(format!("argument `{key}` must be a non-empty string")),
        None => Err(format!("missing required argument `{key}`")),
    }
}

fn req_u32(a: &Args, key: &str) -> Result<u32, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n
            .as_u64()
            .map(|v| v as u32)
            .ok_or_else(|| format!("`{key}` must be an unsigned integer")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn req_f32(a: &Args, key: &str) -> Result<f32, String> {
    match a.get(key) {
        Some(Value::Number(n)) => n
            .as_f64()
            .map(|v| v as f32)
            .ok_or_else(|| format!("`{key}` must be a float")),
        None => Err(format!("missing required argument `{key}`")),
        Some(_) => Err(format!("`{key}` must be a number")),
    }
}

fn opt_str(a: &Args, key: &str) -> Result<Option<String>, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.trim().is_empty() => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(format!("`{key}` must be a string")),
    }
}

fn opt_bool(a: &Args, key: &str) -> Result<bool, String> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(format!("`{key}` must be a boolean")),
    }
}

fn tools() -> &'static [Tool] {
    &[
        Tool {
            name: "cel_status",
            description: "Query CelCraft animation engine health, active crates, and memory status.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::Status),
        },
        Tool {
            name: "cel_project_new",
            description: "Create a new CelCraft animation project with name, resolution, and frame rate.",
            schema: || obj(json!({
                "name": { "type": "string", "description": "Project title" },
                "width": { "type": "integer", "description": "Width in pixels (e.g. 1920)" },
                "height": { "type": "integer", "description": "Height in pixels (e.g. 1080)" },
                "fps": { "type": "number", "description": "Playback frame rate (e.g. 24.0)" }
            }), &["name", "width", "height", "fps"]),
            build: |a| Ok(Command::ProjectNew {
                name: req_str(a, "name")?,
                width: req_u32(a, "width")?,
                height: req_u32(a, "height")?,
                fps: req_f32(a, "fps")?,
            }),
        },
        Tool {
            name: "cel_palette_list",
            description: "List all swatches in the active animation palette LUT.",
            schema: || obj(json!({}), &[]),
            build: |_| Ok(Command::PaletteList),
        },
        Tool {
            name: "cel_palette_set",
            description: "Set or recolor a swatch in the active palette (swatch index 1..4095).",
            schema: || obj(json!({
                "index": { "type": "integer", "description": "Swatch index (1..4095)" },
                "name": { "type": "string", "description": "Swatch name (e.g. Skin_Shadow)" },
                "r": { "type": "number", "description": "Red channel (0.0 to 1.0)" },
                "g": { "type": "number", "description": "Green channel (0.0 to 1.0)" },
                "b": { "type": "number", "description": "Blue channel (0.0 to 1.0)" },
                "a": { "type": "number", "description": "Alpha channel (0.0 to 1.0)" },
                "tag": { "type": "string", "description": "Optional category tag" }
            }), &["index", "name", "r", "g", "b", "a"]),
            build: |a| Ok(Command::PaletteSetSwatch {
                index: req_u32(a, "index")? as u16,
                name: req_str(a, "name")?,
                r: req_f32(a, "r")?,
                g: req_f32(a, "g")?,
                b: req_f32(a, "b")?,
                a: req_f32(a, "a")?,
                tag: opt_str(a, "tag")?,
            }),
        },
        Tool {
            name: "cel_xsheet_get",
            description: "Read X-Sheet matrix exposures across frames and columns.",
            schema: || obj(json!({
                "column": { "type": "string", "description": "Optional column name to filter" }
            }), &[]),
            build: |a| Ok(Command::XSheetGet {
                column: opt_str(a, "column")?,
            }),
        },
        Tool {
            name: "cel_xsheet_set_cell",
            description: "Assign an animation drawing/exposure to a specific frame and column in the X-Sheet.",
            schema: || obj(json!({
                "column": { "type": "string", "description": "Target column name (e.g. Col_A)" },
                "frame": { "type": "integer", "description": "Timeline frame index (1-based)" },
                "level_frame": { "type": "integer", "description": "Drawing index in level" },
                "is_hold": { "type": "boolean", "description": "True if this is an extended hold" }
            }), &["column", "frame", "level_frame"]),
            build: |a| Ok(Command::XSheetSetCell {
                column: req_str(a, "column")?,
                frame: req_u32(a, "frame")?,
                level_frame: req_u32(a, "level_frame")?,
                is_hold: opt_bool(a, "is_hold")?,
            }),
        },
        Tool {
            name: "cel_canvas_info",
            description: "Inspect 32-bit dual-channel packed canvas memory metrics for a given resolution.",
            schema: || obj(json!({
                "width": { "type": "integer", "description": "Canvas width" },
                "height": { "type": "integer", "description": "Canvas height" }
            }), &["width", "height"]),
            build: |a| Ok(Command::CanvasInfo {
                width: req_u32(a, "width")?,
                height: req_u32(a, "height")?,
            }),
        },
        Tool {
            name: "cel_demo_scene",
            description: "Seed a complete deterministic animation production preset (ghibli, cyberpunk, retro80s).",
            schema: || obj(json!({
                "preset": { "type": "string", "description": "Preset identifier: ghibli, cyberpunk, or retro80s" }
            }), &["preset"]),
            build: |a| Ok(Command::DemoScene {
                preset: req_str(a, "preset")?,
            }),
        },
    ]
}

/// Run the stdio JSON-RPC loop.
pub fn run_stdio(rt: &Runtime) -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();

    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            line.clear();
            continue;
        }

        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("parse error: {e}") }
                });
                writeln!(writer, "{}", err_resp)?;
                writer.flush()?;
                line.clear();
                continue;
            }
        };

        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");

        // Notifications (no id) require no response
        if id.is_none() {
            line.clear();
            continue;
        }
        let req_id = id.unwrap_or(Value::Null);

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {
                        "tools": { "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "cel-mcp",
                        "version": "0.1.0"
                    }
                }
            }),
            "tools/list" => {
                let tool_list: Vec<Value> = tools()
                    .iter()
                    .map(|t| {
                        json!({
                            "name": t.name,
                            "description": t.description,
                            "inputSchema": (t.schema)()
                        })
                    })
                    .collect();
                json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": { "tools": tool_list }
                })
            }
            "tools/call" => {
                let params = msg.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let empty_map = Map::new();
                let arguments = params
                    .get("arguments")
                    .and_then(|a| a.as_object())
                    .unwrap_or(&empty_map);

                if let Some(tool) = tools().iter().find(|t| t.name == tool_name) {
                    match (tool.build)(arguments) {
                        Ok(cmd) => {
                            let result_val = rt.block_on(dispatch(cmd));
                            json!({
                                "jsonrpc": "2.0",
                                "id": req_id,
                                "result": {
                                    "content": [{
                                        "type": "text",
                                        "text": serde_json::to_string_pretty(&result_val).unwrap_or_default()
                                    }]
                                }
                            })
                        }
                        Err(build_err) => json!({
                            "jsonrpc": "2.0",
                            "id": req_id,
                            "result": {
                                "isError": true,
                                "content": [{
                                    "type": "text",
                                    "text": format!("invalid arguments for {tool_name}: {build_err}")
                                }]
                            }
                        }),
                    }
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "error": { "code": -32601, "message": format!("unknown tool: {tool_name}") }
                    })
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": { "code": -32601, "message": format!("unsupported method: {method}") }
            }),
        };

        writeln!(writer, "{}", response)?;
        writer.flush()?;
        line.clear();
    }

    Ok(())
}
