// Animal coats (wildlife/coat.rs): StandardMaterial lighting over colour painted in the model's
// own space. The mesh carries its model-space position in its UVs (UV_0 = x, y; UV_1 = z, 0:
// geometry's `smooth_mesh`), so markings stay put on the skin whatever the animal's yaw, scale
// or pose.
//
// Every part takes soft gradients: darker toward the feet and along the back, and a paler belly
// (`look.under`). The striped and spotted species add their markings: zebra stripes across the
// body and rings round the legs, broken tiger stripes, leopard rosettes (solid spots on the
// legs), and giraffe patches parted by pale lines. Markings finer than a pixel fade to their
// average tint, so a far-off zebra greys instead of shimmering.

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The pattern codes (coat.rs `Pattern::code`).
const ZEBRA: f32 = 1.0;
const TIGER: f32 = 2.0;
const LEOPARD: f32 = 3.0;
const GIRAFFE: f32 = 4.0;

struct CoatLook {
    // rgb: the markings' colour (linear); w: the pattern code.
    mark: vec4<f32>,
    // rgb: the belly's colour (linear); w: how far it replaces the coat on the underside.
    under: vec4<f32>,
    // x: the model's height (m; 0: no gradients); y: where the legs start (m); z: the pattern's
    // frequency (per m); w: the shade floor the emissive keeps.
    shape: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: CoatLook;

// PCG3D integer hash, three floats in [0, 1).
fn hash3(c: vec3<i32>) -> vec3<f32> {
    var v = bitcast<vec3<u32>>(c) * 1664525u + 1013904223u;
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x += v.y * v.z;
    v.y += v.z * v.x;
    v.z += v.x * v.y;
    return vec3<f32>(v >> vec3<u32>(8u)) * (1.0 / 16777216.0);
}

// Smooth value noise in [-1, 1].
fn noise(p: vec3<f32>) -> f32 {
    let i = vec3<i32>(floor(p));
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash3(i).x, hash3(i + vec3<i32>(1, 0, 0)).x, u.x);
    let b = mix(hash3(i + vec3<i32>(0, 1, 0)).x, hash3(i + vec3<i32>(1, 1, 0)).x, u.x);
    let c = mix(hash3(i + vec3<i32>(0, 0, 1)).x, hash3(i + vec3<i32>(1, 0, 1)).x, u.x);
    let d = mix(hash3(i + vec3<i32>(0, 1, 1)).x, hash3(i + vec3<i32>(1, 1, 1)).x, u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z) * 2.0 - 1.0;
}

// Distances to the nearest and second-nearest jittered cell points (cells of size 1).
fn cells(p: vec3<f32>) -> vec2<f32> {
    let i = vec3<i32>(floor(p));
    var f1 = 9.0;
    var f2 = 9.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = i + vec3<i32>(x, y, z);
                let point = vec3<f32>(c) + 0.15 + 0.7 * hash3(c);
                let d = length(p - point);
                if d < f1 {
                    f2 = f1;
                    f1 = d;
                } else if d < f2 {
                    f2 = d;
                }
            }
        }
    }
    return vec2<f32>(f1, f2);
}

// How much of a pixel lies where `v` < `edge`, with `aa` the pixel's footprint in `v`: a hard
// edge up close, then, as the pattern shrinks toward a pixel, its average cover `mean`.
fn cover(v: f32, edge: f32, aa: f32, mean: f32) -> f32 {
    let w = max(aa, 1e-4);
    let sharp = clamp((edge - v) / w + 0.5, 0.0, 1.0);
    return mix(sharp, mean, smoothstep(0.25, 0.6, w));
}

// Stripes along `c` (cycles): 1 on a stripe `width` (of a cycle) wide.
fn stripes(c: f32, width: f32) -> f32 {
    let band = abs(fract(c) - 0.5) * 2.0;
    return 1.0 - cover(band, 1.0 - width, 2.0 * fwidth(c), width);
}

// The markings' cover at model-space `p`, 0 to 1.
fn markings(kind: f32, p: vec3<f32>) -> f32 {
    let freq = look.shape.z;
    // 0 down the legs, 1 on the body.
    let body = smoothstep(look.shape.y - 0.1, look.shape.y + 0.06, p.y);
    if kind == ZEBRA {
        let warp = 0.09 * noise(p * 1.8) + 0.035 * noise(p * 4.7 + 3.1);
        // Across the body; on the haunch they sweep back toward the tail; round the legs.
        let haunch = max(-p.x - 0.35, 0.0) * (p.y - look.shape.y) * 0.9;
        let c = mix(p.y * 1.2, p.x + haunch, body) + warp;
        let width = 0.46 + 0.1 * noise(p * 2.3 + 7.0);
        return stripes(c * freq, width);
    }
    if kind == TIGER {
        let warp = 0.12 * noise(p * 2.2) + 0.05 * noise(p * 6.1 + 1.7);
        let c = (p.x + warp) * freq;
        let width = 0.2 + 0.1 * noise(p * 3.1 + 5.0);
        // Broken into fragments, fading out down the flank toward the white belly, sparse on
        // the legs.
        let broken = smoothstep(-0.45, -0.2, noise(p * 2.7 + 13.0));
        let legs = mix(0.35, 1.0, body);
        return stripes(c, width) * broken * legs;
    }
    if kind == LEOPARD {
        let q = p * freq + 0.3 * vec3<f32>(noise(p * 3.0), noise(p * 3.0 + 4.0), noise(p * 3.0 + 9.0));
        let f = cells(q);
        let aa = fwidth(f.x);
        // A ring round each cell's point, gapped here and there; on the legs, solid spots.
        let gap = smoothstep(-0.55, -0.15, noise(q * 1.3 + 2.0));
        let ring = (cover(f.x, 0.43, aa, 0.25) - cover(f.x, 0.27, aa, 0.1)) * gap;
        let spot = cover(f.x, 0.3, aa, 0.2);
        return mix(spot, ring, body);
    }
    if kind == GIRAFFE {
        let q = p * freq + 0.2 * vec3<f32>(noise(p * 2.0), noise(p * 2.0 + 4.0), noise(p * 2.0 + 9.0));
        let f = cells(q);
        let e = f.y - f.x;
        // Patches fill each cell short of a pale line; they fade out down the lower legs.
        let fill = 1.0 - cover(e, 0.14, fwidth(e), 0.2);
        let legs = smoothstep(look.shape.y * 0.35, look.shape.y, p.y);
        return fill * legs;
    }
    return 0.0;
}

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
    var colour = pbr_input.material.base_color.rgb;
    let height = look.shape.x;
    if height > 0.0 {
        // Animals turn only about the vertical, so the world normal's y is the model's.
        let up = normalize(in.world_normal).y;
        let underside = smoothstep(0.15, -0.65, up) * smoothstep(0.03 * height, 0.2 * height, p.y);
        colour = mix(colour, look.under.rgb, underside * look.under.w);
        let mark = markings(look.mark.w, p);
        colour = mix(colour, look.mark.rgb, mark);
        let back = smoothstep(0.35, 0.95, up) * smoothstep(0.45 * height, 0.8 * height, p.y);
        let feet = smoothstep(0.0, 0.3 * height, p.y);
        colour = colour * (1.0 - 0.14 * back) * mix(0.72, 1.0, feet);
    }
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.shape.w, pbr_input.material.emissive.a);
    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
