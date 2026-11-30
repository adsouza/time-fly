// Plants in region worlds (M4 design §5.3, Task 7), drawn by instanced scatter pools as the
// boulders are (scatter.rs): each instance a pooled entity sharing its shape's mesh and its
// pool's material, its MeshTag the per-instance data (`plant_tag` in plants/material.rs):
//   tag = biome << 27 | era << 24 | seed & 0xFFFFFF.
//
// Vertex layout (`PLANT_VERTEX_ATTRIBUTES`): position, normal, uv (a leaf card's own), colour:
// r × 255 the part (PART_*), g the sway weight, b 1 on a leaf card. A mesh stands on its base
// (the origin), its height 1: the instance's scale is the plant's height.
//
// Vertex: the sway (`sway_offset`), in the mesh's own units, so a share of the plant's height,
// then the instance's transform (render space: a set's transform is its anchor's place from the
// render origin), then the curvature drop d² / 2R for the horizontal distance d from the camera,
// as scatter.wesl drops the boulders. Bevy's visibility-range dither level is taken at the
// instance's origin when the pipeline crossfades (VISIBILITY_RANGE_DITHER: a pool with a dithered
// ScatterRange). No shadows. The position is `@invariant`: plants draw twice (below), and the
// two pipelines' depths must agree to the bit.
//
// The region camera's depth prepass (M4 Task 13c: Bevy's `DepthPrepass`, in which only plants
// draw; PREPASS_PIPELINE) writes every plant's depth before the main pass: Bevy's LOD dither,
// then `plant_samples`, the samples the fragment covers, as its sample mask. So the terrain and
// everything else behind the canopy fail the main pass's depth test before they shade. Then the
// main pass:
// - the trunks (opaque): Bevy's LOD dither, then the thinning dither discards whole fragments,
//   as in the prepass, at the same depth;
// - foliage (PLANT_PREPASSED): no discard and no sample mask, depth test `Equal` and no depth
//   write, so it shades exactly the samples the prepass wrote, and only the nearest layer of
//   leaves: hidden layers fail the test before their fragment runs.
//
// `plant_samples`: for foliage, its coverage, a leaf card's soft painted silhouette
// (`card_coverage`), all of it for other foliage, times the fade near the camera (look.fade:
// fragments within 0.3 m are gone, whole from 1.5 m) and along the line from the camera toward
// the fly (ruling R7-1, `view_capsule_fade`: within 0.6 m of it gone, whole from 0.9 m, ending
// 0.15 m short of the fly), dithered over PLANT_SAMPLES samples (the foam collars'
// alpha-to-coverage by hand: no sorting); for other parts, all or none by the thinning dither.
// The colour: bark and
// caps fixed, rock from the palette's rock texel, everything else its canopy texel, at
// (biome × 3 + kind, era); turned about the grey axis and brightened or darkened by the seed
// (look.light.yz); bark, rock and grass darkened toward their base. Bevy's PBR lighting with
// the shade floored as the terrain floors it (look.light.x), and fog.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag, mesh_normal_local_to_world};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::view_capsule::view_capsule_fade;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
// The main pass: the mesh view bindings' globals, and Bevy's PBR path.
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::mesh_view_bindings::globals;
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::forward_io::VertexOutput;
// The prepass: its view layout has the globals at binding 1 (`bevy_pbr::prepass`).
@if(PREPASS_PIPELINE)
import bevy_render::globals::Globals;
@if(PREPASS_PIPELINE)
@group(0) @binding(1) var<uniform> globals: Globals;

const TAU: f32 = 6.2831855;

