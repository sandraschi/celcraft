//! GPU "over" composite. The integer blend matches the CPU path.
//! When no adapter is available the CPU buffer is returned instead.

use std::sync::Mutex;

const SHADER: &str = r#"
struct Params {
    count: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<storage, read> dst_px: array<u32>;
@group(0) @binding(1) var<storage, read> src_px: array<u32>;
@group(0) @binding(2) var<storage, read_write> out_px: array<u32>;
@group(0) @binding(3) var<uniform> params: Params;

fn chan(word: u32, shift: u32) -> u32 {
    return (word >> shift) & 0xffu;
}

@compute @workgroup_size(64)
fn over(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= params.count) {
        return;
    }
    let d = dst_px[i];
    let s = src_px[i];
    let a = chan(s, 24u);
    if (a == 0u) {
        out_px[i] = d;
        return;
    }
    let inv = 255u - a;
    let r = (chan(d, 0u) * inv + chan(s, 0u) * a) / 255u;
    let g = (chan(d, 8u) * inv + chan(s, 8u) * a) / 255u;
    let b = (chan(d, 16u) * inv + chan(s, 16u) * a) / 255u;
    out_px[i] = r | (g << 8u) | (b << 16u) | (255u << 24u);
}
"#;

/// Nearest-neighbour parallax. `Q` is 64 and must match `multiplane::PARALLAX_Q`.
const PARALLAX_SHADER: &str = r#"
struct Params {
    width: u32,
    height: u32,
    count: u32,
    center_x_q: i32,
    center_y_q: i32,
    pos_x_q: i32,
    pos_y_q: i32,
    inv_q: i32,
}

@group(0) @binding(0) var<storage, read> src_px: array<u32>;
@group(0) @binding(1) var<storage, read_write> out_px: array<u32>;
@group(0) @binding(2) var<uniform> params: Params;

@compute @workgroup_size(64)
fn parallax(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= params.count || params.width == 0u) {
        return;
    }
    let sx = i32(i % params.width);
    let sy = i32(i / params.width);
    let src_x_q = params.center_x_q + params.pos_x_q + (sx * 64 - params.center_x_q) * params.inv_q / 64;
    let src_y_q = params.center_y_q + params.pos_y_q + (sy * 64 - params.center_y_q) * params.inv_q / 64;
    if (src_x_q < 0 || src_y_q < 0) {
        out_px[i] = 0u;
        return;
    }
    let x = (src_x_q + 32) / 64;
    let y = (src_y_q + 32) / 64;
    if (x < 0 || y < 0 || x >= i32(params.width) || y >= i32(params.height)) {
        out_px[i] = 0u;
        return;
    }
    out_px[i] = src_px[u32(y) * params.width + u32(x)];
}
"#;

/// 3x3 Sobel normal-map synthesis from a distance field. Matches `normal_map::synthesize_normal_map`.
const NORMAL_SHADER: &str = r#"
struct Params {
    width: u32,
    height: u32,
    count: u32,
    factor: f32,
}

@group(0) @binding(0) var<storage, read> dist_in: array<f32>;
@group(0) @binding(1) var<storage, read_write> out_normals: array<vec4<f32>>;
@group(0) @binding(2) var<uniform> params: Params;

fn sample_d(x: u32, y: u32) -> f32 {
    return dist_in[y * params.width + x];
}

