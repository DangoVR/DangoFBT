//! WGSL for mesh, line, and floor pipelines, with `vs_main` and `fs_main` entry points.
//!
//! Group 0 binding 0 is the shared 80-byte camera uniform: the column-major
//! view-projection matrix, physical target width and height, and device scale factor.
//! Colors are linear; use an sRGB render target when presenting the result as sRGB.

/// Textured rigid surface with sky/ground, key/fill lighting, and texture emissive.
///
/// Supply position, normal and UV per vertex; model and inverse-transpose normal
/// columns, base RGBA, and emissive RGB/intensity per instance. Group 1 owns the
/// material texture and sampler. Flip front-face winding for mirrored instances.
pub const RIGID_MESH_WGSL: &str = r"
struct Camera {
    view_projection: mat4x4<f32>,
    viewport_px: vec2<f32>,
    scale_factor: f32,
    line_half_width: f32,
};

@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var base_texture: texture_2d<f32>;
@group(1) @binding(1) var base_sampler: sampler;

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) model_x: vec4<f32>,
    @location(4) model_y: vec4<f32>,
    @location(5) model_z: vec4<f32>,
    @location(6) model_t: vec4<f32>,
    @location(7) normal_x: vec3<f32>,
    @location(8) normal_y: vec3<f32>,
    @location(9) normal_z: vec3<f32>,
    @location(10) base: vec4<f32>,
    @location(11) emissive: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) @interpolate(flat) base: vec4<f32>,
    @location(3) @interpolate(flat) emissive: vec3<f32>,
};

@vertex
fn vs_main(input: VertexIn) -> VertexOut {
    let model = mat4x4<f32>(input.model_x, input.model_y, input.model_z, input.model_t);
    let normal_matrix = mat3x3<f32>(input.normal_x, input.normal_y, input.normal_z);
    var out: VertexOut;
    out.clip = camera.view_projection * (model * vec4<f32>(input.position, 1.0));
    out.normal = normalize(normal_matrix * input.normal);
    out.uv = input.uv;
    out.base = input.base;
    out.emissive = input.emissive.rgb * input.emissive.a;
    return out;
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let clamped = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = clamped * 12.92;
    let hi = 1.055 * pow(clamped, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, clamped <= vec3<f32>(0.0031308));
}

fn shade_rigid(input: VertexOut) -> vec4<f32> {
    let normal = normalize(input.normal);
    let sky = vec3<f32>(0.7379104, 0.7912979, 1.0);
    let ground = vec3<f32>(0.01444384, 0.01680738, 0.04231141);
    let hemisphere = mix(ground, sky, 0.5 + 0.5 * normal.y) * 2.2;
    let key = max(0.0, dot(normal, vec3<f32>(0.37139068, 0.74278135, 0.557086)));
    let fill = max(0.0, dot(normal, vec3<f32>(-0.8017837, 0.26726124, -0.5345225)));
    let fill_color = vec3<f32>(0.13013648, 0.05951124, 0.32314321);
    let lambert = (hemisphere + vec3<f32>(1.6 * key) + fill_color * (0.5 * fill)) * 0.31830989;
    let texture_color = textureSample(base_texture, base_sampler, input.uv);
    return vec4<f32>(texture_color.rgb * (lambert * input.base.rgb + input.emissive),
                     texture_color.a * input.base.a);
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    return shade_rigid(input);
}

@fragment
fn fs_main_srgb_premul(input: VertexOut) -> @location(0) vec4<f32> {
    let linear_rgba = shade_rigid(input);
    let a = clamp(linear_rgba.a, 0.0, 1.0);
    return vec4<f32>(linear_to_srgb(linear_rgba.rgb) * a, a);
}
";

