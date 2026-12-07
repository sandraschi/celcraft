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
use cel_tlv::{draw_bezier_ink, flood_fill, BezierInk, ColorRgba, PackedPixel, TlvCanvas};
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
    /// Tabby cat walking the rainy alley plate under the neon signs.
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
            // Four seconds: the cat walks the width of the frame in eight strides.
            DemoId::AlleyCat => 48,
            DemoId::CockpitLock => 12,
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
            DemoId::MeadowKite => "Watercolor meadow plate; a girl in a straw hat and white sundress, seen from behind, flies an ornate red, gold and teal kite (sunburst medallion, studded border, finials, streamers, five bows on the tail) past two swallows. Her raised arm follows the line, and her hair, skirt and ribbons move in the same wind as the kite. Kite and girl are separate levels, inked and flood-filled on 24 drawings held on twos: the kite climbs on a gust, stalls, drops and is hauled back up. Pastoral grade, sun shafts, dust motes, a slow push-in.",
            DemoId::AlleyCat => "Rainy neon alley plate; a slate-grey tabby with white socks walks the length of the wet street in eight strides across 48 drawings, its paws planted on the pavement as it walks over them, head nodding, tail swaying, with an ear flick and a blink. Pink and cyan neon rim paint and cel shadow, neon grade, bloom, rain, shallow focus on the cat.",
            DemoId::CockpitLock => "1980s cockpit plate with a green targeting HUD drawn as a cel: the reticle hunts, closes on the target and locks with cyan brackets. Golden-hour grade, bloom and film grain.",
        }
    }

    pub fn meta(self) -> &'static str {
        match self {
            DemoId::MeadowKite => "1280x720 @ 24 fps | plate + 2 cel layers | 24 drawings on twos",
            DemoId::AlleyCat => "1280x720 @ 24 fps | plate + cel layer | 48 drawings on twos",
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
    /// Multiplies the outline width of `shape`, so a character drawn larger
    /// keeps lines in proportion.
    ink_scale: f32,
}

impl Cel {
    fn new() -> Self {
        Self {
            canvas: TlvCanvas::new(DEMO_WIDTH, DEMO_HEIGHT),
            ink_scale: 1.0,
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

/// Phase for the 12-drawing HUD demo, whose timing is keyed to drawing numbers.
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
        // Right of centre, so the girl can walk the left half under it
        // without her hand ever reaching the sail.
        820.0 + 70.0 * (phi + 0.9).sin() + 28.0 * (2.0 * phi + 2.2).sin(),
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
    let sway = |offset: f32| wind(phi, offset);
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

    // Flying line from the bridle on the lower spar down to the girl's raised
    // hand. It sags a little, less while the kite climbs and pulls it tight.
    let cross = at((0.0, 18.0));
    let hand = kite_hand(drawing);
    let sag = 16.0 + 8.0 * (phi + 1.1).sin() - 6.0 * line_tension(phi);
    let string = [
        cross,
        add(mix(cross, hand, 0.33), (0.0, sag)),
        add(mix(cross, hand, 0.66), (0.0, 1.1 * sag)),
        hand,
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

// ---- Meadow Kite: the girl flying it ---------------------------------------

const G_SKIN: u16 = 11;
const G_SKIN_SHADE: u16 = 12;
const G_DRESS: u16 = 13;
const G_DRESS_SHADE: u16 = 14;
const G_HAIR: u16 = 15;
const G_HAIR_SHADE: u16 = 16;
const G_STRAW: u16 = 17;
const G_STRAW_SHADE: u16 = 18;
const G_GRASS: u16 = 19;

/// Her level (drawings `girl_<n>`) and the X-sheet column that exposes it.
const GIRL_LEVEL: &str = "girl";
const GIRL_COLUMN: &str = "Girl";
/// Just in front of the kite's layer (900): close enough in depth that a camera
/// move cannot pull her hand off the line.
const GIRL_Z: f32 = 880.0;
/// Her waist, and the point between her feet she sways about, in her own
/// units (the size she was first drawn at).
const GIRL_WAIST: Pt = (400.0, 560.0);
const GIRL_FEET: Pt = (400.0, 750.0);
/// How much larger than her own units she is drawn.
const GIRL_SCALE: f32 = 1.55;

fn girl_palette(p: &mut Project) {
    swatch(p, G_SKIN, "Skin", [0.98, 0.86, 0.76, 1.0], "paint");
    swatch(
        p,
        G_SKIN_SHADE,
        "Skin_Shade",
        [0.90, 0.70, 0.62, 1.0],
        "paint",
    );
    swatch(p, G_DRESS, "Dress", [0.95, 0.96, 0.99, 1.0], "paint");
    swatch(
        p,
        G_DRESS_SHADE,
        "Dress_Shade",
        [0.72, 0.78, 0.90, 1.0],
        "paint",
    );
    swatch(p, G_HAIR, "Hair", [0.30, 0.19, 0.14, 1.0], "paint");
    swatch(
        p,
        G_HAIR_SHADE,
        "Hair_Shade",
        [0.19, 0.11, 0.09, 1.0],
        "paint",
    );
    swatch(p, G_STRAW, "Straw", [0.95, 0.83, 0.55, 1.0], "paint");
    swatch(
        p,
        G_STRAW_SHADE,
        "Straw_Shade",
        [0.80, 0.64, 0.38, 1.0],
        "paint",
    );
    swatch(p, G_GRASS, "Grass", [0.37, 0.58, 0.24, 1.0], "ink");
}

/// The wind that moves the kite's tail, her hair, skirt and ribbons alike.
fn wind(phi: f32, offset: f32) -> f32 {
    30.0 * (phi + offset).sin() + 16.0 * (2.0 * phi + offset).sin()
}

/// Pull on the line, -1 to 1: positive while the kite climbs (its y falls).
/// The derivative of the kite's height in `kite_pose`.
fn line_tension(phi: f32) -> f32 {
    let dy = -85.0 * phi.cos() - 70.0 * (2.0 * phi + 0.8).cos() + 36.0 * (3.0 * phi + 2.0).cos();
    (-dy / 120.0).clamp(-1.0, 1.0)
}

/// Where the flying line is tied to the kite.
fn kite_bridle(drawing: u32) -> Pt {
    let (centre, tilt) = kite_pose(drawing);
    add(centre, rot((0.0, 18.0), tilt))
}

fn scale(p: Pt, k: f32) -> Pt {
    (p.0 * k, p.1 * k)
}

fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}

fn perp(v: Pt) -> Pt {
    (-v.1, v.0)
}

/// Her walking speed, -1 (away from the kite) to 1 (toward it): the slope of
/// her path in `girl_feet`.
fn girl_speed(phi: f32) -> f32 {
    ((-160.0 * (phi + 0.5).sin() + 60.0 * (2.0 * phi + 1.0).cos()) / 190.0).clamp(-1.0, 1.0)
}

/// Where she stands: she walks back and forth under the kite, letting line out
/// and hauling it in, four strides a loop, rising on each step.
fn girl_feet(drawing: u32) -> Pt {
    let phi = kite_phase(drawing);
    let x = GIRL_FEET.0 - 90.0 + 160.0 * (phi + 0.5).cos() + 30.0 * (2.0 * phi + 1.0).sin();
    let step = (4.0 * phi).sin().abs();
    let bob = -14.0 * (0.3 + 0.7 * girl_speed(phi).abs()) * step;
    (x, GIRL_FEET.1 + bob)
}

/// A point given in her own units relative to her waist, scaled up, swayed
/// about her feet by `lean` and placed where she stands.
fn girl_point(lean: f32, feet: Pt, p: Pt) -> Pt {
    let local = scale(
        (
            GIRL_WAIST.0 + p.0 - GIRL_FEET.0,
            GIRL_WAIST.1 + p.1 - GIRL_FEET.1,
        ),
        GIRL_SCALE,
    );
    add(feet, rot(local, lean))
}

struct GirlRig {
    lean: f32,
    feet: Pt,
    speed: f32,
    shoulder: Pt,
    elbow: Pt,
    hand: Pt,
}

/// Her pose in canvas pixels. She leans the way she walks and toward the kite
/// when it pulls, and her raised arm points along the line.
fn girl_rig(drawing: u32) -> GirlRig {
    let phi = kite_phase(drawing);
    let tension = line_tension(phi);
    let speed = girl_speed(phi);
    let feet = girl_feet(drawing);
    let lean = 0.02 + 0.07 * speed + 0.02 * tension;
    let shoulder = girl_point(lean, feet, (27.0, -86.0));
    let bridle = kite_bridle(drawing);
    // Toward the kite, but never lower than about 17 degrees above level: she
    // is near the camera and the kite far off, so it can sink below her
    // shoulder in the frame while she still holds the line up.
    let mut to_kite = unit(sub(bridle, shoulder));
    if to_kite.1 > -0.3 {
        to_kite = unit((to_kite.0, -0.3));
    }
    // A sinking kite gets a tug: the arm draws in, then reaches out again.
    let reach = GIRL_SCALE * (1.0 + 0.12 * tension);
    // Elbow a little below the straight line, so the arm reads as bent.
    let elbow = add(shoulder, scale(rot(to_kite, 0.22), 42.0 * reach));
    let hand = add(elbow, scale(rot(to_kite, -0.06), 38.0 * reach));
    GirlRig {
        lean,
        feet,
        speed,
        shoulder,
        elbow,
        hand,
    }
}

/// Where the kite's line ends: in her raised hand.
fn kite_hand(drawing: u32) -> Pt {
    girl_rig(drawing).hand
}

type Seg = [Pt; 4];

fn seg(a: Pt, b: Pt) -> Seg {
    [a, mix(a, b, 1.0 / 3.0), mix(a, b, 2.0 / 3.0), b]
}

/// A closed outline through `points` with straight sides.
fn polygon(points: &[Pt]) -> Vec<Seg> {
    (0..points.len())
        .map(|i| seg(points[i], points[(i + 1) % points.len()]))
        .collect()
}

/// An ellipse as four cubic arcs, rotated by `tilt`.
fn ellipse_segs(c: Pt, rx: f32, ry: f32, tilt: f32) -> Vec<Seg> {
    let k = 4.0 / 3.0 * (PI / 8.0).tan();
    (0..4)
        .map(|i| {
            let a0 = i as f32 * PI / 2.0;
            let a1 = a0 + PI / 2.0;
            let at = |a: f32| (rx * a.cos(), ry * a.sin());
            let tangent = |a: f32| (-rx * a.sin(), ry * a.cos());
            let local = [
                at(a0),
                add(at(a0), scale(tangent(a0), k)),
                add(at(a1), scale(tangent(a1), -k)),
                at(a1),
            ];
            local.map(|q| add(c, rot(q, tilt)))
        })
        .collect()
}

/// A limb from `a` through `b` to `c`, tapering from `wa` to `wc` half-width.
fn limb(a: Pt, b: Pt, c: Pt, wa: f32, wb: f32, wc: f32) -> Vec<Seg> {
    let n1 = perp(unit(sub(b, a)));
    let n2 = perp(unit(sub(c, b)));
    let nb = unit(add(n1, n2));
    let side = |p: Pt, n: Pt, w: f32| add(p, scale(n, w));
    polygon(&[
        side(a, n1, wa),
        side(b, nb, wb),
        side(c, n2, wc),
        side(c, n2, -wc),
        side(b, nb, -wb),
        side(a, n1, -wa),
    ])
}

fn outline_points(segs: &[Seg]) -> Vec<Pt> {
    let dist = |a: Pt, b: Pt| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let mut pts = Vec::new();
    for s in segs {
        let len = dist(s[0], s[1]) + dist(s[1], s[2]) + dist(s[2], s[3]);
        let n = ((len / 2.0).ceil() as usize).clamp(4, 400);
        for i in 0..n {
            pts.push(cubic(*s, i as f32 / n as f32));
        }
    }
    pts
}

/// Where a horizontal line at `y` crosses the outline, left to right.
fn crossings(poly: &[Pt], y: f32) -> Vec<f32> {
    let mut xs = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 <= y) != (b.1 <= y) {
            xs.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
        }
    }
    xs.sort_by(|p, q| p.total_cmp(q));
    xs
}

impl Cel {
    /// Draw a closed shape in front of what is already on the cel: clear what it
    /// covers, ink its outline, flood-fill its inside. Draw back to front.
    fn shape(&mut self, segs: &[Seg], paint: u16, ink: f32) {
        let poly = outline_points(segs);
        let ink = ink * self.ink_scale;
        self.clear_inside(&poly);
        for s in segs {
            self.curve(*s, K_INK, ink, ink);
        }
        if let Some(seed) = self.inside_seed(&poly) {
            self.fill(seed, paint);
        }
    }

