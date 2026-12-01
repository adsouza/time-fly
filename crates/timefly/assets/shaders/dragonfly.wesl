// The dragonfly (M3 design §5.1, M4 Task 12): a vertex stage that flaps the wings, and a fragment
// stage that draws the wings' veins, lights the fly through Bevy's StandardMaterial PBR path (the
// scene's sun and ambient light; the material turns fog off) and adds a subtle rim light, so the
// fly's outline reads over dark forest: the rim colour × strength × (1 − N·V)^power, on the body
// and the wings alike.
//
// The wings flap about their hinge line (parallel to the body axis, the model's z, at
// `look.flap.w` above it) by sin(2π × phase) × amplitude, mirrored between the right (x > 0) and
// left wings. The phase steps a fixed part of a cycle every frame (`look.flap.x`, 0.4: creature's
// `FLAP_CYCLES_PER_FRAME` and `flap_phase`), so the stroke sweeps from one side to the other each
// frame at any frame rate. A beat in time aliased instead: 25 Hz sampled at the frame rate read as
// about 1 Hz at 26 fps, 5 Hz at 30, and held still at 50. The hind pair (wing 2) lags the fore
// pair (wing 1) by `look.flap.z` cycles (`HIND_WING_PHASE`, `wing_flap_phase`), and each wing's
// alpha falls with its stroke's speed, a blur mid-stroke (`wing_alpha`).

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};

const TAU: f32 = 6.283185307179586;

struct DragonflyLook {
    // x: the flap's step (cycles per frame); y: flap amplitude (radians); z: the hind pair's lag
    // (cycles); w: the wings' hinge height (model units).
    flap: vec4<f32>,
    // rgb: rim colour (linear); w: rim strength.
    rim: vec4<f32>,
    // x: rim power.
    rim_shape: vec4<f32>,
    // x: the blurred over the resting wing alpha; z: the veins' opacity over the membrane's.
    wing: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: DragonflyLook;

struct DragonflyVertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // On a wing: u from the root to the tip, v from the leading edge to the trailing one. On the
    // body: (-1, -1), outside the wings' square.
    @location(2) uv: vec2<f32>,
    @location(5) color: vec4<f32>,
    // 0 on the body, 1 on a fore wing, 2 on a hind wing.
    @location(8) wing: f32,
}

// The flap's phase (cycles) on this frame. The frame count wraps every 1000 frames, a whole number
// of cycles at 0.4 a frame (creature's `FLAP_WRAP_FRAMES`), so `f32` keeps the phase exact.
fn flap_phase() -> f32 {
    return fract(f32(globals.frame_count % 1000u) * look.flap.x);
}

// Rotates `v` about the z axis by `angle`.
fn about_z(v: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(v.x * c - v.y * s, v.x * s + v.y * c, v.z);
}

@vertex
fn vertex(v: DragonflyVertex) -> VertexOutput {
    let on_wing = select(0.0, 1.0, v.wing > 0.5);
    let lag = select(0.0, look.flap.z, v.wing > 1.5);
    let phase = fract(flap_phase() - lag);
    // Positive angles raise the right wing; the left wing mirrors it, so both rise together.
    let side = select(-1.0, 1.0, v.position.x >= 0.0);
    let angle = sin(TAU * phase) * look.flap.y * on_wing * side;
    let hinge = vec3<f32>(0.0, look.flap.w, 0.0);
    let position = about_z(v.position - hinge, angle) + hinge;
    let normal = about_z(v.normal, angle);
    // The stroke's speed, 0 where it turns at either end and 1 mid-stroke: the wing blurs.
    let speed = abs(cos(TAU * phase)) * on_wing;

    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(v.instance_index);
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(position, 1.0),
    );
    out.position = position_world_to_clip(out.world_position.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(normal, v.instance_index);
    @if(VERTEX_UVS_A)
    out.uv = v.uv;
    @if(VERTEX_COLORS)
    out.color = vec4<f32>(v.color.rgb, v.color.a * mix(1.0, look.wing.x, speed));
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = v.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        v.instance_index,
        world_from_local[3],
    );
    return out;
}

// How much of a pixel a line covers, `d` from its centre line, `half_width` wide each side, with
// `aa` the pixel's footprint in the same units. A line thinner than a pixel is drawn a pixel wide
// and faded by how much thinner it is, so far-off veins average to a faint tint instead of
// breaking into crawling dashes.
fn line_cover(d: f32, half_width: f32, aa: f32) -> f32 {
    let drawn = max(half_width, 0.5 * aa);
    return clamp((drawn - d) / aa + 0.5, 0.0, 1.0) * (half_width / drawn);
}

