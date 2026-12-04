// Settlements in region worlds (M5 plan D7, Task 12): every building of a kit is an instance of
// one of the kit's form meshes (or the block tier's box) under the kit's one material, so Bevy
// draws each form as one instanced batch (ruling R8). The entity's MeshTag carries the building's
// material and seed (`building_tag` in settlement/material.rs):
//   tag = material << 24 | seed & 0xFFFFFF.
//
// Vertex: the instance's transform (render space; its tile's anchor places it, as the scatter's
// sets are placed) scales the unit form to the building's footprint and height; then the
// curvature drop d² / 2R for the horizontal distance d from the camera, as the terrain drops.
// The mesh's UV_0 is the vertex's place on its face in the unit form, along the face's two axes
// (`face_axes` in settlement/meshes.rs); times the instance's scale along those axes it is metres
// on the face, so a texture's courses keep their size on every building.
//
// Fragment: the part (COLOR.r × 255: 0 wall, 1 roof) and the tag's material pick an entry of the
// look: the surface's layer in the kit texture arrays and a tint. The colour layer times the tint,
// jittered a little by the seed, is the albedo; the normal-and-roughness layer bends the face's
// normal (its tangent along the face's first axis, its bitangent along the second) and sets the
// roughness. Wall faces then paint their openings (`Openings` in settlement/meshes.rs, COLOR.b ×
// 255; COLOR.a the face's half width in the unit form): a doorway under a timber lintel and a few
// small high windows behind a timber-framed diagonal lattice screen, in metres on the face,
// placed by the building's seed; walls also weather (`weathering`): a tone that wanders over a
// few metres and a darker foot. The block tier's box (COLOR.g = 1) draws the entry's mean colour instead
// (look.means), so the switch at the full-mesh range keeps the colour. Then Bevy's PBR lighting,
// the shade floored as the terrain floors it (look.params.y), and fog. The full and block tiers
// crossfade by Bevy's visibility-range dither (VISIBILITY_RANGE_DITHER), applied first.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag, mesh_normal_local_to_world};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};

// `SettlementLook` in settlement/material.rs.
struct SettlementLook {
    // Per material and part (material × 2 + part): x the layer, yzw the tint.
    surfaces: array<vec4<f32>, 8>,
    // The same entries' mean colours (linear, tinted), for the block tier.
    means: array<vec4<f32>, 8>,
    // x: metres one texture spans; y: the shade floor; z: Earth's radius (m); w: the seed's
    // colour jitter (± share).
    params: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var colour_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var colour_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var normal_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var normal_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> look: SettlementLook;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
}

struct SettlementVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    // Metres on the face, in textures (look.params.x), offset by the seed.
    @location(2) uv: vec2<f32>,
    @location(3) world_tangent: vec3<f32>,
    @location(4) world_bitangent: vec3<f32>,
    @location(5) @interpolate(flat) instance_index: u32,
    // x: the part; y: 1 on the block tier's box.
    @location(6) @interpolate(flat) part: vec2<f32>,
    @if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
    // Metres on the face: across it from its centre, and up from the ground.
    @location(8) face_m: vec2<f32>,
    // x: the face's openings; y: its half width (m); z: the building's height (m).
    @location(9) @interpolate(flat) openings: vec3<f32>,
}

// The openings' sizes (m), colours (linear) and window spacing and chances per face kind.
const DOOR_HALF_WIDTH: f32 = 0.45;
const DOOR_HEIGHT: f32 = 2.0;
const SHELTER_DOOR_HEIGHT: f32 = 1.5;
const LINTEL: f32 = 0.14;
const WINDOW_WIDTH: f32 = 0.5;
const WINDOW_HEIGHT: f32 = 0.45;
// Houses this tall (m) have two storeys; their courtyard walls get a ground-floor band too.
const TWO_STOREYS_M: f32 = 5.5;
const GROUND_WINDOW_SILL: f32 = 1.2;
const RECESS: vec3<f32> = vec3<f32>(0.045, 0.035, 0.03);
const TIMBER: vec3<f32> = vec3<f32>(0.30, 0.20, 0.12);
// A window's timber frame, and its lattice: the bars' spacing along each diagonal and their
// share of it (m).
const WINDOW_FRAME: f32 = 0.05;
const LATTICE_PITCH: f32 = 0.12;
const LATTICE_BAR: f32 = 0.45;
// Weathering on walls: the tone wanders by up to this share over a few metres, and the foot of
// a wall, up to this height (m), is darkened and dulled by splashed mud and damp.
const WEATHER_TONE: f32 = 0.12;
const WEATHER_FOOT_M: f32 = 0.8;

