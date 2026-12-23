//! Clean-room OpenToonz/Tahoma2D `TLV14B1a` raster level reader and writer.
//!
//! Format derived strictly from black-box inspection of real `.tlv` files in
//! `demo-output/oracle/samples/dwanko/` (`A_painted.tlv`, `A_erased.tlv`,
//! `A_colormodel.tlv`, `tga/A_converted.tlv`):
//!
//! - Header (72 bytes):
//!   - `0..8`: ASCII magic `TLV14B1a`
//!   - `8..48`: 40-byte null-padded generator string
//!   - `48..52`: `u32 LE` flags/bpp (`16`)
//!   - `52..56`: `u32 LE` canvas width
//!   - `56..60`: `u32 LE` canvas height
//!   - `60..64`: `u32 LE` frame count
//!   - `64..68`: `u32 LE` full-resolution frame offset table offset
//!   - `68..72`: `u32 LE` thumbnail/icon offset table offset
//! - `72..76`: ASCII compression tag `LZO ` (4 bytes)
//! - Frame offset table (`frame_count * 13` bytes at `frame_table_offset`):
//!   - `0..4`: `u32 LE` frame number (1-based)
//!   - `4`: `u8` optional ASCII letter suffix (`0` = none, e.g. `b'a'` -> `"12a"`)
//!   - `5..9`: `u32 LE` byte offset of frame record
//!   - `9..13`: `u32 LE` byte length of frame record
//! - Frame record (at `offset`, length `size`):
//!   - `0..4`: `u32 LE` savebox `x0`
//!   - `4..8`: `u32 LE` savebox `y0` (bottom-up Y-up origin)
//!   - `8..12`: `u32 LE` savebox width `sb_w`
//!   - `12..16`: `u32 LE` savebox height `sb_h`
//!   - `16..20`: `u32 LE` compressed payload length (`size - 36`)
//!   - `20..28`: `f64 LE` `dpi_x`
//!   - `28..36`: `f64 LE` `dpi_y`
//!   - `36..48`: 12-byte raster sub-header (`sb_w: u32`, `sb_h: u32`, `bpp_tag: u32`)
//!   - `48..36+comp_size`: LZO1X-compressed 32-bit LE pixels (`sb_w * sb_h * 4` bytes)
//! - Pixel packing (32-bit LE):
//!   - bits `20..32` (12 bits): ink style index
//!   - bits `8..20` (12 bits): paint style index
//!   - bits `0..8` (8 bits): tone (`0` = full ink, `255` = full paint; inverted vs CelCraft)
//! - Row order: bottom-to-top (Y-up); flipped into CelCraft's top-down `TlvCanvas`.
#![forbid(unsafe_code)]

use crate::{PackedPixel, TlvCanvas, TlvError};

pub const TLV14B1A_MAGIC: &[u8; 8] = b"TLV14B1a";
const HEADER_LEN: usize = 72;
const COMP_TAG_LZO: &[u8; 4] = b"LZO ";
const FRAME_HEADER_LEN: usize = 36;
const RASTER_SUBHEADER_LEN: usize = 12;
const TABLE_ENTRY_LEN: usize = 13;

/// Frame identifier string (e.g. `"1"`, `"12a"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToonzFrameId {
    pub number: u32,
    pub letter: Option<char>,
}

impl ToonzFrameId {
    pub fn label(&self) -> String {
        match self.letter {
            Some(c) => format!("{}{c}", self.number),
            None => self.number.to_string(),
        }
    }
}

/// One decoded frame from a `TLV14B1a` level.
#[derive(Clone, Debug)]
pub struct ToonzFrame {
    pub id: ToonzFrameId,
    pub dpi_x: f64,
    pub dpi_y: f64,
    pub canvas: TlvCanvas,
}

/// A decoded `TLV14B1a` raster level.
#[derive(Clone, Debug)]
pub struct ToonzLevel {
    pub width: u32,
    pub height: u32,
    pub dpi_x: f64,
    pub dpi_y: f64,
    pub frames: Vec<ToonzFrame>,
}

