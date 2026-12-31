// The region's water (M2 design §6.5; rivers and lakes design §4.4): the sea, the lakes and the
// rivers, drawn from the fields' water textures, curved like the terrain, lit through Bevy's
// StandardMaterial PBR path (sun, terrain shadows, fog, tonemapping).
//
// The mesh is the terrain's own: the water draws every terrain patch (its MeshTag) with the
// terrain's grid mesh, and the vertex stage places each vertex as the terrain's (`cdlod_morph`),
// so the vertices are anchored to the world and morph with the terrain's. (A polar mesh centred
// on the camera slid its vertices over the water fields as the fly moved, so the surface between
// them, and a river read at each fragment's point on it, moved too: the owner's bouncing rivers,
// 2026-12-01.) It puts the vertex at the drawn surface (the water level, or the ground where that
// is higher, `blended_surface_m`), less the curvature drop d² / 2R (as cdlod_vertex does), then
// pulls it toward the camera along its view ray: depth changes, the pixel does not, so the water
// wins depth ties with the terrain at its shore. Positions are drawn in render space (M4 Task 1); the water,
// the waves and the noise are read at region-local positions (`to_local`), so they stay put when
// the render origin moves. The fragment stage reads the water at its surface point
// (blended_water, the WESL copy of timefly_core::terrain::blended_water) and discards it where
// the water's thickness over the ground is not positive, or outside a river's true width (its
// ribbon below 0), so the shoreline is the fields' own zero contour at rest.
//
// Rivers (ribbon below RIBBON_NONE_M): their ripples and white water scroll downstream along
// the flow, two phases half a period apart (`flow_phase_weights`), so the water moves and never
// pulses; rapids (`rapid_from_speed`) scroll faster, ripple harder and break white. Their tint
// is silty brown when slow, clear when fast (`river_tint`). A longer flow cycle carries surface
// highlights downstream as streaks at three scales for low and high views. Lakes and the sea (ribbon at
// least RIBBON_NONE_M) keep the swell, the swash and the shore's foam below.
//
// A river's tidal mouth, drawn as standing sea (the Indus below Thatta, the Amazon's arms),
// carries a tide along its channel (`WaterSample.tide`): there the water flows downstream as a
// river's does, at TIDE_FLOW_MPS, with no swell, swash or shore foam, so its banks don't lap
// like a beach (Tony's Indus bug shot, 2026-12-15); its silt plume tints it as before. Tidal
// creeks (sea channels under about 1 km across, at every era) carry a tide toward wider water
// too: too narrow for the wind to raise waves, their water runs with the tide.
//
// White water in rapids (Task 11c), only where `rapid` > 0:
// - Standing waves: a normal-only pattern that holds still while the foam runs through it, its
//   crests across the flow at the hydraulic wavelength 2π v² / g (`standing_waves`), its slope
//   growing with the rapid. Fix round 4: their phase is warped (`crest_warp`) and their strength
//   broken into patches (`crest_patch`) by still noise, so the crests are short and irregular,
//   not a ladder across the river.
// - Foam on the standing waves' crests where the patches are strong (`white_water_foam`), broken
//   by noise stretched STREAK_STRETCH : 1 along the flow (`streaks`) and carried by the flow
//   map, its coarse clumps breaking and re-forming with time; none in the troughs, which read as
//   dark, fast, streaked water; faded to its mean where unresolved. Most of a rapid's white is
//   the rocks' own: their collars (scatter.wesl), which this shader cannot see.
//
// Running water up close (stream.wesl; water/stream.rs has the why): a brisk river's surface
// carries a chop downstream (`running_surface`), its crests and banks break white, and it throws
// drops. Two more meshes draw with this material while such a river is near the camera, told
// apart by their mesh tags:
// - The moving grid (SHEET_TAG): a fine grid round the camera that draws the river in place of
//   the patches where `sheet_share` says so, raised and lowered by the chop.
// - The splashes (SPLASH_TAG): a quad a drop, thrown from the cells of a lattice round the
//   camera and placed on its flight by the clock.
//
// Waves (art pass §5.4, waves.wesl):
// - Swell: below 1 km the vertex stage raises and lowers the surface by three directional
//   components around the region's wind. Each fades where the patch's quad leaves too few
//   vertices per wavelength, all fade with the camera's height and, near the shore, with the floor's depth.
//   The fragment stage tilts the normal by the same waves at every height, plus three slow,
//   long normal-only bands, so moving light shows on the sea from high up.
// - Swash: in the shallows the water level rises and falls (`swash_level_m`), so the edge runs
//   a fixed reach up the beach and back, with a foam line riding it. The vertex stage raises the
//   surface by the same level (`swash_level_at`), so the water laid over the beach is drawn at
//   its own height and the ground and plants in front of it keep it out by the depth test.
// - Shallows: water under SHOAL_DEPTH_M deep is left out here and drawn by a second, blended
//   material with this same shader (`draws_shoals`), so the bed shows through it, less the
//   deeper it lies, with a net of sunlight on it.

import package::terrain_cdlod::{
    GORGE_RIBBON_M, SHORE_CELLS, TerrainParams, WaterSample, across_span_m, blended_water_from,
    cdlod_morph, cell_local, falls_fold, falls_water, field_spot, fine_shore, fog_position, gorge_ground, gorge_water,
    grid_index_of, origin_local, river_surface, texel_step, to_local,
};
import package::terrain_table::{terrain_params, terrain_patch};
import package::daylight::{SUN_LEAN, light_nets};
import package::noise::{gradient_noise2, gradient_noise3, gradient_noise3_z0, hash3};
import package::waves::{
    TAU, SWASH_MAX_AMPLITUDE_M, SWASH_PROBE_M, swash_amplitude_m, swash_level_m, swash_reach_factor,
    reflected_sky, sky_share, wave_phase, swell_spacing_weight,
};
import package::stream::{
    CHOP_SCALE_M, HALF_GRAVITY_MPS2, flow_jitter, froth_cover, froth_weights, riffle_at, splash_path, splash_rise,
    splash_spatter, splash_unit, stream_chop, stream_froth, stream_life,
};
import package::surf::{SURF_PROBE_M, SURF_TONGUE_M, SURF_TONGUE_SLOPE, surf_at, surf_bays, surf_near, wash_place};
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::{view, globals, lights};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_bindings::fog;
@if(DISTANCE_FOG)
import bevy_pbr::render::mesh_view_types::FOG_MODE_EXPONENTIAL_SQUARED;
@if(DISTANCE_FOG)
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};

@if(DISTANCE_FOG)
fn use_fog_only(fog_world: vec3<f32>) -> bool {
    let scaled_ray = (fog_world - view.world_position.xyz) * fog.be.x;
    return fog.mode == FOG_MODE_EXPONENTIAL_SQUARED && fog.base_color.a >= 1.0
        && dot(scaled_ray, scaled_ray) >= 8.0;
}

