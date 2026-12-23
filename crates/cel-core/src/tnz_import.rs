//! OpenToonz .tnz scene tree importer and exporter.
//!
//! Parses OpenToonz ASCII/tag-based scene files and reconstructs
//! `Project` ASTs, level columns, and X-sheet cell exposure holds.
#![forbid(unsafe_code)]

use crate::project::Project;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzLevel {
    pub id: u32,
    pub name: String,
    pub path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzColumn {
    pub level_id: u32,
    /// Vector of (start_frame_1based, hold_duration)
    pub exposures: Vec<(u32, u32)>,
    /// 1-based drawing number inside `level_id` for each entry in `exposures`.
    #[serde(default)]
    pub level_frames: Vec<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TnzScene {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub levels: Vec<TnzLevel>,
    pub columns: Vec<TnzColumn>,
    /// Raw `<fxnodes>...</fxnodes>` subtree preserved verbatim for round-trip safety.
    #[serde(default)]
    pub opaque_fxnodes: Option<String>,
    /// Unknown top-level XML blocks preserved verbatim for round-trip safety.
    #[serde(default)]
    pub unknown_blocks: Vec<String>,
}

/// Resolve an OpenToonz/Tahoma2D project-relative level path (`$scenefolder\\...`,
/// `+drawings\\...`, `+inputs\\...`, `+extras\\...`, or plain relative path)
/// against `scene_dir`.
pub fn resolve_tnz_path(raw_path: &str, scene_dir: &Path) -> PathBuf {
    let cleaned = raw_path
        .trim()
        .trim_matches('"')
        .replace("\\\\", "/")
        .replace('\\', "/");

    if let Some(rest) = cleaned.strip_prefix("$scenefolder/") {
        return scene_dir.join(rest);
    }
    for (prefix, folder) in [
        ("+drawings/", "drawings"),
        ("+inputs/", "inputs"),
        ("+extras/", "extras"),
        ("+outputs/", "outputs"),
    ] {
        if let Some(rest) = cleaned.strip_prefix(prefix) {
            let root = scene_dir
                .file_name()
                .and_then(std::ffi::OsStr::to_str)
                .filter(|n| n.eq_ignore_ascii_case("scenes"))
                .and_then(|_| scene_dir.parent())
                .unwrap_or(scene_dir);
            return root.join(folder).join(rest);
        }
    }

    let p = Path::new(&cleaned);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        scene_dir.join(p)
    }
}

/// Parses an OpenToonz/Tahoma2D `.tnz` scene document (both legacy single-line
/// CelCraft fixtures and real multi-line v71.0 XML) into a `TnzScene`.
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
    let mut in_level_column = false;
    let mut in_cells = false;
    let mut pending_tag: Option<&'static str> = None;
    let mut got_main_fps = false;

    let mut curr_level_id = 0;
    let mut curr_level_name = String::new();
    let mut curr_level_path = String::new();

    let mut curr_col_level_id = 0;
    let mut curr_col_exposures: Vec<(u32, u32)> = Vec::new();
    let mut curr_col_level_frames: Vec<u32> = Vec::new();
    let mut cell_buf = String::new();

    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Handle pending multi-line value tags (e.g. `<cameraRes>\n  1920 1080\n</cameraRes>`)
        if let Some(tag) = pending_tag {
            let close = format!("</{tag}>");
            if trimmed.starts_with(&close) {
                if tag == "cell" {
                    parse_real_cell_entry(
                        &cell_buf,
                        &mut curr_col_level_id,
                        &mut curr_col_exposures,
                        &mut curr_col_level_frames,
                    );
                    cell_buf.clear();
                }
                if trimmed.contains("</camera>") {
                    in_camera = false;
                }
                pending_tag = None;
                continue;
            }
            match tag {
                "cameraRes" => {
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let (Ok(w), Ok(h)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                            width = w;
                            height = h;
                        }
                    }
                }
                "fps" => {
                    if !got_main_fps {
                        if let Ok(f) = trimmed.parse::<f32>() {
                            fps = f;
                            got_main_fps = true;
                        }
                    }
                }
                "path" => {
                    if in_level {
                        curr_level_path = trimmed.trim_matches('"').to_string();
                    }
                }
                "cell" => {
                    if !cell_buf.is_empty() {
                        cell_buf.push(' ');
                    }
                    cell_buf.push_str(trimmed);
                }
                _ => {}
            }
            continue;
        }

        if trimmed.contains("<camera>") {
            in_camera = true;
            if trimmed.contains("<cameraRes>") {
                if let Some(val) = extract_tag_value(trimmed, "cameraRes") {
                    let parts: Vec<&str> = val.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let (Ok(w), Ok(h)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                            width = w;
                            height = h;
                        }
                    }
                } else {
                    pending_tag = Some("cameraRes");
                }
            }
            if trimmed.contains("</camera>") {
                in_camera = false;
            }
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
                } else {
                    pending_tag = Some("cameraRes");
                }
            } else if trimmed.starts_with("<frameRate>") {
                if let Some(val) = extract_tag_value(trimmed, "frameRate") {
                    if let Ok(f) = val.parse::<f32>() {
                        fps = f;
                        got_main_fps = true;
                    }
                }
            }
        } else if trimmed.contains("<fps>") {
            if let Some(val) = extract_tag_value(trimmed, "fps") {
                if !got_main_fps {
                    if let Ok(f) = val.parse::<f32>() {
                        fps = f;
                        got_main_fps = true;
                    }
                }
            } else {
                pending_tag = Some("fps");
            }
        } else if trimmed.starts_with("<level ") && !trimmed.contains("/>") {
            in_level = true;
            curr_level_id = extract_attr_u32(trimmed, "id").unwrap_or(0);
            curr_level_name.clear();
            curr_level_path.clear();
        } else if trimmed.starts_with("</level>") && in_level {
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
            } else if trimmed.starts_with("<path>") {
                if let Some(val) = extract_tag_value(trimmed, "path") {
                    curr_level_path = val.trim_matches('"').to_string();
                } else {
                    pending_tag = Some("path");
                }
            } else if !trimmed.starts_with('<') && curr_level_name.is_empty() {
                curr_level_name = trimmed.trim_matches('"').to_string();
            }
        } else if trimmed.starts_with("<column ") {
            in_column = true;
            curr_col_level_id = 0;
            curr_col_exposures.clear();
            curr_col_level_frames.clear();
        } else if trimmed.starts_with("</column>") && in_column {
            in_column = false;
            columns.push(TnzColumn {
                level_id: curr_col_level_id,
                exposures: curr_col_exposures.clone(),
                level_frames: curr_col_level_frames.clone(),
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
                curr_col_level_frames.push(frame);
            }
        } else if trimmed.starts_with("<levelColumn ") {
            in_level_column = true;
            in_cells = false;
            curr_col_level_id = 0;
            curr_col_exposures.clear();
            curr_col_level_frames.clear();
        } else if trimmed.starts_with("</levelColumn>") && in_level_column {
            in_level_column = false;
            in_cells = false;
            columns.push(TnzColumn {
                level_id: curr_col_level_id,
                exposures: curr_col_exposures.clone(),
                level_frames: curr_col_level_frames.clone(),
            });
        } else if in_level_column {
            if trimmed.starts_with("<cells>") {
                in_cells = true;
            } else if trimmed.starts_with("</cells>") {
                in_cells = false;
            } else if in_cells && trimmed.starts_with("<cell>") {
                if let Some(val) = extract_tag_value(trimmed, "cell") {
                    parse_real_cell_entry(
                        val,
                        &mut curr_col_level_id,
                        &mut curr_col_exposures,
                        &mut curr_col_level_frames,
                    );
                } else {
                    cell_buf.clear();
                    pending_tag = Some("cell");
                }
            }
        }
    }

    let opaque_fxnodes = extract_raw_block(contents, "<fxnodes>", "</fxnodes>");
    let unknown_blocks = collect_unknown_blocks(contents);

    Ok(TnzScene {
        name,
        width,
        height,
        fps,
        levels,
        columns,
        opaque_fxnodes,
        unknown_blocks,
    })
}

