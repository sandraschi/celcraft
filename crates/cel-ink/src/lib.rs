//! Windows Ink pressure for the desktop pen.
//!
//! winit 0.30 calls `RegisterTouchWindow`. Windows then delivers `WM_TOUCH`,
//! and those packets have no pressure. MPP pressure arrives on `WM_POINTER`.
//! This crate unregisters touch promotion and subclasses the window so a pen
//! packet records normalized pressure. Every other workspace crate keeps
//! `forbid(unsafe_code)`.
//!
//! On non-Windows targets the functions are inert and strokes stay solid.

#![cfg_attr(not(windows), forbid(unsafe_code))]

use std::sync::atomic::{AtomicU32, AtomicU8, Ordering};

/// `0` no contact, `1..=1024` Win32 pen pressure.
static PEN_PRESSURE: AtomicU32 = AtomicU32::new(0);
/// `0` not attempted, `1` installed, `2` failed.
static INSTALL: AtomicU8 = AtomicU8::new(0);

/// Map a normalized force (`0.0..=1.0`) to ink coverage. Missing or feather
/// force stays solid so a mouse still draws a real line.
pub fn coverage_from_force(force: Option<f32>) -> u8 {
    match force {
        Some(force) if force > 0.02 => {
            let scaled = (force.clamp(0.0, 1.0) * 255.0).round();
            let tone = if scaled >= 255.0 { 255 } else { scaled as u8 };
            tone.max(32)
        }
        _ => 255,
    }
}

/// Brush radius from pen force. A mouse (`None`, or force at or below the feather
/// threshold) keeps the slider. Radius 0 stays one pixel. A pen on a wider brush
/// scales the slider and keeps at least one pixel of radius.
pub fn radius_from_force(slider: u32, force: Option<f32>) -> u32 {
    let Some(force) = force else {
        return slider;
    };
    if force <= 0.02 || slider == 0 {
        return slider;
    }
    let scaled = (slider as f32 * force.clamp(0.0, 1.0)).round() as u32;
    scaled.clamp(1, slider)
}

/// One-pole follow so a fast pointer sample does not chord across the cel.
///
/// `follow` is how far the point moves toward the target this sample. `0.42`
/// is the workstation default. The first sample (`prev` is `None`) sits on the target.
pub fn lazy_follow(prev: Option<(f32, f32)>, target_x: f32, target_y: f32, follow: f32) -> (f32, f32) {
    let Some((px, py)) = prev else {
        return (target_x, target_y);
    };
    let follow = follow.clamp(0.05, 1.0);
    (
        px + (target_x - px) * follow,
        py + (target_y - py) * follow,
    )
}

/// Latest pen pressure as `0.0..=1.0`. `None` when no pen is in contact.
pub fn pen_force() -> Option<f32> {
    match PEN_PRESSURE.load(Ordering::Relaxed) {
        pressure @ 1..=1024 => Some(pressure as f32 / 1024.0),
        _ => None,
    }
}

/// Unregister `WM_TOUCH` and subclass `hwnd` for `WM_POINTER` pen packets.
/// `hwnd == 0` does not latch, so the caller can retry once the window exists.
/// Later calls return the latched result.
pub fn install(hwnd: isize) -> bool {
    match INSTALL.load(Ordering::Acquire) {
        1 => return true,
        2 => return false,
        _ => {}
    }
    if hwnd == 0 {
        return false;
    }
    install_platform(hwnd)
}

#[cfg(windows)]
fn install_platform(hwnd: isize) -> bool {
    install_windows(hwnd)
}

#[cfg(not(windows))]
fn install_platform(hwnd: isize) -> bool {
    let _ = hwnd;
    INSTALL.store(2, Ordering::Release);
    false
}