fn read_u32_le(bytes: &[u8], off: usize) -> Result<u32, TlvError> {
    let slice = bytes.get(off..off + 4).ok_or_else(|| {
        TlvError::InvalidBinaryData(format!("unexpected EOF reading u32 at offset {off}"))
    })?;
    let arr: [u8; 4] = slice
        .try_into()
        .map_err(|_| TlvError::InvalidBinaryData("u32 slice conversion failed".into()))?;
    Ok(u32::from_le_bytes(arr))
}

fn read_f64_le(bytes: &[u8], off: usize) -> Result<f64, TlvError> {
    let slice = bytes.get(off..off + 8).ok_or_else(|| {
        TlvError::InvalidBinaryData(format!("unexpected EOF reading f64 at offset {off}"))
    })?;
    let arr: [u8; 8] = slice
        .try_into()
        .map_err(|_| TlvError::InvalidBinaryData("f64 slice conversion failed".into()))?;
    Ok(f64::from_le_bytes(arr))
}

/// Clean-room pure-Rust LZO1X decompressor (standard public LZO1X bitstream format).
pub fn lzo1x_decompress(src: &[u8], expected_len: usize) -> Result<Vec<u8>, TlvError> {
    if src.is_empty() {
        return Err(TlvError::InvalidBinaryData("empty LZO1X stream".into()));
    }

    let mut out = Vec::with_capacity(expected_len);
    let mut ip: usize = 0;

    let read_byte = |ip: &mut usize| -> Result<u8, TlvError> {
        let b = *src.get(*ip).ok_or_else(|| {
            TlvError::InvalidBinaryData(format!("LZO1X unexpected EOF at input offset {}", *ip))
        })?;
        *ip += 1;
        Ok(b)
    };

    let copy_literals = |out: &mut Vec<u8>, ip: &mut usize, count: usize| -> Result<(), TlvError> {
        let end = ip
            .checked_add(count)
            .ok_or_else(|| TlvError::InvalidBinaryData("LZO1X literal length overflow".into()))?;
        let slice = src.get(*ip..end).ok_or_else(|| {
            TlvError::InvalidBinaryData("LZO1X literal slice out of bounds".into())
        })?;
        out.extend_from_slice(slice);
        *ip = end;
        Ok(())
    };

    let copy_match = |out: &mut Vec<u8>, dist: usize, len: usize| -> Result<(), TlvError> {
        if dist == 0 || dist > out.len() {
            return Err(TlvError::InvalidBinaryData(format!(
                "LZO1X match distance {dist} out of bounds (out_len={})",
                out.len()
            )));
        }
        // Byte-by-byte copy handles overlapping matches (dist < len).
        for _ in 0..len {
            let idx = out.len() - dist;
            let b = out[idx];
            out.push(b);
        }
        Ok(())
    };

    // Initial instruction byte has special handling when > 17.
    let mut t: usize;
    let first = read_byte(&mut ip)?;
    let mut skip_first_literal_check = false;

    if first > 17 {
        t = usize::from(first - 17);
        copy_literals(&mut out, &mut ip, t)?;
        if t < 4 {
            // Fall into match_next with next instruction byte.
            t = usize::from(read_byte(&mut ip)?);
            skip_first_literal_check = true;
        } else {
            // Fall into first_literal_run.
            t = usize::from(read_byte(&mut ip)?);
            if t < 16 {
                let b2 = usize::from(read_byte(&mut ip)?);
                let dist = 1 + 0x0800 + (t >> 2) + (b2 << 2);
                copy_match(&mut out, dist, 3)?;
                let trail = t & 3;
                if trail > 0 {
                    copy_literals(&mut out, &mut ip, trail)?;
                }
                t = usize::from(read_byte(&mut ip)?);
                skip_first_literal_check = true;
            } else {
                skip_first_literal_check = true;
            }
        }
    } else {
        t = usize::from(first);
    }

    loop {
        if !skip_first_literal_check && t < 16 {
            let mut lit_len = t;
            if lit_len == 0 {
                let mut extra: usize = 0;
                loop {
                    let b = read_byte(&mut ip)?;
                    if b == 0 {
                        extra = extra.saturating_add(255);
                    } else {
                        lit_len = 15 + extra + usize::from(b);
                        break;
                    }
                }
            }
            copy_literals(&mut out, &mut ip, lit_len + 3)?;

            // After a literal run, read next opcode: if < 16 it is an M1 match (dist >= 0x801).
            t = usize::from(read_byte(&mut ip)?);
            if t < 16 {
                let b2 = usize::from(read_byte(&mut ip)?);
                let dist = 1 + 0x0800 + (t >> 2) + (b2 << 2);
                copy_match(&mut out, dist, 3)?;
                let trail = t & 3;
                if trail > 0 {
                    copy_literals(&mut out, &mut ip, trail)?;
                }
                t = usize::from(read_byte(&mut ip)?);
                skip_first_literal_check = true;
                continue;
            }
        }
        skip_first_literal_check = false;

        // Match dispatch loop
        loop {
            let (dist, match_len, trail): (usize, usize, usize);
            if t >= 64 {
                // M2 match: length 3..8, distance 1..2048
                let b2 = usize::from(read_byte(&mut ip)?);
                dist = 1 + ((t >> 2) & 7) + (b2 << 3);
                match_len = (t >> 5) - 1 + 2;
                trail = t & 3;
            } else if t >= 32 {
                // M3 match: length 3..33+ext, distance 1..16384
                let mut len = t & 31;
                if len == 0 {
                    let mut extra: usize = 0;
                    loop {
                        let b = read_byte(&mut ip)?;
                        if b == 0 {
                            extra = extra.saturating_add(255);
                        } else {
                            len = 31 + extra + usize::from(b);
                            break;
                        }
                    }
                }
                let lo = usize::from(read_byte(&mut ip)?);
                let hi = usize::from(read_byte(&mut ip)?);
                dist = 1 + (lo >> 2) + (hi << 6);
                match_len = len + 2;
                trail = lo & 3;
            } else if t >= 16 {
                // M4 match (or EOF when dist == 16384 and len == 0)
                let mut len = t & 7;
                if len == 0 {
                    let mut extra: usize = 0;
                    loop {
                        let b = read_byte(&mut ip)?;
                        if b == 0 {
                            extra = extra.saturating_add(255);
                        } else {
                            len = 7 + extra + usize::from(b);
                            break;
                        }
                    }
                }
                let lo = usize::from(read_byte(&mut ip)?);
                let hi = usize::from(read_byte(&mut ip)?);
                let d_off = ((t & 8) << 11) + (lo >> 2) + (hi << 6);
                if d_off == 0 {
                    // End-of-stream marker (0x11 0x00 0x00)
                    return Ok(out);
                }
                dist = 0x4000 + d_off;
                match_len = len + 2;
                trail = lo & 3;
            } else {
                // M1 match inside match loop: length 2, distance 1..1024
                let b2 = usize::from(read_byte(&mut ip)?);
                dist = 1 + (t >> 2) + (b2 << 2);
                match_len = 2;
                trail = t & 3;
            }

            copy_match(&mut out, dist, match_len)?;
            if trail > 0 {
                copy_literals(&mut out, &mut ip, trail)?;
                t = usize::from(read_byte(&mut ip)?);
                // After trailing literals (1..3), next byte is always a match opcode.
                continue;
            }
            // No trailing literals -> break out to outer loop (next byte may be a literal run < 16).
            t = usize::from(read_byte(&mut ip)?);
            break;
        }
    }
}

