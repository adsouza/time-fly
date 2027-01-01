// Lattice gradient noise, mirrored one-to-one by timefly_core::region::noise (spec §8.3).
// Plain WGSL with no imports, so Bevy shaders can `import` it as a module and the golden test
// (tests/region_gpu.rs) can compile it on its own. Keep the table, hash and fade identical to
// the Rust copy; tests/fixtures/noise_golden.json holds them together.

const NOISE_SCALE: f32 = 0.85;

const GRADIENTS = array<vec3<f32>, 12>(
    vec3<f32>(1.0, 1.0, 0.0),
    vec3<f32>(-1.0, 1.0, 0.0),
    vec3<f32>(1.0, -1.0, 0.0),
    vec3<f32>(-1.0, -1.0, 0.0),
    vec3<f32>(1.0, 0.0, 1.0),
    vec3<f32>(-1.0, 0.0, 1.0),
    vec3<f32>(1.0, 0.0, -1.0),
    vec3<f32>(-1.0, 0.0, -1.0),
    vec3<f32>(0.0, 1.0, 1.0),
    vec3<f32>(0.0, -1.0, 1.0),
    vec3<f32>(0.0, 1.0, -1.0),
    vec3<f32>(0.0, -1.0, -1.0),
);

// PCG3D-style integer hash; wrapping u32 arithmetic only.
fn hash3(cell: vec3<i32>, seed: u32) -> u32 {
    var x = bitcast<u32>(cell.x) ^ seed;
    var y = bitcast<u32>(cell.y) ^ (seed * 747796405u);
    var z = bitcast<u32>(cell.z) ^ (seed * 2891336453u);
    x = x * 1664525u + 1013904223u;
    y = y * 1664525u + 1013904223u;
    z = z * 1664525u + 1013904223u;
    x = x + y * z;
    y = y + z * x;
    z = z + x * y;
    x = x ^ (x >> 16u);
    y = y ^ (y >> 16u);
    z = z ^ (z >> 16u);
    x = x + y * z;
    y = y + z * x;
    z = z + x * y;
    return x ^ y ^ z;
}

fn fade(t: f32) -> f32 {
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    return a + (b - a) * t;
}

// Four corners of a cell, those of one z: `hash3`'s mixing for each from its x and y (z shared),
// then the dot of the corner's gradient with the offset (fx, fy, fz) from it to the point. That is
// dot(GRADIENTS[i], f) without the table: the gradients pair two axes (x and y for 0..3, x and
// z for 4..7, y and z for 8..11) with bit 0 negating the first and bit 1 the second. Exact, as
// the table's components are 0 and ±1; a table indexed per pixel is copied into each thread's
// memory on some backends (Tint's Metal output among them).
//
// Four at a time because the ground's shader has this noise in it over a hundred times, and a
// phone's driver took a quarter longer over eight corners one by one.
fn four_corners(
    x0: vec4<u32>, y0: vec4<u32>, z0: u32, fx: vec4<f32>, fy: vec4<f32>, fz: f32,
) -> vec4<f32> {
    var x = x0 + y0 * z0;
    var y = y0 + z0 * x;
    var z = z0 + x * y;
    x = x ^ (x >> vec4<u32>(16u));
    y = y ^ (y >> vec4<u32>(16u));
    z = z ^ (z >> vec4<u32>(16u));
    x = x + y * z;
    y = y + z * x;
    z = z + x * y;
    let i = ((x ^ y ^ z) >> vec4<u32>(16u)) % 12u;
    let first = select(fx, fy, i >= vec4<u32>(8u));
    let second = select(fy, vec4<f32>(fz), i >= vec4<u32>(4u));
    return select(first, -first, (i & vec4<u32>(1u)) != vec4<u32>(0u))
        + select(second, -second, (i & vec4<u32>(2u)) != vec4<u32>(0u));
}

