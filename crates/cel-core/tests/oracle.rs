//! Black-box reference oracle verification tests (Plan 00).
//!
//! These tests stay `#[ignore]` by default so CI machines without Tahoma2D or
//! local sample scenes stay green. Run locally with:
//! `cargo test -p cel-core --test oracle -- --ignored`
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

fn oracle_dir() -> PathBuf {
    std::env::var_os("CELCRAFT_ORACLE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("..")
                .join("demo-output")
                .join("oracle")
        })
}

#[test]
#[ignore = "requires prepared local reference frames under CELCRAFT_ORACLE_DIR (default demo-output/oracle)"]
#[allow(clippy::panic)]
fn reference_frames_exist_for_every_sample_scene() {
    let base = oracle_dir();
    let samples = base.join("samples");
    assert!(
        samples.is_dir(),
        "sample scenes directory missing: {}",
        samples.display()
    );

    let mut scene_stems = Vec::new();
    let entries = std::fs::read_dir(&samples)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", samples.display()));
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|e| e.eq_ignore_ascii_case("tnz"))
        {
            if let Some(stem) = p.file_stem().and_then(std::ffi::OsStr::to_str) {
                scene_stems.push(stem.to_string());
            }
        }
    }
    assert!(
        scene_stems.len() >= 3,
        "expected at least 3 sample scenes in {}, found {:?}",
        samples.display(),
        scene_stems
    );

    for stem in &scene_stems {
        let ref_dir = base.join("ref").join(stem);
        let manifest_path = ref_dir.join("manifest.json");
        assert!(
            manifest_path.is_file(),
            "missing reference manifest for `{stem}`: {} (run `cargo xtask oracle <scene.tnz>`)",
            manifest_path.display()
        );
        let text = std::fs::read_to_string(&manifest_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", manifest_path.display()));
        let json: serde_json::Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("invalid JSON in {}: {e}", manifest_path.display()));
        let count = json["frame_count"].as_u64().unwrap_or(0);
        assert!(
            count > 0,
            "manifest for `{stem}` reports 0 frames: {}",
            manifest_path.display()
        );
        let frames = json["frames"].as_array().cloned().unwrap_or_default();
        assert_eq!(frames.len() as u64, count);
        for f in &frames {
            let name = f.as_str().unwrap_or("");
            let frame_path = ref_dir.join(name);
            assert!(
                frame_path.is_file(),
                "missing referenced PNG frame: {}",
                frame_path.display()
            );
        }
    }
}