@compute @workgroup_size(64)
fn normal_map(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= params.count || params.width == 0u) {
        return;
    }
    let x = i % params.width;
    let y = i / params.width;
    if (x == 0u || y == 0u || x + 1u >= params.width || y + 1u >= params.height) {
        out_normals[i] = vec4<f32>(0.0, 0.0, 1.0, 0.0);
        return;
    }
    let gx = (sample_d(x + 1u, y - 1u) + 2.0 * sample_d(x + 1u, y) + sample_d(x + 1u, y + 1u))
        - (sample_d(x - 1u, y - 1u) + 2.0 * sample_d(x - 1u, y) + sample_d(x - 1u, y + 1u));
    let gy = (sample_d(x - 1u, y + 1u) + 2.0 * sample_d(x, y + 1u) + sample_d(x + 1u, y + 1u))
        - (sample_d(x - 1u, y - 1u) + 2.0 * sample_d(x, y - 1u) + sample_d(x + 1u, y - 1u));
    let nx = -gx * params.factor;
    let ny = -gy * params.factor;
    let nz_sq = 1.0 - (nx * nx + ny * ny);
    let nz = select(0.1, sqrt(nz_sq), nz_sq > 0.0);
    let len = sqrt(nx * nx + ny * ny + nz * nz);
    if (len > 1e-6) {
        out_normals[i] = vec4<f32>(nx / len, ny / len, nz / len, 0.0);
    } else {
        out_normals[i] = vec4<f32>(0.0, 0.0, 1.0, 0.0);
    }
}
"#;

/// Shinkai post-FX shader: radial sun shafts, color-grade LUT preset, and deterministic film grain.
const POSTFX_SHADER: &str = r#"
struct Params {
    width: u32,
    height: u32,
    count: u32,
    grade_id: u32,
    shafts: f32,
    sun_x: f32,
    sun_y: f32,
    grain: f32,
    sun_r: f32,
    sun_g: f32,
    sun_b: f32,
    frame: u32,
}

@group(0) @binding(0) var<storage, read> src_px: array<u32>;
@group(0) @binding(1) var<storage, read_write> out_px: array<u32>;
@group(0) @binding(2) var<uniform> params: Params;

fn chan_f(word: u32, shift: u32) -> f32 {
    return f32((word >> shift) & 0xffu) / 255.0;
}

@compute @workgroup_size(64)
fn postfx(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if (i >= params.count || params.width == 0u || params.height == 0u) {
        return;
    }
    let word = src_px[i];
    let x = i % params.width;
    let y = i / params.width;
    let u = (f32(x) + 0.5) / f32(params.width);
    let v = (f32(y) + 0.5) / f32(params.height);

    var r = chan_f(word, 0u);
    var g = chan_f(word, 8u);
    var b = chan_f(word, 16u);
    let a = (word >> 24u) & 0xffu;

    if (params.shafts > 0.001) {
        let dx = u - params.sun_x;
        let dy = v - params.sun_y;
        let dist = sqrt(dx * dx + dy * dy);
        let angle = atan2(dy, dx);
        let rays = 0.5 + 0.5 * sin(angle * 11.0) * cos(angle * 7.0 + 1.3);
        let fall = 1.0 - min(dist * 1.15, 1.0);
        let glow = params.shafts * fall * fall * (0.35 + 0.65 * rays) * 0.55;
        r = r + params.sun_r * glow;
        g = g + params.sun_g * glow;
        b = b + params.sun_b * glow;
    }

    let luma = clamp(0.299 * r + 0.587 * g + 0.114 * b, 0.0, 1.0);
    let shadow = 1.0 - luma;
    if (params.grade_id == 1u) {
        r = clamp(r * 1.08 + luma * 0.06 - shadow * 0.03, 0.0, 1.0);
        g = clamp(g * 1.02 + luma * 0.02, 0.0, 1.0);
        b = clamp(b * 0.94 + shadow * 0.10, 0.0, 1.0);
    } else if (params.grade_id == 2u) {
        r = clamp(r * 1.05 + luma * 0.07 + shadow * 0.03, 0.0, 1.0);
        g = clamp(g * 0.92 + luma * 0.02, 0.0, 1.0);
        b = clamp(b * 1.08 + shadow * 0.12, 0.0, 1.0);
    } else if (params.grade_id == 3u) {
        r = clamp(r * 1.03 + 0.01, 0.0, 1.0);
        g = clamp(g * 1.06 + 0.01, 0.0, 1.0);
        b = clamp(b * 0.97 + 0.01, 0.0, 1.0);
    } else if (params.grade_id == 4u) {
        r = clamp(r * 1.10 + luma * 0.04, 0.0, 1.0);
        g = clamp(g * 0.95 + shadow * 0.06, 0.0, 1.0);
        b = clamp(b * 1.12 + shadow * 0.08, 0.0, 1.0);
    }

    if (params.grain > 0.001) {
        let seed = i * 747796405u + params.frame * 2891336453u + 1u;
        let hash = ((seed >> ((seed >> 28u) + 4u)) ^ seed) * 277803737u;
        let hval = f32(hash ^ (hash >> 22u)) / 4294967295.0;
        let delta = (hval - 0.5) * params.grain;
        r = r + delta;
        g = g + delta;
        b = b + delta;
    }

    let ur = u32(round(clamp(r, 0.0, 1.0) * 255.0));
    let ug = u32(round(clamp(g, 0.0, 1.0) * 255.0));
    let ub = u32(round(clamp(b, 0.0, 1.0) * 255.0));
    out_px[i] = ur | (ug << 8u) | (ub << 16u) | (a << 24u);
}
"#;

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    over_pipeline: wgpu::ComputePipeline,
    over_layout: wgpu::BindGroupLayout,
    parallax_pipeline: wgpu::ComputePipeline,
    parallax_layout: wgpu::BindGroupLayout,
    normal_pipeline: wgpu::ComputePipeline,
    normal_layout: wgpu::BindGroupLayout,
    postfx_pipeline: wgpu::ComputePipeline,
    postfx_layout: wgpu::BindGroupLayout,
    name: String,
}

