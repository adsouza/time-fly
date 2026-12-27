// The globe surfaces (spec §7.1, §9), one material per shader def:
//   PLATE_PIECES  the deep-time globe's rigid plates, as level-of-detail patches per plate
//   OCEAN_SHELL   the continuous ocean beneath them
//   RECENT_GLOBE  the fixed geographic globe of the ICE-6G_C path (level-of-detail patches)
//   COMPOSITE     the bridge crossfade of the recent and deep views
//
// The sampling rules mirror timefly_core::globe; validity arrives as CPU-decided flags.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::view;
import package::noise::gradient_noise3;
@if(TABLE_TEXTURES)
import package::table::{stacked_floats, stacked_row, stacked_word, table_floats, table_row};
import package::globe_lod::{GLOBE_PATCH_QUADS, GlobePatch, LodVertex, lod_position, lod_vertex};

struct GlobeParams {
    // World direction toward the sun.
    sun_dir: vec4<f32>,
    // Deep: (younger anomaly m, older anomaly m, older weight, cube size).
    // Recent: (0, 0, older weight, cube size). Composite: (0, 0, deep weight, 0).
    endpoint: vec4<f32>,
    // (radius km, exaggeration, ocean fallback m, ocean shell depth km).
    shape: vec4<f32>,
    // x > 0.5: verification view (plates draw their plate index, the ocean shell blue).
    debug: vec4<f32>,
    // Continuous detail: (x > 0.5 once the 5' overview is bound, y the deep endpoints that read
    // present-day ETOPO: bit 0 younger, bit 1 older, 0, 0).
    detail: vec4<f32>,
    // Detail seeds: (region seed for geographic keys, 0, 0, 0).
    seeds: vec4<u32>,
    // The tile clipmap's valid nodes per level (timefly_core::region::clip): (first row, first
    // column, rows, columns) of the 1' and 2' levels; no rows when the level is unused.
    clip_fine: vec4<f32>,
    clip_coarse: vec4<f32>,
    // The era's rivers and lakes (timefly_core::hydrology::globe_water): (strength, river
    // buckets per face side, data texture width, where the run caps start in river_points);
    // strength 0 draws none.
    water: vec4<f32>,
    // The handoff paint (globe::paint): (strength, 0, 0, 0); strength 0 keeps the globe's own
    // palette.
    paint: vec4<f32>,
}

fn debug_view() -> bool {
    return params.debug.x > 0.5;
}

// The globe bench's cost probes (material::PROBE_*), in params.debug.y.
const PROBE_NO_PLATE_DETAIL: u32 = 1u;
const PROBE_FLAT_GAP_LAND: u32 = 2u;
const PROBE_NO_RIVERS: u32 = 4u;

fn probe_on(bit: u32) -> bool {
    return (u32(params.debug.y) & bit) != 0u;
}

// Verification colour of a plate: (index + 1) in base 16 over red and green, blue zero.
fn plate_id_color(index: u32) -> vec4<f32> {
    let k = index + 1u;
    return vec4<f32>(f32(k % 16u) / 15.0, f32((k / 16u) % 16u) / 15.0, 0.0, 1.0);
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: GlobeParams;

@if(COMPOSITE) {
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var recent_view: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var deep_view: texture_2d<f32>;
}
@else {
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var frame_a: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var sampler_a: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var frame_b: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var sampler_b: sampler;
}

@if(PLATE_PIECES || RECENT_GLOBE) {
// The 5' present-day overview (R16Float, its node lattice as texels).
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var overview: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(8) var overview_sampler: sampler;
}

@if(PLATE_PIECES || RECENT_GLOBE) {
// The tile clipmap (timefly_core::region::clip): 1' and 2' ETOPO tile nodes near the fly
// (R16Float, toroidal: node (row, col) at texel (row, col) mod CLIP_SIZE, repeat sampling), and
// each 5-degree tile's weight (R8Unorm, 72 x 36, a texel per tile): 1 once its nodes are its own.
@group(constants::MATERIAL_BIND_GROUP) @binding(9) var clip_fine: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var clip_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(11) var clip_coarse: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(12) var tile_weights: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(13) var tile_weight_sampler: sampler;
}

@if(RECENT_GLOBE) {
// The present-day ICE-6G frame (timeline frame 0).
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var present_frame: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var present_sampler: sampler;
}

@if(PLATE_PIECES || RECENT_GLOBE) {
// The selected level-of-detail patches (globe_lod.wesl), slot i drawn by MeshTag i. A plate
// patch carries its plate index in cells.x >> 4; an empty slot has no cells per face.
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(14) var<storage, read> globe_patches: array<GlobePatch>;

fn globe_patch(i: u32) -> GlobePatch {
    return globe_patches[i];
}
}
}

@if(TABLE_TEXTURES && RECENT_GLOBE) {
@group(constants::MATERIAL_BIND_GROUP) @binding(14) var globe_patches: texture_2d<u32>;

fn globe_patch(i: u32) -> GlobePatch {
    return GlobePatch(table_row(globe_patches, 2u * i), table_floats(globe_patches, 2u * i + 1u));
}
}

// The plates' five tables take one of WebGL2's 16 textures, a layer each
// (`PlateMaterial::tables`): bindings 14, 5, 6, 15 and 18 elsewhere.
@if(TABLE_TEXTURES && PLATE_PIECES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(14) var plate_tables: texture_2d_array<u32>;

const PATCHES_LAYER: i32 = 0;
const PLATES_LAYER: i32 = 1;
const LIST_FLAGS_LAYER: i32 = 2;
const FOOTPRINTS_LAYER: i32 = 3;
const ERA_PLATES_LAYER: i32 = 4;

fn globe_patch(i: u32) -> GlobePatch {
    return GlobePatch(
        stacked_row(plate_tables, PATCHES_LAYER, 2u * i),
        stacked_floats(plate_tables, PATCHES_LAYER, 2u * i + 1u),
    );
}
}

// ---------------------------------------------------------------------------------------------
// Painterly palette (approved art direction B), precomputed in linear space from sRGB.
const LOWLAND: vec3<f32> = vec3<f32>(0.158961, 0.274677, 0.072272);  // #6f8f4c
const DRY: vec3<f32> = vec3<f32>(0.760525, 0.417885, 0.090842);      // #e2ad55
const HIGHLAND: vec3<f32> = vec3<f32>(0.571125, 0.366253, 0.158961); // #c7a36f
const PEAK: vec3<f32> = vec3<f32>(0.485150, 0.291771, 0.479320);     // #b993b8
const SHALLOW: vec3<f32> = vec3<f32>(0.049707, 0.274677, 0.351533);  // #3f8fa0
const DEEP: vec3<f32> = vec3<f32>(0.013702, 0.049707, 0.132868);     // #1f3f66 at -4000 m
const ICE: vec3<f32> = vec3<f32>(0.854993, 0.904661, 0.955973);      // #eef4fa
const SHADOW_TINT: vec3<f32> = vec3<f32>(0.104616, 0.042311, 0.084376); // #5b3a52

fn land_albedo(elev_m: f32) -> vec3<f32> {
    var c = mix(LOWLAND, DRY, smoothstep(250.0, 1100.0, elev_m));
    c = mix(c, HIGHLAND, smoothstep(1500.0, 2800.0, elev_m));
    c = mix(c, PEAK, smoothstep(3200.0, 5200.0, elev_m));
    return c;
}

fn water_albedo(elev_m: f32) -> vec3<f32> {
    let t = clamp(-elev_m / 4000.0, 0.0, 1.0);
    return mix(SHALLOW, DEEP, sqrt(t));
}

fn ice_albedo() -> vec3<f32> {
    return ICE;
}

fn hash3(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453);
}

fn value_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let n000 = hash3(i);
    let n100 = hash3(i + vec3<f32>(1.0, 0.0, 0.0));
    let n010 = hash3(i + vec3<f32>(0.0, 1.0, 0.0));
    let n110 = hash3(i + vec3<f32>(1.0, 1.0, 0.0));
    let n001 = hash3(i + vec3<f32>(0.0, 0.0, 1.0));
    let n101 = hash3(i + vec3<f32>(1.0, 0.0, 1.0));
    let n011 = hash3(i + vec3<f32>(0.0, 1.0, 1.0));
    let n111 = hash3(i + vec3<f32>(1.0, 1.0, 1.0));
    let x00 = mix(n000, n100, u.x);
    let x10 = mix(n010, n110, u.x);
    let x01 = mix(n001, n101, u.x);
    let x11 = mix(n011, n111, u.x);
    return mix(mix(x00, x10, u.y), mix(x01, x11, u.y), u.z);
}

// Low-amplitude brush noise in [-1, 1], anchored to the surface (plate-fixed or geographic).
fn brush(d: vec3<f32>) -> f32 {
    let broad = value_noise(d * 36.0);
    let streak = value_noise(d * vec3<f32>(150.0, 55.0, 150.0));
    return (broad * 0.6 + streak * 0.4) * 2.0 - 1.0;
}

// Soft ramped diffuse with hue-shifted shadows toward #5b3a52, plus brush noise.
fn painterly(albedo: vec3<f32>, n: vec3<f32>, sun: vec3<f32>, anchor: vec3<f32>) -> vec3<f32> {
    let ndl = dot(n, sun);
    let ramp = smoothstep(-0.25, 0.65, ndl);
    let shadow = mix(albedo * 0.35, SHADOW_TINT, 0.5) * mix(0.55, 1.0, smoothstep(-0.7, -0.1, ndl));
    var c = mix(shadow, albedo, ramp);
    c = c * (1.0 + 0.06 * brush(anchor));
    return c;
}

fn tangent_frame(p: vec3<f32>) -> mat2x3<f32> {
    var up = vec3<f32>(0.0, 1.0, 0.0);
    if abs(p.y) > 0.9 {
        up = vec3<f32>(1.0, 0.0, 0.0);
    }
    let t1 = normalize(cross(up, p));
    let t2 = cross(p, t1);
    return mat2x3<f32>(t1, t2);
}

// Normal of the displaced sphere from central differences of the radial lift `dh` (km) over a
// step of `eps` radians in each tangent direction.
fn normal_from_lifts(p: vec3<f32>, frame: mat2x3<f32>, dh1: f32, dh2: f32, eps: f32) -> vec3<f32> {
    let scale = 1.0 / (2.0 * eps * params.shape.x);
    return normalize(p - frame[0] * (dh1 * scale) - frame[1] * (dh2 * scale));
}

