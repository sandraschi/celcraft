//! Apple ProRes 4444 export streaming pipe protocol.
//!
//! Streams uncompressed 10-bit raw frames (yuva444p10le) straight into FFmpeg stdin.
#![forbid(unsafe_code)]

use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};

/// Configuration for ProRes 4444 stdin streaming pipe.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProResPipeConfig {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub output_path: String,
    pub profile: String,
}

impl Default for ProResPipeConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps: 24.0,
            output_path: "master_prores4444.mov".into(),
            profile: "4444".into(),
        }
    }
}

impl ProResPipeConfig {
    /// Generate the exact FFmpeg command string for reading raw 10-bit frames from stdin.
    pub fn ffmpeg_command_args(&self) -> Vec<String> {
        vec![
            "-y".into(),
            "-f".into(),
            "rawvideo".into(),
            "-pix_fmt".into(),
            "yuva444p10le".into(),
            "-s".into(),
            format!("{}x{}", self.width, self.height),
            "-r".into(),
            format!("{:.2}", self.fps),
            "-i".into(),
            "-".into(),
            "-c:v".into(),
            "prores_ks".into(),
            "-profile:v".into(),
            self.profile.clone(),
            "-pix_fmt".into(),
            "yuva444p10le".into(),
            self.output_path.clone(),
        ]
    }

    /// Pack an RGBA float color into a 10-bit YUVA tuple [Y, U, V, A] (values 0..1023).
    pub fn rgba_to_yuva10(color: ColorRgba) -> [u16; 4] {
        let r = color.r.clamp(0.0, 1.0);
        let g = color.g.clamp(0.0, 1.0);
        let b = color.b.clamp(0.0, 1.0);
        let a = color.a.clamp(0.0, 1.0);

        // Rec. 709 RGB to YUV matrix:
        // Y = 0.2126 * R + 0.7152 * G + 0.0722 * B
        // U = (B - Y) / 1.8556 + 0.5
        // V = (R - Y) / 1.5748 + 0.5
        let y_f = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let u_f = (b - y_f) / 1.8556 + 0.5;
        let v_f = (r - y_f) / 1.5748 + 0.5;

        let y10 = (y_f * 876.0 + 64.0).clamp(64.0, 940.0).round() as u16;
        let u10 = (u_f * 896.0 + 64.0).clamp(64.0, 960.0).round() as u16;
        let v10 = (v_f * 896.0 + 64.0).clamp(64.0, 960.0).round() as u16;
        let a10 = (a * 1023.0).clamp(0.0, 1023.0).round() as u16;

        [y10, u10, v10, a10]
    }
}
