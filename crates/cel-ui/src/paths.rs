//! Where the workstation keeps its own state and where its exports go.
//!
//! Until 2.4.0 everything went to `demo-output/` relative to the working
//! directory, which for an installed build is the install folder. State now
//! lives in the per-user data folder and exports in the user's documents:
//!
//! | | Windows | macOS | Linux |
//! |---|---|---|---|
//! | state | `%LOCALAPPDATA%\CelCraft` | `~/Library/Application Support/CelCraft` | `$XDG_DATA_HOME/CelCraft` |
//! | exports | `Documents\CelCraft` | `~/Documents/CelCraft` | `~/Documents/CelCraft` |
//!
//! `CELCRAFT_HOME` overrides both (state in it, exports in `exports/` under it).
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

const APP_DIR: &str = "CelCraft";
/// The old location, still read so nobody loses a depot or a recent list.
const LEGACY_DIR: &str = "demo-output";

fn home_override() -> Option<PathBuf> {
    // Tests must never write into the real user profile.
    if cfg!(test) {
        return Some(
            std::env::temp_dir().join(format!("celcraft-test-home-{}", std::process::id())),
        );
    }
    std::env::var_os("CELCRAFT_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Folder for workstation state (depot, kanban board, recent projects).
pub fn data_dir() -> PathBuf {
    if let Some(home) = home_override() {
        return home;
    }
    dirs::data_local_dir()
        .map(|d| d.join(APP_DIR))
        .unwrap_or_else(|| PathBuf::from(LEGACY_DIR))
}

/// Folder exports and new projects default to.
pub fn export_dir() -> PathBuf {
    if let Some(home) = home_override() {
        return home.join("exports");
    }
    dirs::document_dir()
        .map(|d| d.join(APP_DIR))
        .unwrap_or_else(|| data_dir().join("exports"))
}

fn text(path: PathBuf) -> String {
    path.display().to_string()
}

/// A path under the export folder, without touching the disk. For defaults.
pub fn default_path(relative: &str) -> String {
    text(export_dir().join(relative))
}

/// A path under the export folder whose parent folder exists afterwards.
/// Call this right before handing the path to the engine to write.
pub fn export_path(relative: &str) -> String {
    let path = export_dir().join(relative);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    text(path)
}

/// A folder under the export folder, created if needed.
pub fn export_folder(relative: &str) -> String {
    let path = export_dir().join(relative);
    let _ = std::fs::create_dir_all(&path);
    text(path)
}

/// Make sure the folder a file is about to be written into exists.
pub fn ensure_parent(path: &str) {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
}

/// Read a state file, falling back to the pre-2.4.1 `demo-output/` copy.
pub fn read_state(name: &str) -> Option<String> {
    std::fs::read_to_string(data_dir().join(name))
        .or_else(|_| std::fs::read_to_string(Path::new(LEGACY_DIR).join(name)))
        .ok()
}

/// Write a state file into the per-user data folder. Returns false on failure.
pub fn write_state(name: &str, contents: &str) -> bool {
    let dir = data_dir();
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    std::fs::write(dir.join(name), contents).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips_through_the_per_user_folder_not_the_working_directory() {
        let name = "paths-test-state.txt";
        assert!(write_state(name, "hello"));
        assert_eq!(read_state(name).as_deref(), Some("hello"));
        assert!(data_dir().join(name).is_file());
        assert!(
            !Path::new(LEGACY_DIR).join(name).exists(),
            "state must not be written next to the working directory"
        );
        let _ = std::fs::remove_file(data_dir().join(name));
    }

    #[test]
    fn export_paths_are_absolute_and_their_folder_exists() {
        let lazy = default_path("render");
        assert!(Path::new(&lazy).is_absolute(), "{lazy}");
        let path = export_path("exr/frame_001.exr");
        assert!(Path::new(&path).is_absolute(), "{path}");
        assert!(Path::new(&path).parent().is_some_and(Path::is_dir));
        assert!(!path.contains("demo-output"));
    }

    /// Found 2026-12-01: Commands, Render Animation still wrote to
    /// `demo-output/ui-render` in the working directory after v2.5.0 moved
    /// everything else. No workstation source may name that folder for output.
    #[test]
    fn no_workstation_action_writes_into_the_working_directory() {
        let needle = ["\"demo", "-output/"].concat();
        for (name, src) in [
            ("app.rs", include_str!("app.rs")),
            ("side_panel.rs", include_str!("app/side_panel.rs")),
            ("timeline.rs", include_str!("app/timeline.rs")),
            ("kanban.rs", include_str!("kanban.rs")),
            ("depot.rs", include_str!("depot.rs")),
            ("sections.rs", include_str!("sections.rs")),
            ("chat_dock.rs", include_str!("chat_dock.rs")),
        ] {
            let hits: Vec<usize> = src
                .lines()
                .enumerate()
                .filter(|(_, l)| l.contains(&needle))
                .map(|(i, _)| i + 1)
                .collect();
            assert!(
                hits.is_empty(),
                "{name}: working-directory output at lines {hits:?}"
            );
        }
    }

    #[test]
    fn missing_state_reads_as_none() {
        assert_eq!(read_state("no-such-state-file.json"), None);
    }
}
