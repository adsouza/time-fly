// The Fountains of Bellagio (landmarks/fountain.rs): each jet a ribbon turned to the viewer, each
// row of it the water that left the nozzle a while ago, thrown up and falling back. A show runs
// over and over: the oarsmen sway alone, waves run along the rows of small shooters, the tall
// ones join, the tallest fire over them, all of them together end it, and the lake rests. A play
// fountain's fan of jets runs all the while.

import bevy_pbr::render::mesh_functions::{get_world_from_local, mesh_position_local_to_world};
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import bevy_pbr::render::pbr_types::{pbr_input_new, STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::noise::gradient_noise2;

struct FountainLook {
    // For each kind of nozzle: x: how high it throws (m); y: its jet's half width at the foot (m);
    // z: how fast (m/s) the jet widens; w: how long its water is seen, in times of its climb.
    oarsman: vec4<f32>,
    mini: vec4<f32>,
    super_: vec4<f32>,
    extreme: vec4<f32>,
    fan: vec4<f32>,
    // rgb: white water in the sun; w: how long (s) a show and its rest take.
    water: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: FountainLook;

const GRAVITY: f32 = 9.81;
const TAU: f32 = 6.2831853;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    // xz: the way the jet sways.
    @location(1) sways: vec3<f32>,
    // x: the ribbon's side, -1 or 1; y: how far along the water's flight, 0 to 1.
    @location(2) along: vec2<f32>,
    // x: the kind of nozzle; y: how far along its row, 0 to 1.
    @location(3) whose: vec2<f32>,
}

struct Ribbon {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    // x: the ribbon's side; y: when (s) this water left the nozzle; z: the jet's own number;
    // w: how much of the pixel's width the jet fills.
    @location(1) water: vec4<f32>,
    // x: how thick the water still is; y: how broken up; z: half the ribbon's width (m).
    @location(2) state: vec3<f32>,
}

// 1 from `a` to `b` (s), rising and dying away over `soft`.
fn scene(t: f32, a: f32, b: f32, soft: f32) -> f32 {
    return smoothstep(a, a + soft, t) * (1.0 - smoothstep(b - soft, b, t));
}

// A shot `long` seconds long, fired at `at`.
fn shot(t: f32, at: f32, long: f32) -> f32 {
    return smoothstep(at, at + 0.12, t) * (1.0 - smoothstep(at + long, at + long + 0.25, t));
}

// What a nozzle does `t` seconds into the show. x: how high it throws, of its reach; y: how far
// (radians) it leans.
fn plays(kind: i32, order: f32, t: f32) -> vec2<f32> {
    if kind == 0 {
        // Oarsmen: a slow sway in twos and threes, then rowing hard, then crossed over the lake.
        let low = scene(t, 3.0, 34.0, 3.0) * (0.55 + 0.12 * sin(0.8 * t + TAU * order));
        let high = 0.85 * scene(t, 36.0, 66.0, 2.0) + 0.95 * scene(t, 82.0, 107.0, 1.5);
        let slow = 0.55 * sin(0.95 * t + 2.0 * TAU * order);
        let fast = 0.42 * sin(2.1 * t + 3.0 * TAU * order);
        return vec2<f32>(max(low, high), mix(slow, fast, smoothstep(34.0, 38.0, t)));
    }
    if kind == 1 {
        // Waves that run along the rows, then every other one by turns, then a wall.
        let wave = pow(0.5 + 0.5 * cos(TAU * (2.0 * order - t / 3.4)), 3.0);
        let back = pow(0.5 + 0.5 * cos(TAU * (3.0 * order + t / 2.6)), 3.0);
        let turns = smoothstep(-0.25, 0.25, sin(TAU * (12.0 * order)) * sin(TAU * t / 2.2));
        let wall = 0.72 + 0.28 * cos(TAU * (t / 1.9 - 5.0 * order));
        return vec2<f32>(max(max(0.9 * wave * scene(t, 16.0, 40.0, 2.0), 0.95 * max(wave, back) * scene(t, 41.0, 60.0, 1.5)), max(0.6 * turns * scene(t, 61.0, 82.0, 1.0), wall * scene(t, 86.0, 109.0, 1.0))), 0.0);
    }
    if kind == 2 {
        // The tall ones breathe round their rings, then beat together.
        let ring = pow(0.5 + 0.5 * cos(TAU * (order - t / 5.0)), 2.0);
        let beat = pow(max(sin(TAU * t / 3.8), 0.0), 2.0);
        return vec2<f32>(max(0.75 * ring * scene(t, 44.0, 72.0, 2.0), max(0.9 * beat * scene(t, 72.0, 88.0, 1.0), (0.82 + 0.18 * beat) * scene(t, 94.0, 110.0, 0.8))), 0.0);
    }
    if kind == 4 {
        // A play fountain's fan: the outer holes lean the furthest, the mains tremble a little.
        return vec2<f32>(0.9 + 0.1 * sin(2.3 * t + 40.0 * order), 0.62 * order);
    }
    // The tallest: one after another across the lake, back again, then all at once.
    let out = shot(t, 64.0 + 9.0 * order, 0.7);
    let home = shot(t, 77.0 + 7.0 * (1.0 - order), 0.7);
    let all = max(shot(t, 90.0, 0.9), max(shot(t, 98.0, 0.9), shot(t, 106.0, 1.6)));
    return vec2<f32>(max(max(out, home), all), 0.0);
}

@vertex
fn vertex(v: Vertex) -> Ribbon {
    let kind = i32(v.whose.x + 0.5);
    var nozzle = look.oarsman;
    if kind == 1 {
        nozzle = look.mini;
    } else if kind == 2 {
        nozzle = look.super_;
    } else if kind == 3 {
        nozzle = look.extreme;
    } else if kind == 4 {
        nozzle = look.fan;
    }
    let reach = nozzle.x;
    let foot = vec3<f32>(v.position.x, v.position.y - reach * v.along.y, v.position.z);
    let fastest = sqrt(2.0 * GRAVITY * reach);
    let age = v.along.y * nozzle.w * fastest / GRAVITY;
    let own = fract(sin(dot(foot.xz, vec2<f32>(12.9898, 78.233))) * 43758.547);

    let clock = globals.time + 0.06 * own;
    let left = clock - age;
    // Before the show began is the end of the last one.
    let play = plays(kind, v.whose.y, fract(left / look.water.w + 1.0) * look.water.w);
    let strong = max(play.x, 0.0);
    let speed = fastest * sqrt(strong);
    let push = speed * vec2<f32>(sin(play.y), cos(play.y));
    // The air holds falling water back.
    let rise = push.y / GRAVITY;
    let falls = max(age - rise, 0.0);
    let height = 0.5 * push.y * rise - 0.5 * GRAVITY * (rise - min(age, rise)) * (rise - min(age, rise))
        - 0.5 * GRAVITY * falls * falls / (1.0 + 0.25 * falls);
    let drift = push.x * age / (1.0 + 0.06 * age);
    let local = foot + vec3<f32>(v.sways.x * drift, max(height, 0.0), v.sways.z * drift);

    let world_from_local = get_world_from_local(v.instance);
    var world = mesh_position_local_to_world(world_from_local, vec4<f32>(local, 1.0)).xyz;
    let flies = vec3<f32>(v.sways.x * push.x, push.y - GRAVITY * age, v.sways.z * push.x);
    // A jet's own line, never quite level so that its turn at the top keeps its width.
    let line = normalize((world_from_local * vec4<f32>(flies.x, max(abs(flies.y), 0.35 * fastest * 0.3), flies.z, 0.0)).xyz + vec3<f32>(0.0, 1e-3, 0.0));
    let ray = view.world_position - world;
    let range = length(ray);
    let side = normalize(cross(line, ray / max(range, 1e-3)) + vec3<f32>(1e-5, 0.0, 0.0));
    let wide = nozzle.y + nozzle.z * age;
    // A jet thinner than a pixel is drawn a pixel wide, and as much fainter.
    let pixel = 2.0 * range / (view.clip_from_view[1][1] * view.viewport.w);
    let drawn = max(wide, 0.6 * pixel);
    world += side * (v.along.x * drawn);

    var out: Ribbon;
    out.position = position_world_to_clip(world);
    out.world = world;
    out.water = vec4<f32>(v.along.x, left, 97.0 * own, wide / drawn);
    let under = step(0.0, height);
    let thick = smoothstep(0.012, 0.10, strong) * under * (1.0 - smoothstep(0.55, 1.0, v.along.y));
    // Water breaks into drops as it slows at the top of its flight, and on its way down.
    let crest = height / max(0.5 * push.y * rise, 0.01);
    let broken = max(smoothstep(0.0, 0.7, v.along.y), smoothstep(0.35, 1.0, crest));
    out.state = vec3<f32>(thick, broken, wide);
    return out;
}

@fragment
fn fragment(in: Ribbon) -> @location(0) vec4<f32> {
    // Clots of water that ride up with the jet, finer across than along.
    let across = in.water.x * in.state.z;
    let q = vec2<f32>(across / 0.45 + in.water.z, in.water.y * 9.0);
    let r = vec2<f32>(across / 1.3 - in.water.z, in.water.y * 3.1);
    let blur = max(fwidth(q.x), fwidth(q.y));
    let fine = gradient_noise2(vec2<i32>(floor(q)), fract(q), 17u) * (1.0 - smoothstep(0.5, 1.6, blur));
    let wide = gradient_noise2(vec2<i32>(floor(r)), fract(r), 29u) * (1.0 - smoothstep(0.5, 1.6, 0.34 * blur));
    let clots = 0.75 * fine + 0.75 * wide;
    let edge = 1.0 - in.water.x * in.water.x;
    // Solid at the foot, a spray of drops where it breaks up.
    let body = smoothstep(0.0, 0.9, edge) * mix(0.62, 0.11, in.state.y);
    let alpha = clamp(body * (1.0 + mix(0.6, 2.2, in.state.y) * clots), 0.0, 0.9) * in.state.x * in.water.w;

    var lit = pbr_input_new();
    lit.frag_coord = in.position;
    lit.world_position = vec4<f32>(in.world, 1.0);
    lit.material.flags = STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    // The thinner the water, the more of the sky's blue comes through it.
    let dense = clamp(0.55 + 0.6 * clots + 0.25 * edge - 0.2 * in.state.y, 0.0, 1.0);
    let white = look.water.rgb * mix(vec3<f32>(0.60, 0.69, 0.78), vec3<f32>(1.0), dense);
    return main_pass_post_lighting_processing(lit, vec4<f32>(white, alpha));
}