enum Slot {
    Ready(Gpu),
    Failed(String),
}

static GPU: Mutex<Option<Slot>> = Mutex::new(None);

std::thread_local! {
    static LAST: std::cell::RefCell<(String, String)> =
        const { std::cell::RefCell::new((String::new(), String::new())) };
}

/// Device used by the most recent [`composite_over`] on this thread.
pub fn last_composite() -> (String, String) {
    LAST.with(|slot| slot.borrow().clone())
}

/// Composite `src` over `dst`. Both are tightly packed RGBA8.
///
/// `device` is `gpu` or `cpu`. On `gpu`, `detail` is the adapter name.
pub struct Composite {
    pub pixels: Vec<u8>,
    pub device: String,
    pub detail: String,
}

pub fn composite_over(dst: &[u8], src: &[u8]) -> Composite {
    let cpu = cpu_over(dst, src);
    let result = match gpu_over(dst, src) {
        Ok((pixels, name)) => Composite {
            pixels,
            device: "gpu".into(),
            detail: name,
        },
        Err(reason) => Composite {
            pixels: cpu,
            device: "cpu".into(),
            detail: reason,
        },
    };
    LAST.with(|slot| {
        *slot.borrow_mut() = (result.device.clone(), result.detail.clone());
    });
    result
}

/// Same integer blend the GPU shader uses.
pub fn cpu_over(dst: &[u8], src: &[u8]) -> Vec<u8> {
    let mut out = dst.to_vec();
    for (slot, px) in out.chunks_mut(4).zip(src.chunks(4)) {
        let a = px.get(3).copied().unwrap_or(0) as u32;
        if a == 0 {
            continue;
        }
        let inv = 255 - a;
        let sr = px.first().copied().unwrap_or(0) as u32;
        let sg = px.get(1).copied().unwrap_or(0) as u32;
        let sb = px.get(2).copied().unwrap_or(0) as u32;
        if let Some(channel) = slot.first_mut() {
            *channel = ((*channel as u32 * inv + sr * a) / 255) as u8;
        }
        if let Some(channel) = slot.get_mut(1) {
            *channel = ((*channel as u32 * inv + sg * a) / 255) as u8;
        }
        if let Some(channel) = slot.get_mut(2) {
            *channel = ((*channel as u32 * inv + sb * a) / 255) as u8;
        }
        if let Some(channel) = slot.get_mut(3) {
            *channel = 255;
        }
    }
    out
}

