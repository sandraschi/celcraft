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