fn quat_rotate(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn lift_km(elev_m: f32) -> f32 {
    return max(elev_m, 0.0) * params.shape.y / 1000.0;
}

fn sun() -> vec3<f32> {
    return normalize(params.sun_dir.xyz);
}

// ---------------------------------------------------------------------------------------------
// Continuous detail (owner's option A, 2026-12-04): close up, the globe draws finer than its
// 1-degree frames, fading each finer level in only once the pixels can resolve it, so the
// land stays sharp down to the dive and never shimmers from orbit.
//   - Present-day terrain comes from the 5' overview where the region reads ETOPO too: the
//     recent globe (overview + Topo_era - Topo_present, RecentField) and the deep bridge
//     endpoint (DeepField::endpoint_sample).
//   - Below the source spacing, the region's own detail noise (Detail::detail_m, same
//     constants, seeds and lattice keys) adds relief, and the coastline rule lets it draw
//     fractal coasts only where the source data is uncertain.

@if(PLATE_PIECES || RECENT_GLOBE || OCEAN_SHELL) {
// timefly_core::region::frame::EARTH_RADIUS_M.
const EARTH_RADIUS_M: f32 = 6371000.0;
// timefly_core::region::coarse::DEEP_SPACING_M: the PaleoDEMs' spacing.
const DEEP_SPACING_M: f32 = 111000.0;
// The 5' overview's node spacing (TileSet::overview_spacing_m of the baked 2161 x 4321 grid).
const OVERVIEW_SPACING_M: f32 = 9266.244;
// timefly_worldgen::generate::detail_mirror (Detail::detail_m).
const PLAINS_RELIEF: f32 = 0.004;
const PLAINS_FULL_M: f32 = 500.0;
const PLAINS_FLOOR: f32 = 0.1;
const MOUNTAIN_RELIEF: f32 = 0.02;
const MOUNTAIN_START_M: f32 = 1000.0;
const MOUNTAIN_FULL_M: f32 = 2000.0;
const SLOPE_START: f32 = 0.01;
const SLOPE_FULL: f32 = 0.03;
const RIDGED_MEAN: f32 = 0.678;
const RIDGE_SALT: u32 = 0xC2B2AE35u;
// timefly_core::region::noise::octave_seed's step.
const OCTAVE_SEED_STEP: u32 = 0x9E3779B9u;
// The finest detail octave: past 10 below 111 km (about 110 m) nothing on the globe resolves it.
const DETAIL_MAX_OCTAVES: u32 = 11u;

fn overview_bound() -> bool {
    return params.detail.x > 0.5;
}

// How much of a level with features `spacing_m` apart a pixel `footprint_m` wide shows: none
// below two pixels a feature (it would alias), all from four. The region keeps octaves down to
// two texels (octaves_for); this is that rule made continuous.
fn level_weight(spacing_m: f32, footprint_m: f32) -> f32 {
    return smoothstep(2.0 * footprint_m, 4.0 * footprint_m, spacing_m);
}

// The ground width of one pixel (m) at unit direction `p`, from its screen-space change. Taken
// along the steeper screen axis, so an oblique view never aliases.
fn pixel_footprint_m(dpx: vec3<f32>, dpy: vec3<f32>) -> f32 {
    return max(length(dpx), length(dpy)) * EARTH_RADIUS_M;
}

// Gradient noise of one octave: `cells` lattice cells per Earth radius along unit `p`.
fn octave_noise(p: vec3<f32>, cells: f32, seed: u32) -> f32 {
    let s = p * cells;
    let c = floor(s);
    return gradient_noise3(vec3<i32>(c), s - c, seed);
}

// Detail::detail_m with each octave weighted by level_weight instead of a fixed count: raw
// fBm octaves on plains, ridged ones in mountains (high or steep land), from `spacing_m` down.
fn detail_m(p: vec3<f32>, seed: u32, spacing_m: f32, coarse_m: f32, slope: f32, footprint_m: f32) -> f32 {
    var mountain = 0.0;
    if coarse_m > 0.0 {
        mountain = max(
            smoothstep(MOUNTAIN_START_M, MOUNTAIN_FULL_M, coarse_m),
            smoothstep(SLOPE_START, SLOPE_FULL, slope)
        );
    }
    var plains = 0.0;
    var ridges = 0.0;
    var amp = 1.0;
    var cell_m = spacing_m;
    for (var i = 0u; i < DETAIL_MAX_OCTAVES; i++) {
        let w = level_weight(cell_m, footprint_m);
        if w <= 0.0 {
            break;
        }
        let cells = EARTH_RADIUS_M / cell_m;
        if mountain < 1.0 {
            plains += w * amp * octave_noise(p, cells, seed + i * OCTAVE_SEED_STEP);
        }
        if mountain > 0.0 {
            let r = 1.0 - abs(octave_noise(p, cells, (seed ^ RIDGE_SALT) + i * OCTAVE_SEED_STEP));
            ridges += w * amp * (r * r - RIDGED_MEAN);
        }
        amp *= 0.5;
        cell_m *= 0.5;
    }
    let plains_amp = PLAINS_RELIEF * spacing_m * clamp(abs(coarse_m) / PLAINS_FULL_M, PLAINS_FLOOR, 1.0);
    return (1.0 - mountain) * plains_amp * plains + mountain * MOUNTAIN_RELIEF * spacing_m * ridges;
}

// timefly_worldgen::generate::coastline_clamp.
fn coastline_clamp(h: f32, c: vec4<f32>) -> f32 {
    if all(c > vec4<f32>(0.0)) {
        return max(h, 1.0);
    }
    if all(c < vec4<f32>(0.0)) {
        return min(h, -1.0);
    }
    return h;
}

// detail::paleo_height: relief limited by the neighbourhood's, so a trough between land
// corners survives.
fn paleo_height(center: f32, detail: f32, c: vec4<f32>) -> f32 {
    let low = min(center, min(min(c.x, c.y), min(c.z, c.w)));
    let high = max(center, max(max(c.x, c.y), max(c.z, c.w)));
    let lo = min(low, 1.0) + min(detail, 0.0) * smoothstep(0.0, 1.0, -low);
    let hi = max(high, -1.0) + max(detail, 0.0) * smoothstep(0.0, 1.0, high);
    return clamp(center + detail, lo, hi);
}

// The four coastline corners' directions: `spacing_m / 2` along both tangents of `p`.
fn corner_dirs(p: vec3<f32>, spacing_m: f32) -> array<vec3<f32>, 4> {
    let f = tangent_frame(p);
    let off = spacing_m / (2.0 * EARTH_RADIUS_M);
    return array<vec3<f32>, 4>(
        normalize(p + (f[0] + f[1]) * off),
        normalize(p + (-f[0] + f[1]) * off),
        normalize(p + (f[0] - f[1]) * off),
        normalize(p + (-f[0] - f[1]) * off)
    );
}

// The coarse slope (m/m) from the corners, as the region's terrain() reckons it.
fn corner_slope(c: vec4<f32>, spacing_m: f32) -> f32 {
    let gx = ((c.x + c.z) - (c.y + c.w)) / (2.0 * spacing_m);
    let gz = ((c.x + c.y) - (c.z + c.w)) / (2.0 * spacing_m);
    return length(vec2<f32>(gx, gz));
}

// Bump-mapped normal (Mikkelsen 2010, surface gradient from screen derivatives): `n` the
// coarse normal, `dpx`/`dpy` the surface position's and `dhx`/`dhy` the extra radial lift's
// screen derivatives (km).
fn bump_normal(n: vec3<f32>, dpx: vec3<f32>, dpy: vec3<f32>, dhx: f32, dhy: f32) -> vec3<f32> {
    let r1 = cross(dpy, n);
    let r2 = cross(n, dpx);
    let det = dot(dpx, r1);
    if abs(det) < 1e-12 {
        return n;
    }
    let grad = sign(det) * (dhx * r1 + dhy * r2);
    return normalize(abs(det) * n - grad);
}
}

@if(PLATE_PIECES || RECENT_GLOBE) {
// The overview's present-day elevation (m) at render direction `d`: node (row, col) at
// lat 90 - row / per_deg, lon col / per_deg - 180, sampled at texel centres (TileSet's
// sample_overview, render axes as timefly_core::geo).
fn overview_m(d: vec3<f32>) -> f32 {
    let dims = vec2<f32>(textureDimensions(overview));
    let per_deg = (dims.y - 1.0) / 180.0;
    let lat = degrees(asin(clamp(d.y, -1.0, 1.0)));
    let lon = degrees(atan2(d.x, d.z));
    let node = vec2<f32>((lon + 180.0) * per_deg, (90.0 - lat) * per_deg);
    return textureSampleLevel(overview, overview_sampler, (node + 0.5) / dims, 0.0).r;
}

// timefly_core::region::clip and region::tiles.
const CLIP_SIZE: f32 = 1080.0;
const CLIP_MIN_VALID_NODES: f32 = 64.0;
const TILE_NODES_PER_DEG: f32 = 60.0;
const TILE_SPACING_M: f32 = 1852.0;

fn clip_bound() -> bool {
    return params.clip_coarse.z > 0.0 || params.clip_fine.z > 0.0;
}

// How much of a level's valid nodes `rect` (first row, first column, rows, columns) covers
// fractional node `node` (row, column) on a level `ncols` columns round: 1 inside, fading out
// before the edge so the bilinear taps stay inside.
fn clip_cover(rect: vec4<f32>, node: vec2<f32>, ncols: f32) -> f32 {
    if rect.z < CLIP_MIN_VALID_NODES || rect.w < CLIP_MIN_VALID_NODES {
        return 0.0;
    }
    let half = (rect.zw - 1.0) * 0.5;
    let centre = rect.xy + half;
    let dr = abs(node.x - centre.x);
    let dc0 = node.y - centre.y;
    let dc = abs(dc0 - ncols * round(dc0 / ncols));
    let edge = max(dr / half.x, dc / half.y);
    return 1.0 - smoothstep(0.8, 0.95, edge);
}

// The clipmap at render direction `d` for a pixel `footprint_m` wide: (present-day elevation m,
// weight). Each level shows once the pixels resolve it (level_weight); the weight is 0 where
// neither does, outside the windows, or over a tile whose nodes are not yet its own.
fn clip_sample(d: vec3<f32>, footprint_m: f32) -> vec2<f32> {
    let lat = degrees(asin(clamp(d.y, -1.0, 1.0)));
    let lon = degrees(atan2(d.x, d.z));
    let fine = vec2<f32>((90.0 - lat) * TILE_NODES_PER_DEG, (lon + 180.0) * TILE_NODES_PER_DEG);
    let coarse = fine * 0.5;
    let a = clip_cover(params.clip_coarse, coarse, 180.0 * TILE_NODES_PER_DEG)
        * level_weight(2.0 * TILE_SPACING_M, footprint_m);
    let b = clip_cover(params.clip_fine, fine, 360.0 * TILE_NODES_PER_DEG)
        * level_weight(TILE_SPACING_M, footprint_m);
    let wa = a * (1.0 - b);
    if wa + b <= 0.0 {
        return vec2<f32>(0.0, 0.0);
    }
    let e2 = textureSampleLevel(clip_coarse, clip_sampler, (coarse.yx + 0.5) / CLIP_SIZE, 0.0).r;
    let e1 = textureSampleLevel(clip_fine, clip_sampler, (fine.yx + 0.5) / CLIP_SIZE, 0.0).r;
    let uv = vec2<f32>((lon + 180.0) / 360.0, (90.0 - lat) / 180.0);
    let tile = textureSampleLevel(tile_weights, tile_weight_sampler, uv, 0.0).r;
    return vec2<f32>((wa * e2 + b * e1) / (wa + b), max(a, b) * tile);
}

// The clipmap's elevation at `d` where it covers, else the overview's: the tile path's corners.
fn clip_or_overview_m(d: vec3<f32>, footprint_m: f32) -> f32 {
    let c = clip_sample(d, footprint_m);
    return select(overview_m(d), c.x, c.y > 0.0);
}
}

@if(PLATE_PIECES || OCEAN_SHELL) {
// Gap land's detailed elevation (m) at era direction `d` for a pixel `footprint_m` wide: what
// plates draw near a seam (the region seed's detail at the era direction, through the
// coastline rule), on the frames' own elevation (gap_base_m), so the land skirts and the ocean
// shell uncover between plates carries the same relief as the plates around it.
fn gap_fine(d: vec3<f32>, footprint_m: f32) -> f32 {
    let w = params.endpoint.z;
    let bits = u32(params.detail.y);
    let etopo = select(0.0, 1.0 - w, (bits & 1u) != 0u) + select(0.0, w, (bits & 2u) != 0u);
    let paleo = etopo < 0.5;
    let spacing = select(OVERVIEW_SPACING_M, DEEP_SPACING_M, paleo);
    let center = gap_base_m(d);
    let first = level_weight(spacing, footprint_m);
    if first <= 0.0 {
        return center;
    }
    let cd = corner_dirs(d, spacing);
    let c = vec4<f32>(gap_base_m(cd[0]), gap_base_m(cd[1]), gap_base_m(cd[2]), gap_base_m(cd[3]));
    let detail = detail_m(d, params.seeds.x, spacing, center, corner_slope(c, spacing), footprint_m);
    let h = select(coastline_clamp(center + detail, c), paleo_height(center, detail, c), paleo);
    return mix(center, h, first);
}

// Gap land's (normal, detailed elevation m) at era direction `d`: the normal from forward
// differences a pixel apart, since the callers branch (no screen derivatives there). Three
// detailed heights, not central differences' five: each is a detail fBm over five frame reads,
// and gap land under the plates' rims and in their gaps cost the 66 Ma globe ~3 ms (Plan B
// step 6); a half-pixel shift of the normal does not show.
fn gap_shade(d: vec3<f32>, footprint_m: f32) -> vec4<f32> {
    if probe_on(PROBE_FLAT_GAP_LAND) {
        // No level is fine enough to show past a footprint this wide: the bare frames' height.
        return vec4<f32>(d, gap_fine(d, 1.0e9));
    }
    let fine = gap_fine(d, footprint_m);
    let eps = max(footprint_m, 1.0) / EARTH_RADIUS_M;
    let frame = tangent_frame(d);
    let here = lift_km(fine);
    // normal_from_lifts takes rises over 2·eps.
    let dh1 = 2.0 * (lift_km(gap_fine(normalize(d + frame[0] * eps), footprint_m)) - here);
    let dh2 = 2.0 * (lift_km(gap_fine(normalize(d + frame[1] * eps), footprint_m)) - here);
    return vec4<f32>(normal_from_lifts(d, frame, dh1, dh2, eps), fine);
}
}

@if(PLATE_PIECES || RECENT_GLOBE || OCEAN_SHELL) {
// plate_lod::footprint_cell and globe_water::bucket_of: the cube tie rule of dir_to_texel, in
// f32.
fn footprint_cell(p: vec3<f32>, n: u32) -> u32 {
    let a = abs(p);
    var face = 5u;
    var sc = -p.x / a.z;
    var tc = -p.y / a.z;
    if a.x >= a.y && a.x >= a.z {
        if p.x > 0.0 {
            face = 0u;
            sc = -p.z / a.x;
        } else {
            face = 1u;
            sc = p.z / a.x;
        }
        tc = -p.y / a.x;
    } else if a.y >= a.z {
        sc = p.x / a.y;
        if p.y > 0.0 {
            face = 2u;
            tc = p.z / a.y;
        } else {
            face = 3u;
            tc = -p.z / a.y;
        }
    } else if p.z > 0.0 {
        face = 4u;
        sc = p.x / a.z;
    }
    let last = f32(n) - 1.0;
    let col = u32(clamp(floor((sc + 1.0) * 0.5 * f32(n)), 0.0, last));
    let row = u32(clamp(floor((tc + 1.0) * 0.5 * f32(n)), 0.0, last));
    return (face * n + row) * n + col;
}

// The era's water (timefly_core::hydrology::globe_water::GlobeWater): lake levels per lattice
// node as a cube, and the rivers' bucket lists and points as data textures read by index.
@group(constants::MATERIAL_BIND_GROUP) @binding(19) var lake_levels: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(20) var lake_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(21) var river_index: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(22) var river_points: texture_2d<f32>;
// The era's region colours (globe::paint): linear colour, alpha 1 on land the era's biomes
// cover and 0 at sea; read with the lakes' sampler.
@group(constants::MATERIAL_BIND_GROUP) @binding(23) var region_paint: texture_cube<f32>;

// The half width (m) of the thinnest drawn river: hydraulic_geometry's 5 * sqrt(Q) at
// hydrology::params::APRON_RIVER_MIN_DISCHARGE_M3S (50 m3/s), halved.
const RIVER_MIN_HALF_M: f32 = 17.68;
// From orbit a river draws wider than its channel, by its size: the thinnest at 0.45 of a pixel
// each side, growing with the square root of its width up to RIVER_MAX_HALF_PIXELS.
const RIVER_MIN_HALF_PIXELS: f32 = 0.45;
const RIVER_MAX_HALF_PIXELS: f32 = 1.5;
// And stronger by its size: the thinnest at this opacity, full from ten times its width.
const RIVER_MIN_ALPHA: f32 = 0.5;
// globe_water::RIVER_BUCKET_MARGIN_M: how far past its half width a segment is listed in a
// bucket. No river draws farther out, so none is cut at a bucket's edge: where its pixel-wide
// width would reach past it (pixels of a few km), it draws thinner and fainter.
const RIVER_BUCKET_MARGIN_M: f32 = 8000.0;
// The lake shores' own irregularity: noise at the lake lattice's spacing (and half of it),
// shifting the shore by up to this share of the footprint's ramp, so a lake on flat ground is
// not drawn as the bilinear blur of its lattice cells.
const LAKE_SHORE_NOISE: f32 = 0.8;
const LAKE_SHORE_SEED: u32 = 0x5A17C0A5u;
// The shore's blend where no screen derivative is at hand (skirts, gap land), as a share of the
// detail noise's reach; elsewhere a pixel's own change of lake_margin_m antialiases it.
const LAKE_SHORE_SOFT: f32 = 0.06;
// The least shore blend, as a share of the detail noise's reach: where a pixel quad's margins
// all sit at the clamp, fwidth gives nothing and a hairline of land would show through.
const LAKE_SHORE_MIN: f32 = 0.02;
// The depth (m) whose water tint every lake takes: about a shelf sea's, so lakes read as the
// same water as the sea beside them rather than as lighter, greener pools.
const LAKE_TINT_DEPTH_M: f32 = 600.0;

fn water_on() -> bool {
    return params.water.x > 0.0;
}

// The land's albedo at era direction `d` and height `elev_m`: the globe's own palette, blended
// near the dive toward the colour the era's regions paint there (the handoff, globe::paint), so
// the land above the cloud reads as the land below it.
fn painted_land(d: vec3<f32>, elev_m: f32) -> vec3<f32> {
    let own = land_albedo(elev_m);
    let k = min(params.paint.x, 1.0);
    if k <= 0.0 {
        return own;
    }
    let p = normalize(d);
    var region = textureSampleLevel(region_paint, lake_sampler, p, 0.0);
    // Inside one colour's wide patch (globe::paint::mark_varied leaves its texels whole) the
    // warped read would find the same colour: only elsewhere is the warp worth its noise.
    if region.a < PAINT_WHOLE {
        region = textureSampleLevel(region_paint, lake_sampler, paint_warp(p), 0.0);
    }
    return mix(own, region.rgb, region.a * k);
}

// A bilinear read of the paint at or above this alpha took only whole texels
// (globe::paint::PAINT_VARIED_ALPHA marks the rest a step lower).
const PAINT_WHOLE: f32 = 0.998;

// The region's class warp (timefly_worldgen::generate::detail_mirror::CLASS_WARP and
// CLASS_WARP_SEED, its three coarsest octaves): cell size and amplitude (m) per octave. A
// region reads its climate and zonal biomes through it, so the paint's lookup takes it too:
// the biome edges wander as the region's do, not along the cube's texel rows (the staircase
// and the straight zonal seams of the first renders). The 3 km octave is below a pixel here.
const PAINT_WARP_SEED: u32 = 0x5EEDC1A5u;
const PAINT_WARP_CELL_0: f32 = 90000.0;
const PAINT_WARP_AMP_0: f32 = 30000.0;
const PAINT_WARP_CELL_1: f32 = 30000.0;
const PAINT_WARP_AMP_1: f32 = 12000.0;
const PAINT_WARP_CELL_2: f32 = 9000.0;
const PAINT_WARP_AMP_2: f32 = 4000.0;

fn paint_warp_octave(p: vec3<f32>, cell_m: f32, amp_m: f32, k: u32) -> vec3<f32> {
    let cells = EARTH_RADIUS_M / cell_m;
    let seed = PAINT_WARP_SEED + 3u * k;
    return amp_m * vec3<f32>(
        octave_noise(p, cells, seed),
        octave_noise(p, cells, seed + 1u),
        octave_noise(p, cells, seed + 2u),
    );
}

// Unit direction `p` displaced as a region's `class_warp` displaces it.
fn paint_warp(p: vec3<f32>) -> vec3<f32> {
    let offset = paint_warp_octave(p, PAINT_WARP_CELL_0, PAINT_WARP_AMP_0, 0u)
        + paint_warp_octave(p, PAINT_WARP_CELL_1, PAINT_WARP_AMP_1, 1u)
        + paint_warp_octave(p, PAINT_WARP_CELL_2, PAINT_WARP_AMP_2, 2u);
    return p + offset / EARTH_RADIUS_M;
}

// globe::water::DATA_TEXTURE_WIDTH, as a power of two: texel `i` of a data texture is a shift
// and a mask away, where a division by the width in params.water.z would cost each read.
const WATER_DATA_WIDTH_LOG2: u32 = 10u;

fn water_texel(i: u32) -> vec2<u32> {
    return vec2<u32>(i & ((1u << WATER_DATA_WIDTH_LOG2) - 1u), i >> WATER_DATA_WIDTH_LOG2);
}

// The lake level (m, at the era's sea level) at era direction `d`: the highest of the four
// lattice nodes a bilinear sample reads (GlobeWater::lake_level_at), far below any ground off
// the lakes.
@if(!TABLE_TEXTURES)
fn lake_level_m(d: vec3<f32>) -> f32 {
    let g = textureGather(0, lake_levels, lake_sampler, d);
    return max(max(g.x, g.y), max(g.z, g.w));
}

// WebGL2 has no textureGather: each node is sampled at its own place on `d`'s cube face.
@if(TABLE_TEXTURES)
fn lake_level_m(d: vec3<f32>) -> f32 {
    let a = abs(d);
    // The face's axis, and the two across it.
    let z = a.z >= max(a.x, a.y);
    let y = !z && a.y >= a.x;
    let v = select(select(d.xyz, d.yzx, y), d.zxy, z);
    let n = f32(textureDimensions(lake_levels).x);
    let node = floor((v.yz / abs(v.x) + 1.0) * 0.5 * n - 0.5);
    var level = -1e30;
    for (var i = 0u; i < 4u; i += 1u) {
        let across = (node + vec2<f32>(vec2<u32>(i & 1u, i >> 1u)) + 0.5) * 2.0 / n - 1.0;
        let p = vec3<f32>(sign(v.x), across);
        let at = select(select(p.xyz, p.zxy, y), p.yzx, z);
        level = max(level, textureSampleLevel(lake_levels, lake_sampler, at, 0.0).r);
    }
    return level;
}

// globe_water::RIVER_RUN_SEGMENTS.
const RIVER_RUN_SEGMENTS: u32 = 16u;

// How much of the pixel at era direction `d` a river covers (0..1), `dpx` and `dpy` the
// direction's change per screen pixel: each segment of the runs listed in the pixel's bucket as
// a capsule of its channel's half width drawn wider and
// fainter from orbit by its size, with a pixel-wide soft edge. Widths count in pixels across
// the river, measured along its own normal, so a river seen edge-on toward the horizon stays a
// pixel-wide line. A run whose cap (GlobeWater::runs, after the points from params.water.w) lies
// farther than its reach and the widest drawn width is skipped whole.
fn river_cover(d: vec3<f32>, dpx: vec3<f32>, dpy: vec3<f32>) -> f32 {
    if probe_on(PROBE_NO_RIVERS) {
        return 0.0;
    }
    let bucket = footprint_cell(d, max(u32(params.water.y), 1u));
    let first = textureLoad(river_index, water_texel(bucket), 0).r;
    let last = textureLoad(river_index, water_texel(bucket + 1u), 0).r;
    let radius_m = params.shape.x * 1000.0;
    let radius2 = radius_m * radius_m;
    let run_base = u32(params.water.w);
    // No segment's drawn width and soft edge reach past this many metres beyond its half width:
    // at most RIVER_MAX_HALF_PIXELS plus half a pixel, of a pixel no wider than √2 × pixel_m
    // across the segment, and never past the bucket margin.
    let pixel_m = max(length(dpx), length(dpy)) * radius_m;
    let margin_m = min(
        1.5 * (RIVER_MAX_HALF_PIXELS + 0.5) * max(pixel_m, 1.0),
        RIVER_BUCKET_MARGIN_M,
    );
    var cover = 0.0;
    for (var k = first; k < last; k += 1u) {
        let run = textureLoad(river_index, water_texel(k), 0).r;
        let cap = textureLoad(river_points, water_texel(run_base + run), 0);
        let reach_m = cap.w + margin_m;
        let to_cap = d - cap.xyz;
        if dot(to_cap, to_cap) * radius2 > reach_m * reach_m {
            continue;
        }
        // Each point is read once: a segment's end is the next one's start.
        let seg0 = run * RIVER_RUN_SEGMENTS;
        let end = min(seg0 + RIVER_RUN_SEGMENTS, run_base - 1u);
        var a = textureLoad(river_points, water_texel(seg0), 0);
        for (var seg = seg0; seg < end; seg += 1u) {
            let b = textureLoad(river_points, water_texel(seg + 1u), 0);
            // A chain's last point starts no segment.
            if a.w >= 0.0 {
                let ab = b.xyz - a.xyz;
                let t = clamp(dot(d - a.xyz, ab) / max(dot(ab, ab), 1e-20), 0.0, 1.0);
                // The chord to the segment itself: a segment a few hundred metres long bows
                // off the sphere by millimetres.
                let off = d - (a.xyz + ab * t);
                let dist2 = dot(off, off) * radius2;
                let half = mix(abs(a.w), abs(b.w), t);
                let reach = half + margin_m;
                // Out of reach of its drawn width and soft edge (margin_m bounds both past the
                // half width): the distance, width, opacity and pixel span are needed only near
                // it.
                if dist2 <= reach * reach {
                    let dist_m = sqrt(dist2);
                    // The ground a pixel spans across the segment.
                    let across = normalize(cross(ab, d) + vec3<f32>(1e-12, 0.0, 0.0));
                    let px =
                        max(length(vec2<f32>(dot(across, dpx), dot(across, dpy))) * radius_m, 1.0);
                    let size = max(half / RIVER_MIN_HALF_M, 1.0);
                    let shown =
                        min(RIVER_MIN_HALF_PIXELS * sqrt(size), RIVER_MAX_HALF_PIXELS) * px;
                    // Held within the bucket margin, soft edge included.
                    let drawn = min(max(half, shown), half + RIVER_BUCKET_MARGIN_M - 0.5 * px);
                    let alpha =
                        mix(RIVER_MIN_ALPHA, 1.0, clamp(log2(size) / log2(10.0), 0.0, 1.0));
                    cover = max(cover, alpha * clamp((drawn - dist_m) / px + 0.5, 0.0, 1.0));
                }
            }
            a = b;
        }
    }
    return cover;
}

// How far into a lake's footprint `d` lies: 1 on its nodes, 0 where no tap is on a lake
// (bilinear, the green channel of GlobeWater's lake cube).
fn lake_inside(d: vec3<f32>) -> f32 {
    return textureSampleLevel(lake_levels, lake_sampler, d, 0.0).g;
}

// Two octaves of shore noise in about [-1, 1], at the lake lattice's spacing and half of it.
fn lake_shore_noise(d: vec3<f32>) -> f32 {
    let n = f32(textureDimensions(lake_levels).x);
    let cells = n * 4.0 / 3.14159265;
    return octave_noise(d, cells, LAKE_SHORE_SEED)
        + 0.5 * octave_noise(d, 2.0 * cells, LAKE_SHORE_SEED + OCTAVE_SEED_STEP);
}

// How far (m) a lake's surface lies above ground of detailed height `fine_m` at era direction
// `d`: the level raised by `relief_m` (the detail noise's reach) deep in its footprint, so the
// noise never punches islands into it, and lowered as much past its edge, so its shore follows
// the ground rather than the lattice's cells, wandering by lake_shore_noise. Held at or above
// -`relief_m` (off every lake too), so its screen derivative stays finite for antialiasing.
fn lake_margin_m(d: vec3<f32>, fine_m: f32, relief_m: f32) -> f32 {
    if !water_on() {
        return -relief_m;
    }
    let inside = lake_inside(d);
    if inside <= 0.0 {
        return -relief_m;
    }
    let noise = LAKE_SHORE_NOISE * lake_shore_noise(d);
    let level = lake_level_m(d) + relief_m * (2.0 * inside - 1.0 + noise);
    return max(level - fine_m, -relief_m);
}

// The water drawn over land of detailed height `fine_m` at era direction `d` (`dpx`, `dpy` its
// change per screen pixel): (albedo, coverage). Lakes where lake_margin_m is positive, blended
// over `shore_m` of it (its change across the pixel) for an antialiased shore, all in one tint
// (a depth tint would show the noise and the footprint's bilinear creases); rivers over the
// rest.
fn land_water(
    d: vec3<f32>,
    fine_m: f32,
    dpx: vec3<f32>,
    dpy: vec3<f32>,
    relief_m: f32,
    shore_m: f32
) -> vec4<f32> {
    if !water_on() {
        return vec4<f32>(0.0);
    }
    let margin = lake_margin_m(d, fine_m, relief_m);
    let soft = max(shore_m, max(LAKE_SHORE_MIN * relief_m, 0.5));
    let lake = select(clamp(margin / soft + 0.5, 0.0, 1.0), 0.0, margin <= -relief_m);
    let river = river_cover(d, dpx, dpy);
    let cover = max(lake, river) * min(params.water.x, 1.0);
    let tint = mix(water_albedo(-8.0), water_albedo(-LAKE_TINT_DEPTH_M), lake);
    return vec4<f32>(tint, cover);
}

// The detail noise's reach (m) over plains on a source of `spacing_m` (detail_m at full plains
// amplitude, twice its fBm's unit).
fn detail_reach_m(spacing_m: f32) -> f32 {
    return 2.0 * PLAINS_RELIEF * spacing_m;
}
}

// ---------------------------------------------------------------------------------------------
// Rigid plates.

@if(PLATE_PIECES) {
struct Plate {
    current: vec4<f32>,
    source_a: vec4<f32>,
    source_b: vec4<f32>,
    // source * current^-1: era frame to each endpoint's source frame (exact identity at the
    // frame's own source age).
    relative_a: vec4<f32>,
    relative_b: vec4<f32>,
    flags: u32,
    // The region detail seed of the plate's tracked crust (detail_mirror::tracked_seed).
    detail_seed: u32,
    // The plate's source-ID rank (timefly_core::globe::source_id_ranks), for tie_broken.
    tie_rank: u32,
    pad_c: u32,
}

@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage> plates: array<Plate>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var<storage> list_flags: array<u32>;

fn plate_at(i: u32) -> Plate {
    return plates[i];
}

fn list_flag(i: u32) -> u32 {
    return list_flags[i];
}
}
@if(TABLE_TEXTURES) {
fn plate_at(i: u32) -> Plate {
    let row = 6u * i;
    let last = stacked_row(plate_tables, PLATES_LAYER, row + 5u);
    return Plate(
        stacked_floats(plate_tables, PLATES_LAYER, row),
        stacked_floats(plate_tables, PLATES_LAYER, row + 1u),
        stacked_floats(plate_tables, PLATES_LAYER, row + 2u),
        stacked_floats(plate_tables, PLATES_LAYER, row + 3u),
        stacked_floats(plate_tables, PLATES_LAYER, row + 4u),
        last.x, last.y, last.z, last.w,
    );
}

fn list_flag(i: u32) -> u32 {
    return stacked_word(plate_tables, LIST_FLAGS_LAYER, i);
}
}

const PLATE_CURRENT_VALID: u32 = 1u;
const PLATE_SOURCE0_VALID: u32 = 2u;
const PLATE_SOURCE1_VALID: u32 = 4u;
const LIST_VALID_NOW: u32 = 1u;
const LIST_VALID_SOURCE0: u32 = 2u;
const LIST_VALID_SOURCE1: u32 = 4u;

// timefly_core::globe::endpoint_available + endpoint_weights.
fn endpoint_weights(plate_flags: u32, list: u32) -> vec2<f32> {
    let a = (plate_flags & PLATE_SOURCE0_VALID) != 0u && (list & LIST_VALID_SOURCE0) != 0u;
    let b = (plate_flags & PLATE_SOURCE1_VALID) != 0u && (list & LIST_VALID_SOURCE1) != 0u;
    let w = params.endpoint.z;
    if a && b {
        return vec2<f32>(1.0 - w, w);
    }
    if a {
        return vec2<f32>(1.0, 0.0);
    }
    if b {
        return vec2<f32>(0.0, 1.0);
    }
    return vec2<f32>(0.0, 0.0);
}

// timefly_core::globe::blend_endpoints_m: each endpoint samples the plate-fixed direction
// rotated into its source frame, with its sea-level anomaly applied as elev - anomaly.
fn plate_elevation(plate: Plate, weights: vec2<f32>, p: vec3<f32>) -> f32 {
    var e = 0.0;
    if weights.x > 0.0 {
        let d = quat_rotate(plate.source_a, p);
        e += weights.x * (textureSampleLevel(frame_a, sampler_a, d, 0.0).r - params.endpoint.x);
    }
    if weights.y > 0.0 {
        let d = quat_rotate(plate.source_b, p);
        e += weights.y * (textureSampleLevel(frame_b, sampler_b, d, 0.0).r - params.endpoint.y);
    }
    return e;
}

// plate_elevation with the endpoints that read present-day ETOPO (GlobeParams.detail.y) taking
// the overview by `ov` instead of their cube, as DeepField::endpoint_sample does; or, with
// `clip`, the tile clipmap (clip_or_overview_m) in full.
fn plate_source_elevation(plate: Plate, weights: vec2<f32>, p: vec3<f32>, ov: f32, clip: bool, footprint_m: f32) -> f32 {
    let bits = u32(params.detail.y);
    var e = 0.0;
    if weights.x > 0.0 {
        let d = quat_rotate(plate.source_a, p);
        var h = textureSampleLevel(frame_a, sampler_a, d, 0.0).r;
        if (bits & 1u) != 0u {
            if clip {
                h = clip_or_overview_m(d, footprint_m);
            } else if ov > 0.0 {
                h = mix(h, overview_m(d), ov);
            }
        }
        e += weights.x * (h - params.endpoint.x);
    }
    if weights.y > 0.0 {
        let d = quat_rotate(plate.source_b, p);
        var h = textureSampleLevel(frame_b, sampler_b, d, 0.0).r;
        if (bits & 2u) != 0u {
            if clip {
                h = clip_or_overview_m(d, footprint_m);
            } else if ov > 0.0 {
                h = mix(h, overview_m(d), ov);
            }
        }
        e += weights.y * (h - params.endpoint.y);
    }
    return e;
}

// The plate's detailed elevation (m) at plate-fixed `p` for a pixel `footprint_m` wide: the
// region generator's height rule (terrain(): coarse + detail through the coastline rule) at the
// levels the pixel resolves, and the frames' own elevation from orbit. Where ETOPO dominates
// and the tile clipmap covers the present-day endpoint, its nodes take over from the overview
// (as a region's inner field reads tiles), by the clipmap's weight there.
fn plate_fine(plate: Plate, weights: vec2<f32>, p: vec3<f32>, era: vec3<f32>, seam: f32, footprint_m: f32) -> f32 {
    // No endpoint: nothing to detail (a pixel whose detail is not needed passes none).
    if weights.x + weights.y <= 0.0 {
        return 0.0;
    }
    let ov = select(0.0, level_weight(OVERVIEW_SPACING_M, footprint_m), overview_bound());
    let bits = u32(params.detail.y);
    let etopo = select(0.0, weights.x, (bits & 1u) != 0u) + select(0.0, weights.y, (bits & 2u) != 0u);
    // DeepField::source_spacing_m: the PaleoDEMs' unless ETOPO dominates.
    let paleo = etopo < 0.5;
    var clip = 0.0;
    if clip_bound() && !paleo {
        // The present-day endpoint's direction (its source frame is geographic).
        let source = select(plate.source_b, plate.source_a, (bits & 1u) != 0u && weights.x > 0.0);
        clip = clip_sample(quat_rotate(source, p), footprint_m).y;
    }
    var h = 0.0;
    if clip < 1.0 {
        let spacing = select(OVERVIEW_SPACING_M, DEEP_SPACING_M, paleo);
        h = plate_fine_from(plate, weights, p, era, seam, footprint_m, spacing, paleo, ov, false);
    }
    if clip > 0.0 {
        let t = plate_fine_from(plate, weights, p, era, seam, footprint_m, TILE_SPACING_M, false, 0.0, true);
        h = mix(h, t, clip);
    }
    return h;
}

// plate_fine from one source: the overview by `ov` (or the PaleoDEMs when `paleo`), or the tile
// clipmap with `clip`, its detail starting at `spacing`.
fn plate_fine_from(plate: Plate, weights: vec2<f32>, p: vec3<f32>, era: vec3<f32>, seam: f32, footprint_m: f32, spacing: f32, paleo: bool, ov: f32, clip: bool) -> f32 {
    let center = plate_source_elevation(plate, weights, p, ov, clip, footprint_m);
    let first = level_weight(spacing, footprint_m);
    if first <= 0.0 || probe_on(PROBE_NO_PLATE_DETAIL) {
        return center;
    }
    let cd = corner_dirs(p, spacing);
    let c = vec4<f32>(
        plate_source_elevation(plate, weights, cd[0], ov, clip, footprint_m),
        plate_source_elevation(plate, weights, cd[1], ov, clip, footprint_m),
        plate_source_elevation(plate, weights, cd[2], ov, clip, footprint_m),
        plate_source_elevation(plate, weights, cd[3], ov, clip, footprint_m)
    );
    // The plate's own detail inside it (keyed to its crust, as regions key it); near a seam the
    // era-frame direction's, which every plate drawn at a pixel shares, so no plate boundary or
    // overlap draws a straight edge between two noise fields (the region blends its keys there).
    let slope = corner_slope(c, spacing);
    var d = 0.0;
    if seam < 1.0 {
        d += (1.0 - seam) * detail_m(p, plate.detail_seed, spacing, center, slope, footprint_m);
    }
    if seam > 0.0 {
        d += seam * detail_m(era, params.seeds.x, spacing, center, slope, footprint_m);
    }
    let h = select(coastline_clamp(center + d, c), paleo_height(center, d, c), paleo);
    return mix(center, h, first);
}

// plate_elevation for an era-frame direction, through the relative rotations.
fn era_elevation(plate: Plate, weights: vec2<f32>, d: vec3<f32>) -> f32 {
    var e = 0.0;
    if weights.x > 0.0 {
        let q = quat_rotate(plate.relative_a, d);
        e += weights.x * (textureSampleLevel(frame_a, sampler_a, q, 0.0).r - params.endpoint.x);
    }
    if weights.y > 0.0 {
        let q = quat_rotate(plate.relative_b, d);
        e += weights.y * (textureSampleLevel(frame_b, sampler_b, q, 0.0).r - params.endpoint.y);
    }
    return e;
}

// What gap_fine details in the plates' skirts: the frames' own elevation.
fn gap_base_m(d: vec3<f32>) -> f32 {
    return frame_elevation(d);
}

// The frames' own elevation at era direction `d`, mixed by the older weight, ignoring coverage:
// what the ocean shell draws as gap land (shell_surface_m) where no piece covers the frame.
fn frame_elevation(d: vec3<f32>) -> f32 {
    let a = textureSampleLevel(frame_a, sampler_a, d, 0.0).r - params.endpoint.x;
    if params.endpoint.z <= 0.0 {
        return a;
    }
    let b = textureSampleLevel(frame_b, sampler_b, d, 0.0).r - params.endpoint.y;
    return mix(a, b, params.endpoint.z);
}

// The footprints (timefly_core::globe::plate_lod::FootprintTable): footprints[0] is the cube
// size, footprints[1 + c] .. footprints[2 + c] bound cell c's entries, two words each: the plate
// index (| FOOTPRINT_SKIRT where the plate only skirts the cell) and its interval list.
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(15) var<storage, read> footprints: array<u32>;

fn footprint_word(i: u32) -> u32 {
    return footprints[i];
}
}
@if(TABLE_TEXTURES)
fn footprint_word(i: u32) -> u32 {
    return stacked_word(plate_tables, FOOTPRINTS_LAYER, i);
}
// Seam weights per footprint cell (plate_lod::seam_weights), filtered bilinearly: 0 inside one
// plate, 1 where plates meet or overlap.
@group(constants::MATERIAL_BIND_GROUP) @binding(16) var seam_map: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(17) var seam_sampler: sampler;