fn gpu_over(dst: &[u8], src: &[u8]) -> Result<(Vec<u8>, String), String> {
    let pixels = dst.len().min(src.len()) / 4;
    if pixels == 0 {
        return Err("nothing to composite".into());
    }
    let guard = gpu_state()?;
    let Some(Slot::Ready(gpu)) = guard.as_ref() else {
        return Err("gpu slot was empty".into());
    };
    let dst_words = pack(dst, pixels);
    let src_words = pack(src, pixels);
    let byte_size = padded_bytes(pixels) as u64;
    let dst_buf = buffer_init(
        &gpu.device,
        &words_to_bytes(&dst_words),
        wgpu::BufferUsages::STORAGE,
    );
    let src_buf = buffer_init(
        &gpu.device,
        &words_to_bytes(&src_words),
        wgpu::BufferUsages::STORAGE,
    );
    let out_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-over-out"),
        size: byte_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut params = [0u8; 16];
    params[..4].copy_from_slice(&(pixels as u32).to_le_bytes());
    let param_buf = buffer_init(&gpu.device, &params, wgpu::BufferUsages::UNIFORM);
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("celcraft-over"),
        layout: &gpu.over_layout,
        entries: &[
            entry(0, &dst_buf),
            entry(1, &src_buf),
            entry(2, &out_buf),
            wgpu::BindGroupEntry {
                binding: 3,
                resource: param_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("celcraft-over"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("celcraft-over"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&gpu.over_pipeline);
        pass.set_bind_group(0, &bind, &[]);
        let groups = (pixels as u32).saturating_add(63) / 64;
        pass.dispatch_workgroups(groups.max(1), 1, 1);
    }
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-over-read"),
        size: byte_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, byte_size);
    gpu.queue.submit(Some(encoder.finish()));
    let (send, recv) = std::sync::mpsc::channel();
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|err| err.to_string())?;
    recv.recv()
        .map_err(|err| err.to_string())?
        .map_err(|err| err.to_string())?;
    let mapped = staging
        .slice(..)
        .get_mapped_range()
        .map_err(|err| err.to_string())?;
    let mut rgba = Vec::with_capacity(pixels.saturating_mul(4));
    for index in 0..pixels {
        let byte = index.saturating_mul(4);
        let word = u32::from_le_bytes([
            mapped.get(byte).copied().unwrap_or(0),
            mapped.get(byte + 1).copied().unwrap_or(0),
            mapped.get(byte + 2).copied().unwrap_or(0),
            mapped.get(byte + 3).copied().unwrap_or(0),
        ]);
        rgba.push((word & 0xff) as u8);
        rgba.push(((word >> 8) & 0xff) as u8);
        rgba.push(((word >> 16) & 0xff) as u8);
        rgba.push(((word >> 24) & 0xff) as u8);
    }
    drop(mapped);
    staging.unmap();
    if dst.len() > rgba.len() {
        rgba.extend_from_slice(&dst[rgba.len()..]);
    }
    Ok((rgba, gpu.name.clone()))
}

fn gpu_state() -> Result<std::sync::MutexGuard<'static, Option<Slot>>, String> {
    let mut slot = GPU.lock().map_err(|err| err.to_string())?;
    if slot.is_none() {
        *slot = Some(match open_gpu() {
            Ok(gpu) => Slot::Ready(gpu),
            Err(err) => Slot::Failed(err),
        });
    }
    match slot.as_ref() {
        Some(Slot::Failed(err)) => Err(err.clone()),
        Some(Slot::Ready(_)) => Ok(slot),
        None => Err("gpu slot was empty".into()),
    }
}

