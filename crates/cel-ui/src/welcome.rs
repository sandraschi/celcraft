//! First-time user Welcome Screen ("3-3-1" studio pattern):
//! 1-line identity, 3 visual 1-click starter cards, 3 readiness pills,
//! persisted startup preference, and vector CelCraft emblem.
#![forbid(unsafe_code)]

use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WelcomeAction {
    None,
    LoadDemoScene,
    OpenInkAndPaint,
    OpenQuickstart,
    EnterWorkspace,
}

pub struct WelcomeState {
    pub open: bool,
    pub show_on_startup: bool,
}

impl Default for WelcomeState {
    fn default() -> Self {
        let show = should_show_on_startup();
        Self {
            open: show,
            show_on_startup: show,
        }
    }
}

impl WelcomeState {
    pub fn set_show_on_startup(&mut self, show: bool) {
        self.show_on_startup = show;
        save_startup_pref(show);
    }

    pub fn draw(&mut self, ctx: &egui::Context) -> WelcomeAction {
        if !self.open {
            return WelcomeAction::None;
        }
        let mut action = WelcomeAction::None;

        // Softly dimmed backdrop
        let screen = ctx.content_rect();
        egui::Area::new(egui::Id::unique("welcome_backdrop"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                ui.painter()
                    .rect_filled(rect, 0.0, Color32::from_black_alpha(170));
            });

        egui::Window::new("Welcome to CelCraft")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(760.0, 470.0))
            .frame(
                egui::Frame::new()
                    .corner_radius(10.0)
                    .fill(Color32::from_rgb(14, 20, 33))
                    .stroke(Stroke::new(1.2, Color32::from_rgb(54, 80, 122)))
                    .inner_margin(egui::Margin::same(28)),
            )
            .show(ctx, |ui| {
                // 1. Hero Header with Vector Emblem
                ui.horizontal(|ui| {
                    draw_emblem(ui, Vec2::new(64.0, 64.0));
                    ui.add_space(14.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "CelCraft Studio  v{}",
                                env!("CARGO_PKG_VERSION")
                            ))
                            .size(24.0)
                            .strong()
                            .color(Color32::from_rgb(242, 246, 252)),
                        );
                        ui.label(
                            egui::RichText::new(
                                "Local-first 2D cel animation, X-Sheet exposure, and multiplane compositing studio.",
                            )
                            .size(14.5)
                            .color(Color32::from_rgb(176, 198, 224)),
                        );
                    });
                });

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(14.0);

                // 2. Three 1-click Visual Starter Cards
                ui.columns(3, |cols| {
                    action = starter_card(
                        &mut cols[0],
                        "1. Load Demo X-Sheet & Stage",
                        "Seeds the Ghibli Pastoral Meadow scene onto the 24 fps X-Sheet and renders the live Stage preview.",
                        "Load Demo Scene",
                        Color32::from_rgb(110, 240, 205),
                        WelcomeAction::LoadDemoScene,
                    )
                    .or_else_action(action);

                    action = starter_card(
                        &mut cols[1],
                        "2. Open Ink & Paint / Swatches",
                        "Activates the Bucket & Pen ink workflow with Directional Autogap, Onion Skinning, and Palette Studio.",
                        "Open Ink & Paint",
                        Color32::from_rgb(255, 205, 105),
                        WelcomeAction::OpenInkAndPaint,
                    )
                    .or_else_action(action);

                    action = starter_card(
                        &mut cols[2],
                        "3. Guided Quickstart",
                        "Opens the CelCraft Help Center with Getting Started, CLI/MCP usage, pitfalls, and bundled skills.",
                        "Open Help Center",
                        Color32::from_rgb(148, 195, 255),
                        WelcomeAction::OpenQuickstart,
                    )
                    .or_else_action(action);
                });

                ui.add_space(18.0);

                // 3. Three Compact Readiness Pills + Keycap Hints
                ui.horizontal_wrapped(|ui| {
                    pill(ui, "Safe Rust Engine", Color32::from_rgb(110, 240, 205));
                    pill(ui, "3 Bundled Skills", Color32::from_rgb(255, 205, 105));
                    pill(ui, "AI Chat: Ctrl+J", Color32::from_rgb(148, 195, 255));
                    ui.separator();
                    ui.small("Ctrl+Shift+P Palette  |  Ctrl+/ Shortcuts  |  Import .tnz / .tlv");
                });

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(10.0);

                // 4. Footer: Startup Preference + Enter Workspace
                ui.horizontal(|ui| {
                    let mut show = self.show_on_startup;
                    if ui
                        .checkbox(&mut show, "Show welcome screen on startup")
                        .changed()
                    {
                        self.set_show_on_startup(show);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(
                                egui::RichText::new("Enter Workspace ->")
                                    .size(14.5)
                                    .strong(),
                            )
                            .clicked()
                        {
                            action = WelcomeAction::EnterWorkspace;
                        }
                    });
                });
            });

        if action != WelcomeAction::None {
            self.open = false;
        }
        action
    }
}