/// Line segments with round antialiased ends.
///
/// Each instance supplies two positions, two linear RGBA colors and an overlay radius.
/// A zero radius selects scene depth and the camera's default stroke width.
/// A negative radius packs a solid overlay parallelogram as origin, U, color, V.
/// Draw six procedural vertices as a triangle list per instance, with alpha blending.
pub const LINE_SEGMENT_WGSL: &str = r"
struct Camera {
    view_projection: mat4x4<f32>,
    viewport_px: vec2<f32>,
    scale_factor: f32,
    line_half_width: f32,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct Line {
    @location(0) start: vec3<f32>,
    @location(1) end: vec3<f32>,
    @location(2) start_color: vec4<f32>,
    @location(3) end_color: vec4<f32>,
    @location(4) overlay_radius: f32,
};

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) @interpolate(linear) local_px: vec2<f32>,
    @location(1) @interpolate(flat) length_px: f32,
    @location(2) @interpolate(flat) start_color: vec4<f32>,
    @location(3) @interpolate(flat) end_color: vec4<f32>,
    @location(4) @interpolate(flat) half_w: f32,
};

@vertex
fn vs_main(line: Line, @builtin(vertex_index) vertex: u32) -> VertexOut {
    var out: VertexOut;
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0),
        vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0)
    );
    let corner = corners[vertex];
    if line.overlay_radius < 0.0 {
        let uv = corner * 0.5 + vec2<f32>(0.5);
        let point = line.start + uv.x * line.end + uv.y * line.end_color.xyz;
        out.clip = camera.view_projection * vec4<f32>(point, 1.0);
        // Keep near-plane intersections intact, just behind the outlines.
        out.clip.z *= 0.000001;
        out.start_color = line.start_color;
        out.half_w = -1.0;
        return out;
    }
    let start = camera.view_projection * vec4<f32>(line.start, 1.0);
    let end = camera.view_projection * vec4<f32>(line.end, 1.0);
    let plane_start = vec2<f32>(start.z, start.w - start.z);
    let plane_end = vec2<f32>(end.z, end.w - end.z);
    var lo = 0.0;
    var hi = 1.0;
    out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    for (var i = 0u; i < 2u; i += 1u) {
        let a = plane_start[i];
        let b = plane_end[i];
        if a < 0.0 {
            if b < 0.0 { return out; }
            lo = max(lo, a / (a - b));
        } else if b < 0.0 {
            hi = min(hi, a / (a - b));
        }
    }
    if hi < lo { return out; }
    let a = mix(start, end, lo);
    let b = mix(start, end, hi);
    let half_viewport = camera.viewport_px * 0.5;
    let displacement = (b.xy / b.w - a.xy / a.w) * half_viewport;
    let extent = length(displacement);
    var tangent = vec2<f32>(1.0, 0.0);
    if extent > 0.0001 { tangent = displacement / extent; }
    let perpendicular = vec2<f32>(-tangent.y, tangent.x);
    let overlay = line.overlay_radius > 0.0;
    out.half_w = select(max(camera.line_half_width, 0.5), line.overlay_radius, overlay) * camera.scale_factor;
    let cap_extent = out.half_w + 0.5;
    let xy_offset = (corner.x * tangent + corner.y * perpendicular) * cap_extent;
    let is_end = corner.x > 0.0;
    let end_clip = select(a, b, is_end);
    out.clip = vec4<f32>(end_clip.xy + xy_offset / half_viewport * end_clip.w, end_clip.zw);
    if overlay { out.clip.z = 0.0; }
    out.local_px = vec2<f32>(select(0.0, extent, is_end), 0.0) + corner * cap_extent;
    out.length_px = extent;
    out.start_color = mix(line.start_color, line.end_color, lo);
    out.end_color = mix(line.start_color, line.end_color, hi);
    return out;
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let clamped = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = clamped * 12.92;
    let hi = 1.055 * pow(clamped, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, clamped <= vec3<f32>(0.0031308));
}

