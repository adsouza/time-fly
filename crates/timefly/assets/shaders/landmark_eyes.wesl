// The purple eye that beckons the fly into a building it may enter, and the arrow bouncing
// beneath it, a solid one that points up and forward (landmarks/eyes.rs): two billboards of a
// steady size on screen, turned to the viewer. The mesh's tag says how strongly each shows. A mine
// has a black spade for its eye, and the arrow bounces over it, pointing down. A canal to dive into
// has a blue eye, and its arrow points down at the water. Over a famous wreck a tiny ship floats, over
// sculpture on the bed a tiny statue stands, and the arrow bounces over it, pointing down. Over a
// subway stair hangs a train on a plate, and the arrow bounces beneath it, pointing down the stair;
// in the open door of a train the first arrow stands alone, as large as life.

import bevy_pbr::render::mesh_functions::{get_world_from_local, get_tag};
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::ship::draw_ship;
import package::spade::draw_spade;
import package::statue::draw_statue;
import package::train::draw_train;

struct EyeLook {
    // x: the eye's half width (logical pixels at 720 lines) from afar, and y: near by; z: the
    // distances (m) where it starts to grow, and w: where it has grown.
    size: vec4<f32>,
    // x: the arrow's bounces a second; y: its turns through the spectrum a second; z: how
    // strongly both show, whatever their tags; w: unused.
    pace: vec4<f32>,
    // As `size`, for the train over a subway stair.
    train: vec4<f32>,
}

// Half the width (m) of the arrow in a train's door, and the most it takes (logical pixels at 720
// lines) as the viewer comes up to it.
const DOOR_ARROW_M: f32 = 0.3;
const DOOR_ARROW_PX: f32 = 56.0;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> look: EyeLook;

struct Vertex {
    @builtin(instance_index) instance: u32,
    // xy: the billboard's corner, -1 to 1; z: 0 for the eye, 1 for its arrow.
    @location(0) corner: vec3<f32>,
}

struct Billboard {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) @interpolate(flat) arrow: f32,
    @location(2) @interpolate(flat) shows: f32,
    // 1 for a mine's spade and its arrow, 0 for an eye and its own.
    @location(3) @interpolate(flat) spade: f32,
    // 1 for the eye over a canal and its arrow.
    @location(4) @interpolate(flat) water: f32,
    // 1 for a wreck's ship and its arrow.
    @location(5) @interpolate(flat) ship: f32,
    // 1 for the statue over sculpture and its arrow.
    @location(6) @interpolate(flat) statue: f32,
    // 1 for the train over a subway stair and its arrow.
    @location(7) @interpolate(flat) train: f32,
}