// plate_lod::FOOTPRINT_SKIRT.
const FOOTPRINT_SKIRT: u32 = 0x80000000u;
const NO_ENTRY: u32 = 0xffffffffu;

// FootprintTable::entry: the plate's (plate word, list) in the cell of plate-fixed `p`, or
// (NO_ENTRY, 0) where it neither owns nor skirts the cell.
fn footprint_entry(plate: u32, p: vec3<f32>) -> vec2<u32> {
    let cell = footprint_cell(p, footprint_word(0u));
    let end = footprint_word(2u + cell);
    for (var i = footprint_word(1u + cell); i < end; i += 2u) {
        if (footprint_word(i) & ~FOOTPRINT_SKIRT) == plate {
            return vec2<u32>(footprint_word(i), footprint_word(i + 1u));
        }
    }
    return vec2<u32>(NO_ENTRY, 0u);
}

// The plates that may cover each era-space cell at the current age
// (timefly_core::globe::plate_lod::EraCandidates): era_plates[0] is the era cube size,
// era_plates[1 + c] .. era_plates[2 + c] bound cell c's plate indices.
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(18) var<storage, read> era_plates: array<u32>;

fn era_word(i: u32) -> u32 {
    return era_plates[i];
}
}
@if(TABLE_TEXTURES)
fn era_word(i: u32) -> u32 {
    return stacked_word(plate_tables, ERA_PLATES_LAYER, i);
}

