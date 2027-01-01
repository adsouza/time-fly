// The region ground as it is drawn (M2 design §6.3, §6.4): CDLOD patches displaced in the vertex
// stage; in the fragment stage the paint that terrain.wesl saved in tiles, the natural surfaces'
// textures close up, and the light through Bevy's StandardMaterial PBR path (lights, shadows, fog,
// tonemapping).
//
// Every patch entity shares one grid mesh, whose positions are (i, 0, j) / quads, and one
// material. The entity's MeshTag indexes the patch buffer. The vertex math lives in
// terrain_cdlod.wesl, which terrain_prepass.wesl also calls, so shadows match.
//
// - paint (terrain/ground_tiles.rs): a pixel reads the tiles whose texels are about its size, the
//   two nearest levels blended; ground not painted yet at its level shows a coarser one.
// - light: Bevy PBR, then a soft three-band ramp on the diffuse illumination and a hue shift of
//   shadowed light toward the sky's cool, era-tinted zenith (TerrainLook, binding 106).
// - natural detail (M5 Task 12a): within NATURAL_RANGE_M of footprint, the natural surfaces'
//   textures (natural.wesl, bindings 110 and 111) multiply the paint and tilt the shading normal:
//   the two heaviest of the paint's shares are sampled, laid on the finest-cell lattice (so they
//   stay put as the render origin moves) or, for rock, projected along three axes. Their factor's
//   mean is 1, so the palette keeps the colour; snow covers them.
//
// The fragment stage binds four textures of its own (the paint's three and the natural array), so
// with Bevy's the pass stays within the 16 a stage that every WebGPU device has.

import package::terrain_cdlod::{
    SURVEY_SHORE_TAG, TerrainLook, TerrainParams, cdlod_vertex, fog_position,
    grid_index_of, origin_cells, to_local,
};
import package::terrain_table::{terrain_params, terrain_patch};
@if(TABLE_TEXTURES)
import package::table::table_floats;
import package::bed::{BedGround, BedPoint, bed_look};
import package::daylight::{caustics, daylight_share, under_water, water_depth};
import package::natural::{
    NaturalDetail, natural_fade, natural_lod, natural_mix, natural_planar, natural_triplanar,
};
import bevy_pbr::render::mesh_functions::{get_tag, get_world_from_local};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import package::waves::{reflected_sky, sky_share};
import bevy_pbr::render::mesh_view_bindings::view;
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_types::FOG_MODE_EXPONENTIAL_SQUARED;
@if(DISTANCE_FOG)
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var inner_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var apron_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> look: TerrainLook;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var inner_ecology: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var apron_ecology: texture_2d<f32>;
// The natural surfaces' generated textures (M5 Task 12a, `textures.rs`).
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var natural_textures: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var natural_sampler: sampler;
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var<storage, read> rail_cuts: array<vec4<f32>>;

fn rail_cut(row: u32) -> vec4<f32> {
    return rail_cuts[row];
}
}
@if(TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var rail_cuts: texture_2d<u32>;

fn rail_cut(row: u32) -> vec4<f32> {
    return table_floats(rail_cuts, row);
}
}
// The tiles' pages, PAGES_A_SIDE squared to a layer (terrain.wesl's `Texel` says what they hold).
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var saved_albedo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(117) var saved_shape: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(118) var saved_kinds: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(119) var saved_sampler: sampler;
fn saved_lens() -> vec2<f32> {
    return vec2<f32>(look.frame_north.w, max(look.frame_east.w, 1e-3));
}

