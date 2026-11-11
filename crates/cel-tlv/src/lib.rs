//! cel-tlv: Dual-channel indexed raster canvas (.tlv engine).
//!
//! Stores line ink and area paint independently within packed 32-bit words.
//! Preserves line fidelity regardless of paint fill states and allows instant
//! palette LUT re-coloring across thousands of frames.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum TlvError {
    #[error("coordinate out of bounds: ({x}, {y}) for canvas size {width}x{height}")]
    OutOfBounds {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    #[error("swatch index exceeds 12-bit maximum (4095): {0}")]
    InvalidSwatchIndex(u16),
}

/// Linear 32-bit float RGBA color (0.0 to 1.0).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct ColorRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl ColorRgba {
    pub const TRANSPARENT: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };

    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Linear interpolation between two colors: `a + (b - a) * t`
    pub fn lerp(from: Self, to: Self, t: f32) -> Self {
        let t_clamped = t.clamp(0.0, 1.0);
        Self {
            r: from.r + (to.r - from.r) * t_clamped,
            g: from.g + (to.g - from.g) * t_clamped,
            b: from.b + (to.b - from.b) * t_clamped,
            a: from.a + (to.a - from.a) * t_clamped,
        }
    }
}

/// Packed 32-bit dual-channel pixel word.
///
/// Bit layout:
/// - Bits  0..12 (12 bits): ink_style swatch index (0 = no line, 1..4095)
/// - Bits 12..24 (12 bits): paint_style swatch index (0 = transparent, 1..4095)
/// - Bits 24..32 ( 8 bits): ink_tone (anti-aliasing edge coverage alpha: 0..255)
///
/// Autogap barrier and region edit flags are managed via flag bits or transient masks.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub struct PackedPixel(pub u32);

impl PackedPixel {
    pub const INK_MASK: u32 = 0x0000_0FFF;
    pub const PAINT_MASK: u32 = 0x00FF_F000;
    pub const TONE_MASK: u32 = 0xFF00_0000;

    pub const EMPTY: Self = Self(0);

    /// Construct a new packed pixel.
    pub fn new(ink_style: u16, paint_style: u16, ink_tone: u8) -> Self {
        let ink = (ink_style as u32) & Self::INK_MASK;
        let paint = ((paint_style as u32) << 12) & Self::PAINT_MASK;
        let tone = ((ink_tone as u32) << 24) & Self::TONE_MASK;
        Self(ink | paint | tone)
    }

    /// Swatch index for line ink (0 = transparent / no stroke, 1..4095).
    #[inline]
    pub fn ink_style(&self) -> u16 {
        (self.0 & Self::INK_MASK) as u16
    }

    /// Swatch index for flood-filled paint (0 = transparent / unfilled, 1..4095).
    #[inline]
    pub fn paint_style(&self) -> u16 {
        ((self.0 & Self::PAINT_MASK) >> 12) as u16
    }

    /// Edge coverage alpha tone (0 = full paint bleed, 255 = solid ink core).
    #[inline]
    pub fn ink_tone(&self) -> u8 {
        ((self.0 & Self::TONE_MASK) >> 24) as u8
    }

    /// Update the ink style index.
    pub fn with_ink_style(&self, style: u16) -> Self {
        let clean = self.0 & !Self::INK_MASK;
        let ink = (style as u32) & Self::INK_MASK;
        Self(clean | ink)
    }

    /// Update the paint fill style index without altering line ink.
    pub fn with_paint_style(&self, style: u16) -> Self {
        let clean = self.0 & !Self::PAINT_MASK;
        let paint = ((style as u32) << 12) & Self::PAINT_MASK;
        Self(clean | paint)
    }

    /// Update edge coverage tone.
    pub fn with_ink_tone(&self, tone: u8) -> Self {
        let clean = self.0 & !Self::TONE_MASK;
        let tone_val = ((tone as u32) << 24) & Self::TONE_MASK;
        Self(clean | tone_val)
    }

    /// Composite final color using the Ink-Over-Paint equation:
    ///
    /// C_final = lerp(C_paint, C_ink, ink_tone / 255.0)
    pub fn composite(&self, ink_color: ColorRgba, paint_color: ColorRgba) -> ColorRgba {
        let has_ink = self.ink_style() > 0;
        let has_paint = self.paint_style() > 0;

        match (has_ink, has_paint) {
            (false, false) => ColorRgba::TRANSPARENT,
            (false, true) => paint_color,
            (true, false) => {
                let factor = (self.ink_tone() as f32) / 255.0;
                ColorRgba::new(ink_color.r, ink_color.g, ink_color.b, ink_color.a * factor)
            }
            (true, true) => {
                let factor = (self.ink_tone() as f32) / 255.0;
                ColorRgba::lerp(paint_color, ink_color, factor)
            }
        }
    }
}

/// Dual-channel raster canvas buffer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TlvCanvas {
    width: u32,
    height: u32,
    pixels: Vec<PackedPixel>,
}