@vertex
fn vertex(v: Vertex) -> Billboard {
    let tag = get_tag(v.instance);
    let eye_shows = f32(tag & 255u) / 255.0;
    let arrow_shows = f32((tag >> 8u) & 255u) / 255.0;
    let spade = f32((tag >> 16u) & 1u);
    let water = f32((tag >> 17u) & 1u);
    let ship = f32((tag >> 18u) & 1u);
    let statue = f32((tag >> 19u) & 1u);
    let train = f32((tag >> 20u) & 1u);
    let door = f32((tag >> 21u) & 1u);
    let is_arrow = v.corner.z > 0.5;
    // An arrow in a door has nothing over it.
    let shows = look.pace.z * select(eye_shows * (1.0 - door), eye_shows * arrow_shows, is_arrow);
    if shows <= 0.002 {
        return Billboard(vec4<f32>(0.0, 0.0, -1.0, 1.0), v.corner.xy, v.corner.z, 0.0, spade, water, ship, statue, train);
    }
    var p = get_world_from_local(v.instance)[3].xyz;
    let range_m = distance(p, view.world_position);
    // A little toward the viewer, clear of the wall it hangs before.
    p = mix(p, view.world_position, 0.008);
    let clip = position_world_to_clip(p);

    let size = mix(look.size, look.train, train);
    let grown = 1.0 - smoothstep(size.w, size.z, range_m);
    let viewport = view.viewport.zw;
    let pixel = min(viewport.x, viewport.y) / 720.0;
    // An arrow in a door is part of the scene, and its size the scene's.
    let lifelike = DOOR_ARROW_M * view.clip_from_view[1][1] * 0.5 * viewport.y / max(clip.w, 0.01);
    let radius = mix(
        mix(size.x, size.y, grown) * pixel,
        min(lifelike, DOOR_ARROW_PX * pixel),
        door,
    );
    // The eye rises as its arrow comes, to leave it room above the ground. A spade stands on its
    // tip, and its arrow comes over it.
    // An arrow over water stands on its tip.
    // A ship floats, its waterline on the sea. A statue stands on its block. A train is taller than
    // an eye, and hangs higher.
    let over = max(max(spade, statue), ship);
    let lift = mix(2.35 * arrow_shows, mix(1.0, 0.56, ship), over) + 1.2 * water + 1.65 * train;
    var offset = v.corner.xy * radius + vec2<f32>(0.0, radius * lift);
    if is_arrow {
        // Falling and rebounding, like a ball: quick at the foot, slow at the top, just short
        // of the eye, or of the spade's grip, the ship's funnels or the statue's hands.
        let bounce = abs(sin(3.14159265 * globals.time * look.pace.x));
        let foot = mix(-2.35 - 0.5 * train, mix(2.2, 1.85, ship), over);
        let high = mix(lift + foot + 0.7 * bounce, 0.6 * bounce - 0.3, door);
        offset = v.corner.xy * radius * 1.1 + vec2<f32>(0.0, radius * high);
    }
    let at = clip.xy + 2.0 * clip.w * offset / viewport;
    return Billboard(vec4<f32>(at, clip.zw), v.corner.xy, v.corner.z, shows, spade, water, ship, statue, train);
}