@if(!TABLE_TEXTURES) {
struct SavedTable {
    // The view's `Detail` (select.rs): x: the levels coarser than its size a pixel reads; y: how many
    // times longer than a texel its stretch of ground may be, seen aslant.
    lens: vec4<f32>,
    // SLOTS squared to a level: x: the page plus 1, and from bit 16 how far it has faded in (of
    // 255); y: the tile's column and row over SLOTS, 16 bits each.
    slots: array<vec2<u32>, 18432>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(120) var<storage, read> saved_table: SavedTable;

fn saved_frame() -> u32 {
    return bitcast<u32>(saved_table.lens.z);
}

fn saved_slot(i: i32) -> vec2<u32> {
    return saved_table.slots[i];
}
}
// WebGL2 has no storage buffers, and the ground's textures are as many as it can bind: the table is
// the last layer of `saved_kinds`, its bytes four to a texel (`ground_tiles/render.rs`).
@if(TABLE_TEXTURES) {
const TABLE_SIDE_MASK: u32 = 511u;
const TABLE_SIDE_SHIFT: u32 = 9u;

fn saved_word_at(i: u32, layer: i32) -> u32 {
    let bytes = vec4<u32>(round(255.0 * textureLoad(
        saved_kinds,
        vec2<i32>(i32(i & TABLE_SIDE_MASK), i32(i >> TABLE_SIDE_SHIFT)),
        layer,
        0,
    )));
    return bytes.x | (bytes.y << 8u) | (bytes.z << 16u) | (bytes.w << 24u);
}

fn saved_word(i: i32) -> u32 {
    let layer = i32(textureNumLayers(saved_kinds)) - 1;
    return saved_word_at(u32(i), layer);
}

fn saved_frame() -> u32 {
    return saved_word(2);
}

fn saved_slot(i: i32) -> vec2<u32> {
    let layer = i32(textureNumLayers(saved_kinds)) - 1;
    let base = 4u + 2u * u32(i);
    return vec2<u32>(saved_word_at(base, layer), saved_word_at(base + 1u, layer));
}
}

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

// A tile of level `k` is PAGE_OWN texels of 2^k finest cells a side, in a page with a border for
// the filter (`ground_tiles.rs`).
const FINEST: i32 = -5;
const COARSEST: i32 = 12;
const PAGE: i32 = 256;
const PAGE_OWN: i32 = 248;
const PAGE_BORDER: i32 = 4;
const PAGES_A_SIDE: i32 = 2;
const SLOTS: i32 = 32;
const FADE_FRAMES: f32 = 12.0;
// terrain.wesl's.
const GROUND_ROUGHNESS: f32 = 0.95;
const GROUND_GLOSS_RANGE: f32 = 0.6;
// The real water's roughness and reflectance (`water_material`).
const WATER_ROUGHNESS: f32 = 0.12;
const WATER_REFLECTANCE: f32 = 0.35355;
// Over these pixel footprints (m) a canal narrows to less than its paint's texels, and then its
// water counts by its share of the ground: counted only where it is whole, it dried up a few
// hundred metres off (Suzhou, 2026-12-24).
const THIN_WATER_M: vec2<f32> = vec2<f32>(2.0, 10.0);

// The natural surfaces' detail layers in the shared array (`Natural::detail_layer` in
// textures.rs), in `Paint.natural`'s order: weights 0 to 5 are layers 0, 2, ... 10.
const NATURAL_SOIL: u32 = 0u;
const NATURAL_SAND: u32 = 2u;
const NATURAL_ROCK_FACE: u32 = 4u;
const NATURAL_GRAVEL: u32 = 6u;
const NATURAL_GRASS: u32 = 8u;
const NATURAL_MOSS: u32 = 10u;
// The ground's textures repeat every this many finest cells (16 × 0.286 m = 4.6 m), the rock's
// every NATURAL_ROCK_CELLS (9.2 m), each a power of two so the lattice wraps whole tiles.
const NATURAL_GROUND_CELLS: u32 = 16u;
const NATURAL_ROCK_CELLS: u32 = 32u;
// The detail is whole below the first pixel footprint (m) and gone above the second: past it
// the far terrain keeps the palette only (the plan's fallback, and its cost bound).
const NATURAL_RANGE_M = vec2<f32>(0.25, 0.6);
// How strongly the detail's normal tilts the shading (1: as generated).
const NATURAL_NORMAL_STRENGTH: f32 = 0.5;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct TerrainVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    // The unmorphed patch grid index, interpolated: integer lines are the triangle edges.
    @location(1) grid: vec2<f32>,
    @location(2) @interpolate(flat) lod: u32,
    @location(3) @interpolate(flat) instance_index: u32,
    // The position in finest cells from the render origin's cell (`CdlodVertex.cells`).
    @location(4) cells: vec2<f32>,
    // The detail relief in the drawn height.
    @location(5) relief: f32,
    // Where `cells` counts from (`CdlodVertex.anchor`).
    @location(6) @interpolate(flat) anchor: vec2<i32>,
    // `CdlodVertex.river_drop`: added back to the paint's height.
    @location(7) river_drop: f32,
}

