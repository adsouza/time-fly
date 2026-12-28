// The tiny rowing boat that marks a boating place, such as the canals of Venice, on the globe
// and over a region (settlement_markers.wesl).

const FOAM: vec3<f32> = vec3<f32>(0.87, 0.85, 0.79);

// The distance from `p` to a limb from `a` to `b`, `r` thick at its ends.
fn stroke(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - ab * t) - mix(r.x, r.y, t);
}

// Below 0 inside the hull: a shallow bowl, its ends swept up.
fn bowl(p: vec2<f32>) -> f32 {
    let sheer = p.y - (-0.2 + 0.26 * p.x * p.x);
    let keel = length((p - vec2<f32>(0.0, 0.3)) * vec2<f32>(0.9, 1.0)) - 0.88;
    return max(sheer, keel);
}

// Below 0 in the strip of water it lies on, whose top is ruffled.
fn ripples(p: vec2<f32>) -> f32 {
    let top = -0.47 + 0.05 * cos(p.x * 12.0);
    return max(max(p.y - top, -0.74 - p.y), abs(p.x) - 0.9 + 0.5 * (-0.47 - p.y));
}

// The boat at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, with a pale edge that shows it on dark water; a: how much of the pixel it covers.
fn draw_rowboat(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the boat, for its edge.
    let p = corner * 1.1;
    let hull = bowl(p);
    let water = ripples(p);
    let head = length(p - vec2<f32>(-0.13, 0.6)) - 0.17;
    let back = stroke(p, vec2<f32>(-0.12, 0.26), vec2<f32>(-0.05, -0.2), vec2<f32>(0.17, 0.19));
    let arm = stroke(p, vec2<f32>(-0.08, 0.24), vec2<f32>(0.32, 0.12), vec2<f32>(0.09, 0.07));
    let rower = min(back, arm);
    let oar = min(
        stroke(p, vec2<f32>(0.2, 0.32), vec2<f32>(0.66, -0.42), vec2<f32>(0.05, 0.05)),
        stroke(p, vec2<f32>(0.62, -0.36), vec2<f32>(0.74, -0.56), vec2<f32>(0.07, 0.11)),
    );
    let edge = max(0.085, 1.1 * px);
    let all = min(min(min(hull, water), min(head, rower)), oar);
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, all);
    let aa = vec2<f32>(-0.5, 0.5) * px;
    var colour = FOAM;
    colour = mix(colour, vec3<f32>(0.015, 0.2, 0.62), 1.0 - smoothstep(aa.x, aa.y, water));
    colour = mix(colour, vec3<f32>(0.62, 0.03, 0.02), 1.0 - smoothstep(aa.x, aa.y, rower));
    colour = mix(colour, vec3<f32>(0.62, 0.33, 0.17), 1.0 - smoothstep(aa.x, aa.y, head));
    colour = mix(colour, vec3<f32>(0.2, 0.065, 0.015), 1.0 - smoothstep(aa.x, aa.y, hull));
    colour = mix(colour, vec3<f32>(0.75, 0.45, 0.12), 1.0 - smoothstep(aa.x, aa.y, oar));
    return vec4<f32>(colour, ink);
}
