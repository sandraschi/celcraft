//! Clean-room black-box oracle harness (`cargo xtask oracle`, `cargo xtask oracle-level`).
//!
//! Runs the installed Tahoma2D headless binaries (`tcomposer.exe`, `tconverter.exe`)
//! as a black box on local sample scenes under `demo-output/oracle/samples/` and
//! compares rendered PNG frames against CelCraft outputs.
//!
//! Missing reference binaries are reported clearly and are NEVER fatal so CI machines
//! without Tahoma2D stay green.
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::Command;

/// Default Tahoma2D install directory on Windows.
const DEFAULT_TAHOMA_DIR: &str = r"C:\Program Files (x86)\Tahoma2D";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffThreshold {
    /// Zero per-channel tolerance (file-format / ink-and-paint index parity).
    Exact,
    /// Small filtering tolerance (4 / 255 per channel) for compositing parity.
    Visual,
}

impl DiffThreshold {
    pub fn max_channel_delta(self) -> u8 {
        match self {
            Self::Exact => 0,
            Self::Visual => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageDiff {
    pub width: u32,
    pub height: u32,
    pub mean_abs_diff: f64,
    pub changed_pixels: u64,
    pub total_pixels: u64,
    pub changed_pct: f64,
}

#[derive(Clone, Debug)]
pub struct OracleTools {
    pub root_dir: PathBuf,
    pub tcomposer: Option<PathBuf>,
    pub tconverter: Option<PathBuf>,
    pub tcleanup: Option<PathBuf>,
    pub stuff_dir: Option<PathBuf>,
}

impl OracleTools {
    pub fn discover_in(dir: &Path) -> Self {
        let pick = |name: &str| {
            let p = dir.join(name);
            p.is_file().then_some(p)
        };
        let stuff = dir.join("tahomastuff");
        Self {
            root_dir: dir.to_path_buf(),
            tcomposer: pick("tcomposer.exe").or_else(|| pick("tcomposer")),
            tconverter: pick("tconverter.exe").or_else(|| pick("tconverter")),
            tcleanup: pick("tcleanup.exe").or_else(|| pick("tcleanup")),
            stuff_dir: stuff.is_dir().then_some(stuff),
        }
    }

    pub fn discover() -> Self {
        let dir = std::env::var_os("TAHOMA2D_DIR")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_TAHOMA_DIR));
        Self::discover_in(&dir)
    }
}

/// Compare two RGBA8 buffers of identical `(width, height)`.
/// Returns summary metrics and a visualization RGBA8 diff image.
pub fn compare_rgba(
    a: &[u8],
    b: &[u8],
    width: u32,
    height: u32,
    threshold: DiffThreshold,
) -> Result<(ImageDiff, Vec<u8>), String> {
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "image dimensions overflow".to_string())?;
    if a.len() != expected || b.len() != expected {
        return Err(format!(
            "buffer length mismatch: expected {expected}, got {} and {}",
            a.len(),
            b.len()
        ));
    }

    let max_delta = threshold.max_channel_delta();
    let total_pixels = u64::from(width) * u64::from(height);
    let mut sum_abs: u64 = 0;
    let mut changed_pixels: u64 = 0;
    let mut diff_rgba = vec![0u8; expected];

