// Instanced scatter in region worlds (rivers and lakes design §4.4, Task 9): boulders now,
// vegetation later. Each instance is a pooled entity sharing its shape's mesh and its kind's
// material, so Bevy draws every shape as one instanced batch; the entity's MeshTag carries the
// per-instance data (`ScatterInstance::tag_of` in scatter.rs):
//   tag = (wet × 255) << 24 | seed & 0xFFFFFF,
// with `wet` the share of the instance's height under the water (0 at the bottom, 1 at the top:
// meshes span y in [-1, 1]).
//
// Vertex: the instance's transform (render space: a set's transform is its anchor's place from
// the render origin, scatter.rs's `ScatterAnchor`), then the curvature drop d² / 2R for the
// horizontal distance d from the camera (as cdlod_vertex drops the terrain); the part above the waterline is pulled
// toward the camera along the view ray by the water's own pull (water.wesl), depth only, so the
// water, which wins ties by that pull, never hides a rock top standing above it. The scatter
// draws only in the main pass (no shadows, no prepass), so the view is the region camera.
//
// Fragment: the kind's colour from the terrain palette (look.texel), turned about the grey axis
// and brightened or darkened by the seed (look.colour.xy), darkened where wet (look.colour.z)
// below the waterline and over a band above it (look.colour.w), then Bevy's PBR lighting with
// the shade floored as the terrain's light ramp floors it (look.light.x), and fog. Near the
// camera the boulders' rock detail (M5 Task 12a, natural.wesl, bindings 105 and 106) multiplies
// the colour, its normal tilts the facets and its roughness replaces theirs: projected along the
// mesh's own three axes at its size (so it rides with the rock and never swims), offset by the
// seed, so each rock differs; gone past NATURAL_RANGE_M of pixel footprint.
//
// Foam collars (look.texel.z == SCATTER_MODE_FOAM, Task 11c): a flat quad at the water level,
// its local +z downstream, in boulder radii; the tag's top byte is the drawn rock's radius at the
// waterline as a share of its radius (0 for a rock just under the water), its next byte the V
// wake's length as a share of look.colour.w radii, the next its flow's speed (COLLAR_SPEED_STEP
// steps) and the low byte the seed. The vertex stage pulls every vertex by the water's pull plus
// look.pull.w, so the water at its level never hides it. The fragment (fix round 5, "softer,
// whiter wakes", animated) shapes it by `collar_shape`: round a rock through the surface, foam
// piled on its upstream face (the pillow), a V of two arms trailing downstream as long as its
// wake, and churn behind it; over a rock just under the surface, a boil just downstream of it,
// dimmer (look.light.y). The shapes stay put but pulse (`collar_pulses`: the pillow surges, the
// wake breathes, a boil blooms), while the foam inside them (`collar_foam`, streaks 4:1 along the
// flow) is carried downstream at the water's speed. Its coverage (`collar_coverage`, soft at the
// edges, broken by the streaks) is written as a dithered sample mask: the material stays
// alpha-masked (no sorting) and drawn after the opaque pass. It is clipped where the region draws
// no water (the water's own `blended_water` over the same textures), and thins out where a
// radius shrinks to a few pixels. Its colour is the water's white water (look.colour.rgb), lit
// as the water's foam is (rough, the water's reflectance), with the boulders' shade floor.
//
// Spray: the collar's mesh also holds quads over the flat one, a drop each (`foam_collar_mesh`):
// within SPRAY_FADE_M of the camera the water bursts on a breaking rock's upstream face and
// throws them up and round it, each placed on its flight by the clock (`spray_vertex`), as the
// streams' own splashes are (water.wesl). They fall in the water behind the rock's shoulders.
//
// Field boulders (look.texel.z == SCATTER_MODE_FIELD, M4 Task 10): solid and never wet; the tag
// is `plant_tag`'s (biome << 27 | era << 24 | seed), and the colour the palette's rock texel
// (biome × 3 + look.texel.x, era). The vertex stage takes the instance's fade at its origin
// (`field_fade`): it dithers out before the terrain's distance metric (cdlod's, the camera's
// height above the ground under it as the vertical term) reaches a LOD whose ground may lie
// lower than the boulder is seated for, and inside the cap distance. Their pools crossfade their
// LODs by Bevy's visibility-range dither (VISIBILITY_RANGE_DITHER), applied first.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag, mesh_normal_local_to_world};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::mesh_view_bindings::{view, globals, lights};
import package::noise::gradient_noise3;
import package::terrain_cdlod::{blended_water_from, origin_local, to_local};
import package::terrain_table::terrain_params;
import package::waves::TAU;
import package::stream::{
    HALF_GRAVITY_MPS2, flow_jitter, froth_cover, froth_weights, splash_path, splash_rise, splash_spatter, splash_unit,
    stream_froth,
};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import package::daylight::daylight_share;
import package::natural::{natural_fade, natural_lod, natural_triplanar};

