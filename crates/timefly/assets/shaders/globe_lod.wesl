// The recent globe's level-of-detail patches (Plan B step 2): where a patch vertex lies and
// where it collapses to. Mirrors timefly_core::globe::lod (lattice_key, morph_target,
// quad_scale, lod_vertex, lod_position); plain WGSL, no imports, so the GPU tests compile it
// on its own. globe.wesl reads the heights and places the vertex.

// timefly_core::globe::lod::GLOBE_PATCH_QUADS.
const GLOBE_PATCH_QUADS: u32 = 32u;

// One selected patch (the shell's GlobePatchInstance): cells = (face | axes swapped << 3,
// origin s, origin t, lod), morph = (morph start km, morph end km, quad m, cells per face).
struct GlobePatch {
    cells: vec4<u32>,
    morph: vec4<f32>,
}

struct LodVertex {
    own: vec3<f32>,
    collapse: vec3<f32>,
    k: f32,
    own_footprint_m: f32,
    collapse_footprint_m: f32,
}

// The lattice corner of mesh index `ij_mesh`.
fn patch_corner(p: GlobePatch, ij_mesh: vec2<u32>) -> vec2<u32> {
    let ij = select(ij_mesh, ij_mesh.yx, (p.cells.x & 8u) != 0u);
    return p.cells.yz + (ij << vec2<u32>(p.cells.w));
}

// The corner's integer position on the cube, in half cells (lattice_key).
fn lattice_key(face: u32, c: vec2<u32>, n: u32) -> vec3<i32> {
    let s = 2 * i32(c.x) - i32(n);
    let t = 2 * i32(c.y) - i32(n);
    let m = i32(n);
    switch face {
        case 0u: { return vec3<i32>(m, -t, -s); }
        case 1u: { return vec3<i32>(-m, -t, s); }
        case 2u: { return vec3<i32>(s, m, t); }
        case 3u: { return vec3<i32>(s, -m, -t); }
        case 4u: { return vec3<i32>(s, -t, m); }
        default: { return vec3<i32>(-s, -t, -m); }
    }
}

fn key_dir(key: vec3<i32>) -> vec3<f32> {
    return normalize(vec3<f32>(key));
}

// Whether key `a` comes before or equals key `b` (x, then y, then z).
fn key_le(a: vec3<i32>, b: vec3<i32>) -> bool {
    if a.x != b.x {
        return a.x < b.x;
    }
    if a.y != b.y {
        return a.y < b.y;
    }
    return a.z <= b.z;
}

// The key an odd vertex collapses onto (morph_target); its own for an even vertex.
fn morph_target_key(p: GlobePatch, ij_mesh: vec2<u32>, n: u32) -> vec3<i32> {
    let face = p.cells.x & 7u;
    let odd = ij_mesh & vec2<u32>(1u);
    if odd.x == 0u && odd.y == 0u {
        return lattice_key(face, patch_corner(p, ij_mesh), n);
    }
    if odd.x == 1u && odd.y == 1u {
        return lattice_key(face, patch_corner(p, ij_mesh - vec2<u32>(1u)), n);
    }
    let along = select(vec2<u32>(0u, 1u), vec2<u32>(1u, 0u), odd.x == 1u);
    let a = lattice_key(face, patch_corner(p, ij_mesh - along), n);
    let b = lattice_key(face, patch_corner(p, ij_mesh + along), n);
    return select(b, a, key_le(a, b));
}

// The gnomonic lattice's local stretch at unit `d` (quad_scale).
fn quad_scale(d: vec3<f32>) -> f32 {
    let a = abs(d);
    let m = max(a.x, max(a.y, a.z));
    let lo = min(a.x, min(a.y, a.z));
    let mid = a.x + a.y + a.z - m - lo;
    let u = mid / m;
    return sqrt(1.0 + u * u) * (m * m);
}

fn lod_morph_factor(distance_km: f32, start: f32, end: f32) -> f32 {
    return clamp((distance_km - start) / (end - start), 0.0, 1.0);
}

// Mesh vertex `ij_mesh` of patch `p` for a camera at `camera_km`, its distance taken to the
// vertex's own point at `radius_km`.
fn lod_vertex(p: GlobePatch, ij_mesh: vec2<u32>, camera_km: vec3<f32>, radius_km: f32) -> LodVertex {
    let n = u32(p.morph.w);
    let own = key_dir(lattice_key(p.cells.x & 7u, patch_corner(p, ij_mesh), n));
    let collapse = key_dir(morph_target_key(p, ij_mesh, n));
    let k = lod_morph_factor(length(own * radius_km - camera_km), p.morph.x, p.morph.y);
    let quad = p.morph.z;
    var v: LodVertex;
    v.own = own;
    v.collapse = collapse;
    v.k = k;
    v.own_footprint_m = quad * quad_scale(own) * (1.0 + k);
    v.collapse_footprint_m = quad * quad_scale(collapse) * 2.0;
    return v;
}

// The drawn position (lod_position): exactly the own point at k = 0, the collapse at k = 1.
fn lod_position(v: LodVertex, own_km: f32, collapse_km: f32) -> vec3<f32> {
    return v.own * own_km * (1.0 - v.k) + v.collapse * collapse_km * v.k;
}