/// Parse a real `.tnz` `<cell>` body:
/// `<start_row_0based> <count> <level id='L'/>(<frame_id>|"-") <increment>`
///
/// When `increment == 0`, this is a single hold exposure `(start_row + 1, count)`.
/// When `increment > 0`, it expands into `count` consecutive 1-frame exposures
/// starting at `start_row + 1`.
fn parse_real_cell_entry(
    body: &str,
    col_level_id: &mut u32,
    exposures: &mut Vec<(u32, u32)>,
    level_frames: &mut Vec<u32>,
) {
    let Some(lvl_pos) = body.find("<level ") else {
        return;
    };
    let prefix = body[..lvl_pos].trim();
    let prefix_parts: Vec<&str> = prefix.split_whitespace().collect();
    if prefix_parts.len() < 2 {
        return;
    }
    let Ok(start_row_0) = prefix_parts[0].parse::<u32>() else {
        return;
    };
    let Ok(count) = prefix_parts[1].parse::<u32>() else {
        return;
    };

    let after_lvl = &body[lvl_pos..];
    let Some(tag_end) = after_lvl.find("/>") else {
        return;
    };
    let lvl_tag = &after_lvl[..tag_end + 2];
    if let Some(lid) = extract_attr_u32(lvl_tag, "id") {
        *col_level_id = lid;
    }

    let suffix = after_lvl[tag_end + 2..].trim();
    let suffix_parts: Vec<&str> = suffix.split_whitespace().collect();
    let first_drawing = suffix_parts
        .first()
        .and_then(|tok| {
            let digits: String = tok.chars().take_while(char::is_ascii_digit).collect();
            digits.parse::<u32>().ok()
        })
        .unwrap_or(1)
        .max(1);
    let increment = suffix_parts
        .get(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);

    let start_frame_1 = start_row_0.saturating_add(1);
    if increment == 0 {
        exposures.push((start_frame_1, count.max(1)));
        level_frames.push(first_drawing);
    } else {
        for step in 0..count {
            exposures.push((start_frame_1.saturating_add(step), 1));
            level_frames.push(first_drawing.saturating_add(step.saturating_mul(increment)));
        }
    }
}