// `WATER_NEAR_PULL` in water.rs: near the eye the water's constant pull is this share of the
// view distance (water.wesl), so a rock's pull matches it there too.
const WATER_NEAR_PULL: f32 = 0.02;

// `ScatterLook` in scatter.rs.
struct ScatterLook {
    // xy: the palette texel of the kind's colour; z: the mode (SCATTER_MODE_*); w: 1 for floating ice.
    texel: vec4<u32>,
    // Solid: x: hue jitter (± radians); y: value jitter (± share); z: wet darkening (share); w:
    // the wet band above the waterline (share of the height). Foam: rgb: its colour (linear);
    // w: the longest wake (radii), which the tag's wake byte is a share of.
    colour: vec4<f32>,
    // x: the water's constant pull (m); y: its share of the view distance; z: Earth radius (m);
    // w: foam only, the extra pull (m) in front of the water.
    pull: vec4<f32>,
    // x: the least light (exposure applied) a surface shows: the terrain ramp's shade floor;
    // y: foam only, a boil's shade.
    light: vec4<f32>,
    // Field boulders only: x the share of a reach the fade spans (inside it); y the cap
    // distance (m, along the ground); z the cap's band (share, inside it).
    field: vec4<f32>,
    // Field boulders: the radii (m) from which a boulder is drawn out to LOD 2, 4 and 6 (xyz)...
    reach_radius: vec4<f32>,
    // ...and the morph starts (m) of LODs 0, 2, 4 and 6.
    reach_m: vec4<f32>,
}

// `SCATTER_MODE_FOAM` and `SCATTER_MODE_FIELD` in scatter.rs.
const SCATTER_MODE_FOAM: u32 = 1u;
const SCATTER_MODE_FIELD: u32 = 2u;

@group(constants::MATERIAL_BIND_GROUP) @binding(102) var palette: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> look: ScatterLook;
// The region's terrain buffer and water textures, as the water's material binds them: a collar
// draws only where the water does.
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var inner_water: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var apron_water: texture_2d<u32>;
// The natural surfaces' generated textures (M5 Task 12a, `textures.rs`).
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var natural_textures: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var natural_sampler: sampler;

// The boulders' rock in the shared array (`Natural::BoulderRock.detail_layer()` in textures.rs).
const NATURAL_BOULDER_ROCK: u32 = 12u;
// The rock's texture repeats every this many metres on a boulder.
const NATURAL_ROCK_TILE_M: f32 = 1.2;
// The detail is whole below the first pixel footprint (m) and gone above the second.
const NATURAL_RANGE_M = vec2<f32>(0.05, 0.15);

// `COLLAR_SPEED_STEP` in boulders.rs: a collar's tag holds its flow's speed in these steps (m/s).
const COLLAR_SPEED_STEP: f32 = 0.05;
// `COLLAR_SAMPLES` in boulders.rs: a collar's coverage is dithered over this many samples (the
// region camera's MSAA; with fewer, the extra bits are ignored).
@if(!TABLE_TEXTURES)
const COLLAR_SAMPLES: u32 = 4u;
// WebGL2 has no sample masks: a fragment covers its whole pixel or none of it.
@if(TABLE_TEXTURES)
const COLLAR_SAMPLES: u32 = 1u;

// `SPRAY_DROPS`, `SPRAY_BURST` and `SPRAY_STEP` in boulders.rs: a collar's drops, how many burst
// together, and the height (radii) in the mesh that tells one drop's quad from the next.
const SPRAY_BURST: u32 = 8u;
const SPRAY_STEP: f32 = 0.1;
// Every this many drops of a burst is a puff of mist instead.
const SPRAY_MIST: u32 = 3u;
// Spray thins out over these distances (m) from the camera.
const SPRAY_FADE_M: vec2<f32> = vec2<f32>(140.0, 220.0);
// Drops fly no higher than this many radii over their rock's waterline: the mesh's bounds.
const SPRAY_TOP_RADII: f32 = 3.0;
// The least and the longest time (s) between two bursts.
const SPRAY_PERIOD_S: vec2<f32> = vec2<f32>(0.8, 1.3);
// Where the river's own surface moves (`SHEET_FADE_AGL_M` in stream.rs, by distance), a collar
// rides this much higher and is pulled this much nearer (m), over most of the chop.
const COLLAR_RIDE_M: vec2<f32> = vec2<f32>(30.0, 55.0);
const COLLAR_LIFT_M: f32 = 0.1;
const COLLAR_NEAR_PULL_M: f32 = 0.25;

