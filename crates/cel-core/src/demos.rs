//! Bundled studio demos.
//!
//! Each demo is a real project: a painted background plate (embedded in the
//! binary, so it loads from an installed exe), a hand-authored character cel
//! animated on twos through the same ink and paint calls the tools use, a
//! two-layer Z-stack, camera keyframes, post-FX and particles.
#![forbid(unsafe_code)]

use crate::cel_shadow::apply_auto_cel_shadow;
use crate::project::{CameraEasing, CameraKeyframe, LayerSource, Project, SceneLayer};
use crate::scene;
use cel_render::{BlendMode, GradePreset, ParticleKind};
use cel_tlv::{draw_bezier_ink, flood_fill, BezierInk, ColorRgba, TlvCanvas};
use std::f32::consts::{PI, TAU};

const MEADOW_PLATE: &[u8] = include_bytes!("../assets/demo-plates/pastoral-meadow.jpg");
const ALLEY_PLATE: &[u8] = include_bytes!("../assets/demo-plates/neotokyo-alley.jpg");
const COCKPIT_PLATE: &[u8] = include_bytes!("../assets/demo-plates/ova-cockpit.jpg");

/// Project width every demo is authored at.
pub const DEMO_WIDTH: u32 = 1280;
/// Project height every demo is authored at.
pub const DEMO_HEIGHT: u32 = 720;

/// The bundled demos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemoId {
    /// Kite and swallows over the watercolor meadow plate.
    MeadowKite,
    /// White cat under the neon signs of the rainy alley plate.
    AlleyCat,
    /// Targeting HUD on the windshield of the cockpit plate.
    CockpitLock,
}

/// Look settings a demo applies. The workstation mirrors these into its sliders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DemoLook {
    pub bloom: f32,
    pub sun_shafts: f32,
    pub rim_light: f32,
    pub grain: f32,
    pub grade: &'static str,
    pub particle_kind: &'static str,
    pub particle_density: u32,
}

impl DemoId {
    pub const ALL: [DemoId; 3] = [DemoId::MeadowKite, DemoId::AlleyCat, DemoId::CockpitLock];

    /// Stable identifier used by the CLI and MCP.
    pub fn slug(self) -> &'static str {
        match self {
            DemoId::MeadowKite => "meadow-kite",
            DemoId::AlleyCat => "alley-cat",
            DemoId::CockpitLock => "cockpit-lock",
        }
    }

    /// Parse a slug or one of its short aliases.
    pub fn parse_str(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "meadow-kite" | "meadow" | "kite" | "pastoral" => Some(DemoId::MeadowKite),
            "alley-cat" | "alley" | "cat" | "cyberpunk" => Some(DemoId::AlleyCat),
            "cockpit-lock" | "cockpit" | "hud" | "ova" | "retro80s" => Some(DemoId::CockpitLock),
            _ => None,
        }
    }

    /// Drawings in the loop. Each is held for two frames.
    pub fn drawings(self) -> u32 {
        match self {
            // A kite's climb and drop needs two seconds; in one it looked frantic.
            DemoId::MeadowKite => 24,
            DemoId::AlleyCat | DemoId::CockpitLock => 12,
        }
    }

    /// Timeline length in frames (drawings on twos).
    pub fn frames(self) -> u32 {
        2 * self.drawings()
    }

    pub fn title(self) -> &'static str {
        match self {
            DemoId::MeadowKite => "Meadow Kite",
            DemoId::AlleyCat => "Neon Alley Cat",
            DemoId::CockpitLock => "Cockpit Target Lock",
        }
    }

    /// What the demo contains. Every clause here is checked by a test or is a
    /// setting the builder writes into the project.
    pub fn summary(self) -> &'static str {
        match self {
            DemoId::MeadowKite => "Watercolor meadow plate with an ornate red, gold and teal kite (sunburst medallion, studded border, finials, streamers, five bows on the tail) and two swallows, inked and flood-filled on 24 drawings held on twos: it climbs on a gust, stalls, drops and is hauled back up. Pastoral grade, sun shafts, dust motes, a slow push-in.",
            DemoId::AlleyCat => "Rainy neon alley plate with a white cat: swishing tail, ear twitch and a blink across 12 drawings. Cel shadow and pink rim paint, neon grade, bloom, rain, shallow focus on the cat.",
            DemoId::CockpitLock => "1980s cockpit plate with a green targeting HUD drawn as a cel: the reticle hunts, closes on the target and locks with cyan brackets. Golden-hour grade, bloom and film grain.",
        }
    }

    pub fn meta(self) -> &'static str {
        match self {
            DemoId::MeadowKite => "1280x720 @ 24 fps | plate + cel layer | 24 drawings on twos",
            DemoId::AlleyCat => "1280x720 @ 24 fps | plate + cel layer | 12 drawings on twos",
            DemoId::CockpitLock => {
                "1280x720 @ 24 fps | plate + HUD cel layer | 12 drawings on twos"
            }
        }
    }

    pub fn look(self) -> DemoLook {
        match self {
            DemoId::MeadowKite => DemoLook {
                bloom: 0.20,
                sun_shafts: 0.30,
                rim_light: 0.0,
                grain: 0.01,
                grade: "pastoral",
                particle_kind: "dust_motes",
                particle_density: 70,
            },
            DemoId::AlleyCat => DemoLook {
                bloom: 0.70,
                sun_shafts: 0.0,
                rim_light: 0.0,
                grain: 0.03,
                grade: "cyberpunk_neon",
                particle_kind: "rain",
                particle_density: 200,
            },
            DemoId::CockpitLock => DemoLook {
                bloom: 0.35,
                sun_shafts: 0.15,
                rim_light: 0.0,
                grain: 0.06,
                grade: "golden_hour",
                particle_kind: "none",
                particle_density: 0,
            },
        }
    }
}

/// A plate shipped inside the binary, by name. `demo:<name>` paths resolve
/// here, so the Asset Depot and `ImportPlate` work from an installed build.
pub fn bundled_plate(name: &str) -> Option<&'static [u8]> {
    match name {
        "pastoral-meadow" => Some(MEADOW_PLATE),
        "ghibli-meadow" => Some(MEADOW_PLATE), // legacy-alias (v2.4.0 name)
        "neotokyo-alley" => Some(ALLEY_PLATE),
        "ova-cockpit" => Some(COCKPIT_PLATE),
        _ => None,
    }
}

type Pt = (f32, f32);

fn add(a: Pt, b: Pt) -> Pt {
    (a.0 + b.0, a.1 + b.1)
}