struct WaterLook {
    // rgb: shallow colour; w: depth scale (m).
    shallow: vec4<f32>,
    // rgb: deep colour; w: foam depth (m).
    deep: vec4<f32>,
    // rgb: sky zenith; w: Schlick f0.
    sky_zenith: vec4<f32>,
    // rgb: sky horizon; w: depth pull (fraction of the view distance).
    sky_horizon: vec4<f32>,
    // x: constant depth pull (m); y, z: camera heights (m) where the shallow tint starts and
    // finishes calming.
    pull: vec4<f32>,
    // rgb: the shallow colour seen from altitude; w: 1 where this draws the see-through shallows,
    // 0 where it draws the rest of the water (`shoal_opacity`).
    shallow_far: vec4<f32>,
    // x: swell amplitude per component (m); y, z: camera heights (m) where the displacement
    // starts and finishes fading out; w: vertices per wavelength for full displacement.
    swell: vec4<f32>,
    // x: swash period (s); y: the swash phase's noise scale (m); z: the depth (m) below which
    // the swash moves the water level. The reach and the cap are waves.wesl constants.
    swash: vec4<f32>,
    // xy: the region-local wind direction (the way it blows); z, w: half the sides (m) of the
    // moving grid and of the splashes' lattice (stream.rs), 0 while no lively river is near, and
    // under 0 while a low frame rate cuts the running water's close-up detail.
    wind: vec4<f32>,
    // x: each band's largest slope; y: the bands' patch noise scale (m); z, w: floor depths (m)
    // over which every wave comes in from the shore.
    bands: vec4<f32>,
    // The rivers' flow map: x: period (s); y: ripple scale (m); z: white water's foam
    // strength; w: the rapids' extra scroll.
    flow: vec4<f32>,
    // rgb: a fast river's clear colour; w: the speed (m/s) at or below which it is fully silty.
    river_clear: vec4<f32>,
    // rgb: a slow river's silty colour; w: the speed (m/s) from which it is clear.
    river_silty: vec4<f32>,
    // Three displaced swell components, then three normal-only bands: (dir.x, dir.z,
    // wavelength m, period s), as `wave_phase` takes them.
    waves: array<vec4<f32>, 6>,
    basins: array<vec4<f32>, 8>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var inner_water: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var apron_water: texture_2d<u32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<uniform> look: WaterLook;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct WaterVertexOutput {
    @builtin(position) position: vec4<f32>,
    // The true surface point (before the depth pull).
    @location(0) world_position: vec4<f32>,
    @location(1) @interpolate(flat) instance_index: u32,
    // xy: a drop's own coordinates, -1 to 1 across it; z: what is drawn (DRAWS_*, and a
    // spatter's seed over DRAWS_SPATTER).
    @location(2) splash: vec3<f32>,
}

// `SHEET_TAG` and `SPLASH_TAG` in stream.rs: the mesh tags of the moving grid and the splashes.
// A patch's tag is its slot.
const SHEET_TAG: u32 = 0x80000000u;
const SPLASH_TAG: u32 = 0x40000000u;
// What a fragment belongs to (`WaterVertexOutput.splash.z`).
const DRAWS_PATCH: f32 = 0.0;
const DRAWS_SHEET: f32 = 1.0;
const DRAWS_DROP: f32 = 2.0;
const DRAWS_SPATTER: f32 = 3.0;
// `SHEET_QUAD_M`, `SPLASH_CELL_M` and `SHEET_FADE_AGL_M` in stream.rs.
const SHEET_QUAD_M: f32 = 0.5;
const SPLASH_CELL_M: f32 = 1.5;
const SHEET_FADE_AGL_M: vec2<f32> = vec2<f32>(30.0, 55.0);
// The patches stop drawing the river where the moving grid's share passes this; the grid lies
// flat until then, so the two meet at one level.
const SHEET_TAKES: f32 = 0.3;
// The standing waves of a stream are at least this long (m): shorter ones the grid can't carry.
const STANDING_WAVE_MIN_M: f32 = 2.0;
// The tallest the moving grid raises a standing wave (m). A full rapid's would stand a metre up
// and bury its rocks' foam collars, which lie flat at the water's level.
const STANDING_LIFT_MAX_M: f32 = 0.22;
// A splash happens in a cell once a period (s, by its hash), if it happens at all.
const SPLASH_PERIOD_S: vec2<f32> = vec2<f32>(0.9, 1.5);
// ...where the chop stands at least this high (m) as it leaves: on a crest, as it breaks.
const SPLASH_CREST_M: f32 = 0.04;
// A drop's radius (m), at its smallest and what its hash adds; and in pixels, so a near one is
// never a ball and a far one never flickers out (but is no larger than SPLASH_FAR_M).
const SPLASH_DROP_M: vec2<f32> = vec2<f32>(0.004, 0.013);
const SPLASH_PIXELS: vec2<f32> = vec2<f32>(0.7, 4.0);
const SPLASH_FAR_M: f32 = 0.02;
// One in this many of a splash's drops is a spatter instead: a quad full of droplets.
const SPLASH_SPATTER: u32 = 3u;
// The drops leave the water spread over about this far (m).
const SPLASH_SPREAD_M: f32 = 0.2;
// Foam on the banks gathers in still patches about this far (m) along them.
const LAPPING_M: f32 = 2.5;

// `WATER_NEAR_PULL` in water.rs: within WATER_PULL_M / WATER_NEAR_PULL (50 m) of the eye, the
// constant part of the depth pull is this share of the view distance.
const WATER_NEAR_PULL: f32 = 0.02;

// `DRY_SINK_M` in water.rs: dry vertices sit this far (m) under the ground, unpulled.
const DRY_SINK_M: f32 = 4.0;
// `RIBBON_NONE_M` in timefly_core::hydrology::params: the ribbon of water that is not a river.
const RIBBON_NONE_M: f32 = 1000.0;
// `RAPID_SPEED_BASE_MS`, `RAPID_SPEED_GAIN_MS` in timefly_core::hydrology::params.
const RAPID_SPEED_BASE_MPS: f32 = 3.0;
const RAPID_SPEED_GAIN_MPS: f32 = 3.0;
// `RAPID_NORMAL_GAIN` in water.rs: rapids ripple this much harder.
const RAPID_NORMAL_GAIN: f32 = 3.0;
// `WHITE_WATER` in water.rs, linear.
const WHITE_WATER: vec3<f32> = vec3<f32>(0.8276, 0.8689, 0.8481);
// Flow speeds (m/s) over which water turns from standing to river: rivers run at 0.3 m/s or
// more (LOWLAND_SPEED_MS), standing water has none, and where a river meets a lake the flow
// fades to 0 exactly where the ribbon reaches RIBBON_NONE_M, so the look changes without a seam.
const RIVER_SPEED_MPS: vec2<f32> = vec2<f32>(0.02, 0.12);
// A river's ripples' largest slope (before the rapids' gain).
const RIVER_RIPPLE_SLOPE: f32 = 0.06;
// The surface highlights have time to travel before fading into the next pattern. The period
// divides the render clock's hourly wrap. The coarse pattern stays visible from higher up.
const CURRENT_PERIOD_S: f32 = 8.0;
const CURRENT_COARSE_M: f32 = 27.0;
// The finest streaks' width (m), their length over their width, and the farthest (m) they go
// before they fade: several of their lengths, so the eye can follow one.
const CURRENT_DETAIL_M: f32 = 3.0;
const CURRENT_STRETCH: f32 = 3.0;
const CURRENT_DETAIL_TRAVEL_M: f32 = 40.0;
// `GRAVITY_MPS2` in water.rs: the standing waves' wavelength is 2π v² / g.
const GRAVITY_MPS2: f32 = 9.81;
// `STANDING_WAVE_SLOPE` in water.rs: the standing waves' largest slope in a full rapid.
const STANDING_WAVE_SLOPE: f32 = 0.3;
// `STANDING_WAVE_CELL_M` in water.rs: the cells (m) whose own frames hold the standing waves.
const STANDING_WAVE_CELL_M: f32 = 32.0;
// `STREAK_STRETCH` in water.rs: the white water's noise is this many times longer along the
// flow than across it.
const STREAK_STRETCH: f32 = 4.0;
// `STREAK_DIRECTIONS` in water.rs: the streaks' frames, this many evenly around the circle.
const STREAK_DIRECTIONS: f32 = 24.0;
// `FOAM_CREST_BAND`, `FOAM_MEAN`, `CREST_FLICKER_M`, `CREST_FLICKER_RATE`,
// `CREST_FLICKER_PERIOD_S` in water.rs: white water's foam stands on the standing waves' crests, broken by the streaks, with lace off the troughs,
// and fades to its mean where unresolved (`white_water_foam`).
const FOAM_CREST_BAND: vec2<f32> = vec2<f32>(0.05, 0.6);
const CREST_FLICKER_M: f32 = 7.0;
const CREST_FLICKER_RATE: f32 = 0.8;
const CREST_FLICKER_PERIOD_S: f32 = 10.0;
const FOAM_MEAN: f32 = 0.19;
// `CREST_WARP`, `CREST_NOISE_M`, `CREST_PATCH_BAND`, `CREST_WAVE_FLOOR` in water.rs: the
// standing waves' still phase warp (wavelengths) and patches (`crest_warp`, `crest_patch`).
const CREST_WARP: f32 = 0.5;
const CREST_NOISE_M: f32 = 9.0;
const CREST_PATCH_BAND: vec2<f32> = vec2<f32>(0.0, 0.3);
const CREST_WAVE_FLOOR: f32 = 0.4;
// `STREAK_CONTRAST` in water.rs: the streaks' noise is scaled by this before the foam's
// threshold, so up close the foam breaks into streaks and clumps over dark water, while where
// it is unresolved (the noise at its mean, 0) the rapid is as white as before.
const STREAK_CONTRAST: f32 = 1.6;

// The water at xz (`blended_water` over this material's water textures), or a gorge's
// (`gorge_water`, timefly_core::terrain's `gorge_water`): its level over the ground with the
// gorges cut into it, in place of the fields' water, which the texels drew over the land before
// the gorge was cut. Running gorge water is a river's channel, still gorge water standing water.
fn water_at(params: TerrainParams, xz: vec2<f32>) -> WaterSample {
    return water_from(params, vec2<f32>(0.0), xz);
}

// `water_at` at a render-space position, to a millimetre: region-local metres in an f32 step by
// up to 18 mm in the fields, which shows as teeth along the water's edge from close by.
fn water_seen(params: TerrainParams, render_xz: vec2<f32>) -> WaterSample {
    return water_from(params, origin_local(params), render_xz);
}

fn water_from(params: TerrainParams, origin: vec2<f32>, offset: vec2<f32>) -> WaterSample {
    let xz = origin + offset;
    var w = blended_water_from(inner_water, apron_water, params, origin, offset);
    // A harbour's sea stands at 0 m over the fine ground of its shore (`shore_height_m`).
    let spot = field_spot(params.inner, origin, offset);
    let shore = fine_shore(spot.texel, spot.f);
    if shore.x > 0.0 {
        w = WaterSample(0.0, -shore.y, RIBBON_NONE_M, vec2<f32>(0.0), w.tide, RIBBON_NONE_M, 1.0);
    }
    // A great waterfall's own rivers, as deep over the ground folded with its survey as over the
    // survey's (`falls_water` in timefly_core::terrain).
    let falls = falls_water(xz);
    if falls.found {
        let folded = falls_fold(xz, w.level - w.thickness);
        let still = all(falls.flow == vec2<f32>(0.0));
        let ribbon = select(GORGE_RIBBON_M, RIBBON_NONE_M, still);
        w = WaterSample(
            folded + falls.thickness, falls.thickness, ribbon, falls.flow, vec2<f32>(0.0), ribbon,
            select(0.0, 1.0, still),
        );
    }
    let g = gorge_water(xz, 0.0);
    if g.x < 0.5 {
        return w;
    }
    let ground = gorge_ground(xz, w.level - w.thickness);
    let running = g.z != 0.0 || g.w != 0.0;
    let ribbon = select(RIBBON_NONE_M, GORGE_RIBBON_M, running);
    return WaterSample(g.y, g.y - ground, ribbon, g.zw, vec2<f32>(0.0), ribbon, select(1.0, 0.0, running));
}

// `TIDE_FLOW_MPS` in water.rs: a river mouth's tidal channel flows downstream at this speed.
const TIDE_FLOW_MPS: f32 = 0.6;

// `tide_current` in water.rs: how much of a river's flowing look a tide gives: all of it where
// its current's share is at least half, none where the current doesn't reach.
fn tide_current(tide: vec2<f32>) -> f32 {
    return smoothstep(0.0, 0.5, min(length(tide), 1.0));
}

// `tide_plume` in water.rs: the silt plume's weight in a tide (`estuaries::tide_value`).
fn tide_plume(tide: vec2<f32>) -> f32 {
    return clamp(length(tide) - 1.0, 0.0, 1.0);
}

// The ground under the water at xz: the level less the thickness, which is the blended height
// over wet and dry texels alike (a dry texel's level is its height less NO_WATER_DROP_M, and its
// thickness that drop).
fn floor_at(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let w = water_at(params, xz);
    return w.level - w.thickness;
}

// `floor_step_m` in timefly_core's swash.rs: one step of the ground at xz, a fine shore's or one
// texel of the dominant field.
fn floor_step(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let spot = field_spot(params.inner, xz, vec2<f32>(0.0));
    let fine = fine_shore(spot.texel, spot.f).x > 0.0;
    return select(texel_step(params, xz), params.inner.y / SHORE_CELLS, fine);
}

// The floor's elevation gradient under standing water (uphill, rise over run) at xz: the
// gradient of the ground (`floor_at`), by a central difference over one step of the ground
// (`floor_step`), so it varies smoothly across texel edges (`floor_gradient` in timefly_core's swash.rs).
// Not minus the thickness's gradient: the level drops 64 m at the edge of a cell whose taps are
// all dry, which read as a slope of 0.1 over the texel beside it and drew foam and swash in
// texel-wide blocks on flat shores.
fn floor_gradient(params: TerrainParams, xz: vec2<f32>) -> vec2<f32> {
    let e = floor_step(params, xz);
    let dx = floor_at(params, xz + vec2<f32>(e, 0.0)) - floor_at(params, xz - vec2<f32>(e, 0.0));
    let dz = floor_at(params, xz + vec2<f32>(0.0, e)) - floor_at(params, xz - vec2<f32>(0.0, e));
    return vec2<f32>(dx, dz) / (2.0 * e);
}

// `rapid_from_speed` in timefly_core: how much of a rapid a river flowing at this speed is.
fn rapid_from_speed(speed_mps: f32) -> f32 {
    return clamp((speed_mps - RAPID_SPEED_BASE_MPS) / RAPID_SPEED_GAIN_MPS, 0.0, 1.0);
}

// `flow_phase_weights` in water.rs: the two flow phases' triangle weights, half a period apart,
// each 0 where its phase restarts.
fn flow_phase_weights(t_s: f32, jitter: f32) -> vec2<f32> {
    let p = fract(t_s / look.flow.x + jitter);
    let q = fract(p + 0.5);
    return vec2<f32>(1.0 - abs(2.0 * p - 1.0), 1.0 - abs(2.0 * q - 1.0));
}

// How silty a river flowing at `speed_mps` is (`river_silt` in water.rs).
fn river_silt(speed_mps: f32) -> f32 {
    return 1.0 - smoothstep(look.river_clear.w, look.river_silty.w, speed_mps);
}

// The least share of the sky the water reflects (`water_sheen` in water.rs, water-fit Task 6):
// WATER_SHEEN_MIN for water thinner than WATER_SHEEN_DEPTH_M (eased out by then) and for a
// silty river at any depth, so neither reads as bare ground from above.
const WATER_SHEEN_MIN: f32 = 0.12;
const WATER_SHEEN_DEPTH_M: f32 = 1.0;
fn water_sheen(depth_m: f32, silt: f32) -> f32 {
    let shallow = 1.0 - smoothstep(0.0, WATER_SHEEN_DEPTH_M, depth_m);
    return WATER_SHEEN_MIN * max(shallow, silt);
}

// `river_tint` in water.rs: clear to silty by the speed; the clear part darkens with depth.
fn river_tint(depth_m: f32, speed_mps: f32) -> vec3<f32> {
    let silt = river_silt(speed_mps);
    let base = mix(look.river_clear.rgb, look.river_silty.rgb, silt);
    let t = 1.0 - exp(-max(depth_m, 0.0) / look.shallow.w);
    return mix(base, look.deep.rgb, t * (1.0 - silt));
}

// Land vertices this far above the sea (m) still carry the swash's level, so the triangles
// that straddle the shore interpolate it.
const SWASH_LIFT_LAND_M: f32 = 25.0;

// The swash's level (m) above the resting water at xz, `depth` m below the resting level, on a
// floor of uphill `gradient`, `slope` (its length) and the swash `amplitude` there, at time `t`
// (`swash_level_m`): eased in from SWASH_DEPTH_M to half that, so the water's thickness has no
// seam there, only where the shore lies within SWASH_PROBE_M along the slope
// (`swash_reach_factor`), and none on running water (`river_w`: a river, or a tidal mouth's
// current). The vertex stage raises the
// surface by it and the fragment stage reads the water's thickness with it, so the swash is
// drawn where it is and the depth test against the ground (and every plant on it) is true.
fn swash_level_at(
    params: TerrainParams,
    xz: vec2<f32>,
    depth: f32,
    gradient: vec2<f32>,
    slope: f32,
    amplitude: f32,
    river_w: f32,
    t: f32,
) -> f32 {
    if amplitude <= 0.0 || river_w >= 1.0 {
        return 0.0;
    }
    // Toward the shore: downhill from land, uphill from the sea.
    let toward = gradient / max(slope, 1e-9) * select(-1.0, 1.0, depth > 0.0);
    let probe = water_at(params, xz + toward * SWASH_PROBE_M).thickness;
    let phase = 2.0 * TAU * brush_z0(xz, look.swash.y, 101u);
    let ease = 1.0 - smoothstep(0.5 * look.swash.z, look.swash.z, depth);
    return swash_level_m(slope, t, look.swash.x, phase) * ease
        * swash_reach_factor(depth, probe, amplitude) * (1.0 - river_w);
}

// The middle (render space) of a stage of half side `half_m` round the camera: pushed ahead
// along the view, so most of it is in sight.
fn stage_centre(params: TerrainParams, half_m: f32) -> vec2<f32> {
    return params.camera.xz - 0.6 * half_m * view.world_from_view[2].xz;
}

// How much of a river the moving grid draws at a render-space point over water at `level`: 0
// where the patches draw it, 1 where the grid moves in full. It goes to 0 inside the grid's
// edge, high over the water, and on still or lifeless water.
fn sheet_share(params: TerrainParams, render_xz: vec2<f32>, level: f32, river_w: f32, life: f32) -> f32 {
    let half_m = look.wind.z;
    if half_m <= 0.0 {
        return 0.0;
    }
    let d = abs(render_xz - stage_centre(params, half_m));
    let edge = 1.0 - smoothstep(0.5, 0.96, max(d.x, d.y) / half_m);
    let low = 1.0 - smoothstep(SHEET_FADE_AGL_M.x, SHEET_FADE_AGL_M.y, params.camera.y - level);
    return river_w * edge * low * smoothstep(0.0, 0.1, life);
}

// How much of the river look applies to a sample: all of it on a river, none on standing water
// (`RIVER_SPEED_MPS`), and in between across the cell where a river runs into a lake or the sea.
fn river_share(w: WaterSample) -> f32 {
    let running = smoothstep(RIVER_SPEED_MPS.x, RIVER_SPEED_MPS.y, length(w.flow));
    return select(0.0, running * (1.0 - smoothstep(0.0, 1.0, w.standing)), w.ribbon < RIBBON_NONE_M);
}

// The speed (m/s) of a sample's own river, whose flow the standing water beside it has slowed: a
// clear river stays clear to the lake it runs into (the Niagara met Lake Ontario in a brown band).
fn own_speed(w: WaterSample) -> f32 {
    return length(w.flow) / max(1.0 - w.standing, 0.1);
}

// A running river's surface at region-local `xz`, `p` from the render origin: the height (m)
// over its level, the slope, and how high on a crest the point is (-1 to 1). `lively` is how much
// of the chop shows there and `octaves` which of its octaves; `standing` weighs the still waves.
struct Running {
    height: f32,
    slope: vec2<f32>,
    crest: f32,
}

fn running_surface(
    p: vec2<f32>,
    xz: vec2<f32>,
    flow: vec2<f32>,
    lively: f32,
    standing: f32,
    octaves: vec3<f32>,
    jitter: f32,
    t: f32,
) -> Running {
    let chop = lively * stream_chop(p, origin_local(terrain_params()), flow, t, jitter, octaves);
    var height = chop.x;
    var slope = chop.yz;
    var crest = chop.x / max(0.18 * lively, 1e-3);
    let speed = length(flow);
    if standing > 0.0 && speed > 0.0 {
        let dir = flow / speed;
        let lambda = max(TAU * speed * speed / GRAVITY_MPS2, STANDING_WAVE_MIN_M);
        let strength = CREST_WAVE_FLOOR + (1.0 - CREST_WAVE_FLOOR) * crest_patch(xz);
        let wave = standing_waves(xz, dir, lambda, crest_warp(xz));
        let lift = min(STANDING_WAVE_SLOPE * lambda / TAU, STANDING_LIFT_MAX_M);
        height += standing * strength * lift * wave.x;
        slope += standing * strength * STANDING_WAVE_SLOPE * wave.y * dir;
        // By `standing` too: it goes to 0 along a line in the water, which the foam must not show.
        crest += 0.6 * min(standing / max(lively, 1e-3), 1.0) * strength * wave.x;
    }
    return Running(height, slope, clamp(crest, -1.0, 1.0));
}

// How far a river's surface may move at a point: not at the banks, nor through a shallow bed.
fn running_room(w: WaterSample) -> f32 {
    let bank = smoothstep(0.0, clamp(0.5 * w.half_width, 0.3, 1.2), w.ribbon);
    return bank * clamp(w.thickness / 0.6, 0.0, 1.0);
}

// A vertex of nothing: every corner at one place outside the view.
fn no_vertex(instance_index: u32) -> WaterVertexOutput {
    return WaterVertexOutput(
        vec4<f32>(2.0, 2.0, 0.5, 1.0), vec4<f32>(0.0), instance_index, vec3<f32>(0.0, 0.0, DRAWS_DROP),
    );
}

// Water shallower than SHOAL_DEPTH_M is drawn a second time, blended over the bed: `SHOAL_*` and
// `shoal_opacity` in water.rs. The solid water runs on SHOAL_OVERLAP_M (m) into it, unseen: the
// shallows hide all of their bed there.
const SHOAL_DEPTH_M: f32 = 0.5;
const SHOAL_OVERLAP_M: f32 = 0.004;
const SHOAL_CLEAREST: f32 = 0.1;
const SHOAL_SILT: f32 = 0.7;
const SHOAL_SILT_DEPTH_M: f32 = 0.15;
const SHOAL_PULL: f32 = 0.6;
// The net of light on the bed: how much of a pixel its brightest lines cover, over water this deep
// (m) or deeper, and how high the sun stands in the water there.
const SHOAL_NET: f32 = 0.42;
const SHOAL_NET_DEPTH_M: f32 = 0.25;

// True while this material draws the see-through shallows.
fn draws_shoals() -> bool {
    return look.shallow_far.w > 0.5;
}

// How much of the bed `depth_m` of water hides, of which `silt` (0 to 1) is muddy.
fn shoal_opacity(depth_m: f32, silt: f32) -> f32 {
    let clean = mix(SHOAL_CLEAREST, 1.0, smoothstep(0.0, SHOAL_DEPTH_M, depth_m));
    return mix(clean, 1.0, SHOAL_SILT * silt * smoothstep(0.0, SHOAL_SILT_DEPTH_M, depth_m));
}

// `surface` (render space) on the screen, its depth pulled toward the camera as the water's.
fn pulled_clip(surface: vec3<f32>, wet: f32) -> vec4<f32> {
    let ray = surface - view.world_position;
    let distance = length(ray);
    // Near the eye the constant part shrinks with the distance (WATER_NEAR_PULL), so the water
    // never jumps a plant standing a hand's breadth in front of it.
    let constant = min(look.pull.x, WATER_NEAR_PULL * distance);
    // The see-through shallows lie behind the solid water, which so hides them before they shade
    // wherever it is drawn.
    let share = select(1.0, SHOAL_PULL, draws_shoals());
    let pull = min((constant + look.sky_horizon.w * distance) * wet, 0.5 * distance) * share;
    return position_world_to_clip(surface - ray * (pull / max(distance, 1e-3)));
}

// The moving grid's vertex: on whole steps of the region's grid, so it never slides with the
// camera, at the river's level and moved by the chop.
fn sheet_vertex(in: Vertex, params: TerrainParams) -> WaterVertexOutput {
    let half_m = look.wind.z;
    if half_m <= 0.0 {
        return no_vertex(in.instance_index);
    }
    let centre = round(to_local(params, stage_centre(params, half_m)) / SHEET_QUAD_M);
    let quads = round(2.0 * half_m / SHEET_QUAD_M);
    let local = (centre + round(in.position.xz * quads) - 0.5 * quads) * SHEET_QUAD_M;
    let xz = local - origin_local(params);
    let w = water_at(params, local);
    let river_w = river_share(w);
    let life = stream_life(length(w.flow), w.half_width);
    let share = sheet_share(params, xz, w.level, river_w, life);
    var height = 0.0;
    let moves = smoothstep(SHEET_TAKES, 1.0, share) * running_room(w);
    if moves > 0.0 {
        let lively = life * riffle_at(local);
        let standing = max(lively, rapid_from_speed(length(w.flow)));
        height = moves * running_surface(
            xz, local, w.flow, lively, standing, vec3<f32>(1.0, 1.0, 0.0), flow_jitter(local), globals.time,
        ).height;
    }
    let rel = xz - params.camera.xz;
    let level = max(w.level, w.level - w.thickness - DRY_SINK_M);
    let surface = vec3<f32>(xz.x, level + height - dot(rel, rel) / (2.0 * params.lattice.z), xz.y);
    var out: WaterVertexOutput;
    out.position = pulled_clip(surface, 1.0);
    out.world_position = vec4<f32>(surface, 1.0);
    out.instance_index = in.instance_index;
    out.splash = vec3<f32>(0.0, 0.0, DRAWS_SHEET);
    return out;
}

// A corner of a drop: `in.position` is (cell x, drop × 4 + corner, cell z). Each cell of the
// region's lattice throws one splash a period from a new spot, if a crest is breaking there and
// more often the more the water tumbles, and every drop of it flies until it falls back.
fn splash_vertex(in: Vertex, params: TerrainParams) -> WaterVertexOutput {
    let half_m = look.wind.w;
    let nothing = no_vertex(in.instance_index);
    if half_m <= 0.0 {
        return nothing;
    }
    let centre = stage_centre(params, half_m);
    let cells = round(2.0 * half_m / SPLASH_CELL_M);
    let cell = vec2<i32>(floor(to_local(params, centre) / SPLASH_CELL_M) + round(in.position.xz) - 0.5 * cells);
    let vertex_id = u32(round(in.position.y));
    let drop_id = vertex_id / 4u;
    let corner = vec2<f32>(f32(vertex_id & 1u), f32((vertex_id >> 1u) & 1u)) * 2.0 - 1.0;
    let period = mix(SPLASH_PERIOD_S.x, SPLASH_PERIOD_S.y, splash_unit(cell, 431u));
    let clock = globals.time / period + splash_unit(cell, 433u);
    let turn = u32(clock) * 7919u;
    let age = fract(clock) * period;
    let local = (vec2<f32>(cell) + vec2<f32>(splash_unit(cell, 439u + turn), splash_unit(cell, 443u + turn)))
        * SPLASH_CELL_M;
    let w = water_at(params, local);
    let speed = length(w.flow);
    let river_w = river_share(w);
    if river_w <= 0.0 || w.thickness < 0.05 || w.ribbon < 0.1 {
        return nothing;
    }
    let lively = max(stream_life(speed, w.half_width) * riffle_at(local), rapid_from_speed(speed));
    if splash_unit(cell, 449u + turn) >= 0.9 * river_w * smoothstep(0.15, 0.75, lively) {
        return nothing;
    }
    let from_xz = local - origin_local(params);
    let chop = stream_chop(
        from_xz, origin_local(params), w.flow, globals.time - age, flow_jitter(local), vec3<f32>(1.0, 1.0, 0.0),
    ).x;
    if chop < SPLASH_CREST_M {
        return nothing;
    }
    let away = abs(from_xz - centre);
    let edge = 1.0 - smoothstep(0.7, 1.0, max(away.x, away.y) / half_m);
    let seed = 457u + turn + 31u * drop_id;
    let h = vec4<f32>(
        splash_unit(cell, seed), splash_unit(cell, seed + 1u), splash_unit(cell, seed + 2u), splash_unit(cell, seed + 3u),
    );
    let turned = TAU * h.x;
    // A spatter goes up with the quicker drops.
    let spatter = drop_id % SPLASH_SPATTER == 0u;
    let rise = splash_rise(speed, select(h.y, max(h.y, 0.5), spatter));
    let throw_mps = 0.7 * w.flow + vec2<f32>(cos(turned), sin(turned)) * (0.1 + 0.35 * rise * h.z);
    let v = vec3<f32>(throw_mps.x, rise, throw_mps.y);
    let path = splash_path(v, age) + SPLASH_SPREAD_M * vec3<f32>(h.z - 0.5, 0.0, h.w - 0.5);
    if path.y < -0.02 || edge <= 0.0 {
        return nothing;
    }
    let rel = from_xz + path.xz - params.camera.xz;
    let at = vec3<f32>(
        from_xz.x + path.x, w.level + lively * chop + path.y - dot(rel, rel) / (2.0 * params.lattice.z), from_xz.y + path.z,
    );
    let pixel = distance(at, view.world_position) * 2.0 / max(view.clip_from_view[1][1] * view.viewport.w, 1e-6);
    let own = min(SPLASH_DROP_M.x + SPLASH_DROP_M.y * h.w * h.w * h.w, SPLASH_PIXELS.y * pixel);
    // A spatter spreads as it flies, as far as it flies high.
    let apex = rise * rise / (4.0 * HALF_GRAVITY_MPS2);
    let cloud = min(0.03 + (0.35 + 0.35 * h.w) * apex * (0.4 + 1.2 * age * HALF_GRAVITY_MPS2 / rise), 0.35);
    let size = select(max(own, min(SPLASH_PIXELS.x * pixel, SPLASH_FAR_M)), cloud, spatter);
    let radius = size * edge;
    // Drawn out along its flight, as an eye follows it.
    let falling = v - vec3<f32>(0.0, 2.0 * HALF_GRAVITY_MPS2 * age, 0.0);
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let seen = vec2<f32>(dot(falling, right), dot(falling, up));
    let pace = length(seen);
    let along = select(vec2<f32>(0.0, 1.0), seen / max(pace, 1e-3), pace > 1e-3);
    let across = vec2<f32>(along.y, -along.x);
    let stretch = 1.0 + select(min(0.006 * pace / own, 1.5), 0.4, spatter);
    let offset = radius * (corner.x * across + corner.y * stretch * along);
    let surface = at + right * offset.x + up * offset.y;
    var out: WaterVertexOutput;
    out.position = pulled_clip(surface, 1.0);
    out.world_position = vec4<f32>(surface, 1.0);
    out.instance_index = in.instance_index;
    let own_seed = (seed ^ u32(cell.x + 37 * cell.y)) & 1023u;
    out.splash = vec3<f32>(corner, select(DRAWS_DROP, DRAWS_SPATTER + f32(own_seed), spatter));
    return out;
}

@vertex
fn vertex(in: Vertex) -> WaterVertexOutput {
    let params = terrain_params();
    let tag = get_tag(in.instance_index);
    if tag == SHEET_TAG {
        return sheet_vertex(in, params);
    }
    if tag == SPLASH_TAG {
        return splash_vertex(in, params);
    }
    // The terrain's vertex: its patch, its morph and its place (render space), and its
    // region-local xz from its whole cells, as `vertex_height` reads the heights.
    let inst = terrain_patch(tag);
    let grid_index = grid_index_of(in.position, params);
    let m = cdlod_morph(grid_index, inst, params);
    let rel = m.xz - params.camera.xz;
    let local = cell_local(params, m.cell, m.slide);
    let drop = dot(rel, rel) / (2.0 * params.lattice.z);
    // The surface: the water's level, or DRY_SINK_M under the ground where that is higher. Dry
    // vertices then sit just under the ground, not at their texels' level (NO_WATER_DROP_M below
    // it), so the terrain hides the mesh over dry land (the water draws after the terrain, and
    // its fragments there are rejected before they shade), while between a river's vertex and a
    // bank's the mesh never dips under the river's level.
    let w = water_at(params, local);
    let level = max(w.level, w.level - w.thickness - DRY_SINK_M);
    var bounded = level;
    // A channel can be narrower than a patch triangle, even on a level reach. Its dry vertex on the
    // hillside must sit at the channel level for the part of the triangle over the stream.
    // The exact per-fragment bank still clips the submerged part under the hillside.
    let spacing = params.lattice.x * f32(inst.cells.w) * (1.0 + m.k);
    let vertex_margin = select(0.0, sqrt(2.0) * spacing, w.thickness <= 0.0);
    let gorge = gorge_water(local, vertex_margin);
    if gorge.x > 0.5 {
        // Dry in or beside a gorge: at the gorge's level, so the surface between a wet vertex and
        // this one stays level. Walls hide it where they stand higher. Where the ground is lower
        // than the water (Berlin's banks at a distance), a vertex kept under that ground drew
        // the water below the land and left the Spree in patches; the band clips it there.
        bounded = gorge.y;
    } else if w.thickness <= 0.0 && falls_water(local).found {
        // Likewise beside a waterfall's rivers: at the nearest one's level.
        bounded = w.level - w.thickness + falls_water(local).nearest;
    } else if w.thickness <= 0.0 {
        let ground = w.level - w.thickness;
        bounded = river_surface(inner_water, params, m.cell, inst.cells.z, level, ground);
        if m.k > 0.0 {
            let slid = m.cell - (grid_index & vec2<u32>(1u)) * inst.cells.w;
            bounded = mix(bounded, river_surface(inner_water, params, slid, inst.cells.z + 1u, level, ground), m.k);
        }
    }
    // How much of the depth pull applies: all of it on water, none on dry ground.
    let wet = smoothstep(-DRY_SINK_M, 0.0, w.thickness);
    // Low down, on standing water: the swell's height. Higher up, and on rivers, it doesn't
    // show. On standing water near the shore, at every height: the swash's level.
    var swell = 0.0;
    var swash = 0.0;
    let altitude = params.camera.y - w.level;
    let height_fade = 1.0 - smoothstep(look.swell.y, look.swell.z, altitude);
    if height_fade > 0.0 && w.ribbon >= RIBBON_NONE_M && w.thickness > look.bands.z {
        let depth = w.thickness;
        var sum = 0.0;
        for (var i = 0u; i < 3u; i++) {
            let w = look.waves[i];
            let weight = swell_spacing_weight(spacing, w.z, look.swell.w);
            if weight > 0.0 {
                sum += weight * sin(wave_phase(w, local, globals.time));
            }
        }
        swell = look.swell.x * height_fade * smoothstep(look.bands.z, look.bands.w, depth) * sum
            * (1.0 - tide_current(w.tide));
    }
    // Above 1.5 km altitude, depth pull lifts water >= 3 m along the ray (well past the 0.5 m
    // swash cap) and 0.5 m vertex lift is sub-pixel, so skip 5 texture fetches + noise per vertex.
    if w.ribbon >= RIBBON_NONE_M && w.thickness > -SWASH_LIFT_LAND_M && w.thickness < look.swash.z
        && altitude < 1500.0 && tide_current(w.tide) < 1.0 {
        let gradient = floor_gradient(params, local);
        let slope = length(gradient);
        swash = swash_level_at(
            params, local, w.thickness, gradient, slope, swash_amplitude_m(slope), tide_current(w.tide),
            globals.time
        );
    }
    // The surface stands at the swash's level, so the ground and the plants on it hide the water
    // where they are above it, and nothing else does. (Until 2026-12-03 the surface stayed at
    // rest and its depth was pulled toward the camera by the swash's amplitude over the ray's
    // slope instead; along a near-level ray that is tens of metres, so the swash was drawn over
    // the trunks, shrubs and grass in front of it: bug shots of a Lake Erie shore, 2026-12-03.)
    let surface = vec3<f32>(m.xz.x, bounded + swell + swash - drop, m.xz.y);
    var out: WaterVertexOutput;
    out.position = pulled_clip(surface, wet);
    out.world_position = vec4<f32>(surface, 1.0);
    out.instance_index = in.instance_index;
    out.splash = vec3<f32>(0.0, 0.0, DRAWS_PATCH);
    return out;
}

// `water_tint` in water.rs: shallow to deep by 1 − e^(−depth / scale). From altitude the shallow
// colour calms toward `shallow_far` (no turquoise rim); up close it is the clear-water one.
fn water_tint(depth_m: f32) -> vec3<f32> {
    let t = 1.0 - exp(-max(depth_m, 0.0) / look.shallow.w);
    let calm = smoothstep(look.pull.y, look.pull.z, view.world_position.y);
    return mix(mix(look.shallow.rgb, look.shallow_far.rgb, calm), look.deep.rgb, t);
}

// Gradient noise at a world-space scale: integer cell plus fraction, as noise.wesl expects.
// Region-local metres stay well inside f32's exact range for these quotients.
fn brush(xz: vec2<f32>, scale_m: f32, z: f32, seed: u32) -> f32 {
    let q = xz / scale_m;
    let c = floor(q);
    let zc = floor(z);
    return gradient_noise3(vec3<i32>(i32(c.x), i32(c.y), i32(zc)), vec3<f32>(q - c, z - zc), seed);
}

fn brush_z0(xz: vec2<f32>, scale_m: f32, seed: u32) -> f32 {
    let q = xz / scale_m;
    let c = floor(q);
    return gradient_noise3_z0(vec2<i32>(i32(c.x), i32(c.y)), q - c, seed);
}

// Light patches on a river's surface, carried downstream: noise CURRENT_STRETCH times longer
// along the flow than across it, in CURRENT_DETAIL_M streaks among larger ones, with
// CURRENT_COARSE_M ones for wide rivers and for the view from high up. `offsets` are how far the
// flow has carried each of the two phases, whose patterns have their own seeds: blending two
// samples of one pattern would mostly hold it in place on a slow reach. (Until 2026-12-25 the
// patches were round, 40 m across, and their detail moved at 0.4 of the flow, so on a slow
// river they changed in place and never seemed to run.) The frames are those of `streaks`.
fn current_streaks(xz: vec2<f32>, dir: vec2<f32>, offsets: vec2<f32>, weights: vec2<f32>, s: f32, seed: u32) -> f32 {
    let k = atan2(dir.y, dir.x) / TAU * STREAK_DIRECTIONS;
    let k0 = floor(k);
    let a = k - k0;
    var n = vec2<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let bin = k0 + f32(i);
        let angle = bin * TAU / STREAK_DIRECTIONS;
        let along_dir = vec2<f32>(cos(angle), sin(angle));
        let across_dir = vec2<f32>(-along_dir.y, along_dir.x);
        let frame = 2u * u32(bin - STREAK_DIRECTIONS * floor(bin / STREAK_DIRECTIONS));
        for (var j = 0; j < 2; j++) {
            let p = xz - dir * offsets[j];
            let q = vec2<f32>(dot(p, across_dir), dot(p, along_dir) / CURRENT_STRETCH) / s;
            let c = floor(q);
            n[i] += weights[j] * gradient_noise2(vec2<i32>(c), q - c, seed + frame + u32(j));
        }
    }
    return (n.x * (1.0 - a) + n.y * a) * inverseSqrt((1.0 - a) * (1.0 - a) + a * a);
}