// The fragment's output: the colour, and the samples it covers (a collar's coverage).
struct ScatterFragmentOutput {
    @location(0) color: vec4<f32>,
    @if(!TABLE_TEXTURES)
    @builtin(sample_mask) mask: u32,
}

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
}

struct ScatterVertexOutput {
    @builtin(position) position: vec4<f32>,
    // The dropped surface point (before the depth pull).
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    // The height within the instance: 0 at its bottom, 1 at its top. 2 on a drop of spray, 3 and
    // its seed on a puff of mist.
    @location(2) height: f32,
    @location(3) @interpolate(flat) instance_index: u32,
    // The mesh's own xz (a collar's: radii across and downstream).
    @location(4) local: vec2<f32>,
    // The instance's scale (a collar's: its boulder's radius, m).
    @location(5) @interpolate(flat) scale: f32,
    // How much of the instance shows (1 but for field boulders and capped looks, `field_fade`).
    @location(6) @interpolate(flat) fade: f32,
    @if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
    // The mesh's own position times the instance's scale (m), and its own normal: the rock
    // detail's frame.
    @location(8) object: vec3<f32>,
    @location(9) object_normal: vec3<f32>,
}

// A 32-bit integer hash (PCG's output permutation), for the seed's jitter.
fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A hash of `seed` as a value in [-1, 1].
fn signed_unit(seed: u32) -> f32 {
    return f32(pcg(seed) >> 8u) / 8388607.5 - 1.0;
}

// `field_fade` in boulders.rs: how much of a field boulder of radius `radius` (m) whose origin
// is at `origin` shows, for the camera at `camera` over ground `ground` (render space, m):
// whole until its reach's band, `reach × (1 - field.x)`, out to its reach in the terrain's
// distance metric (the LOD it may be drawn to, by its radius, less the radius), times the cap's
// fade along the ground.
fn field_fade(
    field: vec4<f32>,
    reach_radius: vec4<f32>,
    reach_m: vec4<f32>,
    origin: vec3<f32>,
    camera: vec3<f32>,
    ground: f32,
    radius: f32,
) -> f32 {
    var lod_reach = reach_m.x;
    if radius >= reach_radius.x {
        lod_reach = reach_m.y;
    }
    if radius >= reach_radius.y {
        lod_reach = reach_m.z;
    }
    if radius >= reach_radius.z {
        lod_reach = reach_m.w;
    }
    let reach = lod_reach - radius;
    let dx = origin.x - camera.x;
    let dz = origin.z - camera.z;
    let cy = max(camera.y - ground, 0.0);
    let metric = sqrt((dx * dx + cy * cy) + dz * dz);
    let along = sqrt(dx * dx + dz * dz);
    let seat = 1.0 - smoothstep(reach * (1.0 - field.x), reach, metric);
    return seat * (1.0 - smoothstep(field.y * (1.0 - field.z), field.y, along));
}

