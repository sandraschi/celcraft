//! Local-first Ctrl+J AI Chat Dock for CelCraft.
//!
//! Operates 100% offline with zero network sockets: inspects live project state,
//! searches embedded `HELP.md` and `skills/*/SKILL.md`, dispatches read-only
//! `cel_core::Command` queries in-process, and generates CLI/MCP snippets.
#![forbid(unsafe_code)]

use cel_core::skills::{skill_read, SKILLS};
use cel_core::{dispatch, Command};
use eframe::egui::{self, Color32, Frame, Margin, RichText, ScrollArea, Stroke, Ui};
use serde_json::Value;
use tokio::runtime::Runtime;

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: &'static str,
    pub content: String,
    pub snippet: Option<String>,
}

pub struct ChatContext<'a> {
    pub project_name: &'a str,
    pub resolution: &'a str,
    pub fps: f32,
    pub current_frame: u32,
    pub total_frames: u32,
    pub selected_tool: &'a str,
    pub swatch_count: usize,
}

pub struct ChatDockState {
    pub open: bool,
    pub maximized: bool,
    pub input: String,
    pub messages: Vec<ChatMessage>,
}

impl Default for ChatDockState {
    fn default() -> Self {
        Self {
            open: true,
            maximized: false,
            input: String::new(),
            messages: vec![ChatMessage {
                role: "assistant",
                content: "CelCraft Studio Assistant (hidable right sidebar, Ctrl+J).\nAsk about ink-and-paint, X-sheet timing, Post-FX, LPC lip-sync, OpenEXR/ProRes export, or bundled skills. Try:\n- \"status\"\n- \"palette\"\n- \"xsheet\"\n- \"cas\"\n- \"how do I export video?\"".into(),
                snippet: None,
            }],
        }
    }
}

impl ChatDockState {
    pub fn send_external_prompt(
        &mut self,
        prompt: String,
        rt: Option<&Runtime>,
        ctx_info: &ChatContext<'_>,
    ) {
        self.open = true;
        self.messages.push(ChatMessage {
            role: "user",
            content: prompt.clone(),
            snippet: None,
        });
        self.run_local_query(&prompt, rt, ctx_info);
    }
    pub fn ui(&mut self, ui: &mut Ui, rt: Option<&Runtime>, ctx_info: &ChatContext<'_>) {
        ui.horizontal(|ui| {
            ui.heading(
                RichText::new("CelCraft AI Chat (Ctrl+J)")
                    .color(crate::skins::legible(ui, Color32::from_rgb(0, 215, 235))),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("X")
                    .on_hover_text("Close Chat Dock")
                    .clicked()
                {
                    self.open = false;
                }
                let max_label = if self.maximized { "Restore" } else { "Expand" };
                if ui.small_button(max_label).clicked() {
                    self.maximized = !self.maximized;
                }
                if ui.small_button("Clear").clicked() {
                    self.messages.truncate(1);
                }
                if ui.small_button("Copy MD").clicked() {
                    let mut md = format!(
                        "# CelCraft Studio Chat Transcript\n\n- **Project:** {}\n\n---\n\n",
                        ctx_info.project_name
                    );
                    for m in &self.messages {
                        md.push_str(&format!("### {}\n\n{}\n\n", m.role, m.content));
                    }
                    ui.ctx().copy_text(md);
                }
                if ui.small_button("Export .md").clicked() {
                    let mut md = format!(
                        "# CelCraft Studio Chat Transcript\n\n- **Project:** {}\n\n---\n\n",
                        ctx_info.project_name
                    );
                    for m in &self.messages {
                        md.push_str(&format!("### {}\n\n{}\n\n", m.role, m.content));
                    }
                    let dir = std::env::var("LOCALAPPDATA")
                        .map(|d| std::path::PathBuf::from(d).join("CelCraft").join("chats"))
                        .unwrap_or_else(|_| std::path::PathBuf::from("chats"));
                    let ts = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    let path = dir.join(format!("chat_{ts}.md"));
                    if std::fs::create_dir_all(&dir).is_ok() && std::fs::write(&path, md).is_ok() {
                        self.messages.push(ChatMessage {
                            role: "assistant",
                            content: format!("Exported chat transcript to {}", path.display()),
                            snippet: None,
                        });
                    }
                }
            });
        });

