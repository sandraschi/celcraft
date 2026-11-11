//! Anti-aliasing aware queue-based scanline flood fill engine.
#![forbid(unsafe_code)]

use crate::barrier::BarrierMask;
use crate::{TlvCanvas, TlvError};
use std::collections::VecDeque;

/// Execute a flood fill starting from (seed_x, seed_y) using paint_style.
///
/// Bleeds underneath semi-transparent line art (ink_tone < 180) to eliminate
/// white fringing, and halts upon solid ink cores (ink_tone >= 180) or virtual
/// barrier mask pixels.
pub fn flood_fill(
    canvas: &mut TlvCanvas,
    seed_x: u32,
    seed_y: u32,
    paint_style: u16,
    barrier_mask: Option<&BarrierMask>,
) -> Result<usize, TlvError> {
    let width = canvas.width();
    let height = canvas.height();

    let initial = canvas.get_pixel(seed_x, seed_y)?;
    let target_orig_style = initial.paint_style();

    // If already filled with this style, nothing to do
    if target_orig_style == paint_style {
        return Ok(0);
    }

    // If starting on a barrier or solid core line, do not fill
    if initial.ink_style() > 0 && initial.ink_tone() >= 180 {
        return Ok(0);
    }
    if let Some(mask) = barrier_mask {
        if mask.is_barrier(seed_x, seed_y) {
            return Ok(0);
        }
    }

    let mut queue = VecDeque::new();
    queue.push_back((seed_x, seed_y));

    let total = (width as usize).saturating_mul(height as usize);
    let mut visited = vec![false; total];

    let mut filled_count = 0;

    let can_fill = |c: &TlvCanvas, x: u32, y: u32, b_mask: Option<&BarrierMask>| -> bool {
        if let Some(mask) = b_mask {
            if mask.is_barrier(x, y) {
                return false;
            }
        }
        if let Ok(p) = c.get_pixel(x, y) {
            // Halts at solid core lines (ink_tone >= 180)
            if p.ink_style() > 0 && p.ink_tone() >= 180 {
                return false;
            }
            // Can fill if paint_style matches initial target
            p.paint_style() == target_orig_style
        } else {
            false
        }
    };

    while let Some((cx, cy)) = queue.pop_front() {
        let idx = (cy as usize)
            .saturating_mul(width as usize)
            .saturating_add(cx as usize);
        if idx >= visited.len() || visited.get(idx).copied().unwrap_or(true) {
            continue;
        }

        if !can_fill(canvas, cx, cy, barrier_mask) {
            continue;
        }

        // Expand left along scanline
        let mut left_x = cx;
        while left_x > 0 && can_fill(canvas, left_x.saturating_sub(1), cy, barrier_mask) {
            left_x = left_x.saturating_sub(1);
        }

        // Expand right along scanline
        let mut right_x = cx;
        while right_x.saturating_add(1) < width
            && can_fill(canvas, right_x.saturating_add(1), cy, barrier_mask)
        {
            right_x = right_x.saturating_add(1);
        }

        // Fill horizontal span [left_x ..= right_x]
        for x in left_x..=right_x {
            let span_idx = (cy as usize)
                .saturating_mul(width as usize)
                .saturating_add(x as usize);
            if let Some(v) = visited.get_mut(span_idx) {
                *v = true;
            }
            let _ = canvas.set_paint(x, cy, paint_style);
            filled_count += 1;

            // Check scanlines above and below
            if cy > 0 {
                let ny = cy.saturating_sub(1);
                let up_idx = (ny as usize)
                    .saturating_mul(width as usize)
                    .saturating_add(x as usize);
                if !visited.get(up_idx).copied().unwrap_or(true)
                    && can_fill(canvas, x, ny, barrier_mask)
                {
                    queue.push_back((x, ny));
                }
            }
            if cy.saturating_add(1) < height {
                let ny = cy.saturating_add(1);
                let down_idx = (ny as usize)
                    .saturating_mul(width as usize)
                    .saturating_add(x as usize);
                if !visited.get(down_idx).copied().unwrap_or(true)
                    && can_fill(canvas, x, ny, barrier_mask)
                {
                    queue.push_back((x, ny));
                }
            }
        }
    }

    Ok(filled_count)
}
