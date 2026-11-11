//! Legacy OpenToonz .tlv / .pli binary level and palette decoder/encoder.
//!
//! Provides clean-room parsing and serialization of binary Toonz Level formats
//! directly into `PackedPixel` buffers, supporting palette tables and RLE runs.
#![forbid(unsafe_code)]

use crate::{PackedPixel, TlvCanvas, TlvError};
use serde::{Deserialize, Serialize};

pub const TLV_MAGIC: &[u8; 4] = b"TLV\x01";

/// A decoded legacy OpenToonz Level file.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LegacyTlvFile {
    pub width: u32,
    pub height: u32,
    pub palette: Vec<[u8; 4]>,
    pub frames: Vec<(u32, TlvCanvas)>,
}

/// Encodes a set of canvases and a palette table into an OpenToonz .tlv binary stream.
pub fn encode_tlv(
    width: u32,
    height: u32,
    palette: &[[u8; 4]],
    frames: &[(u32, &TlvCanvas)],
) -> Result<Vec<u8>, TlvError> {
    let mut out = Vec::new();
    out.extend_from_slice(TLV_MAGIC);
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());

    let swatch_count = palette.len().min(4095) as u16;
    out.extend_from_slice(&swatch_count.to_le_bytes());
    for swatch in &palette[..swatch_count as usize] {
        out.extend_from_slice(swatch);
    }

    let frame_count = frames.len() as u32;
    out.extend_from_slice(&frame_count.to_le_bytes());

    for (frame_id, canvas) in frames {
        out.extend_from_slice(&frame_id.to_le_bytes());

        // RLE compression over raw 32-bit packed pixel words
        let raw = canvas.pixels();
        let mut runs: Vec<(u16, u32)> = Vec::new();
        if !raw.is_empty() {
            let mut current_val = raw[0].to_u32();
            let mut current_len: u16 = 1;

            for &p in &raw[1..] {
                let val = p.to_u32();
                if val == current_val && current_len < u16::MAX {
                    current_len += 1;
                } else {
                    runs.push((current_len, current_val));
                    current_val = val;
                    current_len = 1;
                }
            }
            runs.push((current_len, current_val));
        }

        let run_count = runs.len() as u32;
        out.extend_from_slice(&run_count.to_le_bytes());
        for (rlen, rval) in runs {
            out.extend_from_slice(&rlen.to_le_bytes());
            out.extend_from_slice(&rval.to_le_bytes());
        }
    }

    Ok(out)
}

/// Decodes an OpenToonz .tlv binary stream into a `LegacyTlvFile`.
pub fn decode_tlv(data: &[u8]) -> Result<LegacyTlvFile, TlvError> {
    if data.len() < 18 {
        return Err(TlvError::InvalidBinaryData(
            "file too small for TLV header".to_string(),
        ));
    }

    if &data[0..4] != TLV_MAGIC {
        return Err(TlvError::InvalidBinaryData(
            "invalid TLV magic header bytes".to_string(),
        ));
    }

    let width = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    let height = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
    let swatch_count = u16::from_le_bytes([data[12], data[13]]) as usize;

    let mut cursor = 14;
    let palette_bytes = swatch_count * 4;
    if data.len() < cursor + palette_bytes + 4 {
        return Err(TlvError::InvalidBinaryData(
            "truncated palette data in TLV".to_string(),
        ));
    }

    let mut palette = Vec::with_capacity(swatch_count);
    for _ in 0..swatch_count {
        palette.push([
            data[cursor],
            data[cursor + 1],
            data[cursor + 2],
            data[cursor + 3],
        ]);
        cursor += 4;
    }

    let frame_count = u32::from_le_bytes([
        data[cursor],
        data[cursor + 1],
        data[cursor + 2],
        data[cursor + 3],
    ]) as usize;
    cursor += 4;

    let mut frames = Vec::with_capacity(frame_count);
    let expected_pixels = (width as usize) * (height as usize);

    for _ in 0..frame_count {
        if data.len() < cursor + 8 {
            return Err(TlvError::InvalidBinaryData(
                "truncated frame header in TLV".to_string(),
            ));
        }

        let frame_id = u32::from_le_bytes([
            data[cursor],
            data[cursor + 1],
            data[cursor + 2],
            data[cursor + 3],
        ]);
        let run_count = u32::from_le_bytes([
            data[cursor + 4],
            data[cursor + 5],
            data[cursor + 6],
            data[cursor + 7],
        ]) as usize;
        cursor += 8;

        let mut pixels = Vec::with_capacity(expected_pixels);
        for _ in 0..run_count {
            if data.len() < cursor + 6 {
                return Err(TlvError::InvalidBinaryData(
                    "truncated RLE run in TLV".to_string(),
                ));
            }
            let rlen = u16::from_le_bytes([data[cursor], data[cursor + 1]]) as usize;
            let rval = u32::from_le_bytes([
                data[cursor + 2],
                data[cursor + 3],
                data[cursor + 4],
                data[cursor + 5],
            ]);
            cursor += 6;

            let pixel = PackedPixel::from_u32(rval);
            for _ in 0..rlen {
                pixels.push(pixel);
            }
        }

        if pixels.len() != expected_pixels {
            return Err(TlvError::InvalidBinaryData(format!(
                "pixel count mismatch: expected {}, got {}",
                expected_pixels,
                pixels.len()
            )));
        }

        let canvas = TlvCanvas::from_raw(width, height, pixels);
        frames.push((frame_id, canvas));
    }

    Ok(LegacyTlvFile {
        width,
        height,
        palette,
        frames,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn test_tlv_encode_decode_roundtrip() {
        let mut canvas = TlvCanvas::new(64, 64);
        let p_line = PackedPixel::new(1, 0, 255);
        let p_fill = PackedPixel::new(0, 2, 0);

        for x in 10..30 {
            canvas.set_pixel(x, 20, p_line).unwrap();
        }
        for x in 10..20 {
            canvas.set_pixel(x, 21, p_fill).unwrap();
        }

        let palette = vec![[0, 0, 0, 0], [50, 50, 50, 255], [255, 100, 100, 255]];

        let frames = vec![(1, &canvas)];
        let encoded = encode_tlv(64, 64, &palette, &frames).unwrap();
        assert!(encoded.starts_with(TLV_MAGIC));

        let decoded = decode_tlv(&encoded).unwrap();
        assert_eq!(decoded.width, 64);
        assert_eq!(decoded.height, 64);
        assert_eq!(decoded.palette.len(), 3);
        assert_eq!(decoded.frames.len(), 1);
        assert_eq!(decoded.frames[0].0, 1);

        let decoded_canvas = &decoded.frames[0].1;
        assert_eq!(decoded_canvas.get_pixel(15, 20).unwrap(), p_line);
        assert_eq!(decoded_canvas.get_pixel(15, 21).unwrap(), p_fill);
        assert_eq!(decoded_canvas.get_pixel(0, 0).unwrap(), PackedPixel::EMPTY);
    }
}
