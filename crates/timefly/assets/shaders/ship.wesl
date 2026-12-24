// The tiny ship that marks a famous wreck the nymph can dive to: on the globe
// (settlement_markers.wesl) and over the water of a region (landmark_eyes.wesl).

const INK: vec3<f32> = vec3<f32>(0.87, 0.85, 0.79);

// Below 0 inside a box about `at`, `reach` across each way.
fn block(p: vec2<f32>, at: vec2<f32>, reach: vec2<f32>) -> f32 {
    let d = abs(p - at) - reach;
    return min(max(d.x, d.y), 0.0) + length(max(d, vec2<f32>(0.0)));
}

// Below 0 inside the hull: flat on its waterline, its bow (to the right) raked and high.
fn hull(p: vec2<f32>) -> f32 {
    let sheer = -0.14 + 0.16 * max(p.x, 0.0) * p.x;
    let bow = dot(p - vec2<f32>(0.62, -0.62), vec2<f32>(0.8480, -0.5300));
    let stern = dot(p - vec2<f32>(-0.76, -0.62), vec2<f32>(-0.9578, -0.2873));
    return max(max(p.y - sheer, -0.62 - p.y), max(bow, stern));
}

// The ship at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, dark with a pale edge that shows it on dark water; a: how much of the pixel it covers.
fn draw_ship(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the ship, for its edge.
    let p = corner * 1.1;
    let low = hull(p);
    let house = min(
        block(p, vec2<f32>(-0.14, -0.03), vec2<f32>(0.52, 0.14)),
        block(p, vec2<f32>(-0.02, 0.17), vec2<f32>(0.3, 0.1)),
    );
    let funnels = min(
        block(p, vec2<f32>(-0.2, 0.42), vec2<f32>(0.1, 0.2)),
        block(p, vec2<f32>(0.13, 0.42), vec2<f32>(0.1, 0.2)),
    );
    let edge = max(0.085, 1.1 * px);
    let all = min(low, min(house, funnels));
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, all);
    let aa = vec2<f32>(-0.5, 0.5) * px;
    var colour = INK;
    colour = mix(colour, vec3<f32>(0.72, 0.035, 0.02), 1.0 - smoothstep(aa.x, aa.y, funnels));
    colour = mix(colour, vec3<f32>(0.96), 1.0 - smoothstep(aa.x, aa.y, house));
    let paint = mix(vec3<f32>(0.45, 0.02, 0.015), vec3<f32>(0.006, 0.02, 0.075), smoothstep(aa.x, aa.y, p.y + 0.44));
    colour = mix(colour, paint, 1.0 - smoothstep(aa.x, aa.y, low));
    return vec4<f32>(colour, ink);
}