// A corner of a drop of spray on the collar placed by `world_from_local`: `in.position` is the
// corner (±1, ±1 in x and z) and the drop (y, in SPRAY_STEPs from 1). SPRAY_BURST drops at a time
// leave the rock's upstream face, spread round it, and fall downstream.
fn spray_vertex(in: Vertex, world_from_local: mat4x4<f32>, tag: u32) -> ScatterVertexOutput {
    var out: ScatterVertexOutput;
    // Nothing, unless the drop is in the air: every corner at one place outside the view.
    out.position = vec4<f32>(2.0, 2.0, 0.5, 1.0);
    out.instance_index = in.instance_index;
    out.height = 2.0;
    out.local = in.position.xz;
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    out.fade = 1.0;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(in.instance_index, world_from_local[3]);
    let w = f32(tag >> 24u) / 255.0;
    let breaks = w > 0.0 && ((tag >> 16u) & 255u) > 0u;
    let speed = f32((tag >> 8u) & 255u) * COLLAR_SPEED_STEP;
    let rock = world_from_local[3].xyz;
    let camera = view.world_position;
    let near = 1.0 - smoothstep(SPRAY_FADE_M.x, SPRAY_FADE_M.y, distance(rock, camera));
    if !breaks || near <= 0.0 {
        return out;
    }
    let radius = length(world_from_local[0].xyz);
    out.scale = radius;
    let across = world_from_local[0].xyz / radius;
    let downstream = world_from_local[2].xyz / radius;
    let drop_id = u32(round(in.position.y / SPRAY_STEP)) - 1u;
    let burst = vec2<i32>(i32(tag & 0xFFFFFFu), i32(drop_id / SPRAY_BURST));
    let period = mix(SPRAY_PERIOD_S.x, SPRAY_PERIOD_S.y, splash_unit(burst, 461u));
    let clock = globals.time / period + splash_unit(burst, 463u);
    let age = fract(clock) * period;
    let seed = 467u + u32(clock) * 7919u;
    let own = seed + 1u + 31u * (drop_id % SPRAY_BURST);
    let h = vec4<f32>(
        splash_unit(burst, own), splash_unit(burst, own + 1u), splash_unit(burst, own + 2u), splash_unit(burst, own + 3u),
    );
    // The burst's place on the face, and the drops' about it.
    let turned = 1.6 * (splash_unit(burst, seed) - 0.5) + 0.9 * (h.x - 0.5);
    let outward = sin(turned) * across - cos(turned) * downstream;
    let mist = drop_id % SPRAY_MIST == 0u;
    let top = sqrt(4.0 * HALF_GRAVITY_MPS2 * SPRAY_TOP_RADII * radius);
    let rise = min(splash_rise(speed, h.y) * (0.8 + 0.3 * min(radius, 3.0)) * select(1.0, 0.7, mist), top);
    let v = vec3<f32>(0.0, rise, 0.0) + outward * (0.15 + 0.35 * h.z) * rise
        + downstream * (0.35 + 0.25 * h.w) * speed;
    let path = splash_path(v, age);
    if path.y < 0.0 {
        return out;
    }
    let at = rock + outward * (w * radius) + path;
    let pixel = pixel_footprint(distance(at, camera));
    // A drop, from about a pixel across to a few; or a puff, which spreads and thins as it flies.
    let flown = clamp(age * HALF_GRAVITY_MPS2 / rise, 0.0, 1.0);
    let drop_m = max(min(0.006 + 0.02 * h.w * h.w * h.w, 4.0 * pixel), min(0.7 * pixel, 0.04));
    let size = select(drop_m, (0.14 + 0.14 * h.w) * clamp(radius, 0.6, 2.5) * (0.6 + 1.2 * flown), mist);
    let shown = size * near;
    out.height = select(2.0, 3.0 + f32((own ^ tag) & 1023u), mist);
    out.fade = select(1.0, 1.0 - flown * flown, mist);
    // Drawn out along its flight, as an eye follows it.
    let falling = v - vec3<f32>(0.0, 2.0 * HALF_GRAVITY_MPS2 * age, 0.0);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let seen = vec2<f32>(dot(falling, right), dot(falling, up));
    let pace = length(seen);
    let along = select(vec2<f32>(0.0, 1.0), seen / max(pace, 1e-3), pace > 1e-3);
    // The mesh's quads face up, x by z: turned so, they face the eye.
    let side = vec2<f32>(-along.y, along.x);
    let stretch = 1.0 + select(min(0.006 * pace / size, 1.5), 0.3, mist);
    let offset = shown * (in.position.x * side + in.position.z * stretch * along);
    var world = at + right * offset.x + up * offset.y;
    let d = world.xz - camera.xz;
    world.y -= dot(d, d) / (2.0 * look.pull.z);
    let ray = world - camera;
    let far = length(ray);
    let constant = min(look.pull.x, WATER_NEAR_PULL * far);
    let pull = min(constant + look.pull.y * far, 0.5 * far);
    out.position = position_world_to_clip(world - ray * (pull / max(far, 1e-3)));
    out.world_position = vec4<f32>(world, 1.0);
    return out;
}

