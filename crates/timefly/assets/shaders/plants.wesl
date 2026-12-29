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
// as scatter.wesl drops the boulders. All of it relative to the eye (`plant_from_eye`,
// `clip_from_eye`): a grass blade is two sheets under a millimetre apart, as little as an f32 step
// of a render-space height in the mountains. Bevy's visibility-range dither level is taken at the
// instance's origin when the pipeline crossfades (VISIBILITY_RANGE_DITHER: a pool with a dithered
// ScatterRange). No shadows. The position is `@invariant`: plants draw twice (below), and the
// two pipelines' depths must agree to the bit.
//
// The region camera's depth prepass (M4 Task 13c: Bevy's `DepthPrepass`, in which only plants
// draw; PREPASS_PIPELINE) writes every plant's depth before the main pass: Bevy's LOD dither,
// then `plant_samples`, the samples the fragment covers, as its sample mask. So the terrain and
// everything else behind the canopy fail the main pass's depth test before they shade. Then the
// main pass shades both trunks and foliage at the depth already recorded (PLANT_PREPASSED).
// A camera without the prepass writes depth and applies the same coverage mask itself.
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
//
// Near the camera (M5 Task 12a, natural.wesl, bindings 102 and 103) bark takes the generated
// bark detail in its tube's own coordinates (the uv `build.rs` gives bark: the share of the way
// round each stem, and the length up its spine; the colour's alpha the stem's circumference):
// wrapped round each stem a whole number of times, as near BARK_TILE_M across as it can be, and
// repeating every BARK_TILE_M up it, whichever way the stem runs, its ridges tilting the normal
// along the stem's own frame (from the screen-space derivatives); leaf cards take the leaf
// detail over the card, LEAF_REPEAT times each way or a leaf every LEAF_TILE_M on big cards;
// moss its detail laid over the cushion from above, every MOSS_TILE_M. The factor's mean is 1,
// so the colours above stay; the detail fades out with the pixel footprint and as the far colour
// comes in.
//
// A big leaf card (a tall tree's: LEAF_CARD_SHARE of its height across) fades out near the
// camera over a band scaled to its size (`card_near_band`), so a camera in a crown sees through
// the cards round it rather than filling the screen with them.

@if(!PLANT_CROWD)
import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag, mesh_normal_local_to_world};
@if(PLANT_CROWD && !PREPASS_PIPELINE)
import bevy_pbr::render::mesh_types::MESH_FLAGS_SHADOW_RECEIVER_BIT;
@if(VISIBILITY_RANGE_DITHER && !PLANT_CROWD)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
import bevy_pbr::render::mesh_view_bindings::view;
import package::view_capsule::view_capsule_fade;
@if(TABLE_TEXTURES)
import package::table::table_floats;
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
@if(!PREPASS_PIPELINE)
import package::daylight::daylight_share;
@if(!PREPASS_PIPELINE)
import package::natural::{
    NaturalDetail, natural_fade, natural_lod, natural_planar, natural_tangent_normal,
    natural_texels,
    NATURAL_DETAIL_SCALE,
};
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
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var palette: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> look: PlantLook;
// The natural surfaces' generated textures (M5 Task 12a, `textures.rs`).
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var natural_textures: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var natural_sampler: sampler;
// The view capsule (ruling R7-1, view_capsule.wesl): xyz the fly (render space), w how far
// short of it the capsule ends (negative: none). Its radii are look.fade.zw. `PLANT_VIEW_BUFFER`.
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<storage, read> plant_view: vec4<f32>;

fn plant_view_row() -> vec4<f32> {
    return plant_view;
}
}
@if(TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var plant_view: texture_2d<u32>;

fn plant_view_row() -> vec4<f32> {
    return table_floats(plant_view, 0u);
}
}