@vertex
fn vertex(in: Vertex) -> TerrainVertexOutput {
    let params = terrain_params();
    let tag = get_tag(in.instance_index);
    if tag == SURVEY_SHORE_TAG {
        // Keep the surveyed outline and height, but evaluate the same ground
        // paint on both sides of the join. Cells are relative to the render
        // origin, just as for a patch with zero anchor and no morph or relief.
        var bank: TerrainVertexOutput;
        bank.world_position = get_world_from_local(in.instance_index) * vec4<f32>(in.position, 1.0);
        bank.position = position_world_to_clip(bank.world_position.xyz);
        bank.instance_index = in.instance_index;
        bank.cells = bank.world_position.xz / params.lattice.x;
        bank.grid = bank.cells;
        return bank;
    }
    let inst = terrain_patch(tag);
    let grid_index = grid_index_of(in.position, params);
    let v = cdlod_vertex(
        grid_index, inst, params, inner_height, apron_height, inner_ecology, apron_ecology, true,
    );
    var out: TerrainVertexOutput;
    out.world_position = vec4<f32>(v.world, 1.0);
    out.position = position_world_to_clip(v.world);
    out.grid = vec2<f32>(grid_index);
    out.lod = inst.cells.z;
    out.instance_index = in.instance_index;
    out.cells = v.cells;
    out.anchor = v.anchor;
    out.river_drop = v.river_drop;
    out.relief = v.relief;
    return out;
}

// The natural surfaces' textures at a pixel (M5 Task 12a): the two heaviest of `paint`'s
// weights, sampled and mixed by their shares, over the shading normal `n`. `cell` and `offset`
// are the pixel's finest cells and fraction, `quad` the finest quad (m), `height` the surface's
// height (m) for the rock's side projections, `footprint` the pixel's size (m).
fn natural_detail(
    weights_a: vec3<f32>,
    weights_b: vec3<f32>,
    cell: vec2<u32>,
    offset: vec2<f32>,
    quad: f32,
    height: f32,
    footprint: f32,
    n: vec3<f32>,
) -> NaturalDetail {
    let w = array<f32, 6>(
        weights_a.x, weights_a.y, weights_a.z, weights_b.x, weights_b.y, weights_b.z,
    );
    var first = 0u;
    for (var i = 1u; i < 6u; i++) {
        if w[i] > w[first] {
            first = i;
        }
    }
    var second = select(0u, 1u, first == 0u);
    for (var i = 0u; i < 6u; i++) {
        if i != first && w[i] > w[second] {
            second = i;
        }
    }
    let a = natural_surface(first, cell, offset, quad, height, footprint, n);
    let share = w[second] / max(w[first] + w[second], 1e-6);
    if share <= 0.02 {
        return a;
    }
    let b = natural_surface(second, cell, offset, quad, height, footprint, n);
    return natural_mix(a, b, share);
}

// Natural surface `i` (`Paint.natural`'s order) at a pixel: rock projected along three axes on
// a lattice-wrapped position, the rest laid flat on the lattice.
fn natural_surface(
    i: u32,
    cell: vec2<u32>,
    offset: vec2<f32>,
    quad: f32,
    height: f32,
    footprint: f32,
    n: vec3<f32>,
) -> NaturalDetail {
    let layer = 2u * i;
    if layer == NATURAL_ROCK_FACE {
        let tile = f32(NATURAL_ROCK_CELLS);
        let xz = (vec2<f32>(cell & vec2<u32>(NATURAL_ROCK_CELLS - 1u)) + offset) * quad;
        let tile_m = tile * quad;
        let p = vec3<f32>(xz.x, height, xz.y);
        return natural_triplanar(
            natural_textures, natural_sampler, layer, p, n, tile_m,
            natural_lod(footprint, tile_m),
        );
    }
    let tile = f32(NATURAL_GROUND_CELLS);
    let uv = (vec2<f32>(cell & vec2<u32>(NATURAL_GROUND_CELLS - 1u)) + offset) / tile;
    return natural_planar(
        natural_textures, natural_sampler, layer, uv, natural_lod(footprint, tile * quad), n,
    );
}