// The other plates that draw land at era direction `d` (their own cell valid now, not a skirt,
// above sea level there), and how many of them `rank` outranks (a higher source-ID rank: the
// lowest source ID wins exact ties, as CrustModel::resolve does). Where any does, the plates
// rank at the pixel's common era direction, as at seams, so overlapping plates resolve as
// rendered_surface does (higher land, then the lower source ID) instead of by their own detail
// noise. Only the depth switches there: the detail stays keyed by the seam weights, so the other
// plate's straight cell edges never cut the visible plate's noise field.
fn era_ties(plate_index: u32, rank: u32, d: vec3<f32>) -> vec2<u32> {
    var ties = vec2<u32>(0u);
    let cell = footprint_cell(d, era_word(0u));
    let end = era_word(2u + cell);
    for (var i = era_word(1u + cell); i < end; i += 1u) {
        let other_index = era_word(i);
        if other_index == plate_index {
            continue;
        }
        let other = plate_at(other_index);
        if (other.flags & PLATE_CURRENT_VALID) == 0u {
            continue;
        }
        let e = footprint_entry(other_index, quat_rotate(quat_conjugate(other.current), d));
        if e.x == NO_ENTRY || (e.x & FOOTPRINT_SKIRT) != 0u {
            continue;
        }
        let list = list_flag(e.y);
        let w = endpoint_weights(other.flags, list);
        if (list & LIST_VALID_NOW) != 0u && w.x + w.y > 0.0 && era_elevation(other, w, d) > 0.0 {
            ties.x += 1u;
            if other.tie_rank > rank {
                ties.y += 1u;
            }
        }
    }
    return ties;
}