fn rot(p: Pt, angle: f32) -> Pt {
    let (s, c) = angle.sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

fn mix(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn centroid(a: Pt, b: Pt, c: Pt) -> Pt {
    ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0)
}

fn cubic(p: [Pt; 4], t: f32) -> Pt {
    let [p0, p1, p2, p3] = p;
    let u = 1.0 - t;
    let (b0, b1, b2, b3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        b0 * p0.0 + b1 * p1.0 + b2 * p2.0 + b3 * p3.0,
        b0 * p0.1 + b1 * p1.1 + b2 * p2.1 + b3 * p3.1,
    )
}

fn deg(d: f32) -> f32 {
    d * PI / 180.0
}

/// One drawing. Every mark goes through the same `cel-tlv` ink, flood fill and
/// cel-shadow code the workstation tools call.
struct Cel {
    canvas: TlvCanvas,
}

impl Cel {
    fn new() -> Self {
        Self {
            canvas: TlvCanvas::new(DEMO_WIDTH, DEMO_HEIGHT),
        }
    }

    fn curve(&mut self, p: [Pt; 4], style: u16, r0: f32, r1: f32) {
        let [p0, p1, p2, p3] = p;
        draw_bezier_ink(
            &mut self.canvas,
            BezierInk {
                p0,
                p1,
                p2,
                p3,
                ink_style: style,
                ink_tone: 255,
                start_radius: r0,
                end_radius: r1,
                hardness: 1.0,
            },
        );
    }

    fn line(&mut self, a: Pt, b: Pt, style: u16, r0: f32, r1: f32) {
        self.curve(
            [a, mix(a, b, 1.0 / 3.0), mix(a, b, 2.0 / 3.0), b],
            style,
            r0,
            r1,
        );
    }

    /// Elliptic arc from angle `a0` to `a1` (radians, y down), as cubic pieces.
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, c: Pt, rx: f32, ry: f32, a0: f32, a1: f32, style: u16, r: f32) {
        let span = a1 - a0;
        let pieces = ((span.abs() / (PI / 2.0)).ceil() as u32).max(1);
        let step = span / pieces as f32;
        let k = 4.0 / 3.0 * (step / 4.0).tan();
        for i in 0..pieces {
            let s0 = a0 + step * i as f32;
            let s1 = s0 + step;
            let p0 = (c.0 + rx * s0.cos(), c.1 + ry * s0.sin());
            let p3 = (c.0 + rx * s1.cos(), c.1 + ry * s1.sin());
            let p1 = (p0.0 - k * rx * s0.sin(), p0.1 + k * ry * s0.cos());
            let p2 = (p3.0 + k * rx * s1.sin(), p3.1 - k * ry * s1.cos());
            self.curve([p0, p1, p2, p3], style, r, r);
        }
    }

    fn ellipse(&mut self, c: Pt, rx: f32, ry: f32, style: u16, r: f32) {
        self.arc(c, rx, ry, 0.0, TAU, style, r);
    }

    fn fill(&mut self, at: Pt, paint: u16) {
        if at.0 < 0.0 || at.1 < 0.0 {
            return;
        }
        let _ = flood_fill(
            &mut self.canvas,
            at.0.round() as u32,
            at.1.round() as u32,
            paint,
            None,
        );
    }

    fn shade(&mut self, source: u16, shadow: u16, dx: i32, dy: i32) {
        let _ = apply_auto_cel_shadow(&mut self.canvas, source, shadow, dx, dy);
    }
}

/// Position of `drawing` round a loop of `count` drawings, in radians.
fn phase_of(drawing: u32, count: u32) -> f32 {
    TAU * drawing as f32 / count as f32
}

/// Phase for the 12-drawing demos (cat, HUD), whose timing is keyed to drawing numbers.
fn phase(drawing: u32) -> f32 {
    phase_of(drawing, 12)
}

fn kite_phase(drawing: u32) -> f32 {
    phase_of(drawing, DemoId::MeadowKite.drawings())
}

// ---- Meadow Kite -----------------------------------------------------------

const K_INK: u16 = 1;
const K_RED: u16 = 2;
const K_GOLD: u16 = 3;
const K_RED_SHADE: u16 = 4;
const K_GOLD_SHADE: u16 = 5;
const K_RIBBON: u16 = 6;
const K_STRING: u16 = 7;
const K_TEAL: u16 = 8;
const K_TEAL_SHADE: u16 = 9;
const K_IVORY: u16 = 10;

fn kite_palette(p: &mut Project) {
    swatch(p, K_INK, "Ink", [0.17, 0.13, 0.12, 1.0], "ink");
    swatch(p, K_RED, "Kite_Red", [0.87, 0.23, 0.18, 1.0], "paint");
    swatch(p, K_GOLD, "Kite_Gold", [0.99, 0.80, 0.30, 1.0], "paint");
    swatch(
        p,
        K_RED_SHADE,
        "Kite_Red_Shade",
        [0.66, 0.14, 0.17, 1.0],
        "paint",
    );
    swatch(
        p,
        K_GOLD_SHADE,
        "Kite_Gold_Shade",
        [0.90, 0.62, 0.20, 1.0],
        "paint",
    );
    swatch(p, K_RIBBON, "Ribbon", [0.87, 0.23, 0.18, 1.0], "ink");
    swatch(p, K_STRING, "Kite_String", [0.96, 0.94, 0.88, 1.0], "ink");
    swatch(p, K_TEAL, "Kite_Teal", [0.05, 0.45, 0.50, 1.0], "paint");
    swatch(
        p,
        K_TEAL_SHADE,
        "Kite_Teal_Shade",
        [0.03, 0.30, 0.36, 1.0],
        "paint",
    );
    swatch(p, K_IVORY, "Kite_Ivory", [0.99, 0.96, 0.87, 1.0], "paint");
}

fn draw_bird(cel: &mut Cel, at: Pt, size: f32, flap: f32) {
    for side in [-1.0f32, 1.0] {
        let wing = [
            at,
            add(at, (side * 8.0 * size, (-10.0 - 8.0 * flap) * size)),
            add(at, (side * 18.0 * size, (-12.0 - 10.0 * flap) * size)),
            add(at, (side * 28.0 * size, (-4.0 - 14.0 * flap) * size)),
        ];
        cel.curve(wing, K_INK, 2.0, 1.0);
    }
}

/// Where the kite's cross spar sits and how far the sail is rolled, per drawing.
fn kite_pose(drawing: u32) -> (Pt, f32) {
    // A kite does not bob on a sine. It climbs on a gust, hangs, stalls and drops
    // about 200 px, then is hauled back up, and the sail rolls as the wind shifts.
    // Three harmonics per axis give that uneven loop; all of them close after the
    // loop's drawings.
    let phi = kite_phase(drawing);
    let centre = (
        640.0 + 70.0 * (phi + 0.9).sin() + 28.0 * (2.0 * phi + 2.2).sin(),
        255.0 - 85.0 * phi.sin() - 35.0 * (2.0 * phi + 0.8).sin() + 12.0 * (3.0 * phi + 2.0).sin(),
    );
    let tilt = -0.35 + 0.30 * (phi + 2.0).sin() + 0.18 * (3.0 * phi + 0.5).sin();
    (centre, tilt)
}

