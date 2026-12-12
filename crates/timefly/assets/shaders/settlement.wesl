// Settlements in region worlds (M5 plan D7, Task 12): every building of a kit is an instance of
// one of the kit's form meshes (or the block tier's box) under the kit's one material, so Bevy
// draws each form as one instanced batch (ruling R8). The entity's MeshTag carries the building's
// material and seed (`building_tag` in settlement/material.rs):
//   tag = temperate << 31 | mapped << 30 | material << 24 | seed & 0xFFFFFF.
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
// crossfade by Bevy's visibility-range dither (VISIBILITY_RANGE_DITHER), applied first. Where
// the block cap binds (look.cap), the boxes thin out, one building at a time by its seed, over
// the last stretch before the cap's rank, so they melt into the roofscape the terrain paints
// under them instead of ending in a hard ring (NYC from 8 km, 2026-12-10).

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
    // x/w are the generated/mapped cap ranks in metres (zero when unbound).
    // y is the fade share and z the height up to which distance alone ranks a box.
    cap: vec4<f32>,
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
    // x: the face's openings; y: its half width (m); z: the building's height (m), or on a city
    // block's top its half depth (m).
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
// Present-day glass: a tower's floors and its taller ground floor (m), the spandrel below each
// floor's glass band and the slab above it, the mullions' spacing and width; a block of flats'
// floors, its windows' size, sill, spacing and frame (m); the glass's colour (linear), how much
// it varies pane to pane, and its roughness.
const CURTAIN_FLOOR_M: f32 = 3.6;
const CURTAIN_LOBBY_M: f32 = 4.5;
const CURTAIN_SPANDREL: f32 = 0.85;
const CURTAIN_SLAB: f32 = 0.2;
const MULLION_PITCH: f32 = 1.5;
const MULLION: f32 = 0.08;
const FLATS_FLOOR_M: f32 = 3.0;
const FLATS_WINDOW: vec2<f32> = vec2<f32>(1.3, 1.5);
const FLATS_SILL: f32 = 0.9;
const FLATS_PITCH: f32 = 3.0;
const FLATS_FRAME: f32 = 0.06;
const GLASS: vec3<f32> = vec3<f32>(0.05, 0.075, 0.1);
const GLASS_VARY: f32 = 0.35;
const GLASS_ROUGHNESS: f32 = 0.12;
// The value of `opening`'s x on glass.
const GLASS_CODE: f32 = 2.0;
// `Openings::CityBlock`: a city street block's top.
const OPENINGS_CITY_BLOCK: u32 = 7u;
// A city block's yards and gardens seen from above (linear), and a packed house's courtyard's
// half side as a share of its plot.
const CITY_YARD: vec3<f32> = vec3<f32>(0.05, 0.06, 0.03);
const CITY_COURT: f32 = 0.2;
// The block tier's facades (a wall entry's `look.means` w, `Facade`): windows, and glass
// curtain walls on buildings at least this tall (m; the skyline's towers); and how far a
// building's brick or panels shift in hue (red to brown to buff, or blue-grey steel to bronze),
// one building to the next.
const FACADE_WINDOWS: u32 = 1u;
const FACADE_GLAZED: u32 = 2u;
const FACADE_TOWER_M: f32 = 45.0;
const FACADE_HUES: array<vec3<f32>, 4> = array<vec3<f32>, 4>(
    vec3<f32>(1.0, 1.0, 1.0),
    vec3<f32>(0.78, 0.74, 0.74),
    vec3<f32>(1.28, 1.22, 1.08),
    vec3<f32>(1.1, 0.92, 0.84),
);

// The block tier's tower glass, building by building: blue-grey, green, silver and bronze
// (multiplying GLASS, then lightened by up to about three times for the more reflective).
const TOWER_GLASS_TINTS: array<vec3<f32>, 4> = array<vec3<f32>, 4>(
    vec3<f32>(1.0, 1.0, 1.15),
    vec3<f32>(0.8, 1.2, 1.05),
    vec3<f32>(1.9, 1.55, 1.35),
    vec3<f32>(1.5, 1.05, 0.65),
);

// Weathering on walls: the tone wanders by up to this share over a few metres, and the foot of
// a wall, up to this height (m), is darkened and dulled by splashed mud and damp.
const WEATHER_TONE: f32 = 0.12;
const WEATHER_FOOT_M: f32 = 0.8;

