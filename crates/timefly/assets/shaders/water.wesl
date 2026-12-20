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
// highlights downstream at two scales for low and high views. Lakes and the sea (ribbon at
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

import package::terrain_cdlod::{
    GORGE_RIBBON_M, TerrainBuffer, TerrainParams, WaterSample, across_span_m, blended_water, cdlod_morph, cell_local,
    fog_position, gorge_ground, gorge_water, grid_index_of, river_surface, texel_step, to_local,
};
import package::noise::{gradient_noise2, gradient_noise3, hash3};
import package::waves::{
    TAU, SWASH_MAX_AMPLITUDE_M, SWASH_PROBE_M, swash_amplitude_m, swash_level_m, swash_reach_factor,
    wave_phase, swell_spacing_weight,
};
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};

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
    // rgb: the shallow colour seen from altitude.
    shallow_far: vec4<f32>,
    // x: swell amplitude per component (m); y, z: camera heights (m) where the displacement
    // starts and finishes fading out; w: vertices per wavelength for full displacement.
    swell: vec4<f32>,
    // x: swash period (s); y: the swash phase's noise scale (m); z: the depth (m) below which
    // the swash moves the water level. The reach and the cap are waves.wesl constants.
    swash: vec4<f32>,
    // xy: the region-local wind direction (the way it blows).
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

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> terrain: TerrainBuffer;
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
}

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
const CURRENT_COARSE_SCALE_M: f32 = 40.0;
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
    let w = blended_water(inner_water, apron_water, params, xz);
    let g = gorge_water(xz, 0.0);
    if g.x < 0.5 {
        return w;
    }
    let ground = gorge_ground(xz, w.level - w.thickness);
    let running = g.z != 0.0 || g.w != 0.0;
    let ribbon = select(RIBBON_NONE_M, GORGE_RIBBON_M, running);
    return WaterSample(g.y, g.y - ground, ribbon, g.zw, vec2<f32>(0.0), ribbon);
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

// The floor's elevation gradient under standing water (uphill, rise over run) at xz: the
// gradient of the ground (`floor_at`), by a central difference over one texel of the dominant
// field, so it varies smoothly across texel edges (`floor_gradient` in timefly_core's swash.rs).
// Not minus the thickness's gradient: the level drops 64 m at the edge of a cell whose taps are
// all dry, which read as a slope of 0.1 over the texel beside it and drew foam and swash in
// texel-wide blocks on flat shores.
fn floor_gradient(params: TerrainParams, xz: vec2<f32>) -> vec2<f32> {
    let e = texel_step(params, xz);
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
    // Toward the shore: downhill from land, uphill from the sea.
    let toward = gradient / max(slope, 1e-9) * select(-1.0, 1.0, depth > 0.0);
    let probe = water_at(params, xz + toward * SWASH_PROBE_M).thickness;
    let phase = 2.0 * TAU * brush(xz, look.swash.y, 0.0, 101u);
    let ease = 1.0 - smoothstep(0.5 * look.swash.z, look.swash.z, depth);
    return swash_level_m(slope, t, look.swash.x, phase) * ease
        * swash_reach_factor(depth, probe, amplitude) * (1.0 - river_w);
}

