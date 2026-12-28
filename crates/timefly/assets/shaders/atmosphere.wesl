// Painterly atmosphere rim (spec §7.1, §9): a shell above the highest exaggerated terrain, its
// rim coloured from day (#9cc3e6) to terminator (#f4c58d) and faded on the night side. The auroras
// shine in it round both magnetic poles, where it is night (`aurora.wesl`).

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import package::aurora::{Aurora, aurora_jitter, aurora_light, aurora_phase, polar_cap};

struct GlobeParams {
    sun_dir: vec4<f32>,
    endpoint: vec4<f32>,
    // (radius km, exaggeration, ocean fallback m, ocean shell depth km); the shell radius is
    // radius * endpoint.w.
    shape: vec4<f32>,
    // x > 0.5: verification view; the atmosphere stays out of it.
    debug: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: GlobeParams;

// The auroras, in the globe's frame: its lengths are the Earth's radii.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> aurora: Aurora;

fn srgb(r: f32, g: f32, b: f32) -> vec3<f32> {
    let c = vec3<f32>(r, g, b) / 255.0;
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

struct ShellVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct ShellOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
}

@vertex
fn vertex(v: ShellVertex) -> ShellOut {
    var out: ShellOut;
    let radius = params.shape.x * params.endpoint.w;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let world = world_from_local * vec4<f32>(v.position * radius, 1.0);
    out.world = world.xyz;
    out.clip = position_world_to_clip(world.xyz);
    return out;
}

@fragment
fn fragment(in: ShellOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world);
    let v = normalize(view.world_position - in.world);
    let facing = clamp(dot(n, v), 0.0, 1.0);
    let rim = pow(1.0 - facing, 3.5);
    let sun = normalize(params.sun_dir.xyz);
    let day = dot(n, sun);
    let terminator = srgb(244.0, 197.0, 141.0); // #f4c58d
    let daylight = srgb(156.0, 195.0, 230.0);   // #9cc3e6
    let color = mix(terminator, daylight, smoothstep(0.0, 0.45, day));
    let lit = smoothstep(-0.3, 0.12, day);
    if params.debug.x > 0.5 {
        return vec4<f32>(0.0);
    }
    // Beyond the polar circles it is always night (`crate::night`): the shell darkens the ground
    // there, and its own rim.
    let cap = polar_cap(n);
    let veil = 0.72 * cap;
    let rim_alpha = clamp(rim * 1.1, 0.0, 0.9) * lit * (1.0 - 0.8 * cap);
    let alpha = 1.0 - (1.0 - rim_alpha) * (1.0 - veil);
    let eye = view.world_position / params.shape.x;
    let glow = aurora_light(aurora, eye, -v, sun, aurora_phase(globals.time),
        aurora_jitter(in.clip.xy));
    let night_air = vec3<f32>(0.006, 0.010, 0.026) * cap;
    return vec4<f32>(color * rim_alpha + night_air + glow, alpha);
}
