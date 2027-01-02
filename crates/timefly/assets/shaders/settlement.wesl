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
// varied in tone and warmth by the seed, is the albedo; the normal-and-roughness layer bends the face's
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
//
// In a polar night (`night/` in the shell) the lamps are on behind some of a modern facade's
// windows (`window_light`): the light is added to what the wall shows by moonlight.

@if(!SETTLEMENT_CROWD)
import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag, mesh_normal_local_to_world};
@if(VISIBILITY_RANGE_DITHER && !SETTLEMENT_CROWD)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::mesh_view_bindings::view;
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_types::FOG_MODE_EXPONENTIAL_SQUARED;
@if(DISTANCE_FOG)
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import package::daylight::daylight_share;
import package::growth::grown;

@if(DISTANCE_FOG)
fn use_fog_only(fog_world: vec3<f32>) -> bool {
    let scaled_ray = (fog_world - view.world_position.xyz) * fog.be.x;
    return fog.mode == FOG_MODE_EXPONENTIAL_SQUARED && fog.base_color.a >= 1.0
        && dot(scaled_ray, scaled_ray) >= 8.0;
}

// `SettlementLook` in settlement/material.rs.
struct SettlementLook {
    // Per material and part (material × 2 + part): x the layer, yzw the tint.
    surfaces: array<vec4<f32>, 10>,
    // The same entries' mean colours (linear, tinted), for the block tier.
    means: array<vec4<f32>, 10>,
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
    @if(SETTLEMENT_CROWD)
    @location(6) origin_yaw: vec4<f32>,
    @if(SETTLEMENT_CROWD)
    @location(7) inst_scale: vec3<f32>,
    @if(SETTLEMENT_CROWD)
    @location(8) inst_tag: u32,
    @if(SETTLEMENT_CROWD)
    @location(9) inst_dither: i32,
}

struct SettlementVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @if(!SETTLEMENT_BLOCK)
    // Metres on the face, in textures (look.params.x), offset by the seed.
    @location(2) uv: vec2<f32>,
    @if(!SETTLEMENT_BLOCK && !SETTLEMENT_SIMPLE)
    @location(3) world_tangent: vec3<f32>,
    @if(!SETTLEMENT_BLOCK && !SETTLEMENT_SIMPLE)
    @location(4) world_bitangent: vec3<f32>,
    @location(5) @interpolate(flat) instance_index: u32,
    @location(10) @interpolate(flat) tag: u32,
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
// Modern walls share a metre-scale window pattern at both levels of detail.
const GLASS: vec3<f32> = vec3<f32>(0.05, 0.075, 0.1);
const GLASS_ROUGHNESS: f32 = 0.22;
// `Openings::CityBlock`: a city street block's top.
const OPENINGS_CITY_BLOCK: u32 = 7u;
const OPENINGS_CHAPEL: u32 = 17u;
// Openings on the two long walls of an apartment block (meshes/balconies.rs).
const RECESSED: u32 = 8u;
const PROJECTING: u32 = 9u;
const BALCONY_SLAB: u32 = 10u;
const BALCONY_RAIL: u32 = 11u;
// A front longer (m) than these is a slab's, and one with five runs of balconies (balconies.rs).
const SLAB_M: f32 = 36.0;
const LONG_SLAB_M: f32 = 66.0;
const BROWNSTONE_FRONT: u32 = 12u;
const BROWNSTONE_REAR: u32 = 13u;
const SANDSTONE: u32 = 14u;
const IRON: u32 = 15u;
const CORNICE: u32 = 16u;
// The European town houses and the street blocks they stand in (meshes/town.rs).
const SASH_FRONT: u32 = 18u;
const SASH_REAR: u32 = 19u;
const TIMBER_WALL: u32 = 20u;
const CHURCH_WINDOW: u32 = 21u;
const DORMER: u32 = 22u;
// The kit material of a church among town houses (`MATERIAL_MONUMENT`).
const CHURCH_STONE: u32 = 3u;
const STREET_BLOCK: u32 = 23u;
const STREET_YARD: u32 = 24u;
// A distant packed block's roofs and walls, plot by plot, the least share of the block's height
// a plot stands at, and their mean (`PACKED_MEAN`).
const PACKED_ROOF: u32 = 25u;
const PACKED_WALL: u32 = 26u;
// A house's wall in a city's middle band (`Openings::AerialWall`).
const AERIAL_WALL: u32 = 27u;
const MARBLE_FRONT: u32 = 28u;
const MARBLE_STEP: u32 = 29u;
// The foundation of a building on a slope (`meshes::foundation_mesh`), and its weathered concrete.
const FOUNDATION: u32 = 30u;
const FOUNDATION_CONCRETE: vec3<f32> = vec3<f32>(0.30, 0.285, 0.26);
// A school's walls (`Openings::Classrooms`): one broad bank of windows to a classroom, its width
// and its storey's height (m), and how many of its lamps burn at night beside a home's.
const CLASSROOMS: u32 = 31u;
const CLASSROOM_M: vec2<f32> = vec2<f32>(7.6, 4.0);
const CLASSROOMS_LIT: f32 = 0.2;
// Baltimore County marble, scrubbed.
const STEP_MARBLE = vec3<f32>(0.60, 0.585, 0.54);
// The top of a marble-stepped house's stoop and basement, as a share of its height
// (`meshes::stoop`), and the height (m) under which it has two storeys and not three.
const MARBLE_LANDING: f32 = 0.1;
const LOW_ROWHOUSE_M: f32 = 8.8;
const PACKED_LEAST: f32 = 0.56;
const PACKED_MEAN: f32 = 0.78;
// The bit of a street block's seed that gives its walls storeys of glazed windows.
const GLAZED_ROW: u32 = 0x20000u;
// The share of a building's height its windows stop at is `COLOR.g` past the block flag over
// this (`HEAD_CODE`).
const HEAD_CODE: f32 = 0.49;
// A street block's rows in the unit form (`ROW`), the least share of the block's height a
// stretch of roof stands at, their mean (`STRETCH_MEAN`), and the drop (m) from a mansard's
// ridge to its break and to its cornice.
const STREET_ROW: f32 = 0.2;
const STRETCH_LEAST: f32 = 0.74;
const STRETCH_MEAN: f32 = 0.87;
const MANSARD_DROP: vec2<f32> = vec2<f32>(0.6, 3.2);
const MANSARD_SLOPE: f32 = 1.2;
// The range of mews or workshops in a street block's yard: the side it is coded as, its depth
// and its clearance from the rows (m), the share of yards with one, and its height against the
// block's (`GridLay::back_ranges` lays the near ones).
const YARD_RANGE: u32 = 4u;
const RANGE_M: vec2<f32> = vec2<f32>(7.0, 4.0);
const RANGE_SHARE: f32 = 0.6;
const RANGE_RISE: f32 = 0.62;
// Added to the level of a distant block's rows, each one stretch at the mean height.
const WHOLE_ROW: u32 = 4u;
// Linear colours: white-painted sashes, a yard's paving, its grass, and the oak of a frame.
const SASH_PAINT: vec3<f32> = vec3<f32>(0.52, 0.50, 0.44);
const YARD_PAVING: vec3<f32> = vec3<f32>(0.115, 0.10, 0.08);
const YARD_GRASS: vec3<f32> = vec3<f32>(0.045, 0.062, 0.022);
const OAK: vec3<f32> = vec3<f32>(0.05, 0.034, 0.023);
const CONCRETE: vec3<f32> = vec3<f32>(0.62, 0.56, 0.46);
const GUARD_GLASS: vec3<f32> = vec3<f32>(0.115, 0.22, 0.255);
const RAIL_METAL: vec3<f32> = vec3<f32>(0.042, 0.054, 0.063);
// A city block's yards and gardens seen from above (linear), and a packed house's courtyard's
// half side as a share of its plot.
const CITY_YARD: vec3<f32> = vec3<f32>(0.05, 0.06, 0.03);
const CITY_COURT: f32 = 0.2;
// Modern facades (a wall entry's `look.means` w, `Facade`): windows, and glass
// curtain walls on buildings at least this tall (m; the skyline's towers); and how far a
// building's brick or panels shift in hue (red to brown to buff, or blue-grey steel to bronze),
// one building to the next.
const FACADE_WINDOWS: u32 = 1u;
const FACADE_GLAZED: u32 = 2u;
const FACADE_HOUSE: u32 = 3u;
const FACADE_TOWER_M: f32 = 45.0;
// How far (stops) the region camera's exposure falls in a whole night (`NIGHT_STOPS` in the
// shell's night/mod.rs), the share of the windows lit then, how many of them (bays and storeys)
// have as many lit, and their lamps' light on the screen (linear): warm bulbs, and the whiter tubes
// and screens.
const NIGHT_STOPS: f32 = 1.9;
const WINDOWS_LIT: f32 = 0.38;
const WINDOW_GROUP: vec2<u32> = vec2<u32>(4u, 3u);
const LAMP_WARM: vec3<f32> = vec3<f32>(1.0, 0.50, 0.15);
const LAMP_WHITE: vec3<f32> = vec3<f32>(0.80, 0.72, 0.52);
// A church's stained glass with the light behind it (linear), what it comes to from far off, and how
// much of it shows from outside by day.
const STAINED_BLUE: vec3<f32> = vec3<f32>(0.05, 0.13, 0.95);
const STAINED_RUBY: vec3<f32> = vec3<f32>(0.95, 0.04, 0.05);
const STAINED_GOLD: vec3<f32> = vec3<f32>(1.0, 0.52, 0.08);
const STAINED_GREEN: vec3<f32> = vec3<f32>(0.06, 0.5, 0.16);
const STAINED_MEAN: vec3<f32> = vec3<f32>(0.37, 0.135, 0.3);
const STAINED_DULL: f32 = 0.09;
const FACADE_HUES: array<vec3<f32>, 4> = array<vec3<f32>, 4>(
    vec3<f32>(1.0, 1.0, 1.0),
    vec3<f32>(0.78, 0.74, 0.74),
    vec3<f32>(1.28, 1.22, 1.08),
    vec3<f32>(1.1, 0.92, 0.84),
);
// The same for a brick wall (red, plum, buff, deep red, dark, yellow, orange, grey) and for a
// rendered one's paint (white, cream, grey, ochre, pink, green, blue, sand): Tony, 2026-12-23,
// "Berlin has a similar problem with all the buildings looking the same".
const BRICK_LAYER: u32 = 0u;
const RENDER_LAYER: u32 = 2u;
const BRICK_HUES: array<vec3<f32>, 8> = array<vec3<f32>, 8>(
    vec3<f32>(1.0, 1.0, 1.0),
    vec3<f32>(0.78, 0.74, 0.8),
    vec3<f32>(1.3, 1.5, 1.45),
    vec3<f32>(1.0, 0.76, 0.66),
    vec3<f32>(0.56, 0.56, 0.6),
    vec3<f32>(1.4, 1.72, 1.4),
    vec3<f32>(1.22, 0.98, 0.78),
    vec3<f32>(0.9, 1.5, 1.95),
);
const RENDER_PAINTS: array<vec3<f32>, 8> = array<vec3<f32>, 8>(
    vec3<f32>(1.04, 1.04, 1.03),
    vec3<f32>(1.06, 0.98, 0.8),
    vec3<f32>(0.62, 0.63, 0.64),
    vec3<f32>(0.98, 0.72, 0.4),
    vec3<f32>(1.0, 0.7, 0.58),
    vec3<f32>(0.72, 0.84, 0.66),
    vec3<f32>(0.68, 0.79, 0.92),
    vec3<f32>(0.84, 0.75, 0.6),
);
// Flat roofs (linear; `FLAT_ROOFS` in finishes.rs): gravel, weathered concrete, bitumen, pale
// membrane, sedum and felt, clay pavers.
const FLAT_ROOFS: array<vec3<f32>, 8> = array<vec3<f32>, 8>(
    vec3<f32>(0.27, 0.255, 0.23),
    vec3<f32>(0.34, 0.325, 0.3),
    vec3<f32>(0.09, 0.09, 0.095),
    vec3<f32>(0.52, 0.51, 0.49),
    vec3<f32>(0.2, 0.2, 0.2),
    vec3<f32>(0.14, 0.17, 0.11),
    vec3<f32>(0.3, 0.19, 0.14),
    vec3<f32>(0.4, 0.37, 0.32),
);
const FLAT_ROOFS_MEAN: vec3<f32> = vec3<f32>(0.283, 0.264, 0.236);