fn open_gpu() -> Result<Gpu, String> {
    let instance = std::panic::catch_unwind(wgpu::Instance::default)
        .map_err(|_| "wgpu instance failed to start".to_string())?;
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .map_err(|err| format!("no GPU adapter: {err}"))?;
    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("celcraft-composite"),
        ..Default::default()
    }))
    .map_err(|err| format!("GPU device request failed: {err}"))?;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("celcraft-over"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let over_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("celcraft-over"),
        entries: &[
            storage_entry(0, true),
            storage_entry(1, true),
            storage_entry(2, false),
            uniform_entry(3),
        ],
    });
    let over_pipeline = compute_pipeline(&device, "celcraft-over", &shader, "over", &over_layout);
    let parallax_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("celcraft-parallax"),
        source: wgpu::ShaderSource::Wgsl(PARALLAX_SHADER.into()),
    });
    let parallax_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("celcraft-parallax"),
        entries: &[
            storage_entry(0, true),
            storage_entry(1, false),
            uniform_entry(2),
        ],
    });
    let parallax_pipeline = compute_pipeline(
        &device,
        "celcraft-parallax",
        &parallax_shader,
        "parallax",
        &parallax_layout,
    );
    let normal_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("celcraft-normal-map"),
        source: wgpu::ShaderSource::Wgsl(NORMAL_SHADER.into()),
    });
    let normal_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("celcraft-normal-map"),
        entries: &[
            storage_entry(0, true),
            storage_entry(1, false),
            uniform_entry(2),
        ],
    });
    let normal_pipeline = compute_pipeline(
        &device,
        "celcraft-normal-map",
        &normal_shader,
        "normal_map",
        &normal_layout,
    );
    let postfx_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("celcraft-postfx"),
        source: wgpu::ShaderSource::Wgsl(POSTFX_SHADER.into()),
    });
    let postfx_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("celcraft-postfx"),
        entries: &[
            storage_entry(0, true),
            storage_entry(1, false),
            uniform_entry(2),
        ],
    });
    let postfx_pipeline = compute_pipeline(
        &device,
        "celcraft-postfx",
        &postfx_shader,
        "postfx",
        &postfx_layout,
    );
    Ok(Gpu {
        device,
        queue,
        over_pipeline,
        over_layout,
        parallax_pipeline,
        parallax_layout,
        normal_pipeline,
        normal_layout,
        postfx_pipeline,
        postfx_layout,
        name: format!("{} / {:?}", info.name, info.backend),
    })
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn compute_pipeline(
    device: &wgpu::Device,
    label: &str,
    module: &wgpu::ShaderModule,
    entry_point: &str,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::ComputePipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(label),
        layout: Some(&pipeline_layout),
        module,
        entry_point: Some(entry_point),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        cache: None,
    })
}

pub(crate) fn remember(device: &str, detail: &str) {
    LAST.with(|slot| {
        *slot.borrow_mut() = (device.to_string(), detail.to_string());
    });
}

pub(crate) struct ParallaxUniforms {
    pub width: u32,
    pub height: u32,
    pub center_x_q: i32,
    pub center_y_q: i32,
    pub pos_x_q: i32,
    pub pos_y_q: i32,
    pub inv_q: i32,
}

