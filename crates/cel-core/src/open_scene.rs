//! Clean-room OpenToonz/Tahoma2D `.tnz` scene loader (`open_scene`).
//!
//! Opens a `.tnz` scene file on disk, resolves its project-relative level paths,
//! decodes painted `.tlv` levels (`TLV14B1a` or legacy `TLV\x01`) alongside their
//! sibling `.tpl` palettes, imports full-colour image plates (`.tif`, `.png`,
//! `.jpg`, `.bmp`, `.webp`) as depth-sorted `SceneLayer`s, and skips unsupported
//! vector levels (`.pli`) with structured warnings instead of failing.
#![forbid(unsafe_code)]

use crate::project::{LayerSource, Project, SceneLayer, Shot};
use crate::scene::import_plate_file;
use crate::tnz_import::{parse_tnz, resolve_tnz_path, TnzLevel};
use crate::tpl::read_tpl;
use cel_render::BlendMode;
use cel_tlv::toonz_tlv::TLV14B1A_MAGIC;
use cel_tlv::{decode_tlv, read_level};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Summary report returned alongside the loaded [`Project`] by [`open_scene`].
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct OpenSceneReport {
    pub scene_name: String,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub total_frames: u32,
    pub tlv_levels_loaded: usize,
    pub tlv_drawings_loaded: usize,
    pub plate_layers_loaded: usize,
    pub palettes_loaded: usize,
    pub warnings: Vec<String>,
}