fn shade_line(input: VertexOut) -> vec4<f32> {
    if input.half_w < 0.0 { return input.start_color; }
    let x = clamp(input.local_px.x, 0.0, input.length_px);
    let distance_px = length(vec2<f32>(input.local_px.x - x, input.local_px.y));
    let coverage = clamp(input.half_w + 0.5 - distance_px, 0.0, 1.0);
    if coverage == 0.0 { discard; }
    let weight = x / max(input.length_px, 0.0001);
    let color = mix(input.start_color, input.end_color, weight);
    return vec4<f32>(color.rgb, color.a * coverage);
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    return shade_line(input);
}

@fragment
fn fs_main_srgb_premul(input: VertexOut) -> @location(0) vec4<f32> {
    let linear_rgba = shade_line(input);
    let a = clamp(linear_rgba.a, 0.0, 1.0);
    return vec4<f32>(linear_to_srgb(linear_rgba.rgb) * a, a);
}
";

/// Procedural 6 m square floor with a circular fade and 0.5 m / 1 m grid spacing.
///
/// Group 1 binding 0 is the world-space floor center as two floats (X, Z). Draw
/// six vertices as a triangle list with alpha blending and depth writes disabled.
pub const RADIAL_GRID_WGSL: &str = r"
struct Camera {
    view_projection: mat4x4<f32>,
    viewport_px: vec2<f32>,
    scale_factor: f32,
    line_half_width: f32,
};

const RADIUS: f32 = 3.0;

@group(0) @binding(0) var<uniform> camera: Camera;
@group(1) @binding(0) var<uniform> center_xz: vec2<f32>;

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world_xz: vec2<f32>,
    @location(1) local_xz: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex: u32) -> VertexOut {
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, -1.0),
        vec2<f32>(1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 1.0)
    );
    var out: VertexOut;
    out.local_xz = corners[vertex] * RADIUS;
    out.world_xz = out.local_xz + center_xz;
    out.clip = camera.view_projection * vec4<f32>(out.world_xz.x, 0.0, out.world_xz.y, 1.0);
    return out;
}

fn grid(world_xz: vec2<f32>, spacing: f32, pixel_width: f32) -> f32 {
    let coord = world_xz / spacing;
    let distance_px = abs(fract(coord - 0.5) - 0.5) / max(fwidth(coord), vec2<f32>(1e-6));
    return 1.0 - min(min(distance_px.x, distance_px.y) / pixel_width, 1.0);
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let clamped = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    let lo = clamped * 12.92;
    let hi = 1.055 * pow(clamped, vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, clamped <= vec3<f32>(0.0031308));
}

fn shade_grid(input: VertexOut) -> vec4<f32> {
    let minor = grid(input.world_xz, 0.5, 1.45 * camera.scale_factor) * 0.82;
    let major = grid(input.world_xz, 1.0, 2.2 * camera.scale_factor);
    let distance_m = length(input.local_xz);
    if distance_m > RADIUS { discard; }
    let falloff = clamp(1.0 - distance_m / RADIUS, 0.0, 1.0);
    let horizon = pow(falloff, 1.2);
    let ground_glow = pow(falloff, 1.8) * 0.15;
    let center_glow = pow(clamp(1.0 - distance_m, 0.0, 1.0), 2.4) * 0.8;
    let ground = vec3<f32>(0.00699541, 0.02121901, 0.04666509);
    let grid_major = vec3<f32>(0.67244316, 0.83879901, 1.0);
    let color = mix(ground, grid_major, major) + vec3<f32>((minor + major) * 0.6);
    let line_alpha = max(minor * 0.28, major * 0.58);
    let alpha = max(ground_glow * 0.8 + line_alpha, center_glow * 0.25) * horizon;
    return vec4<f32>(color, min(alpha, 0.98));
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    return shade_grid(input);
}

@fragment
fn fs_main_srgb_premul(input: VertexOut) -> @location(0) vec4<f32> {
    let linear_rgba = shade_grid(input);
    let a = clamp(linear_rgba.a, 0.0, 1.0);
    return vec4<f32>(linear_to_srgb(linear_rgba.rgb) * a, a);
}
";
