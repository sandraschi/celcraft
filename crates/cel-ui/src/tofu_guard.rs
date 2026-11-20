//! Tofu glyph guard ensuring user-facing UI labels, presets, and errors do not contain missing characters or unprintable control sequences.
#![forbid(unsafe_code)]

/// Check a string for potential tofu characters (replacement character, unprintable control characters, etc.)
pub fn check_string_for_tofu(s: &str) -> Result<(), String> {
    for (idx, ch) in s.char_indices() {
        if ch == '\u{FFFD}' {
            return Err(format!(
                "Unicode replacement character (U+FFFD) found at byte index {idx} in {s:?}"
            ));
        }
        if ch.is_control() && ch != '\n' && ch != '\r' && ch != '\t' {
            return Err(format!(
                "Unprintable ASCII control character (U+{:04X}) found at byte index {idx} in {s:?}",
                ch as u32
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tofu_guard_on_ui_strings() {
        let labels = [
            "CelCraft v1.1.0",
            "100% Safe Rust • 0 Sockets • Zero Tofu",
            "Ghibli Pastoral Meadow",
            "Neo-Tokyo Alley",
            "OVA Mecha Cockpit",
            "Pen",
            "Bucket",
            "Tape",
            "Picker",
            "Eraser",
            "Directional Autogap",
            "2.5D Rim Lighting (Normal Maps)",
            "LPC Lip-Sync Tracks",
            "Enable Onion Skinning",
            "Export OpenEXR 16F",
            "Pipe ProRes 4444",
            "Palette Studio (Milestone 4.2)",
            "Stage Viewport (Evaluator DAG)",
            "X-Sheet (Spreadsheet Workstation)",
            "Hotkeys: [↑/↓] Frame • [K] Keyframe • [H] Hold • [+] Extend • [-] Reduce • [Del] Clear",
            "▶ 001",
            "[A1 Key]",
            "[B1 Key]",
            "[  || Hold  ]",
            "Shape: A",
            "Shape: Closed",
            // Storytold Craft Menu Bar Standard
            "File",
            "Edit",
            "View",
            "Insert",
            "Modify",
            "Commands",
            "Window",
            "Help",
            "Command Palette... (Ctrl+Shift+P)",
            "Keyboard Shortcuts... (Ctrl+/)",
            "Welcome Screen...",
            "Getting Started...",
            "Usage (GUI, CLI & MCP)...",
            "Tips & Tricks...",
            "Common Pitfalls & Safety...",
            "Planned Extensions...",
            "Bundled Skills...",
            "Project Files & Docs...",
            "Licenses & Notices...",
            "About CelCraft",
            "Chat (Ctrl+J)",
        ];

        for label in &labels {
            assert!(
                check_string_for_tofu(label).is_ok(),
                "tofu found in label: {label}"
            );
        }
    }

    #[test]
    fn test_tofu_guard_detects_malformed_chars() {
        assert!(check_string_for_tofu("bad \u{FFFD} glyph").is_err());
        assert!(check_string_for_tofu("bad \x07 bell").is_err());
    }
}
