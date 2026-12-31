// Falling water on landmarks (landmarks/falls.rs) and at the great waterfalls (waterfalls.rs): white
// water that runs down its sheet in long strands, two layers at different speeds, with the darker
// water and wet rock behind showing between them. Close by, froth breaks the strands up and both
// stand out of the sheet, so the sun lights them as lumps of water. Model-space coordinates come in
// UV_0 (x, y) and UV_1.x (z), as in landmark_surface.wesl. On a level face the same field only
// changes with time, so a pool at a fall's foot boils.
//
// A great waterfall's sheet (`splash.x` over 0) leaves its brink smooth and green, whitens as it
// speeds up, and tears: holes open between its strands and its sides fray, the more the less water
// there is and the longer it falls. Its UV_1 is how high it is over its foot and how far from its
// side (m).

import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::noise::gradient_noise3;

struct FallsLook {
    // x, y: how fast (m/s) the two layers of strands fall; z: a strand's width (m); w: how many
    // times longer than wide it is.
    strands: vec4<f32>,
    // rgb: what of the water's colour is left between the strands; w: the shade floor's emissive.
    gaps: vec4<f32>,
    // x: how readily the sheet tears, 0 on a landmark; y: how far (m) its strands stand out;
    // z: the froth's size (m); w: how far in (m) its sides fray.
    splash: vec4<f32>,
}

// How many times longer than wide a lump of froth is, and its speed (m/s).
const FROTH_STRETCH: f32 = 2.6;
const FROTH_MPS: f32 = 10.0;
// How far down the strands' own scale (m) a sheet is glassy, where it is white, where it starts to
// tear and where it is as torn as it gets.
const GLASSY: vec2<f32> = vec2<f32>(0.5, 8.0);
const TEARS: vec2<f32> = vec2<f32>(5.0, 26.0);
// Within this (m) of its foot it is all spray.
const SPRAY_M: f32 = 4.0;
// How dark the hollows between its strands are: less light gets into them, even in a cliff's shade.
const HOLLOW: f32 = 0.62;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> look: FallsLook;

// Strands `width` metres wide at `p`, which have fallen at `speed` for `globals.time` seconds.
fn strands(p: vec3<f32>, speed: f32, width: f32, seed: u32) -> f32 {
    let q = vec3<f32>(p.x, (p.y + speed * globals.time) / look.strands.w, p.z) / width;
    let cell = floor(q);
    return gradient_noise3(vec3<i32>(cell), q - cell, seed);
}

// `n` turned by the slope of a relief `height` (m) over the surface at `world`.
fn relief_normal(n: vec3<f32>, world: vec3<f32>, height: f32) -> vec3<f32> {
    let dx = dpdx(world);
    let dy = dpdy(world);
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let slope = sign(det) * (dpdx(height) * rx + dpdy(height) * ry);
    let turned = abs(det) * n - slope;
    return select(n, normalize(turned), dot(turned, turned) > 1e-20);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    var p = vec3<f32>(0.0);
    @if(VERTEX_UVS_A)
    p = vec3<f32>(in.uv, 0.0);
    let great = look.splash.x > 0.0;
    var edges = vec2<f32>(1e3);
    @if(VERTEX_UVS_B) {
        edges = select(edges, in.uv_b, great);
        p.z = select(in.uv_b.x, 0.0, great);
    }

    let width = max(look.strands.z, 0.05);
    let pixel_m = max(fwidth(p.x), max(fwidth(p.y) / look.strands.w, fwidth(p.z)));
    let fine = strands(p, look.strands.y, width, 7u) * (1.0 - smoothstep(0.3 * width, width, pixel_m));
    let wide = strands(p, look.strands.x, 3.5 * width, 23u)
        * (1.0 - smoothstep(width, 3.5 * width, pixel_m));
    let size = max(look.splash.z, 0.05);
    let q = vec3<f32>(p.x, (p.y + FROTH_MPS * globals.time) / FROTH_STRETCH, p.z) / size;
    let froth_seen = 1.0 - smoothstep(0.25 * size, 0.7 * size, pixel_m);
    var froth = 0.0;
    if froth_seen > 0.0 {
        let half_q = 2.3 * q + vec3<f32>(17.3, 0.0, 5.1);
        froth = froth_seen * (gradient_noise3(vec3<i32>(floor(q)), fract(q), 61u)
            + 0.5 * gradient_noise3(vec3<i32>(floor(half_q)), fract(half_q), 67u));
    }
    let strand = 0.6 * fine + 0.8 * wide;
    let body = strand + 0.45 * froth;
    // The derivatives come before any fragment is given up.
    let normal = relief_normal(pbr_input.N, in.world_position.xyz, look.splash.y * body);
    var white = smoothstep(-0.42, 0.30, body + 0.12);
    if great {
        let fallen = -p.y;
        let spray = 1.0 - smoothstep(0.0, SPRAY_M, edges.x + 1.5 * froth);
        let torn = look.splash.x * smoothstep(TEARS.x, TEARS.y, fallen) * (1.0 - spray);
        let side = edges.y / max(look.splash.w, 0.05);
        if body < mix(-1.6, -0.12, torn) || side + 0.8 * body < 0.5 {
            discard;
        }
        white = max(white * mix(0.35, 1.0, smoothstep(GLASSY.x, GLASSY.y, fallen + 4.0 * strand)), 0.85 * spray);
    }
    pbr_input.N = normal;

    var colour = pbr_input.material.base_color.rgb * mix(look.gaps.rgb, vec3<f32>(1.0), white);
    if great {
        colour *= mix(HOLLOW, 1.0, smoothstep(-0.35, 0.45, 0.5 * strand + 0.7 * froth));
    }
    pbr_input.material.base_color = vec4<f32>(colour, pbr_input.material.base_color.a);
    pbr_input.material.emissive = vec4<f32>(colour * look.gaps.w, pbr_input.material.emissive.a);
    pbr_input.material.perceptual_roughness = mix(0.35, 0.9, white);

    let lit = apply_pbr_lighting(pbr_input);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, lit);
    return out;
}
