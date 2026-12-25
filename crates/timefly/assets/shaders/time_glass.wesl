// The hourglass of a time step and a dive (ui::notices::time_glass): the older world in the upper
// bulb, the newer below (a dive's world in both). A step forward squeezes the upper globe through the neck into a heap below that
// grows into the newer globe; a step back runs the same flow upward. Each globe is the era's own
// frame from the globe's timeline (PaleoDEM or ICE-6G_C cube). Each hold starts with Hainan facing
// the viewer where its crust lay in that era (back to 65 Ma, held there for older eras), then the
// globes turn slowly west to east.
//
// Everything is drawn from signed distances in the node's own square (y down, height 1), so the
// glass stays sharp at any UI scale. The squeeze is a sphere mapped through a teardrop: below
// its centre the upper globe stretches toward the neck and narrows to the stream.

import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;

@group(0) @binding(1) var<uniform> globals: Globals;

struct TimeGlassParams {
    // (share of the world in the lower bulb, flow +1 down / -1 up, turn east of facing (rad), opacity).
    flow: vec4<f32>,
    // Sea-level anomaly (m) subtracted from the (older, newer) frame's elevation, as the globe does.
    anomaly: vec4<f32>,
    // The (lat, lon) in rad that faces the viewer: older in xy, newer in zw.
    facing: vec4<f32>,
}

@group(1) @binding(0) var<uniform> glass: TimeGlassParams;
@group(1) @binding(1) var older_frame: texture_cube<f32>;
@group(1) @binding(2) var older_sampler: sampler;
@group(1) @binding(3) var newer_frame: texture_cube<f32>;
@group(1) @binding(4) var newer_sampler: sampler;

// The glass (node heights): bulb centres, bulb radius, the neck's half-width, the full globe's
// radius and the wall's inset.
const NECK_Y: f32 = 0.5;
const UPPER_Y: f32 = 0.29;
const LOWER_Y: f32 = 0.71;
const BULB_R: f32 = 0.185;
const NECK_R: f32 = 0.02;
const GLOBE_R: f32 = 0.165;
const WALL: f32 = 0.012;