fn current_highlights(xz: vec2<f32>, flow: vec2<f32>, speed: f32, ribbon: f32, footprint: f32, t: f32, jitter: f32) -> f32 {
    let scales = vec3<f32>(CURRENT_DETAIL_M, 3.0 * CURRENT_DETAIL_M, CURRENT_COARSE_M);
    let shown = vec3<f32>(
        octave_weight(footprint, scales.x), octave_weight(footprint, scales.y), octave_weight(footprint, scales.z),
    );
    if shown.z <= 0.0 || speed <= 0.0 {
        return 0.0;
    }
    let dir = flow / speed;
    let phases = fract(vec2<f32>(0.0, 0.5) + fract(t / CURRENT_PERIOD_S + jitter));
    let weights = normalize(smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), 1.0 - abs(2.0 * phases - 1.0)));
    // Exaggerate surface motion for flight, with the greatest boost on slow lowland reaches: a
    // river at 0.3 m/s seems to run at 4.6, one at 3 m/s at 13.
    let travel = speed * (2.0 + 8.0 / (0.3 + speed)) * CURRENT_PERIOD_S;
    // The fine streaks go less far, or a bend would tear them.
    let near_offsets = min(travel, CURRENT_DETAIL_TRAVEL_M) * phases;
    // On a narrow river the coarse streaks would be wider than the water: there they show only
    // from high up, where the finer ones are gone.
    let wide = max(0.55 * smoothstep(0.5, 1.5, ribbon / CURRENT_COARSE_M), 1.0 - shown.y);
    let strengths = shown * vec3<f32>(0.60, 0.60, wide);
    var pattern = 0.0;
    if strengths.x > 0.0 {
        pattern += strengths.x * current_streaks(xz, dir, near_offsets, weights, scales.x, 353u);
    }
    if strengths.y > 0.0 {
        pattern += strengths.y * current_streaks(xz, dir, near_offsets, weights, scales.y, 431u);
    }
    if strengths.z > 0.0 {
        pattern += strengths.z * current_streaks(xz, dir, travel * phases, weights, scales.z, 499u);
    }
    return 0.20 * shown.z * smoothstep(-0.12, 0.50, pattern);
}

