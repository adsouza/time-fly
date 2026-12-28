// The region's gradient sky dome (M2 design §6.4, spec §9): a unit sphere around the camera,
// drawn at infinite depth so every terrain fragment covers it.
//
// Colour: the horizon tint at the geometric horizon (which dips below level by sqrt(2h / R) as
// the camera climbs), easing to the zenith tint overhead, plus a warm glow and a soft disc toward
// the sun. The colours are in the same linear, exposure-applied units as the lit terrain and the
// fog, and tonemap the same way, so the sky's horizon meets the fogged far terrain.
//
// In a polar night (`crate::night`) the sun's place is the moon's, and the dome also carries the
// Milky Way's band and the auroras (`aurora.wesl`), seen from inside. The stars are their own mesh
// (`stars.wesl`).

import bevy_pbr::render::mesh_view_bindings::{fog, globals, view};
import bevy_pbr::render::view_transformations::position_world_to_clip;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

import package::aurora::{Aurora, aurora_jitter, aurora_light, aurora_phase};

struct SkyParams {
    // rgb: the tint overhead; w: the sine of the height over the horizon at which the sky starts to
    // turn from the horizon's tint to it: 0 but under water (`glow_from` in `crate::underwater`).
    zenith: vec4<f32>,
    horizon: vec4<f32>,
    // xyz: direction toward the sun; w: glow strength.
    sun: vec4<f32>,
    sun_color: vec4<f32>,
    // Below the horizon: rgb the fog's colour, w its sun glow.
    fog: vec4<f32>,
    // Below the horizon: rgb the sun's colour times its illuminance, w the fog's sun exponent.
    fog_sun: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: SkyParams;

// What the night adds, in the region's axes.
struct NightSky {
    // x: how much of the night there is (0..1); y: what brings a colour meant for the screen up to
    // the camera's lowered exposure.
    state: vec4<f32>,
    // xz: the render origin from the region's centre (Earth radii).
    origin: vec4<f32>,
    // xyz: the Milky Way's north pole; w: its brightness.
    galactic_pole: vec4<f32>,
    // xyz: the Milky Way's centre.
    galactic_centre: vec4<f32>,
    aurora: Aurora,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> night: NightSky;

const EARTH_RADIUS_M: f32 = 6371000.0;

struct SkyVertex {
    @location(0) position: vec3<f32>,
}

struct SkyOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) dir: vec3<f32>,
}

@vertex
fn vertex(v: SkyVertex) -> SkyOut {
    var out: SkyOut;
    // A direction, placed a kilometre out and then pushed to the far plane (reversed-Z: 0).
    let world = view.world_position + v.position * 1000.0;
    let clip = position_world_to_clip(world);
    out.clip = vec4<f32>(clip.xy, 0.0, clip.w);
    out.dir = v.position;
    return out;
}

fn sky_hash(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.547);
}

fn sky_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let o = vec2<f32>(0.0, 1.0);
    return mix(
        mix(mix(sky_hash(i), sky_hash(i + o.yxx), u.x), mix(sky_hash(i + o.xyx), sky_hash(i + o.yyx), u.x), u.y),
        mix(mix(sky_hash(i + o.xxy), sky_hash(i + o.yxy), u.x), mix(sky_hash(i + o.xyy), sky_hash(i + o.yyy), u.x), u.y),
        u.z);
}

// The Milky Way: a soft, patchy band, brighter and wider toward its centre, split by dark dust.
fn milky_way(dir: vec3<f32>) -> vec3<f32> {
    let lat = dot(dir, night.galactic_pole.xyz);
    let heart = 0.5 + 0.5 * dot(dir, night.galactic_centre.xyz);
    let wide = mix(0.13, 0.24, heart * heart);
    let off = lat / wide;
    let band = exp(-off * off);
    if band < 0.01 {
        return vec3<f32>(0.0);
    }
    let patchy = 0.6 * sky_noise(dir * 5.0) + 0.4 * sky_noise(dir * 13.0 + 4.0);
    let rift = (lat + 0.05 * (patchy - 0.5)) / 0.035;
    let dust = exp(-rift * rift) * smoothstep(0.35, 0.65, patchy);
    let light = band * (0.35 + 0.9 * patchy) * (0.35 + 0.65 * heart) * (1.0 - 0.7 * dust);
    return mix(vec3<f32>(0.62, 0.72, 1.0), vec3<f32>(1.0, 0.86, 0.74), 0.7 * heart * heart) * light * night.galactic_pole.w;
}

@fragment
fn fragment(in: SkyOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.dir);
    // The geometric horizon's elevation (radians, negative) for the camera's height.
    let height = max(view.world_position.y, 1.0);
    let dip = -sqrt(2.0 * height / EARTH_RADIUS_M);
    let foot = dip + sky.zenith.w;
    let up = clamp((dir.y - foot) / (1.0 - foot), 0.0, 1.0);
    // Ease out of the horizon quickly, so the haze is a band, not half the sky.
    let t = 1.0 - pow(1.0 - up, 3.0);
    var color = mix(sky.horizon.rgb, sky.zenith.rgb, t);
    // The sun: a broad warm glow and a soft disc.
    let s = max(dot(dir, normalize(sky.sun.xyz)), 0.0);
    let glow = sky.sun.w * (0.6 * pow(s, 12.0) + 0.4 * pow(s, 3.0) * (1.0 - t));
    let disc = smoothstep(0.9995, 0.99985, s) * 6.0;
    color = color + sky.sun_color.rgb * (glow + disc);
    let over = dir.y - dip;
    // Not under water, where the dome is the water's backdrop (`under_water` in daylight.wesl).
    if night.state.x > 0.0 && over > 0.0 && fog.directional_light_exponent > 0.0 {
        let eye = vec3<f32>(
            night.origin.x + view.world_position.x / EARTH_RADIUS_M,
            1.0 + height / EARTH_RADIUS_M,
            night.origin.z + view.world_position.z / EARTH_RADIUS_M);
        var light = milky_way(dir) * smoothstep(0.0, 0.3, over);
        light += aurora_light(night.aurora, eye, dir, vec3<f32>(0.0), aurora_phase(globals.time),
            aurora_jitter(in.clip.xy)) * smoothstep(0.0, 0.06, over);
        color += light * night.state.x * night.state.y;
    }
    // Below the horizon (beyond the region's apron): fully fogged ground, as Bevy's fog colours
    // the terrain there (its colour plus the sun's scattering), so the apron's edge, seen from
    // high up, melts into it.
    let scattering = pow(s, sky.fog_sun.w) * sky.fog_sun.rgb * view.exposure;
    let fogged = sky.fog.rgb + scattering * sky.sun_color.rgb * sky.fog.w;
    color = select(color, fogged, dir.y < dip);
    var out = vec4<f32>(color, 1.0);
    @if(TONEMAP_IN_SHADER)
    out = tone_mapping(out, view.color_grading);
    return out;
}