fn srgb(r: f32, g: f32, b: f32) -> vec3<f32> {
    let c = vec3<f32>(r, g, b) / 255.0;
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// The globe's painterly palette (globe.wesl land_albedo, water_albedo, ice_albedo).
fn land_albedo(elev_m: f32) -> vec3<f32> {
    let lowland = srgb(111.0, 143.0, 76.0);
    let dry = srgb(226.0, 173.0, 85.0);
    let highland = srgb(199.0, 163.0, 111.0);
    let peak = srgb(185.0, 147.0, 184.0);
    var c = mix(lowland, dry, smoothstep(250.0, 1100.0, elev_m));
    c = mix(c, highland, smoothstep(1500.0, 2800.0, elev_m));
    c = mix(c, peak, smoothstep(3200.0, 5200.0, elev_m));
    return c;
}

fn water_albedo(elev_m: f32) -> vec3<f32> {
    let shallow = srgb(63.0, 143.0, 160.0);
    let deep = srgb(31.0, 63.0, 102.0);
    return mix(shallow, deep, sqrt(clamp(-elev_m / 4000.0, 0.0, 1.0)));
}

// The era's surface colour at render direction `d` (y north): sea, land or ICE-6G ice (blue
// channel; PaleoDEM frames have none, so they read zero there).
fn era_albedo(older: bool, d: vec3<f32>) -> vec3<f32> {
    var s: vec4<f32>;
    var anomaly: f32;
    if older {
        s = textureSampleLevel(older_frame, older_sampler, d, 0.0);
        anomaly = glass.anomaly.x;
    } else {
        s = textureSampleLevel(newer_frame, newer_sampler, d, 0.0);
        anomaly = glass.anomaly.y;
    }
    let e = s.r - anomaly;
    var c = select(water_albedo(e), land_albedo(e), e > 0.0);
    return mix(c, srgb(238.0, 244.0, 250.0), smoothstep(0.3, 0.7, s.b));
}

// A lit globe at unit-disc point `q` (x right, y down): the era's surface with `facing`
// (lat, lon in rad) at the disc's centre, north up, turned west to east by `spin` (rad).
fn globe_rgb(q: vec2<f32>, older: bool, facing: vec2<f32>, spin: f32) -> vec3<f32> {
    let r2 = min(dot(q, q), 1.0);
    let n = vec3<f32>(q.x, -q.y, sqrt(1.0 - r2));
    // Tip the facing latitude to the centre, then turn its longitude there.
    let tilt = facing.x;
    let y = n.y * cos(tilt) + n.z * sin(tilt);
    let z = n.z * cos(tilt) - n.y * sin(tilt);
    // The Earth turns west to east, so the longitude at the centre falls as it spins.
    let lon = facing.y - spin;
    let d = vec3<f32>(n.x * cos(lon) + z * sin(lon), y, z * cos(lon) - n.x * sin(lon));
    let light = normalize(vec3<f32>(-0.45, 0.55, 0.7));
    let lit = 0.3 + 0.7 * max(dot(n, light), 0.0);
    let rim = clamp((r2 - 0.75) / 0.25, 0.0, 1.0);
    let atmosphere = srgb(128.0, 179.0, 255.0) * 0.25 * rim * (1.0 - 0.6 * rim);
    return era_albedo(older, d) * lit * (1.0 - 0.35 * rim) + atmosphere;
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

fn circle(p: vec2<f32>, c: vec2<f32>, r: f32) -> f32 {
    return length(p - c) - r;
}

// A vertical capsule at x = 0.5 from y0 to y1.
fn stem(p: vec2<f32>, y0: f32, y1: f32, r: f32) -> f32 {
    return length(p - vec2<f32>(0.5, clamp(p.y, y0, y1))) - r;
}

fn rounded_box(p: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, r: f32) -> f32 {
    let q = abs(p - 0.5 * (lo + hi)) - (0.5 * (hi - lo) - r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// The glass's inside: two bulbs joined at a narrow neck.
fn glass_sd(p: vec2<f32>) -> f32 {
    let bulbs = smin(
        circle(p, vec2<f32>(0.5, UPPER_Y), BULB_R),
        circle(p, vec2<f32>(0.5, LOWER_Y), BULB_R),
        0.04,
    );
    return smin(bulbs, stem(p, 0.3, 0.7, NECK_R), 0.05);
}

// Straight-alpha "over" in linear light.
fn over(dst: vec4<f32>, rgb: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(mix(dst.rgb, rgb, a), dst.a + a * (1.0 - dst.a));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let px = 1.0 / in.size.y;
    // The node's square, centred across a wider node.
    let p = vec2<f32>(0.5 + (in.uv.x - 0.5) * in.size.x / in.size.y, in.uv.y);
    let cover = 1.0 / px;
    let fill = clamp(glass.flow.x, 0.0, 1.0);
    let flowing = fill > 0.0 && fill < 1.0;
    let g = glass_sd(p);
    let inner = g + WALL;
    var out = vec4<f32>(0.0);

    out = over(out, srgb(204.0, 224.0, 242.0), clamp(0.5 - g * cover, 0.0, 1.0) * 0.16);

    // The upper (older) globe, squeezed into the neck while the world flows.
    let upper_r = GLOBE_R * sqrt(1.0 - fill);
    if upper_r > 0.004 {
        let cy = max(UPPER_Y, NECK_Y - 0.025 - upper_r);
        let moving = select(0.0, min(1.0, fill / 0.03) * min(1.0, (1.0 - fill) / 0.02), flowing);
        let stretch = 1.0 + moving * max(0.0, (NECK_Y + 0.012 - cy) / upper_r - 1.0);
        var q = (p - vec2<f32>(0.5, cy)) / upper_r;
        var narrow = 1.0;
        if q.y > 0.0 {
            let t = q.y / stretch;
            // At rest it is a round globe again.
            narrow = 1.0 + 2.5 * moving * t * t;
            q = vec2<f32>(q.x * narrow, t);
        }
        let sd = max((length(q) - 1.0) * upper_r / narrow, inner);
        let a = clamp(0.5 - sd * cover, 0.0, 1.0);
        if a > 0.0 {
            out = over(out, globe_rgb(clamp(q, vec2<f32>(-1.0), vec2<f32>(1.0)), true, glass.facing.xy, glass.flow.z), a);
        }
    }

    // The lower (newer) globe: a flattened heap on the bulb's floor that rounds as it grows.
    let lower_r = GLOBE_R * sqrt(fill);
    var heap_top = LOWER_Y + BULB_R;
    if lower_r > 0.004 {
        let squash = 0.55 + 0.45 * sqrt(fill);
        let radii = vec2<f32>(lower_r / sqrt(squash), lower_r * squash);
        let cy = LOWER_Y + BULB_R - WALL - radii.y;
        heap_top = cy - radii.y;
        let q = (p - vec2<f32>(0.5, cy)) / radii;
        let sd = max((length(q) - 1.0) * min(radii.x, radii.y), inner);
        let a = clamp(0.5 - sd * cover, 0.0, 1.0);
        if a > 0.0 {
            out = over(out, globe_rgb(q, false, glass.facing.zw, glass.flow.z), a);
        }
    }

    // The stream through the neck: the moving world's colours, running with the flow.
    if flowing {
        // It thins to nothing as the last of the world runs out of its bulb.
        let left = select(fill, 1.0 - fill, glass.flow.y > 0.0);
        let sd = stem(p, NECK_Y - 0.01, heap_top + 0.004, 0.0065 * min(left / 0.01, 1.0));
        let a = clamp(0.5 - sd * cover, 0.0, 1.0);
        if a > 0.0 {
            let lat = (p.x - 0.5) * 6.0;
            let lon = p.y * 9.0 - globals.time * 1.3 * glass.flow.y;
            let d = vec3<f32>(cos(lat) * sin(lon), sin(lat), cos(lat) * cos(lon));
            // Forward, the older world runs down; back, the newer one runs up.
            let shade = 0.75 + 0.5 * clamp((0.5 - p.x) / 0.0065, -0.5, 0.5);
            out = over(out, era_albedo(glass.flow.y > 0.0, d) * shade, a);
        }
    }

    // The glass's rim, with a soft dark line outside it so the glass reads over white cloud, and
    // a curved highlight on each bulb.
    let outline = clamp(0.5 - (abs(g - 0.003) - 0.003) * cover, 0.0, 1.0);
    out = over(out, srgb(30.0, 38.0, 52.0), outline * 0.45);
    let rim = clamp(0.5 - (abs(g + 0.004) - 0.004) * cover, 0.0, 1.0);
    out = over(out, srgb(217.0, 235.0, 255.0), rim * 0.55);
    let inside = clamp(0.5 - inner * cover, 0.0, 1.0);
    for (var i = 0; i < 2; i++) {
        let c = vec2<f32>(0.44, select(LOWER_Y, UPPER_Y, i == 0) - 0.03);
        let crescent = max(circle(p, c, 0.13), -circle(p, c + vec2<f32>(0.015), 0.13));
        out = over(out, vec3<f32>(1.0), clamp(0.5 - crescent * cover, 0.0, 1.0) * inside * 0.45);
    }

    // The wooden frame: two posts, then the caps over their ends.
    let dark = srgb(43.0, 28.0, 18.0);
    for (var i = 0; i < 2; i++) {
        let x = select(0.745, 0.255, i == 0);
        let sd = rounded_box(p, vec2<f32>(x - 0.011, 0.09), vec2<f32>(x + 0.011, 0.91), 0.006);
        out = over(out, dark, clamp(0.5 - sd * cover, 0.0, 1.0));
        let shade = 0.75 + 0.35 * clamp((p.x - x + 0.011) / 0.022, 0.0, 1.0);
        let wood = srgb(147.0, 96.0, 48.0) * shade;
        out = over(out, wood, clamp(0.5 - (sd + 0.003) * cover, 0.0, 1.0));
    }
    for (var i = 0; i < 2; i++) {
        let y0 = select(0.9, 0.05, i == 0);
        let sd = rounded_box(p, vec2<f32>(0.2, y0), vec2<f32>(0.8, y0 + 0.05), 0.014);
        out = over(out, dark, clamp(0.5 - sd * cover, 0.0, 1.0));
        let shade = 1.15 - 0.5 * clamp((p.y - y0) / 0.05, 0.0, 1.0);
        let cap = srgb(179.0, 120.0, 56.0) * shade;
        out = over(out, cap, clamp(0.5 - (sd + 0.003) * cover, 0.0, 1.0));
    }
    return vec4<f32>(out.rgb, out.a * glass.flow.w);
}