// A plate's depth moved `wins` steps (ulps) nearer (reversed Z): plates tied exactly at a pixel
// then settle by source-ID rank, whatever order the patches draw in. The draw order can't break
// ties: Bevy's GPU preprocessing places a batch's instances by atomic counters, so the order
// changes from frame to frame and tied plates flickered (Plan B step 6). A few ulps is far
// below any height difference the depth test ranks.
fn tie_broken(depth: f32, wins: u32) -> f32 {
    return min(bitcast<f32>(bitcast<u32>(depth) + wins), 1.0);
}

// plate_lod::skirt_flare_rad: one footprint cell, at most 1 degree (radians).
fn skirt_flare_rad(n: u32) -> f32 {
    return min(1.5707964 / f32(max(n, 1u)), 0.017453292);
}

// FootprintTable::skirt_source: where `plate` only skirts the cell of plate-fixed `p`, the
// entry of its own cell within the skirt's reach (the first probe, along the tangent axes and
// then the diagonals, that lands in one), or (NO_ENTRY, 0) past the reach.
fn skirt_source(plate: u32, p: vec3<f32>) -> vec2<u32> {
    let flare = skirt_flare_rad(footprint_word(0u));
    let frame = tangent_frame(p);
    var steps = array<vec2<f32>, 8>(
        vec2<f32>(1.0, 0.0),
        vec2<f32>(-1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, -1.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, 1.0),
        vec2<f32>(1.0, -1.0),
        vec2<f32>(-1.0, -1.0),
    );
    for (var k = 0u; k < 8u; k += 1u) {
        let s = steps[k];
        let q = normalize(p + (frame[0] * s.x + frame[1] * s.y) * flare);
        let e = footprint_entry(plate, q);
        if e.x != NO_ENTRY && (e.x & FOOTPRINT_SKIRT) == 0u {
            return e;
        }
    }
    return vec2<u32>(NO_ENTRY, 0u);
}