// How much of a pixel the box [lo, hi] covers at `x`, with `aa` the pixel's footprint.
fn box_cover(x: f32, lo: f32, hi: f32, aa: f32) -> f32 {
    return clamp((x - lo) / aa + 0.5, 0.0, 1.0) * clamp((hi - x) / aa + 0.5, 0.0, 1.0);
}

// A wing's veins at `uv` (u from the root to the tip, v from the leading edge to the trailing
// one), 0 to 1: a thick costa along the leading edge, five longitudinal veins converging toward
// the tip, the trailing margin, cross veins between them in staggered rows (finer toward the
// leading edge, as the cells there are), and the dark pterostigma near the tip of the leading
// edge. Outside [0, 1]² (the body) there are none. Cross veins closer than a few pixels fade to
// their average, so a small wing reads as a lightly tinted membrane.
fn wing_veins(uv: vec2<f32>) -> f32 {
    // The derivatives first, in uniform control flow.
    let footprint = max(fwidth(uv), vec2<f32>(1e-6));
    let du = footprint.x;
    let dv = footprint.y;
    let inside = select(0.0, 1.0, all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0)));
    let u = uv.x;
    let v = uv.y;
    // The longitudinal veins close up toward the leading edge near the tip.
    let k = mix(1.0, 0.75, u);
    var cover = line_cover(v, 0.03, dv);
    cover = max(cover, line_cover(abs(v - 0.09 * k), 0.010, dv));
    cover = max(cover, line_cover(abs(v - 0.20 * k), 0.012, dv));
    cover = max(cover, line_cover(abs(v - 0.38 * k), 0.010, dv));
    cover = max(cover, line_cover(abs(v - 0.58 * k), 0.010, dv));
    cover = max(cover, line_cover(abs(v - 0.80 * k), 0.008, dv));
    cover = max(cover, line_cover(1.0 - v, 0.012, dv));
    // Which band between longitudinal veins `v` lies in, for the cross veins' rows.
    let band = step(0.09 * k, v) + step(0.20 * k, v) + step(0.38 * k, v) + step(0.58 * k, v)
        + step(0.80 * k, v);
    // Each band's rows have their own spacing (finer toward the leading edge), offset and slant,
    // leaning one way then the other, so the cells never line up into a brick wall. Fainter and
    // finer than the longitudinal veins.
    let spacing = 0.020 + 0.006 * band + 0.005 * fract(band * 0.618);
    let slant = select(0.12, -0.09, fract(band * 0.5) > 0.25);
    let cells = (u + slant * v) / spacing + 0.37 * band;
    let d_cross = abs(cells - round(cells)) * spacing;
    let half_cross = 0.0016;
    let aa_cross = du + abs(slant) * dv;
    let rungs = 0.6 * line_cover(d_cross, half_cross, aa_cross);
    // Fade to the average once the rows are under six pixels apart.
    let rows_px = spacing / aa_cross;
    let rungs_seen = mix(1.2 * half_cross / spacing, rungs, smoothstep(3.0, 6.0, rows_px));
    cover = max(cover, rungs_seen);
    // The pterostigma: a dark cell on the leading edge near the tip.
    cover = max(cover, box_cover(u, 0.78, 0.87, du) * box_cover(v, -1.0, 0.14 * k, dv));
    return cover * inside;
}

// The veins' colour (linear): a dark brown.
const VEIN_COLOR: vec3<f32> = vec3<f32>(0.035, 0.025, 0.015);

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    // N faces the viewer on both sides of a double-sided wing (Bevy flips it for back faces).
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    // The veins, into the base colour before the lighting so they are lit as the membrane is,
    // and more opaque than it (the blur thins them with it).
    var uv = vec2<f32>(-1.0);
    @if(VERTEX_UVS_A)
    uv = in.uv;
    let vein = wing_veins(uv);
    let base = pbr_input.material.base_color;
    pbr_input.material.base_color = vec4<f32>(
        mix(base.rgb, VEIN_COLOR, vein),
        mix(base.a, min(base.a * look.wing.z, 1.0), vein),
    );
    var color = apply_pbr_lighting(pbr_input);
    let facing = clamp(dot(pbr_input.N, pbr_input.V), 0.0, 1.0);
    let rim = pow(1.0 - facing, look.rim_shape.x) * look.rim.w;
    color = vec4<f32>(color.rgb + look.rim.rgb * rim, color.a);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