fn unit(v: Pt) -> Pt {
    let len = (v.0 * v.0 + v.1 * v.1).sqrt().max(1e-3);
    (v.0 / len, v.1 / len)
}

/// A sail edge from `a` to `b` bowed outward (away from `hub`) by `bow` px.
fn bowed_edge(a: Pt, b: Pt, hub: Pt, bow: f32) -> [Pt; 4] {
    let n = unit((0.5 * (a.0 + b.0) - hub.0, 0.5 * (a.1 + b.1) - hub.1));
    let push = |p: Pt| add(p, (n.0 * bow, n.1 * bow));
    [a, push(mix(a, b, 1.0 / 3.0)), push(mix(a, b, 2.0 / 3.0)), b]
}

/// A bow tied across the tail: two inked triangles meeting at the knot, painted.
fn draw_tail_bow(cel: &mut Cel, knot: Pt, across: Pt, paint: u16) {
    let along = (-across.1, across.0);
    let at = |u: f32, v: f32| {
        add(
            knot,
            (across.0 * u + along.0 * v, across.1 * u + along.1 * v),
        )
    };
    let mut seeds = Vec::new();
    for side in [-1.0f32, 1.0] {
        let tip_a = at(side * 17.0, -8.0);
        let tip_b = at(side * 17.0, 8.0);
        cel.line(knot, tip_a, K_INK, 1.0, 1.0);
        cel.line(tip_a, tip_b, K_INK, 1.0, 1.0);
        cel.line(tip_b, knot, K_INK, 1.0, 1.0);
        seeds.push(centroid(knot, tip_a, tip_b));
    }
    cel.ellipse(knot, 2.5, 2.5, K_INK, 1.5);
    for s in seeds {
        cel.fill(s, paint);
    }
}

fn draw_kite(cel: &mut Cel, drawing: u32) {
    let phi = kite_phase(drawing);
    let (centre, tilt) = kite_pose(drawing);
    let at = |p: Pt| add(centre, rot(p, tilt));

    // Sail geometry in the kite's own frame (y down), hub where the spars cross.
    let hub: Pt = (0.0, -20.0);
    let corners: [Pt; 4] = [(0.0, -104.0), (64.0, -20.0), (0.0, 118.0), (-64.0, -20.0)];
    let inset = |p: Pt| mix(hub, p, 0.75);
    let polar = |r: f32, a: f32| add(hub, (r * a.cos(), r * a.sin()));
    let (medallion_r, halo_r) = (20.0f32, 30.0f32);
    let curve = |cel: &mut Cel, p: [Pt; 4], style: u16, r0: f32, r1: f32| {
        cel.curve([at(p[0]), at(p[1]), at(p[2]), at(p[3])], style, r0, r1);
    };

    // Ink: bowed outline, an inner border that makes a band all round, the
    // spars, a halo ring and the medallion with eight petals.
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        curve(cel, bowed_edge(a, b, hub, 6.0), K_INK, 2.2, 2.2);
        curve(
            cel,
            bowed_edge(inset(a), inset(b), hub, 4.5),
            K_INK,
            1.2,
            1.2,
        );
        // Spar from the corner in to the medallion rim.
        let dir = unit((a.0 - hub.0, a.1 - hub.1));
        let rim = add(hub, (dir.0 * medallion_r, dir.1 * medallion_r));
        cel.line(at(a), at(rim), K_INK, 1.4, 1.0);
        // Two gold studs riding in the band.
        for t in [0.3f32, 0.7] {
            let mid = mix(mix(a, b, t), mix(inset(a), inset(b), t), 0.5);
            cel.ellipse(at(mid), 3.8, 3.8, K_INK, 0.8);
        }
    }
    cel.ellipse(at(hub), halo_r, halo_r, K_INK, 1.2);
    cel.ellipse(at(hub), medallion_r, medallion_r, K_INK, 1.4);
    cel.ellipse(at(hub), 6.0, 6.0, K_INK, 1.0);
    let petals: Vec<f32> = (0..8).map(|i| PI / 8.0 + i as f32 * PI / 4.0).collect();
    for &a in &petals {
        for side in [-1.0f32, 1.0] {
            curve(
                cel,
                [
                    polar(6.0, a + side * 0.34),
                    polar(10.5, a + side * 0.46),
                    polar(15.0, a + side * 0.20),
                    polar(17.0, a),
                ],
                K_INK,
                0.9,
                0.9,
            );
        }
    }
    // Gold finials on the three upper corners.
    let mut finials = Vec::new();
    for corner in [corners[0], corners[1], corners[3]] {
        let out = unit((corner.0 - hub.0, corner.1 - hub.1));
        let ball = at(add(corner, (out.0 * 9.0, out.1 * 9.0)));
        cel.ellipse(ball, 6.0, 6.0, K_INK, 1.4);
        finials.push(ball);
    }

    // Paint. Panels alternate red and gold; band and halo teal; the medallion
    // is ivory with red petals round a gold heart.
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        // The longer arm of each quadrant is the vertical spar.
        let (long, short) = if a.0 == 0.0 { (a, b) } else { (b, a) };
        let rel = |p: Pt| (p.0 - hub.0, p.1 - hub.1);
        let seed = mix(rel(inset(long)), rel(inset(short)), 0.25);
        let panel = add(hub, (seed.0 * 0.85, seed.1 * 0.85));
        cel.fill(at(panel), if i % 2 == 0 { K_GOLD } else { K_RED });
        for t in [0.12f32, 0.5, 0.88] {
            cel.fill(
                at(mix(mix(a, b, t), mix(inset(a), inset(b), t), 0.5)),
                K_TEAL,
            );
        }
        for t in [0.3f32, 0.7] {
            cel.fill(
                at(mix(mix(a, b, t), mix(inset(a), inset(b), t), 0.5)),
                K_GOLD,
            );
        }
        let quarter = -PI / 4.0 + i as f32 * PI / 2.0 - PI / 2.0;
        cel.fill(at(polar(0.5 * (medallion_r + halo_r), quarter)), K_TEAL);
    }
    cel.fill(at(hub), K_GOLD);
    for &a in &petals {
        cel.fill(at(polar(11.0, a)), K_RED);
        cel.fill(at(polar(14.0, a + PI / 8.0)), K_IVORY);
    }
    for ball in &finials {
        cel.fill(*ball, K_GOLD);
    }

    // Streamers from the side finials, blown outward and down, clear of the sail.
    let sway = |offset: f32| 30.0 * (phi + offset).sin() + 16.0 * (2.0 * phi + offset).sin();
    for (k, ball) in finials.iter().skip(1).enumerate() {
        let side = if k == 0 { 1.0f32 } else { -1.0 };
        for (lane, len) in [(0.0f32, 1.0f32), (9.0, 0.8)] {
            let base = add(*ball, (side * 5.0, 4.0));
            let w = |x: f32, s: f32, k: f32| side * (x + lane) + k * sway(s + lane);
            let streamer = [
                base,
                add(base, (w(26.0, 0.7, 0.3), 30.0 * len)),
                add(base, (w(50.0, 1.9, 0.5), 72.0 * len)),
                add(base, (w(42.0, 3.1, 0.7), 112.0 * len)),
            ];
            cel.curve(streamer, K_RIBBON, 4.0, 1.0);
        }
    }

    // Long tail with five painted bows, whipping behind the sail.
    let bottom = at(corners[2]);
    let tail = [
        bottom,
        add(bottom, (-26.0 + sway(0.0), 78.0)),
        add(bottom, (34.0 + sway(1.3), 158.0)),
        add(bottom, (-14.0 + sway(2.6), 236.0)),
    ];
    cel.curve(tail, K_INK, 1.2, 0.9);
    for (n, t) in [0.22f32, 0.42, 0.62, 0.81, 1.0].into_iter().enumerate() {
        let ahead = cubic(tail, (t + 0.02).min(1.0));
        let behind = cubic(tail, (t - 0.02).max(0.0));
        let along = unit((ahead.0 - behind.0, ahead.1 - behind.1));
        let paint = [K_RED, K_GOLD, K_TEAL][n % 3];
        draw_tail_bow(cel, cubic(tail, t), (along.1, -along.0), paint);
    }

    cel.shade(K_RED, K_RED_SHADE, -5, -5);
    cel.shade(K_GOLD, K_GOLD_SHADE, -5, -5);
    cel.shade(K_TEAL, K_TEAL_SHADE, -4, -4);

    // Flying line from the bridle on the lower spar to a hand below the frame.
    let cross = at((0.0, 18.0));
    let string = [
        cross,
        add(cross, (-6.0, 150.0)),
        // The line bellies toward the kite, so it swings with it.
        (0.5 * (cross.0 + 540.0) - 30.0, 600.0),
        (540.0, 760.0),
    ];
    cel.curve(string, K_STRING, 1.0, 1.0);

    draw_bird(
        cel,
        (1010.0 + 14.0 * phi.sin(), 150.0 + 8.0 * phi.cos()),
        1.0,
        (2.0 * phi).sin(),
    );
    draw_bird(
        cel,
        (
            1090.0 + 10.0 * (phi + 1.0).sin(),
            196.0 + 6.0 * (phi + 1.0).cos(),
        ),
        0.75,
        (2.0 * phi + 1.0).sin(),
    );
}