// Moss, bark and leaf in the shared array (`Natural::detail_layer` in textures.rs).
const NATURAL_MOSS: u32 = 10u;
const NATURAL_BARK: u32 = 14u;
const NATURAL_LEAF: u32 = 16u;
// Bark's texture is about this wide round a stem and repeats every this far up it (m).
const BARK_TILE_M: f32 = 1.5;
// A leaf card holds at least LEAF_REPEAT leaf textures each way, and on a big card one every
// LEAF_TILE_M (m); a card is about LEAF_CARD_SHARE of its plant's height across.
const LEAF_REPEAT: f32 = 2.0;
const LEAF_TILE_M: f32 = 1.0;
const LEAF_CARD_SHARE: f32 = 0.3;
// A leaf card's near fade band (look.fade.xy) grows with the card past this size (m).
const CARD_FADE_M: f32 = 1.0;
// Moss's texture repeats every this far over a cushion (m).
const MOSS_TILE_M: f32 = 0.4;
// The detail is whole below the first pixel footprint (m) and gone above the second.
const NATURAL_RANGE_M = vec2<f32>(0.03, 0.1);

// `PlantPart` in plants/material.rs: the vertex colour's red × 255.
const PART_BARK: u32 = 0u;
const PART_LEAF: u32 = 1u;
const PART_GRASS: u32 = 2u;
const PART_CAP: u32 = 3u;
const PART_ROCK: u32 = 4u;
const PART_FROND: u32 = 5u;
const PART_MOSS: u32 = 6u;
const PART_CROP: u32 = 7u;
const PART_PAINTED: u32 = 8u;

// `PaletteKind` in terrain/material.rs: a biome's three palette columns.
const PALETTE_CANOPY: u32 = 1u;
const PALETTE_ROCK: u32 = 2u;

// `PLANT_BARK_LINEAR`, `PLANT_CAP_LINEAR` and `PLANT_LARCH_LINEAR` in plants/material.rs.
const BARK_LINEAR: vec3<f32> = vec3<f32>(0.11, 0.08, 0.055);
const CAP_LINEAR: vec3<f32> = vec3<f32>(0.62, 0.5, 0.36);
// `PLANT_LARCH_LINEAR`: a larch's soft needles, for leaves whose colour alpha (`round`) is
// `LEAF_LARCH` (below one half) rather than `LEAF_CANOPY`.
const LARCH_LINEAR: vec3<f32> = vec3<f32>(0.125, 0.23, 0.055);
// `PLANT_BRACT_LINEAR`: a bougainvillea's bracts, for leaves whose alpha is `LEAF_BRACT`.
const BRACT_LINEAR: vec3<f32> = vec3<f32>(0.6, 0.035, 0.24);
// `PLANT_CHERRY_LINEAR`: cherry blossom, `LEAF_CHERRY`.
const CHERRY_LINEAR: vec3<f32> = vec3<f32>(0.9, 0.46, 0.59);
// `PLANT_JACARANDA_LINEAR`: a jacaranda's flowers, `LEAF_JACARANDA`.
const JACARANDA_LINEAR: vec3<f32> = vec3<f32>(0.3, 0.16, 0.68);
// `PLANT_GROVE_LINEAR`: the dark leaves of oranges and mangoes, `LEAF_GROVE`.
const GROVE_LINEAR: vec3<f32> = vec3<f32>(0.03, 0.105, 0.018);
// `PLANT_PERSIMMON_LINEAR`: a persimmon's last leaves, `LEAF_PERSIMMON`.
const PERSIMMON_LINEAR: vec3<f32> = vec3<f32>(0.42, 0.13, 0.025);
// `PLANT_ORCHARD_LINEAR`: a tended fruit tree's leaves, `LEAF_ORCHARD`.
const ORCHARD_LINEAR: vec3<f32> = vec3<f32>(0.075, 0.15, 0.03);