// Standing waves at xz in water flowing along unit `dir`, wavelength `lambda` (m), their phase
// shifted by `warp` wavelengths: the height pattern's (sin, cos) of its phase, so the height is
// `sin` and its slope along `dir` is `cos` (times 2π / λ and the amplitude). Its crests run
// across the flow and never move. A single phase `dot(xz, dir) / λ` would sweep the crests round
// wherever the flow turns or λ changes (xz is hundreds of kilometres from the origin), so each
// cell of a STANDING_WAVE_CELL_M lattice holds its own train about its own point with its own
// phase, and the four around xz are blended with smooth weights, normalised so the blend keeps
// the pattern's strength. `standing_waves` in water.rs.
fn standing_waves(xz: vec2<f32>, dir: vec2<f32>, lambda: f32, warp: f32) -> vec2<f32> {
    let g = xz / STANDING_WAVE_CELL_M - 0.5;
    let c = floor(g);
    let f = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), g - c);
    var sum = vec2<f32>(0.0);
    var norm = 0.0;
    for (var j = 0; j < 2; j++) {
        for (var i = 0; i < 2; i++) {
            let cell = c + vec2<f32>(f32(i), f32(j));
            let point = (cell + 0.5) * STANDING_WAVE_CELL_M;
            let offset = f32(hash3(vec3<i32>(i32(cell.x), i32(cell.y), 0), 229u) >> 8u) / 16777216.0;
            let a = TAU * fract(dot(xz - point, dir) / lambda + offset + warp);
            let w = select(1.0 - f.x, f.x, i == 1) * select(1.0 - f.y, f.y, j == 1);
            sum += w * vec2<f32>(sin(a), cos(a));
            norm += w * w;
        }
    }
    return sum * inverseSqrt(max(norm, 1e-6));
}

