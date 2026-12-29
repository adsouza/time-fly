// The little castle that marks a castle, a fort or a citadel, on the globe and over a region
// (settlement_markers.wesl). It is drawn after the castle emoji: pale walls under blue roofs.

const WALL: vec3<f32> = vec3<f32>(0.7, 0.64, 0.53);
const SHADE: vec3<f32> = vec3<f32>(0.4, 0.36, 0.32);
const ROOF: vec3<f32> = vec3<f32>(0.05, 0.17, 0.62);
const INK: vec3<f32> = vec3<f32>(0.012, 0.012, 0.03);

// The distance to a box round `at`, `reach` across each way.
fn slab(p: vec2<f32>, at: vec2<f32>, reach: vec2<f32>) -> f32 {
    let d = abs(p - at) - reach;
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}

// Below 0 inside a pointed roof on `at`, `half` wide each way at its eaves and `tall`.
fn spire(p: vec2<f32>, at: vec2<f32>, half: f32, tall: f32) -> f32 {
    let q = vec2<f32>(abs(p.x - at.x), p.y - at.y);
    let side = dot(q - vec2<f32>(half, 0.0), normalize(vec2<f32>(tall, half)));
    return max(side, -q.y);
}

// Below 0 inside the wall between the towers, with its battlements.
fn curtain(p: vec2<f32>) -> f32 {
    let merlon = abs(fract(p.x / 0.26) - 0.5) * 0.26 - 0.065;
    let teeth = max(slab(p, vec2<f32>(0.0, -0.28), vec2<f32>(0.6, 0.08)), merlon);
    return min(slab(p, vec2<f32>(0.0, -0.66), vec2<f32>(0.6, 0.34)), teeth);
}

// The castle at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb:
// its colour, with a dark edge that shows it on pale ground; a: how much of the pixel it covers.
fn draw_castle(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the castle, for its edge.
    let p = corner * 1.12;
    // The towers at the ends are one tower, mirrored.
    let m = vec2<f32>(abs(p.x), p.y);
    let keep = slab(p, vec2<f32>(0.0, -0.3), vec2<f32>(0.25, 0.7));
    let tower = slab(m, vec2<f32>(0.66, -0.48), vec2<f32>(0.19, 0.52));
    let wall = curtain(p);
    let roofs = min(
        spire(p, vec2<f32>(0.0, 0.36), 0.36, 0.64),
        spire(m, vec2<f32>(0.66, 0.02), 0.29, 0.56),
    );
    let gate = max(length((p - vec2<f32>(0.0, -0.68)) * vec2<f32>(1.0, 0.9)) - 0.16, -0.8 - p.y);
    let door = min(gate, slab(p, vec2<f32>(0.0, -0.86), vec2<f32>(0.16, 0.18)));
    let window = slab(p, vec2<f32>(0.0, 0.08), vec2<f32>(0.07, 0.13));
    let edge = max(0.075, 1.1 * px);
    let stone = min(min(keep, tower), wall);
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, min(stone, roofs));
    let aa = vec2<f32>(-0.5, 0.5) * px;
    // Each tower is lit from the west, and stands before the wall.
    let lit = mix(WALL, SHADE, smoothstep(-0.04, 0.1, p.x - select(sign(p.x) * 0.66, 0.0, m.x < 0.4)));
    var colour = INK;
    colour = mix(colour, SHADE, 1.0 - smoothstep(aa.x, aa.y, wall));
    colour = mix(colour, lit, 1.0 - smoothstep(aa.x, aa.y, min(keep, tower)));
    colour = mix(colour, ROOF, 1.0 - smoothstep(aa.x, aa.y, roofs));
    colour = mix(colour, INK, 1.0 - smoothstep(aa.x, aa.y, min(door, window)));
    return vec4<f32>(colour, ink);
}