// The colour of leaves that keep their own, by their alpha (below one half).
fn own_leaf(tone: f32) -> vec3<f32> {
    if tone < 0.03125 { return LARCH_LINEAR; }
    if tone < 0.09375 { return GROVE_LINEAR; }
    if tone < 0.1875 { return JACARANDA_LINEAR; }
    if tone < 0.3125 { return BRACT_LINEAR; }
    if tone < 0.40625 { return CHERRY_LINEAR; }
    if tone < 0.453125 { return PERSIMMON_LINEAR; }
    return ORCHARD_LINEAR;
}

// `BASE_SHADE` and `BASE_SHADE_HEIGHT` in plants/material.rs.
const BASE_SHADE: f32 = 0.6;
const BASE_SHADE_HEIGHT: f32 = 0.15;

// `SWAY_SALT` in plants/material.rs.
const SWAY_SALT: u32 = 0x5a170b1du;

// `THIN_SALT` in plants/thinning.rs.
const THIN_SALT: u32 = 0x7a1c3e95u;

// `PLANT_SAMPLES` in plants/material.rs: foliage coverage is dithered over this many samples
// (the region camera's MSAA; with fewer, the extra bits are ignored).
@if(!TABLE_TEXTURES)
const PLANT_SAMPLES: u32 = 4u;
// WebGL2 has no sample masks: a fragment covers its whole pixel or none of it.
@if(TABLE_TEXTURES)
const PLANT_SAMPLES: u32 = 1u;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
    // `CrowdInstance` in plants/crowds.rs, one for each plant: where it stands (render space) and
    // its height (m), its turn about +y (radians), its tag, its LOD's dither level.
    @if(PLANT_CROWD)
    @location(6) place: vec4<f32>,
    @if(PLANT_CROWD)
    @location(7) yaw: f32,
    @if(PLANT_CROWD)
    @location(8) tag: u32,
    @if(PLANT_CROWD)
    @location(9) dither: i32,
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
    // xyz: the mesh's own position, before the sway, times the plant's height (m); w: the
    // plant's height (m).
    @location(10) local: vec4<f32>,
    // Bark: its stem's circumference (mesh units: the colour's alpha).
    @location(11) round: f32,
    @if(PLANT_CROWD)
    @location(12) @interpolate(flat) tag: u32,
}

// Where a plant stands, its tag and its normals: its own mesh instance's, or, in a crowd (one mesh
// instance for them all), the vertex buffer's.
@if(!PLANT_CROWD) {
fn vertex_transform(in: Vertex) -> mat4x4<f32> {
    return get_world_from_local(in.instance_index);
}

fn vertex_tag(in: Vertex) -> u32 {
    return get_tag(in.instance_index);
}

fn vertex_normal(in: Vertex) -> vec3<f32> {
    return mesh_normal_local_to_world(in.normal, in.instance_index);
}

fn fragment_tag(in: PlantVertexOutput) -> u32 {
    return get_tag(in.instance_index);
}

fn fragment_normal(in: PlantVertexOutput, normal: vec3<f32>) -> vec3<f32> {
    return mesh_normal_local_to_world(normal, in.instance_index);
}
}
@if(PLANT_CROWD)
fn vertex_transform_cs(in: Vertex, c: f32, s: f32) -> mat4x4<f32> {
    let cs = c * in.place.w;
    let ss = s * in.place.w;
    return mat4x4<f32>(
        vec4<f32>(cs, 0.0, -ss, 0.0),
        vec4<f32>(0.0, in.place.w, 0.0, 0.0),
        vec4<f32>(ss, 0.0, cs, 0.0),
        vec4<f32>(in.place.xyz, 1.0),
    );
}

@if(PLANT_CROWD)
fn vertex_normal_cs(n: vec3<f32>, c: f32, s: f32) -> vec3<f32> {
    return vec3<f32>(c * n.x + s * n.z, n.y, c * n.z - s * n.x);
}

@if(PLANT_CROWD)
fn fragment_tag(in: PlantVertexOutput) -> u32 {
    return in.tag;
}