// A colour of the spectrum, `turn` of the way round it (linear).
fn spectrum(turn: f32) -> vec3<f32> {
    let k = fract(vec3<f32>(turn) + vec3<f32>(0.0, 2.0 / 3.0, 1.0 / 3.0));
    let s = clamp(abs(k * 6.0 - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
    return s * s;
}

// Below 0 inside the almond of an open eye, whose corners are at x = -1 and 1.
fn almond(p: vec2<f32>) -> f32 {
    // Two arcs of radius 1.25 meeting at the corners.
    let drop = 0.75;
    return length(vec2<f32>(p.x, abs(p.y) + drop)) - 1.25;
}

// Below 0 inside the outline of an arrow pointing up, its tip at y = 0.95.
fn arrow_outline(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(abs(p.x), -p.y);
    let head = max((q.x - (q.y + 0.95)) * 0.70710678, q.y + 0.1);
    // The shaft runs well into the head, so that no edge is drawn where they join.
    let shaft = max(q.x - 0.32, max(q.y - 0.9, -q.y - 0.5));
    return min(head, shaft);
}

// How far the arrow leans forward, away from the viewer (sine and cosine of 38 degrees), its half
// thickness, and how far off it is seen from: the nearer, the more its tip recedes.
const LEAN: vec2<f32> = vec2<f32>(0.6157, 0.7880);
const ARROW_HALF: f32 = 0.2;
const SEEN_FROM: f32 = 4.0;

// The distance to the solid arrow from `p`: x right, y up, z away from the viewer.
fn arrow(p: vec3<f32>) -> f32 {
    let along = LEAN.y * p.y + LEAN.x * p.z;
    let across = LEAN.y * p.z - LEAN.x * p.y;
    let d = vec2<f32>(arrow_outline(vec2<f32>(p.x, along)), abs(across) - ARROW_HALF);
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}

// The arrow at `corner` of its billboard, whose pixels are `px` across. rgb: its colour, `hue` in
// the light and edged dark; a: how much of the pixel it covers. `up` is 1 for an arrow that points
// up and -1 for one that points down.
fn draw_arrow(corner: vec2<f32>, px: f32, border: f32, hue: vec3<f32>, up: f32) -> vec4<f32> {
    let viewer = vec3<f32>(0.0, 0.0, -SEEN_FROM);
    // The billboard is a little wider than the arrow, for its edge.
    let ray = normalize(vec3<f32>(corner * vec2<f32>(1.15, 1.15 * up), SEEN_FROM));
    var t = SEEN_FROM - 1.2;
    var near = 10.0;
    var at = viewer + ray * t;
    for (var i = 0; i < 28; i += 1) {
        let p = viewer + ray * t;
        let d = arrow(p);
        if d < near {
            near = d;
            at = p;
        }
        if d < 0.002 || t > SEEN_FROM + 1.4 {
            break;
        }
        t += d;
    }
    let e = vec2<f32>(0.01, 0.0);
    let n = normalize(vec3<f32>(
        arrow(at + e.xyy) - arrow(at - e.xyy),
        arrow(at + e.yxy) - arrow(at - e.yxy),
        arrow(at + e.yyx) - arrow(at - e.yyx),
    ) + vec3<f32>(0.0, 0.0, -1e-5));
    // Lit from above and behind the viewer, so its face is bright and its sides are dark.
    let light = 0.22 + 0.78 * clamp(dot(n, vec3<f32>(0.0, 0.6 * up, -0.8)), 0.0, 1.0);
    let fill = 1.0 - smoothstep(0.0, px, near);
    let ink = 1.0 - smoothstep(border - px, border, near);
    return vec4<f32>(mix(vec3<f32>(0.01, 0.01, 0.015), hue * light, fill), ink);
}

@fragment
fn fragment(in: Billboard) -> @location(0) vec4<f32> {
    // Derivatives first, in uniform control flow (WebGPU takes them nowhere else).
    let px = max(fwidth(in.corner.x), 1e-4);
    let p = in.corner;
    let border = max(0.12, 1.4 * px);

    if in.arrow > 0.5 {
        let up = 1.0 - 2.0 * max(max(max(in.spade, in.statue), max(in.ship, in.water)), in.train);
        let a = draw_arrow(p, px, border, spectrum(globals.time * look.pace.y), up);
        return vec4<f32>(a.rgb, in.shows * a.a);
    }

    if in.ship > 0.5 {
        let s = draw_ship(p, px);
        return vec4<f32>(s.rgb, in.shows * s.a);
    }

    if in.statue > 0.5 {
        let s = draw_statue(p, px);
        return vec4<f32>(s.rgb, in.shows * s.a);
    }

    if in.train > 0.5 {
        let s = draw_train(p, px);
        return vec4<f32>(s.rgb, in.shows * s.a);
    }

    if in.spade > 0.5 {
        let s = draw_spade(p, px);
        return vec4<f32>(s.rgb, in.shows * s.a);
    }

    // The eye: a white almond edged in dark purple, with a purple iris and its pupil and glint. Over
    // water it is blue.
    let e = almond(p);
    let e_ink = 1.0 - smoothstep(-px, 0.0, e);
    let e_fill = 1.0 - smoothstep(-border - 0.5 * px, -border + 0.5 * px, e);
    let r = length(p);
    let iris = 1.0 - smoothstep(0.40 - 0.5 * px, 0.40 + 0.5 * px, r);
    let pupil = 1.0 - smoothstep(0.17 - 0.5 * px, 0.17 + 0.5 * px, r);
    let glint = 1.0 - smoothstep(0.09 - 0.5 * px, 0.09 + 0.5 * px, length(p - vec2<f32>(0.14, 0.14)));
    let white = mix(vec3<f32>(0.89, 0.83, 1.0), vec3<f32>(0.83, 0.93, 1.0), in.water);
    let hue = mix(vec3<f32>(0.32, 0.035, 0.78), vec3<f32>(0.01, 0.23, 0.85), in.water);
    let edge = mix(vec3<f32>(0.11, 0.008, 0.29), vec3<f32>(0.004, 0.05, 0.26), in.water);
    var e_colour = mix(white, hue, iris);
    e_colour = mix(e_colour, vec3<f32>(0.012, 0.0, 0.03), pupil);
    e_colour = mix(e_colour, vec3<f32>(1.0), glint);
    e_colour = mix(edge, e_colour, e_fill);

    return vec4<f32>(e_colour, in.shows * e_ink);
}