// The ramp: illumination l (1 = a surface facing the sun; level ground in the region's sun is
// about 0.55 with the ambient) pulled toward three soft bands: shade, half-light and full light.
// Level ground sits inside the middle band, so slopes turned to or from the sun step out of it.
//
// `floor_level` is the shade band's level (0.27 for everything but snow) and `lift` the height
// of the first step; the half-light band stays at 0.58 and full light at 1.0 (floor + lift = 0.58),
// so only the shade is lifted.
fn ramp(l: f32, floor_level: f32, lift: f32) -> f32 {
    let banded = floor_level + lift * smoothstep(0.22, 0.38, l) + 0.42 * smoothstep(0.70, 0.86, l);
    let bands = banded + max(l - 1.0, 0.0);
    return mix(l, bands, look.light.y);
}

// Repaints PBR light: the ramp on the illumination, then a hue shift of shadowed light.
// Snow (0..1) lifts the ramp's shade floor to look.relief.z (the half-light and full-light bands stay put) and takes
// look.relief.w of the shadow hue.
// Under water the light is measured against the daylight that reaches there
// (`daylight::daylight_share`), and the shade keeps the water's hue, not the sky's.
fn paint_light(lit: vec3<f32>, albedo: vec3<f32>, snow: f32) -> vec3<f32> {
    let full = look.light.x * daylight_share();
    let l = dot(lit, LUMA) / max(dot(albedo, LUMA), 1e-4) / max(full, 1e-6);
    let lift = mix(0.31, 0.58 - look.relief.z, snow);
    let min_shade = mix(0.20, look.relief.z, snow);
    let ramp_level = max(ramp(l, mix(0.27, look.relief.z, snow), lift), min_shade);
    // In deep shade `lit` is nearly all blue sky ambient, and scaling it up to the ramp's floor
    // would amplify that blue (vivid blotches on shaded cliffs). Below l = 0.15 the colour comes
    // from the albedo in full-sun light instead, at the same luminance; at and above 0.15 it is
    // the scaled `lit` exactly.
    let scaled = lit * (ramp_level / max(l, 1e-4));
    let in_sun_colour = albedo * (full * ramp_level);
    var c = mix(in_sun_colour, scaled, smoothstep(0.05, 0.15, l));
    if under_water() {
        return scaled;
    }
    let shade = 1.0 - smoothstep(0.12, 0.6, l);
    c = c * mix(vec3<f32>(1.0), look.shadow.rgb, shade * look.shadow.a * mix(1.0, look.relief.w, snow));
    return c;
}

// Distance to the nearest triangle edge in pixels: grid lines and the (i, j)-(i+1, j+1) diagonal.
// `grid_width` is `fwidth(grid)`, taken by the caller before any per-pixel branch.
fn edge_pixels(grid: vec2<f32>, grid_width: vec2<f32>) -> f32 {
    let f = fract(grid);
    let w = max(grid_width, vec2<f32>(1e-6));
    let along = min(f, vec2<f32>(1.0) - f) / w;
    let diagonal = abs(f.x - f.y) / max(length(w), 1e-6);
    return min(min(along.x, along.y), diagonal);
}

// A colour per LOD for the wireframe view.
fn lod_tint(lod: u32) -> vec3<f32> {
    let h = f32(lod) * 0.13;
    return vec3<f32>(0.5) + 0.4 * cos(6.2831853 * (vec3<f32>(h) + vec3<f32>(0.0, 0.33, 0.67)));
}

@if(DISTANCE_FOG)
fn use_fog_only(fog_world: vec3<f32>) -> bool {
    // Exponential-squared fog leaves at most exp(-8) of the terrain lighting (0.034%).
    // Use the same remapped position and density as Bevy, including at high altitudes.
    let scaled_ray = (fog_world - view.world_position.xyz) * fog.be.x;
    return fog.mode == FOG_MODE_EXPONENTIAL_SQUARED && fog.base_color.a >= 1.0
        && dot(scaled_ray, scaled_ray) >= 8.0;
}