    fn clear_inside(&mut self, poly: &[Pt]) {
        let (w, h) = (self.canvas.width() as f32, self.canvas.height() as f32);
        let lo = poly
            .iter()
            .map(|p| p.1)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0);
        let hi = poly
            .iter()
            .map(|p| p.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(h - 1.0);
        let mut y = lo;
        while y <= hi {
            for pair in crossings(poly, y + 0.5).chunks(2) {
                if let [a, b] = pair {
                    let x0 = a.round().max(0.0);
                    let x1 = (b.round() - 1.0).min(w - 1.0);
                    let mut x = x0;
                    while x <= x1 {
                        let _ = self
                            .canvas
                            .set_pixel(x as u32, y as u32, PackedPixel::EMPTY);
                        x += 1.0;
                    }
                }
            }
            y += 1.0;
        }
    }

    /// The pixels whose centres lie inside `poly`, clipped to the cel.
    fn inside_pixels(&self, poly: &[Pt]) -> Vec<(u32, u32)> {
        let (w, h) = (self.canvas.width() as f32, self.canvas.height() as f32);
        let lo = poly
            .iter()
            .map(|p| p.1)
            .fold(f32::MAX, f32::min)
            .floor()
            .max(0.0);
        let hi = poly
            .iter()
            .map(|p| p.1)
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(h - 1.0);
        let mut out = Vec::new();
        let mut y = lo;
        while y <= hi {
            for pair in crossings(poly, y + 0.5).chunks(2) {
                if let [a, b] = pair {
                    let x0 = a.round().max(0.0) as u32;
                    let x1 = (b.round() - 1.0).min(w - 1.0);
                    if x1 < 0.0 {
                        continue;
                    }
                    out.extend((x0..=x1 as u32).map(|x| (x, y as u32)));
                }
            }
            y += 1.0;
        }
        out
    }

    /// Paint the inside of `poly` with no outline, only where the cel is still
    /// empty: soft things like a shadow on the ground.
    fn blob(&mut self, poly: &[Pt], paint: u16) {
        for (x, y) in self.inside_pixels(poly) {
            if self
                .canvas
                .get_pixel(x, y)
                .map(|px| px.ink_style() == 0 && px.paint_style() == 0)
                .unwrap_or(false)
            {
                let _ = self.canvas.set_paint(x, y, paint);
            }
        }
    }

    /// Repaint `from` as `to` inside `poly`, with no outline: a tone area.
    fn tint(&mut self, poly: &[Pt], from: u16, to: u16) {
        for (x, y) in self.inside_pixels(poly) {
            let px = self.canvas.get_pixel(x, y);
            if px
                .map(|px| px.paint_style() == from && px.ink_style() == 0)
                .unwrap_or(false)
            {
                let _ = self.canvas.set_paint(x, y, to);
            }
        }
    }

    /// Wet ground mirrors what stands on it: everything above `ground` is
    /// copied below it upside down, squashed and rippled, in one see-through
    /// paint, over empty pixels and over the `under` paint (a ground shadow).
    fn reflect(&mut self, ground: f32, paint: u16, under: u16) {
        let (w, h) = (self.canvas.width() as i32, self.canvas.height() as i32);
        let g = ground.round() as i32;
        for ty in (g + 1)..h {
            let depth = (ty - g) as f32;
            let sy = g - (depth / 0.7).round() as i32;
            if sy < 0 {
                break;
            }
            let shift = (3.0 * (0.4 * depth).sin()).round() as i32;
            for tx in 0..w {
                let sx = tx + shift;
                if sx < 0 || sx >= w {
                    continue;
                }
                let Ok(src) = self.canvas.get_pixel(sx as u32, sy as u32) else {
                    continue;
                };
                let solid =
                    src.ink_style() > 0 || (src.paint_style() > 0 && src.paint_style() != under);
                if !solid {
                    continue;
                }
                let free = self
                    .canvas
                    .get_pixel(tx as u32, ty as u32)
                    .map(|px| px.ink_style() == 0 && [0, under].contains(&px.paint_style()))
                    .unwrap_or(false);
                if free {
                    let _ =
                        self.canvas
                            .set_pixel(tx as u32, ty as u32, PackedPixel::new(0, paint, 0));
                }
            }
        }
    }