// `crest_warp` in water.rs: the standing waves' still phase shift at xz (wavelengths), so their
// crests wander instead of running straight across the river.
fn crest_warp(xz: vec2<f32>) -> f32 {
    return CREST_WARP * brush_z0(xz, 2.0 * CREST_NOISE_M, 233u);
}

// `crest_patch` in water.rs: how strong the standing waves are at xz, 0 to 1, in still patches
// about CREST_NOISE_M across: the crests break into short, irregular ones.
fn crest_patch(xz: vec2<f32>) -> f32 {
    return smoothstep(CREST_PATCH_BAND.x, CREST_PATCH_BAND.y, brush_z0(xz, CREST_NOISE_M, 239u));
}

// White water's noise at xz, in frames turned to the unit flow `dir` and stretched
// STREAK_STRETCH : 1 along it: streaks `s` metres across (a fine octave churning at t × 0.5) and
// clumps four times larger (a coarse one at t × 0.3, so they break and re-form), each faded to
// its mean as it shrinks below a couple of pixels. Frames are fixed for each of
// STREAK_DIRECTIONS directions (a frame turned with the flow itself would sweep the pattern
// round where it bends, xz being far from the origin); the two either side of `dir` are
// blended, normalised so the blend keeps the noise's strength.
fn streaks(xz: vec2<f32>, dir: vec2<f32>, s: f32, footprint: f32, t: f32) -> f32 {
    let wf = octave_weight(footprint, s);
    let wc = octave_weight(footprint, 4.0 * s);
    if wf <= 0.0 && wc <= 0.0 {
        return 0.0;
    }
    let k = atan2(dir.y, dir.x) / TAU * STREAK_DIRECTIONS;
    let k0 = floor(k);
    let a = k - k0;
    var n = vec2<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let bin = k0 + f32(i);
        let angle = bin * TAU / STREAK_DIRECTIONS;
        let along_dir = vec2<f32>(cos(angle), sin(angle));
        let q = vec2<f32>(dot(xz, vec2<f32>(-along_dir.y, along_dir.x)), dot(xz, along_dir))
            * vec2<f32>(1.0, 1.0 / STREAK_STRETCH);
        // The bin's own seed, the same either side of the turn at ±π.
        let seed = u32(bin - STREAK_DIRECTIONS * floor(bin / STREAK_DIRECTIONS));
        var sample = 0.0;
        if wf > 0.0 {
            sample += brush(q, s, t * 0.5, 241u + seed) * wf;
        }
        if wc > 0.0 {
            sample += 0.7 * brush(q, 4.0 * s, t * 0.3, 307u + seed) * wc;
        }
        n[i] = sample;
    }
    return (n.x * (1.0 - a) + n.y * a) * inverseSqrt((1.0 - a) * (1.0 - a) + a * a);
}