@vertex
fn vertex(in: Vertex) -> ScatterVertexOutput {
    let world_from_local = get_world_from_local(in.instance_index);
    if look.texel.z == SCATTER_MODE_FOAM && in.position.y > 0.5 * SPRAY_STEP {
        return spray_vertex(in, world_from_local, get_tag(in.instance_index));
    }
    var world = (world_from_local * vec4<f32>(in.position, 1.0)).xyz;
    let camera = view.world_position;
    let d = world.xz - camera.xz;
    world.y -= dot(d, d) / (2.0 * look.pull.z);
    let tag = get_tag(in.instance_index);
    let field = look.texel.z == SCATTER_MODE_FIELD;
    // A field boulder's top byte is its biome and era, never wet.
    let wet = select(select(f32(tag >> 24u) / 255.0, 0.0, field), 0.5, look.texel.w == 1u);
    let height = (in.position.y + 1.0) * 0.5;
    // Above the waterline of a wet instance: the water's pull, so its depth matches the water's.
    // A foam collar, at the water's level, takes it everywhere, plus look.pull.w.
    let foam = look.texel.z == SCATTER_MODE_FOAM;
    var rides = 0.0;
    if foam {
        rides = 1.0 - smoothstep(COLLAR_RIDE_M.x, COLLAR_RIDE_M.y, distance(world_from_local[3].xyz, camera));
        world.y += COLLAR_LIFT_M * rides;
    }
    let ray = world - camera;
    let distance = length(ray);
    let above = select(select(0.0, 1.0, wet > 0.0 && height > wet), 1.0, foam);
    let constant = min(look.pull.x, WATER_NEAR_PULL * distance);
    let extra = look.pull.w + COLLAR_NEAR_PULL_M * rides;
    let pull = min(constant + look.pull.y * distance + extra, 0.5 * distance) * above;
    let pulled = world - ray * (pull / max(distance, 1e-3));
    var out: ScatterVertexOutput;
    out.position = position_world_to_clip(pulled);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    out.height = height;
    out.instance_index = in.instance_index;
    out.local = in.position.xz;
    out.scale = length(world_from_local[0].xyz);
    out.object = in.position * out.scale;
    out.object_normal = in.normal;
    out.fade = 1.0;
    // Field boulders fade; so does any solid look with a cap (the voxel tier's rock in the sea).
    if field || look.field.y > 0.0 {
        out.fade = field_fade(
            look.field,
            look.reach_radius,
            look.reach_m,
            world_from_local[3].xyz,
            terrain_params().camera.xyz,
            terrain_params().origin.z,
            out.scale,
        );
    }
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(
        in.instance_index,
        world_from_local[3],
    );
    return out;
}

// Gradient noise at `q` (in cells), its third axis `z`: integer cell plus fraction, as
// noise.wesl expects.
fn foam_noise(q: vec2<f32>, z: f32, seed: u32) -> f32 {
    let c = floor(q);
    let zc = floor(z);
    return gradient_noise3(vec3<i32>(i32(c.x), i32(c.y), i32(zc)), vec3<f32>(q - c, z - zc), seed);
}

// `collar_shape` in boulders.rs: how white a collar is (0 to 1, soft-edged) at `p` (radii, x
// across, y downstream) round a rock whose waterline is `w` of its radius, its V wake `wake` radii
// long, the pillow surged by `surge`, the wake breathed by `breathe` and a boil bloomed by `bloom`
// (`collar_pulses`; all at most 1, so the shape never leaves its still extent). Through the
// surface: the pillow on its upstream face, the V's two arms spreading downstream at about 19°
// until the wake's end, and churn behind it. Just under (w = 0, or no wake): a boil just
// downstream of it and a short trail.
fn collar_shape(p: vec2<f32>, w: f32, wake: f32, surge: f32, breathe: f32, bloom: f32) -> f32 {
    let rho = length(p);
    let up = clamp(-p.y / max(rho, 1e-3), 0.0, 1.0);
    let breaks = w > 0.0 && wake > 0.0;
    let inner = 0.8 * w;
    let edge = (w + 0.9 + 1.6 * up) * surge;
    let pillow = (1.0 - smoothstep(edge - 0.6, edge, rho)) * smoothstep(inner - 0.15, inner, rho);
    let along = max(p.y, 0.0);
    let arm = 0.8 * w + 0.3 + 0.35 * along;
    let arm_half = 0.6 + 0.25 * along;
    let reach = max(wake * breathe, 1e-3);
    let fade = smoothstep(-0.3, 0.5, p.y) * (1.0 - smoothstep(0.5 * reach, reach, p.y));
    let arms = (1.0 - smoothstep(0.1 * arm_half, arm_half, abs(abs(p.x) - arm))) * fade;
    let core = w + 0.8 + 0.2 * along;
    let churn = (1.0 - smoothstep(0.2 * core, core, abs(p.x))) * smoothstep(-0.3, 0.4, p.y)
        * (1.0 - smoothstep(0.4 * reach, 0.95 * reach, p.y));
    let boil = (1.0 - smoothstep(0.4, 1.5, length(p - vec2<f32>(0.0, 1.0)))) * bloom;
    let trail = (1.0 - smoothstep(0.1, 0.6, abs(p.x))) * smoothstep(0.5, 1.2, p.y)
        * (1.0 - smoothstep(1.4, 2.9, p.y)) * bloom;
    return select(max(boil, trail), max(pillow, max(arms, churn)), breaks);
}

