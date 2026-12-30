import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::castle::draw_castle;
import package::droplet::draw_droplet;
import package::rowboat::draw_rowboat;
import package::ship::draw_ship;
import package::spade::draw_spade;
import package::statue::draw_statue;

// Scale, opacity, Earth radius, regional fog end. Negative scale selects landmarks.
// On both the globe and the region, its magnitude is the radius in 720p-normalized pixels.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> style: vec4<f32>;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) centre: vec3<f32>,
    @location(2) glyph: vec2<f32>,
}

struct Marker {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) opacity: f32,
    // (dot_r, spike_len) in logical pixels. spike_len == 0 for ordinary dots and landmarks.
    // A landmark's dot_r is -1 where it is rock art, drawn as a blue square, and SPADE where it is
    // a mine, drawn as a black spade. SHIP marks a wreck, drawn as a tiny ship, and
    // STATUE sculpture on the bed, drawn as a tiny statue. ROWBOAT marks a boating place,
    // DROPLET a great waterfall, CASTLE a castle.
    @location(2) halo: vec2<f32>,
}

// A square starts to fade at this many times the distance where it is gone, and grows over
// this many times that again on the way down.
const SQUARE_FADE: f32 = 3.5;
const SQUARE_GROWTH: f32 = 25.0;
const SPADE: f32 = -2.0;
const SHIP: f32 = -3.0;
const STATUE: f32 = -4.0;
const ROWBOAT: f32 = -5.0;
const DROPLET: f32 = -6.0;
const CASTLE: f32 = -7.0;
// A spade's half height (logical pixels at 720 lines) from orbit and by the dive, where it is as
// high as the one that stands over the region (SIZE_PX in landmarks/eyes.rs).
const SPADE_PX: vec2<f32> = vec2<f32>(8.5, 11.0);
// A castle is this many times as high: it has more to show.
const CASTLE_SCALE: f32 = 1.2;