// `crest_flicker` in water.rs: how much of the crests' foam stands at xz at time t (s), 0 to 1:
// still noise about CREST_FLICKER_M across that changes with time, so crest foam flickers,
// breaks and re-forms while the crests themselves stay put. Its time axis loops over
// CREST_FLICKER_PERIOD_S (a divisor of the time wrap): two phases cross-faded as the flow map's.
fn crest_flicker(xz: vec2<f32>, t: f32) -> f32 {
    let p = CREST_FLICKER_PERIOD_S;
    let a = fract(t / p);
    let b = fract(a + 0.5);
    let wa = 1.0 - abs(2.0 * a - 1.0);
    let wb = 1.0 - abs(2.0 * b - 1.0);
    let na = brush(xz, CREST_FLICKER_M, a * p * CREST_FLICKER_RATE, 251u);
    let nb = brush(xz, CREST_FLICKER_M, b * p * CREST_FLICKER_RATE + 37.5, 251u);
    let n = (wa * na + wb * nb) * inverseSqrt(wa * wa + wb * wb);
    return clamp(0.55 + 0.6 * n, 0.0, 1.0);
}

// `white_water_foam` in water.rs: the foam weight at a rapid, a standing-wave crest (−1 in a
// trough, 1 on a crest), the crests' patch strength (`patch` is a WGSL reserved word), the
// streak noise (4:1 along the flow, carried by it), the crests' flicker and how far they are
// resolved: soft streaks on the crests, none in a trough, none where the patch is gone.
fn white_water_foam(
    rapid: f32,
    crest: f32,
    crests: f32,
    streak: f32,
    flicker: f32,
    resolve: f32,
) -> f32 {
    let foam = smoothstep(
        FOAM_CREST_BAND.x,
        FOAM_CREST_BAND.y,
        flicker * (0.5 + 0.5 * crests) * (0.3 + 0.7 * streak),
    ) * smoothstep(-0.5, 0.5, crest);
    return rapid * mix(FOAM_MEAN, foam, resolve);
}

// The thinnest water (m) the shore's foam band ends at (FOAM_MIN_DEPTH_M in water.rs).
const FOAM_MIN_DEPTH_M: f32 = 0.02;
// The swash's foam line: SWASH_LINE_WIDTH_M wide on the ground up close, SWASH_LINE_PIXELS
// pixels farther off, and never ending at water thinner than SWASH_LINE_MIN_DEPTH_M (the same
// names in water.rs).
const SWASH_LINE_WIDTH_M: f32 = 2.0;
const SWASH_LINE_PIXELS: f32 = 2.0;
const SWASH_LINE_MIN_DEPTH_M: f32 = 0.005;

// `octave_weight` in water.rs: fades a pattern out as it shrinks below a couple of pixels.
fn octave_weight(footprint_m: f32, scale_m: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.6, footprint_m / scale_m);
}

// Interleaved gradient noise at a pixel: a dither in [0, 1).
fn pixel_dither(xy: vec2<f32>) -> f32 {
    return fract(52.982919 * fract(dot(xy, vec2<f32>(0.06711056, 0.00583715))));
}

// The least of the horizon's light that a flying drop shows.
const DROP_SKY: f32 = 0.7;

// How much the bright lines of the net of light on a bed `depth_m` down cover at `bed_xz` (render
// space).
fn light_on_shoal(bed_xz: vec2<f32>, depth_m: f32, footprint: f32) -> f32 {
    let strength = SHOAL_NET * smoothstep(0.0, SHOAL_NET_DEPTH_M, depth_m) * octave_weight(footprint, 0.5);
    if strength < 0.01 {
        return 0.0;
    }
    return saturate(strength * light_nets(bed_xz - SUN_LEAN * depth_m, globals.time));
}

// The light on a white bed where the water of `albedo` is lit to `lit`, in the shade of what stands
// over it too.
fn apply_white(lit: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    let share = max(max(lit.r, lit.g), lit.b) / max(max(max(albedo.r, albedo.g), albedo.b), 1e-3);
    return vec3<f32>(0.95, 0.93, 0.80) * share;
}

// How far (m) off its level the mesh may draw a falls' river, and how much more per metre from the
// eye, where the mesh is coarser.
const FALLS_CLIMB_M: f32 = 0.8;
const FALLS_CLIMB_FAR: f32 = 0.003;

