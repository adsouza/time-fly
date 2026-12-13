import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

// Scale, opacity, Earth radius, regional fog end. Negative scale selects landmarks.
// On the globe its magnitude is the desired diameter in physical pixels.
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
        let range_m = distance(p, eye);
        opacity *= 1.0 - smoothstep(0.4 * style.w, style.w, range_m);
        if style.x < 0.0 {
            // The star gives way to the model at its own visibility distance.
            opacity *= smoothstep(v.glyph.y, 2.0 * v.glyph.y, range_m);
        }
        p = mix(p, eye, 0.008);
    }
    let clip = position_world_to_clip(p);
    let viewport = view.viewport.zw;
    var centre = clip.xy;
    var radius = abs(style.x) * min(viewport.x, viewport.y) / 720.0;
    if style.w == 0.0 {
        // Reserve a seven-pixel canvas for the growing asterisk. Keep its central
        // sample exactly on a pixel, including on high-DPI displays.
        radius = select(0.5 * v.glyph.y * style.x, 3.5, style.x < 0.0);
        if (radius <= 0.5 || style.x < 0.0) && clip.w > 0.0 {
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
    if style.x < 0.0 {
        let gold = vec3<f32>(1.0, 0.68, 0.055);
        if style.w == 0.0 {
            // Reveal the two outer rings of pixels and the upright cross as we dive.
            let cell = floor(abs(in.corner) * 3.5 + 0.5);
            let ring = max(cell.x, cell.y);
            let growth = (-style.x - 3.0) * 0.5;
            let diagonal = select(0.0, 1.0, cell.x == cell.y);
            let crossbar = select(0.0, min(growth, 1.0), min(cell.x, cell.y) == 0.0);
            let ink = max(diagonal, crossbar) * clamp(2.0 + growth - ring, 0.0, 1.0);
            return vec4<f32>(gold, in.opacity * ink);
        }

        // Fold into one half of an upright five-point star. Its straight edge
        // runs from the outer tip to the inner vertex at 36 degrees.
        let p = in.corner;
        let sector = 1.25663706;
        let angle = abs(fract(atan2(p.x, p.y) / sector + 0.5) - 0.5) * sector;
        let edge = length(p) * (cos(angle) + 3.077684 * sin(angle));
        let aa = clamp(fwidth(edge), 0.02, 0.36);
        let fill = 1.0 - smoothstep(0.73 - aa * 0.5, 0.73 + aa * 0.5, edge);
        let ink = 1.0 - smoothstep(1.0 - aa * 0.5, 1.0 + aa * 0.5, edge);
        return vec4<f32>(mix(vec3<f32>(0.095, 0.042, 0.006), gold, fill), in.opacity * ink);
    }
    let r = length(in.corner);
    let edge = clamp(fwidth(r), 0.001, 1.0);
    let coverage = 1.0 - smoothstep(1.0 - edge, 1.0, r);
    // Brick red (#AC3030 in sRGB), expressed in linear colour.
    return vec4<f32>(0.4125, 0.0296, 0.0296, in.opacity * coverage);
}
