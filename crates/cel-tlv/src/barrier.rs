//! Transient 1-bit barrier mask for autogap bridges and vector tape boundaries.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// 2D boolean mask indicating impermeable fill barriers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BarrierMask {
    pub width: u32,
    pub height: u32,
    bits: Vec<bool>,
}

impl BarrierMask {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width as usize).saturating_mul(height as usize);
        Self {
            width,
            height,
            bits: vec![false; size],
        }
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            let i = (y as usize)
                .saturating_mul(self.width as usize)
                .saturating_add(x as usize);
            if i < self.bits.len() {
                return Some(i);
            }
        }
        None
    }

    pub fn is_barrier(&self, x: u32, y: u32) -> bool {
        self.idx(x, y)
            .and_then(|i| self.bits.get(i).copied())
            .unwrap_or(true)
    }

    pub fn set_barrier(&mut self, x: u32, y: u32, is_barrier: bool) {
        if let Some(i) = self.idx(x, y) {
            if let Some(slot) = self.bits.get_mut(i) {
                *slot = is_barrier;
            }
        }
    }

    /// Rasterize a line segment using Bresenham's algorithm.
    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx - dy;

        let mut curr_x = x0;
        let mut curr_y = y0;

        loop {
            if curr_x >= 0 && curr_y >= 0 {
                self.set_barrier(curr_x as u32, curr_y as u32, true);
            }

            if curr_x == x1 && curr_y == y1 {
                break;
            }

            let e2 = err.saturating_mul(2);
            if e2 > -dy {
                err = err.saturating_sub(dy);
                curr_x = curr_x.saturating_add(sx);
            }
            if e2 < dx {
                err = err.saturating_add(dx);
                curr_y = curr_y.saturating_add(sy);
            }
        }
    }
}