#[test]
#[ignore = "requires local opentoonz_sample files under CELCRAFT_ORACLE_DIR (default demo-output/oracle)"]
#[allow(clippy::panic)]
fn real_sample_tnz_and_tpl_parse_cleanly() {
    let samples = oracle_dir().join("samples");
    let tnz_path = samples.join("dwanko_run.tnz");
    let tnz_text = std::fs::read_to_string(&tnz_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", tnz_path.display()));
    let scene = cel_core::parse_tnz(&tnz_text)
        .unwrap_or_else(|e| panic!("parse_tnz failed on dwanko_run.tnz: {e}"));
    assert_eq!(scene.width, 1920);
    assert_eq!(scene.height, 1080);
    assert!((scene.fps - 24.0).abs() < 1e-4);
    assert_eq!(scene.levels.len(), 10, "dwanko_run.tnz defines 10 levels");
    assert!(
        !scene.columns.is_empty(),
        "dwanko_run.tnz should parse levelColumns"
    );
    assert!(
        scene.opaque_fxnodes.is_some(),
        "dwanko_run.tnz <fxnodes> should be preserved"
    );
    let a_painted = scene
        .levels
        .iter()
        .find(|l| l.name == "A_painted")
        .unwrap_or_else(|| panic!("missing A_painted level"));
    let resolved = cel_core::resolve_tnz_path(&a_painted.path, &samples);
    assert!(
        resolved.is_file(),
        "resolved level path should exist: {}",
        resolved.display()
    );

    let tpl_path = samples.join("dwanko").join("A_painted.tpl");
    let tpl_text = std::fs::read_to_string(&tpl_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", tpl_path.display()));
    let pal = cel_core::read_tpl(&tpl_text)
        .unwrap_or_else(|e| panic!("read_tpl failed on A_painted.tpl: {e}"));
    assert!(
        pal.len() >= 15,
        "A_painted.tpl should import >= 15 swatches, got {}",
        pal.len()
    );
    assert_eq!(
        pal.get_swatch(1).map(|s| s.name.as_str()),
        Some("solid_line")
    );
}

#[test]
#[ignore = "requires local opentoonz_sample .tlv files under CELCRAFT_ORACLE_DIR (default demo-output/oracle)"]
#[allow(clippy::panic)]
fn every_sample_tlv_decodes_all_frames_cleanly() {
    let dwanko = oracle_dir().join("samples").join("dwanko");
    let cases = [
        (dwanko.join("A_painted.tlv"), 1237u32, 807u32, 6usize),
        (dwanko.join("A_erased.tlv"), 1237, 807, 6),
        (dwanko.join("A_colormodel.tlv"), 1237, 807, 6),
        (dwanko.join("tga").join("A_converted.tlv"), 1738, 1100, 6),
    ];

    for (path, exp_w, exp_h, exp_frames) in cases {
        let bytes = std::fs::read(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let level = cel_tlv::read_level(&bytes)
            .unwrap_or_else(|e| panic!("read_level failed on {}: {e}", path.display()));
        assert_eq!(level.width, exp_w, "width mismatch on {}", path.display());
        assert_eq!(level.height, exp_h, "height mismatch on {}", path.display());
        assert_eq!(
            level.frames.len(),
            exp_frames,
            "frame count mismatch on {}",
            path.display()
        );
    }

    // Verify upright orientation on A_painted.tlv frame 1:
    // eyes/cheek/nose (paint 7,8,9) must sit ABOVE clothes (paint 11,12) in top-down Y.
    let bytes = std::fs::read(dwanko.join("A_painted.tlv"))
        .unwrap_or_else(|e| panic!("failed to read A_painted.tlv: {e}"));
    let level = cel_tlv::read_level(&bytes)
        .unwrap_or_else(|e| panic!("read_level failed on A_painted.tlv: {e}"));
    let f1 = &level.frames[0].canvas;
    let mut eye_y_sum: u64 = 0;
    let mut eye_n: u64 = 0;
    let mut clothes_y_sum: u64 = 0;
    let mut clothes_n: u64 = 0;
    for y in 0..f1.height() {
        for x in 0..f1.width() {
            if let Ok(px) = f1.get_pixel(x, y) {
                match px.paint_style() {
                    7..=9 => {
                        eye_y_sum += u64::from(y);
                        eye_n += 1;
                    }
                    11 | 12 => {
                        clothes_y_sum += u64::from(y);
                        clothes_n += 1;
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(eye_n > 500, "expected painted face pixels, got {eye_n}");
    assert!(
        clothes_n > 10_000,
        "expected painted clothes pixels, got {clothes_n}"
    );
    let eye_avg = eye_y_sum as f64 / eye_n as f64;
    let clothes_avg = clothes_y_sum as f64 / clothes_n as f64;
    assert!(
        eye_avg < clothes_avg,
        "frame 1 should be upright (top-down): eye_avg={eye_avg:.1} must be < clothes_avg={clothes_avg:.1}"
    );
}

#[test]
#[ignore = "requires local opentoonz_sample files under CELCRAFT_ORACLE_DIR (default demo-output/oracle)"]
#[allow(clippy::panic)]
fn open_scene_loads_real_dwanko_run_and_renders_frames() {
    let tnz = oracle_dir().join("samples").join("dwanko_run.tnz");
    let (proj, report) = cel_core::open_scene(&tnz)
        .unwrap_or_else(|e| panic!("open_scene failed on {}: {e}", tnz.display()));

    assert_eq!(report.width, 1920);
    assert_eq!(report.height, 1080);
    assert!((report.fps - 24.0).abs() < 1e-4);
    assert_eq!(report.tlv_levels_loaded, 1, "expected A_painted.tlv loaded");
    assert_eq!(
        report.tlv_drawings_loaded, 6,
        "expected 6 drawings from A_painted.tlv"
    );
    assert_eq!(
        report.palettes_loaded, 1,
        "expected sibling A_painted.tpl loaded"
    );
    assert_eq!(
        report.plate_layers_loaded, 7,
        "expected 7 BG/*.tif plate layers"
    );
    assert!(
        report
            .warnings
            .iter()
            .filter(|w| w.contains(".pli"))
            .count()
            >= 2,
        "expected 2 .pli vector level warnings, got {:?}",
        report.warnings
    );

    let rgba = cel_core::scene::compose_delivery_rgba(&proj, 1, 640, 360);
    assert_eq!(rgba.len(), 640 * 360 * 4);
    let non_black = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[0] > 0 || p[1] > 0 || p[2] > 0)
        .count();
    assert!(
        non_black > 50_000,
        "expected rendered dwanko_run frame 1 to contain visible pixels, got {non_black}"
    );
}

#[test]
#[ignore = "requires Tahoma2D tcomposer.exe installed locally"]
#[allow(clippy::panic)]
fn the_reference_opens_a_level_written_by_celcraft() {
    let tahoma_dir = std::env::var_os("TAHOMA2D_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files (x86)\Tahoma2D"));
    let tcomposer = tahoma_dir.join("tcomposer.exe");
    assert!(
        tcomposer.is_file(),
        "tcomposer.exe not found at {}",
        tcomposer.display()
    );

    let work_dir = oracle_dir().join("roundtrip");
    let _ = std::fs::remove_dir_all(&work_dir);
    std::fs::create_dir_all(&work_dir)
        .unwrap_or_else(|e| panic!("failed to create {}: {e}", work_dir.display()));

    // Build a 2-frame 64x48 painted cel level with a solid red box on frame 1
    // and a solid blue box on frame 2.
    let mut c1 = cel_tlv::TlvCanvas::new(64, 48);
    let mut c2 = cel_tlv::TlvCanvas::new(64, 48);
    for y in 12..36 {
        for x in 16..48 {
            let _ = c1.set_pixel(x, y, cel_tlv::PackedPixel::new(0, 1, 0));
            let _ = c2.set_pixel(x, y, cel_tlv::PackedPixel::new(0, 2, 0));
        }
    }
    let level = cel_tlv::ToonzLevel {
        width: 64,
        height: 48,
        dpi_x: 72.0,
        dpi_y: 72.0,
        frames: vec![
            cel_tlv::ToonzFrame {
                id: cel_tlv::ToonzFrameId {
                    number: 1,
                    letter: None,
                },
                dpi_x: 72.0,
                dpi_y: 72.0,
                canvas: c1,
            },
            cel_tlv::ToonzFrame {
                id: cel_tlv::ToonzFrameId {
                    number: 2,
                    letter: None,
                },
                dpi_x: 72.0,
                dpi_y: 72.0,
                canvas: c2,
            },
        ],
    };
    let tlv_bytes =
        cel_tlv::write_level(&level).unwrap_or_else(|e| panic!("write_level failed: {e}"));
    let tlv_path = work_dir.join("CelTest.tlv");
    std::fs::write(&tlv_path, &tlv_bytes)
        .unwrap_or_else(|e| panic!("failed to write {}: {e}", tlv_path.display()));

    let mut pal = cel_core::Palette::new("CelTestPal");
    let _ = pal.set_swatch(1, "Red", cel_tlv::ColorRgba::new(1.0, 0.0, 0.0, 1.0), None);
    let _ = pal.set_swatch(2, "Blue", cel_tlv::ColorRgba::new(0.0, 0.0, 1.0, 1.0), None);
    let tpl_path = work_dir.join("CelTest.tpl");
    std::fs::write(&tpl_path, cel_core::write_tpl(&pal))
        .unwrap_or_else(|e| panic!("failed to write {}: {e}", tpl_path.display()));

    let tnz_path = work_dir.join("celcraft_roundtrip.tnz");
    let tnz_xml = cel_core::export_tnz_toonz_v71(64, 48, 24.0, 72.0, "CelTest", "CelTest.tlv", 2);
    std::fs::write(&tnz_path, &tnz_xml)
        .unwrap_or_else(|e| panic!("failed to write {}: {e}", tnz_path.display()));

    let out_png = work_dir.join("out.png");
    let mut cmd = std::process::Command::new(&tcomposer);
    cmd.current_dir(&work_dir)
        .arg(&tnz_path)
        .arg("-o")
        .arg(&out_png);
    let stuff = tahoma_dir.join("tahomastuff");
    if stuff.is_dir() {
        cmd.arg("-TAHOMA2DROOT").arg(&stuff);
    }
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("failed to run tcomposer: {e}"));
    assert!(
        out.status.success(),
        "tcomposer failed ({}): stdout={} stderr={}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let f1 = work_dir.join("out.0001.png");
    let f2 = work_dir.join("out.0002.png");
    assert!(f1.is_file(), "missing rendered {}", f1.display());
    assert!(f2.is_file(), "missing rendered {}", f2.display());

    let img1 = image::open(&f1)
        .unwrap_or_else(|e| panic!("open {} failed: {e}", f1.display()))
        .to_rgba8();
    let img2 = image::open(&f2)
        .unwrap_or_else(|e| panic!("open {} failed: {e}", f2.display()))
        .to_rgba8();
    assert_eq!(img1.dimensions(), (64, 48));
    assert_eq!(img2.dimensions(), (64, 48));

    // Center pixel (32, 24): frame 1 must be pure red, frame 2 must be pure blue!
    let p1 = img1.get_pixel(32, 24).0;
    let p2 = img2.get_pixel(32, 24).0;
    assert!(
        p1[0] > 240 && p1[1] < 15 && p1[2] < 15 && p1[3] > 240,
        "tcomposer frame 1 center pixel should be red, got {p1:?}"
    );
    assert!(
        p2[0] < 15 && p2[1] < 15 && p2[2] > 240 && p2[3] > 240,
        "tcomposer frame 2 center pixel should be blue, got {p2:?}"
    );
}