/// Encode raw 32-bit pixel bytes as a valid LZO1X stream using literal runs and
/// M3 back-references (`dist = 4`) for repeated 4-byte pixels, terminated by the
/// standard EOF marker (`0x11 0x00 0x00`).
pub fn lzo1x_encode_literals(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() / 2 + 32);
    let mut pos: usize = 0;
    let mut first_block = true;

    let emit_literals = |out: &mut Vec<u8>, lits: &[u8], first: &mut bool| {
        if lits.is_empty() {
            return;
        }
        if *first {
            *first = false;
            if lits.len() <= 238 {
                out.push((lits.len() + 17) as u8);
                out.extend_from_slice(lits);
                return;
            }
        }
        if lits.len() >= 4 {
            let n = lits.len() - 3;
            if n <= 15 {
                out.push(n as u8);
            } else {
                out.push(0x00);
                let mut rem = n - 15;
                while rem > 255 {
                    out.push(0x00);
                    rem -= 255;
                }
                out.push(rem as u8);
            }
            out.extend_from_slice(lits);
        } else {
            // 1..3 literals only occur at EOF if not preceded by a match; pad via
            // initial-block encoding when possible (first block handles 1..238).
            out.push((lits.len() + 17) as u8);
            out.extend_from_slice(lits);
        }
    };

    while pos < raw.len() {
        // Gather literals until we hit a run of >= 2 identical 4-byte pixels (8+ bytes).
        let lit_start = pos;
        while pos < raw.len() {
            if pos >= 4
                && pos + 8 <= raw.len()
                && raw[pos..pos + 4] == raw[pos - 4..pos]
                && raw[pos + 4..pos + 8] == raw[pos - 4..pos]
            {
                let lit_len = pos - lit_start;
                // Outside first block, literal runs must be 0 or >= 4 bytes.
                if lit_len == 0 || first_block || lit_len >= 4 {
                    break;
                }
            }
            pos += 4.min(raw.len() - pos);
        }

        let lit_len = pos - lit_start;
        if lit_len > 0 {
            emit_literals(&mut out, &raw[lit_start..pos], &mut first_block);
        }

        // Emit an M3 match (dist = 4) for as many repeated bytes as match `raw[pos - 4]`.
        if pos >= 4 && pos + 4 <= raw.len() && raw[pos..pos + 4] == raw[pos - 4..pos] {
            let mut mlen: usize = 0;
            while pos + mlen < raw.len() && raw[pos + mlen] == raw[pos + mlen - 4] {
                mlen += 1;
            }
            // M3 match: len = mlen - 2, dist = 4 -> (dist - 1) = 3, lo = (3 << 2) | 0 = 12, hi = 0.
            let enc_len = mlen - 2;
            if enc_len <= 31 {
                out.push((32 + enc_len) as u8);
            } else {
                out.push(32);
                let mut rem = enc_len - 31;
                while rem > 255 {
                    out.push(0x00);
                    rem -= 255;
                }
                out.push(rem as u8);
            }
            out.push(3 << 2);
            out.push(0x00);
            pos += mlen;
        }
    }

    // Standard LZO1X end-of-stream marker
    out.extend_from_slice(&[0x11, 0x00, 0x00]);
    out
}