trait ActionOr {
    fn or_else_action(self, prev: WelcomeAction) -> WelcomeAction;
}

impl ActionOr for WelcomeAction {
    fn or_else_action(self, prev: WelcomeAction) -> WelcomeAction {
        if self != WelcomeAction::None {
            self
        } else {
            prev
        }
    }
}

fn starter_card(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    btn: &str,
    accent: Color32,
    on_click: WelcomeAction,
) -> WelcomeAction {
    let mut act = WelcomeAction::None;
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(18, 26, 42))
        .stroke(Stroke::new(1.0, Color32::from_rgb(44, 64, 96)))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_height(175.0);
            ui.label(egui::RichText::new(title).size(15.5).strong().color(accent));
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(desc)
                    .size(13.0)
                    .color(Color32::from_rgb(190, 206, 228)),
            );
            ui.add_space(12.0);
            if ui.button(btn).clicked() {
                act = on_click;
            }
        });
    act
}

fn pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::new()
        .fill(Color32::from_rgb(20, 30, 48))
        .stroke(Stroke::new(1.0, color))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(12.0).color(color));
        });
}

fn draw_emblem(ui: &mut egui::Ui, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter_at(rect);
    let teal = Color32::from_rgb(110, 240, 205);
    let gold = Color32::from_rgb(255, 205, 105);
    let onion_ghost = Color32::from_rgba_unmultiplied(148, 195, 255, 130);

    p.rect_filled(rect, 10.0, Color32::from_rgb(18, 28, 46));
    p.rect_stroke(rect, 10.0, Stroke::new(1.5, teal), egui::StrokeKind::Inside);

    // Cel frame
    let cel = rect.shrink(9.0);
    p.rect_stroke(
        cel,
        3.0,
        Stroke::new(1.5, Color32::from_rgb(176, 198, 224)),
        egui::StrokeKind::Inside,
    );

    // Pegbar strip + 3 registration holes along the top edge
    let peg_y = cel.top() + 5.0;
    let cx = cel.center().x;
    p.line_segment(
        [
            Pos2::new(cel.left() + 3.0, peg_y + 4.5),
            Pos2::new(cel.right() - 3.0, peg_y + 4.5),
        ],
        Stroke::new(1.0, Color32::from_rgb(54, 80, 122)),
    );
    // Outer round peg holes
    p.circle_stroke(Pos2::new(cx - 13.0, peg_y), 2.3, Stroke::new(1.4, gold));
    p.circle_stroke(Pos2::new(cx + 13.0, peg_y), 2.3, Stroke::new(1.4, gold));
    // Center oblong registration slot
    let slot = egui::Rect::from_center_size(Pos2::new(cx, peg_y), Vec2::new(8.0, 4.2));
    p.rect_stroke(slot, 2.0, Stroke::new(1.4, gold), egui::StrokeKind::Inside);

    // Onion-skin trailing arc (previous cel)
    let arc_y = cel.bottom() - 8.0;
    let mut ghost_pts = Vec::with_capacity(9);
    let mut main_pts = Vec::with_capacity(9);
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        let x = cel.left() + 6.0 + t * (cel.width() - 12.0);
        let lift = (t * std::f32::consts::PI).sin();
        ghost_pts.push(Pos2::new(x - 2.0, arc_y - lift * 13.0));
        main_pts.push(Pos2::new(x + 1.0, arc_y - lift * 18.0));
    }
    p.add(egui::Shape::line(ghost_pts, Stroke::new(1.6, onion_ghost)));
    p.add(egui::Shape::line(main_pts, Stroke::new(2.2, teal)));
}

fn pref_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(|root| {
            PathBuf::from(root)
                .join("celcraft")
                .join("welcome_hide.flag")
        })
}

fn should_show_on_startup() -> bool {
    let Some(path) = pref_path() else {
        return true;
    };
    !path.exists()
}

fn save_startup_pref(show: bool) {
    let Some(path) = pref_path() else {
        return;
    };
    if show {
        let _ = std::fs::remove_file(path);
    } else {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, b"hide");
    }
}
