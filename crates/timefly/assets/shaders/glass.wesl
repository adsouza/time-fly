// Glass curtain walls on landmarks (landmarks/glass.rs; One World Trade Center): StandardMaterial
// lighting of the glass's body, its colour seen through the face, with the sun's glint, then the
// sky mirrored along the reflected ray by Schlick's Fresnel, tinted by the glass. The sky is the
// view's own: the zenith from the ambient light (the sky plugin sets it to the zenith's colour,
// darker at night) and the horizon from the distance fog's colour, so the glass follows the era,
// the biome's haze and the night as the dome does. Rays turned below the horizon mirror the
// ground: the horizon's colour, darkened. Each flat facet turns its own way, so the facets read
// different shares of the sky.
//
// Close up, the floors' dark spandrels and the mullions between the panes are drawn over the
// glass, fading to their average tone where they shrink under a pixel.
//
// Stained glass draws with the same material and no lines (`window_glow`): seen from within a
// church it glows with the day behind it, and from without with the lamps, at night above all.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_functions::get_tag;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import bevy_pbr::render::mesh_view_bindings::{view, lights, fog};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct GlassLook {
    // rgb: the mirrored sky's tint (linear); w: the glass's Fresnel reflectance face on (f0).
    tint: vec4<f32>,
    // x: the ambient light's brightness (cd/m²), which the zenith's colour is multiplied by;
    // y: how bright the mirrored ground is, as a share of the horizon's colour;
    // z: how far the spandrels and mullions darken the glass; w: how far (stops) the camera's
    // exposure falls in a whole night.
    sky: vec4<f32>,
    // x: the floors' height (m); y: the mullions' spacing (m); z: the spandrel's share of a
    // floor; w: the mullion's share of a bay.
    grid: vec4<f32>,
    // rgb: how brightly the glass glows with the lamps behind it lit, on its own colour; w: 0 for a
    // curtain wall, or the side that stained glass is seen from.
    glow: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: GlassLook;

// The fog mode that means no fog (bevy_pbr mesh_view_types `FOG_MODE_OFF`).
const FOG_OFF: u32 = 0u;

// `glow.w` of stained glass seen from inside its church, and from outside.
const STAINED_INSIDE: f32 = 1.0;
const STAINED_OUTSIDE: f32 = 2.0;
// By day, how much of its glow the outside of stained glass has once the church's lamps are on;
// at night, how much the inside keeps.
const STAINED_LAMPS: f32 = 0.22;
const STAINED_NIGHT: f32 = 0.3;

// How strongly glass glows on its own colour, with the lamps behind it at `level`.
fn window_glow(level: f32) -> f32 {
    let night = clamp(-view.color_grading.exposure / max(look.sky.w, 1e-3), 0.0, 1.0);
    if look.glow.w == STAINED_INSIDE {
        return mix(1.0, STAINED_NIGHT, night);
    }
    if look.glow.w == STAINED_OUTSIDE {
        // As bright on the screen in the dark as it was made.
        return mix(STAINED_LAMPS * level, 0.6 * exp2(look.sky.w * night), night);
    }
    return level;
}

// The share of a repeat of `period` that a line of share `width` covers at `x`, box filtered
// over the pixel's footprint `w`: the line where it is wider than a pixel, its average
// coverage (`width`) where it is finer.
fn line_cover(x: f32, w: f32, period: f32, width: f32) -> f32 {
    let half = 0.5 * width * period;
    // Distance (m) to the nearest line's centre.
    let d = abs(fract(x / period + 0.5) - 0.5) * period;
    let sharp = 1.0 - smoothstep(half - 0.5 * w, half + 0.5 * w, d);
    return mix(sharp, width, smoothstep(0.25 * period, period, w));
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let n = normalize(pbr_input.N);
    let v = normalize(pbr_input.V);
    let p = in.world_position.xyz;

    // The facet's horizontal axis (any one, on a level face) and the pixel's footprint along it
    // and up it. Derivatives are taken here, in uniform control flow (Tint refuses them inside
    // a branch).
    let across_dir = vec3<f32>(-n.z, 0.0, n.x);
    let across_len = length(across_dir);
    let across = select(p.x, dot(p, across_dir / max(across_len, 1e-4)), across_len > 0.2);
    let w_across = fwidth(across);
    let w_up = fwidth(p.y);
    let spandrel = line_cover(p.y, w_up, look.grid.x, look.grid.z);
    // A smooth-shaded round tower has no one horizontal axis: its mullions would run in curves.
    let flat_face = 1.0 - step(1e-4, length(fwidth(n)));
    let mullion = line_cover(across, w_across, look.grid.y, look.grid.w) * flat_face;
    let frame = max(spandrel, mullion) * step(0.2, across_len);
    let shade = 1.0 - look.sky.z * frame;

    // The windows of a building the fly may enter glow as its lamps come on (landmarks/lamps.rs):
    // the mesh's tag, 0 (out, as all other glass is) to 255.
    var level = 0.0;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) {
        level = f32(get_tag(in.instance_index)) / 255.0;
    }
    let glow = pbr_input.material.base_color.rgb * look.glow.rgb * window_glow(level);
    let emissive = pbr_input.material.emissive;
    pbr_input.material.emissive = vec4<f32>(emissive.rgb + glow, emissive.a);

    let lit = apply_pbr_lighting(pbr_input);

    let zenith = lights.ambient_color.rgb / max(look.sky.x, 1e-3);
    let horizon = select(zenith, fog.base_color.rgb, fog.mode != FOG_OFF);
    let r = reflect(-v, n);
    let up = clamp(r.y, 0.0, 1.0);
    let sky = mix(horizon, zenith, 1.0 - pow(1.0 - up, 3.0));
    let ground = horizon * look.sky.y;
    let mirrored = mix(ground, sky, smoothstep(-0.12, 0.02, r.y)) * look.tint.rgb;
    let f0 = look.tint.w;
    let cos_theta = clamp(dot(n, v), 0.0, 1.0);
    let fresnel = f0 + (1.0 - f0) * pow(1.0 - cos_theta, 5.0);
    let colour = mix(lit.rgb, mirrored, fresnel) * shade;

    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(colour, lit.a));
    return out;
}
