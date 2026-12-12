import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// Globe pixel scale or regional radius at 720p, opacity, Earth radius, regional fog end.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> style: vec4<f32>;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) centre: vec3<f32>,
    @location(2) glyph: vec2<f32>,
}

struct Marker {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) opacity: f32,
}

@vertex
fn vertex(v: Vertex) -> Marker {
    let corners = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    let corner = corners[u32(v.glyph.x)];
    var p = (get_world_from_local(v.instance) * vec4<f32>(v.centre, 1.0)).xyz;
    let eye = view.world_position;
    var opacity = style.y;
    if style.w == 0.0 {
        if dot(eye - p, p) <= 0.0 {
            return Marker(vec4<f32>(0.0, 0.0, -1.0, 1.0), corner, 0.0);
        }
        // Keep the geographic bearing, lifting the ink in front of exaggerated relief.
        p = mix(p, eye, 0.18);
    } else {
        // Follow the regional terrain's curvature and bias slightly clear of ground detail.
        let d = p.xz - eye.xz;
        p.y -= dot(d, d) / (2.0 * style.z);
        opacity *= 1.0 - smoothstep(0.4 * style.w, style.w, distance(p, eye));
        p = mix(p, eye, 0.008);
    }
    let clip = position_world_to_clip(p);
    let viewport = view.viewport.zw;
    var centre = clip.xy;
    var radius = style.x * min(viewport.x, viewport.y) / 720.0;
    if style.w == 0.0 {
        radius = 0.5 * v.glyph.y * style.x;
        if radius <= 0.5 && clip.w > 0.0 {
            // Keep a one-pixel site visible even when its centre falls between samples.
            let pixel = (0.5 * clip.xy / clip.w + 0.5) * viewport;
            centre = (2.0 * (floor(pixel) + 0.5) / viewport - 1.0) * clip.w;
        }
    }
    let offset = (2.0 * radius * clip.w) * corner / viewport;
    return Marker(vec4<f32>(centre + offset, clip.zw), corner, opacity);
}

@fragment
fn fragment(in: Marker) -> @location(0) vec4<f32> {
    let r = length(in.corner);
    let edge = clamp(fwidth(r), 0.001, 1.0);
    let coverage = 1.0 - smoothstep(1.0 - edge, 1.0, r);
    // Brick red (#AC3030 in sRGB), expressed in linear colour.
    return vec4<f32>(0.4125, 0.0296, 0.0296, in.opacity * coverage);
}
