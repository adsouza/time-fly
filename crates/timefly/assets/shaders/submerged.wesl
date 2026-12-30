// What lies, grows and swims under water (`underwater/submerged.rs`): the plain painted surface,
// under the net of light the ripples cast. What is soft gives way to the water: a vertex sways by
// up to as many metres as its colour's alpha falls short of 1 (`Shapes::push`). A fish has scales
// that shimmer where its colour's alpha is over 1 (`scaly`). An eel bends in waves (`Wave`), and a
// manta ray beats its wings (`Flap`). Where the alpha is 3 and more it is a light (`Glow`): a firefly
// squid's, or a comb jelly's comb. At 5 and more it is the haze round one.

import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::forward_io::Vertex;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_types;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::{caustics, daylight_share};

struct SubmergedLook {
    // x: the least light a surface shows, over the full sun's (`BOULDER_SHADE_FLOOR`); y: how much
    // of the net of light it takes; z: a fish's scales to the metre; w: how much they shimmer.
    light: vec4<f32>,
    // What bends as it swims (`Wave`): how far (m) its tail swings, its length (m), how many
    // ripples stand along it and how many pass a second. All 0 for what doesn't.
    wave: vec4<f32>,
    // What beats its wings (`Flap`): how far (m) their tips go, how long they are (m), how far
    // (radians) the tips lag and how many beats there are a second. All 0 for what doesn't.
    flap: vec4<f32>,
    // What shines of itself (`Glow`): the light its lights always give, how much its combs split
    // the daylight, the light of their flash, and how clear its body is. All 0 for what doesn't.
    glow: vec4<f32>,
    // x: the least light a surface shows where it faces the eye, in the same measure; yz: how far
    // the current has carried the water past the ground (m, x and z), for what sways in it.
    facing: vec4<f32>,
}

struct SubmergedVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    // Where on the body it is, as it was modelled (`+x` ahead, `+y` up)...
    @location(3) local: vec2<f32>,
    // ...the way the body's `+x` points, and how much of its shimmer it has there.
    @location(4) ahead: vec3<f32>,
    @location(5) shimmer: f32,
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    @location(6) @interpolate(flat) instance_index: u32,
    // When it last flashed, by `globals.time`; 0 for never.
    @location(7) @interpolate(flat) flashed: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: SubmergedLook;

// Where the water has carried a soft thing at `p` (render space), -1 to 1 along x and z: a slow
// swell that passes over the bed, and a quicker flutter of each leaf's own. `p` runs with the
// current, so a fast river whips them.
fn sway(p: vec3<f32>, t: f32) -> vec2<f32> {
    let swell = sin(0.9 * t - 0.42 * p.x - 0.27 * p.z);
    let across = sin(0.63 * t + 0.31 * p.x - 0.36 * p.z + 1.7);
    let flutter = sin(2.6 * t + 5.1 * p.x + 4.3 * p.z - 3.2 * p.y);
    return vec2<f32>(0.7 * swell + 0.16 * flutter, 0.5 * across + 0.16 * flutter);
}

// How far to its side (m) an eel's body is at `t` along it, 0 the snout and 1 the tail, and how
// fast that changes with `t`. `give` is how far a fin's edge ripples there.
fn swing(t: f32, give: f32, time: f32) -> vec2<f32> {
    let body = 6.2831853 * (1.1 * t - 0.22 * look.wave.w * time);
    let ripple = 6.2831853 * (look.wave.z * t - look.wave.w * time);
    let far = look.wave.x * (0.12 + 0.88 * t * t);
    return vec2<f32>(
        far * sin(body) + give * sin(ripple),
        6.2831853 * (1.1 * far * cos(body) + look.wave.z * give * cos(ripple)),
    );
}

// How high (m) a wing is at `z` along it, and how fast that changes with `z`. The body sinks a
// little as the wings go up. `phase` sets one animal apart from the next.
fn beat(z: f32, phase: f32, time: f32) -> vec2<f32> {
    let t = abs(z) / look.flap.y;
    let turn = 6.2831853 * look.flap.w * time + phase - look.flap.z * t;
    let far = look.flap.x * (t * t - 0.10);
    let steep = look.flap.x * 2.0 * t * sin(turn) - far * look.flap.z * cos(turn);
    return vec2<f32>(far * sin(turn), sign(z) * steep / look.flap.y);
}