@vertex
fn vertex(v: Vertex) -> Marker {
    let corners = array<vec2<f32>, 3>(vec2<f32>(-1.0, -1.0), vec2<f32>(3.0, -1.0), vec2<f32>(-1.0, 3.0));
    // A spade's corners are numbered from 3, a ship's from 6, a statue's from 9, a rowing boat's
    // from 12, a waterfall's drop's from 15, a castle's from 18.
    let is_spade = v.glyph.x > 2.5 && v.glyph.x < 5.5;
    let is_ship = v.glyph.x > 5.5 && v.glyph.x < 8.5;
    let is_statue = v.glyph.x > 8.5 && v.glyph.x < 11.5;
    let is_rowboat = v.glyph.x > 11.5 && v.glyph.x < 14.5;
    let is_droplet = v.glyph.x > 14.5 && v.glyph.x < 17.5;
    let is_castle = v.glyph.x > 17.5;
    let corner = corners[u32(v.glyph.x) % 3u];
    var p = (get_world_from_local(v.instance) * vec4<f32>(v.centre, 1.0)).xyz;
    let eye = view.world_position;
    var opacity = style.y;
    // How far a square has grown on the way down to where it starts to fade.
    var square_growth = 0.0;
    if style.w == 0.0 {
        if dot(eye - p, p) <= 0.0 {
            return Marker(vec4<f32>(0.0, 0.0, -1.0, 1.0), corner, 0.0, vec2<f32>(0.0, 0.0));
        }
        // Keep the geographic bearing, lifting the ink in front of exaggerated relief.
        p = mix(p, eye, 0.18);
    } else {
        // Follow the regional terrain's curvature and bias slightly clear of ground detail.
        let d = p.xz - eye.xz;
        p.y -= dot(d, d) / (2.0 * style.z);
        let range_m = distance(p, eye);
        opacity *= 1.0 - smoothstep(0.4 * style.w, style.w, range_m);
        if style.x < 0.0 {
            // The star gives way to the model at its own visibility distance. A square fades
            // over a longer approach, gone just as the figures appear.
            let end = abs(v.glyph.y);
            let start = select(2.0, SQUARE_FADE, v.glyph.y < 0.0) * end;
            opacity *= smoothstep(end, start, range_m);
            square_growth = 1.0 - clamp(log(range_m / start) / log(SQUARE_GROWTH), 0.0, 1.0);
        }
        p = mix(p, eye, 0.008);
    }
    let clip = position_world_to_clip(p);
    let viewport = view.viewport.zw;
    var centre = clip.xy;
    var radius = abs(style.x) * min(viewport.x, viewport.y) / 720.0;
    var halo = vec2<f32>(0.0, 0.0);
    if style.x < 0.0 {
        if v.glyph.y < 0.0 {
            halo.x = -1.0;
            let globe_t = clamp((-style.x - 2.5) / 5.5, 0.0, 1.0);
            let square_scale = select(
                mix(0.22, 0.6, square_growth),
                mix(0.28, 0.45, globe_t),
                style.w == 0.0,
            );
            radius *= square_scale;
        }
        if is_spade || is_ship || is_statue || is_rowboat || is_droplet || is_castle {
            halo.x = select(select(select(SPADE, SHIP, is_ship), STATUE, is_statue), ROWBOAT, is_rowboat);
            halo.x = select(select(halo.x, DROPLET, is_droplet), CASTLE, is_castle);
            let growth = clamp((-style.x - 2.5) / 5.5, 0.0, 1.0);
            radius = mix(SPADE_PX.x, SPADE_PX.y, growth) * min(viewport.x, viewport.y) / 720.0;
            radius *= select(1.0, CASTLE_SCALE, is_castle);
            // A spade stands on the site on its tip, a statue on its block. A ship is as wide as a spade is high, and lies
            // over its wreck, as a rowing boat does on its water; over a region that boat stands clear of the ground, which
            // would hide its lower half.
            let lies = is_ship || (is_rowboat && style.w == 0.0);
            centre.y += select(2.0 * radius * clip.w / viewport.y, 0.0, lies);
        }
    } else {
        let detailed = v.glyph.y < 0.0;
        let dot_size = abs(v.glyph.y);
        let px_unit = min(viewport.x, viewport.y) / 720.0;
        let group_mul = select(1.0, 1.3, dot_size > 1.5);
        let dot_r = select(style.x, style.x * group_mul, style.w == 0.0);
        let spike_len = select(0.0, 1.0 + max(dot_r - 0.5, 0.0) * 0.72, detailed);
        radius = (dot_r + spike_len) * px_unit;
        halo = vec2<f32>(dot_r, spike_len);
    }
    let offset = (2.0 * radius * clip.w) * corner / viewport;
    return Marker(vec4<f32>(centre + offset, clip.zw), corner, opacity, halo);
}

fn spike_ring(
    p: vec2<f32>,
    dist: f32,
    n: f32,
    phase: f32,
    base_r: f32,
    tip_r: f32,
    half_base_w: f32,
    aa: f32,
) -> f32 {
    if tip_r <= base_r + 0.01 {
        return 0.0;
    }
    let sector = 6.2831853 / n;
    let a = atan2(p.y, p.x) - phase;
    let folded = abs(fract(a / sector + 0.5) - 0.5) * sector;
    let along = dist * cos(folded);
    let perp = dist * sin(folded);
    let t = clamp((along - base_r) / max(tip_r - base_r, 0.001), 0.0, 1.0);
    let w = half_base_w * (1.0 - 0.65 * t);
    let radial = smoothstep(base_r - 0.25, base_r + 0.15, along)
        * (1.0 - smoothstep(tip_r - aa * 0.5, tip_r + aa * 0.5, along));
    let width = 1.0 - smoothstep(w - aa * 0.5, w + aa * 0.5, perp);
    return radial * width;
}

fn spike_halo(p: vec2<f32>, dist: f32, dot_r: f32, spike_len: f32, aa: f32) -> f32 {
    let w4 = mix(0.54, 0.64, clamp((dot_r - 0.5) / 2.5, 0.0, 1.0));
    var spike = spike_ring(p, dist, 4.0, 0.0, dot_r, dot_r + spike_len, w4, aa);
    let s8 = smoothstep(0.8, 1.8, dot_r);
    if s8 > 0.01 {
        let r8 = spike_ring(
            p, dist, 4.0, 0.78539816, dot_r, dot_r + spike_len * 0.90 * s8, 0.56, aa,
        );
        spike = max(spike, s8 * r8);
    }
    let s16 = smoothstep(2.05, 2.95, dot_r);
    if s16 > 0.01 {
        let r16 = spike_ring(
            p, dist, 8.0, 0.39269908, dot_r, dot_r + spike_len * 0.68 * s16, 0.44, aa,
        );
        spike = max(spike, s16 * r16);
    }
    return spike;
}