// Without the plant's turn: only the bark's frame where its derivatives vanish asks for it.
@if(PLANT_CROWD && !PREPASS_PIPELINE)
fn fragment_normal(in: PlantVertexOutput, normal: vec3<f32>) -> vec3<f32> {
    return normal;
}

// A camera with a depth prepass uses the coverage already stored in depth.
struct PlantFragmentOutput {
    @location(0) color: vec4<f32>,
    @if(!PLANT_PREPASSED && !TABLE_TEXTURES)
    @builtin(sample_mask) mask: u32,
}

// The prepass's output: the samples the fragment covers, depth only.
@if(!TABLE_TEXTURES)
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

// Where the point `local` of a mesh placed by `world_from_local` lies from the eye at `eye`
// (render axes, m), after the curvature drop. The instance's origin less the eye comes first:
// the points of one plant share its rounding, so they keep their places to each other.
fn plant_from_eye(
    world_from_local: mat4x4<f32>, local: vec3<f32>, eye: vec3<f32>, earth_radius: f32,
) -> vec3<f32> {
    let origin = world_from_local[3].xyz - eye;
    let turned = mat3x3<f32>(
        world_from_local[0].xyz, world_from_local[1].xyz, world_from_local[2].xyz,
    ) * local;
    var p = origin + turned;
    p.y -= dot(p.xz, p.xz) / (2.0 * earth_radius);
    return p;
}

// The clip position of the point `p` from the eye (render axes, m): the view's turn, then its
// projection. `clip_from_world` would add the eye's height back and take it off again.
fn clip_from_eye(
    p: vec3<f32>, view_from_world: mat4x4<f32>, clip_from_view: mat4x4<f32>,
) -> vec4<f32> {
    let turn = mat3x3<f32>(
        view_from_world[0].xyz, view_from_world[1].xyz, view_from_world[2].xyz,
    );
    return clip_from_view * vec4<f32>(turn * p, 1.0);
}

@vertex
fn vertex(in: Vertex) -> PlantVertexOutput {
    @if(PLANT_CROWD)
    let yaw_c = cos(in.yaw);
    @if(PLANT_CROWD)
    let yaw_s = sin(in.yaw);
    @if(PLANT_CROWD)
    let world_from_local = vertex_transform_cs(in, yaw_c, yaw_s);
    @if(!PLANT_CROWD)
    let world_from_local = vertex_transform(in);
    @if(PLANT_CROWD)
    let tag = in.tag;
    @if(!PLANT_CROWD)
    let tag = vertex_tag(in);
    let seed = tag & 0xFFFFFFu;
    let bend = sway_offset(globals.time, seed, in.color.g, look.sway.x);
    let local = in.position + vec3<f32>(bend.x, 0.0, bend.y);
    let from_eye = plant_from_eye(world_from_local, local, view.world_position, look.sway.y);
    let world = view.world_position + from_eye;
    var out: PlantVertexOutput;
    out.position = clip_from_eye(from_eye, view.view_from_world, view.clip_from_view);
    out.world_position = vec4<f32>(world, 1.0);
    @if(PLANT_CROWD)
    out.world_normal = vertex_normal_cs(in.normal, yaw_c, yaw_s);
    @if(!PLANT_CROWD)
    out.world_normal = vertex_normal(in);
    out.uv = in.uv;
    out.height = in.position.y;
    @if(PLANT_CROWD)
    let plant_height = in.place.w;
    @if(!PLANT_CROWD)
    let plant_height = length(world_from_local[1].xyz);
    out.local = vec4<f32>(in.position * plant_height, plant_height);
    @if(!PLANT_CROWD)
    out.instance_index = in.instance_index;
    // Not the plant's number: Bevy's material code reads the mesh's flags there.
    @if(PLANT_CROWD)
    out.instance_index = 0u;
    @if(PLANT_CROWD)
    out.tag = tag;
    out.part = u32(round(in.color.r * 255.0));
    out.card = in.color.b;
    out.round = in.color.a;
    // The instance's distance and fade, at its origin, so the whole plant fades as one.
    let origin = world_from_local[3].xz - view.world_position.xz;
    out.distance = length(origin);
    out.fade = plant_fade(seed, out.distance);
    // Keep rows intact. Their 3D visibility range handles the fade on ascent.
    if out.part == PART_CROP {
        out.fade = 1.0;
    }
    if look.far.w > 0.0 {
        // Crowns share a tile mesh. Evaluate their fades at the geometry, in 3D,
        // so gaining altitude or crossing a tile boundary never reveals a whole tile.
        out.distance = length(from_eye);
        let outer = smoothstep(0.55 * look.far.w, look.far.w, out.distance);
        out.fade = smoothstep(look.far.x, look.far.y, out.distance)
            * (1.0 - outer) * (f32(tag & 255u) / 255.0);
    }
    @if(VISIBILITY_RANGE_DITHER && PLANT_CROWD)
    out.visibility_range_dither = in.dither;
    @if(VISIBILITY_RANGE_DITHER && !PLANT_CROWD)
    out.visibility_range_dither = get_visibility_range_dither_level(
        in.instance_index,
        world_from_local[3],
    );
    return out;
}

