// The sign that marks a subway entrance the fly may go down (landmark_eyes.wesl), after the metro
// emoji: the front of a train in white on a blue plate, over its rails.

const PLATE: vec3<f32> = vec3<f32>(0.01, 0.12, 0.62);
const RIM: vec3<f32> = vec3<f32>(0.93, 0.94, 0.96);
const BODY: vec3<f32> = vec3<f32>(0.9, 0.92, 0.95);
const LAMP: vec3<f32> = vec3<f32>(1.0, 0.55, 0.03);

// The distance to a box round `at`, `reach` across each way, its corners rounded to `r`.
fn plate(p: vec2<f32>, at: vec2<f32>, reach: vec2<f32>, r: f32) -> f32 {
    let d = abs(p - at) - reach + r;
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0))) - r;
}

// The distance to a bar from `a` to `b`, `r` thick.
fn rail(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0);
    return length(p - a - ab * t) - r;
}

// The train at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, with a pale rim that shows it on dark walls; a: how much of the pixel it covers.
fn draw_train(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the plate, for its edge.
    let p = corner * 1.06;
    // Everything on it is the same left and right.
    let m = vec2<f32>(abs(p.x), p.y);
    let whole = plate(p, vec2<f32>(0.0), vec2<f32>(1.0), 0.3);
    let rim = max(0.09, 1.2 * px);
    let body = plate(p, vec2<f32>(0.0, 0.13), vec2<f32>(0.5, 0.57), 0.22);
    let glass = plate(p, vec2<f32>(0.0, 0.25), vec2<f32>(0.36, 0.2), 0.07);
    let lamp = length(m - vec2<f32>(0.29, -0.18)) - 0.105;
    let track = min(
        rail(m, vec2<f32>(0.27, -0.5), vec2<f32>(0.46, -0.78), 0.055),
        rail(p, vec2<f32>(-0.36, -0.64), vec2<f32>(0.36, -0.64), 0.045),
    );
    let aa = vec2<f32>(-0.5, 0.5) * px;
    var colour = RIM;
    colour = mix(colour, PLATE, 1.0 - smoothstep(aa.x, aa.y, whole + rim));
    colour = mix(colour, BODY, 1.0 - smoothstep(aa.x, aa.y, min(body, track)));
    colour = mix(colour, PLATE, 1.0 - smoothstep(aa.x, aa.y, glass));
    colour = mix(colour, LAMP, 1.0 - smoothstep(aa.x, aa.y, lamp));
    return vec4<f32>(colour, 1.0 - smoothstep(aa.x, aa.y, whole));
}
