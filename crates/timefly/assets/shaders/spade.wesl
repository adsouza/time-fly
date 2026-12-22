// The black digging spade that marks a mine the fly may enter: on the globe and high over a
// region (settlement_markers.wesl), and before the way in (landmark_eyes.wesl).

// The distance to a box round the origin, `reach` across each way.
fn box(p: vec2<f32>, reach: vec2<f32>) -> f32 {
    let d = abs(p) - reach;
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}

// Below 0 inside the spade, which stands on the tip of its blade at y = -1, its grip at y = 1.
fn outline(p: vec2<f32>) -> f32 {
    // The blade: square shoulders over a rounded point.
    let q = (p - vec2<f32>(0.0, -0.3)) / vec2<f32>(0.46, 0.7);
    let point = max((length(q) - 1.0) * 0.5, p.y + 0.14);
    let blade = min(point, box(p - vec2<f32>(0.0, -0.2), vec2<f32>(0.46, 0.14)));
    let shaft = box(p - vec2<f32>(0.0, 0.25), vec2<f32>(0.09, 0.4));
    // The grip: a D round the hand's gap.
    let grip = p - vec2<f32>(0.0, 0.79);
    let ring = max(box(grip, vec2<f32>(0.24, 0.13)) - 0.08, -box(grip, vec2<f32>(0.18, 0.07)));
    return min(min(blade, shaft), ring);
}

// The spade at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, black with a pale edge that shows it on dark ground; a: how much of the pixel it covers.
fn draw_spade(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the spade, for its edge.
    let d = outline(corner * 1.12);
    let edge = max(0.075, 1.1 * px);
    let fill = 1.0 - smoothstep(-0.5 * px, 0.5 * px, d);
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, d);
    return vec4<f32>(mix(vec3<f32>(0.87, 0.85, 0.79), vec3<f32>(0.004), fill), ink);
}