// `PlantLook` in plants/material.rs.
struct PlantLook {
    // x: the sway's amplitude at weight 1 (a share of the height); y: Earth radius (m).
    sway: vec4<f32>,
    // xy: foliage is gone at or nearer than x (m) from the camera, whole from y; zw: gone within
    // z (m) of the line from the camera toward the fly, whole from w.
    fade: vec4<f32>,
    // x: the least light (exposure applied) a surface shows; y: hue jitter (± radians);
    // z: value jitter (± share).
    light: vec4<f32>,
    // Distance thinning and the cap (ruling R9-1, plants/thinning.rs): x the thinning start (m;
    // 0 for none), y its band (± share of an instance's threshold), z the cap distance (m), w
    // the cap's band (share of it, inside it).
    thin: vec4<f32>,
    // The far colour: albedo and normal blend toward the flat canopy colour over x..y (m), z at
    // the far end (0 for none).
    far: vec4<f32>,
    // The view capsule (ruling R7-1, view_capsule.wesl): xyz the fly (render space), w how far
    // short of it the capsule ends (negative: none). Its radii are fade.zw.
    view: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var palette: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> look: PlantLook;

// `PlantPart` in plants/material.rs: the vertex colour's red × 255.
const PART_BARK: u32 = 0u;
const PART_LEAF: u32 = 1u;
const PART_GRASS: u32 = 2u;
const PART_CAP: u32 = 3u;
const PART_ROCK: u32 = 4u;
const PART_FROND: u32 = 5u;

// `PaletteKind` in terrain/material.rs: a biome's three palette columns.
const PALETTE_CANOPY: u32 = 1u;
const PALETTE_ROCK: u32 = 2u;

// `PLANT_BARK_LINEAR` and `PLANT_CAP_LINEAR` in plants/material.rs.
const BARK_LINEAR: vec3<f32> = vec3<f32>(0.11, 0.08, 0.055);
const CAP_LINEAR: vec3<f32> = vec3<f32>(0.62, 0.5, 0.36);

// `BASE_SHADE` and `BASE_SHADE_HEIGHT` in plants/material.rs.
const BASE_SHADE: f32 = 0.6;
const BASE_SHADE_HEIGHT: f32 = 0.15;

// `SWAY_SALT` in plants/material.rs.
const SWAY_SALT: u32 = 0x5a170b1du;

// `THIN_SALT` in plants/thinning.rs.
const THIN_SALT: u32 = 0x7a1c3e95u;

// `PLANT_SAMPLES` in plants/material.rs: foliage coverage is dithered over this many samples
// (the region camera's MSAA; with fewer, the extra bits are ignored).
const PLANT_SAMPLES: u32 = 4u;

// Whether this pipeline is foliage's main pass, drawn after the prepass with depth test `Equal`:
// it neither discards nor writes a sample mask (the depth test keeps the prepass's samples), so
// hidden layers are rejected before shading.
@if(PLANT_PREPASSED)
const PREPASSED: bool = true;
@if(!PLANT_PREPASSED)
const PREPASSED: bool = false;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
}

struct PlantVertexOutput {
    // Invariant: the prepass and the main pass must compute the same depth, to the bit, for
    // foliage's `Equal` test.
    @builtin(position) @invariant position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // The mesh's height before the sway: 0 at the base, 1 at the top.
    @location(3) height: f32,
    @location(4) @interpolate(flat) instance_index: u32,
    @location(5) @interpolate(flat) part: u32,
    // 1 on a leaf card.
    @location(6) card: f32,
    @if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
    // How much of the instance shows (its distance thinning and the cap), and its horizontal
    // distance from the camera (m).
    @location(8) @interpolate(flat) fade: f32,
    @location(9) @interpolate(flat) distance: f32,
}

// The main pass's output: the colour, and for the trunks the samples it covers (all, or none
// by discarding). Foliage's writes no mask: its depth test keeps the prepass's samples.
struct PlantFragmentOutput {
    @location(0) color: vec4<f32>,
    @if(!PLANT_PREPASSED)
    @builtin(sample_mask) mask: u32,
}

// The prepass's output: the samples the fragment covers, depth only.
struct PlantPrepassOutput {
    @builtin(sample_mask) mask: u32,
}

// A 32-bit integer hash (PCG's output permutation): `pcg` in plants/material.rs.
fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A hash of `seed` as a value in [-1, 1].
fn signed_unit(seed: u32) -> f32 {
    return f32(pcg(seed) >> 8u) / 8388607.5 - 1.0;
}

// `sway_offset` in plants/material.rs: the (x, z) sway at time `t` (s) of a vertex of sway
// weight `weight` on the plant of seed `seed`, `amplitude` (mesh units) at weight 1:
// weight² × amplitude × sin(TAU × fract(t / period + phase)) along a horizontal axis, the period
// (2.4, 3.6 or 4.8 s, each dividing the 3,600 s time wrap), the phase and the axis from a hash of
// the seed.
fn sway_offset(t: f32, seed: u32, weight: f32, amplitude: f32) -> vec2<f32> {
    let h = pcg(seed ^ SWAY_SALT);
    let k = h % 3u;
    let period = select(select(2.4, 3.6, k == 1u), 4.8, k == 2u);
    let phase = f32((h >> 8u) & 255u) / 256.0;
    let turn = TAU * f32((h >> 16u) & 255u) / 256.0;
    let s = sin(TAU * fract(t / period + phase));
    return vec2<f32>(cos(turn), sin(turn)) * (weight * weight * amplitude * s);
}