// How far (m) from the camera the ground opens over a subway stair: as far as the stairs under it
// are drawn (`subway::INSIDE_M`). An opening has an aperture no ground reaches.
const STAIR_RANGE_M: f32 = 300.0;
const OPEN_TO_THE_SKY_M: f32 = 1.0e4;

// Match railways/mountain.rs. Preserve the hillside above a lined bore.
fn in_rail_cut(xz: vec2<f32>, height: f32, away: f32) -> bool {
    let header = rail_cut(0);
    if header.z == 0.0 { return false; }
    let p = xz - header.xy;
    let cell = floor(p / header.w) + vec2<f32>(header.z * 0.5);
    if any(cell < vec2<f32>(0.0)) || any(cell >= vec2<f32>(header.z)) { return false; }
    let bin = rail_cut(1u + u32(cell.y * header.z + cell.x));
    for (var i = 0u; i < u32(bin.y); i += 1u) {
        let k = u32(bin.x) + 2u*i;
        let a = rail_cut(k);
        let b = rail_cut(k+1u);
        if b.w > OPEN_TO_THE_SKY_M && away > STAIR_RANGE_M { continue; }
        let axis = b.xz - a.xz;
        let t = dot(p-a.xz, axis) / max(dot(axis, axis), 0.0001);
        if t < 0.0 || t > 1.0 { continue; }
        let point = mix(a.xyz, b.xyz, t);
        let d = p-point.xz;
        if dot(d,d) < a.w*a.w && height < point.y+b.w { return true; }
    }
    return false;
}

// Whether the ground at `xz` lies across a mine's mouth (timefly_landmarks::mouth).
fn in_mouth(xz: vec2<f32>, height: f32) -> bool {
    for (var i = 0u; i < 4u; i += 2u) {
        let a = look.mouths[i];
        if a.w == 0.0 { return false; }
        let b = look.mouths[i + 1u];
        let axis = b.xz - a.xz;
        let t = dot(xz - a.xz, axis) / dot(axis, axis);
        if t < 0.0 || t > 1.0 { continue; }
        let foot = mix(a.xyz, b.xyz, t);
        if distance(xz, foot.xz) < a.w && height < foot.y + b.w { return true; }
    }
    return false;
}

// The paint at a pixel, as it is saved.
struct Saved {
    albedo: vec4<f32>,
    shape: vec4<f32>,
    kinds: vec4<f32>,
}

// Where a place is saved at a level.
struct SavedPlace {
    // 0 where it isn't, up to 1 as its tile fades in.
    fade: f32,
    level: i32,
    layer: i32,
    uv: vec2<f32>,
    // `uv`'s change to the next pixel right and down.
    dx: vec2<f32>,
    dy: vec2<f32>,
}

// The ground a pixel covers, by its cells' change to the next pixel right and down.
struct PixelGround {
    dx: vec2<f32>,
    dy: vec2<f32>,
    // Its longest side, and the texel it is read at (cells).
    long: f32,
    texel: f32,
}

// The texel is as large as the short side, and as the long one over the view's stretch: the filter
// reads along that.
fn pixel_ground(dx: vec2<f32>, dy: vec2<f32>) -> PixelGround {
    let sum = dot(dx, dx) + dot(dy, dy);
    let area = abs(dx.x * dy.y - dx.y * dy.x);
    let long = max(sqrt(0.5 * (sum + sqrt(max(sum * sum - 4.0 * area * area, 0.0)))), 1e-6);
    return PixelGround(dx, dy, long, length(vec2<f32>(area / long, long / saved_lens().y)));
}