// The detail's seam weight at plate-fixed `p`: the footprints' seams, filtered bilinearly so
// the noise key turns over smoothly.
fn seam_at(p: vec3<f32>) -> f32 {
    return clamp(textureSampleLevel(seam_map, seam_sampler, p, 0.0).r, 0.0, 1.0);
}

// The drawn surface's lift (km) of `plate` at plate-fixed `d`, with the detail of a spacing
// `footprint_m` wide, as the fragment shades it. Past the plate's cells (a patch's edge beyond
// its skirt) every source with a rotation counts, so the surface runs on smoothly to where the
// fragments stop drawing.
fn plate_drawn_lift_km(plate: Plate, plate_index: u32, d: vec3<f32>, footprint_m: f32) -> f32 {
    let entry = footprint_entry(plate_index, d);
    let list = select(LIST_VALID_SOURCE0 | LIST_VALID_SOURCE1, list_flag(entry.y), entry.x != NO_ENTRY);
    let w = endpoint_weights(plate.flags, list);
    if w.x + w.y <= 0.0 {
        return 0.0;
    }
    let era = quat_rotate(plate.current, d);
    return lift_km(plate_fine(plate, w, d, era, seam_at(d), footprint_m));
}

fn quat_conjugate(q: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(-q.xyz, q.w);
}

struct PatchVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct PieceOut {
    @builtin(position) clip: vec4<f32>,
    // The plate-fixed position (km): its direction is the plate-fixed direction.
    @location(0) plate_dir: vec3<f32>,
    @location(1) @interpolate(flat) plate: u32,
    @location(2) world: vec3<f32>,
}

struct PieceFragment {
    @location(0) color: vec4<f32>,
    // Near seams and where plates overlap in era space, the depth of the per-pixel surface at
    // the pixel's common era direction, so overlapping plates rank by the sampled elevation
    // (timefly_core::globe::ranking_surface_km); elsewhere the depth of the detailed surface
    // at the patch's own point.
    @builtin(frag_depth) depth: f32,
}

// A plate's level-of-detail patch vertex (globe_lod.wesl, on the plate's fixed lattice with the
// camera taken into its frame): its own point and its morph target lifted by the plate's drawn
// surface, blended by the morph and rotated into the era frame. The heights come from one call
// site, so a point two of the plate's patches share is lifted bit for bit alike.
@vertex
fn vertex(v: PatchVertex) -> PieceOut {
    var out: PieceOut;
    let gp = globe_patch(mesh_functions::get_tag(v.instance_index));
    let plate_index = gp.cells.x >> 4u;
    out.plate = plate_index;
    let plate = plate_at(plate_index);
    // An empty slot, or a plate without a current rotation, lands outside the clip volume.
    if gp.morph.w <= 0.0 || (plate.flags & PLATE_CURRENT_VALID) == 0u {
        out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let q = f32(GLOBE_PATCH_QUADS);
    let ij = vec2<u32>(round(v.position.xz * q));
    let camera = quat_rotate(quat_conjugate(plate.current), view.world_position);
    let lod = lod_vertex(gp, ij, camera, params.shape.x);
    var radii = array<f32, 2>(params.shape.x, params.shape.x);
    for (var i = 0u; i < 2u; i++) {
        let d = select(lod.own, lod.collapse, i == 1u);
        let footprint = select(lod.own_footprint_m, lod.collapse_footprint_m, i == 1u);
        radii[i] = params.shape.x + plate_drawn_lift_km(plate, plate_index, d, footprint);
        if lod.k <= 0.0 {
            radii[1] = radii[0];
            break;
        }
    }
    let p = lod_position(lod, radii[0], radii[1]);
    out.plate_dir = p;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let world = world_from_local * vec4<f32>(quat_rotate(plate.current, p), 1.0);
    out.world = world.xyz;
    out.clip = position_world_to_clip(world.xyz);
    return out;
}

// The era-frame direction where this pixel's view ray meets the sea-level sphere. The ray comes
// from the pixel position alone, so every plate drawn at a pixel gets the bit-identical
// direction, as the CPU reference ranks candidates at one era direction. Falls back to the
// geometry's own direction where the ray passes above the sphere.
fn pixel_era_dir(frag: vec4<f32>, world: vec3<f32>) -> vec3<f32> {
    let uv = (frag.xy - view.viewport.xy) / view.viewport.zw;
    let ndc = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    // Through view space, so the direction never comes from subtracting two far-away points.
    let near = view.view_from_clip * vec4<f32>(ndc, 1.0, 1.0);
    let ray = normalize((view.world_from_view * vec4<f32>(near.xyz / near.w, 0.0)).xyz);
    let eye = view.world_position;
    let b = dot(eye, ray);
    let c = dot(eye, eye) - params.shape.x * params.shape.x;
    let disc = b * b - c;
    if disc < 0.0 {
        return normalize(world);
    }
    return normalize(eye + ray * (-b - sqrt(disc)));
}

// Reversed-Z depth of the point at radius `radius_km` along era direction `d`.
fn radial_depth(d: vec3<f32>, radius_km: f32) -> f32 {
    let clip = view.clip_from_world * vec4<f32>(d * radius_km, 1.0);
    return clamp(clip.z / clip.w, 0.0, 1.0);
}

// The least incidence eye_footprint_m divides by: a pixel at the limb spans at most this many
// times its width straight on.
const MIN_INCIDENCE: f32 = 0.05;

// The ground width of one pixel (m) at world point `world` (km; the globe is centred on the
// origin) along the steeper screen axis, as pixel_footprint_m measures it, but from the eye's
// distance and the view's incidence: continuous from pixel to pixel, and unchanged when the view
// only turns. Screen derivatives are constant over each 2x2 quad, so the detail octaves' fades
// (level_weight) stepped in pixel blocks that crawled over the mountains as the globe panned.
// Off the view's axis a pixel spans a little less than this (cos² of the angle), so the edges of
// the screen keep slightly less detail than the derivatives would give.
fn eye_footprint_m(world: vec3<f32>) -> f32 {
    let to_eye = view.world_position - world;
    let dist_km = max(length(to_eye), 1e-3);
    // The angle one pixel spans on the view's axis (pixels are square).
    let pixel_rad = 2.0 / (view.clip_from_view[1][1] * view.viewport.w);
    let incidence = abs(dot(to_eye / dist_km, normalize(world)));
    return dist_km * 1000.0 * pixel_rad / max(incidence, MIN_INCIDENCE);
}

// Reversed-Z depth of the displaced surface along era direction `d` (the plate entity is
// untransformed). Plates at one pixel share `d` and differ only in radius, so equal elevations
// give equal depths (the draw order breaks the tie) and higher land is always nearer.
fn surface_depth(d: vec3<f32>, elev: f32) -> f32 {
    return radial_depth(d, params.shape.x + lift_km(elev));
}

@fragment
fn fragment(in: PieceOut) -> PieceFragment {
    var out: PieceFragment;
    let plate_index = in.plate;
    let plate = plate_at(plate_index);
    let p = normalize(in.plate_dir);
    // The continuous detail comes first, before any branch: its screen-space derivatives need
    // uniform control flow.
    // Fine derivatives: the rivers' widths (land_water) take them per pixel, not per 2x2 quad.
    let dpx = dpdxFine(p);
    let dpy = dpdyFine(p);
    let footprint = eye_footprint_m(in.world);
    // The plate's footprint at the pixel decides what draws: its own cell (the list's validity),
    // a skirt beside one, or nothing (timefly_core::globe::plate_lod).
    var entry = footprint_entry(plate_index, p);
    let skirt = entry.x != NO_ENTRY && (entry.x & FOOTPRINT_SKIRT) != 0u;
    if skirt {
        // A skirt reaches only so far past the plate's own cells, and takes the list of the
        // own cell it reaches from, as the old plate pieces' sloping skirts did.
        let source = skirt_source(plate_index, p);
        entry = vec2<u32>(select(NO_ENTRY, entry.x, source.x != NO_ENTRY), source.y);
    }
    let found = entry.x != NO_ENTRY;
    let list = select(0u, list_flag(entry.y), found);
    let w = endpoint_weights(plate.flags, list);
    // The shading's derivatives take every endpoint with a rotation, as the vertices do past
    // the plate's cells: a 2x2 quad that straddles the plate's rim or a change of interval
    // list then differences one continuous surface, not the drawn one against nothing.
    let w_all = endpoint_weights(plate.flags, LIST_VALID_SOURCE0 | LIST_VALID_SOURCE1);
    // The era direction every plate at this pixel shares (pixel_era_dir uses no derivatives).
    let d_rank = pixel_era_dir(in.clip, in.world);
    let seam = seam_at(p);
    // A skirt's pixel footprint on the surface it uncovers.
    let rank_footprint = eye_footprint_m(d_rank * params.shape.x);
    // Whether the pixel can draw the plate's own surface (the tests below that discard it,
    // short of its height), and whether the detailed surface is needed here at all: for that,
    // or for the derivatives of a drawn pixel beside it (its partners in the fine derivatives
    // below). A patch covers more than its plate's cells, and plates' patches overlap, so most
    // of a patch's pixels far from the fly are another plate's: those skip the detail (Plan B
    // step 6, the globe bench), which before cost as much as a drawn pixel.
    let own = found && !skirt && (list & LIST_VALID_NOW) != 0u && w.x + w.y > 0.0;
    let own_f = select(0.0, 1.0, own);
    // Both derivatives unconditionally: `||` short-circuits, and a derivative behind it is in
    // non-uniform control flow, which Chrome's compiler (Tint) rejects.
    let own_dx = dpdxFine(own_f);
    let own_dy = dpdyFine(own_f);
    let needed = own || own_dx != 0.0 || own_dy != 0.0;
    let w_detail = select(vec2<f32>(0.0), w_all, needed);
    let elev_all = plate_elevation(plate, w_detail, p);
    let fine_all = plate_fine(plate, w_detail, p, d_rank, seam, footprint);
    // The detail's lift over the frames' (km): the vertices stand at the detail of their
    // spacing, and the shading takes the whole difference, as the recent globe does.
    let extra = (max(fine_all, 0.0) - max(elev_all, 0.0)) * params.shape.y / 1000.0;
    let dhx = dpdxFine(extra);
    let dhy = dpdyFine(extra);
    // The lake shore's change across the pixel, for its antialiasing (land_water).
    let shore_m = fwidthFine(
        lake_margin_m(quat_rotate(plate.current, p), fine_all, detail_reach_m(DEEP_SPACING_M))
    );
    // The pixel's own surface, where its cell's list leaves an endpoint out.
    var elev = elev_all;
    var fine = fine_all;
    if own && any(w != w_all) {
        elev = plate_elevation(plate, w, p);
        fine = plate_fine(plate, w, p, d_rank, seam, footprint);
    }
    // timefly_core::globe::piece_visible: the plate's cell accepts the current age.
    if !found || (list & LIST_VALID_NOW) == 0u {
        discard;
    }
    // A skirt takes a near-side depth below, so one on the far hemisphere that faces the eye
    // would show through the globe: keep only skirt points above their own horizon.
    if skirt && dot(in.world, view.world_position) <= dot(in.world, in.world) {
        discard;
    }
    if w.x + w.y <= 0.0 {
        discard;
    }
    if skirt {
        // A skirt uncovers the frames' own land at the pixel, as the ocean shell draws gap
        // land, where the shell would otherwise show ocean under a texel a plate should cover.
        // Only in a crack: the plate's own crust just past its rim must be land there too, or
        // the frame's land is where a moving plate was at the frame's age, which stays ocean.
        let e = frame_elevation(d_rank);
        if !(e > 0.0) || !(era_elevation(plate, w, d_rank) > 0.0) {
            discard;
        }
        // Close up the land carries the plates' relief (gap_fine), not a flat footprint cell.
        let gap = gap_shade(d_rank, rank_footprint);
        if !(gap.w > 0.0) {
            discard;
        }
        // Fill only: halfway down to the ocean shell, behind every plate surface (all at or
        // above sea level at d_rank) and in front of the shell, so a skirt shows only in a crack.
        out.depth = radial_depth(d_rank, params.shape.x - 0.5 * params.shape.w);
        let wet = land_water(
            d_rank,
            gap.w,
            quat_rotate(plate.current, dpx),
            quat_rotate(plate.current, dpy),
            detail_reach_m(DEEP_SPACING_M),
            LAKE_SHORE_SOFT * detail_reach_m(DEEP_SPACING_M)
        );
        let n = normalize(mix(select(gap.xyz, d_rank, !(rank_footprint > 0.0)), d_rank, wet.a));
        let albedo = mix(painted_land(d_rank, gap.w), wet.rgb, wet.a);
        out.color = select(
            vec4<f32>(painterly(albedo, n, sun(), d_rank), 1.0),
            vec4<f32>(0.0, 1.0, 1.0, 1.0),
            debug_view()
        );
        return out;
    }
    // Below sea level (or NaN): not land; the ocean shell shows through (visible_land_m). Close
    // up the detailed height decides, so coasts sharpen as the fly descends.
    if !(fine > 0.0) {
        discard;
    }
    let ties = era_ties(plate_index, plate.tie_rank, d_rank);
    if seam > 0.0 || ties.x > 0u {
        // Where plates meet or overlap, rank at the pixel's common era direction: plates tied
        // there get bit-identical depths, and the source-ID rank breaks the tie (tie_broken).
        let elev_rank = era_elevation(plate, w, d_rank);
        out.depth = tie_broken(surface_depth(d_rank, select(elev, elev_rank, elev_rank > 0.0)), ties.y);
    } else {
        // Inside one plate, the detailed surface at the patch's own point, so near relief hides
        // what lies behind it.
        out.depth = surface_depth(normalize(in.world), fine);
    }
    if debug_view() {
        out.color = plate_id_color(plate_index);
        return out;
    }
    // Central differences with the centre sample's endpoint decision (the nearest valid samples).
    let eps = 1.0 / max(params.endpoint.w, 1.0);
    let frame = tangent_frame(p);
    let dh1 = lift_km(plate_elevation(plate, w, normalize(p + frame[0] * eps)))
        - lift_km(plate_elevation(plate, w, normalize(p - frame[0] * eps)));
    let dh2 = lift_km(plate_elevation(plate, w, normalize(p + frame[1] * eps)))
        - lift_km(plate_elevation(plate, w, normalize(p - frame[1] * eps)));
    let coarse_n = normal_from_lifts(p, frame, dh1, dh2, eps);
    let r = params.shape.x;
    let n = quat_rotate(plate.current, bump_normal(coarse_n, dpx * r, dpy * r, dhx, dhy));
    // The era's rivers and lakes, which lie in the era frame, lie flat.
    let era_p = quat_rotate(plate.current, p);
    let wet = land_water(
        era_p,
        fine,
        quat_rotate(plate.current, dpx),
        quat_rotate(plate.current, dpy),
        detail_reach_m(DEEP_SPACING_M),
        shore_m
    );
    let albedo = mix(painted_land(era_p, fine), wet.rgb, wet.a);
    let shade_n = normalize(mix(n, era_p, wet.a));
    out.color = vec4<f32>(painterly(albedo, shade_n, sun(), p), 1.0);
    return out;
}
}