/// Nearest-neighbour resample. The fixed-point uniforms are computed by `multiplane`.
pub(crate) fn try_parallax(
    src: &[u8],
    uniforms: ParallaxUniforms,
) -> Result<(Vec<u8>, String), String> {
    let width = uniforms.width;
    let height = uniforms.height;
    let pixels = (width as usize).saturating_mul(height as usize);
    if pixels == 0 || width == 0 {
        return Err("nothing to resample".into());
    }
    let guard = gpu_state()?;
    let Some(Slot::Ready(gpu)) = guard.as_ref() else {
        return Err("gpu slot was empty".into());
    };
    let src_words = pack(src, pixels);
    let byte_size = padded_bytes(pixels) as u64;
    let src_buf = buffer_init(
        &gpu.device,
        &words_to_bytes(&src_words),
        wgpu::BufferUsages::STORAGE,
    );
    let out_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-parallax-out"),
        size: byte_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut params = [0u8; 32];
    params[0..4].copy_from_slice(&width.to_le_bytes());
    params[4..8].copy_from_slice(&height.to_le_bytes());
    params[8..12].copy_from_slice(&(pixels as u32).to_le_bytes());
    params[12..16].copy_from_slice(&uniforms.center_x_q.to_le_bytes());
    params[16..20].copy_from_slice(&uniforms.center_y_q.to_le_bytes());
    params[20..24].copy_from_slice(&uniforms.pos_x_q.to_le_bytes());
    params[24..28].copy_from_slice(&uniforms.pos_y_q.to_le_bytes());
    params[28..32].copy_from_slice(&uniforms.inv_q.to_le_bytes());
    let param_buf = buffer_init(&gpu.device, &params, wgpu::BufferUsages::UNIFORM);
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("celcraft-parallax"),
        layout: &gpu.parallax_layout,
        entries: &[
            entry(0, &src_buf),
            entry(1, &out_buf),
            wgpu::BindGroupEntry {
                binding: 2,
                resource: param_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("celcraft-parallax"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("celcraft-parallax"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&gpu.parallax_pipeline);
        pass.set_bind_group(0, &bind, &[]);
        let groups = (pixels as u32).saturating_add(63) / 64;
        pass.dispatch_workgroups(groups.max(1), 1, 1);
    }
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-parallax-read"),
        size: byte_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, byte_size);
    gpu.queue.submit(Some(encoder.finish()));
    let rgba = read_mapped(&gpu.device, &staging, pixels)?;
    Ok((rgba, gpu.name.clone()))
}

/// GPU 3x3 Sobel normal-map synthesis from a distance field.
pub(crate) fn try_normal_map(
    width: usize,
    height: usize,
    dist: &[f32],
    max_height: f32,
) -> Result<(Vec<crate::normal_map::SurfaceNormal>, String), String> {
    let pixels = width.saturating_mul(height);
    if pixels == 0 || width == 0 {
        return Err("nothing to synthesize".into());
    }
    let guard = gpu_state()?;
    let Some(Slot::Ready(gpu)) = guard.as_ref() else {
        return Err("gpu slot was empty".into());
    };
    let in_bytes_len = padded_bytes(pixels);
    let mut in_bytes = vec![0u8; in_bytes_len];
    for i in 0..pixels {
        let v = dist.get(i).copied().unwrap_or(0.0);
        let b = i.saturating_mul(4);
        if let Some(slot) = in_bytes.get_mut(b..b + 4) {
            slot.copy_from_slice(&v.to_le_bytes());
        }
    }
    let out_bytes_len = (pixels.saturating_mul(16).max(16)).div_ceil(256) * 256;
    let dist_buf = buffer_init(&gpu.device, &in_bytes, wgpu::BufferUsages::STORAGE);
    let out_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-normal-out"),
        size: out_bytes_len as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let factor = (1.0 / max_height.max(1.0)).min(1.0);
    let mut params = [0u8; 16];
    params[0..4].copy_from_slice(&(width as u32).to_le_bytes());
    params[4..8].copy_from_slice(&(height as u32).to_le_bytes());
    params[8..12].copy_from_slice(&(pixels as u32).to_le_bytes());
    params[12..16].copy_from_slice(&factor.to_le_bytes());
    let param_buf = buffer_init(&gpu.device, &params, wgpu::BufferUsages::UNIFORM);
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("celcraft-normal-map"),
        layout: &gpu.normal_layout,
        entries: &[
            entry(0, &dist_buf),
            entry(1, &out_buf),
            wgpu::BindGroupEntry {
                binding: 2,
                resource: param_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("celcraft-normal-map"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("celcraft-normal-map"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&gpu.normal_pipeline);
        pass.set_bind_group(0, &bind, &[]);
        let groups = (pixels as u32).saturating_add(63) / 64;
        pass.dispatch_workgroups(groups.max(1), 1, 1);
    }
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-normal-read"),
        size: out_bytes_len as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, out_bytes_len as u64);
    gpu.queue.submit(Some(encoder.finish()));

    let (send, recv) = std::sync::mpsc::channel();
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|err| err.to_string())?;
    recv.recv()
        .map_err(|err| err.to_string())?
        .map_err(|err| err.to_string())?;
    let mapped = staging
        .slice(..)
        .get_mapped_range()
        .map_err(|err| err.to_string())?;
    let mut normals = Vec::with_capacity(pixels);
    for i in 0..pixels {
        let base = i.saturating_mul(16);
        let read_f32 = |off: usize| -> f32 {
            f32::from_le_bytes([
                mapped.get(base + off).copied().unwrap_or(0),
                mapped.get(base + off + 1).copied().unwrap_or(0),
                mapped.get(base + off + 2).copied().unwrap_or(0),
                mapped.get(base + off + 3).copied().unwrap_or(0),
            ])
        };
        normals.push(crate::normal_map::SurfaceNormal {
            x: read_f32(0),
            y: read_f32(4),
            z: read_f32(8),
        });
    }
    drop(mapped);
    staging.unmap();
    Ok((normals, gpu.name.clone()))
}

/// GPU post-FX pass: radial sun shafts, color-grade LUT preset, and film grain.
pub(crate) fn try_postfx(
    src: &[u8],
    width: u32,
    height: u32,
    cfg: &crate::postfx::PostFxConfig,
    frame: u32,
) -> Result<(Vec<u8>, String), String> {
    let pixels = (width as usize).saturating_mul(height as usize);
    if pixels == 0 || width == 0 {
        return Err("nothing to post-process".into());
    }
    let guard = gpu_state()?;
    let Some(Slot::Ready(gpu)) = guard.as_ref() else {
        return Err("gpu slot was empty".into());
    };
    let src_words = pack(src, pixels);
    let byte_size = padded_bytes(pixels) as u64;
    let src_buf = buffer_init(
        &gpu.device,
        &words_to_bytes(&src_words),
        wgpu::BufferUsages::STORAGE,
    );
    let out_buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-postfx-out"),
        size: byte_size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let mut params = [0u8; 48];
    params[0..4].copy_from_slice(&width.to_le_bytes());
    params[4..8].copy_from_slice(&height.to_le_bytes());
    params[8..12].copy_from_slice(&(pixels as u32).to_le_bytes());
    params[12..16].copy_from_slice(&cfg.grade_preset.id().to_le_bytes());
    params[16..20].copy_from_slice(&cfg.sun_shafts.clamp(0.0, 1.0).to_le_bytes());
    params[20..24].copy_from_slice(&cfg.sun_x.to_le_bytes());
    params[24..28].copy_from_slice(&cfg.sun_y.to_le_bytes());
    params[28..32].copy_from_slice(&cfg.grain.clamp(0.0, 0.25).to_le_bytes());
    params[32..36].copy_from_slice(&cfg.sun_color[0].to_le_bytes());
    params[36..40].copy_from_slice(&cfg.sun_color[1].to_le_bytes());
    params[40..44].copy_from_slice(&cfg.sun_color[2].to_le_bytes());
    params[44..48].copy_from_slice(&frame.to_le_bytes());
    let param_buf = buffer_init(&gpu.device, &params, wgpu::BufferUsages::UNIFORM);
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("celcraft-postfx"),
        layout: &gpu.postfx_layout,
        entries: &[
            entry(0, &src_buf),
            entry(1, &out_buf),
            wgpu::BindGroupEntry {
                binding: 2,
                resource: param_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("celcraft-postfx"),
        });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("celcraft-postfx"),
            timestamp_writes: None,
        });
        pass.set_pipeline(&gpu.postfx_pipeline);
        pass.set_bind_group(0, &bind, &[]);
        let groups = (pixels as u32).saturating_add(63) / 64;
        pass.dispatch_workgroups(groups.max(1), 1, 1);
    }
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("celcraft-postfx-read"),
        size: byte_size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, byte_size);
    gpu.queue.submit(Some(encoder.finish()));
    let rgba = read_mapped(&gpu.device, &staging, pixels)?;
    Ok((rgba, gpu.name.clone()))
}

