//! Naming gate (Storytold craft-contrib RFC-0029).
//!
//! User-facing names, presets, file names and documentation use generic
//! descriptive terms, never the name of a studio, director or franchise.
//! This test fails if one of those names comes back.
//!
//! Allowed exceptions:
//! - a line carrying the marker `legacy-alias`: old spellings that must keep
//!   loading (saved projects, scripts);
//! - history that is not rewritten: changelogs, dated handovers, the tiered
//!   plan, and the two documents that describe the scrub itself.

use std::path::Path;
use std::process::Command;

/// Lower-case fragments that must not appear.
fn banned() -> Vec<String> {
    // Assembled from pieces so this file passes its own check.
    [
        ("ghi", "bli"),
        ("shin", "kai"),
        ("miya", "zaki"),
        ("lc", "ars"),
        ("star", "fleet"),
        ("star ", "trek"),
    ]
    .iter()
    .map(|(a, b)| format!("{a}{b}"))
    .collect()
}

fn is_history(path: &str) -> bool {
    path == "CHANGELOG.md"
        || path == "CHANGELOG_LATEST.md"
        || path.starts_with("HANDOVER")
        || path == "docs/TIERED_PLAN.md"
        || path == "docs/feature-names.md"
        || path == "docs/STORYTOLD_BETA_TODO.md"
}

fn is_text(path: &str) -> bool {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "rs" | "md"
            | "toml"
            | "json"
            | "ps1"
            | "psd1"
            | "bat"
            | "sh"
            | "nsi"
            | "yml"
            | "yaml"
            | "txt"
            | "wgsl"
            | "svg"
            | "py"
            | "rc"
            | "manifest"
            | "tnz"
    ) || !path.contains('.')
}

#[test]
fn no_studio_director_or_franchise_names_outside_legacy_aliases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let listed = Command::new("git")
        .current_dir(&root)
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .output();
    let Ok(listed) = listed else {
        eprintln!("naming gate skipped: git is not available");
        return;
    };
    if !listed.status.success() {
        eprintln!("naming gate skipped: not a git checkout");
        return;
    }
    let banned = banned();
    let mut hits = Vec::new();
    let mut scanned = 0usize;
    for path in String::from_utf8_lossy(&listed.stdout).lines() {
        let lower_path = path.to_ascii_lowercase();
        if is_history(path) {
            continue;
        }
        for word in &banned {
            if lower_path.contains(word.as_str()) {
                hits.push(format!("{path}: file name contains \"{word}\""));
            }
        }
        if !is_text(path) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(path)) else {
            continue;
        };
        scanned += 1;
        for (number, line) in text.lines().enumerate() {
            if line.contains("legacy-alias") {
                continue;
            }
            let lower = line.to_ascii_lowercase();
            for word in &banned {
                if lower.contains(word.as_str()) {
                    hits.push(format!("{path}:{}: \"{word}\"", number + 1));
                }
            }
        }
    }
    assert!(scanned > 50, "naming gate scanned only {scanned} files");
    assert!(
        hits.is_empty(),
        "third-party names found (see docs/feature-names.md):\n  {}",
        hits.join("\n  ")
    );
}