    for (idx, (pa, pb)) in a
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0.iter())
        .enumerate()
    {
        let dr = pa[0].abs_diff(pb[0]);
        let dg = pa[1].abs_diff(pb[1]);
        let db = pa[2].abs_diff(pb[2]);
        let da = pa[3].abs_diff(pb[3]);
        sum_abs = sum_abs
            .saturating_add(u64::from(dr))
            .saturating_add(u64::from(dg))
            .saturating_add(u64::from(db))
            .saturating_add(u64::from(da));

        let peak = dr.max(dg).max(db).max(da);
        let base = idx * 4;
        if peak > max_delta {
            changed_pixels = changed_pixels.saturating_add(1);
            diff_rgba[base] = peak.saturating_mul(4).max(160);
            diff_rgba[base + 1] = dg.saturating_mul(2);
            diff_rgba[base + 2] = db.saturating_mul(2);
            diff_rgba[base + 3] = 255;
        } else {
            let luma = ((u16::from(pa[0]) + u16::from(pa[1]) + u16::from(pa[2])) / 9) as u8;
            diff_rgba[base] = luma;
            diff_rgba[base + 1] = luma;
            diff_rgba[base + 2] = luma;
            diff_rgba[base + 3] = 255;
        }
    }

    let denom = (total_pixels.saturating_mul(4)).max(1) as f64;
    let mean_abs_diff = sum_abs as f64 / denom;
    let changed_pct = if total_pixels == 0 {
        0.0
    } else {
        (changed_pixels as f64 * 100.0) / total_pixels as f64
    };

    Ok((
        ImageDiff {
            width,
            height,
            mean_abs_diff,
            changed_pixels,
            total_pixels,
            changed_pct,
        },
        diff_rgba,
    ))
}

/// Decode two PNG files, compare them, and optionally write a visual diff PNG.
pub fn compare_pngs(
    path_a: &Path,
    path_b: &Path,
    threshold: DiffThreshold,
    diff_out: Option<&Path>,
) -> Result<ImageDiff, String> {
    let img_a = image::open(path_a)
        .map_err(|e| format!("failed to open {}: {e}", path_a.display()))?
        .to_rgba8();
    let img_b = image::open(path_b)
        .map_err(|e| format!("failed to open {}: {e}", path_b.display()))?
        .to_rgba8();

    if img_a.dimensions() != img_b.dimensions() {
        return Err(format!(
            "dimension mismatch: {} is {:?}, {} is {:?}",
            path_a.display(),
            img_a.dimensions(),
            path_b.display(),
            img_b.dimensions()
        ));
    }
    let (w, h) = img_a.dimensions();
    let (metrics, diff_buf) = compare_rgba(img_a.as_raw(), img_b.as_raw(), w, h, threshold)?;

    if let Some(out) = diff_out {
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        let img = image::RgbaImage::from_raw(w, h, diff_buf)
            .ok_or_else(|| "failed to construct diff image".to_string())?;
        img.save(out)
            .map_err(|e| format!("failed to save diff {}: {e}", out.display()))?;
    }
    Ok(metrics)
}

fn oracle_root(repo_root: &Path) -> PathBuf {
    std::env::var_os("CELCRAFT_ORACLE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join("demo-output").join("oracle"))
}

fn find_files_with_ext(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    items.sort();
    for path in items {
        if path.is_dir() {
            find_files_with_ext(&path, ext, out);
        } else if path
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|e| e.eq_ignore_ascii_case(ext))
        {
            out.push(path);
        }
    }
}

fn list_oracle_status(repo_root: &Path, tools: &OracleTools) -> Result<(), String> {
    let base = oracle_root(repo_root);
    println!("Oracle root: {}", base.display());
    println!("Reference install dir: {}", tools.root_dir.display());
    let fmt_opt = |p: &Option<PathBuf>| {
        p.as_ref()
            .map(|x| x.display().to_string())
            .unwrap_or_else(|| "not installed".to_string())
    };
    println!("  tcomposer:  {}", fmt_opt(&tools.tcomposer));
    println!("  tconverter: {}", fmt_opt(&tools.tconverter));
    println!("  tcleanup:   {}", fmt_opt(&tools.tcleanup));
    println!("  stuff dir:  {}", fmt_opt(&tools.stuff_dir));

    let samples_dir = base.join("samples");
    let mut scenes = Vec::new();
    find_files_with_ext(&samples_dir, "tnz", &mut scenes);
    println!("Sample scenes (.tnz): {}", scenes.len());
    for s in &scenes {
        let stem = s
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("scene");
        let manifest = base.join("ref").join(stem).join("manifest.json");
        let ref_note = if manifest.is_file() {
            "ref manifest ready"
        } else {
            "no ref manifest yet"
        };
        println!("  - {} ({ref_note})", s.display());
    }
    Ok(())
}