// `collar_pulses` in boulders.rs: (surge, breathe, bloom) at time `t` (s) for a collar of seed
// `seed`: the pillow surges between 0.85 and 1 and the wake breathes between 0.8 and 1, each two
// sines (`COLLAR_PULSE_PERIODS_S`); a boil blooms between 0.35 and 1 over a period its seed picks
// (`BOIL_PERIODS_S`). Every period divides Bevy's hour-long time wrap.
fn collar_pulses(t: f32, seed: u32) -> vec3<f32> {
    let phase = f32(seed & 255u) / 256.0;
    let q = 0.6 * sin(TAU * (t / 1.2 + phase)) + 0.4 * sin(TAU * (t / 3.0 + 2.3 * phase));
    let b = 0.55 * sin(TAU * (t / 1.8 + 1.7 * phase)) + 0.45 * sin(TAU * (t / 2.4 + 0.4 * phase));
    let k = (seed >> 2u) & 3u;
    let period = select(select(2.0, 2.4, k == 1u), select(3.0, 3.6, k == 3u), k >= 2u);
    let bloom = 0.35 + 0.65 * (0.5 + 0.5 * sin(TAU * (t / period + phase)));
    return vec3<f32>(0.925 + 0.075 * q, 0.9 + 0.1 * b, bloom);
}

// One flow-map layer of `collar_foam`: noise at `m` (m, x across, y downstream) stretched
// `scale` (m across, m along), scrolled downstream at `speed` (m/s) over `period` (s) and
// restarted, two phases half a period apart cross-faded so the restart never shows.
fn foam_layer(m: vec2<f32>, speed: f32, t: f32, period: f32, scale: vec2<f32>, seed: u32) -> f32 {
    let a = fract(t / period);
    let b = fract(a + 0.5);
    let wa = 1.0 - abs(2.0 * a - 1.0);
    let wb = 1.0 - abs(2.0 * b - 1.0);
    let na = foam_noise((m - vec2<f32>(0.0, speed * period * a)) / scale, 0.0, seed);
    let nb = foam_noise((m - vec2<f32>(0.0, speed * period * b)) / scale, 7.5, seed);
    return (wa * na + wb * nb) * inverseSqrt(wa * wa + wb * wb);
}

// `collar_foam` in boulders.rs: the collar's foam texture at `m` (m from the rock, x across,
// y downstream), carried downstream with the water at `speed` (m/s): fine streaks 4:1 along the
// flow at the water's speed and coarse clumps at three quarters of it, each its own flow-map
// layer, each collar's own (offset by its seed).
fn collar_foam(m: vec2<f32>, speed: f32, t: f32, seed: u32) -> f32 {
    let q = m + vec2<f32>(f32(seed) * 3.7, f32(seed) * 1.9);
    let fine = foam_layer(q, speed, t, 1.0, vec2<f32>(0.35, 1.4), 211u);
    let coarse = foam_layer(q, 0.75 * speed, t, 1.6, vec2<f32>(1.2, 4.8), 223u);
    return 0.65 * fine + 0.5 * coarse;
}

// Break the centre of a wake into downstream streaks. The existing flow-map texture moves
// the gaps with the water. The pillow, the arms and submerged boils keep their coverage.
fn wake_lace(p: vec2<f32>, w: f32, wake: f32, foam: f32) -> f32 {
    if w <= 0.0 || wake <= 0.0 {
        return 1.0;
    }
    let inner_arm = 0.8 * w + 0.3 + 0.35 * p.y - (0.6 + 0.25 * p.y);
    let core = clamp(inner_arm - abs(p.x), 0.0, 1.0);
    let tail = smoothstep(0.1, 0.6, p.y / wake);
    return mix(1.0, smoothstep(-0.42, 0.18, foam), core * tail);
}

// `collar_coverage` in boulders.rs: the share of a pixel a collar covers (0 to 1): its shape
// streaked by its foam (dark water shows between the streaks, most in the shape's fringe), so the
// edge feathers out over the shape's own soft ramps.
fn collar_coverage(shape: f32, foam: f32) -> f32 {
    return clamp((shape - 0.12) / 0.6 * (0.85 + 1.0 * foam), 0.0, 1.0);
}