/// Open a `.tnz` scene on disk and load its levels, palettes, plates, and X-sheet
/// into a CelCraft [`Project`].
pub fn open_scene(path: &Path) -> Result<(Project, OpenSceneReport), String> {
    let tnz_text = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read scene {}: {e}", path.display()))?;
    let scene = parse_tnz(&tnz_text)?;
    let scene_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let scene_name = if scene.name == "Imported Toonz Scene" {
        path.file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or("Imported Toonz Scene")
            .to_string()
    } else {
        scene.name.clone()
    };

    let mut project = Project::new(&scene_name, scene.width, scene.height, scene.fps);
    let max_frame = scene
        .columns
        .iter()
        .flat_map(|c| c.exposures.iter())
        .map(|&(start, count)| start.saturating_add(count.saturating_sub(1)))
        .max()
        .unwrap_or(24)
        .max(1);
    project.xsheet = crate::xsheet::XSheet::empty(max_frame);
    project.layers.clear();
    project.levels.clear();
    project.canvases.clear();

    let level_by_id: HashMap<u32, &TnzLevel> = scene.levels.iter().map(|l| (l.id, l)).collect();

    let mut report = OpenSceneReport {
        scene_name: scene_name.clone(),
        width: scene.width,
        height: scene.height,
        fps: scene.fps,
        total_frames: max_frame,
        ..OpenSceneReport::default()
    };

    // Track loaded levels so we only decode each level file once even if referenced
    // by multiple columns.
    let mut loaded_tlv_level_ids: HashMap<u32, String> = HashMap::new();
    let mut loaded_plate_level_ids: HashMap<u32, crate::project::Plate> = HashMap::new();

    // Assign back-to-front Z-depth by column order (column 0 = farthest background,
    // higher columns = closer to camera).
    let total_cols = scene.columns.len().max(1);
    let mut first_cel_col: Option<String> = None;

    for (col_idx, col) in scene.columns.iter().enumerate() {
        let Some(level) = level_by_id.get(&col.level_id) else {
            report.warnings.push(format!(
                "column {} references unknown level id {}",
                col_idx + 1,
                col.level_id
            ));
            continue;
        };

        let resolved = resolve_tnz_path(&level.path, scene_dir);
        let ext = resolved
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();

        // Depth: column 0 at z = 2000, last column at z = 400.
        let z_depth = 2000.0 - (col_idx as f32) * (1600.0 / (total_cols as f32));

        match ext.as_str() {
            "pli" => {
                report.warnings.push(format!(
                    "skipped vector level '{}' ({}): .pli vector levels are deferred (Plan 11)",
                    level.name,
                    resolved.display()
                ));
            }
            "tlv" => {
                let level_key = if let Some(existing) = loaded_tlv_level_ids.get(&level.id) {
                    existing.clone()
                } else {
                    if !resolved.is_file() {
                        report.warnings.push(format!(
                            "missing .tlv level '{}' at {}",
                            level.name,
                            resolved.display()
                        ));
                        continue;
                    }
                    let bytes = std::fs::read(&resolved)
                        .map_err(|e| format!("failed to read level {}: {e}", resolved.display()))?;
                    let key = format!("level_{}", level.id);
                    if bytes.len() >= 8 && &bytes[0..8] == TLV14B1A_MAGIC {
                        let decoded = read_level(&bytes).map_err(|e| {
                            format!("failed to decode TLV14B1a {}: {e}", resolved.display())
                        })?;
                        let mut lvl = crate::level::Level::new_cel(
                            key.clone(),
                            level.name.clone(),
                            decoded.width,
                            decoded.height,
                        );
                        lvl.dpi = (decoded.dpi_x as f32, decoded.dpi_y as f32);
                        lvl.source_path = Some(resolved.to_string_lossy().to_string());
                        for frame in decoded.frames {
                            let fid = crate::level::FrameId {
                                number: frame.id.number,
                                suffix: frame.id.letter,
                            };
                            lvl.insert_cel(fid, frame.canvas);
                            report.tlv_drawings_loaded += 1;
                        }
                        project.levels.push(lvl);
                    } else {
                        let legacy = decode_tlv(&bytes).map_err(|e| {
                            format!("failed to decode legacy TLV {}: {e}", resolved.display())
                        })?;
                        let (w, h) = legacy
                            .frames
                            .first()
                            .map(|(_, c)| (c.width(), c.height()))
                            .unwrap_or((project.width, project.height));
                        let mut lvl =
                            crate::level::Level::new_cel(key.clone(), level.name.clone(), w, h);
                        lvl.source_path = Some(resolved.to_string_lossy().to_string());
                        for (frame_num, frame_canvas) in legacy.frames {
                            lvl.insert_cel(crate::level::FrameId::new(frame_num), frame_canvas);
                            report.tlv_drawings_loaded += 1;
                        }
                        project.levels.push(lvl);
                    }
                    report.tlv_levels_loaded += 1;

                    // Load sibling .tpl palette when present.
                    let tpl_path = resolved.with_extension("tpl");
                    if tpl_path.is_file() {
                        match std::fs::read_to_string(&tpl_path)
                            .map_err(|e| e.to_string())
                            .and_then(|txt| read_tpl(&txt))
                        {
                            Ok(pal) => {
                                project.palette = pal;
                                report.palettes_loaded += 1;
                            }
                            Err(e) => report.warnings.push(format!(
                                "could not parse palette {}: {e}",
                                tpl_path.display()
                            )),
                        }
                    }

                    loaded_tlv_level_ids.insert(level.id, key.clone());
                    key
                };

                let xs_col = project.xsheet.ensure_column(&level.name, &level_key);
                for (exp_idx, &(start_frame, count)) in col.exposures.iter().enumerate() {
                    let drawing = col
                        .level_frames
                        .get(exp_idx)
                        .copied()
                        .unwrap_or_else(|| start_frame.max(1));
                    for hold_step in 0..count {
                        let frame_num = start_frame.saturating_add(hold_step);
                        let is_hold = hold_step > 0;
                        project
                            .xsheet
                            .set_cell_at(frame_num, xs_col, drawing, is_hold);
                    }
                }
                if first_cel_col.is_none() {
                    first_cel_col = Some(level.name.clone());
                }
                project.layers.push(SceneLayer {
                    name: level.name.clone(),
                    z_depth,
                    opacity: 1.0,
                    blend: BlendMode::Normal,
                    visible: true,
                    source: LayerSource::CelColumn {
                        column: level.name.clone(),
                    },
                });
            }
            "tif" | "tiff" | "png" | "jpg" | "jpeg" | "bmp" | "webp" => {
                let plate = if let Some(existing) = loaded_plate_level_ids.get(&level.id) {
                    existing.clone()
                } else {
                    if !resolved.is_file() {
                        report.warnings.push(format!(
                            "missing image plate '{}' at {}",
                            level.name,
                            resolved.display()
                        ));
                        continue;
                    }
                    match import_plate_file(&resolved.to_string_lossy()) {
                        Ok(mut p) => {
                            p.name = level.name.clone();
                            loaded_plate_level_ids.insert(level.id, p.clone());
                            p
                        }
                        Err(e) => {
                            report.warnings.push(format!(
                                "failed to import image plate '{}': {e}",
                                resolved.display()
                            ));
                            continue;
                        }
                    }
                };
                if project.plate.is_none() {
                    project.plate = Some(plate.clone());
                }
                project.layers.push(SceneLayer {
                    name: level.name.clone(),
                    z_depth,
                    opacity: 1.0,
                    blend: BlendMode::Normal,
                    visible: true,
                    source: LayerSource::Plate(plate),
                });
                report.plate_layers_loaded += 1;
            }
            other => {
                report.warnings.push(format!(
                    "skipped level '{}' with unsupported extension '.{other}' ({})",
                    level.name,
                    resolved.display()
                ));
            }
        }
    }

    project.shots = vec![Shot {
        name: "Shot 01".into(),
        start_frame: 1,
        end_frame: max_frame,
        character_column: first_cel_col.unwrap_or_else(|| "Col_A".into()),
        background: "BG".into(),
    }];

    Ok((project, report))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::palette::Palette;
    use crate::scene::compose_delivery_rgba;
    use crate::tpl::write_tpl;
    use cel_tlv::{
        write_level, ColorRgba, PackedPixel, TlvCanvas, ToonzFrame, ToonzFrameId, ToonzLevel,
    };

    #[test]
    fn open_scene_loads_synthetic_tnz_tlv_tpl_and_skips_pli_with_warning() {
        let dir =
            std::env::temp_dir().join(format!("celcraft-open-scene-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("levels")).unwrap();

        // Write a real TLV14B1a 2-frame level
        let mut c1 = TlvCanvas::new(32, 24);
        c1.set_pixel(16, 12, PackedPixel::new(1, 2, 255)).unwrap();
        let mut c2 = TlvCanvas::new(32, 24);
        c2.set_pixel(17, 12, PackedPixel::new(1, 2, 0)).unwrap();
        let lvl = ToonzLevel {
            width: 32,
            height: 24,
            dpi_x: 120.0,
            dpi_y: 120.0,
            frames: vec![
                ToonzFrame {
                    id: ToonzFrameId {
                        number: 1,
                        letter: None,
                    },
                    dpi_x: 120.0,
                    dpi_y: 120.0,
                    canvas: c1,
                },
                ToonzFrame {
                    id: ToonzFrameId {
                        number: 2,
                        letter: None,
                    },
                    dpi_x: 120.0,
                    dpi_y: 120.0,
                    canvas: c2,
                },
            ],
        };
        let tlv_path = dir.join("levels").join("Hero.tlv");
        std::fs::write(&tlv_path, write_level(&lvl).unwrap()).unwrap();

        // Write sibling .tpl palette
        let mut pal = Palette::new("HeroPal");
        pal.set_swatch(1, "Ink", ColorRgba::new(0.05, 0.05, 0.1, 1.0), None)
            .unwrap();
        pal.set_swatch(2, "Coat", ColorRgba::new(0.8, 0.2, 0.2, 1.0), None)
            .unwrap();
        std::fs::write(tlv_path.with_extension("tpl"), write_tpl(&pal)).unwrap();

        // Write .tnz referencing both the .tlv level and a .pli vector level
        let tnz = r#"
<tnz framecount="4" version="71.0">
  <properties>
    <cameras>
      <camera>
        <cameraRes>
          32 24
        </cameraRes>
      </camera>
    </cameras>
    <outputs>
      <output name="main">
        <fps>
          24
        </fps>
      </output>
    </outputs>
  </properties>
  <levelSet>
    <levels>
      <level id='1'>
        Hero
        <path>
          "$scenefolder\\levels\\Hero.tlv"
        </path>
      </level>
      <level id='2'>
        ShadowVec
        <path>
          "$scenefolder\\levels\\shadow.pli"
        </path>
      </level>
    </levels>
  </levelSet>
  <xsheet>
    <columns>
      <levelColumn id='10'>
        <cells>
          <cell>
            0 2 <level id='1'/>0001 0
          </cell>
          <cell>
            2 2 <level id='1'/>0002 0
          </cell>
        </cells>
      </levelColumn>
      <levelColumn id='11'>
        <cells>
          <cell>
            0 4 <level id='2'/>0001 0
          </cell>
        </cells>
      </levelColumn>
    </columns>
  </xsheet>
</tnz>
"#;
        let tnz_path = dir.join("shot01.tnz");
        std::fs::write(&tnz_path, tnz).unwrap();

        let (proj, rep) = open_scene(&tnz_path).unwrap();
        assert_eq!(rep.width, 32);
        assert_eq!(rep.height, 24);
        assert_eq!(rep.total_frames, 4);
        assert_eq!(rep.tlv_levels_loaded, 1);
        assert_eq!(rep.tlv_drawings_loaded, 2);
        assert_eq!(rep.palettes_loaded, 1);
        assert_eq!(proj.palette.name, "HeroPal");
        assert!(
            rep.warnings.iter().any(|w| w.contains(".pli")),
            "expected warning for skipped .pli level, got {:?}",
            rep.warnings
        );

        let rgba = compose_delivery_rgba(&proj, 1, 32, 24);
        assert_eq!(rgba.len(), 32 * 24 * 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
