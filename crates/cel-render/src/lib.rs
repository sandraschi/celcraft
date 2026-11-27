//! cel-render: Evaluator Directed Acyclic Graph (DAG) and export pipeline.
//!
//! Evaluates compositing nodes, resolves 2.5D normal maps for rim lighting,
//! and defines delivery targets (pure-Rust OpenEXR 16F and ProRes 4444).
#![forbid(unsafe_code)]

pub mod exr_export;
pub mod gpu;
pub mod multiplane;
pub mod normal_map;
pub mod particles;
pub mod postfx;
pub mod prores;

pub use exr_export::export_openexr_16f;
pub use gpu::{composite_over, cpu_over, last_composite, Composite};
pub use multiplane::{
    apply_bokeh_blur, cpu_parallax_rgba, parallax_over_stack, parallax_rgba, MultiplaneCamera,
    MultiplaneLayer,
};
pub use normal_map::{
    apply_cel_lighting, compute_distance_field, synthesize_normal_map, SurfaceNormal,
};
pub use particles::{render_particles_over, ParticleConfig, ParticleKind};
pub use postfx::{
    apply_postfx_auto, apply_rim_light_rgba, blend_rgba, BlendMode, GradePreset, PostFxConfig,
    PostFxResult,
};
pub use prores::ProResPipeConfig;

use cel_tlv::ColorRgba;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    #[error("render graph cycle detected at node: {0}")]
    CycleDetected(String),
    #[error("missing input dependency: {0}")]
    MissingDependency(String),
    #[error("export failed: {0}")]
    ExportFailed(String),
}

/// Delivery export formats.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ExportFormat {
    /// Pure-Rust 16-bit float per channel OpenEXR with lossless ZIP compression.
    OpenExr16F,
    /// Apple ProRes 4444 10-bit raw (yuva444p10le) streamed via stdin pipe to FFmpeg.
    ProRes4444,
    /// Lossless 8-bit PNG sequence.
    PngSequence,
}

/// Evaluator Directed Acyclic Graph node.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum RenderNode {
    /// Layer raster compositing node
    LayerComposite {
        level_name: String,
        frame_idx: u32,
        opacity: f32,
        blend_mode: String,
    },
    /// Camera & multiplane parallax transform
    CameraTransform {
        pan_x: f32,
        pan_y: f32,
        zoom: f32,
        rotation_deg: f32,
    },
    /// 2.5D surface normal synthesis & rim lighting
    NormalLighting {
        enabled: bool,
        light_direction: [f32; 3],
        rim_color: ColorRgba,
        ambient_intensity: f32,
    },
    /// 3D Multiplane camera rig & depth of field
    MultiplaneRig {
        camera: MultiplaneCamera,
        layers: Vec<MultiplaneLayer>,
    },
}

/// A sequential or DAG composite recipe for rendering a single frame.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FrameRenderGraph {
    pub frame_number: u32,
    pub nodes: Vec<RenderNode>,
    pub output_format: Option<ExportFormat>,
}

impl FrameRenderGraph {
    pub fn new(frame_number: u32) -> Self {
        Self {
            frame_number,
            nodes: Vec::new(),
            output_format: Some(ExportFormat::PngSequence),
        }
    }

    pub fn add_node(&mut self, node: RenderNode) {
        self.nodes.push(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_graph_construction() {
        let mut graph = FrameRenderGraph::new(1);
        graph.add_node(RenderNode::LayerComposite {
            level_name: "Col_A".to_string(),
            frame_idx: 1,
            opacity: 1.0,
            blend_mode: "normal".to_string(),
        });
        graph.add_node(RenderNode::CameraTransform {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
            rotation_deg: 0.0,
        });

        assert_eq!(graph.nodes.len(), 2);
        assert_eq!(graph.output_format, Some(ExportFormat::PngSequence));
    }

    #[test]
    fn test_prores_config_and_yuva() {
        let config = ProResPipeConfig::default();
        let args = config.ffmpeg_command_args();
        assert!(args.contains(&"yuva444p10le".to_string()));
        assert!(args.contains(&"prores_ks".to_string()));

        let yuva = ProResPipeConfig::rgba_to_yuva10(ColorRgba::WHITE);
        // Pure white should have high Y and A
        assert!(yuva[0] > 900);
        assert_eq!(yuva[3], 1023);
    }
}