@fragment
fn fragment(in: ScatterVertexOutput, @builtin(front_facing) is_front: bool) -> ScatterFragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    if look.texel.z == SCATTER_MODE_FOAM {
        return foam_fragment(in, is_front);
    }
    // A field boulder faded out, dithered away whole.
    if pixel_dither(in.position.xy) >= in.fade {
        discard;
    }
    var out: ScatterFragmentOutput;
    out.color = solid_fragment(in, is_front).color;
    @if(!TABLE_TEXTURES)
    out.mask = 0xFFFFFFFFu;
    return out;
}

// Interleaved gradient noise at a pixel: a dither in [0, 1).
fn pixel_dither(xy: vec2<f32>) -> f32 {
    return fract(52.982919 * fract(dot(xy, vec2<f32>(0.06711056, 0.00583715))));
}

// A foam collar's fragment (see the header): its coverage as a sample mask (dithered, so a soft
// edge feathers out rather than stepping), clipped where the region draws no water, the foam's
// colour, lit as the water's foam.
fn foam_fragment(in: ScatterVertexOutput, is_front: bool) -> ScatterFragmentOutput {
    // Derivatives first, while every invocation of the quad is still running.
    let footprint_m = length(fwidth(in.world_position.xz));
    let footprint = footprint_m / max(in.scale, 1e-3);
    let drop_pixel = length(fwidth(in.local)) * 0.7;
    let tag = get_tag(in.instance_index);
    let w = f32(tag >> 24u) / 255.0;
    let wake = f32((tag >> 16u) & 255u) / 255.0 * look.colour.w;
    let speed = f32((tag >> 8u) & 255u) * COLLAR_SPEED_STEP;
    let seed = tag & 255u;
    let t = globals.time;
    let pulses = collar_pulses(t, seed);
    let shape = collar_shape(in.local, w, wake, pulses.x, pulses.y, pulses.z)
        * (1.0 - smoothstep(0.3, 0.8, footprint));
    let drop = in.height > 1.5;
    if shape <= 0.12 && !drop {
        discard;
    }
    // Only where the region's own water is drawn (the water shader's discard), read at the
    // fragment's own position (it is drawn in render space).
    let params = terrain_params();
    let local = to_local(params, in.world_position.xz);
    let water = blended_water_from(
        inner_water, apron_water, params, origin_local(params), in.world_position.xz,
    );
    if !(water.thickness > 0.0 && water.ribbon >= 0.0) && !drop {
        discard;
    }
    let foam = collar_foam(in.local * in.scale, speed, t, seed);
    // The collar its shape, soft along the bank, and up close broken into the lace of the river's
    // own froth, so the two layers' holes fall together; a drop a soft disc; and a puff of mist
    // one too, full of droplets.
    var coverage = 0.0;
    var tone = 1.0;
    if drop {
        let mist = in.height > 2.5;
        let off = length(in.local);
        coverage = 1.0 - smoothstep(select(0.35, 0.0, mist), 1.0, off);
        if mist {
            let seed = u32(round(in.height - 3.0));
            coverage = in.fade * max(0.4 * coverage, splash_spatter(in.local, seed, drop_pixel));
        }
    } else {
        // Drawn in front of the water, it would lie over the plants that lean in from the bank.
        let room = clamp(0.5 * water.half_width, 0.05, 1.0);
        coverage = collar_coverage(shape * wake_lace(in.local, w, wake, foam), foam)
            * smoothstep(0.15 * room, room, water.ribbon);
        let near = froth_weights(footprint_m);
        if near.x > 0.0 {
            // Thinner and greyer between the streaks.
            let streak = smoothstep(-0.45, 0.25, foam);
            let thin = coverage * (0.6 + 0.4 * streak);
            let lace = stream_froth(
                in.world_position.xz, local - in.world_position.xz, water.flow, t, flow_jitter(local), near,
            ).x;
            coverage = mix(coverage, froth_cover(thin, lace), near.x);
            tone = mix(1.0, 0.78 + 0.22 * streak, near.x);
        }
    }
    // Coverage as samples (alpha-to-coverage by hand, in the alpha-mask phase): `n` of
    // COLLAR_SAMPLES, dithered per pixel.
    let n = u32(floor(coverage * f32(COLLAR_SAMPLES) + pixel_dither(in.position.xy)));
    if n == 0u {
        discard;
    }
    // A boil, over a rock just under the surface, is dimmer.
    let shade = select(look.light.y, 1.0, w > 0.0 && wake > 0.0);
    let albedo = look.colour.rgb * shade * tone;
    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    // Light goes right through spray, so it is as bright from any side.
    mesh.world_normal = select(
        vec3<f32>(0.0, 1.0, 0.0),
        normalize(lights.directional_lights[0].direction_to_light + vec3<f32>(0.0, 0.5, 0.0)),
        drop,
    );
    @if(VERTEX_UVS_A)
    mesh.uv = in.world_position.xz;
    @if(VERTEX_UVS_B)
    mesh.uv_b = in.world_position.xz;
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = in.visibility_range_dither;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0);
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.light.x * daylight_share()), 1.0);
    var out: ScatterFragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    @if(!TABLE_TEXTURES)
    out.mask = (1u << min(n, 31u)) - 1u;
    return out;
}