// Gradient noise at `frac` inside `cell`, within +-0.88 (peaks reach about 0.84), as pinned by
// the Rust tests. i32 addition of neighbour offsets wraps, matching the Rust copy.
fn gradient_noise3(cell: vec3<i32>, frac: vec3<f32>, seed: u32) -> f32 {
    let u = fade(frac.x);
    let v = fade(frac.y);
    let w = fade(frac.z);
    // `hash3`'s first steps.
    let xs = bitcast<vec4<u32>>(cell.x + vec4<i32>(0, 1, 0, 1)) ^ vec4<u32>(seed);
    let ys = bitcast<vec4<u32>>(cell.y + vec4<i32>(0, 0, 1, 1)) ^ vec4<u32>(seed * 747796405u);
    let zs = bitcast<vec2<u32>>(cell.z + vec2<i32>(0, 1)) ^ vec2<u32>(seed * 2891336453u);
    let x = xs * 1664525u + 1013904223u;
    let y = ys * 1664525u + 1013904223u;
    let z = zs * 1664525u + 1013904223u;
    let fx = frac.x - vec4<f32>(0.0, 1.0, 0.0, 1.0);
    let fy = frac.y - vec4<f32>(0.0, 0.0, 1.0, 1.0);
    var near = vec4<f32>(0.0);
    var far = vec4<f32>(0.0);
    for (var k = 0u; k < 2u; k++) {
        let slice = four_corners(x, y, z[k], fx, fy, frac.z - f32(k));
        if k == 0u {
            near = slice;
        } else {
            far = slice;
        }
    }
    // Along x, then y, then z.
    let edges = vec4<f32>(near.xz, far.xz) + (vec4<f32>(near.yw, far.yw) - vec4<f32>(near.xz, far.xz)) * u;
    let faces = edges.xz + (edges.yw - edges.xz) * v;
    return lerp(faces.x, faces.y, w) * NOISE_SCALE;
}

// Z=0 slice of `gradient_noise3` (bit-identical to `gradient_noise3(vec3(cell, 0), vec3(frac, 0.0), seed)`):
// computes only the four near corners since the far slice has fade(0) = 0.
fn gradient_noise3_z0(cell: vec2<i32>, frac: vec2<f32>, seed: u32) -> f32 {
    let u = fade(frac.x);
    let v = fade(frac.y);
    let xs = bitcast<vec4<u32>>(cell.x + vec4<i32>(0, 1, 0, 1)) ^ vec4<u32>(seed);
    let ys = bitcast<vec4<u32>>(cell.y + vec4<i32>(0, 0, 1, 1)) ^ vec4<u32>(seed * 747796405u);
    let z = (seed * 2891336453u) * 1664525u + 1013904223u;
    let x = xs * 1664525u + 1013904223u;
    let y = ys * 1664525u + 1013904223u;
    let fx = frac.x - vec4<f32>(0.0, 1.0, 0.0, 1.0);
    let fy = frac.y - vec4<f32>(0.0, 0.0, 1.0, 1.0);
    let near = four_corners(x, y, z, fx, fy, 0.0);
    let edges = near.xz + (near.yw - near.xz) * u;
    return lerp(edges.x, edges.y, v) * NOISE_SCALE;
}

const NOISE2_SCALE: f32 = 1.2;

// PCG2D-style integer hash of a 2D cell and a seed (`hash2`); wrapping u32 arithmetic only.
fn hash2(cell: vec2<i32>, seed: u32) -> u32 {
    var x = bitcast<u32>(cell.x) ^ seed;
    var y = bitcast<u32>(cell.y) ^ (seed * 747796405u);
    x = x * 1664525u + 1013904223u;
    y = y * 1664525u + 1013904223u;
    x = x + y * 1664525u;
    y = y + x * 1664525u;
    x = x ^ (x >> 16u);
    y = y ^ (y >> 16u);
    x = x + y * 1664525u;
    y = y + x * 1664525u;
    x = x ^ (x >> 16u);
    y = y ^ (y >> 16u);
    return x ^ y;
}

// The gradients of `gradient_noise2` at a cell's corners, (0, 0), (1, 0), (0, 1), (1, 1): their x
// and their y. Each is one of eight unit vectors, the axes and then the diagonals. All four at
// once, and by rule rather than from a table: drivers write a call out where it is made, so a
// program that reads noise in many places grows by this each time.
struct Corners2 {
    x: vec4<f32>,
    y: vec4<f32>,
}