/// Decode a `TLV14B1a` binary level into CelCraft `TlvCanvas` frames.
pub fn read_level(bytes: &[u8]) -> Result<ToonzLevel, TlvError> {
    if bytes.len() < HEADER_LEN + 4 {
        return Err(TlvError::InvalidBinaryData(format!(
            "TLV14B1a file too short ({} bytes)",
            bytes.len()
        )));
    }
    if &bytes[0..8] != TLV14B1A_MAGIC {
        return Err(TlvError::InvalidBinaryData(format!(
            "unknown TLV magic: {:?}",
            &bytes[0..8]
        )));
    }

    let width = read_u32_le(bytes, 52)?;
    let height = read_u32_le(bytes, 56)?;
    let frame_count = read_u32_le(bytes, 60)? as usize;
    let table_offset = read_u32_le(bytes, 64)? as usize;

    if width == 0 || height == 0 || width > 16384 || height > 16384 {
        return Err(TlvError::InvalidBinaryData(format!(
            "invalid TLV14B1a dimensions: {width}x{height}"
        )));
    }
    if &bytes[72..76] != COMP_TAG_LZO {
        return Err(TlvError::InvalidBinaryData(format!(
            "unsupported TLV14B1a compression tag: {:?}",
            &bytes[72..76]
        )));
    }

    let table_end = table_offset
        .checked_add(frame_count.saturating_mul(TABLE_ENTRY_LEN))
        .ok_or_else(|| TlvError::InvalidBinaryData("frame table offset overflow".into()))?;
    if table_end > bytes.len() {
        return Err(TlvError::InvalidBinaryData(format!(
            "frame offset table [{table_offset}..{table_end}] exceeds file size {}",
            bytes.len()
        )));
    }

    let mut frames = Vec::with_capacity(frame_count);
    let mut level_dpi_x = 120.0_f64;
    let mut level_dpi_y = 120.0_f64;

    for i in 0..frame_count {
        let eoff = table_offset + i * TABLE_ENTRY_LEN;
        let frame_num = read_u32_le(bytes, eoff)?;
        let letter_byte = bytes[eoff + 4];
        let letter = if letter_byte.is_ascii_alphabetic() {
            Some(letter_byte as char)
        } else {
            None
        };
        let rec_off = read_u32_le(bytes, eoff + 5)? as usize;
        let rec_size = read_u32_le(bytes, eoff + 9)? as usize;
        let rec_end = rec_off
            .checked_add(rec_size)
            .ok_or_else(|| TlvError::InvalidBinaryData("frame record offset overflow".into()))?;
        if rec_size < FRAME_HEADER_LEN + RASTER_SUBHEADER_LEN || rec_end > bytes.len() {
            return Err(TlvError::InvalidBinaryData(format!(
                "frame {frame_num} record [{rec_off}..{rec_end}] out of bounds"
            )));
        }

        let x0 = read_u32_le(bytes, rec_off)?;
        let y0 = read_u32_le(bytes, rec_off + 4)?;
        let sb_w = read_u32_le(bytes, rec_off + 8)?;
        let sb_h = read_u32_le(bytes, rec_off + 12)?;
        let comp_size = read_u32_le(bytes, rec_off + 16)? as usize;
        let dpi_x = read_f64_le(bytes, rec_off + 20)?;
        let dpi_y = read_f64_le(bytes, rec_off + 28)?;
        if i == 0 && dpi_x > 0.0 && dpi_y > 0.0 {
            level_dpi_x = dpi_x;
            level_dpi_y = dpi_y;
        }

        let mut canvas = TlvCanvas::new(width, height);
        if sb_w > 0 && sb_h > 0 {
            if comp_size < RASTER_SUBHEADER_LEN {
                return Err(TlvError::InvalidBinaryData(format!(
                    "frame {frame_num} compressed payload too small ({comp_size} bytes)"
                )));
            }
            let payload_start = rec_off + FRAME_HEADER_LEN + RASTER_SUBHEADER_LEN;
            let payload_end = rec_off + FRAME_HEADER_LEN + comp_size;
            if payload_end > bytes.len() {
                return Err(TlvError::InvalidBinaryData(format!(
                    "frame {frame_num} compressed payload [{payload_start}..{payload_end}] exceeds EOF"
                )));
            }

            let expected_bytes = (sb_w as usize)
                .checked_mul(sb_h as usize)
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| TlvError::InvalidBinaryData("savebox pixel size overflow".into()))?;
            let raw = lzo1x_decompress(&bytes[payload_start..payload_end], expected_bytes)?;
            if raw.len() != expected_bytes {
                return Err(TlvError::InvalidBinaryData(format!(
                    "frame {frame_num}: LZO1X decoded {} bytes, expected {expected_bytes}",
                    raw.len()
                )));
            }

            for sy in 0..sb_h {
                let dst_y = height
                    .saturating_sub(1)
                    .saturating_sub(y0.saturating_add(sy));
                if dst_y >= height {
                    continue;
                }
                for sx in 0..sb_w {
                    let dst_x = x0.saturating_add(sx);
                    if dst_x >= width {
                        continue;
                    }
                    let base = ((sy as usize) * (sb_w as usize) + (sx as usize)) * 4;
                    let word = u32::from_le_bytes([
                        raw[base],
                        raw[base + 1],
                        raw[base + 2],
                        raw[base + 3],
                    ]);
                    let tlv_tone = (word & 0xff) as u8;
                    let paint = ((word >> 8) & 0xfff) as u16;
                    let ink = ((word >> 20) & 0xfff) as u16;
                    // Invert tone polarity: TLV 0 = full ink, 255 = full paint;
                    // CelCraft PackedPixel 255 = full ink, 0 = full paint.
                    let cel_tone = 255u8.saturating_sub(tlv_tone);
                    if ink == 0 && paint == 0 && cel_tone == 0 {
                        continue;
                    }
                    let px = PackedPixel::new(ink, paint, cel_tone);
                    canvas.set_pixel(dst_x, dst_y, px)?;
                }
            }
        }

        frames.push(ToonzFrame {
            id: ToonzFrameId {
                number: frame_num,
                letter,
            },
            dpi_x,
            dpi_y,
            canvas,
        });
    }

    Ok(ToonzLevel {
        width,
        height,
        dpi_x: level_dpi_x,
        dpi_y: level_dpi_y,
        frames,
    })
}