#[cfg(windows)]
fn install_windows(hwnd: isize) -> bool {
    use windows_sys::Win32::UI::Input::Touch::UnregisterTouchWindow;
    use windows_sys::Win32::UI::Shell::SetWindowSubclass;

    let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
    // SAFETY: hwnd is the live eframe window. UnregisterTouchWindow is
    // idempotent. It switches the window from WM_TOUCH back to WM_POINTER.
    let unregistered = unsafe { UnregisterTouchWindow(hwnd) } != 0;
    // SAFETY: subclass runs on the window thread, records pen pressure, and
    // always forwards to DefSubclassProc so winit still sees the message.
    let subclassed = unsafe { SetWindowSubclass(hwnd, Some(pointer_subclass), 0xCE11, 0) } != 0;
    let ok = unregistered || subclassed;
    if !ok {
        eprintln!("cel-ink: pen pressure hook did not install");
    }
    INSTALL.store(if ok { 1 } else { 2 }, Ordering::Release);
    ok
}

#[cfg(windows)]
unsafe extern "system" fn pointer_subclass(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::Input::Pointer::{
        GetPointerPenInfo, POINTER_FLAG_CANCELED, POINTER_FLAG_DOWN, POINTER_FLAG_INCONTACT,
        POINTER_FLAG_UP, POINTER_PEN_INFO,
    };
    use windows_sys::Win32::UI::Shell::DefSubclassProc;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        PT_PEN, WM_POINTERDOWN, WM_POINTERUP, WM_POINTERUPDATE,
    };

    const PEN_MASK_PRESSURE: u32 = 1;

    if msg == WM_POINTERDOWN || msg == WM_POINTERUPDATE || msg == WM_POINTERUP {
        let pointer_id = (wparam & 0xFFFF) as u32;
        let mut info = std::mem::MaybeUninit::<POINTER_PEN_INFO>::uninit();
        // SAFETY: pointer_id comes from the WM_POINTER wParam. On success the
        // API writes a full POINTER_PEN_INFO.
        let wrote = unsafe { GetPointerPenInfo(pointer_id, info.as_mut_ptr()) } != 0;
        if wrote {
            let info = unsafe { info.assume_init() };
            let flags = info.pointerInfo.pointerFlags;
            let pen = info.pointerInfo.pointerType == PT_PEN;
            let contact = flags & (POINTER_FLAG_INCONTACT | POINTER_FLAG_DOWN) != 0;
            let lifted = flags & (POINTER_FLAG_UP | POINTER_FLAG_CANCELED) != 0;
            let pressure_valid = info.penMask & PEN_MASK_PRESSURE != 0;
            if pen && contact && !lifted && pressure_valid && (1..=1024).contains(&info.pressure) {
                PEN_PRESSURE.store(info.pressure, Ordering::Relaxed);
            } else if pen {
                PEN_PRESSURE.store(0, Ordering::Relaxed);
            }
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_and_feather_force_stay_solid() {
        assert_eq!(coverage_from_force(None), 255);
        assert_eq!(coverage_from_force(Some(0.0)), 255);
        assert_eq!(coverage_from_force(Some(0.02)), 255);
    }

    #[test]
    fn mid_pressure_scales_coverage() {
        assert_eq!(coverage_from_force(Some(0.5)), 128);
        assert_eq!(coverage_from_force(Some(1.0)), 255);
        assert!(coverage_from_force(Some(0.05)) >= 32);
        assert!(coverage_from_force(Some(0.05)) < 128);
    }

    #[test]
    fn pen_scales_radius_and_mouse_keeps_the_slider() {
        assert_eq!(radius_from_force(6, None), 6);
        assert_eq!(radius_from_force(6, Some(0.0)), 6);
        assert_eq!(radius_from_force(0, Some(0.4)), 0);
        assert_eq!(radius_from_force(6, Some(0.5)), 3);
        assert_eq!(radius_from_force(6, Some(0.05)), 1);
        assert_eq!(radius_from_force(6, Some(1.0)), 6);
    }

    #[test]
    fn lazy_follow_starts_on_the_pointer_and_then_lags() {
        assert_eq!(lazy_follow(None, 10.0, 4.0, 0.42), (10.0, 4.0));
        let next = lazy_follow(Some((0.0, 0.0)), 10.0, 0.0, 0.42);
        assert!((next.0 - 4.2).abs() < 0.001);
        assert!(next.0 < 10.0);
    }

    #[test]
    fn null_hwnd_does_not_latch() {
        assert!(!install(0));
        assert!(!install(0));
    }
}