/// Run `tcomposer` on a `.tnz` scene into `demo-output/oracle/ref/<stem>/` and write `manifest.json`.
/// If `tcomposer` is missing, prints a clear message and returns `Ok(())`.
pub fn render_reference_scene(
    repo_root: &Path,
    tools: &OracleTools,
    scene: &Path,
) -> Result<Option<PathBuf>, String> {
    let Some(tcomposer) = &tools.tcomposer else {
        println!(
            "oracle: reference tool `tcomposer` not found under {} (non-fatal; skipping reference render)",
            tools.root_dir.display()
        );
        return Ok(None);
    };
    let scene = if scene.is_absolute() {
        scene.to_path_buf()
    } else {
        repo_root.join(scene)
    };
    if !scene.is_file() {
        return Err(format!("scene file not found: {}", scene.display()));
    }
    let stem = scene
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("scene");
    let out_dir = oracle_root(repo_root).join("ref").join(stem);
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
    let dst = out_dir.join("frame.png");

    let mut cmd = Command::new(tcomposer);
    cmd.arg(&scene).arg("-o").arg(&dst);
    let mut cmd_line = vec![
        tcomposer.display().to_string(),
        scene.display().to_string(),
        "-o".into(),
        dst.display().to_string(),
    ];
    if let Some(stuff) = &tools.stuff_dir {
        cmd.arg("-TAHOMA2DROOT").arg(stuff);
        cmd_line.push("-TAHOMA2DROOT".into());
        cmd_line.push(stuff.display().to_string());
    }

    let out = cmd
        .output()
        .map_err(|e| format!("failed to run tcomposer: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "tcomposer failed ({}):\n{}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let mut frames = Vec::new();
    find_files_with_ext(&out_dir, "png", &mut frames);
    let (width, height) = frames
        .first()
        .and_then(|p| image::image_dimensions(p).ok())
        .unwrap_or((0, 0));

    let frame_names: Vec<String> = frames
        .iter()
        .filter_map(|p| p.file_name().and_then(std::ffi::OsStr::to_str))
        .map(str::to_string)
        .collect();

    let manifest_path = out_dir.join("manifest.json");
    let manifest = serde_json::json!({
        "scene": scene.display().to_string(),
        "scene_name": stem,
        "frame_count": frame_names.len(),
        "width": width,
        "height": height,
        "command": cmd_line,
        "frames": frame_names,
    });
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("manifest serialize failed: {e}"))?;
    std::fs::write(&manifest_path, format!("{text}\n"))
        .map_err(|e| format!("failed to write {}: {e}", manifest_path.display()))?;

    println!(
        "oracle: rendered {} frames ({}x{}) -> {}",
        frames.len(),
        width,
        height,
        manifest_path.display()
    );
    Ok(Some(manifest_path))
}

pub fn cmd_oracle(repo_root: &Path, args: &[&str]) -> Result<(), String> {
    let tools = OracleTools::discover();
    match args {
        [] | ["--list"] => list_oracle_status(repo_root, &tools),
        ["--diff", a, b, rest @ ..] => {
            let mut threshold = DiffThreshold::Visual;
            let mut diff_out: Option<PathBuf> = None;
            let mut i = 0;
            while i < rest.len() {
                match rest[i] {
                    "--exact" => threshold = DiffThreshold::Exact,
                    "--visual" => threshold = DiffThreshold::Visual,
                    "--out" if i + 1 < rest.len() => {
                        diff_out = Some(PathBuf::from(rest[i + 1]));
                        i += 1;
                    }
                    other => return Err(format!("unknown oracle --diff option: {other}")),
                }
                i += 1;
            }
            let metrics = compare_pngs(Path::new(a), Path::new(b), threshold, diff_out.as_deref())?;
            println!(
                "diff ({:?}): {}x{}, mean_abs_diff={:.4}, changed={}/{} ({:.3}%)",
                threshold,
                metrics.width,
                metrics.height,
                metrics.mean_abs_diff,
                metrics.changed_pixels,
                metrics.total_pixels,
                metrics.changed_pct
            );
            Ok(())
        }
        [scene_arg] => {
            let _ = render_reference_scene(repo_root, &tools, Path::new(scene_arg))?;
            Ok(())
        }
        _ => Err(
            "usage: cargo xtask oracle [--list | <scene.tnz> | --diff <a.png> <b.png> [--exact|--visual] [--out <diff.png>]]"
                .to_string(),
        ),
    }
}

pub fn cmd_oracle_level(repo_root: &Path, args: &[&str]) -> Result<(), String> {
    let [level_arg] = args else {
        return Err("usage: cargo xtask oracle-level <level.tlv>".to_string());
    };
    let tools = OracleTools::discover();
    let Some(tconverter) = &tools.tconverter else {
        println!(
            "oracle-level: reference tool `tconverter` not found under {} (non-fatal; skipping)",
            tools.root_dir.display()
        );
        return Ok(());
    };
    let level = Path::new(level_arg);
    let level = if level.is_absolute() {
        level.to_path_buf()
    } else {
        repo_root.join(level)
    };
    if !level.is_file() {
        return Err(format!("level file not found: {}", level.display()));
    }
    let stem = level
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .unwrap_or("level");
    let out_dir = oracle_root(repo_root)
        .join("ref")
        .join(format!("level_{stem}"));
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("failed to create {}: {e}", out_dir.display()))?;
    let dst = out_dir.join("frame..png");

    let out = Command::new(tconverter)
        .arg(&level)
        .arg(&dst)
        .output()
        .map_err(|e| format!("failed to run tconverter: {e}"))?;
    let mut frames = Vec::new();
    find_files_with_ext(&out_dir, "png", &mut frames);
    println!(
        "oracle-level: tconverter exited {} -> {} PNGs in {}",
        out.status,
        frames.len(),
        out_dir.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_difference_is_zero_for_identical_images() {
        let img = vec![
            120u8, 80, 200, 255, 10, 20, 30, 255, 0, 0, 0, 0, 255, 255, 255, 255,
        ];
        let (diff, _vis) = compare_rgba(&img, &img, 2, 2, DiffThreshold::Exact)
            .unwrap_or_else(|e| unreachable!("valid dimensions: {e}"));
        assert_eq!(diff.changed_pixels, 0);
        assert_eq!(diff.total_pixels, 4);
        assert!((diff.mean_abs_diff - 0.0).abs() < 1e-9);
        assert!((diff.changed_pct - 0.0).abs() < 1e-9);
    }

    #[test]
    fn image_difference_counts_changed_pixels() {
        let a = vec![
            100u8, 100, 100, 255, 100, 100, 100, 255, 100, 100, 100, 255, 100, 100, 100, 255,
        ];
        let mut b = a.clone();
        // Change pixel 0 by 2 (within Visual tolerance 4, outside Exact tolerance 0)
        b[0] = 102;
        // Change pixel 3 by 20 (outside both tolerances)
        b[12] = 120;

        let (exact, _) = compare_rgba(&a, &b, 2, 2, DiffThreshold::Exact)
            .unwrap_or_else(|e| unreachable!("valid dimensions: {e}"));
        assert_eq!(exact.changed_pixels, 2);
        assert!((exact.changed_pct - 50.0).abs() < 1e-6);

        let (visual, _) = compare_rgba(&a, &b, 2, 2, DiffThreshold::Visual)
            .unwrap_or_else(|e| unreachable!("valid dimensions: {e}"));
        assert_eq!(visual.changed_pixels, 1);
        assert!((visual.changed_pct - 25.0).abs() < 1e-6);
    }

    #[test]
    fn missing_reference_tool_is_reported_not_fatal() {
        let missing_dir = std::env::temp_dir().join("celcraft-nonexistent-tahoma-dir");
        let tools = OracleTools::discover_in(&missing_dir);
        assert!(tools.tcomposer.is_none());
        let res = render_reference_scene(&missing_dir, &tools, Path::new("does_not_matter.tnz"));
        assert_eq!(res, Ok(None));
    }
}
