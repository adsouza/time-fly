// The stars of a polar night and the constellations' lines (`crate::night::stars`): one mesh of
// quads on the sky, at infinite depth, whose light is added to the dome's.
//
// A star is a soft disc a few pixels wide, whatever the view's size, that twinkles, the more the
// lower it stands; a line is a faint thread between two stars. Both sink into the haze at the
// horizon. The colours are the screen's own: nothing here is tone-mapped.

import bevy_pbr::render::mesh_view_bindings::{fog, globals, view};
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct StarParams {
    // x: how much of the night there is (0..1).
    state: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stars: StarParams;

const EARTH_RADIUS_M: f32 = 6371000.0;
// Half a line's width (pixels of a view 1,080 tall), its soft edge included.
const LINE_HALF_PX: f32 = 1.4;

struct StarVertex {
    @location(0) at: vec3<f32>,
    @location(1) other: vec3<f32>,
    @location(2) corner: vec2<f32>,
    @location(3) light: vec4<f32>,
}

struct StarOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    // rgb: the light; w: 1 for a star, 0 for a line.
    @location(1) light: vec4<f32>,
}

@vertex
fn vertex(v: StarVertex) -> StarOut {
    // A pixel's angle, but never less than on a view 1,080 pixels tall: a star keeps its size.
    let tall = max(view.viewport.w, 1.0);
    let pixel = 2.0 / (view.clip_from_view[1][1] * tall) * max(tall / 1080.0, 0.7);
    let is_star = v.light.w > 0.0;
    var toward = v.at;
    if is_star {
        let across = normalize(cross(v.at, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(v.at.y) > 0.9)));
        toward += (across * v.corner.x + cross(across, v.at) * v.corner.y) * v.light.w * pixel;
    } else {
        // `corner.y` is −1 at the line's first end and 1 at its second.
        let across = normalize(cross(v.at, v.other)) * -v.corner.y;
        toward += across * v.corner.x * LINE_HALF_PX * pixel;
    }
    // Hidden under the horizon, thinned by the air just over it.
    let height = max(view.world_position.y, 1.0);
    let over = v.at.y + sqrt(2.0 * height / EARTH_RADIUS_M);
    var share = smoothstep(0.0, 0.16, over) * stars.state.x;
    if is_star {
        let own = fract(sin(dot(v.at, vec3<f32>(127.1, 311.7, 74.7))) * 43758.547) * 6.2831853;
        // Whole turns an hour, so the clock's wrap doesn't show.
        let t = globals.time * 6.2831853 / 3600.0;
        let turns = 900.0 + floor(own * 100.0);
        share *= 1.0 - mix(0.30, 0.08, clamp(over, 0.0, 1.0)) * (0.5 + 0.5 * sin(turns * t + own));
    }
    var out: StarOut;
    let clip = position_world_to_clip(view.world_position + toward * 1000.0);
    out.clip = vec4<f32>(clip.xy, 0.0, clip.w);
    out.corner = v.corner;
    out.light = vec4<f32>(v.light.rgb * share, select(0.0, 1.0, is_star));
    return out;
}

@fragment
fn fragment(in: StarOut) -> @location(0) vec4<f32> {
    // Under water (`under_water` in daylight.wesl) there are none.
    if fog.directional_light_exponent < 0.0 {
        discard;
    }
    let off = select(in.corner.x * in.corner.x, dot(in.corner, in.corner), in.light.w > 0.5);
    let shape = max(exp(-4.0 * off) - 0.018, 0.0);
    // No alpha: the light only adds.
    return vec4<f32>(in.light.rgb * shape, 0.0);
}