// ---- Neon Alley Cat --------------------------------------------------------

const C_INK: u16 = 1;
const C_FUR: u16 = 2;
const C_SHADE: u16 = 3;
const C_EYE: u16 = 4;
const C_FUR_INK: u16 = 5;
const C_RIM: u16 = 6;

fn cat_palette(p: &mut Project) {
    swatch(p, C_INK, "Ink", [0.05, 0.04, 0.09, 1.0], "ink");
    swatch(p, C_FUR, "Fur", [0.91, 0.89, 0.87, 1.0], "paint");
    swatch(p, C_SHADE, "Fur_Shade", [0.55, 0.52, 0.74, 1.0], "paint");
    swatch(p, C_EYE, "Eye_Glow", [0.35, 0.98, 0.80, 1.0], "paint");
    swatch(p, C_FUR_INK, "Fur_Line", [0.91, 0.89, 0.87, 1.0], "ink");
    swatch(p, C_RIM, "Neon_Rim", [1.0, 0.48, 0.78, 1.0], "paint");
}

fn draw_cat(cel: &mut Cel, drawing: u32) {
    let phi = phase(drawing);
    let size = 1.5f32;
    let base: Pt = (560.0, 642.0);
    let at = |p: Pt| (base.0 + p.0 * size, base.1 + p.1 * size);
    let swish = 18.0 * phi.sin();

    // Tail first, so the body is drawn over its root: a dark stroke with a
    // narrower fur-coloured stroke inside it leaves an outlined tail.
    let tail = [
        at((36.0, -12.0)),
        at((120.0, -4.0)),
        at((130.0 + swish, -66.0)),
        at((106.0 + 1.4 * swish, -120.0)),
    ];
    cel.curve(tail, C_INK, 14.0, 9.0);
    cel.curve(tail, C_FUR_INK, 11.0, 6.0);

    // Body is an open arc that tucks under the head; the head is a full circle.
    let body_c = at((0.0, -58.0));
    let head_c = at((0.0, -132.0));
    let head_r = 36.0 * size;
    cel.arc(
        body_c,
        54.0 * size,
        60.0 * size,
        deg(-62.0),
        deg(242.0),
        C_INK,
        2.0,
    );
    cel.ellipse(head_c, head_r, head_r, C_INK, 2.0);

    // Ears. The left one flicks on two drawings.
    let flick = if drawing == 3 || drawing == 4 {
        -7.0
    } else {
        0.0
    };
    let on_head = |angle: f32| {
        (
            head_c.0 + head_r * deg(angle).cos(),
            head_c.1 + head_r * deg(angle).sin(),
        )
    };
    let ears = [
        (
            on_head(-140.0),
            at((-30.0 + flick, -192.0)),
            on_head(-105.0),
        ),
        (on_head(-40.0), at((30.0, -192.0)), on_head(-75.0)),
    ];
    for (outer, tip, inner) in ears {
        cel.line(outer, tip, C_INK, 2.0, 2.0);
        cel.line(tip, inner, C_INK, 2.0, 2.0);
    }

    cel.fill(at((0.0, -148.0)), C_FUR);
    cel.fill(at((0.0, -46.0)), C_FUR);
    for (outer, tip, inner) in ears {
        cel.fill(centroid(outer, tip, inner), C_FUR);
    }
    // Blend the tail root into the body.
    cel.line(at((16.0, -14.0)), at((28.0, -13.0)), C_FUR_INK, 12.0, 12.0);

    // Pink neon rim on the left edges, then the cel shadow on the right and below.
    cel.shade(C_FUR, C_RIM, 4, 0);
    cel.shade(C_FUR, C_SHADE, -9, -6);

    // Face, drawn after shading so the shadow pass does not ring the eyes.
    let blink = drawing == 8;
    for side in [-1.0f32, 1.0] {
        let eye = at((side * 14.0, -136.0));
        if blink {
            cel.curve(
                [
                    add(eye, (-11.0, -1.0)),
                    add(eye, (-4.0, 4.0)),
                    add(eye, (4.0, 4.0)),
                    add(eye, (11.0, -1.0)),
                ],
                C_INK,
                1.0,
                1.0,
            );
        } else {
            cel.ellipse(eye, 10.0, 13.0, C_INK, 1.0);
            cel.fill(add(eye, (5.0, 0.0)), C_EYE);
            cel.fill(add(eye, (-5.0, 0.0)), C_EYE);
            cel.line(add(eye, (0.0, -8.0)), add(eye, (0.0, 8.0)), C_INK, 1.0, 1.0);
        }
        let muzzle = at((side * 11.0, -121.0));
        cel.line(muzzle, at((side * 50.0, -127.0)), C_INK, 1.0, 0.0);
        cel.line(muzzle, at((side * 50.0, -115.0)), C_INK, 1.0, 0.0);
    }
    cel.line(at((-3.0, -124.0)), at((3.0, -124.0)), C_INK, 2.0, 2.0);
}

