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

// dot(GRADIENTS[i], f) without the table: the gradients pair two axes (x and y for 0..3, x and
// z for 4..7, y and z for 8..11) with bit 0 negating the first and bit 1 the second. Exact, as
// the table's components are 0 and ±1; a table indexed per pixel is copied into each thread's
// memory on some backends (Tint's Metal output among them).
fn gradient_dot(i: u32, f: vec3<f32>) -> f32 {
    let first = select(f.x, f.y, i >= 8u);
    let second = select(f.y, f.z, i >= 4u);
    return select(first, -first, (i & 1u) != 0u) + select(second, -second, (i & 2u) != 0u);
}

// Dot of the corner's gradient with the offset from that corner to the point.
fn corner(cell: vec3<i32>, frac: vec3<f32>, d: vec3<i32>, seed: u32) -> f32 {
    let h = hash3(cell + d, seed);
    return gradient_dot((h >> 16u) % 12u, frac - vec3<f32>(d));
}

// Gradient noise at `frac` inside `cell`, within +-0.88 (peaks reach about 0.84), as pinned by
// the Rust tests. i32 addition of neighbour offsets wraps, matching the Rust copy.
fn gradient_noise3(cell: vec3<i32>, frac: vec3<f32>, seed: u32) -> f32 {
    let u = fade(frac.x);
    let v = fade(frac.y);
    let w = fade(frac.z);
    let x00 = lerp(corner(cell, frac, vec3<i32>(0, 0, 0), seed), corner(cell, frac, vec3<i32>(1, 0, 0), seed), u);
    let x10 = lerp(corner(cell, frac, vec3<i32>(0, 1, 0), seed), corner(cell, frac, vec3<i32>(1, 1, 0), seed), u);
    let x01 = lerp(corner(cell, frac, vec3<i32>(0, 0, 1), seed), corner(cell, frac, vec3<i32>(1, 0, 1), seed), u);
    let x11 = lerp(corner(cell, frac, vec3<i32>(0, 1, 1), seed), corner(cell, frac, vec3<i32>(1, 1, 1), seed), u);
    let y0 = lerp(x00, x10, v);
    let y1 = lerp(x01, x11, v);
    return lerp(y0, y1, w) * NOISE_SCALE;
}

// The eight unit gradients of `gradient_noise2`: the axes and the diagonals.
const GRADIENTS2 = array<vec2<f32>, 8>(
    vec2<f32>(1.0, 0.0),
    vec2<f32>(-1.0, 0.0),
    vec2<f32>(0.0, 1.0),
    vec2<f32>(0.0, -1.0),
    vec2<f32>(0.70710677, 0.70710677),
    vec2<f32>(-0.70710677, 0.70710677),
    vec2<f32>(0.70710677, -0.70710677),
    vec2<f32>(-0.70710677, -0.70710677),
);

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

fn corner2(cell: vec2<i32>, frac: vec2<f32>, d: vec2<i32>, seed: u32) -> f32 {
    let h = hash2(cell + d, seed);
    let g = GRADIENTS2[(h >> 16u) % 8u];
    return dot(g, frac - vec2<f32>(d));
}

// 2D gradient noise (`gradient_noise2`): four corners, within +-0.88, zero on the lattice; the
// detail relief's noise (M4 Task 5). Golden rows: tests/fixtures/noise2_golden.json.
fn gradient_noise2(cell: vec2<i32>, frac: vec2<f32>, seed: u32) -> f32 {
    let u = fade(frac.x);
    let v = fade(frac.y);
    let x0 = lerp(corner2(cell, frac, vec2<i32>(0, 0), seed), corner2(cell, frac, vec2<i32>(1, 0), seed), u);
    let x1 = lerp(corner2(cell, frac, vec2<i32>(0, 1), seed), corner2(cell, frac, vec2<i32>(1, 1), seed), u);
    return lerp(x0, x1, v) * NOISE2_SCALE;
}

// `gradient_noise2` and its gradient with respect to `frac`: (value, d/dfrac.x, d/dfrac.y), in
// one pass over the four corners. With a, b, c, d the corners' dot products and u, v the fades,
// the noise is a + u(b - a) + v(c - a) + uv(a - b - c + d); its gradient is the corners'
// gradients blended the same way plus the fades' derivatives (30 t^2 (t - 1)^2) times the
// differences. Shading only (the relief's normal, M4 Task 5): no Rust twin, checked against
// finite differences of the Rust `gradient_noise2` in tests/region_gpu.rs.
fn gradient_noise2_grad(cell: vec2<i32>, frac: vec2<f32>, seed: u32) -> vec3<f32> {
    let g00 = GRADIENTS2[(hash2(cell, seed) >> 16u) % 8u];
    let g10 = GRADIENTS2[(hash2(cell + vec2<i32>(1, 0), seed) >> 16u) % 8u];
    let g01 = GRADIENTS2[(hash2(cell + vec2<i32>(0, 1), seed) >> 16u) % 8u];
    let g11 = GRADIENTS2[(hash2(cell + vec2<i32>(1, 1), seed) >> 16u) % 8u];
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
