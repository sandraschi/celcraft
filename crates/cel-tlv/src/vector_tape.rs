//! Dynamic Vector Tape: Non-destructive Bézier guide lines for fill containment.
#![forbid(unsafe_code)]

use crate::barrier::BarrierMask;
use serde::{Deserialize, Serialize};

/// Quadratic Bézier vector tape segment.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct VectorTapeSegment {
    pub p0: (f32, f32),
    pub p1: (f32, f32),
    pub p2: (f32, f32),
}

impl VectorTapeSegment {
    pub fn new(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> Self {
        Self { p0, p1, p2 }
    }

    /// Evaluate quadratic Bézier curve at parameter t in [0.0, 1.0].
    pub fn sample(&self, t: f32) -> (f32, f32) {
        let t = t.clamp(0.0, 1.0);
        let u = 1.0 - t;
        let x = u * u * self.p0.0 + 2.0 * u * t * self.p1.0 + t * t * self.p2.0;
        let y = u * u * self.p0.1 + 2.0 * u * t * self.p1.1 + t * t * self.p2.1;
        (x, y)
    }

    /// Rasterize this tape segment into a barrier mask using adaptive step sampling.
    pub fn rasterize_into(&self, mask: &mut BarrierMask, steps: usize) {
        let n = steps.max(10);
        let mut prev = self.sample(0.0);
        for i in 1..=n {
            let t = (i as f32) / (n as f32);
            let curr = self.sample(t);
            mask.draw_line(
                prev.0.round() as i32,
                prev.1.round() as i32,
                curr.0.round() as i32,
                curr.1.round() as i32,
            );
            prev = curr;
        }
    }
}