// Tower glass, building by building: blue-grey, green, silver and bronze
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
// opening (x = 1), or on timber, a lintel or a lattice bar (y = 1), for
// a face of openings `code` (`Openings`), half width `half` and wall height `height`, on the
// building of `seed`.
fn opening(code: u32, p: vec2<f32>, half: f32, height: f32, seed: u32) -> vec2<f32> {
    if code == OPENINGS_CHAPEL {
        // A chapel's nave occupies only the lower ~36% of total steeple height; place tall
        // arched windows inside that nave band rather than at 0.62 * steeple height.
        let y0 = 0.08 * height;
        let y1 = 0.30 * height;
        if p.y < y0 || p.y >= y1 {
            return vec2<f32>(0.0);
        }
        let spacing = 3.5;
        let cells = floor(2.0 * half / spacing);
        let x0 = -0.5 * cells * spacing;
        let k = floor((p.x - x0) / spacing);
        if cells < 1.0 || k < 0.0 || k >= cells {
            return vec2<f32>(0.0);
        }
        let cx = x0 + (k + 0.5) * spacing;
        let dx = abs(p.x - cx);
        let win_half = 0.55;
        let arch_y = y1 - win_half;
        let in_rect = dx < win_half && p.y < arch_y;
        let in_arch = p.y >= arch_y && length(vec2<f32>(dx, p.y - arch_y)) < win_half;
        let in_trim = (dx < win_half + 0.08 && p.y < arch_y)
            || (p.y >= arch_y && length(vec2<f32>(dx, p.y - arch_y)) < win_half + 0.08);
        if in_rect || in_arch {
            return vec2<f32>(1.0, 0.0);
        }
        return select(vec2<f32>(0.0), vec2<f32>(0.0, 1.0), in_trim);
    }
    if code == 0u || code > 4u {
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
    let lower = select(-1.0, GROUND_WINDOW_SILL, code == 3u && height >= 3.2);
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

// Where `y`, a share of a marble-stepped rowhouse's height, falls on the high-stoop house's front
// below, and how much it is stretched there: a lower basement, and two storeys or three.
fn marble_storeys(y: f32, height: f32) -> vec2<f32> {
    let two = height < LOW_ROWHOUSE_M;
    let first = select(0.40, 0.55, two);
    if y < MARBLE_LANDING {
        return vec2<f32>(y, 1.0) * 0.16 / MARBLE_LANDING;
    }
    if y < first {
        let k = 0.30 / (first - MARBLE_LANDING);
        return vec2<f32>(0.16 + (y - MARBLE_LANDING) * k, k);
    }
    if two || y >= 0.70 {
        let from_y = select(0.70, first, two);
        let k = 0.31 / (1.0 - from_y);
        return vec2<f32>(0.69 + (y - from_y) * k, k);
    }
    let k = 0.23 / (0.70 - first);
    return vec2<f32>(0.46 + (y - first) * k, k);
}

// LPC high-stoop rowhouse. The left bay meets the landing at 0.16 of
// the height. Keep three bays across different lot widths. Distances to
// sills, lintels and sash bars are filtered in the same space as the wall.
// A `marble` one is of brick with sills, lintels and a base course of marble.
fn brownstone(p: vec2<f32>, half: f32, tall: f32, w: vec2<f32>, seed: u32, front: bool,
              marble: bool, stone: vec3<f32>) -> vec4<f32> {
    var at = vec2<f32>(p.y / tall, 1.0);
    if marble {
        at = marble_storeys(at.x, tall);
    }
    // Lengths up the wall are measured on the stretched front.
    let height = tall / at.y;
    let bay = 2.0 * half / 3.0;
    let x = (p.x + half) / bay;
    let y = at.x;
    let basement = y < 0.16;
    let parlour = y >= 0.16 && y < 0.46;
    let door = front && parlour && x < 1.0;
    let bottom = select(select(0.46, 0.69, y >= 0.69), select(0.16, 0.0, basement), y < 0.46);
    let foot = bottom + select(0.044, 0.0, door);
    let head = select(select(bottom + 0.194, 0.397, parlour), 0.127, basement);
    let dx = abs(fract(x) - 0.5) * bay;
    let radius = bay * select(0.245, 0.30, door);
    let aa = max(w, vec2<f32>(0.008));
    let edge = vec2<f32>(radius - dx, min(y - foot, head - y) * height);
    let mask = clamp(edge / aa + 0.5, vec2<f32>(0.0), vec2<f32>(1.0));
    var wall = stone * select(1.0, 0.76, basement);
    let detail = 1.0 - smoothstep(0.08, 0.45, max(w.x, w.y));
    let trim_light = select(stone * 1.45, STEP_MARBLE, marble);
    if marble && front {
        if y > 0.135 && y < 0.17 {
            wall = STEP_MARBLE;
        }
    } else if front {
        let courses = filtered_band(p.y, aa.y, select(0.54, 0.34, basement), 0.0, 0.021);
        wall *= 1.0 - select(0.14, 0.35, basement) * courses;
        if abs(y - 0.16) < 0.008 {
            wall = select(stone * 0.55, trim_light, y > 0.16);
        }
    }
    if edge.x > -0.16 && edge.y > -0.13 {
        // Raised surround with a shadow beneath each projecting stone hood.
        wall *= mix(1.0, select(1.26, 0.56, y < foot), detail);
    }
    if dx < radius + 0.23 && y > head && y < head + 0.014 {
        wall = select(stone * 0.57, select(stone * 1.58, STEP_MARBLE, marble), y > head + 0.004);
    }
    let pane = unit(seed ^ (u32(x) + 7u * u32(bottom * 100.0)));
    var glass = vec3<f32>(0.037, 0.063, 0.084) * (0.65 + 1.5 * pane);
    let bar = abs(y - (foot + head) * 0.5) * height;
    var sash = min(min(edge.x, edge.y), min(2.0 * dx, 1.7 * bar));
    var frame = vec3<f32>(0.43, 0.34, 0.25);
    if door {
        frame = vec3<f32>(0.026, 0.016, 0.011);
        sash = min(min(edge.x, edge.y), min(dx, abs(y - 0.353) * height));
        if y < 0.353 {
            // Paired wooden leaves with a recessed panel above and below the lock rail.
            let panel = abs(fract((y - 0.16) / 0.0965) - 0.5);
            let inset = min(min(dx, radius - dx) - 0.09, (0.38 - panel) * height * 0.0965);
            glass = vec3<f32>(0.085, 0.038, 0.021)
                * mix(1.0, select(0.48, 1.6, inset < 0.03), detail * step(0.0, inset));
        }
    }
    let trim = detail * (1.0 - smoothstep(0.035, 0.085, sash));
    let opening = mask.x * mask.y;
    let colour = mix(wall, mix(glass, frame, trim), opening);
    let average = mix(stone, vec3<f32>(0.062, 0.075, 0.085), 0.32);
    let fade = smoothstep(0.35, 1.3, max(w.x, w.y));
    return vec4<f32>(mix(colour, average, fade), opening * (1.0 - trim) * (1.0 - fade));
}

// How dark smoke and age have made one house of a terrace against the next.
fn soot(seed: u32) -> f32 {
    return mix(0.66, 1.14, unit(seed ^ 0x51ed270bu));
}

// A town house's wall `head` metres tall to its eaves, at `p` (m: across from the middle of a
// front 2 `half` wide, and up), a pixel `w` across: storeys of sash windows in white frames,
// each storey a little lower than the one below, a door or a shop on the ground floor of a
// street `front`, a string course over it and a cornice under the eaves. Everything is filtered
// over the pixel, so the windows settle into bands and then into the wall's mean. The alpha is
// the share of glass.
fn town_wall(p: vec2<f32>, half: f32, head: f32, w: vec2<f32>, seed: u32, front: bool,
             wall: vec3<f32>) -> vec4<f32> {
    let span = 2.0 * half;
    if span < 1.6 || head < 2.4 || p.y > head {
        return vec4<f32>(wall, 0.0);
    }
    let aa = max(w, vec2<f32>(0.004));
    let floors = max(1.0, round(head / 3.05));
    let pitch = vec2<f32>(span / max(1.0, round(span / 2.15)), head / floors);
    let uv = vec2<f32>((p.x + half) / pitch.x, max(p.y, 0.0) / pitch.y);
    let px = aa / pitch;
    let level = min(floor(uv.y), floors - 1.0);
    let bay = floor(uv.x);
    let detail = 1.0 - smoothstep(0.1, 0.45, max(aa.x, aa.y));
    // The tallest windows light the first floor; the top storey's are nearly square.
    let top = select(0.86, 0.74, level > 1.5);
    let sill = 0.27;
    let margin = 0.5 - 0.5 * min(1.05 / pitch.x, 0.62);
    let ground = front && uv.y < 1.0;
    let across = filtered_band(uv.x, px.x, 1.0, margin, 1.0 - margin);
    let up = filtered_band(uv.y, px.y, 1.0, sill, top);
    let cover = across * up;
    // Glass within a painted frame, a rail across its middle and a bar down it.
    let fx = 0.09 / pitch.x;
    let fy = 0.09 / pitch.y;
    let panes = filtered_band(uv.x, px.x, 1.0, margin + fx, 1.0 - margin - fx)
        * filtered_band(uv.y, px.y, 1.0, sill + fy, top - fy);
    let rail = filtered_band(uv.y, px.y, 1.0, 0.5 * (sill + top) - 0.5 * fy, 0.5 * (sill + top) + 0.5 * fy);
    let bar = filtered_band(uv.x, px.x, 1.0, 0.5 - 0.25 * fx, 0.5 + 0.25 * fx);
    var glass_share = clamp(panes * (1.0 - max(rail, bar)), 0.0, 1.0);
    let pane = unit(seed ^ (u32(bay) * 0x85ebca6bu) ^ (u32(level) * 0xc2b2ae35u));
    var glass = GLASS * 0.8 * (1.0 + detail * (pane - 0.45) * 1.3);
    // A brick arch over each window and a pale sill below it.
    let arch = across * filtered_band(uv.y, px.y, 1.0, top, top + 0.07);
    let ledge = across * filtered_band(uv.y, px.y, 1.0, sill - 0.04, sill);
    var colour = wall * (1.0 + 0.2 * arch + 0.5 * ledge);
    colour = mix(colour, SASH_PAINT, clamp(cover - glass_share, 0.0, 1.0));
    colour = mix(colour, glass, glass_share);
    if front {
        // The string course at the first floor and the cornice.
        let course = filtered_band(p.y - pitch.y + 0.12, aa.y, 1000.0, 0.0, 0.16)
            + filtered_band(p.y - head + 0.3, aa.y, 1000.0, 0.0, 0.3);
        let pale = mix(wall, vec3<f32>(0.42, 0.38, 0.31), 0.45);
        let bands = clamp(course, 0.0, 1.0);
        colour = mix(colour, pale, bands);
        glass_share *= 1.0 - bands;
    }
    if ground {
        let bays = round(span / pitch.x);
        if unit(seed ^ 0x7c3a21e5u) < 0.2 {
            // A shop: a painted front with small-paned windows and a fascia over them, its
            // panes, bars and paint one tone once a pixel takes them all in.
            let paint = mix(vec3<f32>(0.07, 0.10, 0.075), vec3<f32>(0.19, 0.10, 0.07),
                unit(seed ^ 0x2f0b4a97u));
            let lights = filtered_band(uv.x, px.x, 1.0, 0.1, 0.9)
                * filtered_band(uv.y, px.y, 1.0, 0.28, 0.76);
            let small_bars = filtered_band(p.x, aa.x, 0.36, 0.0, 0.05);
            let lit = lights * (1.0 - small_bars);
            colour = mix(mix(wall, paint, 0.5), mix(paint, glass * 1.4, lit), 0.4 + 0.6 * detail);
            glass_share = lit;
        } else if bay == floor(unit(seed ^ 0x1f83d9abu) * 2.0) * (bays - 1.0) {
            // The door at one side, panelled and painted, under a fanlight.
            let dx = abs(fract(uv.x) - 0.5) * pitch.x;
            let door = clamp((0.5 - dx) / aa.x + 0.5, 0.0, 1.0)
                * clamp((2.55 - p.y) / aa.y + 0.5, 0.0, 1.0);
            let light = step(2.12, p.y);
            let hue = mix(vec3<f32>(0.025, 0.04, 0.03), vec3<f32>(0.11, 0.028, 0.02),
                step(0.55, unit(seed ^ 0x5be0cd19u)));
            colour = mix(wall * (1.0 + 0.35 * step(dx, 0.66) * step(p.y, 2.75)),
                mix(hue, glass, light), door);
            glass_share = door * light;
        }
    }
    return vec4<f32>(colour, 0.7 * glass_share * detail);
}

// A timber-framed wall `head` metres tall at `p` (as `town_wall`): posts and rails of oak, braces
// in the end panels, casements in the middle ones, plaster between.
fn timber_wall(p: vec2<f32>, half: f32, head: f32, w: vec2<f32>, seed: u32,
               wall: vec3<f32>) -> vec4<f32> {
    let aa = max(w, vec2<f32>(0.004));
    let panels = max(2.0, round(2.0 * half / 1.25));
    let pitch = vec2<f32>(2.0 * half / panels, 2.6);
    let x = (p.x + half) / pitch.x;
    let px = aa / pitch;
    let posts = filtered_band(x + 0.08, px.x, 1.0, 0.0, 0.16);
    let rails = filtered_band(p.y / pitch.y + 0.04, px.y, 1.0, 0.0, 0.08)
        + filtered_band(p.y / pitch.y + 0.04, px.y, 1.0, 0.42, 0.48);
    let detail = 1.0 - smoothstep(0.08, 0.4, max(aa.x, aa.y));
    let panel = floor(x);
    var brace = 0.0;
    if panel < 1.0 || panel >= panels - 1.0 || p.y > head {
        let slant = abs(fract(select(x, -x, panel < 1.0) - p.y / pitch.y) - 0.5) * pitch.x;
        brace = detail * (1.0 - smoothstep(0.06, 0.06 + aa.x, slant));
    }
    let oak = clamp(max(posts, max(rails, brace)), 0.0, 1.0);
    var colour = mix(wall, OAK, oak);
    var glass_share = 0.0;
    if panel >= 1.0 && panel < panels - 1.0 && p.y < head && u32(panel) % 2u == 1u {
        glass_share = filtered_band(x, px.x, 1.0, 0.12, 0.88)
            * filtered_band(p.y / pitch.y, px.y, 1.0, 0.5, 0.88);
        let lead = filtered_band(p.x, aa.x, 0.3, 0.0, 0.05);
        colour = mix(colour, mix(GLASS, OAK, lead), glass_share);
    }
    return vec4<f32>(colour, 0.5 * glass_share * detail);
}

// The colour of a church window's stained glass at `p` (m) on its wall, a pixel `w` across: round
// pictures up each light, a field of diamonds behind them, and lead between; from farther off,
// what those come to.
fn stained_panes(p: vec2<f32>, w: f32, seed: u32) -> vec3<f32> {
    let cell = vec2<f32>(0.55, 0.62);
    let at = p / cell;
    let id = floor(at);
    let q = (at - id - 0.5) * cell;
    let own = pcg(seed ^ (bitcast<u32>(i32(id.y)) * 0x9e3779b1u) ^ (bitcast<u32>(i32(id.x)) * 0x165667b1u));
    let r = length(q);
    let field = select(STAINED_BLUE, STAINED_RUBY, (u32(i32(id.x) + 4096) & 1u) == 1u);
    // Quarters of a picture, each its own colour.
    let quarter = u32(q.x > 0.0) + 2u * u32(q.y > 0.0);
    var hues = array<vec3<f32>, 4>(STAINED_GOLD, STAINED_BLUE, STAINED_RUBY, STAINED_GREEN);
    let picture = hues[(quarter + (own & 3u)) & 3u];
    let slant = abs(fract(vec2<f32>(q.x + q.y, q.x - q.y) / 0.155) - 0.5);
    let lead = max(1.0 - smoothstep(0.012, 0.03, abs(r - 0.21)),
        step(0.21, r) * (1.0 - smoothstep(0.05, 0.12, min(slant.x, slant.y))));
    let near = mix(select(field, picture, r < 0.21), vec3<f32>(0.0), 0.85 * lead);
    // From across the street, broad patches of red and of blue; from across the town, one colour.
    let patch_id = vec2<u32>(vec2<i32>(floor(0.5 * at)));
    let red = (pcg(seed ^ (patch_id.y * 0x9e3779b1u) ^ (patch_id.x * 0x165667b1u)) & 1u) == 1u;
    let lean = 0.31 * (STAINED_RUBY - STAINED_BLUE);
    let broad = STAINED_MEAN + select(-lean, lean, red) * (1.0 - smoothstep(0.6, 1.8, w));
    return mix(near, broad, smoothstep(0.1, 0.45, w));
}

// The light of a church's window whose glass is `glass`, with its candles or lamps lit: as
// `window_light` for the dusk and the dark.
fn church_light(glass: vec3<f32>, night: f32) -> vec3<f32> {
    return glass * smoothstep(0.15, 0.7, night) * exp2(NIGHT_STOPS * night);
}

// A church's wall `head` metres tall: tall round-headed lights of stained glass between
// buttresses.
fn church_wall(p: vec2<f32>, half: f32, head: f32, w: vec2<f32>, seed: u32,
               wall: vec3<f32>) -> Facade {
    if p.y > head {
        return Facade(wall, 0.0, vec3<f32>(0.0));
    }
    let aa = max(max(w.x, w.y), 0.005);
    let bays = max(1.0, round(2.0 * half / 4.2));
    let pitch = 2.0 * half / bays;
    let x = (fract((p.x + half) / pitch) - 0.5) * pitch;
    let r = min(0.85, 0.3 * pitch);
    let spring = 0.86 * head - r;
    // The distance inside the light's outline: a rectangle under a half round.
    let inside = select(min(r - abs(x), p.y - 0.24 * head), r - length(vec2<f32>(x, p.y - spring)),
        p.y > spring);
    let light = clamp(inside / aa + 0.5, 0.0, 1.0);
    let trim = clamp((inside + 0.22) / aa + 0.5, 0.0, 1.0);
    let mullion = filtered_band(x + 0.05, aa, 0.55, 0.0, 0.1);
    let glass = light * (1.0 - mullion);
    let stained = stained_panes(vec2<f32>(x, p.y), aa, seed ^ u32((p.x + half) / pitch));
    // By day the glass is dull from outside, its colours a hint.
    let dull = GLASS * 0.5 + stained * STAINED_DULL;
    return Facade(mix(wall * (1.0 + 0.2 * trim), dull, glass), 0.6 * glass,
        church_light(stained, night_here()) * glass);
}

// The small dark windows of an older town's walls from afar, at `p` (m) on a row of houses `front`
// wide, a pixel `w` across.
fn small_windows(wall: vec3<f32>, p: vec2<f32>, front: f32, w: vec2<f32>) -> vec3<f32> {
    let bay = front / 3.0;
    let bays = filtered_band(p.x, max(w.x, 0.001), bay, 0.34 * bay, 0.66 * bay);
    let floors = filtered_band(p.y, max(w.y, 0.001), 3.0, 1.1, 2.2);
    return mix(wall, RECESS, bays * floors);
}

// A street block's yards from above, at `p` (m from the block's centre) in a yard `half` (m) on
// a side behind houses `front` wide: each house's strip of paving and grass between its walls.
fn street_yard(p: vec2<f32>, half: vec2<f32>, front: f32, seed: u32, w: vec2<f32>) -> vec3<f32> {
    let along_x = half.x >= half.y;
    let q = select(p.yx, p, along_x);
    let px = select(w.yx, w, along_x);
    let strip = floor(q.x / front);
    let plot = pcg(seed ^ (bitcast<u32>(i32(strip)) * 73856093u) ^ select(0u, 977u, q.y > 0.0));
    let depth = max(select(half.x, half.y, along_x), 1.0);
    let back = abs(q.y) / depth;
    let paved = smoothstep(0.35, 0.8, back + 0.5 * unit(plot) - 0.25);
    let seen = 1.0 - smoothstep(0.3 * front, front, max(px.x, px.y));
    let own = mix(YARD_GRASS, YARD_PAVING, paved) * mix(0.7, 1.3, unit(plot ^ 29u));
    let fences = filtered_band(q.x + 0.1, max(px.x, 0.01), front, 0.0, 0.22);
    return mix(mix(YARD_GRASS, YARD_PAVING, 0.5), own, seen) * (1.0 - 0.5 * fences);
}

// A vertex of a distant street block (`street_block` in meshes/town.rs), in metres in the
// instance's own axes, with what the fragment reads of it.
struct StreetVertex {
    at: vec3<f32>,
    normal: vec3<f32>,
    // Along the row from the block's centre, and up a wall or in from the street over a roof.
    face_m: vec2<f32>,
    // The stretch's eaves (m) and its side, 8 more on the end walls, which have no windows; a
    // yard's half sides.
    detail: vec2<f32>,
}

fn street_block_vertex(position: vec3<f32>, normal: vec3<f32>, uv: vec2<f32>, slope: f32,
                       yard: bool, size: vec3<f32>, seed: u32) -> StreetVertex {
    var out: StreetVertex;
    let half = 0.5 * size.xz;
    // The rows are as deep as their houses, or as the block has room for.
    let row = min(vec2<f32>(max(f32(seed & 0xffu) * 0.25, 4.0)), half);
    let open = max(half - row, vec2<f32>(0.0));
    if yard {
        let p = position.xz / (0.5 - STREET_ROW) * open;
        out.at = vec3<f32>(p.x, 0.9, p.y);
        out.normal = vec3<f32>(0.0, 1.0, 0.0);
        out.face_m = p;
        out.detail = open;
        return out;
    }
    let stretch = u32(uv.y + 0.5) / 8u;
    let code = u32(uv.y + 0.5) % 8u;
    let level = code % WHOLE_ROW;
    let side = stretch / 4u;
    let range = side == YARD_RANGE;
    let long = side < 2u || range;
    let away = select(-1.0, 1.0, side % 2u == 0u);
    let depth = select(select(row.x, row.y, long), RANGE_M.x, range);
    var along = select(position.z / (0.5 - STREET_ROW) * open.y, position.x * size.x, long);
    var across = away * (select(half.x, half.y, long) - uv.x * depth);
    let share = mix(STRETCH_LEAST, 1.0, unit(seed ^ (stretch * 0x9e3779b9u)));
    var ridge = size.y * select(share, STRETCH_MEAN, code >= WHOLE_ROW);
    if range {
        // Somewhere in the yard, or nowhere: a yard without one folds it up underground.
        let roll = pcg(seed ^ 0x6a09e667u);
        let room = 2.0 * (open - RANGE_M.y) - vec2<f32>(0.0, RANGE_M.x);
        if room.x < 18.0 || room.y < 0.0 || unit(roll) >= RANGE_SHARE {
            out.at = vec3<f32>(0.0, -1.0, 0.0);
            out.normal = normal;
            return out;
        }
        let length = max(room.x * mix(0.45, 1.0, unit(roll ^ 1u)), 18.0);
        along = position.x * length + (room.x - length) * (unit(roll ^ 2u) - 0.5);
        across = (0.5 - uv.x) * depth + room.y * (unit(roll ^ 3u) - 0.5);
        ridge *= RANGE_RISE;
    }
    let mansard = slope > MANSARD_SLOPE;
    let eaves = max(ridge - select(0.5 * slope * depth, MANSARD_DROP.y, mansard), 0.4 * ridge);
    var y = 0.0;
    if level == 1u {
        y = eaves;
    } else if level == 2u {
        y = ridge;
    } else if level == 3u {
        y = ridge - MANSARD_DROP.x;
    }
    out.at = select(vec3<f32>(across, y, along), vec3<f32>(along, y, across), long);
    let wall = abs(normal.y) < 0.05;
    let end = wall && abs(select(normal.z, normal.x, long)) > 0.5;
    out.normal = normal;
    if !wall {
        var rise = (ridge - eaves) / max(0.5 * depth, 0.1);
        if mansard {
            // The steep slope below the break, or the nearly flat one above it.
            let steep = abs(normal.y) < 0.9;
            rise = select(MANSARD_DROP.x / max(0.34 * depth, 0.1),
                (MANSARD_DROP.y - MANSARD_DROP.x) / max(0.16 * depth, 0.1), steep);
        }
        let out_h = normalize(vec2<f32>(normal.x, normal.z));
        out.normal = normalize(vec3<f32>(out_h.x * rise, 1.0, out_h.y * rise));
    }
    out.face_m = vec2<f32>(select(along, across, end), select(uv.x * depth, y, wall));
    out.detail = vec2<f32>(eaves, f32(side) + select(0.0, 8.0, end));
    return out;
}

// A modern facade at a point: its colour, its share of glass, and the light from its windows.
struct Facade {
    colour: vec3<f32>,
    glazing: f32,
    light: vec3<f32>,
}

// How much of the night there is: the region camera's exposure tells every material at once
// (`night_grading` in the shell's night/mod.rs).
fn night_here() -> f32 {
    return clamp(-view.color_grading.exposure / NIGHT_STOPS, 0.0, 1.0);
}

// The light of a building's window `at` (its bay and storey) in a `night`, or as much of it as is
// `seen` singly: warm lamps for the most part, some whiter, some off. Farther off, a stretch of
// windows shines as one, brighter where more people are at home (as much of it as is `grouped`),
// and beyond that a wall shines evenly, always as bright on the whole. They are lit as the dusk
// falls, and stay as bright on the screen in the dark as they were made.
fn window_light(at: vec2<u32>, seed: u32, seen: f32, grouped: f32, night: f32) -> vec3<f32> {
    if night <= 0.0 {
        return vec3<f32>(0.0);
    }
    let window = pcg(seed ^ (at.x * 0x9e3779b1u) ^ (at.y * 0x165667b1u));
    let group = at / WINDOW_GROUP;
    let homes = pcg(seed ^ 0x3c6ef372u ^ (group.x * 0x9e3779b1u) ^ (group.y * 0x165667b1u));
    let share = WINDOWS_LIT * mix(0.45, 1.55, unit(homes));
    let lit = step(unit(window), share) * mix(0.55, 1.45, unit(window ^ 0x6a09e667u));
    let lamp = mix(LAMP_WARM, LAMP_WHITE, step(0.72, unit(window ^ 0xbb67ae85u)));
    let mean = mix(LAMP_WARM, LAMP_WHITE, 0.28) * mix(WINDOWS_LIT, share, grouped);
    let dusk = smoothstep(0.15, 0.7, night);
    return mix(mean, lit * lamp, seen) * dusk * exp2(NIGHT_STOPS * night);
}

// A whole number of bays fits between corners, including on short return
// walls. Integrate the grid over a pixel so individual windows merge into
// bands and then into their average colour in distant and grazing views.
fn facade_colour(
    p: vec2<f32>, half: f32, height: f32, w: vec2<f32>, seed: u32,
    tower: bool, house: bool, front: bool, wall: vec3<f32>, balcony: u32, block: bool,
    classes: bool,
) -> Facade {
    let span = 2.0 * half;
    let h = select(height, height * 0.75, house);
    if span < 1.8 || h < 2.5 || p.y < 0.0 || p.y > h {
        return Facade(wall, 0.0, vec3<f32>(0.0));
    }
    let style = pcg(seed ^ 0x3c6ef372u);
    // A slab's balconies run on over four bays in five (meshes/balconies.rs).
    let slab = balcony != 0u && span > SLAB_M;
    let balcony_bays = select(7.0, select(16.0, 26.0, span > LONG_SLAB_M), slab);
    let room = select(select(vec2<f32>(3.25, 3.1), vec2<f32>(1.55, 3.6), tower), CLASSROOM_M, classes);
    let bays = select(max(1.0, round(span / room.x)), balcony_bays, balcony != 0u);
    let floors = max(1.0, round(h / room.y));
    let pitch = vec2<f32>(span / bays, h / floors);
    let uv = vec2<f32>(p.x + half, p.y) / pitch;
    let pixel = w / pitch;
    let bay = u32(floor(uv.x));
    let floor_id = u32(floor(uv.y));
    let pane = unit(seed ^ (bay * 0x85ebca6bu) ^ (floor_id * 0xc2b2ae35u));
    let detail = 1.0 - smoothstep(0.18, 0.85, max(pixel.x, pixel.y));
    let groups = pixel / vec2<f32>(WINDOW_GROUP);
    let light = window_light(vec2<u32>(bay, floor_id), seed,
        1.0 - smoothstep(0.4, 1.1, max(pixel.x, pixel.y)),
        1.0 - smoothstep(0.3, 1.2, max(groups.x, groups.y)), night_here())
        * select(1.0, CLASSROOMS_LIT, classes);

    // Punched windows, wider ribbon windows, or a glazed curtain wall.
    let wide = !house && !classes && h > 8.0 && (style & 4u) != 0u;
    let sliding = balcony != 0u && floor_id > 0u
        && select(bay == 1u || bay == 5u, bay % 5u != 0u, slab);
    let margin = select(select(select(0.215, 0.105, wide || sliding), 0.04, tower), 0.09, classes);
    let sill = select(0.245, select(0.17, 0.045, floor_id == 0u), tower);
    let head = select(select(0.82, 0.94, tower), 0.88, classes);
    let across = filtered_band(uv.x, pixel.x, 1.0, margin, 1.0 - margin);
    let up = filtered_band(uv.y, pixel.y, 1.0, select(sill, 0.055, sliding), head);
    let cover = across * up;
    let ledge = filtered_band(uv.y, pixel.y, 1.0, sill - 0.05, sill);
    let frame = wall * (1.0 + 0.48 * ledge * across);
    if tower {
        let tint = TOWER_GLASS_TINTS[style & 3u];
        let lift = mix(0.95, 2.55, unit(seed ^ 0x1b873593u));
        // Group windows with vertical piers or a deeper slab every few
        // floors. These details survive when single panes become subpixel.
        var rib: f32;
        if (style & 8u) != 0u {
            rib = filtered_band(uv.x + 0.22, pixel.x, 5.0, 0.0, 0.44);
        } else {
            rib = filtered_band(uv.y, pixel.y, 4.0, 0.0, 0.42);
        }
        let reflection = 0.72 + 0.65 * p.y / h;
        let glass = GLASS * tint * lift * reflection * (1.0 + detail * (pane - 0.5) * 0.72);
        let glazing = cover * (1.0 - rib);
        return Facade(mix(frame, glass, glazing), glazing, light * glazing);
    }
    // Dark reveals and a light sill. The centre bar stays inside the glass.
    let reveal = filtered_band(uv.y, pixel.y, 1.0, head - 0.065, head);
    var bar = filtered_band(uv.x, pixel.x, 1.0, 0.486, 0.514);
    if classes {
        // Six lights to a classroom's bank, and a rail under its top lights.
        bar = filtered_band(6.0 * (uv.x - margin) / (1.0 - 2.0 * margin) + 0.5,
            6.0 * pixel.x, 1.0, 0.455, 0.545);
        bar = max(bar, filtered_band(uv.y, pixel.y, 1.0, 0.655, 0.675));
    }
    let glass_share = clamp(cover - bar * up, 0.0, 1.0);
    var glass = GLASS * vec3<f32>(0.78, 0.92, 1.06) * (1.0 + detail * (pane - 0.42) * 1.5);
    glass *= 1.0 - 0.65 * reveal;
    var colour = mix(frame, glass, glass_share);
    var lit = glass_share * (1.0 - 0.65 * reveal);
    // The entrance occupies a middle bay under the porch.
    if front && floor_id == 0u && bay == u32(bays * 0.5) {
        let door = (1.0 - smoothstep(0.47 - w.x * 0.5, 0.47 + w.x * 0.5,
            abs(fract(uv.x) - 0.5) * pitch.x)) * (1.0 - smoothstep(2.0, 2.15, p.y));
        colour = mix(colour, mix(wall, TIMBER * 0.24, door), detail);
        lit *= 1.0 - detail;
    }
    if balcony != 0u {
        let shade = select(0.75, 0.50, balcony == RECESSED);
        if sliding {
            colour *= shade;
        }
        if block {
            // At distance replace the slabs and glass guards by their
            // pixel coverage. Keep the ground floor and the roof clear.
            let stacks = select(filtered_band(uv.x, pixel.x, 7.0, 1.0, 2.0)
                + filtered_band(uv.x, pixel.x, 7.0, 5.0, 6.0),
                filtered_band(uv.x, pixel.x, 5.0, 1.0, 5.0), slab);
            let slab = filtered_band(uv.y, pixel.y, 1.0, 0.91, 1.0);
            let guard = filtered_band(uv.y, pixel.y, 1.0, 0.0, 0.35);
            let upper = smoothstep(1.0 - pixel.y * 0.5, 1.0 + pixel.y * 0.5, uv.y);
            let below_roof = 1.0 - smoothstep(floors - 0.2 - pixel.y, floors, uv.y);
            colour = mix(colour, GUARD_GLASS, stacks * guard * upper);
            colour = mix(colour, CONCRETE, stacks * slab * below_roof);
            lit *= (1.0 - 0.5 * stacks * guard * upper) * (1.0 - stacks * slab * below_roof);
        }
    }
    return Facade(colour, 0.68 * glass_share, light * lit);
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

// Separate draws for walls and roofs, shared by the full and block meshes.
// Vary lightness and warmth around the kit colour in linear RGB. Roofs
// carry more contrast since they dominate the view from above.
fn finish_tint(seed: u32, roof: bool) -> vec3<f32> {
    let bits = pcg(seed ^ select(0x27d4eb2fu, 0x94d049bbu, roof));
    let tone = f32(bits >> 16u) / 32767.5 - 1.0;
    let warmth = f32(bits & 65535u) / 32767.5 - 1.0;
    let light = 1.0 + tone * look.params.w * select(0.65, 1.0, roof);
    return light * (vec3<f32>(1.0) + warmth * vec3<f32>(0.13, 0.0, -0.17));
}

// The hue of one modern building's wall, by what faces it.
fn wall_hue(seed: u32, facade: u32, layer: u32) -> vec3<f32> {
    let k = pcg(seed ^ 0x2545f491u);
    if facade == FACADE_WINDOWS && layer == RENDER_LAYER {
        return RENDER_PAINTS[k & 7u];
    }
    if layer == BRICK_LAYER {
        return BRICK_HUES[k & 7u];
    }
    return FACADE_HUES[k & 3u];
}

// One modern building's flat roof, its kit's own `roof` giving way to its covering's colour by
// `share` (`flat_roof` in finishes.rs).
fn flat_roof(seed: u32, roof: vec3<f32>, share: f32) -> vec3<f32> {
    return mix(roof, FLAT_ROOFS[pcg(seed ^ 0x6c62272eu) & 7u], share);
}

// How far a kit whose roofs are of `layer` gives way to them: limewashed terraces mostly stay so.
fn flat_share(facade: u32, layer: u32) -> f32 {
    if facade == 0u {
        return 0.0;
    }
    return select(0.85, 0.35, layer == RENDER_LAYER);
}

// A city street block's top (`Openings::CityBlock`, city fabric's middle band): its houses'
// roofs and yards seen from above, at `p` (m from its centre) on a top `half` (m) on a side.
// The seed carries the block's grain (`city_block_seed`): its houses' depth and frontage
// (quarter metres) and whether they fill it (packed round their own courtyards) or stand in rows
// along its sides with gardens behind. Each house's roof takes its own tone, and the slope
// facing the street is lit apart from the one facing the yard; as the pixel outgrows a house
// the top fades to the mean of roofs and yards, so nothing shimmers.
// `flat_mix` is how far modern coverings replace the kit's roof (`flat_share`).
fn city_roofs(p: vec2<f32>, half: vec2<f32>, seed: u32, roof: vec3<f32>, pixel: f32,
              flat_mix: f32) -> vec3<f32> {
    let depth = max(f32(seed & 0xffu) * 0.25, 4.0);
    let front = max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0);
    let packed = ((seed >> 16u) & 1u) == 1u;
    var tint = vec3<f32>(1.0);
    var own = roof;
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
        tint = finish_tint(house, true) * select(0.92, 1.06, abs(f.x) > abs(f.y));
        own = flat_roof(house, roof, flat_mix);
    } else {
        let inner = half - abs(p);
        let across_x = inner.x < inner.y;
        let e = min(inner.x, inner.y);
        let along = select(p.x, p.y, across_x);
        let side = select(select(2u, 3u, p.y > 0.0), select(0u, 1u, p.x > 0.0), across_x);
        // The central garden spans many frontages. Keep its shape after the
        // individual houses have faded, filtering its edge over one pixel.
        let edge = max(0.5 * pixel, 0.01);
        yard = smoothstep(depth - edge, depth + edge, e);
        let open = max(2.0 * half - 2.0 * depth, vec2<f32>(0.0));
        yard_share = open.x * open.y / max(4.0 * half.x * half.y, 1.0);
        let id = i32(floor(along / front));
        let house = pcg(seed ^ (side * 2654435761u) ^ (bitcast<u32>(id) * 73856093u));
        tint = finish_tint(house, true) * select(0.9, 1.08, e < 0.5 * depth);
        own = flat_roof(house, roof, flat_mix);
    }
    let small = min(front, depth);
    let seen = 1.0 - smoothstep(0.15 * small, 0.6 * small, pixel);
    let garden_seen = select(1.0 - smoothstep(0.5 * depth, 1.5 * depth, pixel), seen, packed);
    return mix(mix(roof, own * tint, seen), CITY_YARD, mix(yard_share, yard, garden_seen));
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

@if(SETTLEMENT_CROWD)
fn inst_world_from_local(origin_yaw: vec4<f32>, scale: vec3<f32>) -> mat4x4<f32> {
    let c = cos(origin_yaw.w);
    let s = sin(origin_yaw.w);
    return mat4x4<f32>(
        vec4<f32>(c * scale.x, 0.0, -s * scale.x, 0.0),
        vec4<f32>(0.0, scale.y, 0.0, 0.0),
        vec4<f32>(s * scale.z, 0.0, c * scale.z, 0.0),
        vec4<f32>(origin_yaw.xyz, 1.0),
    );
}

@if(SETTLEMENT_CROWD)
fn inst_normal_to_world(n: vec3<f32>, yaw: f32, scale: vec3<f32>) -> vec3<f32> {
    let inv = n / max(scale, vec3<f32>(1e-6));
    let c = cos(yaw);
    let s = sin(yaw);
    return normalize(vec3<f32>(c * inv.x + s * inv.z, inv.y, -s * inv.x + c * inv.z));
}

@vertex
fn vertex(in: Vertex) -> SettlementVertexOutput {
    @if(!SETTLEMENT_CROWD)
    let world_from_local = get_world_from_local(in.instance_index);
    @if(SETTLEMENT_CROWD)
    let world_from_local = inst_world_from_local(in.origin_yaw, in.inst_scale);
    @if(!SETTLEMENT_CROWD)
    let base_tag = get_tag(in.instance_index);
    @if(SETTLEMENT_CROWD)
    let base_tag = in.inst_tag;
    let painted_as = u32(round(in.color.b * 255.0));
    let packed = in.color.g > 0.5 && (painted_as == PACKED_ROOF || painted_as == PACKED_WALL);
    var place = in.position;
    if packed {
        // Each plot of a packed block at its own height.
        let plot = pcg((base_tag & 0xFFFFFFu) ^ (u32(in.uv.x + 0.5) * 73856093u));
        place.y *= mix(PACKED_LEAST, 1.0, unit(plot));
    }
    var world = (world_from_local * vec4<f32>(place, 1.0)).xyz;
    let camera = view.world_position;
    let d = world.xz - camera.xz;
    // SurveyWalls are already in metres and follow the chunk's curvature.
    let survey = in.color.g < 0.0;
    if !survey {
        world.y -= dot(d, d) / (2.0 * look.params.z);
    }
    @if(!SETTLEMENT_CROWD)
    let scale = vec3<f32>(
        length(world_from_local[0].xyz),
        length(world_from_local[1].xyz),
        length(world_from_local[2].xyz),
    );
    @if(SETTLEMENT_CROWD)
    let scale = in.inst_scale;
    let axis_a = face_axis_a(in.normal);
    let axis_b = face_axis_b(in.normal);
    // `face_uv_scale`: the instance's scale along the face's axes.
    let metres = in.uv * vec2<f32>(dot(axis_a, scale), dot(axis_b, scale));
    // A single survey chunk can hold walls from many buildings.
    var tag = base_tag;
    if survey {
        tag = (u32(in.color.b) << 24u) | u32(in.color.r);
    }
    let seed = tag & 0xFFFFFFu;
    var out: SettlementVertexOutput;
    // The block tier thins out before its cap: a box ranks as the cap ranks it (its distance,
    // scaled down for a tall one, `block_rank`), and is kept while its seed's draw is under
    // the fade; a dropped box collapses to one point outside the clip volume.
    let cap = select(look.cap.x, look.cap.w, (tag & 0x40000000u) != 0u);
    if in.color.g > 0.5 && cap > 0.0 {
        let code = u32(round(in.color.b * 255.0));
        let mean = select(1.0, STRETCH_MEAN, code == STREET_BLOCK || code == STREET_YARD);
        let height = scale.y * select(mean, PACKED_MEAN, packed);
        let rank = distance(world_from_local[3].xyz, camera)
            * look.cap.z / max(height, look.cap.z);
        let fade = 1.0 - smoothstep(cap * (1.0 - look.cap.y), cap, rank);
        if unit(seed ^ 0x3c6ef372u) >= fade {
            out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
            return out;
        }
    }
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    @if(!SETTLEMENT_CROWD)
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    @if(SETTLEMENT_CROWD)
    out.world_normal = inst_normal_to_world(in.normal, in.origin_yaw.w, scale);
    @if(!SETTLEMENT_BLOCK) {
        let offset = vec2<f32>(unit(seed), unit(seed ^ 0x5bd1e995u));
        out.uv = metres / look.params.x + offset;
    }
    @if(!SETTLEMENT_BLOCK && !SETTLEMENT_SIMPLE) {
        out.world_tangent = normalize((world_from_local * vec4<f32>(axis_a, 0.0)).xyz);
        out.world_bitangent = normalize((world_from_local * vec4<f32>(axis_b, 0.0)).xyz);
    }
    @if(!SETTLEMENT_CROWD)
    out.instance_index = in.instance_index;
    @if(SETTLEMENT_CROWD)
    out.instance_index = 0u;
    out.tag = tag;
    out.part = vec2<f32>(round(in.color.r * 255.0), in.color.g);
    out.face_m = metres;
    let code = round(in.color.b * 255.0);
    out.openings = vec3<f32>(
        code,
        in.color.a * dot(axis_a, scale),
        select(scale.y, 0.5 * dot(axis_b, scale), u32(code) == OPENINGS_CITY_BLOCK),
    );
    if packed {
        out.part.y = 1.0 + round(in.uv.x);
        out.face_m = vec2<f32>(in.uv.y * dot(axis_a, scale), place.y * scale.y);
        out.openings.z = place.y * scale.y;
        if painted_as == PACKED_ROOF {
            out.face_m = in.position.xz * scale.xz;
            out.openings = vec3<f32>(code, 0.5 * scale.xz);
        }
    }
    if u32(code) == RECESSED || u32(code) == PROJECTING {
        // All panels share the full façade's UV origin and bay spacing.
        out.openings.y = scale.x * 0.5;
    }
    if survey {
        out.part = vec2<f32>(0.0);
        out.openings = vec3<f32>(6.0, in.color.a, -in.color.g);
        if look.means[u32(in.color.b) * 2u].w < 0.5 {
            // A mapped block among town houses: a kit without modern facades hangs their
            // sashes, up to the wall's own top. Only its churches are of the church's stone.
            let church = u32(in.color.b) == CHURCH_STONE;
            out.openings.x = f32(select(SASH_FRONT, CHURCH_WINDOW, church));
            out.part.y = HEAD_CODE;
        }
        @if(!SETTLEMENT_BLOCK && !SETTLEMENT_SIMPLE)
        out.world_tangent = cross(in.normal, face_axis_b(in.normal));
    }
    if u32(code) == STREET_BLOCK || u32(code) == STREET_YARD {
        let yard = u32(code) == STREET_YARD;
        let v = street_block_vertex(in.position, in.normal, in.uv, in.color.a, yard, scale, seed);
        let turn = mat3x3<f32>(
            world_from_local[0].xyz / scale.x,
            world_from_local[1].xyz / scale.y,
            world_from_local[2].xyz / scale.z,
        );
        var at = world_from_local[3].xyz + turn * v.at;
        let far = at.xz - camera.xz;
        at.y -= dot(far, far) / (2.0 * look.params.z);
        out.position = position_world_to_clip(at);
        out.world_position = vec4<f32>(at, 1.0);
        out.world_normal = turn * v.normal;
        out.face_m = v.face_m;
        out.openings = vec3<f32>(code, v.detail);
    }
    @if(VISIBILITY_RANGE_DITHER && SETTLEMENT_CROWD)
    out.visibility_range_dither = in.inst_dither;
    @if(VISIBILITY_RANGE_DITHER && !SETTLEMENT_CROWD)
    out.visibility_range_dither = get_visibility_range_dither_level(
        in.instance_index,
        world_from_local[3],
    );
    return out;
}

// Compact WebGL2 fragment path: keeps kit wall/roof textures (full tier), mean colours (block
// tier), per-building tonal variation, simple modern glazing and night glow, PBR lighting, shade
// floor, and distance fog while stripping the multi-branch procedural facade, ivy loops, TBN, and
// dynamically indexed constant arrays that spill registers on mobile TBDR GPUs.
@if(SETTLEMENT_SIMPLE)
@fragment
fn fragment(in: SettlementVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    let tag = in.tag;
    let material = min((tag >> 24u) & 63u, 4u);
    let seed = tag & 0xFFFFFFu;
    let face = normalize(in.world_normal);
    @if(SETTLEMENT_BLOCK)
    let block = true;
    @if(!SETTLEMENT_BLOCK)
    let block = in.part.y > 0.5;
    let code = u32(in.openings.x);
    let town = code >= SASH_FRONT && code <= PACKED_WALL;
    let roof = u32(in.part.x) != 0u && (town || !(block && abs(face.y) < 0.5));
    let entry = material * 2u + u32(roof);
    let jitter = finish_tint(seed, roof);
    let mean_colour = look.means[entry].rgb;
    @if(!SETTLEMENT_BLOCK)
    let surface = look.surfaces[entry];
    @if(!SETTLEMENT_BLOCK)
    let texel = textureSample(colour_array, colour_sampler, in.uv, i32(surface.x)).rgb;
    @if(!SETTLEMENT_BLOCK)
    let base = select(texel * surface.yzw, mean_colour, block);
    @if(SETTLEMENT_BLOCK)
    let base = mean_colour;

    let facade = u32(look.means[material * 2u].w + 0.5);
    var albedo = base * jitter;
    var roughness = 0.92;
    var lamps = vec3<f32>(0.0);

    if !roof && facade > 0u && code != FOUNDATION && abs(face.y) < 0.5 {
        let grid = fract(in.face_m / vec2<f32>(3.2, 3.1));
        let win = step(0.18, grid.x) * step(grid.x, 0.82)
            * step(0.24, grid.y) * step(grid.y, 0.82);
        let dist = length(in.world_position.xyz - view.world_position.xyz);
        let detail = 1.0 - smoothstep(180.0, 650.0, dist);
        let glazing = mix(0.32, win * 0.72, detail);
        albedo = mix(albedo, GLASS * 1.15, glazing);
        roughness = mix(roughness, GLASS_ROUGHNESS, glazing);
        let night = night_here();
        if night > 0.0 {
            let dusk = smoothstep(0.15, 0.7, night) * exp2(NIGHT_STOPS * night);
            let lit = mix(0.35, 1.0, unit(seed ^ 0x3c6ef372u));
            lamps = LAMP_WARM * (0.28 * glazing * lit * dusk);
        }
    } else if roof && facade > 0u && face.y > 0.97 {
        albedo = mix(albedo, FLAT_ROOFS_MEAN * jitter, 0.65);
    }

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = face;
    @if(VERTEX_UVS_A && !SETTLEMENT_BLOCK)
    mesh.uv = in.uv;
    @if(VERTEX_UVS_A && SETTLEMENT_BLOCK)
    mesh.uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_B && !SETTLEMENT_BLOCK)
    mesh.uv_b = in.uv;
    @if(VERTEX_UVS_B && SETTLEMENT_BLOCK)
    mesh.uv_b = vec2<f32>(0.0);
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = in.visibility_range_dither;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    @if(DISTANCE_FOG)
    if use_fog_only(in.world_position.xyz) {
        var fog_input = pbr_input_new();
        fog_input.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        fog_input.world_position = in.world_position;
        fog_input.frag_coord = in.position;
        var out: FragmentOutput;
        out.color = main_pass_post_lighting_processing(
            fog_input, vec4<f32>(fog.base_color.rgb, 1.0),
        );
        return out;
    }
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0);
    pbr_input.material.perceptual_roughness = roughness;
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, albedo * look.params.y * daylight_share()) + lamps, 1.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}