// The finest level from `k` up that holds a place.
fn saved_place(first: i32, cell: vec2<i32>, offset: vec2<f32>, pixel: PixelGround) -> SavedPlace {
    var out: SavedPlace;
    // In whole texels of the finest level and a fraction.
    let finer = offset * exp2(-f32(FINEST));
    let place = (cell << vec2<u32>(u32(-FINEST))) + vec2<i32>(floor(finer));
    @if(TABLE_TEXTURES)
    let table_layer = i32(textureNumLayers(saved_kinds)) - 1;
    for (var k = first; k <= COARSEST; k += 1) {
        let span = PAGE_OWN << u32(k - FINEST);
        let tile = place / span;
        let slot = tile & vec2<i32>(SLOTS - 1);
        let idx = ((k - FINEST) * SLOTS + slot.y) * SLOTS + slot.x;
        let high = vec2<u32>(tile / SLOTS);
        var entry: vec2<u32>;
        @if(!TABLE_TEXTURES) {
        entry = saved_slot(idx);
        if (entry.x & 0xffffu) == 0u || entry.y != (high.x | (high.y << 16u)) {
            continue;
        }
        }
        @if(TABLE_TEXTURES) {
        let base = 4u + 2u * u32(idx);
        let entry_x = saved_word_at(base, table_layer);
        if (entry_x & 0xffffu) == 0u {
            continue;
        }
        let entry_y = saved_word_at(base + 1u, table_layer);
        if entry_y != (high.x | (high.y << 16u)) {
            continue;
        }
        entry = vec2<u32>(entry_x, entry_y);
        }
        let code = entry.x >> 16u;
        if code == 0xffffu {
            out.fade = 1.0;
        } else {
            @if(!TABLE_TEXTURES)
            let frame = saved_frame();
            @if(TABLE_TEXTURES)
            let frame = saved_word_at(2u, table_layer);
            let age = (frame - code) & 0x7fffu;
            out.fade = min(f32(age + 1u) / FADE_FRAMES, 1.0);
        }
        out.level = k;
        let page = i32(entry.x & 0xffffu) - 1;
        out.layer = page / (PAGES_A_SIDE * PAGES_A_SIDE);
        let corner = vec2<i32>(page, page / PAGES_A_SIDE) % PAGES_A_SIDE * PAGE + PAGE_BORDER;
        let texel = (vec2<f32>(place - tile * span) + fract(finer)) * exp2(f32(FINEST - k));
        let side = f32(PAGES_A_SIDE * PAGE);
        out.uv = (texel + vec2<f32>(corner)) / side;
        // The filter stays on the page: half its reach, and half a texel, within the border.
        let reach = f32(2 * PAGE_BORDER - 1);
        let shrink = min(exp2(-f32(k)), reach / pixel.long) / side;
        out.dx = pixel.dx * shrink;
        out.dy = pixel.dy * shrink;
        return out;
    }
    return out;
}

fn saved_read(at: SavedPlace, near: bool) -> Saved {
    var out: Saved;
    out.albedo = textureSampleGrad(saved_albedo, saved_sampler, at.uv, at.layer, at.dx, at.dy);
    out.shape = textureSampleGrad(saved_shape, saved_sampler, at.uv, at.layer, at.dx, at.dy);
    if near { out.kinds = textureSampleGrad(saved_kinds, saved_sampler, at.uv, at.layer, at.dx, at.dy); }
    return out;
}

fn saved_at(cell: vec2<i32>, offset: vec2<f32>, pixel: PixelGround, near: bool) -> Saved {
    let wanted = clamp(
        log2(max(pixel.texel, 1e-3)) + saved_lens().x,
        f32(FINEST), f32(COARSEST),
    );
    let k = i32(floor(wanted));
    let fine = saved_place(k, cell, offset, pixel);
    if fine.fade <= 0.0 {
        // Nothing yet: the cloud hides a region until its ground is there.
        return Saved(
            vec4<f32>(0.2, 0.22, 0.15, 128.0 / 255.0), vec4<f32>(0.5, 0.5, 1.0, 0.0), vec4<f32>(0.0),
        );
    }
    var out = saved_read(fine, near);
    let frac = wanted - f32(k);
    let level_blend = select(1.0, 1.0 - smoothstep(0.75, 1.0, frac), fine.level == k);
    let finer = min(level_blend, fine.fade);
    if finer < 1.0 {
        let coarse = saved_place(fine.level + 1, cell, offset, pixel);
        if coarse.fade > 0.0 {
            let under = saved_read(coarse, near);
            out.albedo = mix(under.albedo, out.albedo, finer);
            out.shape = mix(under.shape, out.shape, finer);
            out.kinds = mix(under.kinds, out.kinds, finer);
        }
    }
    return out;
}