// Rock art: a blue square edged in dark blue on both globe and region.
fn rock_art_square(in: Marker, edge: f32, edge_fw: f32) -> vec4<f32> {
    let blue = vec3<f32>(0.045, 0.24, 1.0);
    let aa = clamp(edge_fw, 0.02, 0.36);
    let fill = 1.0 - smoothstep(0.76 - aa * 0.5, 0.76 + aa * 0.5, edge);
    let ink = 1.0 - smoothstep(1.0 - aa, 1.0, edge);
    return vec4<f32>(mix(vec3<f32>(0.004, 0.012, 0.06), blue, fill), in.opacity * ink);
}

@fragment
fn fragment(in: Marker) -> @location(0) vec4<f32> {
    // WebGPU takes derivatives only where every pixel of the draw runs the same path. The rock
    // art square returns early for some markers and not others, so all of them come before it.
    let r = length(in.corner);
    let r_fw = fwidth(r);
    let px = max(fwidth(in.corner.x), 1e-4);
    if style.x < 0.0 {
        // Fold into one half of an upright five-point star. Its straight edge
        // runs from the outer tip to the inner vertex at 36 degrees.
        let p = in.corner;
        let sector = 1.25663706;
        let angle = abs(fract(atan2(p.x, p.y) / sector + 0.5) - 0.5) * sector;
        let edge = length(p) * (cos(angle) + 3.077684 * sin(angle));
        let square = max(abs(p.x), abs(p.y));
        let edge_fw = fwidth(edge);
        let square_fw = fwidth(square);
        // Between the marks, not at them: a value that is the same at all three corners need not
        // come out of the interpolation exactly the same.
        if in.halo.x < CASTLE + 0.5 {
            let s = draw_castle(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < DROPLET + 0.5 {
            let s = draw_droplet(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < ROWBOAT + 0.5 {
            let s = draw_rowboat(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < STATUE + 0.5 {
            let s = draw_statue(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < SHIP + 0.5 {
            let s = draw_ship(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < SPADE + 0.5 {
            let s = draw_spade(in.corner, px);
            return vec4<f32>(s.rgb, in.opacity * s.a);
        }
        if in.halo.x < 0.0 {
            return rock_art_square(in, square, square_fw);
        }
        let gold = vec3<f32>(1.0, 0.68, 0.055);
        let aa = clamp(edge_fw, 0.02, 0.36);
        let fill = 1.0 - smoothstep(0.73 - aa * 0.5, 0.73 + aa * 0.5, edge);
        let ink = 1.0 - smoothstep(1.0 - aa * 0.5, 1.0 + aa * 0.5, edge);
        return vec4<f32>(mix(vec3<f32>(0.095, 0.042, 0.006), gold, fill), in.opacity * ink);
    }
    // Brick red (#AC3030 in sRGB), expressed in linear colour.
    let red = vec3<f32>(0.4125, 0.0296, 0.0296);
    if in.halo.y <= 0.0 {
        let edge = clamp(r_fw, 0.001, 1.0);
        let coverage = 1.0 - smoothstep(1.0 - edge, 1.0, r);
        return vec4<f32>(red, in.opacity * coverage);
    }
    let dot_r = in.halo.x;
    let spike_len = in.halo.y;
    let outer_r = dot_r + spike_len;
    let p = in.corner * outer_r;
    let dist = r * outer_r;
    let r_dot = dist / dot_r;
    let dot_edge = clamp(r_fw * outer_r / dot_r, 0.001, 1.0);
    let dot_cov = 1.0 - smoothstep(1.0 - dot_edge, 1.0, r_dot);
    let aa = clamp(r_fw * outer_r, 0.01, 0.75);
    let spike_cov = spike_halo(p, dist, dot_r, spike_len, aa);
    let yellow = vec3<f32>(1.0, 0.72, 0.07);
    let alpha = max(dot_cov, spike_cov);
    return vec4<f32>(mix(yellow, red, dot_cov), in.opacity * alpha);
}