// `colour` turned by `angle` radians about the grey axis (Rodrigues' rotation).
fn turn_hue(colour: vec3<f32>, angle: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735027);
    let c = cos(angle);
    let s = sin(angle);
    return colour * c + cross(k, colour) * s + k * dot(k, colour) * (1.0 - c);
}

// The size (m) of a pixel `distance` m from the camera, on a surface facing it.
fn pixel_footprint(distance: f32) -> f32 {
    return distance * 2.0 / max(view.clip_from_view[1][1] * view.viewport.w, 1e-6);
}

// A solid instance's fragment (the rapids' boulders; field boulders, their colour by their tag).
fn solid_fragment(in: ScatterVertexOutput, is_front: bool) -> FragmentOutput {
    let tag = get_tag(in.instance_index);
    let field = look.texel.z == SCATTER_MODE_FIELD;
    let wet = select(select(f32(tag >> 24u) / 255.0, 0.0, field), 0.5, look.texel.w == 1u);
    let seed = tag & 0xFFFFFFu;
    // `plant_tag`'s biome and era, clamped as plants.wesl clamps them.
    let biome = min(tag >> 27u, 11u);
    let era = min((tag >> 24u) & 7u, 5u);
    let texel = select(
        vec2<i32>(look.texel.xy),
        vec2<i32>(i32(biome * 3u + look.texel.x), i32(era)),
        field,
    );
    let ice = look.texel.w == 1u;
    let base = select(textureLoad(palette, texel, 0).rgb,
        mix(vec3<f32>(0.29, 0.66, 0.82), vec3<f32>(0.89, 0.96, 1.0),
            smoothstep(0.0, 0.85, in.world_normal.y)), ice);
    let hue = signed_unit(seed) * look.colour.x;
    let value = 1.0 + signed_unit(seed ^ 0x9E3779u) * look.colour.y;
    // Wet: dark under the waterline, fading out over the band above it; a dry instance not at all.
    let band = max(look.colour.w, 1e-3);
    let damp = select(0.0, 1.0 - smoothstep(wet, wet + band, in.height), wet > 0.0);
    var albedo = max(turn_hue(base, hue), vec3<f32>(0.0)) * value * (1.0 - look.colour.z * damp);
    // The rock's detail near the camera, in the mesh's frame, then turned to the world's.
    var world_normal = normalize(in.world_normal);
    var roughness = -1.0;
    let footprint = pixel_footprint(length(in.world_position.xyz - view.world_position));
    let strength = 1.0 - smoothstep(NATURAL_RANGE_M.x, NATURAL_RANGE_M.y, footprint);
    if strength > 0.0 && !ice {
        let n = normalize(in.object_normal);
        let shift = vec3<f32>(
            f32(seed & 255u), f32((seed >> 8u) & 255u), f32((seed >> 16u) & 255u),
        ) / 256.0 * NATURAL_ROCK_TILE_M;
        let detail = natural_fade(
            natural_triplanar(
                natural_textures, natural_sampler, NATURAL_BOULDER_ROCK, in.object + shift, n,
                NATURAL_ROCK_TILE_M, natural_lod(footprint, NATURAL_ROCK_TILE_M),
            ),
            strength, n, 0.9,
        );
        albedo *= detail.factor;
        world_normal = normalize(mesh_normal_local_to_world(detail.normal, in.instance_index));
        roughness = detail.roughness;
    }

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = world_normal;
    @if(VERTEX_UVS_A)
    mesh.uv = in.world_position.xz;
    @if(VERTEX_UVS_B)
    mesh.uv_b = in.world_position.xz;
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = in.visibility_range_dither;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0) * pbr_input.material.base_color;
    if roughness >= 0.0 {
        pbr_input.material.perceptual_roughness = roughness;
    }
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.light.x * daylight_share()), color.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