// Leaves, fronds and grass: masked, and faded near the camera.
fn is_foliage(part: u32) -> bool {
    return part == PART_LEAF || part == PART_FROND || part == PART_GRASS || part == PART_CROP;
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
    var shape = 1.0;
    if card > 0.5 {
        shape = card_coverage(uv, seed);
    }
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

// `card_near_band` in plants/material.rs: the near fade band `fade` (xy: gone at or nearer
// than x m, whole from y) for a fragment of a plant `height` m tall, on a leaf card if `card`:
// a card bigger than CARD_FADE_M (LEAF_CARD_SHARE of the height across) scales the band by its
// size over CARD_FADE_M; zw stay.
fn card_near_band(fade: vec4<f32>, card: f32, height: f32) -> vec4<f32> {
    let scale = select(1.0, max(LEAF_CARD_SHARE * height / CARD_FADE_M, 1.0), card > 0.5);
    return vec4<f32>(fade.xy * scale, fade.zw);
}

// Both a depth prepass and a camera drawing plants in one pass need this exact coverage.
fn coverage_mask(in: PlantVertexOutput) -> u32 {
    let seed = fragment_tag(in) & 0xFFFFFFu;
    return plant_samples(
        in.part, in.card, in.uv, seed, in.fade, in.world_position.xyz,
        view.world_position, in.position.xy, card_near_band(look.fade, in.card, in.local.w),
        plant_view_row(),
    );
}

@if(PREPASS_PIPELINE && TABLE_TEXTURES)
@fragment
fn fragment(in: PlantVertexOutput) {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    if coverage_mask(in) == 0u {
        discard;
    }
}

@if(PREPASS_PIPELINE && !TABLE_TEXTURES)
@fragment
fn fragment(in: PlantVertexOutput) -> PlantPrepassOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let mask = coverage_mask(in);
    if mask == 0u {
        discard;
    }
    var out: PlantPrepassOutput;
    out.mask = mask;
    return out;
}

// The size (m) of a pixel `distance` m from the camera, on a surface facing it.
fn pixel_footprint(distance: f32) -> f32 {
    return distance * 2.0 / max(view.clip_from_view[1][1] * view.viewport.w, 1e-6);
}

// The screen-space derivatives of a fragment's position and uv, taken before anything can
// discard or branch (derivatives need uniform control flow): the bark's frame.
struct PlantDerivatives {
    dp_dx: vec3<f32>,
    dp_dy: vec3<f32>,
    duv_dx: vec2<f32>,
    duv_dy: vec2<f32>,
}

