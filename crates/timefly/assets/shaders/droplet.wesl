// The blue drop that marks a great waterfall, on the globe and over a region
// (settlement_markers.wesl).

// Below 0 inside the drop: a round belly at the foot, its sides drawn up to a point.
fn drop_outline(p: vec2<f32>) -> f32 {
    let belly = 0.62;
    let foot = vec2<f32>(0.0, -0.38);
    let tall = 1.38;
    let lean = belly / tall;
    let up = sqrt(1.0 - lean * lean);
    let q = vec2<f32>(abs(p.x), p.y - foot.y);
    let along = dot(q, vec2<f32>(-lean, up));
    if along < 0.0 {
        return length(q) - belly;
    }
    if along > up * tall {
        return length(q - vec2<f32>(0.0, tall));
    }
    // The sides bend in a little on the way up.
    let t = along / (up * tall);
    return dot(q, vec2<f32>(up, lean)) - belly + 0.22 * t * (1.0 - t);
}

// The drop at `corner` of its billboard, -1 to 1 each way, whose pixels are `px` across. rgb: its
// colour, with a pale edge that shows it on dark water; a: how much of the pixel it covers.
fn draw_droplet(corner: vec2<f32>, px: f32) -> vec4<f32> {
    // The billboard is a little larger than the drop, for its edge.
    let p = corner * 1.12;
    let d = drop_outline(p);
    let edge = max(0.085, 1.1 * px);
    let fill = 1.0 - smoothstep(-0.5 * px, 0.5 * px, d);
    let ink = 1.0 - smoothstep(edge - 0.5 * px, edge + 0.5 * px, d);
    // Darker toward the foot, with the light's glint on its shoulder.
    let depth = clamp(0.45 - 0.55 * p.y + 0.2 * p.x, 0.0, 1.0);
    var blue = mix(vec3<f32>(0.13, 0.52, 0.94), vec3<f32>(0.02, 0.2, 0.66), depth);
    let arc = abs(length(p - vec2<f32>(0.0, -0.38)) - 0.41) - 0.055;
    let glint = max(arc, max(p.x + 0.12, abs(p.y + 0.36) - 0.24));
    blue = mix(blue, vec3<f32>(0.82, 0.93, 1.0), 1.0 - smoothstep(-0.5 * px, 0.5 * px, glint));
    return vec4<f32>(mix(vec3<f32>(0.87, 0.85, 0.79), blue, fill), ink);
}