// Whether `p` (metres on a wall face: across from its centre, up from the ground) is in an
// opening (x = 1) or on timber, a lintel or a lattice bar (y = 1), for a face of openings `code`
// (`Openings`), half width `half` and wall height `height`, on the building of `seed`.
fn opening(code: u32, p: vec2<f32>, half: f32, height: f32, seed: u32) -> vec2<f32> {
    if code == 0u {
        return vec2<f32>(0.0);
    }
    // The doorway: off centre by the seed, within the face.
    let has_door = code == 1u || code == 4u;
    let door_top = select(
        min(DOOR_HEIGHT, 0.7 * height),
        min(SHELTER_DOOR_HEIGHT, 0.8 * 0.5 * height),
        code == 4u,
    );
    let door_x = (unit(seed ^ 0x9e3779b9u) * 2.0 - 1.0) * max(half - 1.0, 0.0);
    let dx = abs(p.x - door_x);
    if has_door && dx < DOOR_HALF_WIDTH && p.y < door_top {
        return vec2<f32>(1.0, 0.0);
    }
    if has_door && dx < DOOR_HALF_WIDTH + 0.1 && p.y >= door_top && p.y < door_top + LINTEL {
        return vec2<f32>(0.0, 1.0);
    }
    if code == 4u {
        return vec2<f32>(0.0);
    }
    // Windows: a band set high, below the roof, in cells along the face, each cell's window
    // there by chance. A house of two storeys (TWO_STOREYS_M or taller) has it in the upper
    // storey, and a second band onto its courtyard on the ground floor; its street walls stay
    // blank below.
    let upper = max(DOOR_HEIGHT + 0.3, 0.62 * height);
    let lower = select(-1.0, GROUND_WINDOW_SILL, code == 3u && height >= TWO_STOREYS_M);
    let y0 = select(upper, lower, lower >= 0.0 && p.y < upper);
    if y0 + WINDOW_HEIGHT > height - 0.25 || p.y < y0 || p.y >= y0 + WINDOW_HEIGHT {
        return vec2<f32>(0.0);
    }
    let spacing = select(3.0, 2.2, code == 3u);
    let chance = select(select(0.8, 0.6, code == 1u), 0.9, code == 3u);
    let cells = floor(2.0 * half / spacing);
    // The cells, centred on the face.
    let x0 = -0.5 * cells * spacing;
    let k = floor((p.x - x0) / spacing);
    if cells < 1.0 || k < 0.0 || k >= cells {
        return vec2<f32>(0.0);
    }
    let centre = x0 + (k + 0.5) * spacing;
    if abs(p.x - centre) >= 0.5 * WINDOW_WIDTH || (has_door && abs(centre - door_x) < 1.2) {
        return vec2<f32>(0.0);
    }
    if unit(seed ^ (u32(k) * 0x85ebca6bu) ^ (code * 0xc2b2ae35u) ^ (u32(y0 * 8.0) * 0x27d4eb2fu)) >= chance {
        return vec2<f32>(0.0);
    }
    // The screen: a timber frame round a lattice of diagonal bars, thick, with small lozenge
    // holes between (the Harappan screens of terracotta and alabaster, Mackay 1938).
    let q = vec2<f32>(p.x - centre, p.y - y0);
    let frame = abs(q.x) > 0.5 * WINDOW_WIDTH - WINDOW_FRAME
        || q.y < WINDOW_FRAME
        || q.y > WINDOW_HEIGHT - WINDOW_FRAME;
    let a = fract((q.x + q.y) / LATTICE_PITCH);
    let b = fract((q.x - q.y) / LATTICE_PITCH);
    let bar = frame || a < LATTICE_BAR || b < LATTICE_BAR;
    return select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), bar);
}

// A 32-bit integer hash (PCG's output permutation), for the seed's jitter.
fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A hash of `seed` as a value in [0, 1).
fn unit(seed: u32) -> f32 {
    return f32(pcg(seed) >> 8u) / 16777216.0;
}

// A lattice point's value in [0, 1) for value noise, on the building of `seed`.
fn corner(i: vec2<f32>, seed: u32) -> f32 {
    let c = vec2<i32>(i);
    return unit(seed ^ (u32(c.x) * 0x8da6b343u) ^ (u32(c.y) * 0xd8163841u));
}

// Value noise in [0, 1] over `p` (cells of 1), on the building of `seed`.
fn value_noise(p: vec2<f32>, seed: u32) -> f32 {
    let i = floor(p);
    let f = p - i;
    let s = f * f * (3.0 - 2.0 * f);
    let a = mix(corner(i, seed), corner(i + vec2<f32>(1.0, 0.0), seed), s.x);
    let b = mix(corner(i + vec2<f32>(0.0, 1.0), seed), corner(i + vec2<f32>(1.0, 1.0), seed), s.x);
    return mix(a, b, s.y);
}

// Weathering's shade on a wall at `p` (metres on its face: across, up) of the building of
// `seed`: a tone wandering over a few metres, darker and duller at the foot.
fn weathering(p: vec2<f32>, seed: u32) -> vec3<f32> {
    let n = 0.6 * value_noise(p / 3.0, seed) + 0.4 * value_noise(p / 1.1, seed ^ 0x68e31da4u);
    let tone = 1.0 + WEATHER_TONE * (2.0 * n - 1.0);
    let foot = 1.0 - smoothstep(0.0, WEATHER_FOOT_M, p.y);
    return tone * mix(vec3<f32>(1.0), vec3<f32>(0.72, 0.68, 0.64), foot);
}