// The unit directions along which `uv`'s u and v grow on the surface of normal `n` (world
// space), from the derivatives (the cotangent frame); the frame `fallback` where they vanish.
@if(!PREPASS_PIPELINE)
fn uv_frame(d: PlantDerivatives, n: vec3<f32>, fallback: mat2x3<f32>) -> mat2x3<f32> {
    let dp2perp = cross(d.dp_dy, n);
    let dp1perp = cross(n, d.dp_dx);
    let t = dp2perp * d.duv_dx.x + dp1perp * d.duv_dy.x;
    let b = dp2perp * d.duv_dx.y + dp1perp * d.duv_dy.y;
    if dot(t, t) < 1e-20 || dot(b, b) < 1e-20 {
        return fallback;
    }
    return mat2x3<f32>(normalize(t), normalize(b));
}

// The bark's, a leaf card's (`card`) or moss's detail at a fragment, over its normal `n` (world
// space). Bark: its tube's uv, wrapped round a whole number of times and scaled up the stem
// (module docs); its ridges tilt the normal along the stem's frame. A card: its own uv; its
// normal stays (its veins are shade only). Moss: laid over the cushion from above.
@if(!PREPASS_PIPELINE)
fn plant_detail(
    in: PlantVertexOutput, d: PlantDerivatives, card: bool, footprint: f32, n: vec3<f32>,
) -> NaturalDetail {
    var out: NaturalDetail;
    let height = in.local.w;
    if card {
        let card_m = LEAF_CARD_SHARE * height;
        let repeat = max(LEAF_REPEAT, card_m / LEAF_TILE_M);
        let t = natural_texels(
            natural_textures, natural_sampler, NATURAL_LEAF, in.uv * repeat,
            natural_lod(footprint, card_m / repeat),
        );
        out.factor = t[0].rgb * NATURAL_DETAIL_SCALE;
        out.normal = n;
        out.roughness = t[1].a;
        return out;
    }
    if in.part == PART_MOSS {
        let seed = fragment_tag(in) & 0xFFFFFFu;
        let shift = vec2<f32>(f32(seed & 1023u), f32((seed >> 10u) & 1023u)) / 1024.0;
        return natural_planar(
            natural_textures, natural_sampler, NATURAL_MOSS, in.local.xz / MOSS_TILE_M + shift,
            natural_lod(footprint, MOSS_TILE_M), n,
        );
    }
    // Round the stem a whole number of times, each as near BARK_TILE_M across as it can be.
    let around_m = max(in.round * height, 0.01);
    let wraps = max(round(around_m / BARK_TILE_M), 1.0);
    let uv = vec2<f32>(in.uv.x * wraps, in.uv.y * height / BARK_TILE_M);
    let t = natural_texels(
        natural_textures, natural_sampler, NATURAL_BARK, uv,
        natural_lod(footprint, min(BARK_TILE_M, around_m / wraps)),
    );
    let tn = natural_tangent_normal(t[1]);
    // The mesh's own frame round its up axis where the derivatives give none.
    let angle = atan2(in.local.z, in.local.x);
    let fallback = mat2x3<f32>(
        normalize(fragment_normal(in, vec3<f32>(-sin(angle), 0.0, cos(angle)))),
        normalize(fragment_normal(in, vec3<f32>(0.0, 1.0, 0.0))),
    );
    let frame = uv_frame(d, n, fallback);
    out.factor = t[0].rgb * NATURAL_DETAIL_SCALE;
    out.normal = normalize(frame[0] * tn.x + frame[1] * tn.y + n * tn.z);
    out.roughness = t[1].a;
    return out;
}