@fragment
fn fragment(in: TerrainVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let params = terrain_params();
    let wireframe = params.shading.x > 0.0;
    let fog_world = fog_position(params, in.world_position.xyz);
    // Take derivatives before the per-pixel branch so all lanes in a quad participate.
    let quad = params.lattice.x;
    let footprint = length(fwidth(in.cells)) * quad;
    let pixel = pixel_ground(dpdx(in.cells), dpdy(in.cells));
    let grid_width = fwidth(in.grid);
    // A discard anywhere in the shader costs hidden-surface removal on Apple's GPUs, so only the
    // patches a hole touches have one (terrain/holes.rs). Discard before fog, tile sampling, and PBR.
    @if(!SOLID_GROUND) {
        let xz = to_local(params, in.world_position.xz);
        let away = distance(in.world_position.xz, params.camera.xz);
        if in_rail_cut(xz, in.world_position.y, away) || in_mouth(xz, in.world_position.y) { discard; }
    }
    @if(DISTANCE_FOG)
    if !wireframe && use_fog_only(fog_world) {
        // Reuse the main pass's fog (including sun scattering and its shadows) and tonemapping.
        // The opaque terrain still writes its real depth and covers the same pixels.
        var fog_input = pbr_input_new();
        fog_input.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        fog_input.world_position = vec4<f32>(fog_world, 1.0);
        fog_input.frag_coord = in.position;
        var out: FragmentOutput;
        out.color = main_pass_post_lighting_processing(
            fog_input, vec4<f32>(fog.base_color.rgb, 1.0),
        );
        return out;
    }

    // The pixel on the finest-cell lattice: whole cells from the root's corner and a fraction,
    // from its cells off the camera's anchor (exact at the vertices, interpolated between).
    let cell_floor = floor(in.cells);
    let cell = vec2<i32>(origin_cells(params)) + in.anchor + vec2<i32>(cell_floor);
    let offset = in.cells - cell_floor;
    let near = footprint < NATURAL_RANGE_M.y && !wireframe;
    let saved = saved_at(cell, offset, pixel, near);
    let cover = (saved.albedo.a * 255.0 - 128.0) / 127.0;
    let snow = max(cover, 0.0);
    var albedo = saved.albedo.rgb;
    let gloss = max(-cover, 0.0);
    // A painted canal is both bare and as glossy as can be; a wet bank is only glossy. Its edge,
    // where the filter mixes it with the bank, is as smooth as it or as dull as the bank: anything
    // between spread the sun's glare into a white line along it. A thin one far off is all edge.
    let canal = select(min(gloss, saved.shape.w), 0.0, wireframe || under_water());
    let thin = smoothstep(THIN_WATER_M.x, THIN_WATER_M.y, footprint);
    let still_water = mix(smoothstep(0.7, 0.98, canal), canal, thin);
    let dull = GROUND_ROUGHNESS - GROUND_GLOSS_RANGE * gloss * (1.0 - saved.shape.w);
    var roughness = mix(
        select(dull, WATER_ROUGHNESS, canal > 0.7), mix(dull, WATER_ROUGHNESS, still_water), thin,
    );

    // The saved normal has the ground's slope (exaggerated for shading), relief and dunes; the
    // curvature's tilt d/R goes by the camera. A surveyed shore's flat bank has no slope: the
    // saved one is the harbour bed's beneath its edge.
    let d = in.world_position.xz - params.camera.xz;
    let lean = saved.shape.xy * 2.0 - 1.0;
    let up = sqrt(max(1.0 - dot(lean, lean), 1e-3));
    let shore = get_tag(in.instance_index) == SURVEY_SHORE_TAG;
    let ground_tilt = select(lean / up, vec2<f32>(0.0), shore);
    let tilt = ground_tilt * (1.0 - smoothstep(0.4, 0.7, canal)) + d / params.lattice.z;
    var shading_normal = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));

    // The natural surfaces' detail, near the camera only, under the snow.
    let natural_strength = (1.0 - smoothstep(NATURAL_RANGE_M.x, NATURAL_RANGE_M.y, footprint))
        * (1.0 - snow) * (1.0 - saved.shape.w);
    let bed_here = under_water() && !wireframe && params.bed_depths.z > 0.0;
    if bed_here {
        // The nymph's bed takes the place of the region's paint, whose hue still shows.
        let slope = length(shading_normal.xz) / max(shading_normal.y, 0.05);
        let bed = bed_look(
            BedGround(params.bed_shallow, params.bed_deep, params.bed_depths),
            BedPoint(cell, offset, quad, water_depth(in.world_position.y), slope, footprint),
        );
        let paint = albedo / max(dot(albedo, LUMA), 1e-3) * dot(bed.albedo, LUMA);
        albedo = mix(bed.albedo, paint, 0.25);
        let stony = bed.shares.z + bed.shares.w;
        let seen = 1.0 - smoothstep(NATURAL_RANGE_M.x, NATURAL_RANGE_M.y, footprint);
        if stony > 0.05 && seen > 0.0 {
            let height = in.world_position.y + dot(d, d) / (2.0 * params.lattice.z) - in.relief
                + in.river_drop;
            let detail = natural_fade(
                natural_detail(
                    vec3<f32>(0.0, 0.0, bed.shares.w), vec3<f32>(bed.shares.z, 0.0, 0.0),
                    vec2<u32>(cell), offset, quad, height, footprint, shading_normal,
                ),
                stony * seen, shading_normal, GROUND_ROUGHNESS,
            );
            albedo *= detail.factor;
            shading_normal = detail.normal;
        }
        shading_normal = normalize(shading_normal - vec3<f32>(bed.slope.x, 0.0, bed.slope.y));
        roughness = GROUND_ROUGHNESS;
    } else if near && natural_strength > 0.0 {
        // The terrain's own height: without the relief and the river floors' lowering.
        let height = in.world_position.y + dot(d, d) / (2.0 * params.lattice.z) - in.relief
            + in.river_drop;
        let grass = saved.shape.z;
        let moss = max(1.0 - grass - dot(saved.kinds, vec4<f32>(1.0)), 0.0);
        let detail = natural_fade(
            natural_detail(
                saved.kinds.xyz, vec3<f32>(saved.kinds.w, grass, moss), vec2<u32>(cell), offset,
                quad, height, footprint, shading_normal,
            ),
            natural_strength, shading_normal, GROUND_ROUGHNESS,
        );
        albedo *= detail.factor;
        shading_normal = normalize(mix(shading_normal, detail.normal, NATURAL_NORMAL_STRENGTH));
        roughness += detail.roughness - GROUND_ROUGHNESS;
    }
    if wireframe {
        albedo = mix(albedo, lod_tint(in.lod), 0.55);
    }

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = shading_normal;
    @if(VERTEX_UVS_A)
    mesh.uv = in.grid / params.lattice.w;
    @if(VERTEX_UVS_B)
    mesh.uv_b = in.grid / params.lattice.w;
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = 0;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    pbr_input.material.perceptual_roughness = roughness;
    pbr_input.material.reflectance =
        mix(pbr_input.material.reflectance, vec3<f32>(WATER_REFLECTANCE), still_water);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0) * pbr_input.material.base_color;

    var out: FragmentOutput;
    let lit = apply_pbr_lighting(pbr_input);
    out.color = vec4<f32>(paint_light(lit.rgb, pbr_input.material.base_color.rgb, snow), lit.a);
    if still_water > 0.0 {
        // As water.wesl lights the real water, which it runs into.
        let v = normalize(view.world_position - in.world_position.xyz);
        let sky = reflected_sky(shading_normal, v, look.sky_zenith.rgb, look.sky_horizon.rgb);
        let water = mix(lit.rgb, sky, sky_share(shading_normal, v, look.sky_zenith.w));
        out.color = vec4<f32>(mix(out.color.rgb, water, still_water), lit.a);
    }
    out.color = vec4<f32>(out.color.rgb * caustics(in.world_position.xyz, shading_normal), out.color.a);
    pbr_input.world_position = vec4<f32>(fog_world, 1.0);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    if wireframe {
        let line = 1.0 - smoothstep(0.5, 1.5, edge_pixels(in.grid, grid_width));
        out.color = vec4<f32>(mix(out.color.rgb, vec3<f32>(0.02, 0.02, 0.03), line * 0.85), out.color.a);
    }
    return out;
}
