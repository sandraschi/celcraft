//! OpenToonz .tnz scene tree importer and exporter.
//!
//! Parses OpenToonz ASCII/tag-based scene files and reconstructs
//! `Project` ASTs, level columns, and X-sheet cell exposure holds.
#![forbid(unsafe_code)]

use crate::project::Project;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzLevel {
    pub id: u32,
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzColumn {
    pub level_id: u32,
    /// Vector of (start_frame, hold_duration)
    pub exposures: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzScene {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub levels: Vec<TnzLevel>,
    pub columns: Vec<TnzColumn>,
}

/// Parses an OpenToonz .tnz scene document into a `TnzScene`.
pub fn parse_tnz(contents: &str) -> Result<TnzScene, String> {
    let mut name = "Imported Toonz Scene".to_string();
    let mut width = 1920;
    let mut height = 1080;
    let mut fps = 24.0;
    let mut levels = Vec::new();
    let mut columns = Vec::new();

    let mut in_camera = false;
    let mut in_level = false;
    let mut in_column = false;

    let mut curr_level_id = 0;
    let mut curr_level_name = String::new();
    let mut curr_level_path = String::new();

    let mut curr_col_level_id = 0;
    let mut curr_col_exposures = Vec::new();

    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("<camera>") {
            in_camera = true;
        } else if trimmed.starts_with("</camera>") {
            in_camera = false;
        } else if in_camera {
            if trimmed.starts_with("<cameraName>") {
                if let Some(val) = extract_tag_value(trimmed, "cameraName") {
                    name = val.trim_matches('"').to_string();
                }
            } else if trimmed.starts_with("<cameraRes>") {
                if let Some(val) = extract_tag_value(trimmed, "cameraRes") {
                    let parts: Vec<&str> = val.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let (Ok(w), Ok(h)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                            width = w;
                            height = h;
                        }
                    }
                }
            } else if trimmed.starts_with("<frameRate>") {
                if let Some(val) = extract_tag_value(trimmed, "frameRate") {
                    if let Ok(f) = val.parse::<f32>() {
                        fps = f;
                    }
                }
            }
        } else if trimmed.starts_with("<level ") {
            in_level = true;
            curr_level_id = extract_attr_u32(trimmed, "id").unwrap_or(0);
            curr_level_name.clear();
            curr_level_path.clear();
        } else if trimmed.starts_with("</level>") {
            in_level = false;
            levels.push(TnzLevel {
                id: curr_level_id,
                name: if curr_level_name.is_empty() {
                    format!("Level_{}", curr_level_id)
                } else {
                    curr_level_name.clone()
                },
                path: curr_level_path.clone(),
            });
        } else if in_level {
            if trimmed.starts_with("<levelName>") {
                if let Some(val) = extract_tag_value(trimmed, "levelName") {
                    curr_level_name = val.trim_matches('"').to_string();
                }
            } else if trimmed.starts_with("<levelPath>") {
                if let Some(val) = extract_tag_value(trimmed, "levelPath") {
                    curr_level_path = val.trim_matches('"').to_string();
                }
            }
        } else if trimmed.starts_with("<column ") {
            in_column = true;
            curr_col_level_id = 0;
            curr_col_exposures.clear();
        } else if trimmed.starts_with("</column>") {
            in_column = false;
            columns.push(TnzColumn {
                level_id: curr_col_level_id,
                exposures: curr_col_exposures.clone(),
            });
        } else if in_column {
            if trimmed.starts_with("<levelId>") {
                if let Some(val) = extract_tag_value(trimmed, "levelId") {
                    if let Ok(id) = val.parse::<u32>() {
                        curr_col_level_id = id;
                    }
                }
            } else if trimmed.starts_with("<cell ") {
                let frame = extract_attr_u32(trimmed, "frame").unwrap_or(1);
                let count = extract_attr_u32(trimmed, "count").unwrap_or(1);
                curr_col_exposures.push((frame, count));
            }
        }
    }

    Ok(TnzScene {
        name,
        width,
        height,
        fps,
        levels,
        columns,
    })
}

/// Converts a parsed `TnzScene` into a CelCraft `Project` AST.
pub fn import_tnz_to_project(scene: &TnzScene) -> Project {
    let mut proj = Project::new(&scene.name, scene.width, scene.height, scene.fps);
    proj.xsheet = crate::xsheet::XSheet::empty(24);

    // Build level mapping
    let level_map: std::collections::HashMap<u32, String> = scene
        .levels
        .iter()
        .map(|l| (l.id, l.name.clone()))
        .collect();

    // Reconstruct columns and cells
    for (col_idx, col) in scene.columns.iter().enumerate() {
        let level_name = level_map
            .get(&col.level_id)
            .cloned()
            .unwrap_or_else(|| format!("Col_{}", col_idx + 1));

        let actual_col_idx = proj
            .xsheet
            .ensure_column(&level_name, &format!("level_{}", col.level_id));

        for &(start_frame, count) in &col.exposures {
            for hold_step in 0..count {
                let frame_num = start_frame.saturating_add(hold_step);
                let is_hold = hold_step > 0;
                proj.xsheet
                    .set_cell_at(frame_num, actual_col_idx, start_frame, is_hold);
            }
        }
    }

    proj
}