fn read_mapped(
    device: &wgpu::Device,
    staging: &wgpu::Buffer,
    pixels: usize,
) -> Result<Vec<u8>, String> {
    let (send, recv) = std::sync::mpsc::channel();
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = send.send(result);
        });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|err| err.to_string())?;
    recv.recv()
        .map_err(|err| err.to_string())?
        .map_err(|err| err.to_string())?;
    let mapped = staging
        .slice(..)
        .get_mapped_range()
        .map_err(|err| err.to_string())?;
    let mut rgba = Vec::with_capacity(pixels.saturating_mul(4));
    for index in 0..pixels {
        let byte = index.saturating_mul(4);
        let word = u32::from_le_bytes([
            mapped.get(byte).copied().unwrap_or(0),
            mapped.get(byte + 1).copied().unwrap_or(0),
            mapped.get(byte + 2).copied().unwrap_or(0),
            mapped.get(byte + 3).copied().unwrap_or(0),
        ]);
        rgba.push((word & 0xff) as u8);
        rgba.push(((word >> 8) & 0xff) as u8);
        rgba.push(((word >> 16) & 0xff) as u8);
        rgba.push(((word >> 24) & 0xff) as u8);
    }
    drop(mapped);
    staging.unmap();
    Ok(rgba)
}

fn storage_entry(binding: u32, read_only: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn buffer_init(device: &wgpu::Device, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    use wgpu::util::DeviceExt;
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("celcraft-over"),
        contents,
        usage,
    })
}

