// The natural surfaces' generated detail (M5 Task 12a): `natural_texture_array` in textures.rs,
// one `Rgba8Unorm` array that the terrain, the boulders and the plants share. Plain WGSL with no
// imports, imported as `package::natural`.
//
// Layer 2 × i is surface i's detail: red, green and blue the factor that multiplies the palette
// colour, halved (0.5 is 1; its mean over the texture is 1, so the palette stays the colour), and
// alpha the height. Layer 2 × i + 1 is its tangent-space normal (xyz, z out of the surface) and
// its roughness (alpha). The callers name their layers (`NATURAL_SOIL` ... in each shader, the
// detail layer's index).
//
// Every sample takes an explicit mip (`textureSampleLevel`): the callers sample after per-pixel
// branches and discards, where derivatives are undefined, so the mip comes from the pixel's
// footprint in metres (`natural_lod`).

// `TEXTURE_PX` in textures.rs.
const NATURAL_TEXTURE_PX: f32 = 256.0;
// `DETAIL_SCALE` in textures.rs.
const NATURAL_DETAIL_SCALE: f32 = 2.0;

// One surface's detail at a point.
struct NaturalDetail {
    // Multiplies the palette colour (mean 1).
    factor: vec3<f32>,
    // The surface normal with the detail's relief, in the caller's space.
    normal: vec3<f32>,
    roughness: f32,
}

// The mip for a texture repeating every `tile_m` m seen by a pixel `footprint_m` m across.
fn natural_lod(footprint_m: f32, tile_m: f32) -> f32 {
    return max(log2(max(footprint_m, 1e-6) * NATURAL_TEXTURE_PX / tile_m), 0.0);
}

// The raw samples of surface `layer` at `uv`: the detail texel and the normal texel.
fn natural_texels(
    tex: texture_2d_array<f32>, smp: sampler, layer: u32, uv: vec2<f32>, lod: f32,
) -> array<vec4<f32>, 2> {
    return array<vec4<f32>, 2>(
        textureSampleLevel(tex, smp, uv, i32(layer), lod),
        textureSampleLevel(tex, smp, uv, i32(layer + 1u), lod),
    );
}

// The tangent-space normal a normal texel holds.
fn natural_tangent_normal(t: vec4<f32>) -> vec3<f32> {
    return normalize(t.xyz * 2.0 - vec3<f32>(1.0));
}

// Surface `layer` on ground facing `n` (unit, y up), its texture laid on the horizontal plane at
// `uv` (u along +x, v along +z): the detail's normal is set on `n` by the whiteout blend.
fn natural_planar(
    tex: texture_2d_array<f32>, smp: sampler, layer: u32, uv: vec2<f32>, lod: f32, n: vec3<f32>,
) -> NaturalDetail {
    let t = natural_texels(tex, smp, layer, uv, lod);
    let tn = natural_tangent_normal(t[1]);
    var out: NaturalDetail;
    out.factor = t[0].rgb * NATURAL_DETAIL_SCALE;
    out.normal = normalize(vec3<f32>(tn.x + n.x, abs(tn.z) * n.y, tn.y + n.z));
    out.roughness = t[1].a;
    return out;
}

// Surface `layer` projected along the three axes at `p` (m) and blended by the normal `n` (unit,
// the same space): the faces of rock at any angle. The texture repeats every `tile_m` m.
fn natural_triplanar(
    tex: texture_2d_array<f32>, smp: sampler, layer: u32, p: vec3<f32>, n: vec3<f32>,
    tile_m: f32, lod: f32,
) -> NaturalDetail {
    var w = pow(abs(n), vec3<f32>(4.0));
    w = w / max(w.x + w.y + w.z, 1e-6);
    let q = p / tile_m;
    let x = natural_texels(tex, smp, layer, q.zy, lod);
    let y = natural_texels(tex, smp, layer, q.xz, lod);
    let z = natural_texels(tex, smp, layer, q.xy, lod);
    // The whiteout blend of each projection's normal onto `n`.
    let tx = natural_tangent_normal(x[1]);
    let ty = natural_tangent_normal(y[1]);
    let tz = natural_tangent_normal(z[1]);
    let nx = vec3<f32>(tx.xy + n.zy, abs(tx.z) * n.x);
    let ny = vec3<f32>(ty.xy + n.xz, abs(ty.z) * n.y);
    let nz = vec3<f32>(tz.xy + n.xy, abs(tz.z) * n.z);
    var out: NaturalDetail;
    out.factor = (x[0].rgb * w.x + y[0].rgb * w.y + z[0].rgb * w.z) * NATURAL_DETAIL_SCALE;
    out.normal = normalize(nx.zyx * w.x + ny.xzy * w.y + nz.xyz * w.z);
    out.roughness = x[1].a * w.x + y[1].a * w.y + z[1].a * w.z;
    return out;
}

// `a` and `b` mixed, `b` by `t`.
fn natural_mix(a: NaturalDetail, b: NaturalDetail, t: f32) -> NaturalDetail {
    var out: NaturalDetail;
    out.factor = mix(a.factor, b.factor, t);
    out.normal = normalize(mix(a.normal, b.normal, t));
    out.roughness = mix(a.roughness, b.roughness, t);
    return out;
}

// `d` at `strength` (0 to 1) over no detail: factor 1, the normal `n`, the roughness `rough`.
fn natural_fade(d: NaturalDetail, strength: f32, n: vec3<f32>, rough: f32) -> NaturalDetail {
    var none: NaturalDetail;
    none.factor = vec3<f32>(1.0);
    none.normal = n;
    none.roughness = rough;
    return natural_mix(none, d, strength);
}