/// Serializes a CelCraft `Project` AST into OpenToonz `.tnz` scene format.
pub fn export_project_to_tnz(project: &Project) -> String {
    let mut out = String::new();
    out.push_str("<generator> \"CelCraft 1.0 / OpenToonz Compatible\" </generator>\n");
    out.push_str("<version> 71 0 </version>\n");
    out.push_str("<camera>\n");
    out.push_str(&format!(
        "  <cameraName> \"{}\" </cameraName>\n",
        project.name
    ));
    out.push_str(&format!(
        "  <cameraRes> {} {} </cameraRes>\n",
        project.width, project.height
    ));
    out.push_str(&format!("  <frameRate> {:.2} </frameRate>\n", project.fps));
    out.push_str("</camera>\n");

    out.push_str("<levels>\n");
    let col_count = project.xsheet.column_count();
    for col_idx in 0..col_count {
        let level_name = project
            .xsheet
            .columns
            .get(col_idx)
            .map(|c| c.name.as_str())
            .unwrap_or("Level");
        out.push_str(&format!("  <level id=\"{}\">\n", col_idx + 1));
        out.push_str(&format!(
            "    <levelName> \"{}\" </levelName>\n",
            level_name
        ));
        out.push_str(&format!(
            "    <levelPath> \"levels/{}.tlv\" </levelPath>\n",
            level_name
        ));
        out.push_str("  </level>\n");
    }
    out.push_str("</levels>\n");

    out.push_str("<columns>\n");
    for col_idx in 0..col_count {
        out.push_str("  <column type=\"level\">\n");
        out.push_str(&format!("    <levelId> {} </levelId>\n", col_idx + 1));
        out.push_str("    <cells>\n");

        let total_frames = project.xsheet.total_frames;
        let mut f = 1;
        while f <= total_frames {
            if let Some(cell) = project.xsheet.get_cell(f, col_idx) {
                let initial_drawing = cell.level_frame;
                let mut hold_len = 1;
                while f + hold_len <= total_frames {
                    if let Some(next_cell) = project.xsheet.get_cell(f + hold_len, col_idx) {
                        if next_cell.is_hold && next_cell.level_frame == initial_drawing {
                            hold_len += 1;
                            continue;
                        }
                    }
                    break;
                }
                out.push_str(&format!(
                    "      <cell frame=\"{}\" count=\"{}\"/>\n",
                    f, hold_len
                ));
                f += hold_len;
                continue;
            }
            f += 1;
        }

        out.push_str("    </cells>\n");
        out.push_str("  </column>\n");
    }
    out.push_str("</columns>\n");

    out
}

fn extract_tag_value<'a>(line: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    if let (Some(start), Some(end)) = (line.find(&open), line.find(&close)) {
        let val_start = start + open.len();
        if val_start <= end {
            return Some(line[val_start..end].trim());
        }
    }
    None
}

fn extract_attr_u32(line: &str, attr: &str) -> Option<u32> {
    let pattern = format!("{}=\"", attr);
    if let Some(pos) = line.find(&pattern) {
        let val_start = pos + pattern.len();
        if let Some(end) = line[val_start..].find('"') {
            return line[val_start..val_start + end].parse::<u32>().ok();
        }
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_tnz_parse_and_project_roundtrip() {
        let sample_tnz = r#"
<generator> "OpenToonz 1.6" </generator>
<version> 71 0 </version>
<camera>
  <cameraName> "Pastoral Shot 04" </cameraName>
  <cameraRes> 1920 1080 </cameraRes>
  <frameRate> 24.0 </frameRate>
</camera>
<levels>
  <level id="1">
    <levelName> "Totoro_Ink" </levelName>
    <levelPath> "levels/totoro.tlv" </levelPath>
  </level>
</levels>
<columns>
  <column type="level">
    <levelId> 1 </levelId>
    <cells>
      <cell frame="1" count="3"/>
      <cell frame="4" count="2"/>
    </cells>
  </column>
</columns>
"#;

        let scene = parse_tnz(sample_tnz).unwrap();
        assert_eq!(scene.name, "Pastoral Shot 04");
        assert_eq!(scene.width, 1920);
        assert_eq!(scene.height, 1080);
        assert_eq!(scene.levels.len(), 1);
        assert_eq!(scene.levels[0].name, "Totoro_Ink");
        assert_eq!(scene.columns.len(), 1);
        assert_eq!(scene.columns[0].exposures.len(), 2);

        let proj = import_tnz_to_project(&scene);
        assert_eq!(proj.name, "Pastoral Shot 04");
        // Frame 1 is keyframe (is_hold == false)
        let cell_1 = proj.xsheet.get_cell(1, 0).unwrap();
        assert!(!cell_1.is_hold);
        assert_eq!(cell_1.level_frame, 1);

        // Frame 2 and 3 are holds
        let cell_2 = proj.xsheet.get_cell(2, 0).unwrap();
        assert!(cell_2.is_hold);
        assert_eq!(cell_2.level_frame, 1);

        let exported = export_project_to_tnz(&proj);
        assert!(exported.contains("<cameraName> \"Pastoral Shot 04\" </cameraName>"));
        assert!(exported.contains("<cell frame=\"1\" count=\"3\"/>"));
    }
}
