// The mist of the great waterfalls (timefly_landforms's waterfalls.rs): puffs of spray, each a square
// turned to the viewer, that rise from a fall's foot, spread, lean with the wind and thin out, over
// and over. The sun lights them from behind most strongly, and in the drops across from the sun
// stands a rainbow: at every point of the mist its colour depends only on the angle between the
// line of sight and the sun's rays, so the bow moves with the eye, as a real one does.

import bevy_pbr::render::mesh_functions::{get_world_from_local, mesh_position_local_to_world};
import bevy_pbr::render::mesh_view_bindings::{globals, lights, view};
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::noise::gradient_noise2;

struct MistLook {
    // x, y: the wind along +x and +z (m/s); z: how long a puff lives (s); w: how much of the
    // sun's light the drops scatter to every side.
    drift: vec4<f32>,
    // x: the main bow's strength against the sun's light; y: the second one's; z: the share of
    // the sky's light the mist gives back; w: how near the eye (m) a puff has thinned to half.
    bow: vec4<f32>,
    // x: 1 for splashes, which fly up and fall back as clouds of drops, 0 for mist, which drifts.
    splash: vec4<f32>,
}

// The drops across a splash.
const DROPS: f32 = 19.0;

// How much of a splash's cloud the drops cover at `corner` (-1 to 1 across it), `pixel` of those
// units to a pixel: each cell of a grid holds one drop, somewhere in it.
fn drops_at(corner: vec2<f32>, number: f32, pixel: f32) -> f32 {
    let q = corner * 0.5 * DROPS + 50.0 * number;
    let cell = floor(q);
    let h = vec3<f32>(
        gradient_noise2(vec2<i32>(cell), vec2<f32>(0.37, 0.61), 71u), gradient_noise2(vec2<i32>(cell), vec2<f32>(0.71, 0.29), 73u),
        gradient_noise2(vec2<i32>(cell), vec2<f32>(0.53, 0.47), 79u),
    );
    let at = 0.5 + 0.35 * clamp(h.xy * 2.0, vec2<f32>(-1.0), vec2<f32>(1.0));
    let edge = max(0.5 * DROPS * pixel, 0.03);
    // Few are large.
    let large = clamp(0.5 + h.z, 0.0, 1.0);
    let size = 0.05 + 0.24 * large * large * large;
    // A drop finer than a pixel is a pixel wide, and fainter.
    let seen = min(size / edge, 1.0);
    return seen * seen * (1.0 - smoothstep(max(size, edge) - edge, max(size, edge) + edge, length(q - cell - at)));
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: MistLook;

struct Puff {
    @builtin(instance_index) instance: u32,
    // Where it starts.
    @location(0) foot: vec3<f32>,
    // xz: the way the falling water pushes it out; y: how high it rises (m).
    @location(1) thrown: vec3<f32>,
    // The corner, -1 to 1.
    @location(2) corner: vec2<f32>,
    // x: its own number, 0 to 1; y: where in its life it is at time 0, 0 to 1.
    @location(3) own: vec2<f32>,
    // x, y: its radius (m) as it starts and as it ends; z: its opacity; w: how far out it goes (m).
    @location(5) shape: vec4<f32>,
}

struct Mist {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) corner: vec2<f32>,
    // x: opacity; y: its own number; z: where in its life it is.
    @location(2) state: vec3<f32>,
}

@vertex
fn vertex(v: Puff) -> Mist {
    // A puff's life is a whole part of the shader clock's hour.
    let life = fract(globals.time / look.drift.z + v.own.y);
    let spread = 1.0 - (1.0 - life) * (1.0 - life);
    // A splash is highest halfway through its life.
    let rise = mix(spread, 4.0 * life * (1.0 - life), look.splash.x);
    let radius = mix(v.shape.x, v.shape.y, spread);
    let wind = look.drift.xy * (look.drift.z * life * life);
    let local = v.foot
        + vec3<f32>(v.thrown.x * v.shape.w * spread + wind.x, v.thrown.y * rise, v.thrown.z * v.shape.w * spread + wind.y);
    let centre = mesh_position_local_to_world(get_world_from_local(v.instance), vec4<f32>(local, 1.0)).xyz;

    let ray = centre - view.world_position;
    let range = max(length(ray), 0.01);
    let forward = ray / range;
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)) + vec3<f32>(1e-4, 0.0, 0.0));
    let up = cross(right, forward);
    // A splash leaps up as a jet and comes down as a spreading cloud.
    let tall = mix(1.0, mix(1.8, 0.8, spread), look.splash.x);
    let world = centre + (right * v.corner.x / sqrt(tall) + up * v.corner.y * tall) * radius;

    var out: Mist;
    out.position = position_world_to_clip(world);
    out.world = world;
    out.corner = v.corner;
    let born = smoothstep(0.0, 0.12, life);
    let gone = 1.0 - smoothstep(0.35, 1.0, life);
    // Nothing solid meets the eye in the mist: a puff thins out as the eye comes near it.
    let near = range / (range + look.bow.w + radius);
    out.state = vec3<f32>(v.shape.z * born * gone * near * near, v.own.x, life);
    return out;
}