    /// A pixel well inside the outline and not on ink, to seed the fill.
    fn inside_seed(&self, poly: &[Pt]) -> Option<Pt> {
        let (w, h) = (self.canvas.width() as f32, self.canvas.height() as f32);
        let lo = poly.iter().map(|p| p.1).fold(f32::MAX, f32::min);
        let hi = poly.iter().map(|p| p.1).fold(f32::MIN, f32::max);
        for f in [0.5f32, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8, 0.1, 0.9] {
            let y = (lo + f * (hi - lo)).floor();
            if y < 0.0 || y >= h {
                continue;
            }
            let widest = crossings(poly, y + 0.5)
                .chunks(2)
                .filter_map(|pair| match pair {
                    [a, b] => Some((*a, *b)),
                    _ => None,
                })
                .max_by(|p, q| (p.1 - p.0).total_cmp(&(q.1 - q.0)));
            let Some((a, b)) = widest else {
                continue;
            };
            // Only the part on the canvas can be filled (a shape may be cut
            // by the frame edge).
            let (a, b) = (a.max(0.0), b.min(w - 1.0));
            let x = (0.5 * (a + b)).floor();
            if b - a < 5.0 || x < 0.0 || x >= w {
                continue;
            }
            let clear = self
                .canvas
                .get_pixel(x as u32, y as u32)
                .map(|px| px.ink_style() == 0)
                .unwrap_or(false);
            if clear {
                return Some((x, y));
            }
        }
        None
    }
}

/// The girl flying the kite, seen from behind: straw hat, long hair, a white
/// sundress with a red sash. Everything but her raised arm is drawn relative to
/// her waist and swayed about her feet; the arm follows the line to the kite.
fn draw_girl(cel: &mut Cel, drawing: u32) {
    let phi = kite_phase(drawing);
    let rig = girl_rig(drawing);
    let lean = rig.lean;
    let feet = rig.feet;
    let k = GIRL_SCALE;
    cel.ink_scale = 1.3;
    let w = |x: f32, y: f32| girl_point(lean, feet, (x, y));
    let tf = |s: Seg| s.map(|p| girl_point(lean, feet, p));
    let segs = |list: &[Seg]| -> Vec<Seg> { list.iter().map(|s| tf(*s)).collect() };
    let bulge = |a: Pt, b: Pt, d: f32| -> Seg {
        [
            a,
            add(mix(a, b, 1.0 / 3.0), (0.0, d)),
            add(mix(a, b, 2.0 / 3.0), (0.0, d)),
            b,
        ]
    };
    // The same wind as the kite's tail, each part a little out of step; walking
    // makes hair, hem and sash trail behind her too.
    let trail = rig.speed;
    let drift = 8.0 + 0.25 * wind(phi, 0.3) - 10.0 * trail;
    let hem = 6.0 + 0.15 * wind(phi, 0.8) - 8.0 * trail;
    let sash = 10.0 + 0.4 * wind(phi, 1.2) - 10.0 * trail;
    let ribbon = 0.5 * wind(phi, 1.6);

    // Legs, mostly behind the skirt and the grass, swinging with her stride:
    // four strides a loop, longer the faster she walks.
    let swing = 0.34 * (4.0 * phi).sin() * (0.35 + 0.65 * trail.abs());
    for (hip_x, a) in [(-17.0f32, swing), (15.0, -swing)] {
        let hip = (hip_x, 104.0);
        let knee = add(hip, rot((0.0, 50.0), a));
        let foot = add(knee, rot((0.0, 54.0), 1.4 * a));
        cel.shape(&segs(&limb(hip, knee, foot, 7.5, 6.0, 5.0)), G_SKIN, 1.2);
    }

    // Skirt, flared by the wind toward the kite, with a scalloped hem.
    let hem_r = (62.0 + hem, 118.0);
    let hem_m1 = (22.0 + 0.8 * hem, 122.0);
    let hem_m2 = (-18.0 + 0.6 * hem, 121.0);
    let hem_l = (-56.0 + 0.4 * hem, 116.0);
    let skirt = [
        seg((-20.0, 2.0), (20.0, 2.0)),
        [
            (20.0, 2.0),
            (34.0 + 0.3 * hem, 40.0),
            (52.0 + 0.6 * hem, 90.0),
            hem_r,
        ],
        bulge(hem_r, hem_m1, 8.0),
        bulge(hem_m1, hem_m2, 8.0),
        bulge(hem_m2, hem_l, 8.0),
        [hem_l, (-46.0, 80.0), (-30.0, 36.0), (-20.0, 2.0)],
    ];
    cel.shape(&segs(&skirt), G_DRESS, 1.6);
    for fold in [
        [
            (4.0, 22.0),
            (6.0, 50.0),
            (8.0 + 0.4 * hem, 82.0),
            (10.0 + 0.5 * hem, 110.0),
        ],
        [
            (-12.0, 24.0),
            (-16.0, 52.0),
            (-20.0 + 0.2 * hem, 84.0),
            (-24.0 + 0.3 * hem, 108.0),
        ],
    ] {
        cel.curve(tf(fold), K_INK, 1.1, 0.7);
    }

    // Bodice, seen from the back.
    let bodice = [
        [
            (-9.0, -98.0),
            (-18.0, -96.0),
            (-25.0, -93.0),
            (-28.0, -86.0),
        ],
        [
            (-28.0, -86.0),
            (-27.0, -60.0),
            (-21.0, -24.0),
            (-19.0, -2.0),
        ],
        seg((-19.0, -2.0), (19.0, -2.0)),
        [(19.0, -2.0), (21.0, -24.0), (27.0, -60.0), (28.0, -86.0)],
        [(28.0, -86.0), (25.0, -93.0), (18.0, -96.0), (9.0, -98.0)],
        [(9.0, -98.0), (4.0, -95.0), (-4.0, -95.0), (-9.0, -98.0)],
    ];
    cel.shape(&segs(&bodice), G_DRESS, 1.6);

    // Left arm hanging at her side, holding the reel; a puffed sleeve on top.
    cel.shape(
        &segs(&limb(
            (-26.0, -80.0),
            (-35.0, -40.0),
            (-31.0, -4.0),
            6.0,
            5.0,
            4.5,
        )),
        G_SKIN,
        1.2,
    );
    let reel = w(-31.0, 10.0);
    cel.shape(
        &ellipse_segs(reel, 10.0 * k, 12.0 * k, lean),
        G_STRAW_SHADE,
        1.4,
    );
    cel.ellipse(reel, 4.0 * k, 4.0 * k, K_INK, 1.2);
    cel.shape(
        &ellipse_segs(w(-31.0, -3.0), 6.0 * k, 6.5 * k, lean),
        G_SKIN,
        1.2,
    );
    cel.shape(
        &ellipse_segs(w(-27.0, -78.0), 10.0 * k, 12.0 * k, lean + 0.3),
        G_DRESS,
        1.4,
    );

    // Sash tails streaming toward the kite, then the sash, then the bow.
    for (end, s) in [
        ((12.0 + sash, 54.0), -1.0f32),
        ((26.0 + 1.2 * sash, 44.0), 1.0),
    ] {
        let knot = (2.0 * s, 4.0);
        let notch = add(end, (0.0, -6.0));
        let reach = 0.3 * (end.0 - knot.0);
        let tail = [
            [
                add(knot, (-3.0, 0.0)),
                (knot.0 - 3.0 + reach, 20.0),
                (end.0 - 8.0, end.1 - 14.0),
                add(end, (-6.0, 0.0)),
            ],
            seg(add(end, (-6.0, 0.0)), notch),
            seg(notch, add(end, (6.0, 0.0))),
            [
                add(end, (6.0, 0.0)),
                (end.0 + 2.0, end.1 - 16.0),
                (knot.0 + 3.0 + reach, 18.0),
                add(knot, (3.0, 0.0)),
            ],
            seg(add(knot, (3.0, 0.0)), add(knot, (-3.0, 0.0))),
        ];
        cel.shape(&segs(&tail), K_RED, 1.2);
    }
    let band = [
        seg((-21.0, -8.0), (21.0, -8.0)),
        seg((21.0, -8.0), (22.0, 6.0)),
        [(22.0, 6.0), (8.0, 9.0), (-8.0, 9.0), (-22.0, 6.0)],
        seg((-22.0, 6.0), (-21.0, -8.0)),
    ];
    cel.shape(&segs(&band), K_RED, 1.4);
    for s in [-1.0f32, 1.0] {
        let tip = 22.0 * s + if s > 0.0 { 0.15 * sash } else { 0.0 };
        let bow_loop = [
            [(0.0, -1.0), (6.0 * s, -15.0), (tip, -16.0), (tip, -3.0)],
            [(tip, -3.0), (tip, 9.0), (6.0 * s, 11.0), (0.0, -1.0)],
        ];
        cel.shape(&segs(&bow_loop), K_RED, 1.3);
    }
    cel.shape(
        &ellipse_segs(w(0.0, -1.0), 4.5 * k, 4.5 * k, 0.0),
        K_RED,
        1.2,
    );

    // Head, then hair over it, leaving a sliver of cheek on the kite side.
    let hc = (6.0f32, -122.0f32);
    let h = |x: f32, y: f32| (hc.0 + x, hc.1 + y);
    cel.shape(
        &ellipse_segs(w(hc.0, hc.1), 19.0 * k, 22.0 * k, lean),
        G_SKIN,
        1.4,
    );
    let d = drift;
    let tip1 = h(-15.0 + d, 100.0);
    let n1 = h(-3.0 + 0.6 * d, 82.0);
    let tip2 = h(7.0 + d, 106.0);
    let n2 = h(15.0 + 0.6 * d, 82.0);
    let tip3 = h(27.0 + d, 98.0);
    let side = h(26.0 + 0.3 * d, 50.0);
    let hair = [
        [
            h(-20.0, -10.0),
            h(-26.0, 8.0),
            h(-29.0, 30.0),
            h(-27.0, 52.0),
        ],
        [
            h(-27.0, 52.0),
            h(-25.0, 70.0),
            h(-20.0 + 0.5 * d, 86.0),
            tip1,
        ],
        [tip1, h(-10.0 + d, 94.0), h(-6.0 + 0.7 * d, 88.0), n1],
        [n1, h(0.7 * d, 90.0), h(4.0 + d, 98.0), tip2],
        [tip2, h(10.0 + d, 98.0), h(13.0 + 0.7 * d, 90.0), n2],
        [n2, h(18.0 + 0.7 * d, 88.0), h(22.0 + d, 94.0), tip3],
        [tip3, h(28.0 + 0.8 * d, 84.0), h(29.0 + 0.5 * d, 64.0), side],
        [side, h(24.0, 36.0), h(15.0, 24.0), h(10.0, 12.0)],
        [h(10.0, 12.0), h(8.0, 4.0), h(9.0, -4.0), h(11.0, -10.0)],
        [
            h(11.0, -10.0),
            h(8.0, -30.0),
            h(-14.0, -30.0),
            h(-20.0, -10.0),
        ],
    ];
    cel.shape(&segs(&hair), G_HAIR, 1.5);
    for strand in [
        [
            h(-8.0, -4.0),
            h(-13.0, 30.0),
            h(-11.0, 62.0),
            h(-12.0 + 0.8 * d, 90.0),
        ],
        [
            h(4.0, 0.0),
            h(3.0, 34.0),
            h(6.0, 64.0),
            h(6.0 + 0.9 * d, 96.0),
        ],
        [
            h(14.0, 40.0),
            h(18.0, 56.0),
            h(20.0 + 0.4 * d, 72.0),
            h(21.0 + 0.8 * d, 90.0),
        ],
    ] {
        cel.curve(tf(strand), G_HAIR_SHADE, 1.3, 0.7);
    }

    // Raised right arm, in front of the hair, the hand closed on the line.
    let (s, e, hand) = (rig.shoulder, rig.elbow, rig.hand);
    cel.shape(&limb(s, e, hand, 6.5 * k, 5.0 * k, 4.2 * k), G_SKIN, 1.2);
    let upper = unit(sub(e, s));
    cel.shape(
        &ellipse_segs(
            add(s, scale(upper, 5.0 * k)),
            12.0 * k,
            10.0 * k,
            upper.1.atan2(upper.0),
        ),
        G_DRESS,
        1.4,
    );
    cel.shape(&ellipse_segs(hand, 6.5 * k, 6.0 * k, 0.0), G_SKIN, 1.2);

    // Straw hat: brim, crown, red band, ribbons flying toward the kite.
    let brim = w(hc.0, hc.1 - 14.0);
    cel.shape(
        &ellipse_segs(brim, 40.0 * k, 10.0 * k, lean - 0.08),
        G_STRAW,
        1.5,
    );
    let crown = [
        [
            h(-19.0, -17.0),
            h(-20.0, -30.0),
            h(-13.0, -41.0),
            h(0.0, -41.0),
        ],
        [
            h(0.0, -41.0),
            h(13.0, -41.0),
            h(20.0, -30.0),
            h(19.0, -17.0),
        ],
        [
            h(19.0, -17.0),
            h(8.0, -13.0),
            h(-8.0, -13.0),
            h(-19.0, -17.0),
        ],
    ];
    cel.shape(&segs(&crown), G_STRAW, 1.5);
    let hat_band = [
        seg(h(-19.5, -19.0), h(-19.0, -25.0)),
        [
            h(-19.0, -25.0),
            h(-8.0, -22.0),
            h(8.0, -22.0),
            h(19.0, -25.0),
        ],
        seg(h(19.0, -25.0), h(19.5, -19.0)),
        [
            h(19.5, -19.0),
            h(8.0, -15.0),
            h(-8.0, -15.0),
            h(-19.5, -19.0),
        ],
    ];
    cel.shape(&segs(&hat_band), K_RED, 1.2);
    for (dy, len) in [(0.0f32, 1.0f32), (5.0, 0.8)] {
        let root = h(17.0, -20.0 + dy);
        let streamer = [
            root,
            add(root, (12.0 * len, 4.0 + 0.1 * ribbon)),
            add(root, (24.0 * len, 10.0 + 0.2 * ribbon)),
            add(root, (36.0 * len, 14.0 + 0.3 * ribbon)),
        ];
        cel.curve(tf(streamer), K_RIBBON, 5.0, 1.4);
    }

    // Grass along the ground she walks, rooted, bending in the wind.
    for i in 0..44 {
        let fi = i as f32;
        let x = 80.0 + fi * 13.0 + 5.0 * (fi * 2.7).sin();
        let tall = 44.0 + 30.0 * (0.5 + 0.5 * (fi * 1.9).sin());
        let bend = 8.0 + 0.3 * wind(phi, 0.2 * fi);
        let base = (x, 732.0);
        let blade = [
            base,
            add(base, (0.2 * bend, -0.4 * tall)),
            add(base, (0.6 * bend, -0.75 * tall)),
            add(base, (bend, -tall)),
        ];
        cel.curve(blade, G_GRASS, 3.2, 0.7);
    }

    cel.shade(G_SKIN, G_SKIN_SHADE, -6, -6);
    cel.shade(G_DRESS, G_DRESS_SHADE, -8, -8);
    cel.shade(G_HAIR, G_HAIR_SHADE, -6, -6);
    cel.shade(G_STRAW, G_STRAW_SHADE, -6, -6);
    cel.shade(K_RED, K_RED_SHADE, -4, -4);
    cel.ink_scale = 1.0;
}

// ---- Neon Alley Cat --------------------------------------------------------

const C_INK: u16 = 1;
const C_FUR: u16 = 2;
const C_SHADE: u16 = 3;
const C_EYE: u16 = 4;
const C_STRIPE: u16 = 5;
const C_RIM: u16 = 6;
const C_RIM_CYAN: u16 = 7;
const C_LIGHT: u16 = 8;
const C_NOSE: u16 = 9;
const C_LEG: u16 = 10;
const C_REFLECT: u16 = 11;
const C_GROUND: u16 = 12;

/// A slate-grey tabby, dark enough to sit in the night alley; the neon signs
/// paint pink and cyan rims on it.
fn cat_palette(p: &mut Project) {
    swatch(p, C_INK, "Ink", [0.05, 0.04, 0.09, 1.0], "ink");
    swatch(p, C_FUR, "Fur", [0.33, 0.34, 0.46, 1.0], "paint");
    swatch(p, C_SHADE, "Fur_Shade", [0.17, 0.16, 0.28, 1.0], "paint");
    swatch(p, C_EYE, "Eye_Glow", [1.0, 0.80, 0.28, 1.0], "paint");
    swatch(p, C_STRIPE, "Fur_Stripe", [0.14, 0.13, 0.23, 1.0], "ink");
    swatch(p, C_RIM, "Neon_Rim_Pink", [1.0, 0.45, 0.78, 1.0], "paint");
    swatch(
        p,
        C_RIM_CYAN,
        "Neon_Rim_Cyan",
        [0.40, 0.95, 0.98, 1.0],
        "paint",
    );
    swatch(p, C_LIGHT, "Fur_Light", [0.82, 0.82, 0.90, 1.0], "paint");
    swatch(p, C_NOSE, "Nose", [0.93, 0.52, 0.62, 1.0], "paint");
    // The legs are the fur colour under their own name, so the neon rims
    // (cast from the fur) stay on the body.
    swatch(p, C_LEG, "Fur_Leg", [0.33, 0.34, 0.46, 1.0], "paint");
    swatch(
        p,
        C_REFLECT,
        "Wet_Reflection",
        [0.62, 0.52, 0.90, 0.42],
        "paint",
    );
    swatch(
        p,
        C_GROUND,
        "Ground_Shadow",
        [0.03, 0.02, 0.08, 0.5],
        "paint",
    );
}

/// Strides the cat takes in one loop.
const CAT_STRIDES: f32 = 8.0;
/// The pavement line its paws stand on.
const CAT_GROUND: f32 = 630.0;
/// Where its body is on the first drawing.
const CAT_START_X: f32 = 880.0;
/// Part of a stride each paw spends on the ground.
const CAT_STANCE: f32 = 0.6;
/// The legs: where each joins the body (from the body anchor, which sits on
/// the ground under the middle of the body), its place in the stride (a
/// lateral walk: hind, fore, other hind, other fore) and whether it is on the
/// near side.
const CAT_LEGS: [(Pt, f32, bool); 4] = [
    ((66.0, -96.0), 0.0, true),
    ((-72.0, -94.0), 0.25, true),
    ((78.0, -100.0), 0.5, false),
    ((-62.0, -98.0), 0.75, false),
];

/// How far round the loop `drawing` is, 0 to 1.
fn cat_t(drawing: u32) -> f32 {
    drawing as f32 / DemoId::AlleyCat.drawings() as f32
}

/// The body's x: it walks right to left the width of the frame each loop, so
/// as it leaves on the left it comes in again on the right.
fn cat_x(drawing: u32) -> f32 {
    CAT_START_X - cat_t(drawing) * DEMO_WIDTH as f32
}

/// A paw against its leg's root: x offset, lift off the pavement, planted.
/// A planted paw moves back exactly as fast as the body moves forward, so it
/// stays put on the pavement.
fn cat_paw(drawing: u32, offset: f32) -> (f32, f32, bool) {
    let c = cat_t(drawing) * CAT_STRIDES + offset;
    let f = c - c.floor();
    let reach = CAT_STANCE * DEMO_WIDTH as f32 / CAT_STRIDES;
    if f < CAT_STANCE {
        (-0.5 * reach + f / CAT_STANCE * reach, 0.0, true)
    } else {
        let g = (f - CAT_STANCE) / (1.0 - CAT_STANCE);
        (0.5 * reach - g * reach, 24.0 * (PI * g).sin(), false)
    }
}

/// The middle joint of a two-bone leg from `root` to `end`, bent backward.
fn two_bone(root: Pt, end: Pt, upper: f32, lower: f32) -> Pt {
    let d = sub(end, root);
    let len = (d.0 * d.0 + d.1 * d.1)
        .sqrt()
        .clamp(1.0, upper + lower - 0.5);
    let cos_a =
        ((upper * upper + len * len - lower * lower) / (2.0 * upper * len)).clamp(-1.0, 1.0);
    add(root, scale(rot(unit(d), -cos_a.acos()), upper))
}

/// A closed tube round the curve `center`, `w0` half-width at its start
/// tapering to `w1` at its end.
fn tube(center: Seg, w0: f32, w1: f32) -> Vec<Seg> {
    const N: usize = 14;
    let at = |i: usize| {
        let t = i as f32 / N as f32;
        let p = cubic(center, t);
        let ahead = cubic(center, (t + 0.02).min(1.0));
        let behind = cubic(center, (t - 0.02).max(0.0));
        let n = perp(unit(sub(ahead, behind)));
        (p, n, w0 + (w1 - w0) * t)
    };
    let mut pts: Vec<Pt> = (0..=N)
        .map(|i| {
            let (p, n, w) = at(i);
            add(p, scale(n, w))
        })
        .collect();
    pts.extend((0..=N).rev().map(|i| {
        let (p, n, w) = at(i);
        add(p, scale(n, -w))
    }));
    polygon(&pts)
}

/// A smooth closed outline through every one of `points` (a Catmull-Rom
/// spline as cubic pieces).
fn smooth_closed(points: &[Pt]) -> Vec<Seg> {
    let n = points.len();
    (0..n)
        .map(|i| {
            let p0 = points[(i + n - 1) % n];
            let p1 = points[i];
            let p2 = points[(i + 1) % n];
            let p3 = points[(i + 2) % n];
            [
                p1,
                add(p1, scale(sub(p2, p0), 1.0 / 6.0)),
                sub(p2, scale(sub(p3, p1), 1.0 / 6.0)),
                p2,
            ]
        })
        .collect()
}

/// How far the shoulders and the hips ride up (negative) or settle, in
/// pixels. Each rises over its own pair of legs, out of step, so the back
/// rolls as the cat walks instead of sliding along stiff.
fn cat_back(drawing: u32) -> (f32, f32) {
    let s = TAU * CAT_STRIDES * cat_t(drawing);
    (-5.0 * (2.0 * s + 1.6).sin(), -5.0 * (2.0 * s).sin())
}

/// The middle joint of a two-bone leg, bent forward (a hind knee) or back
/// (a foreleg's elbow).
fn leg_joint(root: Pt, end: Pt, upper: f32, lower: f32, forward: bool) -> Pt {
    if !forward {
        return two_bone(root, end, upper, lower);
    }
    let d = sub(end, root);
    let len = (d.0 * d.0 + d.1 * d.1)
        .sqrt()
        .clamp(1.0, upper + lower - 0.5);
    let cos_a =
        ((upper * upper + len * len - lower * lower) / (2.0 * upper * len)).clamp(-1.0, 1.0);
    add(root, scale(rot(unit(d), cos_a.acos()), upper))
}

/// One cat with its body anchor at `x` on the pavement.
fn draw_cat_at(cel: &mut Cel, drawing: u32, x: f32) {
    let t = cat_t(drawing);
    let stride = TAU * CAT_STRIDES * t;
    let (sh, hp) = cat_back(drawing);
    let body = (x, CAT_GROUND);
    let at = |p: Pt| add(body, p);
    let swish = 22.0 * (TAU * 4.0 * t).sin();
    let nod = 4.0 * (2.0 * stride + 1.0).sin();

    // A soft dark pool under it on the wet stones.
    cel.blob(
        &outline_points(&ellipse_segs(at((0.0, 3.0)), 150.0, 13.0, 0.0)),
        C_GROUND,
    );

    // Far legs in shadow, then near legs with white socks; the body covers
    // their tops. A hind leg has a heavy thigh and a knee bent forward; a
    // foreleg hangs from the shoulder with the elbow back. The hips and
    // shoulders ride with the back.
    for near in [false, true] {
        for (root, offset, side) in CAT_LEGS {
            if side != near {
                continue;
            }
            let (dx, lift, _) = cat_paw(drawing, offset);
            let hind = root.0 > 0.0;
            let paw = (x + root.0 + dx, CAT_GROUND - lift);
            let (hip, upper, lower, widths) = if hind {
                (at((root.0, -94.0 + hp)), 50.0, 54.0, (25.0, 11.0, 8.0))
            } else {
                (at((root.0, -102.0 + sh)), 52.0, 56.0, (19.0, 10.5, 8.5))
            };
            let joint = leg_joint(hip, paw, upper, lower, hind);
            let (leg_paint, paw_paint) = if near {
                (C_LEG, C_LIGHT)
            } else {
                (C_SHADE, C_SHADE)
            };
            cel.shape(
                &limb(hip, joint, paw, widths.0, widths.1, widths.2),
                leg_paint,
                2.0,
            );
            cel.shape(
                &ellipse_segs(add(paw, (-5.0, -4.0)), 13.0, 7.5, 0.0),
                paw_paint,
                1.8,
            );
        }
    }

    // Tail: back from the rump, up, the tip curling forward, swaying slowly.
    let tail = [
        at((114.0, -118.0 + hp)),
        at((158.0, -110.0 + hp)),
        at((194.0 + 0.5 * swish, -164.0)),
        at((172.0 + swish, -230.0)),
    ];
    cel.shape(&tube(tail, 15.0, 9.0), C_FUR, 2.0);
    cel.shape(&ellipse_segs(tail[3], 9.5, 9.5, 0.0), C_FUR, 1.8);

    // One smooth outline: throat and neck under the head, deep chest, belly
    // tucked up to the haunch, round rump, the hips and the shoulder blades
    // riding up in turn with a dip between them.
    let back_mid = 0.5 * (sh + hp);
    let outline = [
        at((-142.0, -130.0 + nod)),
        at((-126.0, -102.0)),
        at((-104.0, -74.0)),
        at((-60.0, -66.0)),
        at((-6.0, -78.0)),
        at((46.0, -90.0)),
        at((94.0, -78.0)),
        at((122.0, -98.0 + hp)),
        at((126.0, -128.0 + hp)),
        at((88.0, -154.0 + hp)),
        at((20.0, -132.0 + back_mid)),
        at((-60.0, -164.0 + sh)),
        at((-110.0, -152.0 + nod)),
        at((-134.0, -152.0 + nod)),
    ];
    cel.shape(&smooth_closed(&outline), C_FUR, 2.2);
    // A pale bib on the chest, toned in without a line.
    cel.tint(
        &outline_points(&ellipse_segs(at((-118.0, -100.0)), 18.0, 24.0, 0.3)),
        C_FUR,
        C_LIGHT,
    );
    // Tabby stripes down the back and the haunch, rings on the tail.
    let back_y = |sx: f32| -> f32 {
        if sx < 14.0 {
            let f = ((sx + 60.0) / 74.0).clamp(0.0, 1.0);
            -164.0 + sh + f * (32.0 + back_mid - sh)
        } else {
            let f = ((sx - 14.0) / 74.0).clamp(0.0, 1.0);
            -132.0 + back_mid + f * (-22.0 + hp - back_mid)
        }
    };
    for (sx, len) in [
        (-56.0f32, 40.0f32),
        (-30.0, 40.0),
        (-4.0, 36.0),
        (24.0, 34.0),
        (54.0, 40.0),
        (80.0, 42.0),
        (102.0, 30.0),
    ] {
        let top = at((sx, back_y(sx) + 5.0));
        cel.curve(
            [
                top,
                add(top, (-4.0, 0.35 * len)),
                add(top, (2.0, 0.7 * len)),
                add(top, (8.0, len)),
            ],
            C_STRIPE,
            3.6,
            0.8,
        );
    }
    for f in [0.3f32, 0.55, 0.8] {
        let p = cubic(tail, f);
        let n = perp(unit(sub(cubic(tail, f + 0.02), cubic(tail, f - 0.02))));
        let w = 12.0 + (7.0 - 12.0) * f - 2.0;
        cel.line(
            add(p, scale(n, -w)),
            add(p, scale(n, w)),
            C_STRIPE,
            2.4,
            2.4,
        );
    }

    // Head, carried low and forward, nodding with the stride; ears, muzzle,
    // nose, eye, whiskers.
    let head = at((-160.0, -160.0 + nod));
    let h = |p: Pt| add(head, p);
    let flick = if drawing % 16 == 6 || drawing % 16 == 7 {
        -9.0
    } else {
        0.0
    };
    cel.shape(
        &polygon(&[h((-4.0, -28.0)), h((8.0, -66.0)), h((24.0, -24.0))]),
        C_SHADE,
        2.0,
    );
    cel.shape(&ellipse_segs(head, 42.0, 37.0, 0.0), C_FUR, 2.2);
    cel.shape(
        &polygon(&[
            h((-36.0, -20.0)),
            h((-32.0 + flick, -72.0)),
            h((-4.0, -32.0)),
        ]),
        C_FUR,
        2.0,
    );
    cel.shape(
        &polygon(&[
            h((-29.0, -28.0)),
            h((-28.0 + 0.8 * flick, -59.0)),
            h((-12.0, -33.0)),
        ]),
        C_NOSE,
        1.2,
    );
    for sx in [-10.0f32, 0.0, 10.0] {
        cel.line(h((sx, -35.0)), h((sx + 1.0, -21.0)), C_STRIPE, 2.4, 0.8);
    }
    cel.shape(
        &ellipse_segs(h((-31.0, 14.0)), 20.0, 15.0, 0.0),
        C_LIGHT,
        1.8,
    );
    cel.shape(&ellipse_segs(h((-49.0, 3.0)), 5.0, 4.0, 0.0), C_NOSE, 1.2);
    let eye = h((-15.0, -6.0));
    if drawing == 30 || drawing == 31 {
        cel.curve(
            [
                add(eye, (-10.0, 0.0)),
                add(eye, (-4.0, 4.0)),
                add(eye, (4.0, 4.0)),
                add(eye, (10.0, 0.0)),
            ],
            C_INK,
            1.4,
            1.4,
        );
    } else {
        cel.shape(&ellipse_segs(eye, 10.5, 8.5, -0.2), C_EYE, 1.6);
        cel.line(
            add(eye, (-1.0, -6.5)),
            add(eye, (-1.0, 6.5)),
            C_INK,
            1.8,
            1.8,
        );
    }
    for (dy, reach) in [(-2.0f32, -86.0f32), (8.0, -90.0), (18.0, -84.0)] {
        cel.line(h((-40.0, 11.0)), h((reach, dy)), C_INK, 1.0, 0.3);
    }
}

/// The tabby walking the length of the wet alley.
fn draw_cat(cel: &mut Cel, drawing: u32) {
    let width = DEMO_WIDTH as f32;
    for wrap in [-width, 0.0, width] {
        let x = cat_x(drawing) + wrap;
        // Nose to tail tip the cat spans about x - 180 to x + 190.
        if x > -200.0 && x < width + 200.0 {
            draw_cat_at(cel, drawing, x);
        }
    }
    // Pink neon from the left, cyan from the right, shadow under the body.
    // Only the body fur casts the rims; the legs (their own paint) stay dark.
    cel.shade(C_FUR, C_RIM, 6, 0);
    cel.shade(C_FUR, C_RIM_CYAN, -5, 0);
    cel.shade(C_FUR, C_SHADE, -4, -16);
    cel.shade(C_LEG, C_SHADE, -5, 0);
    cel.shade(C_LIGHT, C_FUR, -3, -6);
    cel.reflect(CAT_GROUND, C_REFLECT, C_GROUND);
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

    // Meadow Kite: the girl flying the kite, on her own level and column.
    if demo == DemoId::MeadowKite {
        girl_palette(&mut p);
        for drawing in 0..demo.drawings() {
            let mut cel = Cel::new();
            draw_girl(&mut cel, drawing);
            p.canvases
                .insert(format!("{GIRL_LEVEL}_{}", drawing + 1), cel.canvas);
        }
        match p.xsheet.find_column_mut("Col_B") {
            Some(col) => {
                col.name = GIRL_COLUMN.into();
                col.level_id = GIRL_LEVEL.into();
            }
            None => {
                p.xsheet.ensure_column(GIRL_COLUMN, GIRL_LEVEL);
            }
        }
        for frame in 1..=demo.frames() {
            let step = frame - 1;
            p.xsheet
                .set_exposure(GIRL_COLUMN, frame, step / 2 + 1, step % 2 == 1);
        }
        p.layers.push(SceneLayer {
            name: "Girl".into(),
            z_depth: GIRL_Z,
            opacity: 1.0,
            blend: BlendMode::Normal,
            visible: true,
            source: LayerSource::CelColumn {
                column: GIRL_COLUMN.into(),
            },
        });
    }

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

    /// Until 2026-12-03 every column read `paint_<n>`, so a second character
    /// column showed the first one's drawings. A column whose level has drawings
    /// of its own (`<level_id>_<n>`) now reads only those.
    #[test]
    fn a_column_with_its_own_level_shows_its_own_drawings() {
        let mut p = Project::new("two levels", 64, 36, 24.0);
        p.xsheet.ensure_column("Col_A", "level_a");
        p.xsheet.ensure_column("Col_B", "level_b");
        p.xsheet.set_exposure("Col_A", 1, 1, false);
        p.xsheet.set_exposure("Col_B", 1, 1, false);
        p.canvases.insert("paint_1".into(), TlvCanvas::new(64, 36));
        p.canvases
            .insert("level_b_1".into(), TlvCanvas::new(64, 36));
        assert_eq!(scene::cel_key_for_column(&p, "Col_A", 1), "paint_1");
        assert_eq!(scene::cel_key_for_column(&p, "Col_B", 1), "level_b_1");
        // An empty cell on an own-level column must not borrow another level.
        assert_eq!(scene::cel_key_for_column(&p, "Col_B", 2), "level_b_2");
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
            let columns: Vec<&str> = p
                .layers
                .iter()
                .filter_map(|l| match &l.source {
                    LayerSource::CelColumn { column } => Some(column.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(
                p.canvases.len(),
                columns.len() * demo.drawings() as usize,
                "{demo:?}"
            );
            for column in &columns {
                for drawing in 1..=demo.drawings() {
                    let key = scene::cel_key_for_column(&p, column, 2 * drawing - 1);
                    let canvas = p
                        .canvases
                        .get(&key)
                        .unwrap_or_else(|| panic!("{demo:?} {column} is missing {key}"));
                    let (ink, paint) = ink_and_paint(canvas);
                    assert!(ink > 1500, "{demo:?} {key}: {ink} ink px");
                    assert!(paint > 400, "{demo:?} {key}: {paint} paint px");
                    // A fill that escapes its outline floods the sheet.
                    assert!(
                        paint < canvas_px / 8,
                        "{demo:?} {key}: fill leaked ({paint} px)"
                    );
                }
            }
        }
    }

    /// Count painted pixels of the given styles.
    fn painted(canvas: &TlvCanvas, styles: &[u16]) -> usize {
        canvas
            .pixels()
            .iter()
            .filter(|px| styles.contains(&px.paint_style()))
            .count()
    }

    fn girl(drawing: u32) -> TlvCanvas {
        let mut cel = Cel::new();
        draw_girl(&mut cel, drawing);
        cel.canvas
    }

    /// Asked for on 2026-12-01: people in the demos. The kite now has someone
    /// flying it, on her own level and column in front of the kite.
    #[test]
    fn the_meadow_has_a_girl_on_her_own_level_in_front_of_the_kite() {
        let demo = DemoId::MeadowKite;
        let p = build(demo).unwrap();
        for drawing in 1..=demo.drawings() {
            let key = scene::cel_key_for_column(&p, GIRL_COLUMN, 2 * drawing - 1);
            assert_eq!(key, format!("{GIRL_LEVEL}_{drawing}"));
            assert!(p.canvases.contains_key(&key));
        }
        let depth = |column: &str| {
            p.layers
                .iter()
                .find(|l| matches!(&l.source, LayerSource::CelColumn { column: c } if c == column))
                .map(|l| l.z_depth)
                .unwrap_or_else(|| panic!("no layer for {column}"))
        };
        let (kite, girl) = (depth("Col_A"), depth(GIRL_COLUMN));
        assert!(girl < kite, "she must be in front of the kite");
        // Nearly the same depth, so a camera move cannot pull her hand off the line.
        assert!(kite - girl <= 30.0);
    }

    #[test]
    fn the_kite_line_ends_in_her_hand_on_every_drawing() {
        for drawing in 0..DemoId::MeadowKite.drawings() {
            let hand = kite_hand(drawing);
            let mut kite = Cel::new();
            draw_kite(&mut kite, drawing);
            let her = girl(drawing);
            let near = |canvas: &TlvCanvas, r: i32, hit: &dyn Fn(cel_tlv::PackedPixel) -> bool| {
                (-r..=r).any(|dy| {
                    (-r..=r).any(|dx| {
                        let x = hand.0.round() as i32 + dx;
                        let y = hand.1.round() as i32 + dy;
                        x >= 0
                            && y >= 0
                            && canvas
                                .get_pixel(x as u32, y as u32)
                                .map(hit)
                                .unwrap_or(false)
                    })
                })
            };
            assert!(
                near(&kite.canvas, 3, &|px| px.ink_style() == K_STRING),
                "drawing {drawing}: the line does not reach {hand:?}"
            );
            assert!(
                near(&her, 3, &|px| [G_SKIN, G_SKIN_SHADE]
                    .contains(&px.paint_style())),
                "drawing {drawing}: no hand at {hand:?}"
            );
        }
    }

    #[test]
    fn the_girl_has_skin_dress_hair_hat_and_sash_painted() {
        let her = girl(0);
        for (name, styles, min) in [
            ("skin", &[G_SKIN, G_SKIN_SHADE][..], 900),
            ("dress", &[G_DRESS, G_DRESS_SHADE][..], 6000),
            ("hair", &[G_HAIR, G_HAIR_SHADE][..], 2500),
            ("straw hat", &[G_STRAW, G_STRAW_SHADE][..], 700),
            ("red sash and ribbons", &[K_RED, K_RED_SHADE][..], 400),
        ] {
            let n = painted(&her, styles);
            assert!(n >= min, "{name}: {n} px (want {min})");
        }
    }

    #[test]
    fn her_raised_arm_points_at_the_kite() {
        for d in 0..DemoId::MeadowKite.drawings() {
            let rig = girl_rig(d);
            assert!(
                rig.hand.1 < rig.shoulder.1,
                "drawing {d}: the arm is not raised"
            );
            let arm = unit(sub(rig.hand, rig.shoulder));
            let line = unit(sub(kite_bridle(d), rig.shoulder));
            assert!(
                arm.0 * line.0 > 0.0,
                "drawing {d}: she reaches away from the kite"
            );
            // While the kite is above her shoulder the arm points straight at it.
            if line.1 < -0.3 {
                let cos = arm.0 * line.0 + arm.1 * line.1;
                assert!(cos > 0.9, "drawing {d}: arm is {cos} off the line");
            }
        }
    }

    /// Asked for on 2026-12-06: larger, and moving more in the scene. She walks
    /// back and forth under the kite with her legs stepping, and stands tall.
    #[test]
    fn she_is_large_and_walks_under_the_kite() {
        let n = DemoId::MeadowKite.drawings();
        let xs: Vec<f32> = (0..n).map(|d| girl_feet(d).0).collect();
        let lo = xs.iter().copied().fold(f32::MAX, f32::min);
        let hi = xs.iter().copied().fold(f32::MIN, f32::max);
        // Asked for on 2026-12-07: larger, and moving more in the scene.
        assert!(hi - lo >= 330.0, "she only walks {} px", hi - lo);
        let w = DEMO_WIDTH as usize;
        let top = girl(0)
            .pixels()
            .iter()
            .position(|px| [G_STRAW, G_STRAW_SHADE].contains(&px.paint_style()))
            .map(|i| i / w)
            .unwrap_or(DEMO_HEIGHT as usize);
        assert!(top < 260, "her hat starts at y {top}: she is too small");
        // Her legs step: the skin below the hem changes between drawings.
        let legs = |d: u32| -> Vec<usize> {
            girl(d)
                .pixels()
                .iter()
                .enumerate()
                .filter(|(i, px)| i / w > 650 && px.paint_style() == G_SKIN)
                .map(|(i, _)| i % w)
                .collect()
        };
        let (a, b) = (legs(1), legs(4));
        assert!(!a.is_empty() && !b.is_empty(), "no legs below the hem");
        let mean = |v: &[usize]| v.iter().sum::<usize>() as f32 / v.len() as f32;
        let (feet_a, feet_b) = (girl_feet(1).0, girl_feet(4).0);
        assert!(
            ((mean(&a) - feet_a) - (mean(&b) - feet_b)).abs() > 2.0
                || a.len().abs_diff(b.len()) > 200,
            "her legs do not move against her body"
        );
    }

    fn cat(drawing: u32) -> TlvCanvas {
        let mut cel = Cel::new();
        draw_cat(&mut cel, drawing);
        cel.canvas
    }

    /// Asked for on 2026-12-06: the white, unchanging cat was primitive and did
    /// not fit the night alley.
    #[test]
    fn the_cat_is_a_dark_tabby_lit_by_both_neon_colours() {
        let p = build(DemoId::AlleyCat).unwrap();
        let fur = p.palette.get_swatch(C_FUR).unwrap().color;
        let luma = 0.2126 * fur.r + 0.7152 * fur.g + 0.0722 * fur.b;
        assert!(luma < 0.45, "fur is too pale for the night alley: {luma}");
        let c = cat(0);
        let stripes = c
            .pixels()
            .iter()
            .filter(|px| px.ink_style() == C_STRIPE)
            .count();
        assert!(stripes > 300, "only {stripes} px of tabby stripes");
        for (name, style, min) in [
            ("pink rim", C_RIM, 300),
            ("cyan rim", C_RIM_CYAN, 300),
            ("shadow", C_SHADE, 3000),
            ("white socks and muzzle", C_LIGHT, 300),
            ("eye", C_EYE, 80),
        ] {
            let n = painted(&c, &[style]);
            assert!(n >= min, "{name}: {n} px (want {min})");
        }
    }

    /// Asked for on 2026-12-07: the tabby still read as a stiff sausage pasted
    /// on the alley. Its back rolls as it walks, the neon lights the body and
    /// not the legs, and it stands in the wet pavement: a shadow under it and
    /// a reflection below the ground line.
    #[test]
    fn the_cat_back_rolls_shoulders_and_hips_out_of_step() {
        let n = DemoId::AlleyCat.drawings();
        let (sh, hp): (Vec<f32>, Vec<f32>) = (0..n).map(cat_back).unzip();
        let range = |v: &[f32]| {
            v.iter().copied().fold(f32::MIN, f32::max) - v.iter().copied().fold(f32::MAX, f32::min)
        };
        assert!(
            range(&sh) >= 6.0 && range(&hp) >= 6.0,
            "the back barely moves"
        );
        let apart = (0..n as usize)
            .filter(|&d| (sh[d] - hp[d]).abs() > 2.0)
            .count();
        assert!(
            apart * 2 >= n as usize,
            "shoulders and hips rise together ({apart})"
        );
    }

    #[test]
    fn the_cat_stands_in_the_wet_pavement() {
        let w = DEMO_WIDTH as usize;
        let c = cat(5);
        let ground = CAT_GROUND as usize;
        let reflect: Vec<usize> = c
            .pixels()
            .iter()
            .enumerate()
            .filter(|(_, px)| px.paint_style() == C_REFLECT)
            .map(|(i, _)| i / w)
            .collect();
        assert!(reflect.len() > 3000, "reflection: {} px", reflect.len());
        assert!(
            reflect.iter().all(|&y| y > ground),
            "reflection above the ground line"
        );
        let shadow = painted(&c, &[C_GROUND]);
        assert!(shadow > 500, "contact shadow: {shadow} px");
        let p = build(DemoId::AlleyCat).unwrap();
        for style in [C_REFLECT, C_GROUND] {
            let a = p.palette.get_swatch(style).unwrap().color.a;
            assert!(
                a > 0.1 && a < 0.7,
                "swatch {style} should be see-through, alpha {a}"
            );
        }
    }

    #[test]
    fn neon_rims_light_the_body_not_the_legs() {
        let w = DEMO_WIDTH as usize;
        let c = cat(3);
        let rims: Vec<usize> = c
            .pixels()
            .iter()
            .enumerate()
            .filter(|(_, px)| [C_RIM, C_RIM_CYAN].contains(&px.paint_style()))
            .map(|(i, _)| i / w)
            .collect();
        let low = rims
            .iter()
            .filter(|&&y| y as f32 > CAT_GROUND - 60.0)
            .count();
        assert!(rims.len() > 600, "rims: {} px", rims.len());
        assert!(
            low * 20 < rims.len(),
            "{low} of {} rim px are on the legs",
            rims.len()
        );
    }

    #[test]
    fn the_cat_walks_the_width_of_the_alley_and_loops_without_a_jump() {
        let n = DemoId::AlleyCat.drawings();
        let step = cat_x(0) - cat_x(1);
        for d in 0..n {
            assert!((cat_x(d) - cat_x(d + 1) - step).abs() < 1e-3);
        }
        // After the last drawing it is one frame width further on: the copy
        // drawn a frame width to the right takes its place exactly.
        assert!((cat_x(0) - cat_x(n) - DEMO_WIDTH as f32).abs() < 1e-3);
        // Some of it is on screen on every drawing.
        for d in 0..n {
            let (ink, paint) = ink_and_paint(&cat(d));
            assert!(
                ink > 1500 && paint > 2000,
                "drawing {d}: {ink} ink, {paint} paint"
            );
        }
    }

    #[test]
    fn planted_paws_do_not_slide_on_the_pavement() {
        let n = DemoId::AlleyCat.drawings();
        for (root, offset, _) in CAT_LEGS {
            let mut planted_steps = 0;
            for d in 0..n {
                let (dx0, _, on0) = cat_paw(d, offset);
                let (dx1, _, on1) = cat_paw(d + 1, offset);
                let stance = |d: u32| (cat_t(d) * CAT_STRIDES + offset).floor();
                if on0 && on1 && stance(d) == stance(d + 1) {
                    planted_steps += 1;
                    let a = cat_x(d) + root.0 + dx0;
                    let b = cat_x(d + 1) + root.0 + dx1;
                    assert!(
                        (a - b).abs() < 0.01,
                        "paw slides {} px at drawing {d}",
                        b - a
                    );
                }
            }
            assert!(
                planted_steps >= 16,
                "paw barely touches down ({planted_steps})"
            );
        }
    }

    #[test]
    fn her_hair_moves_in_the_wind_not_only_with_her_body() {
        // Secondary motion: the hair's right edge relative to her shoulder.
        let offsets: Vec<f32> = (0..DemoId::MeadowKite.drawings())
            .map(|d| {
                let her = girl(d);
                let w = DEMO_WIDTH as usize;
                let right = her
                    .pixels()
                    .iter()
                    .enumerate()
                    .filter(|(_, px)| [G_HAIR, G_HAIR_SHADE].contains(&px.paint_style()))
                    .map(|(i, _)| (i % w) as f32)
                    .fold(f32::MIN, f32::max);
                right - girl_rig(d).shoulder.0
            })
            .collect();
        let lo = offsets.iter().copied().fold(f32::MAX, f32::min);
        let hi = offsets.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            hi - lo >= 8.0,
            "hair moves only {} px against her body",
            hi - lo
        );
    }

    #[test]
    fn she_stays_inside_the_frame() {
        let (w, h) = (DEMO_WIDTH as usize, DEMO_HEIGHT as usize);
        for drawing in 0..DemoId::MeadowKite.drawings() {
            let her = girl(drawing);
            let marked: Vec<(usize, usize)> = her
                .pixels()
                .iter()
                .enumerate()
                .filter(|(_, px)| px.paint_style() > 0 || px.ink_style() > 0)
                .map(|(i, _)| (i % w, i / w))
                .collect();
            assert!(!marked.is_empty());
            let min_x = marked.iter().map(|p| p.0).min().unwrap_or(0);
            let max_x = marked.iter().map(|p| p.0).max().unwrap_or(w);
            let min_y = marked.iter().map(|p| p.1).min().unwrap_or(0);
            // Her feet may stand in the grass below the frame; nothing else leaves it.
            assert!(
                min_x >= 20 && max_x + 20 <= w,
                "drawing {drawing}: x {min_x}..{max_x}"
            );
            assert!(
                min_y >= 20 && min_y < h / 2 + 100,
                "drawing {drawing}: top at {min_y}"
            );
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
    fn kite_loops_in_two_seconds_cat_in_four_hud_in_one() {
        // One second made the kite's climb and drop frantic; the cat needs four
        // to walk the width of the frame.
        assert_eq!(DemoId::MeadowKite.drawings(), 24);
        assert_eq!(DemoId::MeadowKite.frames(), 48);
        assert_eq!(DemoId::AlleyCat.frames(), 96);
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