@vertex
fn vertex(in: Vertex) -> SubmergedVertexOutput {
    var out: SubmergedVertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(in.instance_index);
    let give = max(1.0 - in.color.a, 0.0);
    let bends = look.wave.y > 0.0;
    var position = in.position;
    var normal = in.normal;
    if bends {
        let bend = swing(0.5 - position.x / look.wave.y, give, globals.time);
        position.z += bend.x;
        // The skin leans with the bend.
        normal = normalize(normal + vec3<f32>(normal.z * bend.y / look.wave.y, 0.0, 0.0));
    }
    if look.flap.y > 0.0 {
        let middle = world_from_local[3];
        let wing = beat(position.z, 0.25 * (middle.x + middle.z), globals.time);
        position.y += wing.x;
        normal = normalize(normal - vec3<f32>(0.0, 0.0, normal.y * wing.y));
    }
    var world = mesh_functions::mesh_position_local_to_world(
        world_from_local, vec4<f32>(position, 1.0),
    );
    if give > 0.0 && !bends {
        let at = world.xyz - vec3<f32>(look.facing.y, 0.0, look.facing.z);
        let moved = give * sway(at, globals.time);
        world.x += moved.x;
        world.z += moved.y;
        // A leaf bows as it leans.
        world.y -= 0.3 * dot(moved, moved);
    }
    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(normal, in.instance_index);
    out.color = vec4<f32>(in.color.rgb, 1.0);
    out.local = in.position.xy;
    out.ahead = world_from_local[0].xyz;
    out.shimmer = max(in.color.a - 1.0, 0.0);
    out.flashed = bitcast<f32>(mesh_functions::get_tag(in.instance_index));
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = in.instance_index;
    return out;
}

// How far a scale reaches from its middle, in scales. They stand in columns half a scale apart, each
// half a scale higher or lower than the last.
const SCALE_REACH: f32 = 0.72;

// The middle of the scale of `column` that is level with `q` (both in scales, x ahead, y up).
fn scale_middle(column: f32, q: vec2<f32>) -> vec2<f32> {
    let lift = 0.5 * (column - 2.0 * floor(0.5 * column));
    return vec2<f32>(0.5 * column, floor(q.y - lift) + lift + 0.5);
}

// The middle of the scale seen at `q`: each lies over the ones behind it, so it is the foremost of
// those that reach so far. The column just ahead always does.
fn scale_over(q: vec2<f32>) -> vec2<f32> {
    let column = floor(2.0 * q.x);
    let foremost = scale_middle(column + 2.0, q);
    if distance(foremost, q) < SCALE_REACH {
        return foremost;
    }
    return scale_middle(column + 1.0, q);
}

// The colour thin layers throw back, which goes from teal through green, gold and pink to violet as
// `turn` goes from 0 (seen straight on) to 1 (from the side).
fn film(turn: f32) -> vec3<f32> {
    let hue = cos(6.2831853 * (0.55 + 0.8 * turn + vec3<f32>(0.0, 0.33, 0.67)));
    return 0.60 + 0.27 * hue;
}

// Gives a fish its scales: rows of small plates, each tilted a little its own way, that mirror the
// light from above in colours that change as the fish turns. `size` is how many scales a pixel
// spans; from where they can't be told apart only the sheen is left.
fn scaled(
    lit: pbr_types::PbrInput, q: vec2<f32>, size: f32, ahead: vec3<f32>, shimmer: f32,
) -> pbr_types::PbrInput {
    var fish = lit;
    // The fins shimmer too, less, and have none.
    let flank = 1.0 - smoothstep(0.75, 0.95, abs(lit.N.y));
    let plain = 1.0 - smoothstep(0.12, 0.35, size);
    let shown = plain * flank * step(0.7, shimmer);
    let middle = scale_over(q);
    let own = fract(sin(vec2<f32>(
        dot(middle, vec2<f32>(12.99, 78.23)), dot(middle, vec2<f32>(39.35, 11.14)),
    )) * 4375.85) - 0.5;
    let along = normalize(ahead - lit.N * dot(ahead, lit.N) + vec3<f32>(1e-5, 0.0, 0.0));
    var up = cross(lit.N, along);
    up *= select(-1.0, 1.0, up.y >= 0.0);
    // Its face bulges about the middle of the part that shows.
    let bulge = 0.55 * (q - middle + vec2<f32>(0.45, 0.0)) + 0.30 * own;
    fish.N = normalize(lit.N + shown * (along * bulge.x + up * bulge.y));
    let turn = 1.0 - clamp(dot(fish.N, lit.V), 0.0, 1.0);
    let above = smoothstep(-0.3, 0.9, reflect(-lit.V, fish.N).y);
    let paint = lit.material.base_color.rgb;
    let most = max(max(paint.r, paint.g), paint.b);
    // Dark bars and spots stay dark, and the fish keeps a tinge of its own colour.
    let share = look.light.w * shimmer * (0.30 + 0.60 * above)
        * mix(0.35, 1.0, smoothstep(0.03, 0.22, most));
    let tinge = mix(vec3<f32>(1.0), paint / max(most, 0.01), 0.3);
    let rim = smoothstep(0.52, SCALE_REACH, distance(q, middle));
    let shine = film(turn + 0.25 * shown * own.x) * tinge;
    fish.material.base_color = vec4<f32>(
        mix(paint, shine, share) * (1.0 - 0.28 * shown * rim), lit.material.base_color.a,
    );
    fish.material.perceptual_roughness =
        mix(lit.material.perceptual_roughness, 0.28, look.light.w * shimmer);
    fish.material.metallic = 0.3 * share;
    return fish;
}