impl TlvCanvas {
    /// Create a new empty canvas of given dimensions.
    pub fn new(width: u32, height: u32) -> Self {
        let total = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            pixels: vec![PackedPixel::EMPTY; total],
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixel_count(&self) -> usize {
        self.pixels.len()
    }

    pub fn pixels(&self) -> &[PackedPixel] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [PackedPixel] {
        &mut self.pixels
    }

    #[inline]
    fn index_of(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            let idx = (y as usize)
                .saturating_mul(self.width as usize)
                .saturating_add(x as usize);
            if idx < self.pixels.len() {
                return Some(idx);
            }
        }
        None
    }

    /// Read a pixel with bounds checking.
    pub fn get_pixel(&self, x: u32, y: u32) -> Result<PackedPixel, TlvError> {
        let idx = self.index_of(x, y).ok_or(TlvError::OutOfBounds {
            x,
            y,
            width: self.width,
            height: self.height,
        })?;
        match self.pixels.get(idx) {
            Some(p) => Ok(*p),
            None => Err(TlvError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            }),
        }
    }

    /// Write a pixel with bounds checking.
    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: PackedPixel) -> Result<(), TlvError> {
        let idx = self.index_of(x, y).ok_or(TlvError::OutOfBounds {
            x,
            y,
            width: self.width,
            height: self.height,
        })?;
        if let Some(target) = self.pixels.get_mut(idx) {
            *target = pixel;
            Ok(())
        } else {
            Err(TlvError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            })
        }
    }

    /// Repaint an area without altering line art.
    pub fn set_paint(&mut self, x: u32, y: u32, paint_style: u16) -> Result<(), TlvError> {
        let current = self.get_pixel(x, y)?;
        self.set_pixel(x, y, current.with_paint_style(paint_style))
    }

    /// Draw a line stroke without destroying underlying paint.
    pub fn set_ink(&mut self, x: u32, y: u32, ink_style: u16, tone: u8) -> Result<(), TlvError> {
        let current = self.get_pixel(x, y)?;
        self.set_pixel(x, y, current.with_ink_style(ink_style).with_ink_tone(tone))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pixel_pack_unpack() {
        let pixel = PackedPixel::new(42, 108, 200);
        assert_eq!(pixel.ink_style(), 42);
        assert_eq!(pixel.paint_style(), 108);
        assert_eq!(pixel.ink_tone(), 200);

        let max_pixel = PackedPixel::new(4095, 4095, 255);
        assert_eq!(max_pixel.ink_style(), 4095);
        assert_eq!(max_pixel.paint_style(), 4095);
        assert_eq!(max_pixel.ink_tone(), 255);
    }

    #[test]
    fn test_pixel_recolor_independence() {
        let original = PackedPixel::new(1, 2, 255);
        let repainted = original.with_paint_style(3);
        assert_eq!(repainted.ink_style(), 1);
        assert_eq!(repainted.paint_style(), 3);
        assert_eq!(repainted.ink_tone(), 255);
    }

    #[test]
    fn test_ink_over_paint_compositing() {
        let ink = ColorRgba::new(0.0, 0.0, 0.0, 1.0); // Black ink
        let paint = ColorRgba::new(1.0, 0.0, 0.0, 1.0); // Red paint

        // Solid ink core (tone = 255) -> pure ink
        let core_pixel = PackedPixel::new(1, 2, 255);
        let comp_core = core_pixel.composite(ink, paint);
        assert_eq!(comp_core, ink);

        // Solid paint only (tone = 0) -> pure paint
        let paint_pixel = PackedPixel::new(1, 2, 0);
        let comp_paint = paint_pixel.composite(ink, paint);
        assert_eq!(comp_paint, paint);

        // 50% anti-aliased edge -> 50% lerp
        let edge_pixel = PackedPixel::new(1, 2, 128);
        let comp_edge = edge_pixel.composite(ink, paint);
        let expected = ColorRgba::lerp(paint, ink, 128.0 / 255.0);
        assert!((comp_edge.r - expected.r).abs() < 1e-4);
        assert!((comp_edge.g - expected.g).abs() < 1e-4);
        assert!((comp_edge.b - expected.b).abs() < 1e-4);
    }

    #[test]
    fn test_canvas_bounds_safety() {
        let mut canvas = TlvCanvas::new(10, 10);
        assert!(canvas.get_pixel(0, 0).is_ok());
        assert!(canvas.get_pixel(9, 9).is_ok());
        assert!(canvas.get_pixel(10, 10).is_err());
        assert!(canvas.get_pixel(100, 100).is_err());

        let p = PackedPixel::new(5, 10, 180);
        assert!(canvas.set_pixel(2, 3, p).is_ok());
        let read = canvas.get_pixel(2, 3).unwrap_or(PackedPixel::EMPTY);
        assert_eq!(read, p);
    }
}