// `thin_unit` in plants/thinning.rs: an instance's thinning fraction in (0, 1).
fn thin_unit(seed: u32) -> f32 {
    return (f32(pcg(seed ^ THIN_SALT) >> 8u) + 0.5) / 16777216.0;
}

// `plant_fade` in plants/thinning.rs: how much of the instance of `seed` shows at horizontal
// distance `d` (m): whole until its own threshold `start / sqrt(u)`, fading over ± the band,
// times the cap's fade (inside the cap distance).
fn plant_fade(seed: u32, d: f32) -> f32 {
    var f = 1.0;
    if look.thin.x > 0.0 {
        let t = look.thin.x / sqrt(thin_unit(seed));
        f = 1.0 - smoothstep(t * (1.0 - look.thin.y), t * (1.0 + look.thin.y), d);
    }
    return f * (1.0 - smoothstep(look.thin.z * (1.0 - look.thin.w), look.thin.z, d));
}

@vertex
fn vertex(in: Vertex) -> PlantVertexOutput {
    let world_from_local = get_world_from_local(in.instance_index);
    let tag = get_tag(in.instance_index);
    let seed = tag & 0xFFFFFFu;
    let bend = sway_offset(globals.time, seed, in.color.g, look.sway.x);
    let local = in.position + vec3<f32>(bend.x, 0.0, bend.y);
    var world = (world_from_local * vec4<f32>(local, 1.0)).xyz;
    let d = world.xz - view.world_position.xz;
    world.y -= dot(d, d) / (2.0 * look.sway.y);
    var out: PlantVertexOutput;
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    out.uv = in.uv;
    out.height = in.position.y;
    out.instance_index = in.instance_index;
    out.part = u32(round(in.color.r * 255.0));
    out.card = in.color.b;
    // The instance's distance and fade, at its origin, so the whole plant fades as one.
    let origin = world_from_local[3].xz - view.world_position.xz;
    out.distance = length(origin);
    out.fade = plant_fade(seed, out.distance);
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(
        in.instance_index,
        world_from_local[3],
    );
    return out;
}

// Leaves, fronds and grass: masked, and faded near the camera.
fn is_foliage(part: u32) -> bool {
    return part == PART_LEAF || part == PART_FROND || part == PART_GRASS;
}

// A leaf card's painted silhouette at `uv` (the card's [0, 1]²): a soft, lobed clump, its lobes
// turned by the seed, so cards of one plant differ. 1 inside, 0 outside.
fn card_coverage(uv: vec2<f32>, seed: u32) -> f32 {
    let p = uv * 2.0 - 1.0;
    let a = atan2(p.y, p.x);
    let turn = f32(seed & 255u) / 256.0 * TAU;
    let lobes = 0.8 + 0.12 * sin(5.0 * a + turn) + 0.06 * sin(9.0 * a + 2.3 * turn);
    return 1.0 - smoothstep(0.7 * lobes, lobes, length(p));
}

// Interleaved gradient noise at a pixel: a dither in [0, 1).
fn pixel_dither(xy: vec2<f32>) -> f32 {
    return fract(52.982919 * fract(dot(xy, vec2<f32>(0.06711056, 0.00583715))));
}

// `plant_samples` in plants/material.rs: the samples a plant fragment covers (bit i for sample
// i; 0: none), after Bevy's LOD dither. For a foliage part of the plant of seed `seed`
// at `p` (render space), seen from `eye`, with its leaf-card flag `card`, card `uv` and the
// instance's thinning `thin_fade`: its coverage (`card_coverage` on cards, times the fade near
// the camera over `fade.xy` and the view capsule over `fade.zw` toward the fly at `capsule.xyz`,
// `capsule.w` short of it, times `thin_fade`) dithered over PLANT_SAMPLES by the pixel at `frag`;
// any other part, every sample or none, by the same dither against `thin_fade`. The depth
// prepass writes depth to exactly these samples (M4 Task 13c).
fn plant_samples(
    part: u32,
    card: f32,
    uv: vec2<f32>,
    seed: u32,
    thin_fade: f32,
    p: vec3<f32>,
    eye: vec3<f32>,
    frag: vec2<f32>,
    fade: vec4<f32>,
    capsule: vec4<f32>,
) -> u32 {
    let dither = pixel_dither(frag);
    if !is_foliage(part) {
        return select(0u, 0xFFFFFFFFu, dither < thin_fade);
    }
    let distance = length(p - eye);
    let shape = select(1.0, card_coverage(uv, seed), card > 0.5);
    let near = smoothstep(fade.x, fade.y, distance);
    let line = view_capsule_fade(p, eye, capsule.xyz, fade.zw, capsule.w);
    let coverage = shape * near * line * thin_fade;
    let n = u32(floor(coverage * f32(PLANT_SAMPLES) + dither));
    return (1u << min(n, 31u)) - 1u;
}

