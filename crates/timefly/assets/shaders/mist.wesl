// The mist of the great waterfalls (timefly_shell's waterfalls.rs): puffs of spray, each a square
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
    let rise = 1.0 - (1.0 - life) * (1.0 - life);
    let radius = mix(v.shape.x, v.shape.y, rise);
    let wind = look.drift.xy * (look.drift.z * life * life);
    let local = v.foot
        + vec3<f32>(v.thrown.x * v.shape.w * rise + wind.x, v.thrown.y * rise, v.thrown.z * v.shape.w * rise + wind.y);
    let centre = mesh_position_local_to_world(get_world_from_local(v.instance), vec4<f32>(local, 1.0)).xyz;

    let ray = centre - view.world_position;
    let range = max(length(ray), 0.01);
    let forward = ray / range;
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)) + vec3<f32>(1e-4, 0.0, 0.0));
    let up = cross(right, forward);
    let world = centre + (right * v.corner.x + up * v.corner.y) * radius;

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
    let r = length(in.corner);
    if r >= 1.0 {
        discard;
    }
    // Billows that turn slowly as the puff grows.
    let q = in.corner * (1.6 + 0.8 * in.state.y) + vec2<f32>(37.0 * in.state.y, 91.0 * in.state.y - 1.4 * in.state.z);
    let p = q * 2.7 + vec2<f32>(5.3, 1.7);
    let billows = 0.7 * gradient_noise2(vec2<i32>(floor(q)), fract(q), 41u)
        + 0.45 * gradient_noise2(vec2<i32>(floor(p)), fract(p), 43u);
    let body = (1.0 - r * r) * (1.0 - r * r);
    let alpha = clamp(body * in.state.x * (1.0 + 1.5 * billows), 0.0, 0.85);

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