@fragment
fn fragment(in: WaterVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let params = terrain_params();
    let render_xz = in.world_position.xz;
    let xz = to_local(params, render_xz);
    // Derivatives first, while every invocation of the quad is still running.
    let footprint = length(fwidth(render_xz));
    let pixel_dx = dpdx(render_xz);
    let pixel_dy = dpdy(render_xz);
    let drop_pixel = length(fwidth(in.splash.xy)) * 0.7;
    let w = water_seen(params, render_xz);
    // Only the pixel span across the bank can cover the channel. Its span along
    // the river grows very large when looking downstream toward the horizon.
    // Bound discontinuities where the neighboring samples belong to different waters.
    let bank_pixel_m = min(fwidth(w.ribbon), footprint);
    if max(abs(xz.x), abs(xz.y)) > params.apron.x * 0.5 {
        discard;
    }
    let depth = w.thickness;
    let river = w.ribbon < RIBBON_NONE_M;
    // No swash lifts the water over ground this high; and outside a river's true width (drawn
    // at least about a pixel wide) there is no water. A river narrower than a pixel draws no
    // water at all: forced to a pixel, a stream a few metres wide was a bright, broken thread
    // that spread into a wedge toward the horizon (the Cameroon and Morocco shots,
    // 2026-12-16). The ground draws it instead as an antialiased dark line
    // (`stream_line_at` in terrain.wesl).
    // A drop in the air is not the channel's: its own soft disc bounds it.
    let drop = in.splash.z > 1.5;
    if drop {
        let disc = 1.0 - smoothstep(0.3, 1.0, dot(in.splash.xy, in.splash.xy));
        let seed = u32(max(round(in.splash.z - DRAWS_SPATTER), 0.0));
        let cover = select(disc, splash_spatter(in.splash.xy, seed, drop_pixel), in.splash.z > 2.5);
        if cover <= pixel_dither(in.position.xy) {
            discard;
        }
    } else if depth <= -SWASH_MAX_AMPLITUDE_M || w.ribbon + 0.5 * bank_pixel_m < 0.0
        || (river && 2.0 * w.half_width < across_span_m(w.flow, pixel_dx, pixel_dy, footprint)) {
        discard;
    }
    // Between a vertex on a brink and one on the pool below the mesh stands on edge, and the pixels
    // of either river that lay on it showed as wedges on the rock (Grand Falls, 2026-12-31).
    let from_eye = render_xz - params.camera.xz;
    let off_level = abs(in.world_position.y + dot(from_eye, from_eye) / (2.0 * params.lattice.z) - w.level);
    if !drop && off_level > FALLS_CLIMB_M + FALLS_CLIMB_FAR * length(from_eye) && falls_water(xz).found {
        discard;
    }
    // How much of the river look applies: all of it on a river, none on standing water, ramped
    // across the cell where a river meets a lake (`RIVER_SPEED_MPS`).
    let river_w = river_share(w);
    // The moving grid draws a lively river near the camera, and the patches the rest.
    let life = stream_life(length(w.flow), w.half_width) * river_w;
    let share = sheet_share(params, render_xz, w.level, river_w, life);
    if (in.splash.z == DRAWS_PATCH && share > SHEET_TAKES) || (in.splash.z == DRAWS_SHEET && share <= 0.0) {
        discard;
    }
    // Early shoal rejection before floor_gradient / swash / surf: swash (<= 0.5 m) and surf
    // tongues (<= 0.136 m) cannot pull depth >= 1.15 m below SHOAL_DEPTH_M (0.5 m).
    if draws_shoals() && (drop || depth >= SHOAL_DEPTH_M + SWASH_MAX_AMPLITUDE_M + 0.15) {
        discard;
    }
    // Standing water in a river's tidal mouth flows too: `flowing` of the water runs, by `flow`.
    let tide_w = select(tide_current(w.tide), 0.0, river);
    let flowing = max(river_w, tide_w);
    let flow = select(w.tide / max(length(w.tide), 1e-6) * TIDE_FLOW_MPS, w.flow, river);
    let t = globals.time;

    // Swash: in the shallows the level rises and falls by the reach times the floor's slope,
    // with a phase that drifts along the coast. It applies only where the shore lies within
    // SWASH_PROBE_M along the slope (`swash_reach_factor`), and eases in from SWASH_DEPTH_M to
    // half that, so the water's thickness has no seam there.
    // The floor's slope is read wherever the swash or the foam band can reach.
    var floor_slope_m = 0.0;
    var amplitude = 0.0;
    var level = 0.0;
    var gradient = vec2<f32>(0.0);
    if flowing < 1.0 && depth < max(look.swash.z, look.deep.w) {
        gradient = floor_gradient(params, xz);
        floor_slope_m = length(gradient);
        amplitude = swash_amplitude_m(floor_slope_m);
        if depth < look.swash.z {
            level = swash_level_at(params, xz, depth, gradient, floor_slope_m, amplitude, flowing, t);
        }
    }
    // The water's thickness over the floor; land wherever the floor is above the water level. Up
    // close its edge runs in tongues (`surf_bays`).
    var water = depth + level;
    let surf_w = surf_near(footprint) * (1.0 - flowing);
    let surfs = surf_w > 0.0 && water > 0.0 && water < look.deep.w && !drop;
    var washed = vec2<f32>(0.0);
    var bays = 0.0;
    // The floor's slope right here, where `floor_slope_m` is its mean over a texel or two.
    var beach_slope = 0.0;
    var seaward = vec2<f32>(0.0);
    if surfs {
        seaward = -gradient / max(floor_slope_m, 1e-6);
        let farther = water_seen(params, render_xz + seaward * SURF_PROBE_M).thickness;
        beach_slope = clamp((farther - depth) / SURF_PROBE_M, 0.25 * floor_slope_m, 4.0 * floor_slope_m);
        beach_slope = max(beach_slope, 0.002);
        washed = wash_place(render_xz, seaward, beach_slope, level);
        bays = surf_bays(washed, origin_local(params));
        water -= surf_w * SURF_TONGUE_M * bays * min(beach_slope, SURF_TONGUE_SLOPE);
    }
    if water <= 0.0 && !drop {
        discard;
    }
    // The two materials share the water out between them by its depth, and both draw a hair's
    // breadth of it, so that no pixel falls between them where their sums round apart.
    if drop || water >= SHOAL_DEPTH_M {
        if draws_shoals() {
            discard;
        }
    } else if !draws_shoals() && water < SHOAL_DEPTH_M - SHOAL_OVERLAP_M {
        discard;
    }
    @if(DISTANCE_FOG)
    if !draws_shoals() {
        let fog_world = fog_position(params, in.world_position.xyz);
        if use_fog_only(fog_world) {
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
    }

    // Normal: the curvature tilt (as the terrain's), a slow, faint ripple, and the waves: the
    // swell (the slope of the displaced height) and the long bands, calmed toward the shore and
    // faded where a wave shrinks below a couple of pixels.
    let rel = render_xz - params.camera.xz;
    var lake_tilt = vec2<f32>(0.0);
    if flowing < 1.0 && !drop {
        let w30 = octave_weight(footprint, 30.0);
        let w200 = octave_weight(footprint, 200.0);
        var ripple = vec2<f32>(0.0);
        if w200 > 0.0 {
            ripple += vec2<f32>(
                brush(xz, 200.0, t * 0.05, 71u),
                brush(xz, 200.0, t * 0.05, 79u),
            ) * w200;
        }
        if w30 > 0.0 {
            ripple += 0.5 * vec2<f32>(
                brush(xz, 30.0, t * 0.2, 73u),
                brush(xz, 30.0, t * 0.2, 83u),
            ) * w30;
        }
        ripple *= 0.04;
        var wave_slope = vec2<f32>(0.0);
        let calm = smoothstep(look.bands.z, look.bands.w, depth);
        if calm > 0.0 {
            for (var i = 0u; i < 3u; i++) {
                let w = look.waves[i];
                let ow = octave_weight(footprint, w.z);
                if ow > 0.0 {
                    let a = look.swell.x * TAU / w.z * ow;
                    wave_slope += a * cos(wave_phase(w, xz, t)) * w.xy;
                }
            }
            let bw0 = octave_weight(footprint, look.waves[3].z);
            let bw1 = octave_weight(footprint, look.waves[4].z);
            let bw2 = octave_weight(footprint, look.waves[5].z);
            if bw0 > 0.0 || bw1 > 0.0 || bw2 > 0.0 {
                let band_patch = clamp(0.6 + brush_z0(xz, look.bands.y, 103u), 0.0, 1.0);
                let bws = array<f32, 3>(bw0, bw1, bw2);
                for (var i = 0u; i < 3u; i++) {
                    if bws[i] > 0.0 {
                        let w = look.waves[i + 3u];
                        let a = look.bands.x * band_patch * bws[i];
                        wave_slope += a * cos(wave_phase(w, xz, t)) * w.xy;
                    }
                }
            }
        }
        lake_tilt = (ripple - wave_slope * calm) * (1.0 - flowing);
    }

    // Rivers and tidal mouths: ripples and white water carried downstream by the flow (region
    // +x, +z), sampled at xz - flow × phase × period for each of the two phases, faster in
    // rapids. The phase is jittered over 400 m so the restarts don't sweep the river in step.
    var flow_tilt = vec2<f32>(0.0);
    var current = 0.0;
    var white = 0.0;
    var crest = 0.0;
    if flowing > 0.0 && !drop {
        let speed = length(flow);
        let rapid = rapid_from_speed(speed);
        let jitter = flow_jitter(xz);
        current = current_highlights(xz, flow, speed, w.ribbon, footprint, t, jitter) * flowing * (1.0 - 0.65 * rapid);
        let weights = flow_phase_weights(t, jitter);
        let p = fract(t / look.flow.x + jitter);
        let q = fract(p + 0.5);
        let reach = flow * look.flow.x * (1.0 + look.flow.w * rapid);
        let x0 = xz - reach * p;
        let x1 = xz - reach * q;
        let s = look.flow.y;
        let ws = octave_weight(footprint, s);
        let wl = octave_weight(footprint, 4.0 * s);
        if ws > 0.0 || wl > 0.0 {
            var r0 = vec2<f32>(0.0);
            var r1 = vec2<f32>(0.0);
            if ws > 0.0 {
                r0 += vec2<f32>(brush_z0(x0, s, 151u), brush_z0(x0, s, 163u)) * ws;
                r1 += vec2<f32>(brush_z0(x1, s, 151u), brush_z0(x1, s, 163u)) * ws;
            }
            if wl > 0.0 {
                r0 += 0.6 * vec2<f32>(brush_z0(x0, 4.0 * s, 157u), brush_z0(x0, 4.0 * s, 167u)) * wl;
                r1 += 0.6 * vec2<f32>(brush_z0(x1, 4.0 * s, 157u), brush_z0(x1, 4.0 * s, 167u)) * wl;
            }
            flow_tilt = (weights.x * r0 + weights.y * r1) * RIVER_RIPPLE_SLOPE
                * (1.0 + RAPID_NORMAL_GAIN * rapid) * flowing;
        }
        if rapid > 0.0 {
            let lambda = TAU * speed * speed / GRAVITY_MPS2;
            let ww = octave_weight(footprint, lambda);
            if ww > 0.0 {
                let dir = flow / speed;
                // Standing waves stay at xz. The normal tilts by minus the height's slope.
                let crests = crest_patch(xz);
                let waves = standing_waves(xz, dir, lambda, crest_warp(xz));
                let strength = CREST_WAVE_FLOOR + (1.0 - CREST_WAVE_FLOOR) * crests;
                flow_tilt -= dir * (STANDING_WAVE_SLOPE * rapid * ww * strength * waves.y * river_w);
                // Foam on the crests, broken by streaks carried along the flow.
                let n0 = streaks(x0, dir, s, footprint, t);
                let n1 = streaks(x1, dir, s, footprint, t);
                let n = STREAK_CONTRAST * (weights.x * n0 + weights.y * n1);
                let flicker = crest_flicker(xz, t);
                white = look.flow.z * white_water_foam(rapid, waves.x, crests, n, flicker, ww)
                    * river_w;
            } else {
                white = look.flow.z * (rapid * FOAM_MEAN) * river_w;
            }
        }
        // Up close, the chop: the moving grid's own height, whose slope also shades the river
        // past the grid and carries an octave too fine for it. Not while the frame rate is too
        // low for it (`StreamGuard` in stream.rs).
        let octaves = vec3<f32>(
            octave_weight(footprint, CHOP_SCALE_M.x),
            octave_weight(footprint, CHOP_SCALE_M.y),
            octave_weight(footprint, CHOP_SCALE_M.z),
        );
        if life > 0.0 && octaves.x > 0.0 && look.wind.z >= 0.0 {
            let lively = life * riffle_at(xz);
            // A rapid's standing waves are above.
            let standing = max(lively - rapid, 0.0) * octaves.x;
            let run = running_surface(render_xz, xz, w.flow, lively, standing, octaves, jitter, t);
            flow_tilt -= run.slope * clamp(depth / 0.6, 0.3, 1.0);
            crest = run.crest * lively * octaves.x;
            // White on the crests and in patches along the banks...
            let patches = smoothstep(-0.05, 0.4, brush_z0(xz, LAPPING_M, 419u));
            let lapping = (1.0 - smoothstep(0.05, 0.2 + 0.8 * patches, w.ribbon)) * (0.55 + 0.4 * run.crest);
            let breaking = lively * smoothstep(0.25, 0.9, run.crest);
            white = max(white, river_w * octaves.x * max(breaking, life * patches * lapping));
            // ...all of it lace up close, with finer ripples between.
            let fine = froth_weights(footprint);
            if fine.x > 0.0 {
                let froth = stream_froth(render_xz, origin_local(params), w.flow, t, jitter, fine);
                white = mix(white, froth_cover(white, froth.x), fine.x);
                flow_tilt -= life * froth.yz;
            }
        }
    }
    let tilt = rel / params.lattice.z + lake_tilt + flow_tilt;
    var normal = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));
    if drop {
        // Light goes right through a drop, so it is as bright from any side.
        normal = normalize(lights.directional_lights[0].direction_to_light + vec3<f32>(0.0, 0.5, 0.0));
    }

    // Foam: a band where the water is less than FOAM_DEPTH_M thick, kept within FOAM_WIDTH_M of
    // the edge on gentle coasts (`foam_band_depth_m`), broken up by noise, faded to nothing
    // where its texture can't be resolved; and a thin line riding the swash's moving edge, where
    // the water is thinnest (`swash_line_depth_m`: a couple of metres or pixels wide), with gaps.
    var shore_foam = 0.0;
    if flowing < 1.0 && !drop {
        let band_depth = clamp(look.swash.w * floor_slope_m, FOAM_MIN_DEPTH_M, look.deep.w);
        let line_width = max(SWASH_LINE_WIDTH_M, SWASH_LINE_PIXELS * footprint);
        let line_thickness = max(line_width * floor_slope_m, SWASH_LINE_MIN_DEPTH_M);
        let w25 = octave_weight(footprint, 25.0);
        if w25 > 0.0 && water < max(band_depth, line_thickness) {
            let band = 1.0 - smoothstep(0.075 * band_depth, band_depth, water);
            let line = 1.0 - smoothstep(0.0, line_thickness, water);
            let w6 = octave_weight(footprint, 6.0);
            var n = brush(xz, 25.0, t * 0.15, 89u) * w25;
            if w6 > 0.0 {
                n += 0.6 * brush(xz, 6.0, t * 0.3, 97u) * w6;
            }
            shore_foam = max(
                smoothstep(0.45, 0.6, band * (0.8 + n)),
                0.85 * smoothstep(0.5, 0.75, line * (0.75 + 1.8 * n)),
            ) * w25 * (1.0 - flowing);
        }
    }
    // Up close the band and the line give way to the surf's bubbles.
    var bubbles = 1.0;
    if surfs {
        let phase = 2.0 * TAU * brush_z0(xz, look.swash.y, 101u);
        let surge = cos(TAU * fract(t / look.swash.x) + phase);
        let surf = surf_at(
            washed, origin_local(params), water / beach_slope, bays, surge, -seaward, t, footprint,
        );
        shore_foam = mix(shore_foam, surf.cover * (1.0 - flowing), surf_w);
        bubbles = mix(1.0, surf.shade, surf_w);
        normal = normalize(vec3<f32>(normal.x - surf_w * surf.tilt.x, normal.y, normal.z - surf_w * surf.tilt.y));
    }
    let foam = select(max(shore_foam, white), 0.9, drop);

    var mesh: VertexOutput;
    mesh.position = in.position;
    mesh.world_position = in.world_position;
    mesh.world_normal = normal;
    @if(VERTEX_UVS_A)
    mesh.uv = xz;
    @if(VERTEX_UVS_B)
    mesh.uv_b = xz;
    @if(VERTEX_TANGENTS)
    mesh.world_tangent = vec4<f32>(1.0, 0.0, 0.0, 1.0);
    @if(VERTEX_COLORS)
    mesh.color = vec4<f32>(1.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    mesh.instance_index = in.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    mesh.visibility_range_dither = 0;

    var pbr_input = pbr_input_from_standard_material(mesh, is_front);
    // A silt plume over tidal water retains the sea's waves and foam.
    let plume = 0.72 * tide_plume(w.tide) * (1.0 - river_w);
    var tidal = mix(water_tint(water), look.river_silty.rgb, plume);
    for (var k = 0u; k < 8u; k += 2u) {
        let basin = look.basins[k];
        if basin.w == 0.0 { break; }
        if distance(xz, basin.xy) < basin.z {
            tidal = look.basins[k + 1u].rgb;
            break;
        }
    }
    // Light comes through a crest and leaves a trough dark.
    let own = mix(tidal, river_tint(water, own_speed(w)), river_w) * (1.0 + 0.45 * crest);
    let foam_colour = mix(vec3<f32>(0.85, 0.88, 0.86) * bubbles, WHITE_WATER, river_w);
    let albedo = mix(own, foam_colour, foam);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0) * pbr_input.material.base_color;
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.9, foam);
    var color = apply_pbr_lighting(pbr_input);
    if drop {
        // A drop gathers the whole sky's light: in a cliff's shade it was black against a waterfall.
        color = vec4<f32>(max(color.rgb, DROP_SKY * look.sky_horizon.rgb), color.a);
    }

    // Schlick Fresnel toward the sky along the reflected ray (no foam reflection).
    let v = normalize(view.world_position - in.world_position.xyz);
    let fresnel = sky_share(normal, v, look.sky_zenith.w);
    let sky = reflected_sky(normal, v, look.sky_zenith.rgb, look.sky_horizon.rgb);
    let sheen = water_sheen(water, plume + river_w * river_silt(own_speed(w)));
    // The current's streaks show over silty water's sheen too, or on a slow river hardly any would.
    let reflection = mix(max(fresnel, sheen), 1.0, current);
    let mirrored = reflection * (1.0 - foam);
    if draws_shoals() {
        // What shows of the water's own colour over the bed, then its reflection over both.
        let silt = saturate(plume + river_w * river_silt(own_speed(w)));
        let own_share = max(shoal_opacity(water, silt), foam);
        // The bed's net of sunlight, seen through the bent ray.
        let ray = refract(-v, normal, 1.0 / 1.333);
        let bed_xz = render_xz + ray.xz * (water / max(-ray.y, 0.3));
        let lit = light_on_shoal(bed_xz, water, footprint) * (1.0 - own_share);
        let sunlit = apply_white(color.rgb, albedo);
        let below = own_share + lit;
        color = vec4<f32>((color.rgb * own_share + sunlit * lit) / below, below);
        let cover = color.a + mirrored * (1.0 - color.a);
        color = vec4<f32>(mix(color.rgb * color.a, sky, mirrored) / max(cover, 1e-3), cover);
    } else {
        color = vec4<f32>(mix(color.rgb, sky, mirrored), 1.0);
    }

    var out: FragmentOutput;
    pbr_input.world_position = vec4<f32>(fog_position(params, pbr_input.world_position.xyz), 1.0);
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
