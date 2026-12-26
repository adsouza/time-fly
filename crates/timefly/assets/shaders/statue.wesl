// The tiny statue that marks sculpture on the bed, which the nymph can dive to: on the globe
// (settlement_markers.wesl) and over the water of a region (landmark_eyes.wesl).

const PALE: vec3<f32> = vec3<f32>(0.87, 0.85, 0.79);

// The distance from `p` to a limb from `a` to `b`, `r` thick at its ends.
fn limb(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - ab * t) - mix(r.x, r.y, t);
}

// Below 0 inside the figure, its arms raised to the light.
fn figure(p: vec2<f32>) -> f32 {
    let head = length((p - vec2<f32>(0.0, 0.42)) * vec2<f32>(1.0, 0.86)) - 0.15;
    // The robe widens to its hem.
    let side = dot(vec2<f32>(abs(p.x) - 0.17, p.y - 0.2), vec2<f32>(0.9806, 0.1961));
    let robe = max(side, max(p.y - 0.23, -0.66 - p.y));
    let q = vec2<f32>(abs(p.x), p.y);
    let upper = limb(q, vec2<f32>(0.12, 0.14), vec2<f32>(0.42, 0.36), vec2<f32>(0.12, 0.1));
    let lower = limb(q, vec2<f32>(0.42, 0.36), vec2<f32>(0.5, 0.86), vec2<f32>(0.1, 0.065));
    return min(min(head, robe), min(upper, lower));
}

// Below 0 inside the block it stands on.
fn plinth(p: vec2<f32>) -> f32 {
    let d = abs(p - vec2<f32>(0.0, -0.8)) - vec2<f32>(0.5, 0.14);
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}

// The statue at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, dark with a pale edge that shows it on dark water; a: how much of the pixel it covers.
fn draw_statue(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the statue, for its edge.
    let p = corner * 1.1;
    let body = figure(p);
    let block = plinth(p);
    let edge = max(0.085, 1.1 * px);
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, min(body, block));
    let aa = vec2<f32>(-0.5, 0.5) * px;
    var colour = PALE;
    colour = mix(colour, vec3<f32>(0.05, 0.06, 0.065), 1.0 - smoothstep(aa.x, aa.y, block));
    colour = mix(colour, vec3<f32>(0.0, 0.17, 0.13), 1.0 - smoothstep(aa.x, aa.y, body));
    return vec4<f32>(colour, ink);
}
