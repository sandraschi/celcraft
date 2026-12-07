//! Clean-room OpenToonz/Tahoma2D `.tpl` palette reader and writer.
//!
//! Format derived from black-box inspection of real `.tpl` files in
//! `demo-output/oracle/samples/dwanko/A_painted.tpl`:
//!
//! ```xml
//! <palette name="">
//!   <version> 71 0 </version>
//!   <styles>
//!     <style> color_0 3 255 255 255 0 </style>
//!     <style> solid_line 3 42 28 12 255 </style>
//!   </styles>
//! </palette>
//! ```
//!
//! Styles are 0-indexed in document order. Style 0 is reserved for transparent
//! background. Plain colour styles carry type tag `3` followed by `R G B A`
//! bytes (`0..=255`). Non-plain style types are imported with their main RGBA
//! colour and tagged `Some("unsupported:<type>")` so nothing is silently lost.
#![forbid(unsafe_code)]

use crate::palette::Palette;
use cel_tlv::ColorRgba;

/// Parse a `.tpl` XML palette document into a CelCraft `Palette`.
pub fn read_tpl(contents: &str) -> Result<Palette, String> {
    if !contents.contains("<palette") {
        return Err("missing <palette> root element".to_string());
    }

    let name = extract_palette_name(contents).unwrap_or_else(|| "Imported TPL Palette".to_string());
    let mut palette = Palette::new(name);
    // Clear starter swatches so the palette mirrors the file's style IDs exactly.
    let starter_indices: Vec<u16> = palette
        .all_swatches()
        .into_iter()
        .map(|s| s.index)
        .collect();
    if !starter_indices.is_empty() {
        palette = empty_palette(palette.name);
    }

    let styles_block = extract_section(contents, "<styles>", "</styles>")
        .ok_or_else(|| "missing <styles> section in .tpl".to_string())?;

    let mut style_id: usize = 0;
    let mut cursor = styles_block;
    while let Some(open) = cursor.find("<style>") {
        let after_open = &cursor[open + "<style>".len()..];
        let Some(close) = after_open.find("</style>") else {
            return Err("unclosed <style> element in .tpl".to_string());
        };
        let body = after_open[..close].trim();
        cursor = &after_open[close + "</style>".len()..];

        // Style 0 is transparent background (reserved as swatch 0 in CelCraft).
        if style_id == 0 {
            style_id += 1;
            continue;
        }
        if style_id > 4095 {
            return Err(format!("style id {style_id} exceeds CelCraft 4095 limit"));
        }

        let (style_name, type_id, r, g, b, a) = parse_style_body(body, style_id)?;
        let color = ColorRgba::new(
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        );
        let tag = if type_id == 3 {
            None
        } else {
            Some(format!("unsupported:{type_id}"))
        };
        palette
            .set_swatch(style_id as u16, style_name, color, tag)
            .map_err(|e| format!("style {style_id}: {e}"))?;

        style_id += 1;
    }

    Ok(palette)
}

/// Serialize a CelCraft `Palette` to `.tpl` XML (version `71 0`, plain colour style type `3`).
pub fn write_tpl(palette: &Palette) -> String {
    let swatches = palette.all_swatches();
    let max_idx = swatches.iter().map(|s| s.index).max().unwrap_or(0);

    let mut out = String::new();
    out.push_str(&format!("<palette name=\"{}\">\n", palette.name));
    out.push_str("  <version>\n    71 0 \n  </version>\n");
    out.push_str("  <styles>\n");
    // Style 0: transparent background
    out.push_str("    <style>\n      color_0 3 255 255 255 0 \n    </style>\n");

    let mut page_indices = String::from("0 ");
    for idx in 1..=max_idx {
        page_indices.push_str(&format!("{idx} "));
        if let Some(sw) = palette.get_swatch(idx) {
            let r = (sw.color.r.clamp(0.0, 1.0) * 255.0).round() as u8;
            let g = (sw.color.g.clamp(0.0, 1.0) * 255.0).round() as u8;
            let b = (sw.color.b.clamp(0.0, 1.0) * 255.0).round() as u8;
            let a = (sw.color.a.clamp(0.0, 1.0) * 255.0).round() as u8;
            let safe_name = if sw.name.trim().is_empty() {
                format!("color_{idx}")
            } else {
                sw.name.trim().to_string()
            };
            out.push_str(&format!(
                "    <style>\n      {safe_name} 3 {r} {g} {b} {a} \n    </style>\n"
            ));
        } else {
            out.push_str(&format!(
                "    <style>\n      color_{idx} 3 0 0 0 255 \n    </style>\n"
            ));
        }
    }

    out.push_str("  </styles>\n");
    out.push_str("  <stylepages>\n");
    out.push_str("    <page>\n");
    out.push_str("      <name>\n        colors \n      </name>\n");
    out.push_str(&format!(
        "      <indices>\n        {}\n      </indices>\n",
        page_indices.trim_end()
    ));
    out.push_str("    </page>\n");
    out.push_str("  </stylepages>\n");
    out.push_str("</palette>\n");
    out
}