fn entry(binding: u32, buffer: &wgpu::Buffer) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: buffer.as_entire_binding(),
    }
}

fn pack(rgba: &[u8], pixels: usize) -> Vec<u32> {
    let padded = padded_bytes(pixels) / 4;
    let mut words = vec![0u32; padded];
    for index in 0..pixels {
        let byte = index.saturating_mul(4);
        let r = rgba.get(byte).copied().unwrap_or(0) as u32;
        let g = rgba.get(byte + 1).copied().unwrap_or(0) as u32;
        let b = rgba.get(byte + 2).copied().unwrap_or(0) as u32;
        let a = rgba.get(byte + 3).copied().unwrap_or(0) as u32;
        if let Some(slot) = words.get_mut(index) {
            *slot = r | (g << 8) | (b << 16) | (a << 24);
        }
    }
    words
}

fn words_to_bytes(words: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(words.len().saturating_mul(4));
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
    bytes
}

fn padded_bytes(pixels: usize) -> usize {
    let raw = pixels.saturating_mul(4).max(4);
    raw.div_ceil(256) * 256
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_over_matches_the_cpu_blend() {
        let dst = vec![10, 20, 30, 255, 1, 2, 3, 128, 9, 9, 9, 255];
        let src = vec![200, 0, 0, 128, 0, 0, 0, 0, 4, 5, 6, 255];
        let got = composite_over(&dst, &src);
        let cpu = cpu_over(&dst, &src);
        assert_eq!(got.pixels, cpu, "device {} ({})", got.device, got.detail);
        assert!(got.device == "gpu" || got.device == "cpu");
        assert!(!got.detail.is_empty());
    }
}