        ui.label(
            RichText::new(format!(
                "Local-First • {} ({} @ {:.0} fps) • Frame {}/{} • Tool: {}",
                ctx_info.project_name,
                ctx_info.resolution,
                ctx_info.fps,
                ctx_info.current_frame,
                ctx_info.total_frames,
                ctx_info.selected_tool,
            ))
            .small()
            .color(crate::skins::legible(ui, Color32::from_rgb(160, 170, 180))),
        );
        ui.separator();

        // Quick local inspection chips
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Engine Status").clicked() {
                self.run_local_query("status", rt, ctx_info);
            }
            if ui.small_button("Palette").clicked() {
                self.run_local_query("palette", rt, ctx_info);
            }
            if ui.small_button("X-Sheet").clicked() {
                self.run_local_query("xsheet", rt, ctx_info);
            }
            if ui.small_button("CAS Dedupe").clicked() {
                self.run_local_query("cas", rt, ctx_info);
            }
            if ui.small_button("Bundled Skills").clicked() {
                self.run_local_query("skills", rt, ctx_info);
            }
        });
        ui.separator();

        // Message history
        let avail_h = (ui.available_height() - 78.0).max(120.0);
        ScrollArea::vertical()
            .id_salt("celcraft_chat_scroll")
            .max_height(avail_h)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for msg in &self.messages {
                    let is_user = msg.role == "user";
                    let bg = if is_user {
                        Color32::from_rgb(36, 48, 62)
                    } else {
                        Color32::from_rgb(28, 30, 36)
                    };
                    let title = if is_user { "You" } else { "CelCraft Local" };
                    let title_color = if is_user {
                        Color32::from_rgb(140, 200, 255)
                    } else {
                        Color32::from_rgb(0, 215, 235)
                    };

                    Frame::new()
                        .fill(bg)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(52, 56, 66)))
                        .inner_margin(Margin::same(8))
                        .corner_radius(6.0)
                        .show(ui, |ui| {
                            ui.label(RichText::new(title).strong().small().color(title_color));
                            ui.label(&msg.content);
                            if let Some(snippet) = &msg.snippet {
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.code(snippet);
                                    if ui.small_button("Copy").clicked() {
                                        ui.ctx().copy_text(snippet.clone());
                                    }
                                });
                            }
                        });
                    ui.add_space(6.0);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.input)
                    .hint_text("Ask locally (status, palette, lipsync, export, skills...)")
                    .desired_width((ui.available_width() - 62.0).max(120.0)),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Send").clicked() || enter) && !self.input.trim().is_empty() {
                let q = self.input.trim().to_string();
                self.input.clear();
                self.run_local_query(&q, rt, ctx_info);
                resp.request_focus();
            }
        });
    }

    fn run_local_query(&mut self, query: &str, rt: Option<&Runtime>, ctx_info: &ChatContext<'_>) {
        self.messages.push(ChatMessage {
            role: "user",
            content: query.to_string(),
            snippet: None,
        });

        let dispatch_sync = |cmd: Command| -> Value {
            match rt {
                Some(runtime) => runtime.block_on(dispatch(cmd)),
                None => {
                    serde_json::json!({ "status": "error", "error": "tokio runtime unavailable" })
                }
            }
        };

        let q = query.to_lowercase();
        let (reply, snippet) = if q == "status" || q.contains("engine") || q.contains("health") {
            let res = dispatch_sync(Command::Status);
            (
                format!(
                    "Engine Status:\n{}",
                    serde_json::to_string_pretty(&res).unwrap_or_default()
                ),
                Some("cel-mcp status --json".to_string()),
            )
        } else if q.contains("palette") || q.contains("swatch") {
            let res = dispatch_sync(Command::PaletteList);
            let count = res
                .get("swatches")
                .and_then(Value::as_array)
                .map_or(ctx_info.swatch_count, Vec::len);
            (
                format!(
                    "Active palette has {count} swatches. Use Isolate Swatch in the left Palette Studio to audit pinholes.\n{}",
                    serde_json::to_string_pretty(&res).unwrap_or_default()
                ),
                Some("cel-mcp palette-list --json".to_string()),
            )
        } else if q.contains("xsheet") || q.contains("x-sheet") || q.contains("exposure") {
            let res = dispatch_sync(Command::XSheetGet { column: None });
            (
                format!(
                    "Current X-Sheet (frame {}/{}):\n{}",
                    ctx_info.current_frame,
                    ctx_info.total_frames,
                    serde_json::to_string_pretty(&res).unwrap_or_default()
                ),
                Some("cel-mcp xsheet-get --json".to_string()),
            )
        } else if q.contains("cas") || q.contains("dedup") || q.contains("blake3") {
            let res = dispatch_sync(Command::CasIndex);
            (
                format!(
                    "BLAKE3 Canvas Index:\n{}",
                    serde_json::to_string_pretty(&res).unwrap_or_default()
                ),
                Some("cel-mcp cas-index --json".to_string()),
            )
        } else if q.contains("skill") {
            let list: Vec<String> = SKILLS
                .iter()
                .map(|s| format!("• {} ({}) — {}", s.name, s.uri, s.description))
                .collect();
            let preview = skill_read("celcraft-workflow")
                .ok()
                .and_then(|v| v.get("uri").and_then(Value::as_str).map(str::to_string))
                .unwrap_or_else(|| "skill://celcraft-workflow/SKILL.md".into());
            (
                format!(
                    "Bundled Skills (Help -> Bundled Skills... / MCP resources/list):\n{}\nExample URI: {preview}",
                    list.join("\n")
                ),
                Some("celcraft_skill_read {\"name\": \"celcraft-workflow\"}".to_string()),
            )
        } else if q.contains("export")
            || q.contains("render")
            || q.contains("exr")
            || q.contains("prores")
            || q.contains("video")
        {
            (
                "Note: cel_render_frame returns metadata_only (no pixels). For actual frames or video, use:\n• File -> Export OpenEXR 16F (cel_export_exr)\n• File -> Export ProRes 4444 (cel_export_prores)\n• Ctrl+E / cel_render_animation for PNG + MP4/GIF.".into(),
                Some("cel-mcp render-animation --output-dir demo-output/render --json".to_string()),
            )
        } else if q.contains("lip") || q.contains("audio") || q.contains("wav") {
            (
                "CelCraft uses Levinson-Durbin LPC formant estimation to map dialogue WAVs into 5-shape anime mouth tracks (A/I/U/E/O) on the X-Sheet. Match --fps to your project fps (default 24).".into(),
                Some("cel-mcp audio-lipsync-wav --path demo-output/dialogue.wav --fps 24 --column Dialogue --json".to_string()),
            )
        } else if q.contains("cutout") || q.contains("isnet") || q.contains("toonout") {
            (
                "CutoutCharacter supports three runners:\n• foreground (weight-free corner-color mask)\n• isnet (SkyTNT ISNet ONNX in %LOCALAPPDATA%\\CelCraft\\models\\isnetis.onnx)\n• toonout (BiRefNet ToonOut ONNX, DirectML first)".into(),
                Some("cel-mcp cutout-character --path still.png --runner foreground --json".to_string()),
            )
        } else {
            (
                format!(
                    "Active project: {} ({} @ {:.0} fps), Frame {}/{}, Tool: {}.\nTry asking about: status, palette, xsheet, cas, skills, export, lipsync, or cutout — or open Help -> Project Files & Docs... for the full manual.",
                    ctx_info.project_name,
                    ctx_info.resolution,
                    ctx_info.fps,
                    ctx_info.current_frame,
                    ctx_info.total_frames,
                    ctx_info.selected_tool,
                ),
                None,
            )
        };

        self.messages.push(ChatMessage {
            role: "assistant",
            content: reply,
            snippet,
        });
    }
}
