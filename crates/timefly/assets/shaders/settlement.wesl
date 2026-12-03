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
// roughness. The block tier's box (COLOR.g = 1) draws the entry's mean colour instead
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
    let albedo = select(texel * surface.yzw * jitter, look.means[entry].rgb, block);
    let normal = select(bent, face, block);
    let roughness = select(nr.w, 0.9, block);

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