fn corners2(cell: vec2<i32>, seed: u32) -> Corners2 {
    // `hash2`.
    var x = bitcast<vec4<u32>>(cell.x + vec4<i32>(0, 1, 0, 1)) ^ vec4<u32>(seed);
    var y = bitcast<vec4<u32>>(cell.y + vec4<i32>(0, 0, 1, 1)) ^ vec4<u32>(seed * 747796405u);
    x = x * 1664525u + 1013904223u;
    y = y * 1664525u + 1013904223u;
    x = x + y * 1664525u;
    y = y + x * 1664525u;
    x = x ^ (x >> vec4<u32>(16u));
    y = y ^ (y >> vec4<u32>(16u));
    x = x + y * 1664525u;
    y = y + x * 1664525u;
    x = x ^ (x >> vec4<u32>(16u));
    y = y ^ (y >> vec4<u32>(16u));
    let i = ((x ^ y) >> vec4<u32>(16u)) & vec4<u32>(7u);
    let diagonal = i >= vec4<u32>(4u);
    let odd = (i & vec4<u32>(1u)) != vec4<u32>(0u);
    let second = (i & vec4<u32>(2u)) != vec4<u32>(0u);
    let along_x = select(select(vec4<f32>(1.0), vec4<f32>(0.0), second), vec4<f32>(0.70710677), diagonal);
    let along_y = select(select(vec4<f32>(0.0), vec4<f32>(1.0), second), vec4<f32>(0.70710677), diagonal);
    var out: Corners2;
    out.x = select(along_x, -along_x, odd);
    // Not one `select` of the other two's masks: WebGL 2 has none between bools.
    out.y = select(select(along_y, -along_y, odd), select(along_y, -along_y, second), diagonal);
    return out;
}

// 2D gradient noise (`gradient_noise2`): four corners, within +-0.88, zero on the lattice; the
// detail relief's noise (M4 Task 5). Golden rows: tests/fixtures/noise2_golden.json.
fn gradient_noise2(cell: vec2<i32>, frac: vec2<f32>, seed: u32) -> f32 {
    let u = fade(frac.x);
    let v = fade(frac.y);
    let g = corners2(cell, seed);
    let d = g.x * (frac.x - vec4<f32>(0.0, 1.0, 0.0, 1.0)) + g.y * (frac.y - vec4<f32>(0.0, 0.0, 1.0, 1.0));
    let edges = d.xz + (d.yw - d.xz) * u;
    return lerp(edges.x, edges.y, v) * NOISE2_SCALE;
}

// `gradient_noise2` and its gradient with respect to `frac`: (value, d/dfrac.x, d/dfrac.y), in
// one pass over the four corners. With a, b, c, d the corners' dot products and u, v the fades,
// the noise is a + u(b - a) + v(c - a) + uv(a - b - c + d); its gradient is the corners'
// gradients blended the same way plus the fades' derivatives (30 t^2 (t - 1)^2) times the
// differences. Shading only (the relief's normal, M4 Task 5): no Rust twin, checked against
// finite differences of the Rust `gradient_noise2` in tests/region_gpu.rs.
fn gradient_noise2_grad(cell: vec2<i32>, frac: vec2<f32>, seed: u32) -> vec3<f32> {
    let g = corners2(cell, seed);
    let g00 = vec2<f32>(g.x.x, g.y.x);
    let g10 = vec2<f32>(g.x.y, g.y.y);
    let g01 = vec2<f32>(g.x.z, g.y.z);
    let g11 = vec2<f32>(g.x.w, g.y.w);
    let a = dot(g00, frac);
    let b = dot(g10, frac - vec2<f32>(1.0, 0.0));
    let c = dot(g01, frac - vec2<f32>(0.0, 1.0));
    let d = dot(g11, frac - vec2<f32>(1.0, 1.0));
    let u = fade(frac.x);
    let v = fade(frac.y);
    let du = 30.0 * frac.x * frac.x * (frac.x - 1.0) * (frac.x - 1.0);
    let dv = 30.0 * frac.y * frac.y * (frac.y - 1.0) * (frac.y - 1.0);
    let k1 = b - a;
    let k2 = c - a;
    let k3 = a - b - c + d;
    let value = a + u * k1 + v * k2 + u * v * k3;
    let grad = g00 + u * (g10 - g00) + v * (g01 - g00) + u * v * (g00 - g10 - g01 + g11)
        + vec2<f32>(du * (k1 + v * k3), dv * (k2 + u * k3));
    return vec3<f32>(value, grad) * NOISE2_SCALE;
}
