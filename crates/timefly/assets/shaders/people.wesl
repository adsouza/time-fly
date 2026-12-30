// People (timefly_shell's people.rs): StandardMaterial lighting over the vertices' colours, with the
// pores of their skin, the strands, ringlets or coils of their hair and the weave of their clothes
// from one texture array. UV_1.x says which: 0 for none, else the layer plus 1.
//
// A texel's red and green are the slope of its relief, blue the shade (a factor, halved) and alpha
// the roughness (timefly_texgen's people.rs).
//
// Underground and at home no sun reaches them, and they are as bright as the lamps and the windows
// leave them (`light.yzw`). Those in a shop with a window (`BEHIND_GLASS`) are drawn as the room
// they are in is (shop_glass.wesl).

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
import package::daylight::daylight_share;
@if(BEHIND_GLASS)
import package::shop_glass::{seen_through, under_glass};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> light: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var surfaces: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var surface_sampler: sampler;

// The last surface with a relief, the weave of clothes: what comes after it is printed on that,
// so many repeats of it across.
const LAST_RELIEF: f32 = 5.0;
const PRINT_WEAVES: f32 = 1.3;

// The window they are seen through (timefly_materials' people.rs, `Glass`).
@if(BEHIND_GLASS)
struct Glass {
    // Where the axes of the shop's room meet, and the middle of its window along the front.
    foot: vec4<f32>,
    // x, y: the x axis of the room on the ground; z: half the window's width.
    front: vec4<f32>,
    // As `WindowLook`'s in shop_window.wesl.
    rect: vec4<f32>,
}
@if(BEHIND_GLASS)
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<uniform> glass: Glass;

struct PersonOutput {
    @location(0) color: vec4<f32>,
    @if(BEHIND_GLASS)
    @builtin(frag_depth) depth: f32,
}

// `n` leant by the slope `t`, whose axes run the way that `uv` does over the surface through `p`.
fn leant(n: vec3<f32>, t: vec2<f32>, p_dx: vec3<f32>, p_dy: vec3<f32>, uv_dx: vec2<f32>, uv_dy: vec2<f32>) -> vec3<f32> {
    let across_y = cross(p_dy, n);
    let across_x = cross(n, p_dx);
    let u = across_y * uv_dx.x + across_x * uv_dy.x;
    let v = across_y * uv_dx.y + across_x * uv_dy.y;
    let most = max(dot(u, u), dot(v, v));
    if most < 1e-20 {
        return n;
    }
    let scale = inverseSqrt(most);
    return normalize(n + (u * t.x + v * t.y) * scale);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> PersonOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var uv = vec2<f32>(0.0);
    var surface = 0.0;
    @if(VERTEX_UVS_A)
    uv = in.uv;
    @if(VERTEX_UVS_B)
    surface = in.uv_b.x;
    let p_dx = dpdx(in.world_position.xyz);
    let p_dy = dpdy(in.world_position.xyz);
    let uv_dx = dpdx(uv);
    let uv_dy = dpdy(uv);
    var colour = pbr_input.material.base_color.rgb;
    let printed = surface > LAST_RELIEF + 0.5;
    // What is printed on a shirt is a picture (timefly_texgen's logos.rs) over the shirt's weave.
    let print = textureSampleGrad(
        surfaces, surface_sampler, uv, max(i32(surface + 0.5) - 1, 0), uv_dx, uv_dy);
    if printed {
        colour = mix(colour, pow(print.rgb, vec3<f32>(2.2)), print.a);
    }
    let layer = clamp(i32(surface + 0.5), 1, i32(LAST_RELIEF)) - 1;
    let fine = select(1.0, PRINT_WEAVES, printed);
    let texel = textureSampleGrad(
        surfaces, surface_sampler, uv * fine, layer, uv_dx * fine, uv_dy * fine);
    if surface > 0.5 {
        colour = colour * texel.b * 2.0;
        let slope = texel.rg * 2.0 - vec2<f32>(1.0);
        pbr_input.N = leant(pbr_input.N, slope, p_dx, p_dy, uv_dx, uv_dy);
        pbr_input.material.perceptual_roughness = texel.a;
    }
    var out: PersonOutput;
    if light.y > 0.0 {
        let n = pbr_input.N;
        let lamps = 0.76 + 0.24 * n.y + 0.05 * n.x;
        colour = colour * light.yzw * lamps;
        @if(BEHIND_GLASS) {
            let turn = mat3x3<f32>(
                vec3<f32>(glass.front.x, 0.0, glass.front.y),
                vec3<f32>(0.0, 1.0, 0.0),
                vec3<f32>(-glass.front.y, 0.0, glass.front.x),
            );
            let window = vec2<f32>(glass.foot.w, glass.front.z);
            let seen = seen_through(
                in.position.xy, in.world_position.xyz, glass.foot.xyz, turn, window, glass.rect);
            if !seen.through {
                discard;
            }
            colour = under_glass(colour, seen.mirrored);
            out.depth = seen.depth;
        }
        out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(colour, 1.0));
        return out;
    }
    pbr_input.material.base_color = vec4<f32>(colour, 1.0);
    pbr_input.material.emissive = vec4<f32>(colour * light.x * daylight_share(), 0.0);
    let lit = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
