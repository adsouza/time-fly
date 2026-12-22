// The purple eye that beckons the fly into a building it may enter, and the arrow bouncing over
// it (landmarks/eyes.rs): two billboards of a steady size on screen, turned to the viewer. The
// mesh's tag says how strongly each shows.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag};
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct EyeLook {
    // x: the eye's half width (logical pixels at 720 lines) from afar, and y: near by; z: the
    // distances (m) where it starts to grow, and w: where it has grown.
    size: vec4<f32>,
    // x: the arrow's bounces a second; y: its turns through the spectrum a second; z: how
    // strongly both show, whatever their tags; w: unused.
    pace: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: EyeLook;

struct Vertex {
    @builtin(instance_index) instance: u32,
    // xy: the billboard's corner, -1 to 1; z: 0 for the eye, 1 for its arrow.
    @location(0) corner: vec3<f32>,
}

struct Billboard {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) @interpolate(flat) arrow: f32,
    @location(2) @interpolate(flat) shows: f32,
}

@vertex
fn vertex(v: Vertex) -> Billboard {
    let tag = get_tag(v.instance);
    let eye_shows = f32(tag & 255u) / 255.0;
    let arrow_shows = f32((tag >> 8u) & 255u) / 255.0;
    let is_arrow = v.corner.z > 0.5;
    let shows = look.pace.z * select(eye_shows, eye_shows * arrow_shows, is_arrow);
    if shows <= 0.002 {
        return Billboard(vec4<f32>(0.0, 0.0, -1.0, 1.0), v.corner.xy, v.corner.z, 0.0);
    }
    var p = get_world_from_local(v.instance)[3].xyz;
    let range_m = distance(p, view.world_position);
    // A little toward the viewer, clear of the wall it hangs before.
    p = mix(p, view.world_position, 0.008);
    let clip = position_world_to_clip(p);

    let grown = 1.0 - smoothstep(look.size.w, look.size.z, range_m);
    let viewport = view.viewport.zw;
    let pixel = min(viewport.x, viewport.y) / 720.0;
    let radius = mix(look.size.x, look.size.y, grown) * pixel;
    var offset = v.corner.xy * radius;
    if is_arrow {
        // Falling and rebounding, like a ball: quick at the foot, slow at the top.
        let bounce = abs(sin(3.14159265 * globals.time * look.pace.x));
        offset = v.corner.xy * radius * 0.8 + vec2<f32>(0.0, radius * (1.65 + 0.7 * bounce));
    }
    let at = clip.xy + 2.0 * clip.w * offset / viewport;
    return Billboard(vec4<f32>(at, clip.zw), v.corner.xy, v.corner.z, shows);
}

// A colour of the spectrum, `turn` of the way round it (linear).
fn spectrum(turn: f32) -> vec3<f32> {
    let k = fract(vec3<f32>(turn) + vec3<f32>(0.0, 2.0 / 3.0, 1.0 / 3.0));
    let s = clamp(abs(k * 6.0 - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
    return s * s;
}

// Below 0 inside the almond of an open eye, whose corners are at x = -1 and 1.
fn almond(p: vec2<f32>) -> f32 {
    // Two arcs of radius 1.25 meeting at the corners.
    let drop = 0.75;
    return length(vec2<f32>(p.x, abs(p.y) + drop)) - 1.25;
}

// Below 0 inside an arrow pointing down, its tip at y = -0.95.
fn arrow(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(abs(p.x), p.y);
    let head = max((q.x - (q.y + 0.95)) * 0.70710678, q.y + 0.1);
    // The shaft runs well into the head, so that no edge is drawn where they join.
    let shaft = max(q.x - 0.32, max(q.y - 0.9, -q.y - 0.5));
    return min(head, shaft);
}

@fragment
fn fragment(in: Billboard) -> @location(0) vec4<f32> {
    // Derivatives first, in uniform control flow (WebGPU takes them nowhere else).
    let px = max(fwidth(in.corner.x), 1e-4);
    let p = in.corner;
    let border = max(0.12, 1.4 * px);

    // The arrow: a colour of the spectrum, edged dark.
    let a = arrow(p);
    let a_ink = 1.0 - smoothstep(-px, 0.0, a);
    let a_fill = 1.0 - smoothstep(-border - 0.5 * px, -border + 0.5 * px, a);
    let hue = spectrum(globals.time * look.pace.y);
    let a_colour = mix(vec3<f32>(0.01, 0.01, 0.015), hue, a_fill);

    // The eye: a white almond edged in dark purple, with a purple iris and its pupil and glint.
    let e = almond(p);
    let e_ink = 1.0 - smoothstep(-px, 0.0, e);
    let e_fill = 1.0 - smoothstep(-border - 0.5 * px, -border + 0.5 * px, e);
    let r = length(p);
    let iris = 1.0 - smoothstep(0.40 - 0.5 * px, 0.40 + 0.5 * px, r);
    let pupil = 1.0 - smoothstep(0.17 - 0.5 * px, 0.17 + 0.5 * px, r);
    let glint = 1.0 - smoothstep(0.09 - 0.5 * px, 0.09 + 0.5 * px, length(p - vec2<f32>(0.14, 0.14)));
    var e_colour = mix(vec3<f32>(0.89, 0.83, 1.0), vec3<f32>(0.32, 0.035, 0.78), iris);
    e_colour = mix(e_colour, vec3<f32>(0.012, 0.0, 0.03), pupil);
    e_colour = mix(e_colour, vec3<f32>(1.0), glint);
    e_colour = mix(vec3<f32>(0.11, 0.008, 0.29), e_colour, e_fill);

    let is_arrow = in.arrow > 0.5;
    return vec4<f32>(
        select(e_colour, a_colour, is_arrow),
        in.shows * select(e_ink, a_ink, is_arrow),
    );
}