// `colour` turned by `angle` radians about the grey axis (Rodrigues' rotation).
fn turn_hue(colour: vec3<f32>, angle: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735027);
    let c = cos(angle);
    let s = sin(angle);
    return colour * c + cross(k, colour) * s + k * dot(k, colour) * (1.0 - c);
}

// A part's colour (linear) in biome `biome` and era `era`: bark and caps fixed, rock the
// palette's rock texel, the rest its canopy texel.
fn part_colour(part: u32, biome: u32, era: u32) -> vec3<f32> {
    if part == PART_BARK {
        return BARK_LINEAR;
    }
    if part == PART_CAP {
        return CAP_LINEAR;
    }
    let kind = select(PALETTE_CANOPY, PALETTE_ROCK, part == PART_ROCK);
    return textureLoad(palette, vec2<i32>(i32(biome * 3u + kind), i32(era)), 0).rgb;
}

// `base_shade` in plants/material.rs: the share of its colour bark, rock or grass shows at mesh
// height `y`.
fn base_shade(y: f32) -> f32 {
    return mix(BASE_SHADE, 1.0, smoothstep(0.0, BASE_SHADE_HEIGHT, y));
}

// The depth prepass (M4 Task 13c): Bevy's LOD dither (as StandardMaterial's fragment applies
// it), then the samples `plant_samples` keeps.
@if(PREPASS_PIPELINE)
@fragment
fn fragment(in: PlantVertexOutput) -> PlantPrepassOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let seed = get_tag(in.instance_index) & 0xFFFFFFu;
    let mask = plant_samples(
        in.part,
        in.card,
        in.uv,
        seed,
        in.fade,
        in.world_position.xyz,
        view.world_position,
        in.position.xy,
        look.fade,
        look.view,
    );
    if mask == 0u {
        discard;
    }
    var out: PlantPrepassOutput;
    out.mask = mask;
    return out;
}

// The main pass.
@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: PlantVertexOutput, @builtin(front_facing) is_front: bool) -> PlantFragmentOutput {
    // Bevy's LOD dither, as in the prepass, but not in foliage's pass: its depth test already
    // keeps only the samples the prepass drew.
    @if(VISIBILITY_RANGE_DITHER && !PLANT_PREPASSED)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let tag = get_tag(in.instance_index);
    let biome = min(tag >> 27u, 11u);
    let era = min((tag >> 24u) & 7u, 5u);
    let seed = tag & 0xFFFFFFu;
    // The trunks: thinned or capped out, dithered away whole, as in the prepass.
    if !PREPASSED && pixel_dither(in.position.xy) >= in.fade {
        discard;
    }
    let hue = signed_unit(seed) * look.light.y;
    let value = 1.0 + signed_unit(seed ^ 0x9E3779u) * look.light.z;
    let grounded = in.part == PART_BARK || in.part == PART_ROCK || in.part == PART_GRASS;
    let shade = select(1.0, base_shade(in.height), grounded);
    let base = part_colour(in.part, biome, era);
    // Far away the plant takes the terrain's painted canopy look: the flat canopy colour, lit
    // as level ground (ruling R9-1), so thinning forest melts into the paint.
    let far = smoothstep(look.far.x, look.far.y, in.distance) * look.far.z;
    let near_albedo = max(turn_hue(base, hue), vec3<f32>(0.0)) * value * shade;
    let albedo = mix(near_albedo, part_colour(PART_LEAF, biome, era), far);

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = normalize(in.world_normal);
    @if(VERTEX_UVS_A)
    mesh.uv = in.uv;
    @if(VERTEX_UVS_B)
    mesh.uv_b = in.uv;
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
    // After the double-sided flip, so a card's back face turns up too.
    pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), far));
    pbr_input.world_normal = normalize(mix(pbr_input.world_normal, vec3<f32>(0.0, 1.0, 0.0), far));
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.light.x), color.a);
    var out: PlantFragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    @if(!PLANT_PREPASSED)
    out.mask = 0xFFFFFFFFu;
    return out;
}