fn empty_palette(name: String) -> Palette {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "swatches": {}
    }))
    .unwrap_or_else(|_| Palette::new("Imported TPL Palette"))
}

fn extract_palette_name(contents: &str) -> Option<String> {
    let start = contents.find("<palette")?;
    let rest = &contents[start..];
    let tag_end = rest.find('>')?;
    let header = &rest[..tag_end];
    let attr = header.find("name=\"")?;
    let val_start = attr + "name=\"".len();
    let val_end = header[val_start..].find('"')?;
    let val = header[val_start..val_start + val_end].trim();
    if val.is_empty() {
        None
    } else {
        Some(val.to_string())
    }
}

fn extract_section<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let start = text.find(open)? + open.len();
    let end = text[start..].find(close)? + start;
    Some(&text[start..end])
}

/// Parse `<name...> <type_id> <r> <g> <b> <a> [extra...]` from a `<style>` body.
///
/// Style names may contain spaces (observed: `_1 color 3 255 0 0 255` in `A_painted.tpl`).
/// We scan tokens to find the first `<type_id> <r> <g> <b> <a>` 5-tuple where
/// `r, g, b, a` are `u8` and `type_id` is `u32`.
fn parse_style_body(body: &str, style_id: usize) -> Result<(String, u32, u8, u8, u8, u8), String> {
    let tokens: Vec<&str> = body.split_whitespace().collect();
    if tokens.len() < 5 {
        return Err(format!(
            "style {style_id}: expected '<name> <type> <r> <g> <b> <a>', got '{body}'"
        ));
    }

    // Prefer the rightmost 5-tuple for plain style (6 tokens or name with spaces + 5 ints),
    // falling back to scanning left-to-right when extra style parameters follow RGBA.
    for i in 0..=tokens.len().saturating_sub(5) {
        if let (Ok(type_id), Ok(r), Ok(g), Ok(b), Ok(a)) = (
            tokens[i].parse::<u32>(),
            tokens[i + 1].parse::<u8>(),
            tokens[i + 2].parse::<u8>(),
            tokens[i + 3].parse::<u8>(),
            tokens[i + 4].parse::<u8>(),
        ) {
            let name = if i == 0 {
                format!("color_{style_id}")
            } else {
                tokens[..i].join(" ")
            };
            return Ok((name, type_id, r, g, b, a));
        }
    }

    Err(format!(
        "style {style_id}: could not locate '<type> <r> <g> <b> <a>' in '{body}'"
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn plain_colour_styles_become_swatches_with_their_ids() {
        let tpl = r#"
<palette name="Hero Palette">
  <version> 71 0 </version>
  <styles>
    <style> color_0 3 255 255 255 0 </style>
    <style> solid_line 3 42 28 12 255 </style>
    <style> _1 color 3 255 0 0 255 </style>
    <style> scarf 3 198 75 66 255 </style>
  </styles>
</palette>
"#;
        let pal = read_tpl(tpl).unwrap();
        assert_eq!(pal.name, "Hero Palette");
        assert_eq!(pal.len(), 3);

        let s1 = pal.get_swatch(1).unwrap();
        assert_eq!(s1.name, "solid_line");
        assert_eq!(s1.tag, None);
        assert!((s1.color.r - 42.0 / 255.0).abs() < 1e-4);

        let s2 = pal.get_swatch(2).unwrap();
        assert_eq!(s2.name, "_1 color");
        assert_eq!(s2.tag, None);
        assert!((s2.color.r - 1.0).abs() < 1e-4);

        let s3 = pal.get_swatch(3).unwrap();
        assert_eq!(s3.name, "scarf");
        assert!((s3.color.b - 66.0 / 255.0).abs() < 1e-4);
    }

    #[test]
    fn unsupported_style_types_are_imported_and_tagged() {
        let tpl = r#"
<palette name="Mixed Styles">
  <styles>
    <style> color_0 3 255 255 255 0 </style>
    <style> ink_plain 3 10 10 10 255 </style>
    <style> chalk_brush 2001 180 120 90 255 0.45 1.2 </style>
  </styles>
</palette>
"#;
        let pal = read_tpl(tpl).unwrap();
        assert_eq!(pal.len(), 2);
        assert_eq!(pal.get_swatch(1).unwrap().tag, None);

        let s2 = pal.get_swatch(2).unwrap();
        assert_eq!(s2.name, "chalk_brush");
        assert_eq!(s2.tag.as_deref(), Some("unsupported:2001"));
        assert!((s2.color.r - 180.0 / 255.0).abs() < 1e-4);
    }

    #[test]
    fn tpl_roundtrip_preserves_swatches() {
        let mut pal = Palette::new("Roundtrip");
        pal.set_swatch(5, "Cobalt", ColorRgba::new(0.2, 0.4, 0.8, 1.0), None)
            .unwrap();
        let xml = write_tpl(&pal);
        let parsed = read_tpl(&xml).unwrap();
        assert_eq!(parsed.name, "Roundtrip");
        let sw = parsed.get_swatch(5).unwrap();
        assert_eq!(sw.name, "Cobalt");
        assert!((sw.color.b - 0.8).abs() < 0.01);
    }
}