@if(!SETTLEMENT_SIMPLE)
@fragment
fn fragment(in: SettlementVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    // Derivatives in uniform control flow only (Tint rejects fwidth under branches).
    let face_w = fwidth(in.face_m);
    let pixel = length(face_w);
    let tag = in.tag;
    let material = min((tag >> 24u) & 63u, 4u);
    let seed = tag & 0xFFFFFFu;
    let face = normalize(in.world_normal);
    @if(SETTLEMENT_BLOCK)
    let block = true;
    @if(!SETTLEMENT_BLOCK)
    let block = in.part.y > 0.5;
    let code = u32(in.openings.x);
    // The generic block box marks every face as roof, including its walls.
    let town = code >= SASH_FRONT && code <= PACKED_WALL;
    let roof = u32(in.part.x) != 0u && (town || !(block && abs(face.y) < 0.5));
    let entry = material * 2u + u32(roof);
    let surface = look.surfaces[entry];
    let jitter = finish_tint(seed, roof);
    let layer = i32(surface.x);
    @if(!SETTLEMENT_BLOCK)
    let texel = textureSample(colour_array, colour_sampler, in.uv, layer).rgb;
    @if(!SETTLEMENT_BLOCK)
    let nr = textureSample(normal_array, normal_sampler, in.uv, layer);
    @if(!SETTLEMENT_BLOCK)
    let tangent_normal = nr.xyz * 2.0 - 1.0;
    // Texture rows run down the face while its second axis runs up: flip the bitangent's.
    @if(!SETTLEMENT_BLOCK)
    let bent = normalize(
        in.world_tangent * tangent_normal.x
            - in.world_bitangent * tangent_normal.y
            + face * tangent_normal.z,
    );
    let wall = !roof && !block;
    let facade = u32(look.means[material * 2u].w + 0.5);
    let urban = facade == FACADE_WINDOWS || facade == FACADE_GLAZED;
    let house = (urban || facade == FACADE_HOUSE) && u32(in.part.x) == 0u && (code == 1u || code == 2u || code == AERIAL_WALL);
    let balcony = select(0u, code, code == RECESSED || code == PROJECTING);
    // A school's classroom windows are its own, whatever its kit's houses have.
    let classes = code == CLASSROOMS && u32(in.part.x) == 0u && abs(face.y) < 0.5;
    let modern = classes || balcony != 0u || house || (urban && !town
        && (block || code == 5u || code == 6u) && code != FOUNDATION && abs(face.y) < 0.5);
    var o = vec2<f32>(0.0);
    @if(!SETTLEMENT_BLOCK) {
        if wall && !modern {
            o = opening(code, in.face_m, in.openings.y, in.openings.z, seed);
        }
    }
    let painted = max(o.x, o.y) > 0.5;
    let opening_colour = select(RECESS, TIMBER * jitter, o.y > 0.5);
    var weather = vec3<f32>(1.0);
    @if(!SETTLEMENT_BLOCK) {
        if wall {
            weather = weathering(in.face_m, seed);
        }
    }
    let hue = select(
        vec3<f32>(1.0),
        wall_hue(seed, facade, u32(layer)),
        facade > 0u && !roof,
    );
    let mean_colour = look.means[entry].rgb;
    @if(!SETTLEMENT_BLOCK)
    let near_base = texel * surface.yzw * weather;
    @if(!SETTLEMENT_BLOCK)
    var base = select(near_base, mean_colour, block);
    @if(SETTLEMENT_BLOCK)
    var base = mean_colour;
    let flat_mix = select(0.0, flat_share(facade, u32(layer)), roof && face.y > 0.97);
    if flat_mix > 0.0 && code != CLASSROOMS && (code >= STREET_BLOCK || code == OPENINGS_CITY_BLOCK) {
        // A whole block's roofs: their mean, for the houses' own to vary.
        base = mix(mean_colour, FLAT_ROOFS_MEAN, flat_mix);
    } else if flat_mix > 0.0 {
        // The covering's colour, with the kit's own grain close by.
        @if(!SETTLEMENT_BLOCK)
        let grain = select(near_base / max(mean_colour, vec3<f32>(0.01)), vec3<f32>(1.0), block);
        @if(SETTLEMENT_BLOCK)
        let grain = vec3<f32>(1.0);
        base = flat_roof(seed, mean_colour, flat_mix) * clamp(grain, vec3<f32>(0.5), vec3<f32>(1.6));
    }
    var albedo = select(base * jitter * hue, opening_colour, painted);
    var glazing = 0.0;
    var lamps = vec3<f32>(0.0);
    if code == OPENINGS_CHAPEL && o.x > 0.5 {
        let stained = stained_panes(in.face_m, pixel, seed);
        albedo = opening_colour + stained * STAINED_DULL;
        lamps = church_light(stained, night_here());
    }
    if modern {
        let tower = !house && !classes && facade == FACADE_GLAZED && in.openings.z >= FACADE_TOWER_M;
        let finish = facade_colour(in.face_m, in.openings.y, in.openings.z,
            max(face_w, vec2<f32>(1e-3)), seed, tower, house, code == 1u, albedo, balcony, block,
            classes);
        albedo = finish.colour;
        glazing = finish.glazing;
        lamps = finish.light;
    }
    if code == BROWNSTONE_FRONT || code == BROWNSTONE_REAR || code == SANDSTONE {
        let stone = mix(vec3<f32>(0.19, 0.072, 0.039), vec3<f32>(0.43, 0.235, 0.145),
                        unit(seed ^ 0xb51c4ae3u)) * jitter * weather;
        if code == SANDSTONE {
            albedo = stone * 1.14;
        } else {
            let finish = brownstone(in.face_m, in.openings.y, in.openings.z, face_w,
                seed, code == BROWNSTONE_FRONT, false, select(albedo, stone, code == BROWNSTONE_FRONT));
            albedo = finish.rgb;
            glazing = finish.a;
        }
    }
    if code == MARBLE_FRONT {
        // Pressed brick, no two owners' quite alike.
        let brick = mix(vec3<f32>(0.215, 0.056, 0.036), vec3<f32>(0.36, 0.125, 0.078),
                        unit(seed ^ 0xb51c4ae3u)) * jitter * weather;
        let finish = brownstone(in.face_m, in.openings.y, in.openings.z, face_w, seed, true,
            true, brick);
        albedo = finish.rgb;
        glazing = finish.a;
    }
    if code == MARBLE_STEP {
        albedo = STEP_MARBLE * jitter;
    }
    if town && code < STREET_BLOCK && !roof {
        let head = fract(in.part.y) / HEAD_CODE * in.openings.z;
        let width = max(face_w, vec2<f32>(1e-3));
        let own = albedo * soot(seed);
        var finish = vec4<f32>(own, 0.0);
        if code == TIMBER_WALL {
            finish = timber_wall(in.face_m, in.openings.y, head, width, seed, albedo);
        } else if code == CHURCH_WINDOW {
            let church = church_wall(in.face_m, in.openings.y, head, width, seed, albedo);
            finish = vec4<f32>(church.colour, church.glazing);
            lamps = church.light;
        } else if code == DORMER {
            finish = vec4<f32>(mix(SASH_PAINT, GLASS, 0.6), 0.4);
        } else {
            finish = town_wall(in.face_m, in.openings.y, head, width, seed, code == SASH_FRONT, own);
        }
        albedo = finish.rgb;
        glazing = finish.a;
    }
    if code == STREET_BLOCK {
        // House by house along the row: each its own brick and its own roof, the windows of a
        // wall, and the chimney stacks' line on the party walls of a roof.
        let front = max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0);
        let side = u32(in.openings.z) & 7u;
        let lot = i32(floor(in.face_m.x / front));
        let own = pcg(seed ^ (side * 2654435761u) ^ (bitcast<u32>(lot) * 73856093u));
        let w = max(face_w, vec2<f32>(1e-3));
        let seen = 1.0 - smoothstep(0.35 * front, 1.2 * front, w.x);
        var tint = finish_tint(own, roof);
        if !roof {
            tint *= soot(own);
            if facade > 0u {
                tint *= wall_hue(own, facade, u32(layer));
            }
        }
        albedo = mix(base, flat_roof(own, base, flat_mix) * tint, seen);
        if roof && (seed & GLAZED_ROW) != 0u {
            let stacks = filtered_band(in.face_m.x + 0.45, w.x, front, 0.0, 0.9);
            albedo *= 1.0 - 0.45 * stacks;
        } else if !roof && (seed & GLAZED_ROW) == 0u {
            albedo = small_windows(albedo, in.face_m, front, w);
        } else if !roof && in.openings.z < 7.5 {
            let at = vec2<f32>(in.face_m.x - (f32(lot) + 0.5) * front, in.face_m.y);
            albedo = town_wall(at, 0.5 * front, in.openings.y, w, own, true, albedo).rgb;
        }
    }
    if code == PACKED_WALL {
        let plot = pcg(seed ^ (u32(in.part.y - 0.5) * 73856093u));
        let w = max(face_w, vec2<f32>(1e-3));
        albedo = base * finish_tint(plot, false);
        if facade > 0u {
            let finish = facade_colour(in.face_m, in.openings.y, in.openings.z, w, plot, false,
                false, false, albedo * wall_hue(plot, facade, u32(layer)), 0u, true, false);
            albedo = finish.colour;
            lamps = finish.light;
        } else {
            albedo = small_windows(albedo, in.face_m, max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0), w);
        }
    }
    if code == AERIAL_WALL && !modern {
        let width = 2.0 * in.openings.y;
        let bays = max(1.0, round(width / 2.8));
        let p = vec2<f32>(in.face_m.x + in.openings.y, in.face_m.y);
        albedo = small_windows(albedo, p, 3.0 * width / bays, max(face_w, vec2<f32>(1e-3)));
    }
    if code == STREET_YARD {
        let front = max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0);
        albedo = street_yard(in.face_m, in.openings.yz, front, seed, face_w);
    }
    // An older kit's foundation is of its own walls.
    let concrete = code == FOUNDATION && facade > 0u;
    if concrete {
        albedo = FOUNDATION_CONCRETE * jitter * weather;
    }
    if code == IRON {
        albedo = RAIL_METAL * 0.52;
    }
    if code == CORNICE {
        let brackets = filtered_band(in.face_m.x, max(face_w.x, 0.001), 0.45, 0.0, 0.14);
        let lip = step(0.954, in.face_m.y / in.openings.z);
        albedo = vec3<f32>(0.067, 0.044, 0.033) * (1.0 + brackets + lip);
    }
    if code == BALCONY_SLAB {
        albedo = CONCRETE * jitter;
    }
    if code == BALCONY_RAIL {
        // A metal cap and uprights on a smoked glass guard.
        let pitch = in.openings.z / round(in.openings.z / 3.1);
        let post = filtered_band(in.face_m.x + 0.025, max(face_w.x, 0.001), 0.95, 0.0, 0.05);
        let rim = smoothstep(0.31, 0.33, fract(in.face_m.y / pitch));
        let metal = max(post, rim);
        albedo = mix(GUARD_GLASS, RAIL_METAL, metal);
        glazing = 1.0 - metal;
    }
    // A row block can span twenty houses. Break up its blank wall by frontage
    // and retain the average shade of recessed windows beyond individual bays.
    if block && code == 2u && !modern && (seed & 0x10000u) == 0u {
        let front = max(f32((seed >> 8u) & 0xffu) * 0.25, 4.0);
        let lot = bitcast<u32>(i32(floor(in.face_m.x / front)));
        let seen = 1.0 - smoothstep(0.3 * front, front, face_w.x);
        let tone = mix(0.72, 1.08, unit(seed ^ (lot * 73856093u)));
        let bays = filtered_band(in.face_m.x, max(face_w.x, 0.001), front / 3.0, 0.24 * front / 3.0, 0.76 * front / 3.0);
        let floors = filtered_band(in.face_m.y, max(face_w.y, 0.001), 3.2, 0.9, 2.6);
        albedo = mix(albedo * mix(0.9, tone, seen), RECESS, bays * floors);
    }
    // A city street block's top: its houses' roofs and yards.
    if block && (code == OPENINGS_CITY_BLOCK || code == PACKED_ROOF) && face.y > 0.5 {
        // A whole block shares only a hint of colour underneath its individual roofs.
        let mean = mix(base, albedo, 0.25);
        albedo = city_roofs(in.face_m, in.openings.yz, seed, mean, pixel, flat_mix);
    }
    // Surface layers: baked brick, whitewash and stone. Keep ivy off glass, modern curtain walls,
    // and apartment blocks.
    @if(!SETTLEMENT_BLOCK) {
        let masonry = layer == 0 || layer == 2 || layer == 6;
        if wall
            && !modern
            && code != 5u
            && code < RECESSED
            && code != 6u
            && glazing <= 0.0
            && !painted
            && masonry
            && (tag >> 31u) != 0u
            && abs(face.y) < 0.08
        {
            let side = select(1u, 2u, face.x > 0.0) + select(0u, 2u, face.z > 0.0);
            albedo = ivy(in.face_m, in.openings.y, in.openings.z, seed ^ (side * 7919u), pixel, albedo);
        }
    }
    // The brick normal map belongs to the rear and party walls. The
    // dressed stone, wooden cornice and ironwork each have a smooth finish.
    let smooth_finish = code == BROWNSTONE_FRONT || code == SANDSTONE || code == CORNICE || code == IRON
            || code == MARBLE_FRONT || code == MARBLE_STEP || concrete;
    @if(!SETTLEMENT_BLOCK)
    let normal = select(bent, face, block || smooth_finish || painted || glazing > 0.25);
    @if(SETTLEMENT_BLOCK)
    let normal = face;
    @if(!SETTLEMENT_BLOCK)
    let roughness = mix(
        select(nr.w, 0.95, block || smooth_finish || painted),
        GLASS_ROUGHNESS,
        glazing,
    );
    @if(SETTLEMENT_BLOCK)
    let roughness = mix(0.95, GLASS_ROUGHNESS, glazing);

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = normal;
    @if(VERTEX_UVS_A && !SETTLEMENT_BLOCK)
    mesh.uv = in.uv;
    @if(VERTEX_UVS_A && SETTLEMENT_BLOCK)
    mesh.uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_B && !SETTLEMENT_BLOCK)
    mesh.uv_b = in.uv;
    @if(VERTEX_UVS_B && SETTLEMENT_BLOCK)
    mesh.uv_b = vec2<f32>(0.0);
    @if(VERTEX_TANGENTS && !SETTLEMENT_BLOCK)
    mesh.world_tangent = vec4<f32>(in.world_tangent, 1.0);
    @if(VERTEX_TANGENTS && SETTLEMENT_BLOCK)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = in.visibility_range_dither;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    // Placed after pbr_input_from_standard_material so textureSampleBias stays in uniform
    // control flow (Tint), while still skipping PBR lighting and shadows behind full fog.
    @if(DISTANCE_FOG)
    if use_fog_only(in.world_position.xyz) {
        var fog_input = pbr_input_new();
        fog_input.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
        fog_input.world_position = in.world_position;
        fog_input.frag_coord = in.position;
        var out: FragmentOutput;
        out.color = main_pass_post_lighting_processing(
            fog_input, vec4<f32>(fog.base_color.rgb, 1.0),
        );
        return out;
    }
    let finished = grown(albedo, in.world_position.xyz, pbr_input.N);
    pbr_input.material.base_color = vec4<f32>(finished, 1.0);
    pbr_input.material.perceptual_roughness = roughness;
    var color = apply_pbr_lighting(pbr_input);
    color = vec4<f32>(max(color.rgb, finished * look.params.y * daylight_share()) + lamps, 1.0);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