// ---------------------------------------------------------------------------------------------
// Ocean shell and recent globe share a plain position vertex.

@if(OCEAN_SHELL || RECENT_GLOBE) {
struct SphereVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct SphereOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) dir: vec3<f32>,
}
}

@if(OCEAN_SHELL) {
// timefly_core::globe::ocean_shell_elevation_m: land-valued (or NaN) samples take the shallow
// gap fallback.
fn ocean_value(e: f32) -> f32 {
    return select(params.shape.z, e, e <= 0.0);
}

// timefly_core::globe::shell_surface_m: per endpoint, a texel the frame's coverage mask (G)
// marks uncovered keeps its own elevation (gap land shows); a covered one is ocean. Mixed by the
// older weight; positive is gap land.
fn shell_elevation(d: vec3<f32>) -> f32 {
    let w = params.endpoint.z;
    let sa = textureSampleLevel(frame_a, sampler_a, d, 0.0).rg;
    let ea = sa.x - params.endpoint.x;
    let a = select(ea, ocean_value(ea), sa.y > 0.5);
    if w <= 0.0 {
        return a;
    }
    let sb = textureSampleLevel(frame_b, sampler_b, d, 0.0).rg;
    let eb = sb.x - params.endpoint.y;
    let b = select(eb, ocean_value(eb), sb.y > 0.5);
    return mix(a, b, w);
}

// What gap_fine details on the shell: its own gap land (covered texels are ocean).
fn gap_base_m(d: vec3<f32>) -> f32 {
    return shell_elevation(d);
}

@vertex
fn vertex(v: SphereVertex) -> SphereOut {
    var out: SphereOut;
    out.dir = v.position;
    let radius = params.shape.x - params.shape.w;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let world = world_from_local * vec4<f32>(v.position * radius, 1.0);
    out.clip = position_world_to_clip(world.xyz);
    return out;
}

@fragment
fn fragment(in: SphereOut) -> @location(0) vec4<f32> {
    let d = normalize(in.dir);
    // Before any branch: screen derivatives need uniform control flow.
    let dpx = dpdx(d);
    let dpy = dpdy(d);
    let footprint = pixel_footprint_m(dpx, dpy);
    let e = shell_elevation(d);
    if debug_view() {
        return select(vec4<f32>(0.0, 0.0, 1.0, 1.0), vec4<f32>(0.0, 1.0, 1.0, 1.0), e > 0.0);
    }
    if e > 0.0 {
        // Gap land, in the land palette with the plates' relief close up (gap_shade); where the
        // detail dips below sea level it is shallow water, as at a plate's own coast.
        let gap = gap_shade(d, footprint);
        if gap.w > 0.0 {
            // The era's rivers and lakes run on across gap land as on the plates.
            let reach = detail_reach_m(DEEP_SPACING_M);
            let wet = land_water(d, gap.w, dpx, dpy, reach, LAKE_SHORE_SOFT * reach);
            let n = normalize(mix(select(gap.xyz, d, !(footprint > 0.0)), d, wet.a));
            let albedo = mix(painted_land(d, gap.w), wet.rgb, wet.a);
            return vec4<f32>(painterly(albedo, n, sun(), d), 1.0);
        }
        return vec4<f32>(painterly(water_albedo(params.shape.z), d, sun(), d), 1.0);
    }
    return vec4<f32>(painterly(water_albedo(select(e, params.shape.z, !(e <= 0.0))), d, sun(), d), 1.0);
}
}