// A bow's colour where the angle from the point across from the sun is `angle` (degrees): red at
// `red`, violet at `violet`.
fn bow_at(angle: f32, red: f32, violet: f32) -> vec3<f32> {
    let t = (angle - red) / (violet - red);
    let band = vec3<f32>(0.16, 0.48, 0.80);
    let width = vec3<f32>(0.24, 0.24, 0.26);
    let d = (vec3<f32>(t) - band) / width;
    // Red shows again faintly within the violet.
    return exp(-d * d) + vec3<f32>(0.25, 0.0, 0.0) * exp(-pow((t - 0.95) / 0.18, 2.0));
}

@fragment
fn fragment(in: Mist) -> @location(0) vec4<f32> {
    let r = min(length(in.corner), 1.0);
    // Billows that turn slowly as the puff grows.
    let q = in.corner * (1.6 + 0.8 * in.state.y) + vec2<f32>(37.0 * in.state.y, 91.0 * in.state.y - 1.4 * in.state.z);
    let p = q * 2.7 + vec2<f32>(5.3, 1.7);
    let billows = 0.7 * gradient_noise2(vec2<i32>(floor(q)), fract(q), 41u)
        + 0.45 * gradient_noise2(vec2<i32>(floor(p)), fract(p), 43u);
    let body = (1.0 - r * r) * (1.0 - r * r);
    var alpha = clamp(body * in.state.x * (1.0 + 1.5 * billows), 0.0, 0.85);
    let pixel = max(fwidth(in.corner.x), fwidth(in.corner.y));
    if look.splash.x > 0.0 {
        // Drops round a core of white water that thins out.
        let f = p * 2.9 + vec2<f32>(11.7, 3.1);
        let lace = billows + 0.8 * gradient_noise2(vec2<i32>(floor(f)), fract(f), 47u);
        // Its edge is ragged, no circle.
        let ragged = clamp(r * (1.15 - 0.9 * lace), 0.0, 1.0);
        let cloud = (1.0 - ragged * ragged) * (1.0 - r * r);
        let core = 0.7 * smoothstep(0.2, 1.1, cloud * (1.3 - in.state.z) + 0.6 * lace) * sqrt(cloud);
        alpha = clamp(in.state.x * max(core, drops_at(in.corner, in.state.y, pixel) * sqrt(cloud)), 0.0, 0.95);
    }

    let sun = lights.directional_lights[0];
    let toward = normalize(in.world - view.world_position);
    let facing = dot(toward, sun.direction_to_light);
    // Drops send most of the light on past them, and a little back.
    let phase = look.drift.w + 0.9 * pow(max(facing, 0.0), 6.0) + 0.12 * max(-facing, 0.0);
    let up = clamp(8.0 * sun.direction_to_light.y, 0.0, 1.0);
    let sunlight = sun.color.rgb * up * view.exposure / 3.14159;
    let skylight = lights.ambient_color.rgb * view.exposure;
    let angle = degrees(acos(clamp(-facing, -1.0, 1.0)));
    let bow = look.bow.x * bow_at(angle, 42.6, 39.8) + look.bow.y * bow_at(angle, 50.0, 54.0);
    let colour = sunlight * (vec3<f32>(phase) + bow) + skylight * look.bow.z;

    var lit = pbr_input_new();
    lit.frag_coord = in.position;
    lit.world_position = vec4<f32>(in.world, 1.0);
    lit.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    return main_pass_post_lighting_processing(lit, vec4<f32>(colour, alpha));
}