@vertex
fn vertex(in: Vertex) -> WaterVertexOutput {
    let params = terrain.params;
    // The terrain's vertex: its patch, its morph and its place (render space), and its
    // region-local xz from its whole cells, as `vertex_height` reads the heights.
    let inst = terrain.patches[get_tag(in.instance_index)];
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
        // Dry in a gorge: at the gorge's level, under the walls that hide it, so the surface
        // between a wet vertex and this one stays level.
        bounded = min(level, gorge.y);
    } else if w.thickness <= 0.0 {
        bounded = river_surface(inner_water, params, m.cell, inst.cells.z, level);
        if m.k > 0.0 {
            let slid = m.cell - (grid_index & vec2<u32>(1u)) * inst.cells.w;
            bounded = mix(bounded, river_surface(inner_water, params, slid, inst.cells.z + 1u, level), m.k);
        }
    }
    // How much of the depth pull applies: all of it on water, none on dry ground.
    let wet = smoothstep(-DRY_SINK_M, 0.0, w.thickness);
    // Low down, on standing water: the swell's height. Higher up, and on rivers, it doesn't
    // show. On standing water near the shore, at every height: the swash's level.
    var swell = 0.0;
    var swash = 0.0;
    let height_fade = 1.0 - smoothstep(look.swell.y, look.swell.z, params.camera.y - w.level);
    if height_fade > 0.0 && w.ribbon >= RIBBON_NONE_M {
        let depth = w.thickness;
        var sum = 0.0;
        for (var i = 0u; i < 3u; i++) {
            let w = look.waves[i];
            sum += swell_spacing_weight(spacing, w.z, look.swell.w) * sin(wave_phase(w, local, globals.time));
        }
        swell = look.swell.x * height_fade * smoothstep(look.bands.z, look.bands.w, depth) * sum
            * (1.0 - tide_current(w.tide));
    }
    if w.ribbon >= RIBBON_NONE_M && w.thickness > -SWASH_LIFT_LAND_M && w.thickness < look.swash.z {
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
    let ray = surface - view.world_position;
    let distance = length(ray);
    // Near the eye the constant part shrinks with the distance (WATER_NEAR_PULL), so the water
    // never jumps a plant standing a hand's breadth in front of it.
    let constant = min(look.pull.x, WATER_NEAR_PULL * distance);
    let pull = min((constant + look.sky_horizon.w * distance) * wet, 0.5 * distance);
    let pulled = surface - ray * (pull / max(distance, 1e-3));
    var out: WaterVertexOutput;
    out.position = position_world_to_clip(pulled);
    out.world_position = vec4<f32>(surface, 1.0);
    out.instance_index = in.instance_index;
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

// Blend two independently seeded patterns in noise-cell units. On a slow reach, blending nearby
// samples of the same pattern would mostly hold it in place, since the weights counter its travel.
fn current_pattern(xz: vec2<f32>, travel: vec2<f32>, phases: vec2<f32>, weights: vec2<f32>) -> f32 {
    let a = xz - travel * phases.x;
    let b = xz - travel * phases.y;
    return dot(weights, vec2<f32>(
        gradient_noise2(vec2<i32>(floor(a)), fract(a), 353u),
        gradient_noise2(vec2<i32>(floor(b)), fract(b), 359u),
    ));
}

fn current_highlights(xz: vec2<f32>, flow: vec2<f32>, speed: f32, footprint: f32, t: f32, jitter: f32) -> f32 {
    let coarse = octave_weight(footprint, CURRENT_COARSE_SCALE_M);
    if coarse <= 0.0 {
        return 0.0;
    }
    let phases = fract(vec2<f32>(0.0, 0.5) + fract(t / CURRENT_PERIOD_S + jitter));
    let weights = normalize(smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), 1.0 - abs(2.0 * phases - 1.0)));
    // Exaggerate surface motion for flight, with the greatest boost on slow lowland reaches.
    let travel = flow * ((2.0 + 9.0 / (1.0 + speed)) * CURRENT_PERIOD_S);
    var pattern = current_pattern(xz / CURRENT_COARSE_SCALE_M, travel / CURRENT_COARSE_SCALE_M, phases, weights);
    let fine = octave_weight(footprint, look.flow.y);
    if fine > 0.0 {
        let detail = current_pattern(xz / look.flow.y, 0.4 * travel / look.flow.y, phases, weights);
        pattern = mix(pattern, detail, 0.65 * fine);
    }
    return 0.20 * coarse * smoothstep(-0.12, 0.50, pattern);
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
    return CREST_WARP * brush(xz, 2.0 * CREST_NOISE_M, 0.0, 233u);
}