// The colours a comb's beating hairs split the light into, `along` it: bands that run down it, each
// from violet to red.
fn comb_bands(along: f32, turn: f32) -> vec3<f32> {
    let run = 2.3 * along - 0.55 * globals.time + 0.6 * turn;
    let hue = 0.5 + 0.5 * cos(6.2831853 * (run + vec3<f32>(0.0, 0.33, 0.67)));
    let band = 0.5 + 0.5 * cos(6.2831853 * (2.0 * run + 0.25));
    return mix(vec3<f32>(0.55, 0.60, 0.64), hue * hue, 0.25 + 0.55 * band);
}

// How bright a comb is `along` it in its flash, which runs down it and dies away behind.
fn comb_flash(along: f32, flashed: f32) -> f32 {
    let since = globals.time - flashed - 0.45 * along;
    if flashed <= 0.0 || since < 0.0 || since > 4.0 {
        return 0.0;
    }
    return smoothstep(0.0, 0.06, since) * exp(-2.6 * since);
}

@fragment
fn fragment(
    in: SubmergedVertexOutput, @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var surface: VertexOutput;
    surface.position = in.position;
    surface.world_position = in.world_position;
    surface.world_normal = in.world_normal;
    surface.color = in.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    surface.instance_index = in.instance_index;
    var pbr_input = pbr_input_from_standard_material(surface, is_front);
    let q = in.local * look.light.z;
    let steps = fwidth(q);
    if in.shimmer * look.light.w > 0.0 {
        pbr_input = scaled(pbr_input, q, max(steps.x, steps.y), in.ahead, in.shimmer);
    }
    if in.shimmer >= 4.0 {
        // A ball of lit haze: thickest in the middle, nothing at its rim or on its far side.
        let facing = clamp(dot(normalize(in.world_normal), pbr_input.V), 0.0, 1.0);
        let soft = facing * facing;
        let thick = (in.shimmer - 4.0) * soft * soft * soft;
        let light = pbr_input.material.base_color.rgb * look.glow.x;
        var haze: FragmentOutput;
        haze.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(light, thick));
        return haze;
    }
    // A light's place along it, below 0 for what is none.
    let along = in.shimmer - 2.0;
    let turn = 1.0 - abs(dot(pbr_input.N, pbr_input.V));
    var shine = vec3<f32>(0.0);
    if along >= 0.0 {
        let paint = pbr_input.material.base_color.rgb;
        let flash = comb_flash(along, in.flashed);
        // Its flash outshines the daylight on it.
        let bands = comb_bands(along, turn) * (1.0 - 0.9 * flash);
        pbr_input.material.base_color = vec4<f32>(mix(paint, bands, look.glow.y), 1.0);
        // The squid's sparks flicker, each group in its own time.
        let flicker = 0.80 + 0.20 * sin(3.1 * globals.time + 9.0 * along + 2.0 * in.ahead.x);
        shine = paint * look.glow.x * flicker
            + vec3<f32>(0.0, 0.85, 0.55) * look.glow.z * flash;
    } else if look.glow.w > 0.0 {
        // A clear body shows most at its rim.
        pbr_input.material.base_color.a = 1.0 - look.glow.w * (1.0 - 0.7 * turn * turn);
    } else {
        // The sparks under a squid light its belly.
        shine = vec3<f32>(0.0, 0.10, 0.34) * look.glow.x * smoothstep(-0.1, 1.0, -pbr_input.N.y);
    }
    let albedo = pbr_input.material.base_color.rgb;
    var color = apply_pbr_lighting(pbr_input);
    let net = mix(1.0, caustics(in.world_position.xyz, pbr_input.N), look.light.y);
    let toward = abs(dot(normalize(pbr_input.N), pbr_input.V));
    let least = max(look.light.x, look.facing.x * toward);
    color = vec4<f32>(
        max(color.rgb * net, albedo * least * daylight_share()) + shine, color.a,
    );
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, color);
    return out;
}