// ---- Cockpit Target Lock ---------------------------------------------------

const H_GREEN: u16 = 1;
const H_LOCK: u16 = 2;
const H_TINT: u16 = 3;
const H_CORE: u16 = 4;

fn hud_palette(p: &mut Project) {
    swatch(p, H_GREEN, "HUD_Green", [0.20, 1.0, 0.42, 1.0], "ink");
    swatch(p, H_LOCK, "Lock_Cyan", [0.35, 0.95, 1.0, 1.0], "ink");
    swatch(p, H_TINT, "Scope_Tint", [0.10, 0.85, 0.35, 0.22], "paint");
    swatch(p, H_CORE, "Target_Core", [1.0, 1.0, 0.92, 1.0], "paint");
}

/// First drawing on which the reticle sits on the target.
const LOCK_DRAWING: u32 = 8;

fn draw_hud(cel: &mut Cel, drawing: u32) {
    let phi = phase(drawing);
    let target: Pt = (620.0, 200.0);
    let start: Pt = (450.0, 208.0);
    let hunt = (drawing as f32 / (LOCK_DRAWING - 1) as f32).min(1.0);
    let ease = hunt * hunt * (3.0 - 2.0 * hunt);
    let jitter = 1.0 - ease;
    let reticle = add(
        mix(start, target, ease),
        (
            7.0 * jitter * (drawing as f32 * 1.7).sin(),
            6.0 * jitter * (drawing as f32 * 2.3).cos(),
        ),
    );

    // Everything below is laid out in units of `u` pixels.
    let u = 1.5f32;

    // Scope disc with a translucent tint, then the open ring around it.
    cel.ellipse(reticle, 46.0 * u, 46.0 * u, H_GREEN, 1.0);
    cel.fill(add(reticle, (24.0 * u, 24.0 * u)), H_TINT);
    for quarter in 0..4 {
        let a0 = 10.0 + 90.0 * quarter as f32;
        cel.arc(
            reticle,
            58.0 * u,
            58.0 * u,
            deg(a0),
            deg(a0 + 70.0),
            H_GREEN,
            3.0,
        );
    }
    // Three ticks orbiting the ring.
    let spin = 15.0 * drawing as f32;
    for third in 0..3 {
        let a0 = spin + 120.0 * third as f32;
        cel.arc(
            reticle,
            71.0 * u,
            71.0 * u,
            deg(a0),
            deg(a0 + 28.0),
            H_GREEN,
            2.0,
        );
    }
    // Crosshair with an open centre and a pip.
    for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        cel.line(
            add(reticle, (14.0 * u * dx, 14.0 * u * dy)),
            add(reticle, (40.0 * u * dx, 40.0 * u * dy)),
            H_GREEN,
            2.0,
            2.0,
        );
    }
    cel.ellipse(reticle, 4.0 * u, 4.0 * u, H_GREEN, 1.0);

    // Side ladders with travelling carets.
    for (side, travel) in [(-1.0f32, phi.sin()), (1.0, (phi + 1.6).cos())] {
        let x = reticle.0 + side * 100.0 * u;
        cel.line(
            (x, reticle.1 - 50.0 * u),
            (x, reticle.1 + 50.0 * u),
            H_GREEN,
            2.0,
            2.0,
        );
        for rung in -2..=2 {
            let y = reticle.1 + 25.0 * u * rung as f32;
            cel.line((x, y), (x + side * 9.0 * u, y), H_GREEN, 2.0, 2.0);
        }
        let y = reticle.1 + 42.0 * u * travel;
        let tip = (x - side * 4.0 * u, y);
        cel.line((x - side * 13.0 * u, y - 6.0 * u), tip, H_GREEN, 2.0, 2.0);
        cel.line((x - side * 13.0 * u, y + 6.0 * u), tip, H_GREEN, 2.0, 2.0);
    }

    // The target: a cyan diamond with a painted core.
    let d = 10.0 * u;
    let diamond = [
        add(target, (0.0, -d)),
        add(target, (d, 0.0)),
        add(target, (0.0, d)),
        add(target, (-d, 0.0)),
    ];
    for (a, b) in [
        (diamond[0], diamond[1]),
        (diamond[1], diamond[2]),
        (diamond[2], diamond[3]),
        (diamond[3], diamond[0]),
    ] {
        cel.line(a, b, H_LOCK, 2.0, 2.0);
    }
    cel.fill(add(target, (4.0, 4.0)), H_CORE);

    // Lock brackets close in once the reticle is on the target.
    if drawing >= LOCK_DRAWING {
        let half = (34.0 - 4.0 * (drawing - LOCK_DRAWING) as f32) * u;
        let arm = 11.0 * u;
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = add(target, (sx * half, sy * half));
            cel.line(corner, add(corner, (-sx * arm, 0.0)), H_LOCK, 3.0, 3.0);
            cel.line(corner, add(corner, (0.0, -sy * arm)), H_LOCK, 3.0, 3.0);
        }
    }
}

// ---- Assembly --------------------------------------------------------------

fn swatch(p: &mut Project, index: u16, name: &str, rgba: [f32; 4], tag: &str) {
    let [r, g, b, a] = rgba;
    let _ = p
        .palette
        .set_swatch(index, name, ColorRgba::new(r, g, b, a), Some(tag.into()));
}

fn keyframe(
    frame: u32,
    pos: (f32, f32, f32),
    focal_distance: f32,
    aperture: f32,
) -> CameraKeyframe {
    CameraKeyframe {
        frame,
        pos_x: pos.0,
        pos_y: pos.1,
        pos_z: pos.2,
        focal_distance,
        aperture,
        easing: CameraEasing::EaseInOut,
    }
}

/// Depth of the background plate in every demo.
const PLATE_Z: f32 = 1600.0;

