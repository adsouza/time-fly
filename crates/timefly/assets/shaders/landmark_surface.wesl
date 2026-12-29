// Procedural triplanar PBR surface material for landmarks (landmarks/surface.rs): samples the
// shared settlement kit texture arrays (zero extra VRAM, zero image files) using model-space
// coordinates carried in UV_0 (x, y) and UV_1.x (z), matching coat.wesl. The linear tint matches
// each part's chosen sRGB colour around the kit texture's mean, while the normal-and-roughness
// layer adds coursed stone, brick, plaster, limewash, timber plank, clay roof-tile, riveted steel
// and asphalt relief. A road's asphalt is drawn from above alone, with its wear, and so is an old
// street's or pavement's pattern, which runs along it.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::daylight_share;
import package::growth::grown;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The least mip level a road's wear is read at: its patches are a metre across and more, and its
// stones, drawn large, never show.
const WEAR_LEVEL: f32 = 4.0;

struct SurfaceLook {
    // rgb: linear tint multiplier (target_linear / surface_mean_linear); w: array layer index.
    tint: vec4<f32>,
    // x: metres per texture repeat, below 0 for a texture on its side (planks laid level);
    // y: normal relief strength; z: weathering amplitude;
    // w: shade-floor emissive scalar (BOULDER_SHADE_FLOOR * full_sun_illumination()).
    params: vec4<f32>,
    // x: how much damp darkens the foot; for a road, y: metres per repeat of its broad wear (0 for
    // every other surface), z: the texture's mean (linear), w: the wear's strength.
    wear: vec4<f32>,
    // x: 1 where the texture runs with its street or pavement (`timefly_settlement::paving`), whose
    // mesh carries how far along (UV_0.x) and across it (UV_1.x) lies in place of its position;
    // y: the array layer a road's wear is read from.
    laid: vec4<f32>,
}

// `n` leaning by a texture's normal `tn`, on a surface whose texture runs by `uv`.
fn laid_normal(n: vec3<f32>, tn: vec2<f32>, at: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let px = dpdx(at);
    let py = dpdy(at);
    let ux = dpdx(uv);
    let uy = dpdy(uv);
    let across_x = cross(n, px);
    let across_y = cross(py, n);
    let turn = sign(dot(cross(px, py), n));
    let t = (across_y * ux.x + across_x * uy.x) * turn;
    let b = (across_y * ux.y + across_x * uy.y) * turn;
    let size = sqrt(max(max(dot(t, t), dot(b, b)), 1e-20));
    return normalize(n + (t * tn.x + b * tn.y) / size);
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var colour_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var colour_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var normal_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var normal_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> look: SurfaceLook;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    var p = vec3<f32>(0.0);
    @if(VERTEX_UVS_A)
    p = vec3<f32>(in.uv, 0.0);
    @if(VERTEX_UVS_B)
    p.z = in.uv_b.x;

    let raw_n = cross(dpdx(p), dpdy(p));
    let local_n = select(vec3<f32>(0.0, 1.0, 0.0), normalize(raw_n), dot(raw_n, raw_n) > 1e-12);
    let w_pow = pow(abs(local_n), vec3<f32>(6.0));
    let w = w_pow / max(w_pow.x + w_pow.y + w_pow.z, 1e-5);

    let scale = max(abs(look.params.x), 0.1);
    let level = look.params.x < 0.0;
    let layer = i32(round(look.tint.w));
    var tex_col: vec3<f32>;
    var tex_nr: vec4<f32>;
    // The branch is on a uniform, so every sample stays in uniform control flow for Tint/WebGPU.
    if look.wear.y > 0.0 {
        // A road: seen from above, one plane is enough (a deck's sides take their own). The same
        // texture drawn large, turned across the first and blurred past its stones, gives the
        // patches and stains of its wear, so that it is neither a smooth ribbon from the air nor
        // a row of repeats.
        let side = vec2<f32>(p.x + p.z, p.y);
        let uv = select(side, p.xz, abs(local_n.y) > 0.5);
        tex_col = textureSample(colour_array, colour_sampler, uv / scale, layer).rgb;
        tex_nr = textureSample(normal_array, normal_sampler, uv / scale, layer);
        let broad_px = max(fwidth(uv.x), fwidth(uv.y)) / look.wear.y
            * f32(textureDimensions(colour_array).x);
        let blur = max(log2(max(broad_px, 1e-4)), WEAR_LEVEL);
        let broad = textureSampleLevel(colour_array, colour_sampler, uv.yx / look.wear.y, i32(round(look.laid.y)), blur).g;
        tex_col *= mix(1.0, broad / look.wear.z, look.wear.w);
    } else {
        let uv_x = select(vec2<f32>(p.z, -p.y), vec2<f32>(-p.y, p.z), level) / scale;
        let uv_y = select(vec2<f32>(p.x, p.z), vec2<f32>(p.z, p.x), level) / scale;
        let uv_z = select(vec2<f32>(p.x, -p.y), vec2<f32>(-p.y, p.x), level) / scale;

        let col_x = textureSample(colour_array, colour_sampler, uv_x, layer);
        let col_y = textureSample(colour_array, colour_sampler, uv_y, layer);
        let col_z = textureSample(colour_array, colour_sampler, uv_z, layer);
        tex_col = col_x.rgb * w.x + col_y.rgb * w.y + col_z.rgb * w.z;

        let nr_x = textureSample(normal_array, normal_sampler, uv_x, layer);
        let nr_y = textureSample(normal_array, normal_sampler, uv_y, layer);
        let nr_z = textureSample(normal_array, normal_sampler, uv_z, layer);
        tex_nr = nr_x * w.x + nr_y * w.y + nr_z * w.z;
    }

    // Large-scale subtle weathering plus damp darkening along the waterline courses.
    let wave = 0.6 * sin(p.x * 0.37 + p.z * 0.53) * cos(p.y * 0.41)
        + 0.4 * sin(p.x * 0.91 - p.y * 0.67 + p.z * 0.79);
    let weather = 1.0 + look.params.z * wave;
    let damp = mix(1.0 - look.wear.x, 1.0, smoothstep(0.5, 3.8, p.y));
    let own = clamp(tex_col * look.tint.rgb * weather * damp, vec3<f32>(0.0), vec3<f32>(1.0));
    let colour = grown(own, in.world_position.xyz, pbr_input.N);

    let pixel_m = max(fwidth(p.x), max(fwidth(p.y), fwidth(p.z)));
    let relief_fade = 1.0 - smoothstep(0.15 * scale, 1.0 * scale, pixel_m);
    let strength = look.params.y * relief_fade;

    let n = normalize(pbr_input.N);
    let up_ref = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n.y) > 0.92);
    let t_dir = normalize(cross(up_ref, n));
    let b_dir = cross(n, t_dir);
    let slope = select(tex_nr.xyz, tex_nr.yxz, level);
    let tn = slope * 2.0 - 1.0;
    let leaning = normalize(n + (t_dir * tn.x + b_dir * tn.y) * strength);
    let along = laid_normal(n, tn.xy * strength, in.world_position.xyz, p.xz);
    pbr_input.N = select(leaning, along, look.laid.x > 0.5);

    pbr_input.material.perceptual_roughness = clamp(0.65 + 0.32 * tex_nr.a, 0.55, 0.98);
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.params.w * daylight_share(), pbr_input.material.emissive.a);

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