// The main pass.
@if(!PREPASS_PIPELINE)
@fragment
fn fragment(in: PlantVertexOutput, @builtin(front_facing) is_front: bool) -> PlantFragmentOutput {
    // First, before anything discards: the bark's frame.
    var derivatives: PlantDerivatives;
    derivatives.dp_dx = dpdx(in.world_position.xyz);
    derivatives.dp_dy = dpdy(in.world_position.xyz);
    derivatives.duv_dx = dpdx(in.uv);
    derivatives.duv_dy = dpdy(in.uv);
    // Bevy's LOD dither, as in the prepass, but not in foliage's pass: its depth test already
    // keeps only the samples the prepass drew.
    @if(VISIBILITY_RANGE_DITHER && !PLANT_PREPASSED)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let tag = fragment_tag(in);
    let biome = min(tag >> 27u, 11u);
    let era = min((tag >> 24u) & 7u, 5u);
    let seed = tag & 0xFFFFFFu;
    @if(!PLANT_PREPASSED)
    let mask = coverage_mask(in);
    @if(!PLANT_PREPASSED)
    if mask == 0u {
        discard;
    }
    let hue = signed_unit(seed) * look.light.y;
    let value = 1.0 + signed_unit(seed ^ 0x9E3779u) * look.light.z;
    let grounded = in.part == PART_BARK || in.part == PART_ROCK || in.part == PART_GRASS
        || in.part == PART_MOSS;
    let shade = select(1.0, base_shade(in.height), grounded);
    // A larch's needles, a bougainvillea's bracts and blossom keep their own colour, near and far (the
    // paint lightens a larch forest).
    let own = in.part == PART_LEAF && in.round < 0.5;
    let own_colour = own_leaf(in.round);
    // Far away the plant takes the terrain's painted canopy look: the flat canopy colour, lit
    // as level ground (ruling R9-1), so thinning forest melts into the paint.
    let far = smoothstep(look.far.x, look.far.y, in.distance) * look.far.z;
    var albedo = vec3<f32>(0.0);
    if in.part == PART_CROP {
        albedo = vec3<f32>(in.uv, in.round) * base_shade(in.height);
    } else {
        var near_albedo = vec3<f32>(0.0);
        if far < 1.0 {
            var base = own_colour;
            var turn = hue;
            if in.part == PART_PAINTED {
                base = vec3<f32>(in.uv, in.round);
                // Caps and petals keep close to their kind's colour.
                turn = 0.4 * hue;
            } else if !own {
                base = part_colour(in.part, biome, era);
            }
            near_albedo = max(turn_hue(base, turn), vec3<f32>(0.0)) * value * shade;
        }
        if far > 0.0 {
            var far_albedo = own_colour;
            if !own {
                far_albedo = part_colour(PART_LEAF, biome, era);
            }
            albedo = mix(near_albedo, far_albedo, far);
        } else {
            albedo = near_albedo;
        }
    }
    // The generated bark and leaf detail near the camera.
    var world_normal = normalize(in.world_normal);
    var roughness = -1.0;
    let footprint = pixel_footprint(length(in.world_position.xyz - view.world_position));
    let strength = (1.0 - smoothstep(NATURAL_RANGE_M.x, NATURAL_RANGE_M.y, footprint))
        * (1.0 - far);
    let card = in.part == PART_LEAF && in.card > 0.5;
    if strength > 0.0 && (in.part == PART_BARK || in.part == PART_MOSS || card) {
        let detail = plant_detail(in, derivatives, card, footprint, world_normal);
        let faded = natural_fade(detail, strength, world_normal, select(0.9, 0.8, card));
        albedo *= faded.factor;
        world_normal = faded.normal;
        roughness = faded.roughness;
    }

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = world_normal;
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
    // Those flags may be another mesh's; plants take shadows.
    @if(PLANT_CROWD)
    pbr_input.flags |= MESH_FLAGS_SHADOW_RECEIVER_BIT;
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0) * pbr_input.material.base_color;
    if roughness >= 0.0 {
        pbr_input.material.perceptual_roughness = roughness;
    }
    // After the double-sided flip, so a card's back face turns up too.
    pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), far));
    pbr_input.world_normal = normalize(mix(pbr_input.world_normal, vec3<f32>(0.0, 1.0, 0.0), far));
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.light.x * daylight_share()), color.a);
    var out: PlantFragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    @if(!PLANT_PREPASSED && !TABLE_TEXTURES)
    out.mask = mask;
    return out;
}