// Whether `p` (metres on a wall face: across from its centre, up from the ground) is in an
// opening (x = 1), on glass (x = GLASS_CODE) or on timber, a lintel or a lattice bar (y = 1), for
// a face of openings `code` (`Openings`), half width `half` and wall height `height`, on the
// building of `seed`.
fn opening(code: u32, p: vec2<f32>, half: f32, height: f32, seed: u32) -> vec2<f32> {
    if code == 0u {
        return vec2<f32>(0.0);
    }
    if code == 5u {
        return curtain(p, half, height);
    }
    if code == 6u {
        return flats(p, half, height);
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
// A tower's curtain wall at `p` (as `opening`): glass (x = GLASS_CODE) in a band on every
// floor between the spandrels, cut by mullions, the ground floor glazed nearly to the ground.
fn curtain(p: vec2<f32>, half: f32, height: f32) -> vec2<f32> {
    let across = p.x + half;
    let m = across - MULLION_PITCH * round(across / MULLION_PITCH);
    if abs(m) < 0.5 * MULLION || abs(p.x) > half - MULLION || p.y > height - 0.3 {
        return vec2<f32>(0.0);
    }
    if p.y < CURTAIN_LOBBY_M {
        let glazed = p.y > 0.15 && p.y < CURTAIN_LOBBY_M - 0.5;
        return select(vec2<f32>(0.0), vec2<f32>(GLASS_CODE, 0.0), glazed);
    }
    let up = fract((p.y - CURTAIN_LOBBY_M) / CURTAIN_FLOOR_M) * CURTAIN_FLOOR_M;
    let glazed = up > CURTAIN_SPANDREL && up < CURTAIN_FLOOR_M - CURTAIN_SLAB;
    return select(vec2<f32>(0.0), vec2<f32>(GLASS_CODE, 0.0), glazed);
}

// A block of flats' wall at `p` (as `opening`): a glazed window, in a thin frame, to each room
// on every floor, centred on the face; none in the parapet.
fn flats(p: vec2<f32>, half: f32, height: f32) -> vec2<f32> {
    let cells = floor(2.0 * half / FLATS_PITCH);
    let x0 = -0.5 * cells * FLATS_PITCH;
    let k = floor((p.x - x0) / FLATS_PITCH);
    let floor_y = floor(p.y / FLATS_FLOOR_M) * FLATS_FLOOR_M;
    let q = vec2<f32>(p.x - (x0 + (k + 0.5) * FLATS_PITCH), p.y - floor_y - FLATS_SILL);
    let inside = cells >= 1.0
        && k >= 0.0
        && k < cells
        && abs(q.x) < 0.5 * FLATS_WINDOW.x
        && q.y > 0.0
        && q.y < FLATS_WINDOW.y
        && floor_y + FLATS_SILL + FLATS_WINDOW.y < height - 0.4;
    if !inside {
        return vec2<f32>(0.0);
    }
    let frame = abs(q.x) > 0.5 * FLATS_WINDOW.x - FLATS_FRAME
        || q.y < FLATS_FRAME
        || q.y > FLATS_WINDOW.y - FLATS_FRAME
        || abs(q.x) < 0.5 * FLATS_FRAME;
    return select(vec2<f32>(GLASS_CODE, 0.0), vec2<f32>(0.0), frame);
}

// A pane's glass at `p` on the building of `seed`: dark, a little bluer or more bronze by the
// building, each pane (a mullion bay and a floor) a little lighter or darker (blinds, lights).
fn glass(p: vec2<f32>, seed: u32) -> vec3<f32> {
    let bay = u32(floor(p.x / MULLION_PITCH + 1000.0));
    let storey = u32(floor(p.y / FLATS_FLOOR_M));
    let pane = unit(seed ^ (bay * 0x85ebca6bu) ^ (storey * 0xc2b2ae35u));
    let hue = unit(seed ^ 0x165667b1u);
    let tint = mix(vec3<f32>(0.85, 1.0, 1.15), vec3<f32>(1.2, 1.0, 0.8), hue);
    return GLASS * tint * (1.0 + (pane * 2.0 - 1.0) * GLASS_VARY);
}

// The share of [x - w/2, x + w/2] lying in [lo, hi) of each period `period` (lo < hi <= period):
// a band pattern box-filtered over a pixel `w` wide.
fn filtered_band(x: f32, w: f32, period: f32, lo: f32, hi: f32) -> f32 {
    let a = band_integral(x - 0.5 * w, period, lo, hi);
    let b = band_integral(x + 0.5 * w, period, lo, hi);
    return clamp((b - a) / w, 0.0, 1.0);
}

// How much of [0, x) lies in [lo, hi) of each period.
fn band_integral(x: f32, period: f32, lo: f32, hi: f32) -> f32 {
    let k = floor(x / period);
    let r = x - k * period;
    return k * (hi - lo) + clamp(r - lo, 0.0, hi - lo);
}

// The block tier's curtain wall at `p` (as `curtain`), box-filtered over footprint `w`: the
// glass's share, between the floors' spandrels and slabs and the mullions.
fn curtain_cover(p: vec2<f32>, half: f32, w: vec2<f32>) -> f32 {
    let across = p.x + half + 0.5 * MULLION;
    let mullion = filtered_band(across, w.x, MULLION_PITCH, 0.0, MULLION);
    let up = p.y - CURTAIN_LOBBY_M;
    let floors = filtered_band(up, w.y, CURTAIN_FLOOR_M, CURTAIN_SPANDREL, CURTAIN_FLOOR_M - CURTAIN_SLAB);
    let lobby = filtered_band(p.y, w.y, 1e6, 0.15, CURTAIN_LOBBY_M - 0.5);
    return (1.0 - mullion) * (floors + lobby);
}

// The block tier's flats at `p` (as `flats`), box-filtered over footprint `w`: the windows'
// share, a window to each room on every floor.
fn flats_cover(p: vec2<f32>, half: f32, w: vec2<f32>) -> f32 {
    let cells = floor(2.0 * half / FLATS_PITCH);
    let x0 = -0.5 * cells * FLATS_PITCH;
    let margin = 0.5 * (FLATS_PITCH - FLATS_WINDOW.x);
    let across = filtered_band(p.x - x0, w.x, FLATS_PITCH, margin, FLATS_PITCH - margin);
    let up = filtered_band(p.y, w.y, FLATS_FLOOR_M, FLATS_SILL, FLATS_SILL + FLATS_WINDOW.y);
    let inside = select(0.0, 1.0, cells >= 1.0 && abs(p.x) < -x0);
    return across * up * inside;
}

// A building's glass on the block tier, one colour for the whole building: a tower's from
// dark blue-grey to green, silver or bronze; a block of flats' windows dark.
fn tower_glass(seed: u32, tower: bool) -> vec3<f32> {
    let kind = pcg(seed ^ 0x3c6ef372u) & 3u;
    let lift = mix(1.0, 3.2, unit(seed ^ 0x1b873593u));
    let tint = TOWER_GLASS_TINTS[kind];
    return select(GLASS, GLASS * tint * lift, tower);
}

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

// A hash of `seed` as a value in [0, 1).
fn unit(seed: u32) -> f32 {
    return f32(pcg(seed) >> 8u) / 16777216.0;
}

// A city street block's top (`Openings::CityBlock`, city fabric's middle band): its houses'
// roofs and yards seen from above, at `p` (m from its centre) on a top `half` (m) on a side.
// The seed carries the block's grain (`city_block_seed`): its houses' depth and frontage
// (quarter metres) and whether they fill it (packed round their own courtyards) or stand in rows
// along its sides with gardens behind. Each house's roof takes its own tone, and the slope
// facing the street is lit apart from the one facing the yard; as the pixel outgrows a house
// the top fades to the mean of roofs and yards, so nothing shimmers.
fn city_roofs(p: vec2<f32>, half: vec2<f32>, seed: u32, roof: vec3<f32>, pixel: f32) -> vec3<f32> {
    let depth = max(f32(seed & 0xffu) * 0.25, 4.0);
    let front = max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0);
    let packed = ((seed >> 16u) & 1u) == 1u;
    var tone = 1.0;
    var yard = 0.0;
    var yard_share = 0.0;
    if packed {
        let cell = vec2<f32>(front, depth);
        let q = (p + half) / cell;
        let id = vec2<i32>(floor(q));
        let f = fract(q) - 0.5;
        yard = step(abs(f.x), CITY_COURT) * step(abs(f.y), CITY_COURT);
        yard_share = 4.0 * CITY_COURT * CITY_COURT;
        let house = pcg(seed ^ (bitcast<u32>(id.x) * 73856093u) ^ (bitcast<u32>(id.y) * 19349663u));
        tone = (0.85 + 0.3 * unit(house)) * select(0.92, 1.06, abs(f.x) > abs(f.y));
    } else {
        let inner = half - abs(p);
        let across_x = inner.x < inner.y;
        let e = min(inner.x, inner.y);
        let along = select(p.x, p.y, across_x);
        let side = select(select(2u, 3u, p.y > 0.0), select(0u, 1u, p.x > 0.0), across_x);
        yard = step(depth, e);
        let open = max(2.0 * half - 2.0 * depth, vec2<f32>(0.0));
        yard_share = open.x * open.y / max(4.0 * half.x * half.y, 1.0);
        let id = i32(floor(along / front));
        let house = pcg(seed ^ (side * 2654435761u) ^ (bitcast<u32>(id) * 73856093u));
        tone = (0.85 + 0.3 * unit(house)) * select(0.9, 1.08, e < 0.5 * depth);
    }
    let detail = mix(roof * tone, CITY_YARD, yard);
    let mean = mix(roof, CITY_YARD, yard_share);
    let small = min(front, depth);
    let seen = 1.0 - smoothstep(0.15 * small, 0.6 * small, pixel);
    return mix(mean, detail, seen);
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

// Work in coordinates relative to the curved stem. Each leaf starts on the
// stem, with independent growth nodes on either side. Return coverage distance
// and light, picking the most interior leaf where blades overlap.
fn runner(dx: f32, y: f32, progress: f32, seed: u32, detail: f32) -> vec2<f32> {
    if abs(dx) > 0.32 || progress > 1.0 {
        return vec2<f32>(-1.0, 0.0);
    }
    let scale = 1.0 - 0.5 * progress;
    let side = seed ^ select(0u, 0x9351u, dx > 0.0);
    let row = floor(y / 0.13);
    var edge = 0.014 * scale - abs(dx);
    var light = 0.14;
    for (var k = -2; k <= 1; k++) {
        let node = pcg(side ^ u32(i32(row) + k));
        let dy = y - (row + f32(k) + 0.08 + 0.84 * unit(node)) * 0.13;
        let angle = mix(-0.48, 0.98, unit(node ^ 17u));
        let axis = normalize(vec2<f32>(1.0, angle));
        let delta = vec2<f32>(abs(dx), dy);
        let size = mix(0.095, 0.245, unit(node ^ 31u)) * scale;
        let along = dot(delta, axis) / size;
        let across = abs(dot(delta, vec2<f32>(-axis.y, axis.x))) / size;
        // Rounded shoulders, shallow side lobes and a pointed tip.
        let blade = 0.38 * sqrt(max(0.0, 1.0 - pow(abs(along - 0.38) / 0.62, 2.0)))
            * (1.0 - 0.67 * along) + 0.072 * smoothstep(0.0, 0.15, 0.15 - abs(along - 0.38));
        let d = size * min(min(along + 0.04, 1.0 - along), blade - across);
        if d > edge {
            edge = d;
            light = 0.22 + 0.55 * unit(node ^ 53u) + 0.16 * along - 0.45 * across;
        }
    }
    let canopy = scale * 0.13 - abs(dx);
    return vec2<f32>(min(mix(canopy, edge, detail), (1.0 - progress) * 0.8), light);
}

fn ivy(p: vec2<f32>, half: f32, height: f32, seed: u32, pixel: f32, base: vec3<f32>) -> vec3<f32> {
    let r = unit(seed);
    if r >= 0.18 || half < 1.2 || p.y < 0.0 {
        return base;
    }
    let h = min(height, 7.0) * mix(0.48, 0.94, unit(seed ^ 71u));
    let t = p.y / max(h, 0.01);
    let x = half - select(p.x, -p.x, r < 0.09);
    let width = min(half * 0.57, 1.65);
    if x > width + 0.35 || t > 1.0 {
        return base;
    }
    let detail = 1.0 - smoothstep(0.025, 0.12, pixel);
    let phase = r * 35.0;
    let stem = width * (0.28 + 0.055 * sin(p.y * 2.3 + phase) + 0.025 * sin(p.y * 5.0));
    let outer = stem + width * smoothstep(0.0, 0.48, t) * (0.58 + 0.07 * sin(p.y * 3.1));
    let inner = stem - width * smoothstep(0.12, 0.47, t) * 0.19;
    let a = runner(x - stem, p.y, t, seed, detail);
    let b = runner(x - outer, p.y, t / 0.76, seed ^ 103u, detail);
    let c = runner(x - inner, p.y, t / 0.58, seed ^ 197u, detail);
    let pair = select(a, b, b.x > a.x);
    let vine = select(pair, c, c.x > pair.x);
    let aa = clamp(pixel * 0.65, 0.004, 0.055);
    if vine.x < -aa {
        return base;
    }
    let cover = smoothstep(-aa, aa, vine.x);
    let sun = value_noise(p * 3.6, seed) * 0.32 + mix(0.42, vine.y, detail) * 0.68;
    let green = mix(vec3<f32>(0.008, 0.029, 0.012), vec3<f32>(0.12, 0.265, 0.052), sun);
    return mix(base, green, cover);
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
    let tag = get_tag(in.instance_index);
    let seed = tag & 0xFFFFFFu;
    let offset = vec2<f32>(unit(seed), unit(seed ^ 0x5bd1e995u));
    var out: SettlementVertexOutput;
    // The block tier thins out before its cap: a box ranks as the cap ranks it (its distance,
    // scaled down for a tall one, `block_rank`), and is kept while its seed's draw is under
    // the fade; a dropped box collapses to one point outside the clip volume.
    let cap = select(look.cap.x, look.cap.w, (tag & 0x40000000u) != 0u);
    if in.color.g > 0.5 && cap > 0.0 {
        let rank = distance(world_from_local[3].xyz, camera)
            * look.cap.z / max(scale.y, look.cap.z);
        let fade = 1.0 - smoothstep(cap * (1.0 - look.cap.y), cap, rank);
        if unit(seed ^ 0x3c6ef372u) >= fade {
            out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return out;
        }
    }
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    out.uv = metres / look.params.x + offset;
    out.world_tangent = normalize((world_from_local * vec4<f32>(axis_a, 0.0)).xyz);
    out.world_bitangent = normalize((world_from_local * vec4<f32>(axis_b, 0.0)).xyz);
    out.instance_index = in.instance_index;
    out.part = vec2<f32>(round(in.color.r * 255.0), in.color.g);
    out.face_m = metres;
    let code = round(in.color.b * 255.0);
    out.openings = vec3<f32>(
        code,
        in.color.a * dot(axis_a, scale),
        select(scale.y, 0.5 * dot(axis_b, scale), u32(code) == OPENINGS_CITY_BLOCK),
    );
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
    let material = min((tag >> 24u) & 63u, 3u);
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
    let glazed = o.x > 1.5;
    let opening_colour = select(
        select(RECESS, TIMBER * jitter, o.y > 0.5),
        glass(in.face_m, seed),
        glazed,
    );
    let weather = select(vec3<f32>(1.0), weathering(in.face_m, seed), wall);
    // A present-day wall's hue, building by building (the facade materials only).
    let facade = u32(look.means[material * 2u].w + 0.5);
    let hue = select(
        vec3<f32>(1.0),
        FACADE_HUES[pcg(seed ^ 0x2545f491u) & 3u],
        facade > 0u && (u32(in.part.x) == 0u || block),
    );
    var albedo = select(
        select(texel * surface.yzw * jitter * weather * hue, opening_colour, painted),
        look.means[entry].rgb,
        block,
    );
    // Derivatives in uniform control flow only (Tint rejects fwidth under the `block` branch).
    let face_w = fwidth(in.face_m);
    let pixel = length(face_w);
    // The block tier's sides take the wall's colour, not the roof's, and a facade material's
    // its windows or glass. The pattern is box-filtered over the pixel's footprint
    // (`filtered_band`), so floors and mullions show while they span a pixel or two and blend
    // to their glass share beyond, with no shimmer and no flat fade.
    var block_glass = 0.0;
    if block && abs(face.y) < 0.5 {
        albedo = look.means[material * 2u].rgb * jitter * hue;
        if facade > 0u {
            let tower = facade == FACADE_GLAZED && in.openings.z >= FACADE_TOWER_M;
            let w = max(face_w, vec2<f32>(1e-3));
            let cover = select(
                flats_cover(in.face_m, in.openings.y, w),
                curtain_cover(in.face_m, in.openings.y, w),
                tower,
            );
            albedo = mix(albedo, tower_glass(seed, tower), cover);
            block_glass = cover * select(0.5, 1.0, tower);
        }
    }
    // A city street block's top: its houses' roofs and yards.
    if block && u32(in.openings.x) == OPENINGS_CITY_BLOCK && face.y > 0.5 {
        let roof = look.means[material * 2u + 1u].rgb * jitter;
        albedo = city_roofs(in.face_m, in.openings.yz, seed, roof, pixel);
    }
    // Surface layers: baked brick, whitewash and stone.
    let masonry = layer == 0 || layer == 2 || layer == 6;
    if wall && !painted && masonry && (tag >> 31u) != 0u && abs(face.y) < 0.08 {
        let side = select(1u, 2u, face.x > 0.0) + select(0u, 2u, face.z > 0.0);
        albedo = ivy(in.face_m, in.openings.y, in.openings.z, seed ^ (side * 7919u), pixel, albedo);
    }
    let normal = select(bent, face, block || painted);
    let roughness = mix(
        select(select(nr.w, 0.95, block || painted), GLASS_ROUGHNESS, glazed),
        GLASS_ROUGHNESS,
        block_glass,
    );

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