@if(RECENT_GLOBE) {
// (topography m, land fraction, ice fraction), coverage blended between the two snapshots.
fn recent_sample(d: vec3<f32>) -> vec3<f32> {
    let a = textureSampleLevel(frame_a, sampler_a, d, 0.0).rgb;
    if params.endpoint.z <= 0.0 {
        return a;
    }
    let b = textureSampleLevel(frame_b, sampler_b, d, 0.0).rgb;
    return mix(a, b, params.endpoint.z);
}

// The recent elevation with the overview's present-day detail by `ov`: RecentField's
// `etopo + Topo_era - Topo_present`, with `s_x` the frames' Topo_era at `d`.
fn recent_source_m(d: vec3<f32>, s_x: f32, ov: f32) -> f32 {
    if ov <= 0.0 {
        return s_x;
    }
    return s_x + ov * (overview_m(d) - present_m(d));
}

// The present ICE-6G frame's topography at `d`.
fn present_m(d: vec3<f32>) -> f32 {
    return textureSampleLevel(present_frame, present_sampler, d, 0.0).r;
}

// The recent elevation at `d` from the tile clipmap (the overview where it does not cover).
fn recent_clip_m(d: vec3<f32>, footprint_m: f32) -> f32 {
    return recent_sample(d).x + clip_or_overview_m(d, footprint_m) - present_m(d);
}

// The recent globe's detailed elevation (m) at `d` for a pixel `footprint_m` wide, and how far
// the detailed height decides the coast (0 to 1). Near the fly the tile clipmap's 1' and 2'
// nodes take over from the overview (clip_sample's weight), as RecentField reads tiles in a
// region's inner field: `etopo + Topo_era - Topo_present`, its detail from the tiles' spacing.
fn recent_fine(d: vec3<f32>, s_x: f32, footprint_m: f32) -> vec2<f32> {
    var clip = vec2<f32>(0.0, 0.0);
    if clip_bound() {
        clip = clip_sample(d, footprint_m);
    }
    var out = vec2<f32>(0.0, 0.0);
    if clip.y < 1.0 {
        out = recent_fine_overview(d, s_x, footprint_m);
    }
    if clip.y <= 0.0 {
        return out;
    }
    let center = s_x + clip.x - present_m(d);
    let cd = corner_dirs(d, TILE_SPACING_M);
    let c = vec4<f32>(
        recent_clip_m(cd[0], footprint_m),
        recent_clip_m(cd[1], footprint_m),
        recent_clip_m(cd[2], footprint_m),
        recent_clip_m(cd[3], footprint_m)
    );
    let detail = detail_m(d, params.seeds.x, TILE_SPACING_M, center, corner_slope(c, TILE_SPACING_M), footprint_m);
    let tile = mix(center, coastline_clamp(center + detail, c), level_weight(TILE_SPACING_M, footprint_m));
    return mix(out, vec2<f32>(tile, 1.0), clip.y);
}

// The sea floor's elevation (m) at `d`, from the finest source the pixels resolve and without
// recent_fine's noise: the depth that tints open water. Every sea reads it, near land or far, so
// no line shows where the frames' land fraction (blended over one coarse cell) reaches 0.
fn recent_sea_m(d: vec3<f32>, s_x: f32, footprint_m: f32) -> f32 {
    var clip = vec2<f32>(0.0, 0.0);
    if clip_bound() {
        clip = clip_sample(d, footprint_m);
    }
    var wide = 0.0;
    if clip.y < 1.0 {
        let ov = select(0.0, level_weight(OVERVIEW_SPACING_M, footprint_m), overview_bound());
        wide = recent_source_m(d, s_x, ov);
    }
    if clip.y <= 0.0 {
        return wide;
    }
    return mix(wide, s_x + clip.x - present_m(d), clip.y);
}

// The elevation (m) the water at `d` is tinted by: the detailed height along the coast, which
// draws the shore, running out to the plain sea floor (recent_sea_m) as the frames' land
// fraction `s.y` falls to 0.
fn recent_water_m(d: vec3<f32>, s: vec3<f32>, fine_m: f32, footprint_m: f32) -> f32 {
    let coast = smoothstep(0.0, 0.05, s.y);
    if coast >= 1.0 {
        return fine_m;
    }
    return mix(recent_sea_m(d, s.x, footprint_m), fine_m, coast);
}

// recent_fine from the overview alone. The detail starts at the overview's spacing, or the
// cube's before the overview loads (RecentField::source_spacing_m's fallback).
fn recent_fine_overview(d: vec3<f32>, s_x: f32, footprint_m: f32) -> vec2<f32> {
    let ov = select(0.0, level_weight(OVERVIEW_SPACING_M, footprint_m), overview_bound());
    let cube_spacing = 1.5707964 * EARTH_RADIUS_M / max(params.endpoint.w, 1.0);
    let spacing = select(cube_spacing, OVERVIEW_SPACING_M, overview_bound());
    let center = recent_source_m(d, s_x, ov);
    let first = level_weight(spacing, footprint_m);
    if first <= 0.0 {
        return vec2<f32>(center, 0.0);
    }
    let cd = corner_dirs(d, spacing);
    let c = vec4<f32>(
        recent_source_m(cd[0], recent_sample(cd[0]).x, ov),
        recent_source_m(cd[1], recent_sample(cd[1]).x, ov),
        recent_source_m(cd[2], recent_sample(cd[2]).x, ov),
        recent_source_m(cd[3], recent_sample(cd[3]).x, ov)
    );
    let detail = detail_m(d, params.seeds.x, spacing, center, corner_slope(c, spacing), footprint_m);
    return vec2<f32>(mix(center, coastline_clamp(center + detail, c), first), first);
}

// Positive topography on land is displaced; open ocean and floating ice stay at sea level.
fn recent_lift_km(s: vec3<f32>) -> f32 {
    return lift_km(s.x) * smoothstep(0.35, 0.65, s.y);
}

// How much of `d` is land, from the frames' sample `s` and the detailed height `fine`
// (recent_fine): inland and open sea keep the frames' land fraction; along the coast, as the
// detail fades in, the detailed height's sign draws the shore.
fn recent_land(s: vec3<f32>, fine: vec2<f32>) -> f32 {
    let coastal = smoothstep(0.0, 0.05, s.y) * (1.0 - smoothstep(0.95, 1.0, s.y));
    return mix(smoothstep(0.4, 0.6, s.y), select(0.0, 1.0, fine.x > 0.0), coastal * fine.y);
}

// The lift (km) the detailed height adds over the frames' own (recent_lift_km), on land.
fn recent_extra_km(s: vec3<f32>, fine: vec2<f32>, land: f32) -> f32 {
    return (max(fine.x, 0.0) - max(s.x, 0.0)) * land * params.shape.y / 1000.0;
}

// The drawn surface's lift (km) at `d` with the detail of a spacing `footprint_m` wide: the
// frames' lift plus the detailed height's, as the fragment shades it.
fn recent_drawn_lift_km(d: vec3<f32>, footprint_m: f32) -> f32 {
    let s = recent_sample(d);
    let fine = recent_fine(d, s.x, footprint_m);
    return recent_lift_km(s) + recent_extra_km(s, fine, recent_land(s, fine));
}

struct PatchVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

// A level-of-detail patch vertex (globe_lod.wesl): its own point and its morph target lifted
// by the drawn surface at their spacings, then blended by the morph. The two heights come from
// one call site, so a point two patches share is lifted bit for bit alike.
@vertex
fn vertex(v: PatchVertex) -> SphereOut {
    var out: SphereOut;
    let gp = globe_patch(mesh_functions::get_tag(v.instance_index));
    let q = f32(GLOBE_PATCH_QUADS);
    let ij = vec2<u32>(round(v.position.xz * q));
    let lod = lod_vertex(gp, ij, view.world_position, params.shape.x);
    var radii = array<f32, 2>(params.shape.x, params.shape.x);
    for (var i = 0u; i < 2u; i++) {
        let d = select(lod.own, lod.collapse, i == 1u);
        let footprint = select(lod.own_footprint_m, lod.collapse_footprint_m, i == 1u);
        radii[i] = params.shape.x + recent_drawn_lift_km(d, footprint);
        if lod.k <= 0.0 {
            radii[1] = radii[0];
            break;
        }
    }
    let p = lod_position(lod, radii[0], radii[1]);
    out.dir = p;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    let world = world_from_local * vec4<f32>(p, 1.0);
    out.clip = position_world_to_clip(world.xyz);
    return out;
}

@fragment
fn fragment(in: SphereOut) -> @location(0) vec4<f32> {
    let d = normalize(in.dir);
    // The continuous detail derivatives stay in uniform control flow (WGSL/Tint requirement).
    let dpx = dpdx(d);
    let dpy = dpdy(d);
    let s = recent_sample(d);
    let footprint = pixel_footprint_m(dpx, dpy);
    // No land near enough to draw: recent_land is 0 wherever the frames' land fraction is.
    let open_ocean = s.y <= 0.0;
    let reach = detail_reach_m(select(DEEP_SPACING_M, OVERVIEW_SPACING_M, overview_bound()));
    var elev = 0.0;
    var sea_m = 0.0;
    var land = 0.0;
    var extra = 0.0;
    var lake_m = 0.0;
    if open_ocean {
        sea_m = recent_sea_m(d, s.x, footprint);
    } else {
        let fine = recent_fine(d, s.x, footprint);
        elev = fine.x;
        sea_m = recent_water_m(d, s, elev, footprint);
        land = recent_land(s, fine);
        extra = recent_extra_km(s, fine, land);
        if land > 0.0 {
            lake_m = lake_margin_m(d, elev, reach);
        }
    }
    let dhx = dpdx(extra);
    let dhy = dpdy(extra);
    let shore_m = fwidth(lake_m);
    if debug_view() {
        return vec4<f32>(0.0, 1.0, 0.0, 1.0);
    }
    if open_ocean {
        let ice = smoothstep(0.4, 0.6, s.z);
        var albedo = water_albedo(min(sea_m, -1.0));
        if ice > 0.0 {
            albedo = mix(albedo, mix(ice_albedo(), albedo, 0.2), ice);
        }
        return vec4<f32>(painterly(albedo, d, sun(), d), 1.0);
    }
    let ice = smoothstep(0.4, 0.6, s.z);
    let water = water_albedo(min(sea_m, -1.0));
    var albedo = water;
    if land > 0.0 {
        albedo = mix(water, painted_land(d, max(elev, 0.0)), land);
    }
    // Grounded ice shades the elevated land; floating ice overlays water at sea level.
    albedo = mix(albedo, ice_albedo(), ice * land);
    albedo = mix(albedo, mix(ice_albedo(), water, 0.2), ice * (1.0 - land));
    let eps = 1.0 / max(params.endpoint.w, 1.0);
    let frame = tangent_frame(d);
    let dh1 = recent_lift_km(recent_sample(normalize(d + frame[0] * eps)))
        - recent_lift_km(recent_sample(normalize(d - frame[0] * eps)));
    let dh2 = recent_lift_km(recent_sample(normalize(d + frame[1] * eps)))
        - recent_lift_km(recent_sample(normalize(d - frame[1] * eps)));
    let r = params.shape.x;
    var n = bump_normal(normal_from_lifts(d, frame, dh1, dh2, eps), dpx * r, dpy * r, dhx, dhy);
    // The sea lies flat, as in the open ocean, whatever land stands within the differences' reach.
    n = normalize(mix(d, n, land));
    // The era's rivers and lakes over the land, lying flat.
    if land > 0.0 && ice < 1.0 {
        let wet = land_water(d, elev, dpx, dpy, reach, shore_m);
        let w = wet.a * land * (1.0 - ice);
        albedo = mix(albedo, wet.rgb, w);
        n = normalize(mix(n, d, w));
    }
    return vec4<f32>(painterly(albedo, n, sun(), d), 1.0);
}
}

// ---------------------------------------------------------------------------------------------
// Bridge crossfade: both completed views, same camera, mixed in linear colour.

@if(COMPOSITE) {
struct CompositeVertex {
    @location(0) position: vec3<f32>,
}

struct CompositeOut {
    @builtin(position) clip: vec4<f32>,
}

@vertex
fn vertex(v: CompositeVertex) -> CompositeOut {
    var out: CompositeOut;
    // Reversed Z: just in front of the far plane, so the atmosphere still draws over it.
    out.clip = vec4<f32>(v.position.xy, 1e-7, 1.0);
    return out;
}

@fragment
fn fragment(in: CompositeOut) -> @location(0) vec4<f32> {
    let px = vec2<i32>(in.clip.xy);
    let recent = textureLoad(recent_view, px, 0).rgb;
    let deep = textureLoad(deep_view, px, 0).rgb;
    return vec4<f32>(mix(recent, deep, params.endpoint.z), 1.0);
}
}