fn extract_raw_block(contents: &str, open: &str, close: &str) -> Option<String> {
    let start = contents.find(open)?;
    let end = contents[start..].find(close)? + start + close.len();
    Some(contents[start..end].to_string())
}

/// Capture any unknown top-level custom XML blocks (e.g. `<customExt>...</customExt>`)
/// so round-tripping through `export_tnz_v2` preserves them verbatim.
fn collect_unknown_blocks(contents: &str) -> Vec<String> {
    const KNOWN: &[&str] = &[
        "tnz",
        "generator",
        "version",
        "properties",
        "camera",
        "levels",
        "levelSet",
        "columns",
        "xsheet",
        "fxnodes",
        "history",
        "notes",
    ];
    let mut blocks = Vec::new();
    let mut i = 0;
    let bytes = contents.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'<' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_alphabetic() {
            let rest = &contents[i + 1..];
            let name_len = rest
                .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
                .unwrap_or(rest.len());
            let tag_name = &rest[..name_len];
            let close_tag = format!("</{tag_name}>");
            if let Some(rel_end) = contents[i..].find(&close_tag) {
                let end = i + rel_end + close_tag.len();
                if !KNOWN.contains(&tag_name) {
                    blocks.push(contents[i..end].to_string());
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    blocks
}

/// Export a `TnzScene` (preserving `opaque_fxnodes` and `unknown_blocks` verbatim).
pub fn export_tnz_v2(scene: &TnzScene) -> String {
    let proj = import_tnz_to_project(scene);
    let mut out = export_project_to_tnz(&proj);
    if let Some(fx) = &scene.opaque_fxnodes {
        out.push_str(fx);
        out.push('\n');
    }
    for blk in &scene.unknown_blocks {
        out.push_str(blk);
        out.push('\n');
    }
    out
}

/// Write a standard v71.0 `.tnz` scene document referencing a single painted `.tlv`
/// level (`$scenefolder\\<level_rel_path>`) so the reference `tcomposer` opens and
/// renders it directly.
pub fn export_tnz_toonz_v71(
    width: u32,
    height: u32,
    fps: f32,
    dpi: f64,
    level_name: &str,
    level_rel_path: &str,
    frame_count: u32,
) -> String {
    let cam_w_in = f64::from(width) / dpi.max(1.0);
    let cam_h_in = f64::from(height) / dpi.max(1.0);
    let rel_escaped = level_rel_path.replace('/', "\\\\");
    let fc = frame_count.max(1);
    format!(
        r#"<tnz framecount="{fc}" version="71.0">
  <generator>
    "CelCraft 2.6"
  </generator>
  <properties>
    <cameras>
      <camera>
        <cameraSize>
          {cam_w_in:.6} {cam_h_in:.6} 
        </cameraSize>
        <cameraRes>
          {width} {height} 
        </cameraRes>
        <cameraXPrevalence>
          1 
        </cameraXPrevalence>
        <interestRect>
          0 0 -1 -1 
        </interestRect>
      </camera>
    </cameras>
    <outputs>
      <output name="main">
        <range>
          0 -1 
        </range>
        <step>
          1 
        </step>
        <shrink>
          1 
        </shrink>
        <fps>
          {fps:.0} 
        </fps>
        <path>
          "+outputs\\.png"
        </path>
        <bpp>
          32 
        </bpp>
      </output>
    </outputs>
  </properties>
  <levelSet>
    <levels>
      <level id='1'>
        {level_name} 
        <info dpix="{dpi:.6}" dpiy="{dpi:.6}"/>
        <path>
          "$scenefolder\\{rel_escaped}"
        </path>
      </level>
    </levels>
    <folder name="Cast" type="default">
      <levels>
        <level id='1'/>
      </levels>
    </folder>
  </levelSet>
  <xsheet>
    <columns>
      <levelColumn id='2'>
        <status>
          0 
        </status>
        <cells>
          <cell>
            0 {fc} <level id='1'/>0001 1 
          </cell>
        </cells>
        <fx>
          <Toonz_columnFx id='3'>
            <params>
            </params>
            <ports>
            </ports>
            <dagNodePos>
              25005 25005 
            </dagNodePos>
            <numberId>
              0 
            </numberId>
            <name>
              LevelColumn 
            </name>
            <fxId>
              "" 
            </fxId>
            <opened>
              0 
            </opened>
          </Toonz_columnFx>
        </fx>
      </levelColumn>
    </columns>
    <pegbars>
      <pegbar activeboth="yes" id="Camera1">
        <parent handle="B" id="None" parentHandle="B">
        </parent>
        <isOpened>
          0 
        </isOpened>
        <center>
          0 0 0 0 
        </center>
        <status>
          0 
        </status>
        <sx>
          <default>
            1 
          </default>
        </sx>
        <sy>
          <default>
            1 
          </default>
        </sy>
        <sc>
          <default>
            1 
          </default>
        </sc>
        <nodePos>
          24500 25550 
        </nodePos>
        <camera>
          <cameraSize>
            {cam_w_in:.6} {cam_h_in:.6} 
          </cameraSize>
          <cameraRes>
            {width} {height} 
          </cameraRes>
          <cameraXPrevalence>
            1 
          </cameraXPrevalence>
          <interestRect>
            0 0 -1 -1 
          </interestRect>
        </camera>
      </pegbar>
      <pegbar id="Table">
        <parent handle="B" id="None" parentHandle="B">
        </parent>
        <isOpened>
          0 
        </isOpened>
        <center>
          0 0 0 0 
        </center>
        <status>
          0 
        </status>
        <sx>
          <default>
            1 
          </default>
        </sx>
        <sy>
          <default>
            1 
          </default>
        </sy>
        <sc>
          <default>
            1 
          </default>
        </sc>
        <nodePos>
          24500 25500 
        </nodePos>
      </pegbar>
      <pegbar id="Col1">
        <parent handle="B" id="Table" parentHandle="B">
        </parent>
        <isOpened>
          0 
        </isOpened>
        <center>
          0 0 0 0 
        </center>
        <status>
          0 
        </status>
        <sx>
          <default>
            1 
          </default>
        </sx>
        <sy>
          <default>
            1 
          </default>
        </sy>
        <sc>
          <default>
            1 
          </default>
        </sc>
        <nodePos>
          24600 25500 
        </nodePos>
      </pegbar>
      <grid_dimension>
        1 
      </grid_dimension>
    </pegbars>
    <fxnodes>
      <terminal>
        <fxnode>
          <Toonz_columnFx id='3'/>
        </fxnode>
      </terminal>
      <xsheet>
        <Toonz_xsheetFx id='4'>
          <params>
          </params>
          <ports>
          </ports>
          <dagNodePos>
            25120 25000 
          </dagNodePos>
          <numberId>
            0 
          </numberId>
          <name>
            Xsheet 
          </name>
          <fxId>
            "" 
          </fxId>
          <opened>
            0 
          </opened>
        </Toonz_xsheetFx>
      </xsheet>
      <output>
        <Toonz_outputFx id='5'>
          <params>
          </params>
          <ports>
            <source>
              <Toonz_xsheetFx id='4'/>
            </source>
          </ports>
          <dagNodePos>
            25240 25000 
          </dagNodePos>
          <numberId>
            0 
          </numberId>
          <name>
            OutputFx 
          </name>
          <fxId>
            "" 
          </fxId>
          <opened>
            0 
          </opened>
        </Toonz_outputFx>
      </output>
      <grid_dimension>
        1 
      </grid_dimension>
    </fxnodes>
  </xsheet>
</tnz>
"#
    )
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
    for quote in ['"', '\''] {
        let pattern = format!("{attr}={quote}");
        if let Some(pos) = line.find(&pattern) {
            let val_start = pos + pattern.len();
            if let Some(end) = line[val_start..].find(quote) {
                if let Ok(v) = line[val_start..val_start + end].parse::<u32>() {
                    return Some(v);
                }
            }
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

    #[test]
    fn cell_ranges_with_increment_expand_to_exposures() {
        let real_style = r#"
<tnz framecount="12" version="71.0">
  <properties>
    <cameras><camera><cameraRes>
      1280 720
    </cameraRes></camera></cameras>
    <outputs><output name="main"><fps>
      24
    </fps></output></outputs>
  </properties>
  <levelSet>
    <levels>
      <level id='8'>
        A_painted
        <path>
          "$scenefolder\\dwanko\\A_painted.tlv"
        </path>
      </level>
    </levels>
  </levelSet>
  <xsheet>
    <columns>
      <levelColumn id='17'>
        <cells>
          <cell>
            0 3 <level id='8'/>0001 0
          </cell>
          <cell>
            3 4 <level id='8'/>0002 1
          </cell>
        </cells>
      </levelColumn>
    </columns>
  </xsheet>
</tnz>
"#;
        let scene = parse_tnz(real_style).unwrap();
        assert_eq!(scene.width, 1280);
        assert_eq!(scene.height, 720);
        assert!((scene.fps - 24.0).abs() < 1e-4);
        assert_eq!(scene.levels.len(), 1);
        assert_eq!(scene.levels[0].name, "A_painted");
        assert_eq!(scene.columns.len(), 1);
        assert_eq!(scene.columns[0].level_id, 8);
        // 0 3 ... 0 -> (1, 3); 3 4 ... 1 -> (4, 1), (5, 1), (6, 1), (7, 1)
        assert_eq!(
            scene.columns[0].exposures,
            vec![(1, 3), (4, 1), (5, 1), (6, 1), (7, 1)]
        );
    }

    #[test]
    fn project_relative_level_paths_resolve() {
        let scene_dir = Path::new("/proj/scenes");
        assert_eq!(
            resolve_tnz_path("\"$scenefolder\\\\dwanko\\\\A_painted.tlv\"", scene_dir),
            PathBuf::from("/proj/scenes/dwanko/A_painted.tlv")
        );
        assert_eq!(
            resolve_tnz_path("\"+drawings\\\\hero.tlv\"", scene_dir),
            PathBuf::from("/proj/drawings/hero.tlv")
        );
        assert_eq!(
            resolve_tnz_path("\"+extras\\\\sky.png\"", scene_dir),
            PathBuf::from("/proj/extras/sky.png")
        );
    }

    #[test]
    fn unknown_elements_survive_a_round_trip() {
        let doc = r#"
<camera>
  <cameraName> "Roundtrip Scene" </cameraName>
  <cameraRes> 1920 1080 </cameraRes>
  <frameRate> 24.0 </frameRate>
</camera>
<fxnodes>
  <fx id="42"><glow radius="12"/></fx>
</fxnodes>
<studioMeta version="3">keep-me-verbatim</studioMeta>
"#;
        let scene = parse_tnz(doc).unwrap();
        assert!(scene
            .opaque_fxnodes
            .as_deref()
            .is_some_and(|s| s.contains("<glow radius=\"12\"/>")));
        assert!(scene
            .unknown_blocks
            .iter()
            .any(|b| b.contains("keep-me-verbatim")));
        let out = export_tnz_v2(&scene);
        assert!(out.contains("<glow radius=\"12\"/>"));
        assert!(out.contains("<studioMeta version=\"3\">keep-me-verbatim</studioMeta>"));
    }
}