// `crest_patch` in water.rs: how strong the standing waves are at xz, 0 to 1, in still patches
// about CREST_NOISE_M across: the crests break into short, irregular ones.
fn crest_patch(xz: vec2<f32>) -> f32 {
    return smoothstep(CREST_PATCH_BAND.x, CREST_PATCH_BAND.y, brush(xz, CREST_NOISE_M, 0.0, 239u));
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
    let k = atan2(dir.y, dir.x) / TAU * STREAK_DIRECTIONS;
    let k0 = floor(k);
    let a = k - k0;
    var n = vec2<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let bin = k0 + f32(i);
        let angle = bin * TAU / STREAK_DIRECTIONS;
        let along_dir = vec2<f32>(cos(angle), sin(angle));
        let q = vec2<f32>(dot(xz, vec2<f32>(-along_dir.y, along_dir.x)), dot(xz, along_dir));
        // The bin's own seed, the same either side of the turn at ±π.
        let seed = u32(bin - STREAK_DIRECTIONS * floor(bin / STREAK_DIRECTIONS));
        let fine = brush(q * vec2<f32>(1.0, 1.0 / STREAK_STRETCH), s, t * 0.5, 241u + seed);
        let coarse = brush(q * vec2<f32>(1.0, 1.0 / STREAK_STRETCH), 4.0 * s, t * 0.3, 307u + seed);
        n[i] = fine * wf + 0.7 * coarse * wc;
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

@fragment
fn fragment(in: WaterVertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let params = terrain.params;
    let render_xz = in.world_position.xz;
    let xz = to_local(params, render_xz);
    // Derivatives first, while every invocation of the quad is still running.
    let footprint = length(fwidth(render_xz));
    let pixel_dx = dpdx(render_xz);
    let pixel_dy = dpdy(render_xz);
    let w = water_at(params, xz);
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
    if depth <= -SWASH_MAX_AMPLITUDE_M || w.ribbon + 0.5 * bank_pixel_m < 0.0
        || (river && 2.0 * w.half_width < across_span_m(w.flow, pixel_dx, pixel_dy, footprint)) {
        discard;
    }
    // How much of the river look applies: all of it on a river, none on standing water, ramped
    // across the cell where a river meets a lake (`RIVER_SPEED_MPS`).
    let river_w = select(0.0, smoothstep(RIVER_SPEED_MPS.x, RIVER_SPEED_MPS.y, length(w.flow)), river);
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
    if flowing < 1.0 && depth < max(look.swash.z, look.deep.w) {
        let gradient = floor_gradient(params, xz);
        floor_slope_m = length(gradient);
        amplitude = swash_amplitude_m(floor_slope_m);
        if depth < look.swash.z {
            level = swash_level_at(params, xz, depth, gradient, floor_slope_m, amplitude, flowing, t);
        }
    }
    // The water's thickness over the floor; land wherever the floor is above the water level.
    let water = depth + level;
    if water <= 0.0 {
        discard;
    }

    // Normal: the curvature tilt (as the terrain's), a slow, faint ripple, and the waves: the
    // swell (the slope of the displaced height) and the long bands, calmed toward the shore and
    // faded where a wave shrinks below a couple of pixels.
    let rel = render_xz - params.camera.xz;
    var lake_tilt = vec2<f32>(0.0);
    if flowing < 1.0 {
        let w30 = octave_weight(footprint, 30.0);
        let w200 = octave_weight(footprint, 200.0);
        let ripple = vec2<f32>(
            brush(xz, 200.0, t * 0.05, 71u) * w200 + 0.5 * brush(xz, 30.0, t * 0.2, 73u) * w30,
            brush(xz, 200.0, t * 0.05, 79u) * w200 + 0.5 * brush(xz, 30.0, t * 0.2, 83u) * w30,
        ) * 0.04;
        var wave_slope = vec2<f32>(0.0);
        let calm = smoothstep(look.bands.z, look.bands.w, depth);
        if calm > 0.0 {
            for (var i = 0u; i < 3u; i++) {
                let w = look.waves[i];
                let a = look.swell.x * TAU / w.z * octave_weight(footprint, w.z);
                wave_slope += a * cos(wave_phase(w, xz, t)) * w.xy;
            }
            let band_patch = clamp(0.6 + brush(xz, look.bands.y, 0.0, 103u), 0.0, 1.0);
            for (var i = 3u; i < 6u; i++) {
                let w = look.waves[i];
                let a = look.bands.x * band_patch * octave_weight(footprint, w.z);
                wave_slope += a * cos(wave_phase(w, xz, t)) * w.xy;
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
    if flowing > 0.0 {
        let speed = length(flow);
        let rapid = rapid_from_speed(speed);
        let jitter = brush(xz, 400.0, 0.0, 139u);
        current = current_highlights(xz, flow, speed, footprint, t, jitter) * flowing * (1.0 - 0.65 * rapid);
        let weights = flow_phase_weights(t, jitter);
        let p = fract(t / look.flow.x + jitter);
        let q = fract(p + 0.5);
        let reach = flow * look.flow.x * (1.0 + look.flow.w * rapid);
        let x0 = xz - reach * p;
        let x1 = xz - reach * q;
        let s = look.flow.y;
        let ws = octave_weight(footprint, s);
        let wl = octave_weight(footprint, 4.0 * s);
        let r0 = vec2<f32>(
            brush(x0, s, 0.0, 151u) * ws + 0.6 * brush(x0, 4.0 * s, 0.0, 157u) * wl,
            brush(x0, s, 0.0, 163u) * ws + 0.6 * brush(x0, 4.0 * s, 0.0, 167u) * wl,
        );
        let r1 = vec2<f32>(
            brush(x1, s, 0.0, 151u) * ws + 0.6 * brush(x1, 4.0 * s, 0.0, 157u) * wl,
            brush(x1, s, 0.0, 163u) * ws + 0.6 * brush(x1, 4.0 * s, 0.0, 167u) * wl,
        );
        flow_tilt = (weights.x * r0 + weights.y * r1) * RIVER_RIPPLE_SLOPE
            * (1.0 + RAPID_NORMAL_GAIN * rapid) * flowing;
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
    }
    let tilt = rel / params.lattice.z + lake_tilt + flow_tilt;
    let normal = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));

    // Foam: a band where the water is less than FOAM_DEPTH_M thick, kept within FOAM_WIDTH_M of
    // the edge on gentle coasts (`foam_band_depth_m`), broken up by noise, faded to nothing
    // where its texture can't be resolved; and a thin line riding the swash's moving edge, where
    // the water is thinnest (`swash_line_depth_m`: a couple of metres or pixels wide).
    var shore_foam = 0.0;
    if flowing < 1.0 {
        let band_depth = clamp(look.swash.w * floor_slope_m, FOAM_MIN_DEPTH_M, look.deep.w);
        let line_width = max(SWASH_LINE_WIDTH_M, SWASH_LINE_PIXELS * footprint);
        let line_thickness = max(line_width * floor_slope_m, SWASH_LINE_MIN_DEPTH_M);
        let w25 = octave_weight(footprint, 25.0);
        if w25 > 0.0 && water < max(band_depth, line_thickness) {
            let band = 1.0 - smoothstep(0.075 * band_depth, band_depth, water);
            let line = 1.0 - smoothstep(0.0, line_thickness, water);
            let w6 = octave_weight(footprint, 6.0);
            let n = brush(xz, 25.0, t * 0.15, 89u) * w25 + 0.6 * brush(xz, 6.0, t * 0.3, 97u) * w6;
            shore_foam = max(
                smoothstep(0.45, 0.6, band * (0.8 + n)),
                smoothstep(0.5, 0.75, line * (0.9 + n)),
            ) * w25 * (1.0 - flowing);
        }
    }
    let foam = max(shore_foam, white);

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
    let own = mix(tidal, river_tint(water, length(w.flow)), river_w);
    let foam_colour = mix(vec3<f32>(0.85, 0.88, 0.86), WHITE_WATER, river_w);
    let albedo = mix(own, foam_colour, foam);
    pbr_input.material.base_color = vec4<f32>(albedo, 1.0) * pbr_input.material.base_color;
    pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.9, foam);
    var color = apply_pbr_lighting(pbr_input);

    // Schlick Fresnel toward the sky along the reflected ray (no foam reflection).
    let v = normalize(view.world_position - in.world_position.xyz);
    let cos_theta = clamp(dot(normal, v), 0.0, 1.0);
    let f0 = look.sky_zenith.w;
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - cos_theta, 5.0);
    let r = reflect(-v, normal);
    let sky = mix(look.sky_horizon.rgb, look.sky_zenith.rgb, 1.0 - pow(1.0 - clamp(r.y, 0.0, 1.0), 3.0));
    let sheen = water_sheen(water, plume + river_w * river_silt(length(w.flow)));
    let reflection = max(mix(fresnel, 1.0, current), sheen);
    color = vec4<f32>(mix(color.rgb, sky, reflection * (1.0 - foam)), 1.0);

    var out: FragmentOutput;
    pbr_input.world_position = vec4<f32>(fog_position(params, pbr_input.world_position.xyz), 1.0);
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