/// Build the demo as a complete project.
pub fn build(demo: DemoId) -> Result<Project, String> {
    let mut p = Project::new(demo.title(), DEMO_WIDTH, DEMO_HEIGHT, 24.0);
    for frame in 1..=demo.frames() {
        let step = frame - 1;
        p.xsheet
            .set_exposure("Col_A", frame, step / 2 + 1, step % 2 == 1);
    }

    let (plate_name, plate_bytes, cel_name, cel_z, blend, focal, aperture, peak) = match demo {
        DemoId::MeadowKite => (
            "demo:pastoral-meadow",
            MEADOW_PLATE,
            "Kite",
            900.0,
            BlendMode::Normal,
            1000.0,
            0.0,
            (16.0, -6.0, 70.0),
        ),
        DemoId::AlleyCat => (
            "demo:neotokyo-alley",
            ALLEY_PLATE,
            "Cat",
            700.0,
            BlendMode::Normal,
            700.0,
            2.0,
            (-12.0, 0.0, 90.0),
        ),
        DemoId::CockpitLock => (
            "demo:ova-cockpit",
            COCKPIT_PLATE,
            "HUD",
            PLATE_Z,
            BlendMode::Normal,
            1000.0,
            0.0,
            (0.0, 4.0, 40.0),
        ),
    };

    match demo {
        DemoId::MeadowKite => kite_palette(&mut p),
        DemoId::AlleyCat => cat_palette(&mut p),
        DemoId::CockpitLock => hud_palette(&mut p),
    }
    for drawing in 0..demo.drawings() {
        let mut cel = Cel::new();
        match demo {
            DemoId::MeadowKite => draw_kite(&mut cel, drawing),
            DemoId::AlleyCat => draw_cat(&mut cel, drawing),
            DemoId::CockpitLock => draw_hud(&mut cel, drawing),
        }
        p.canvases
            .insert(format!("paint_{}", drawing + 1), cel.canvas);
    }

    let plate = scene::plate_from_bytes(plate_name, plate_bytes)?;
    p.layers.push(SceneLayer {
        name: "Background".into(),
        z_depth: PLATE_Z,
        opacity: 1.0,
        blend: BlendMode::Normal,
        visible: true,
        source: LayerSource::Plate(plate),
    });
    p.layers.push(SceneLayer {
        name: cel_name.into(),
        z_depth: cel_z,
        opacity: 1.0,
        blend,
        visible: true,
        source: LayerSource::CelColumn {
            column: "Col_A".into(),
        },
    });

    // Out and back, turning round halfway, so the loop has no jump cut.
    p.camera.focal_distance = focal;
    p.camera.aperture = aperture;
    p.camera_keyframes = vec![
        keyframe(1, (0.0, 0.0, 0.0), focal, aperture),
        keyframe(demo.drawings() + 1, peak, focal, aperture),
        keyframe(demo.frames(), (0.0, 0.0, 0.0), focal, aperture),
    ];

    let look = demo.look();
    p.post_fx.bloom_strength = look.bloom;
    p.post_fx.sun_shafts = look.sun_shafts;
    p.post_fx.rim_light = look.rim_light;
    p.post_fx.grain = look.grain;
    p.post_fx.grade_preset = GradePreset::parse_str(look.grade);
    if demo == DemoId::MeadowKite {
        p.post_fx.sun_x = 0.82;
        p.post_fx.sun_y = 0.08;
    }
    p.particles.kind = ParticleKind::parse_str(look.particle_kind);
    p.particles.density = look.particle_density;
    p.particles.wind_x = 0.22;
    p.particles.fall_speed = 0.55;
    p.particles.size = 1.1;
    p.particles.opacity = 0.8;

    Ok(p)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    const RW: u32 = 320;
    const RH: u32 = 180;

    fn ink_and_paint(canvas: &TlvCanvas) -> (usize, usize) {
        let mut ink = 0usize;
        let mut paint = 0usize;
        for px in canvas.pixels() {
            if px.ink_style() > 0 && px.ink_tone() > 0 {
                ink += 1;
            }
            if px.paint_style() > 0 {
                paint += 1;
            }
        }
        (ink, paint)
    }

    fn mean_abs_diff(a: &[u8], b: &[u8]) -> f64 {
        assert_eq!(a.len(), b.len());
        let sum: u64 = a
            .iter()
            .zip(b.iter())
            .map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64)
            .sum();
        sum as f64 / a.len() as f64
    }

    #[test]
    fn bundled_plates_import_by_name_without_a_file_on_disk() {
        for name in ["pastoral-meadow", "neotokyo-alley", "ova-cockpit"] {
            let plate = scene::import_plate_file(&format!("demo:{name}")).unwrap();
            assert_eq!((plate.width, plate.height), (1280, 720), "{name}");
        }
        assert!(scene::import_plate_file("demo:windmill").is_err());
        // The v2.4.0 name of the meadow plate still resolves.
        assert!(scene::import_plate_file("demo:ghibli-meadow").is_ok()); // legacy-alias
    }

    fn png_bytes(img: &image::RgbaImage) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn preview_rgba(p: &Project, w: u32, h: u32) -> Vec<u8> {
        let preview = scene::stage_preview(p, 1, w, h).unwrap();
        let words = cel_tlv::rle_decode_u32(&preview.plate_rle.unwrap(), (w * h) as usize).unwrap();
        words
            .iter()
            .flat_map(|w| [(w & 0xff) as u8, ((w >> 8) & 0xff) as u8])
            .collect()
    }

    #[test]
    fn plates_keep_1280_pixels_and_scale_with_filtering() {
        let wide = image::RgbaImage::from_pixel(2000, 100, image::Rgba([9, 9, 9, 255]));
        let plate = scene::plate_from_bytes("wide", &png_bytes(&wide)).unwrap();
        assert_eq!((plate.width, plate.height), (1280, 64));

        // A hard black|white edge enlarged 8x must pass through greys, not
        // jump from 0 to 255 between two neighbouring pixels.
        let mut edge = image::RgbaImage::from_pixel(8, 2, image::Rgba([0, 0, 0, 255]));
        for y in 0..2 {
            for x in 4..8 {
                edge.put_pixel(x, y, image::Rgba([255, 255, 255, 255]));
            }
        }
        let mut p = Project::new("Edge", 64, 16, 24.0);
        p.plate = Some(scene::plate_from_bytes("edge", &png_bytes(&edge)).unwrap());
        let rg = preview_rgba(&p, 64, 16);
        let row: Vec<u8> = rg.chunks(2).take(64).map(|px| px[0]).collect();
        assert_eq!((row[0], row[63]), (0, 255));
        let greys = row.iter().filter(|v| **v > 20 && **v < 235).count();
        assert!(greys >= 3, "edge is unfiltered: {row:?}");
    }

    #[test]
    fn camera_pan_is_measured_in_project_pixels_at_any_render_size() {
        // One bright column on a dark plate, panned by 8 project pixels.
        let mut img = image::RgbaImage::from_pixel(64, 36, image::Rgba([10, 10, 10, 255]));
        for y in 0..36 {
            img.put_pixel(40, y, image::Rgba([250, 250, 250, 255]));
        }
        let mut p = Project::new("Pan", 64, 36, 24.0);
        p.plate = Some(scene::plate_from_bytes("pan", &png_bytes(&img)).unwrap());
        p.camera.focal_distance = 1000.0;
        p.camera.aperture = 0.0;
        let column = |p: &Project, w: u32, h: u32| -> f32 {
            let rgba = scene::compose_delivery_rgba(p, 1, w, h);
            let row = &rgba[..(w as usize) * 4];
            let (mut sum, mut weight) = (0.0f32, 0.0f32);
            for (x, px) in row.chunks(4).enumerate() {
                let v = (px[0] as f32 - 10.0).max(0.0);
                sum += v * x as f32;
                weight += v;
            }
            sum / weight.max(1.0)
        };
        let parked_small = column(&p, 64, 36);
        let parked_big = column(&p, 256, 144);
        p.camera.pos_x = 16.0;
        // The legacy plate sits at twice the focal distance, so it slides 8 px.
        let small = parked_small - column(&p, 64, 36);
        let big = parked_big - column(&p, 256, 144);
        assert!((small - 8.0).abs() < 1.5, "64 wide render moved {small}");
        assert!((big - 32.0).abs() < 3.0, "256 wide render moved {big}");
    }

    #[test]
    fn paint_fill_with_autogap_stays_inside_an_outline_that_has_a_gap() {
        let build = || {
            let mut p = Project::new("Gap", 100, 100, 24.0);
            let mut c = TlvCanvas::new(100, 100);
            c.draw_line(10, 10, 30, 10, 1, 255);
            c.draw_line(35, 10, 60, 10, 1, 255);
            c.draw_line(60, 10, 60, 60, 1, 255);
            c.draw_line(10, 60, 60, 60, 1, 255);
            c.draw_line(10, 10, 10, 60, 1, 255);
            p.canvases.insert("paint_1".into(), c);
            p
        };
        let mut leaky = build();
        let leaked = scene::paint_fill(&mut leaky, 1, 20, 20, 2, false).unwrap();
        assert!(leaked > 5000, "expected the fill to escape, got {leaked}");

        let mut sealed = build();
        let filled = scene::paint_fill(&mut sealed, 1, 20, 20, 2, true).unwrap();
        assert!(
            (2000..2600).contains(&filled),
            "autogap fill should cover the 49x49 box, got {filled}"
        );
    }

    #[test]
    fn slugs_round_trip_and_unknown_names_are_rejected() {
        for demo in DemoId::ALL {
            assert_eq!(DemoId::parse_str(demo.slug()), Some(demo));
        }
        assert_eq!(DemoId::parse_str("windmill"), None);
    }

    #[test]
    fn every_demo_has_a_plate_layer_under_a_cel_layer() {
        for demo in DemoId::ALL {
            let p = build(demo).unwrap();
            assert_eq!((p.width, p.height), (DEMO_WIDTH, DEMO_HEIGHT), "{demo:?}");
            let preview = scene::stage_preview(&p, 1, 64, 36).unwrap();
            assert!(preview.has_plate, "{demo:?} stage shows no plate");
            let plate_z = p
                .layers
                .iter()
                .find(|l| matches!(l.source, LayerSource::Plate(_)))
                .map(|l| l.z_depth)
                .unwrap_or_else(|| panic!("{demo:?} has no plate layer"));
            let cel_z = p
                .layers
                .iter()
                .find(|l| matches!(l.source, LayerSource::CelColumn { .. }))
                .map(|l| l.z_depth)
                .unwrap_or_else(|| panic!("{demo:?} has no cel layer"));
            assert!(plate_z >= cel_z, "{demo:?} plate must not sit in front");
            assert!(p.camera_keyframes.len() >= 2, "{demo:?} has no camera move");
            assert!(p.post_fx.is_post_active(), "{demo:?} has no post-FX");
        }
    }

    #[test]
    fn every_demo_drawing_is_inked_and_painted_without_leaking() {
        let canvas_px = (DEMO_WIDTH as usize) * (DEMO_HEIGHT as usize);
        for demo in DemoId::ALL {
            let p = build(demo).unwrap();
            assert_eq!(p.canvases.len(), demo.drawings() as usize, "{demo:?}");
            for drawing in 1..=demo.drawings() {
                let canvas = p
                    .canvases
                    .get(&format!("paint_{drawing}"))
                    .unwrap_or_else(|| panic!("{demo:?} is missing drawing {drawing}"));
                let (ink, paint) = ink_and_paint(canvas);
                assert!(ink > 1500, "{demo:?} drawing {drawing}: {ink} ink px");
                assert!(paint > 400, "{demo:?} drawing {drawing}: {paint} paint px");
                // A fill that escapes its outline floods the sheet.
                assert!(
                    paint < canvas_px / 8,
                    "{demo:?} drawing {drawing}: fill leaked ({paint} px)"
                );
            }
        }
    }

    #[test]
    fn demo_timeline_exposes_each_drawing_on_twos() {
        for demo in DemoId::ALL {
            let p = build(demo).unwrap();
            let n = demo.drawings();
            assert_eq!(p.xsheet.total_frames, 2 * n, "{demo:?}");
            assert_eq!(demo.frames(), 2 * n, "{demo:?}");
            assert_eq!(scene::cel_key(&p, 1), "paint_1");
            assert_eq!(scene::cel_key(&p, 2), "paint_1");
            assert_eq!(scene::cel_key(&p, 3), "paint_2");
            assert_eq!(scene::cel_key(&p, 2 * n), format!("paint_{n}"));
            // The camera turns round halfway, so the loop has no jump cut.
            let frames: Vec<u32> = p.camera_keyframes.iter().map(|k| k.frame).collect();
            assert_eq!(frames, vec![1, n + 1, 2 * n], "{demo:?}");
        }
    }

    #[test]
    fn the_kite_loop_lasts_two_seconds_and_the_others_one() {
        // One second made the kite's climb and drop frantic.
        assert_eq!(DemoId::MeadowKite.drawings(), 24);
        assert_eq!(DemoId::MeadowKite.frames(), 48);
        assert_eq!(DemoId::AlleyCat.frames(), 24);
        assert_eq!(DemoId::CockpitLock.frames(), 24);
        for demo in DemoId::ALL {
            let n = demo.drawings();
            let meta = demo.meta();
            assert!(
                meta.contains(&format!("{n} drawings on twos")),
                "{demo:?}: {meta}"
            );
        }
        assert!(DemoId::MeadowKite.summary().contains("24 drawings"));
    }

    #[test]
    fn the_kite_is_ornate_not_four_flat_triangles() {
        // Asked for on 2026-12-01: the plain red and gold diamond was dull. The
        // sail now carries a teal border band and halo, an ivory medallion with
        // red petals, gold studs and finials, and painted bows on the tail.
        let mut cel = Cel::new();
        draw_kite(&mut cel, 0);
        // Each colour is counted together with its cel-shadow tone.
        let count = |styles: &[u16]| {
            cel.canvas
                .pixels()
                .iter()
                .filter(|px| px.ink_style() == 0 && styles.contains(&px.paint_style()))
                .count()
        };
        for (name, styles, min) in [
            ("red", &[K_RED, K_RED_SHADE][..], 1500),
            ("gold", &[K_GOLD, K_GOLD_SHADE][..], 1000),
            ("teal", &[K_TEAL, K_TEAL_SHADE][..], 800),
            // Eight pockets of about 35 px each round the petals: one missed
            // pocket drops this below 250.
            ("ivory", &[K_IVORY][..], 250),
        ] {
            let n = count(styles);
            assert!(n >= min, "{name}: {n} px (want {min})");
        }
        // Bows and finials are separate small fills: count distinct painted
        // regions by flood labelling the paint channel.
        let (w, h) = (DEMO_WIDTH as usize, DEMO_HEIGHT as usize);
        let px = cel.canvas.pixels();
        let painted = |i: usize| px[i].ink_style() == 0 && px[i].paint_style() != 0;
        let mut seen = vec![false; w * h];
        let mut regions = 0;
        for start in 0..w * h {
            if seen[start] || !painted(start) {
                continue;
            }
            regions += 1;
            let mut stack = vec![start];
            seen[start] = true;
            while let Some(i) = stack.pop() {
                let (x, y) = (i % w, i / w);
                let style = px[i].paint_style();
                let mut push = |j: usize| {
                    if !seen[j] && painted(j) && px[j].paint_style() == style {
                        seen[j] = true;
                        stack.push(j);
                    }
                };
                if x > 0 {
                    push(i - 1);
                }
                if x + 1 < w {
                    push(i + 1);
                }
                if y > 0 {
                    push(i - w);
                }
                if y + 1 < h {
                    push(i + w);
                }
            }
        }
        assert!(regions >= 30, "only {regions} painted regions");
    }

    #[test]
    fn the_kite_climbs_drops_and_is_knocked_about_by_gusts() {
        let poses: Vec<(Pt, f32)> = (1..=DemoId::MeadowKite.drawings()).map(kite_pose).collect();
        let span = |f: fn(&(Pt, f32)) -> f32| {
            let v: Vec<f32> = poses.iter().map(f).collect();
            let lo = v.iter().copied().fold(f32::MAX, f32::min);
            let hi = v.iter().copied().fold(f32::MIN, f32::max);
            (lo, hi)
        };
        let (y_lo, y_hi) = span(|p| p.0 .1);
        let (x_lo, x_hi) = span(|p| p.0 .0);
        let (t_lo, t_hi) = span(|p| p.1);
        assert!(
            y_hi - y_lo >= 150.0,
            "kite only travels {} px vertically",
            y_hi - y_lo
        );
        assert!(
            x_hi - x_lo >= 100.0,
            "kite only travels {} px sideways",
            x_hi - x_lo
        );
        assert!(t_hi - t_lo >= 0.5, "sail only rolls {} rad", t_hi - t_lo);
        // The sail (84 px above the spar) and the tail (290 px below) stay in frame.
        assert!(
            y_lo >= 100.0 && y_hi <= 420.0,
            "kite leaves the frame: {y_lo}..{y_hi}"
        );
        assert!(
            x_lo >= 200.0 && x_hi <= 1000.0,
            "kite leaves the frame: {x_lo}..{x_hi}"
        );
        // A gust, not a metronome: the biggest vertical jump between two drawings
        // is at least three times the smallest one around the loop.
        let n = poses.len();
        let steps: Vec<f32> = (0..n)
            .map(|i| (poses[(i + 1) % n].0 .1 - poses[i].0 .1).abs())
            .collect();
        let big = steps.iter().copied().fold(f32::MIN, f32::max);
        let small = steps.iter().copied().fold(f32::MAX, f32::min);
        assert!(
            big >= 3.0 * small.max(4.0),
            "vertical steps are too even: {steps:?}"
        );
    }

    #[test]
    fn demo_drawings_differ_from_one_another() {
        for demo in DemoId::ALL {
            let p = build(demo).unwrap();
            let first = p.canvases.get("paint_1").unwrap();
            // Drawing 4 is a quarter of the way round the loop. (Drawing 7 is
            // half way, where a sine-driven pose passes through its start.)
            let later = p.canvases.get("paint_4").unwrap();
            let changed = first
                .pixels()
                .iter()
                .zip(later.pixels().iter())
                .filter(|(a, b)| a.to_u32() != b.to_u32())
                .count();
            assert!(changed > 800, "{demo:?} barely animates ({changed} px)");
        }
    }

    #[test]
    fn demos_render_frames_that_differ_from_each_other_and_from_the_placeholder() {
        let placeholder = scene::compose_delivery_rgba(&Project::default(), 1, RW, RH);
        let frames: Vec<Vec<u8>> = DemoId::ALL
            .iter()
            .map(|d| scene::compose_delivery_rgba(&build(*d).unwrap(), 1, RW, RH))
            .collect();
        for (i, a) in frames.iter().enumerate() {
            assert!(
                mean_abs_diff(a, &placeholder) > 20.0,
                "demo {i} renders close to the meadow placeholder"
            );
            for (j, b) in frames.iter().enumerate().skip(i + 1) {
                assert!(
                    mean_abs_diff(a, b) > 20.0,
                    "demos {i} and {j} render nearly the same frame"
                );
            }
        }
    }

    #[test]
    fn the_cel_is_visible_in_the_rendered_frame() {
        for demo in DemoId::ALL {
            let with_cel = build(demo).unwrap();
            let mut without = with_cel.clone();
            without.canvases.clear();
            let a = scene::compose_delivery_rgba(&with_cel, 1, RW, RH);
            let b = scene::compose_delivery_rgba(&without, 1, RW, RH);
            let changed = a
                .chunks(4)
                .zip(b.chunks(4))
                .filter(|(x, y)| {
                    x.iter()
                        .zip(y.iter())
                        .any(|(p, q)| (*p as i32 - *q as i32).abs() > 24)
                })
                .count();
            assert!(changed > 150, "{demo:?} cel changes only {changed} px");
        }
    }

    #[test]
    fn a_drawing_on_an_otherwise_empty_project_renders_on_paper_not_the_meadow() {
        let mut p = Project::new("Blank", 64, 36, 24.0);
        let mut canvas = TlvCanvas::new(64, 36);
        canvas.draw_line(4, 30, 60, 30, 1, 255);
        p.canvases.insert("paint_1".into(), canvas);
        let rgba = scene::compose_delivery_rgba(&p, 1, 64, 36);
        // Top-left is sky blue in the placeholder; paper is near white.
        assert!(
            rgba[0] > 225 && rgba[1] > 225 && rgba[2] > 215,
            "expected paper, got {:?}",
            &rgba[0..4]
        );
        // Every later frame of that project stays on paper too.
        let later = scene::compose_delivery_rgba(&p, 9, 64, 36);
        assert!(
            later[0] > 225 && later[1] > 225,
            "frame 9 fell back to the meadow"
        );
    }

    #[test]
    fn an_empty_project_still_renders_the_placeholder_meadow() {
        let rgba = scene::compose_delivery_rgba(&Project::default(), 1, 64, 36);
        assert!(
            rgba[2] > rgba[0] && rgba[2] > 200,
            "expected sky blue, got {:?}",
            &rgba[0..4]
        );
    }
}
