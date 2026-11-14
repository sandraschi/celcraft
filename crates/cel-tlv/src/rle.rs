//! Run-length encoding of packed words, stored as standard base64.
//!
//! A run is 8 little-endian bytes: `count: u32`, `value: u32`.
//! Empty input encodes to an empty string.
#![forbid(unsafe_code)]

use crate::PackedPixel;

const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode packed pixels as one RLE stream.
pub fn rle_encode_packed(pixels: &[PackedPixel]) -> String {
    let mut bytes = Vec::new();
    let mut iter = pixels.iter();
    let Some(first) = iter.next() else {
        return String::new();
    };
    let mut run_val = first.to_u32();
    let mut run_len: u32 = 1;
    for px in iter {
        let value = px.to_u32();
        if value == run_val && run_len < u32::MAX {
            run_len = run_len.saturating_add(1);
        } else {
            push_run(&mut bytes, run_len, run_val);
            run_val = value;
            run_len = 1;
        }
    }
    push_run(&mut bytes, run_len, run_val);
    base64_encode(&bytes)
}

/// Encode raw `u32` words (used for RGBA plates packed as `r | g<<8 | b<<16 | a<<24`).
pub fn rle_encode_u32(words: &[u32]) -> String {
    let packed: Vec<PackedPixel> = words.iter().copied().map(PackedPixel).collect();
    rle_encode_packed(&packed)
}

/// Decode an RLE stream. `expected` is the number of words the caller requires.
pub fn rle_decode_u32(text: &str, expected: usize) -> Result<Vec<u32>, String> {
    if expected == 0 {
        return Ok(Vec::new());
    }
    let bytes = base64_decode(text)?;
    if bytes.len() % 8 != 0 {
        return Err("rle byte length is not a multiple of 8".into());
    }
    let mut out = Vec::with_capacity(expected);
    let mut i = 0;
    while i + 8 <= bytes.len() {
        let count = u32::from_le_bytes([
            *bytes.get(i).unwrap_or(&0),
            *bytes.get(i + 1).unwrap_or(&0),
            *bytes.get(i + 2).unwrap_or(&0),
            *bytes.get(i + 3).unwrap_or(&0),
        ]);
        let value = u32::from_le_bytes([
            *bytes.get(i + 4).unwrap_or(&0),
            *bytes.get(i + 5).unwrap_or(&0),
            *bytes.get(i + 6).unwrap_or(&0),
            *bytes.get(i + 7).unwrap_or(&0),
        ]);
        i += 8;
        if count == 0 {
            return Err("rle run count is zero".into());
        }
        let next = out.len().saturating_add(count as usize);
        if next > expected {
            return Err(format!("rle expands to {next} words, expected {expected}"));
        }
        out.extend(std::iter::repeat_n(value, count as usize));
    }
    if out.len() != expected {
        return Err(format!(
            "rle expanded to {} words, expected {expected}",
            out.len()
        ));
    }
    Ok(out)
}

/// Build a canvas from an RLE payload. `rle` may be empty when `width * height == 0`.
pub fn canvas_from_rle(width: u32, height: u32, rle: &str) -> Result<crate::TlvCanvas, String> {
    let expected = (width as usize).saturating_mul(height as usize);
    let words = if rle.is_empty() {
        if expected == 0 {
            Vec::new()
        } else {
            return Err("empty rle for a non-empty canvas".into());
        }
    } else {
        rle_decode_u32(rle, expected)?
    };
    let pixels = words.into_iter().map(PackedPixel).collect();
    Ok(crate::TlvCanvas::from_raw(width, height, pixels))
}

fn push_run(bytes: &mut Vec<u8>, count: u32, value: u32) {
    bytes.extend_from_slice(&count.to_le_bytes());
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        let b0 = data.get(i).copied().unwrap_or(0) as u32;
        let b1 = data.get(i + 1).copied().unwrap_or(0) as u32;
        let b2 = data.get(i + 2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        push_b64(&mut out, (n >> 18) as u8);
        push_b64(&mut out, ((n >> 12) & 0x3f) as u8);
        push_b64(&mut out, ((n >> 6) & 0x3f) as u8);
        push_b64(&mut out, (n & 0x3f) as u8);
        i += 3;
    }
    let rest = data.len() - i;
    if rest == 1 {
        let b0 = data.get(i).copied().unwrap_or(0) as u32;
        let n = b0 << 16;
        push_b64(&mut out, (n >> 18) as u8);
        push_b64(&mut out, ((n >> 12) & 0x3f) as u8);
        out.push('=');
        out.push('=');
    } else if rest == 2 {
        let b0 = data.get(i).copied().unwrap_or(0) as u32;
        let b1 = data.get(i + 1).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8);
        push_b64(&mut out, (n >> 18) as u8);
        push_b64(&mut out, ((n >> 12) & 0x3f) as u8);
        push_b64(&mut out, ((n >> 6) & 0x3f) as u8);
        out.push('=');
    }
    out
}

fn push_b64(out: &mut String, idx: u8) {
    let ch = ALPHA.get(idx as usize).copied().unwrap_or(b'A');
    out.push(ch as char);
}

fn base64_decode(text: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::new();
    for ch in text.chars() {
        if ch.is_ascii_whitespace() {
            continue;
        }
        if ch == '=' {
            vals.push(None);
            continue;
        }
        let idx = match ALPHA.iter().position(|c| *c as char == ch) {
            Some(i) => i as u8,
            None => return Err(format!("invalid base64 character {ch}")),
        };
        vals.push(Some(idx));
    }
    if vals.len() % 4 != 0 {
        return Err("base64 length is not a multiple of 4".into());
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= vals.len() {
        let a = vals.get(i).copied().unwrap_or(None);
        let b = vals.get(i + 1).copied().unwrap_or(None);
        let c = vals.get(i + 2).copied().unwrap_or(None);
        let d = vals.get(i + 3).copied().unwrap_or(None);
        let (Some(a), Some(b)) = (a, b) else {
            return Err("base64 group is missing data bytes".into());
        };
        out.push((a << 2) | (b >> 4));
        if let Some(c) = c {
            out.push(((b & 0x0f) << 4) | (c >> 2));
            if let Some(d) = d {
                out.push(((c & 0x03) << 6) | d);
            }
        }
        i += 4;
    }
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn rle_roundtrip_and_legacy_words() {
        let words = vec![0u32, 0, 0, 7, 7, 9];
        let text = rle_encode_u32(&words);
        let back = rle_decode_u32(&text, words.len()).expect("decode");
        assert_eq!(back, words);
        assert!(text.len() < 64);
    }
}