// `face_axes` in settlement/meshes.rs: the two unit-form axes a face of local normal `n` maps
// its UVs along, as unit vectors (the horizontal one first).
fn face_axis_a(n: vec3<f32>) -> vec3<f32> {
    let a = abs(n);
    if a.y >= a.x && a.y >= a.z {
        return vec3<f32>(1.0, 0.0, 0.0);
    }
    if a.x >= a.z {
        return vec3<f32>(0.0, 0.0, 1.0);
    }
    return vec3<f32>(1.0, 0.0, 0.0);
}

fn face_axis_b(n: vec3<f32>) -> vec3<f32> {
    let a = abs(n);
    if a.y >= a.x && a.y >= a.z {
        return vec3<f32>(0.0, 0.0, 1.0);
    }
    return vec3<f32>(0.0, 1.0, 0.0);
}

@vertex
fn vertex(in: Vertex) -> SettlementVertexOutput {
    let world_from_local = get_world_from_local(in.instance_index);
    var world = (world_from_local * vec4<f32>(in.position, 1.0)).xyz;
    let camera = view.world_position;
    let d = world.xz - camera.xz;
    world.y -= dot(d, d) / (2.0 * look.params.z);
    let scale = vec3<f32>(
        length(world_from_local[0].xyz),
        length(world_from_local[1].xyz),
        length(world_from_local[2].xyz),
    );
    let axis_a = face_axis_a(in.normal);
    let axis_b = face_axis_b(in.normal);
    // `face_uv_scale`: the instance's scale along the face's axes.
    let metres = in.uv * vec2<f32>(dot(axis_a, scale), dot(axis_b, scale));
    let seed = get_tag(in.instance_index) & 0xFFFFFFu;
    let offset = vec2<f32>(unit(seed), unit(seed ^ 0x5bd1e995u));
    var out: SettlementVertexOutput;
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    out.uv = metres / look.params.x + offset;
    out.world_tangent = normalize((world_from_local * vec4<f32>(axis_a, 0.0)).xyz);
    out.world_bitangent = normalize((world_from_local * vec4<f32>(axis_b, 0.0)).xyz);
    out.instance_index = in.instance_index;
    out.part = vec2<f32>(round(in.color.r * 255.0), in.color.g);
    out.face_m = metres;
    out.openings = vec3<f32>(round(in.color.b * 255.0), in.color.a * dot(axis_a, scale), scale.y);
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(
        in.instance_index,
        world_from_local[3],
    );
    return out;
}

@fragment
fn fragment(in: SettlementVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let tag = get_tag(in.instance_index);
    let material = min(tag >> 24u, 3u);
    let seed = tag & 0xFFFFFFu;
    let entry = material * 2u + min(u32(in.part.x), 1u);
    let surface = look.surfaces[entry];
    let jitter = 1.0 + (unit(seed ^ 0x27d4eb2fu) * 2.0 - 1.0) * look.params.w;
    // Sampled whatever the tier (uniform control flow), the block tier's then unused.
    let layer = i32(surface.x);
    let texel = textureSample(colour_array, colour_sampler, in.uv, layer).rgb;
    let nr = textureSample(normal_array, normal_sampler, in.uv, layer);
    let face = normalize(in.world_normal);
    let tangent_normal = nr.xyz * 2.0 - 1.0;
    // Texture rows run down the face while its second axis runs up: flip the bitangent's.
    let bent = normalize(
        in.world_tangent * tangent_normal.x
            - in.world_bitangent * tangent_normal.y
            + face * tangent_normal.z,
    );
    let block = in.part.y > 0.5;
    let wall = u32(in.part.x) == 0u && !block;
    let o = select(
        vec2<f32>(0.0),
        opening(u32(in.openings.x), in.face_m, in.openings.y, in.openings.z, seed),
        wall,
    );
    let painted = max(o.x, o.y) > 0.5;
    let opening_colour = select(RECESS, TIMBER * jitter, o.y > 0.5);
    let weather = select(vec3<f32>(1.0), weathering(in.face_m, seed), wall);
    let albedo = select(
        select(texel * surface.yzw * jitter * weather, opening_colour, painted),
        look.means[entry].rgb,
        block,
    );
    let normal = select(bent, face, block || painted);
    let roughness = select(nr.w, 0.95, block || painted);

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = normal;
    @if(VERTEX_UVS_A)
    mesh.uv = in.uv;
    @if(VERTEX_UVS_B)
    mesh.uv_b = in.uv;
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(in.world_tangent, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = in.visibility_range_dither;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0);
    pbr_input.material.perceptual_roughness = roughness;
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.params.y), 1.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