/// Encode a `ToonzLevel` to a valid `TLV14B1a` LZO1X binary buffer.
pub fn write_level(level: &ToonzLevel) -> Result<Vec<u8>, TlvError> {
    if level.width == 0 || level.height == 0 {
        return Err(TlvError::InvalidBinaryData(
            "cannot write zero-sized TLV14B1a level".into(),
        ));
    }

    let mut out = Vec::new();
    // 72-byte header (offsets patched at the end)
    out.extend_from_slice(TLV14B1A_MAGIC);
    let mut gen = [0u8; 40];
    let tag = b"CelCraft 2.6 CM(f1)";
    gen[..tag.len()].copy_from_slice(tag);
    out.extend_from_slice(&gen);
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&level.width.to_le_bytes());
    out.extend_from_slice(&level.height.to_le_bytes());
    out.extend_from_slice(&(level.frames.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // frame_table_offset placeholder
    out.extend_from_slice(&0u32.to_le_bytes()); // icon_table_offset placeholder
    out.extend_from_slice(COMP_TAG_LZO);

    let mut table_entries: Vec<(u32, u8, u32, u32)> = Vec::with_capacity(level.frames.len());

    for frame in &level.frames {
        let rec_off = out.len() as u32;
        let w = level.width;
        let h = level.height;

        // Pack full canvas bottom-to-top in TLV bit layout.
        let mut raw = vec![0u8; (w as usize) * (h as usize) * 4];
        for sy in 0..h {
            let src_y = h - 1 - sy;
            for sx in 0..w {
                let px = frame
                    .canvas
                    .get_pixel(sx, src_y)
                    .unwrap_or(PackedPixel::EMPTY);
                let tlv_tone = 255u8.saturating_sub(px.ink_tone());
                let word = (u32::from(px.ink_style()) << 20)
                    | (u32::from(px.paint_style()) << 8)
                    | u32::from(tlv_tone);
                let base = ((sy as usize) * (w as usize) + (sx as usize)) * 4;
                raw[base..base + 4].copy_from_slice(&word.to_le_bytes());
            }
        }

        let lzo_bytes = lzo1x_encode_literals(&raw);
        let comp_size = (RASTER_SUBHEADER_LEN + lzo_bytes.len()) as u32;

        // 36-byte frame header
        out.extend_from_slice(&0u32.to_le_bytes()); // x0
        out.extend_from_slice(&0u32.to_le_bytes()); // y0
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(&comp_size.to_le_bytes());
        out.extend_from_slice(&frame.dpi_x.to_le_bytes());
        out.extend_from_slice(&frame.dpi_y.to_le_bytes());
        // 12-byte raster sub-header
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&lzo_bytes);

        let rec_size = (out.len() as u32) - rec_off;
        let letter_b = frame
            .id
            .letter
            .filter(char::is_ascii_alphabetic)
            .map(|c| c as u8)
            .unwrap_or(0);
        table_entries.push((frame.id.number, letter_b, rec_off, rec_size));
    }

    let frame_table_off = out.len() as u32;
    for &(num, letter_b, off, size) in &table_entries {
        out.extend_from_slice(&num.to_le_bytes());
        out.push(letter_b);
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
    }
    let icon_table_off = out.len() as u32;
    // Write matching thumbnail/icon offset table (frame_count * 13 bytes)
    // so readers that validate both tables before EOF succeed cleanly.
    for &(num, letter_b, off, size) in &table_entries {
        out.extend_from_slice(&num.to_le_bytes());
        out.push(letter_b);
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
    }
    // Patch table offsets in header
    out[64..68].copy_from_slice(&frame_table_off.to_le_bytes());
    out[68..72].copy_from_slice(&icon_table_off.to_le_bytes());

    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_file_with_an_unknown_magic() {
        let mut bad = vec![0u8; 128];
        bad[0..8].copy_from_slice(b"NOTATLV!");
        let err = read_level(&bad).unwrap_err();
        assert!(matches!(err, TlvError::InvalidBinaryData(_)));
    }

    #[test]
    fn reads_frame_table_of_a_two_frame_level() {
        let mut c1 = TlvCanvas::new(16, 12);
        c1.set_pixel(3, 2, PackedPixel::new(1, 0, 255)).unwrap();
        let mut c2 = TlvCanvas::new(16, 12);
        c2.set_pixel(10, 9, PackedPixel::new(2, 5, 128)).unwrap();

        let level = ToonzLevel {
            width: 16,
            height: 12,
            dpi_x: 150.0,
            dpi_y: 150.0,
            frames: vec![
                ToonzFrame {
                    id: ToonzFrameId {
                        number: 1,
                        letter: None,
                    },
                    dpi_x: 150.0,
                    dpi_y: 150.0,
                    canvas: c1,
                },
                ToonzFrame {
                    id: ToonzFrameId {
                        number: 12,
                        letter: Some('a'),
                    },
                    dpi_x: 150.0,
                    dpi_y: 150.0,
                    canvas: c2,
                },
            ],
        };

        let bytes = write_level(&level).unwrap();
        let decoded = read_level(&bytes).unwrap();
        assert_eq!(decoded.width, 16);
        assert_eq!(decoded.height, 12);
        assert_eq!(decoded.frames.len(), 2);
        assert_eq!(decoded.frames[0].id.label(), "1");
        assert_eq!(decoded.frames[1].id.label(), "12a");
        assert_eq!(
            decoded.frames[0].canvas.get_pixel(3, 2).unwrap(),
            PackedPixel::new(1, 0, 255)
        );
        assert_eq!(
            decoded.frames[1].canvas.get_pixel(10, 9).unwrap(),
            PackedPixel::new(2, 5, 128)
        );
    }

    #[test]
    fn ink_paint_and_tone_survive_decode() {
        let mut c = TlvCanvas::new(8, 8);
        let samples = [
            (0, 0, PackedPixel::new(1, 0, 255)),     // pure ink
            (1, 0, PackedPixel::new(0, 7, 0)),       // pure paint
            (2, 3, PackedPixel::new(12, 45, 180)),   // blended AA ink+paint
            (7, 7, PackedPixel::new(4095, 4095, 1)), // max 12-bit indices
        ];
        for &(x, y, px) in &samples {
            c.set_pixel(x, y, px).unwrap();
        }
        let level = ToonzLevel {
            width: 8,
            height: 8,
            dpi_x: 72.0,
            dpi_y: 72.0,
            frames: vec![ToonzFrame {
                id: ToonzFrameId {
                    number: 1,
                    letter: None,
                },
                dpi_x: 72.0,
                dpi_y: 72.0,
                canvas: c,
            }],
        };

        let encoded = write_level(&level).unwrap();
        let decoded = read_level(&encoded).unwrap();
        let out_canvas = &decoded.frames[0].canvas;
        for &(x, y, expected) in &samples {
            assert_eq!(out_canvas.get_pixel(x, y).unwrap(), expected);
        }
        assert_eq!(out_canvas.get_pixel(4, 4).unwrap(), PackedPixel::EMPTY);
    }

    #[test]
    fn lzo1x_decompresses_literal_and_backref_matches() {
        // First literal run of 4 bytes ("ABCD"): opcode = 17 + 4 = 21
        // Then M2 match copying 4 bytes from dist=4 -> opcode = (4 - 1) << 5 | ((4 - 1) & 7) << 2 = 0x6c, b2 = 0x00
        // Then EOF marker: 0x11 0x00 0x00
        let stream = [21u8, b'A', b'B', b'C', b'D', 0x6c, 0x00, 0x11, 0x00, 0x00];
        let out = lzo1x_decompress(&stream, 8).unwrap();
        assert_eq!(&out, b"ABCDABCD");
    }
}
