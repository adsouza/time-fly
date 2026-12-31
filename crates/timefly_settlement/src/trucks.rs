//! Eighteen-wheelers with a 40-foot shipping container: a tractor with a hood (North America,
//! Australia) or a flat front (elsewhere), and the container on its trailer. +X is ahead, +Z to
//! the right and y = 0 the road. The tractor's origin is under its front axle, the trailer's
//! under the pin it turns on.
use crate::prelude::*;
use bevy_mesh::{Mesh, VertexAttributeValues};
use timefly_core::deep_time::YearCe;
use timefly_core::geo::GeoDir;
use timefly_core::settlement::city::sign_language::nearest_city;
use timefly_core::settlement::city::street_detail::country_style;
use timefly_core::transport::trucks::liveries::{ATLAS, SIDE, origin};
use timefly_core::transport::trucks::{Manners, Tractor};
use timefly_geom::{Builder, taper, textured};

/// Countries whose trucks have a hood.
const HOODS: [&str; 5] = [
    "United States of America",
    "Canada",
    "Mexico",
    "Puerto Rico",
    "Australia",
];

/// How trucks look and drive in the country round the city nearest to `geo`.
pub fn manners(geo: GeoDir, year: YearCe) -> Manners {
    let city = nearest_city(geo, year);
    let hood = city.is_some_and(|(_, country)| HOODS.contains(&country));
    Manners {
        tractor: if hood {
            Tractor::Conventional
        } else {
            Tractor::CabOver
        },
        left: city.is_some_and(|(name, country)| country_style(name, country, year).left_hand()),
        // 55 to 62 mph against the 80 to 90 km/h that most countries allow trucks.
        cruise: if hood { [24.6, 27.7] } else { [22.4, 24.6] },
    }
}

/// The colours of the tractors' paint.
pub const PAINTS: [[u8; 3]; 6] = [
    [232, 232, 226],
    [176, 26, 30],
    [28, 62, 128],
    [30, 88, 58],
    [222, 138, 28],
    [52, 54, 60],
];
const GLASS: [u8; 3] = [42, 52, 62];
/// Tires, frames and everything under them.
pub const BLACK: [u8; 3] = [27, 28, 31];
const CHROME: [u8; 3] = [186, 190, 194];
const LAMP: [u8; 3] = [246, 242, 226];
const TAIL: [u8; 3] = [158, 16, 18];

/// The container (m): its floor over the road, its height, its length, half its width, and how
/// far its front is ahead of the pin.
const FLOOR: f32 = 1.2;
const TALL: f32 = 2.9;
const LONG: f32 = 12.19;
const HALF: f32 = 1.22;
const NOSE: f32 = 0.9;
/// A truck's height (m).
pub const HEIGHT_M: f32 = FLOOR + TALL;
const WHEEL_M: f32 = 0.5;
/// How far apart (m) a pair or a trio of axles are.
const PAIR_M: f32 = 1.3;

/// A colour's part of a model. A tractor's paint has none: every truck has its own.
pub type Part = (Option<[u8; 3]>, Mesh);

pub(crate) fn block(b: &mut Builder, centre: [f32; 3], size: [f32; 3]) {
    b.cuboid(centre.into(), size.into(), Quat::IDENTITY);
}

/// A slice across a body: how far ahead it is, its bottom and top, and half its width.
pub(crate) type Slice = [f32; 4];

/// A closed body through `slices`, from the front back, its long edges cut by `cut`.
pub(crate) fn loft(b: &mut Builder, slices: &[Slice], cut: f32) {
    let ring = |&[x, low, high, half]: &Slice| {
        [
            (low + cut, half),
            (high - cut, half),
            (high, half - cut),
            (high, cut - half),
            (high - cut, -half),
            (low + cut, -half),
            (low, cut - half),
            (low, half - cut),
        ]
        .map(|(y, z)| Vec3::new(x, y, z))
    };
    for pair in slices.windows(2) {
        let (front, back) = (ring(&pair[0]), ring(&pair[1]));
        for k in 0..8 {
            let j = (k + 1) % 8;
            let corners = [front[k], back[k], back[j], front[j]];
            b.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
        }
    }
    let fan: Vec<[usize; 3]> = (1..7).map(|k| [0, k + 1, k]).collect();
    let turned: Vec<[usize; 3]> = fan.iter().map(|&[a, b, c]| [a, c, b]).collect();
    b.add(&ring(&slices[0]), &fan);
    b.add(&ring(&slices[slices.len() - 1]), &turned);
}

/// The wheels of an axle `x` m ahead: a tyre on each side, or two where it is `twin`.
fn wheels(tyres: &mut Builder, hubs: &mut Builder, x: f32, twin: bool) {
    let wide = if twin { 0.56 } else { 0.3 };
    for side in [-1.0, 1.0f32] {
        let at = |z: f32| Vec3::new(x, WHEEL_M, side * z);
        taper(tyres, at(1.24 - wide), at(1.24), WHEEL_M, WHEEL_M);
        taper(hubs, at(1.0), at(1.25), 0.27, 0.22);
    }
}

/// The tractor, by colour.
pub fn tractor(kind: Tractor) -> Vec<Part> {
    let shape = kind.shape();
    let [
        mut paint,
        mut glass,
        mut black,
        mut chrome,
        mut lamp,
        mut tail,
    ] = std::array::from_fn(|_| Builder::default());
    let rear = -shape.wheelbase as f32;
    wheels(&mut black, &mut chrome, 0.0, false);
    let axles: &[f32] = match kind {
        Tractor::Conventional => &[-PAIR_M / 2.0, PAIR_M / 2.0],
        Tractor::CabOver => &[0.0],
    };
    for x in axles {
        wheels(&mut black, &mut chrome, rear + x, true);
    }
    let end = rear + axles[0] - 0.75;
    let start = 0.8;
    for z in [-0.42, 0.42] {
        let size = [start - end, 0.24, 0.1];
        block(&mut black, [(start + end) / 2.0, 0.84, z], size);
    }
    // The plate the trailer rests on.
    block(
        &mut black,
        [-shape.pin as f32, 1.03, 0.0],
        [1.0, 0.12, 0.96],
    );
    for side in [-1.0, 1.0] {
        block(&mut tail, [end, 0.86, side * 0.7], [0.06, 0.14, 0.3]);
        block(
            &mut black,
            [end + 0.1, 0.52, side * 0.95],
            [0.03, 0.6, 0.56],
        );
    }
    let parts = (&mut paint, &mut glass, &mut black, &mut chrome, &mut lamp);
    match kind {
        Tractor::Conventional => hooded(parts),
        Tractor::CabOver => flat_front(parts),
    }
    [
        (None, paint),
        (Some(GLASS), glass),
        (Some(BLACK), black),
        (Some(CHROME), chrome),
        (Some(LAMP), lamp),
        (Some(TAIL), tail),
    ]
    .into_iter()
    .map(|(colour, b)| (colour, b.mesh()))
    .collect()
}

type Paints<'a> = (
    &'a mut Builder,
    &'a mut Builder,
    &'a mut Builder,
    &'a mut Builder,
    &'a mut Builder,
);

/// A long hood with a chrome grille, a cab with a bunk behind it, two exhaust stacks and tanks.
fn hooded((paint, glass, black, chrome, lamp): Paints) {
    const SIDE: f32 = 1.2;
    loft(
        paint,
        &[
            [1.02, 0.66, 1.6, 0.8],
            [0.7, 0.6, 1.74, 0.86],
            [-0.95, 0.6, 1.95, 0.98],
        ],
        0.12,
    );
    loft(
        paint,
        &[
            [-0.9, 0.55, 1.98, SIDE],
            [-1.45, 0.55, 2.82, SIDE],
            [-1.95, 0.55, 3.2, SIDE],
            [-2.7, 0.55, 3.72, SIDE],
            [-3.3, 0.55, 3.9, SIDE],
            [-4.1, 0.55, 3.9, SIDE],
        ],
        0.08,
    );
    // The windshield in two panes, on the slope over the hood.
    let up = Vec3::new(-0.55, 0.84, 0.0).normalize();
    let out = Vec3::new(up.y, -up.x, 0.0) * 0.012;
    for (a, b) in [(-1.06, -0.03), (0.03, 1.06)] {
        let low = Vec3::new(-0.95, 2.055, 0.0) + out;
        let high = low + up * 0.84;
        let corners = [(low, a), (low, b), (high, b), (high, a)];
        let corners = corners.map(|(p, z)| p.with_z(z));
        glass.add(&corners, &[[0, 2, 1], [0, 3, 2]]);
    }
    for side in [-1.0, 1.0f32] {
        // Side windows, with the frame about them dark.
        block(glass, [-1.93, 2.24, side * SIDE], [0.78, 0.66, 0.03]);
        block(black, [-3.4, 2.5, side * SIDE], [0.5, 0.4, 0.02]);
        // Fenders over the front wheels.
        let mut fender = Builder::default();
        let slices = [
            [0.78, 0.62, 0.86, 0.17],
            [0.42, 0.9, 1.16, 0.17],
            [-0.42, 0.9, 1.16, 0.17],
            [-0.86, 0.5, 0.86, 0.17],
        ];
        loft(&mut fender, &slices, 0.04);
        paint.append_shifted(&fender, Vec3::Z * side * 1.05);
        // The stacks behind the cab's doors, and the tanks under them.
        let stack = |y| Vec3::new(-2.62, y, side * 1.32);
        taper(chrome, stack(0.95), stack(4.05), 0.085, 0.085);
        let tank = |x| Vec3::new(x, 0.62, side * 0.9);
        taper(chrome, tank(-3.9), tank(-2.0), 0.31, 0.31);
        block(chrome, [-1.45, 0.46, side * 1.0], [0.9, 0.08, 0.4]);
        // Mirrors on their arms.
        block(black, [-1.32, 2.2, side * 1.5], [0.1, 0.62, 0.2]);
        block(black, [-1.36, 2.46, side * 1.32], [0.05, 0.05, 0.3]);
        block(lamp, [1.0, 1.02, side * 0.76], [0.12, 0.2, 0.26]);
    }
    // Chrome: the grille with its dark bars, and the bumper.
    block(chrome, [1.03, 1.12, 0.0], [0.06, 0.94, 1.12]);
    for k in 0..7 {
        let z = (k as f32 - 3.0) * 0.14;
        block(black, [1.065, 1.12, z], [0.02, 0.82, 0.07]);
    }
    block(chrome, [1.1, 0.5, 0.0], [0.2, 0.36, 2.3]);
    // The amber lamps over the windshield read as white from afar.
    for k in 0..5 {
        let z = (k as f32 - 2.0) * 0.42;
        block(lamp, [-1.58, 2.95, z], [0.12, 0.07, 0.12]);
    }
}

/// A flat front with a tall windshield, over the engine.
fn flat_front((paint, glass, black, chrome, lamp): Paints) {
    const SIDE: f32 = 1.24;
    loft(
        paint,
        &[
            [1.4, 0.62, 2.72, 1.12],
            [1.24, 0.5, 2.95, SIDE],
            [0.6, 0.5, 3.45, SIDE],
            [-0.2, 0.5, 3.8, SIDE],
            [-0.95, 0.5, 3.85, SIDE],
        ],
        0.1,
    );
    block(glass, [1.4, 2.16, 0.0], [0.03, 0.88, 2.04]);
    block(black, [1.41, 1.14, 0.0], [0.03, 0.66, 1.5]);
    for k in 0..3 {
        let y = 0.94 + 0.2 * k as f32;
        block(chrome, [1.43, y, 0.0], [0.02, 0.04, 1.4]);
    }
    block(black, [1.38, 0.48, 0.0], [0.16, 0.34, 2.36]);
    // The visor over the windshield.
    block(black, [1.42, 2.7, 0.0], [0.24, 0.1, 2.0]);
    for side in [-1.0, 1.0f32] {
        block(glass, [0.62, 2.12, side * SIDE], [0.86, 0.74, 0.03]);
        block(black, [0.0, 0.62, side * (SIDE + 0.004)], [1.24, 0.9, 0.02]);
        block(lamp, [1.42, 0.72, side * 0.94], [0.05, 0.18, 0.34]);
        block(black, [1.26, 2.2, side * 1.42], [0.12, 0.7, 0.2]);
        block(black, [1.24, 2.5, side * 1.3], [0.05, 0.05, 0.24]);
        // Steps, then the tanks between the axles.
        block(black, [0.98, 0.42, side * 1.1], [0.5, 0.2, 0.24]);
        block(chrome, [-1.85, 0.66, side * 0.96], [1.5, 0.52, 0.5]);
    }
}

/// The trailer under its container, by colour, with the bars of the container's doors.
pub fn trailer(kind: Tractor) -> Vec<Part> {
    let [mut black, mut chrome, mut tail] = std::array::from_fn(|_| Builder::default());
    let bogie = -kind.shape().trailer as f32;
    let axles: &[f32] = match kind {
        Tractor::Conventional => &[-PAIR_M / 2.0, PAIR_M / 2.0],
        Tractor::CabOver => &[-PAIR_M, 0.0, PAIR_M],
    };
    for x in axles {
        let twin = kind == Tractor::Conventional;
        wheels(&mut black, &mut chrome, bogie + x, twin);
    }
    let (front, end) = (NOSE - 0.1, NOSE - LONG);
    let middle = (front + end) / 2.0;
    for side in [-1.0, 1.0f32] {
        let rail = [front - end, 0.18, 0.12];
        block(&mut black, [middle, FLOOR - 0.1, side * 0.45], rail);
        // Deeper behind the tractor.
        let deep = [front - end - 2.6, 0.2, 0.1];
        block(&mut black, [middle - 1.3, FLOOR - 0.26, side * 0.45], deep);
        // The legs it stands on by itself.
        block(&mut black, [-2.5, 0.72, side * 0.7], [0.14, 0.76, 0.14]);
        block(
            &mut tail,
            [end - 0.04, 0.98, side * 0.96],
            [0.06, 0.14, 0.42],
        );
        block(
            &mut black,
            [end + 0.3, 0.5, side * 0.95],
            [0.03, 0.62, 0.56],
        );
        block(&mut black, [end, 0.72, side * 0.5], [0.08, 0.5, 0.08]);
    }
    for x in [front - 0.05, -2.5, bogie, end + 0.08] {
        block(&mut black, [x, FLOOR - 0.12, 0.0], [0.16, 0.16, 2.36]);
    }
    block(&mut black, [end, 0.5, 0.0], [0.1, 0.12, 2.2]);
    // The doors' lock rods.
    for z in [-0.86, -0.34, 0.34, 0.86] {
        let rod = |y| Vec3::new(end - 0.035, y, z);
        let (low, high) = (rod(FLOOR + 0.12), rod(HEIGHT_M - 0.1));
        taper(&mut chrome, low, high, 0.024, 0.024);
        block(
            &mut chrome,
            [end - 0.06, FLOOR + 1.1, z + 0.12],
            [0.03, 0.05, 0.3],
        );
    }
    [
        (Some(BLACK), black),
        (Some(CHROME), chrome),
        (Some(TAIL), tail),
    ]
    .into_iter()
    .map(|(colour, b)| (colour, b.mesh()))
    .collect()
}

/// The container of livery `livery` on its trailer, laid out on the liveries' texture.
pub fn container(livery: usize) -> Mesh {
    const POST: f32 = 0.16;
    const RAIL: f32 = 0.12;
    /// How far the walls' folds stand in from the frame.
    const DEEP: f32 = 0.045;
    let mut b = Builder::default();
    let (front, back) = (NOSE, NOSE - LONG);
    let middle = (front + back) / 2.0;
    let (low, high) = (FLOOR, HEIGHT_M);
    for side in [-1.0, 1.0f32] {
        for x in [front - POST / 2.0, back + POST / 2.0] {
            let at = [x, (low + high) / 2.0, side * (HALF - POST / 2.0)];
            block(&mut b, at, [POST, TALL, POST]);
        }
        for y in [low + RAIL / 2.0, high - RAIL / 2.0] {
            let size = [LONG - 2.0 * POST, RAIL, POST];
            block(&mut b, [middle, y, side * (HALF - POST / 2.0)], size);
        }
    }
    let wall = [low + RAIL, high - RAIL];
    let folds = |from: Vec3, to: Vec3, out: Vec3, b: &mut Builder| {
        let length = from.distance(to);
        let waves = (length / 0.278).round();
        let mut line = Vec::new();
        for k in 0..waves as usize {
            for (t, depth) in [(0.0, 1.0), (0.26, 1.0), (0.5, 0.15), (0.76, 0.15)] {
                line.push(from.lerp(to, (k as f32 + t) / waves) - out * DEEP * depth);
            }
        }
        line.push(to - out * DEEP);
        for p in line.windows(2) {
            let [a, c] = [p[0], p[1]];
            let corners = [
                a.with_y(wall[0]),
                c.with_y(wall[0]),
                c.with_y(wall[1]),
                a.with_y(wall[1]),
            ];
            b.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
    };
    let corner = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    let (f, r, s) = (front - POST, back + POST, HALF - POST);
    folds(corner(r, HALF), corner(f, HALF), Vec3::Z, &mut b);
    folds(corner(f, -HALF), corner(r, -HALF), -Vec3::Z, &mut b);
    folds(corner(front, s), corner(front, -s), Vec3::X, &mut b);
    // The roof, the floor and the two doors.
    block(&mut b, [middle, high - 0.05, 0.0], [LONG - 0.1, 0.06, 2.3]);
    block(&mut b, [middle, low + 0.05, 0.0], [LONG - 0.1, 0.06, 2.3]);
    for side in [-1.0, 1.0] {
        let size = [0.05, TALL - 0.2, s - 0.02];
        let at = [back + 0.03, (low + high) / 2.0, side * s / 2.0];
        block(&mut b, at, size);
    }
    for z in [-1.0, 1.0f32] {
        for y in [low + 0.05, high - 0.05] {
            block(&mut b, [back + 0.06, y, z * 0.55], [0.12, 0.1, 1.1]);
            block(&mut b, [front - 0.06, y, z * 0.55], [0.12, 0.1, 1.1]);
        }
    }
    lettered(b.mesh(), livery)
}

/// Lays a container's sides on `livery`'s place on the texture, and everything else on a plain
/// spot of it.
fn lettered(mesh: Mesh, livery: usize) -> Mesh {
    let vectors = |attribute| match mesh.attribute(attribute) {
        Some(VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => Vec::new(),
    };
    let points = vectors(Mesh::ATTRIBUTE_POSITION);
    let normals = vectors(Mesh::ATTRIBUTE_NORMAL);
    let uv = points.iter().zip(&normals).map(|(p, n)| {
        let (u, v) = if n[2].abs() > 0.5 {
            let along = (p[0] - (NOSE - LONG)) / LONG;
            let u = if n[2] > 0.0 { along } else { 1.0 - along };
            (u, (HEIGHT_M - p[1]) / TALL)
        } else {
            (0.03, 0.12)
        };
        on_atlas(livery, Vec2::new(u, v))
    });
    let uv: Vec<Vec2> = uv.collect();
    textured(mesh, &uv)
}

/// Where a point of livery `livery`'s side of a container lies on the liveries' texture: `at` is
/// its share of the way along the side and down it.
pub fn on_atlas(livery: usize, at: Vec2) -> Vec2 {
    /// Kept clear of the next livery's texels, also on the smaller copies.
    const EDGE: f32 = 8.0;
    let [corner, side, whole] =
        [origin(livery), SIDE, ATLAS].map(|[x, y]| Vec2::new(x as f32, y as f32));
    let at = at.clamp(Vec2::ZERO, Vec2::ONE);
    (corner + EDGE + at * (side - 2.0 * EDGE)) / whole
}

/// The boxes (centre and half size, m) that a fly bumps into: the tractor's and the trailer's.
pub fn solid(kind: Tractor) -> [[(Vec3, Vec3); 1]; 2] {
    let shape = kind.shape();
    let front = shape.overhang as f32;
    let (back, high, half) = match kind {
        Tractor::Conventional => (-4.1, 3.9, 1.25),
        Tractor::CabOver => (-0.95, 3.85, 1.27),
    };
    let long = (front - back) / 2.0;
    let cab = Vec3::new(front - long, high / 2.0 + 0.2, 0.0);
    let load = Vec3::new(NOSE - LONG / 2.0, HEIGHT_M / 2.0 + 0.3, 0.0);
    [
        [(cab, Vec3::new(long, high / 2.0 - 0.2, half))],
        [(load, Vec3::new(LONG / 2.0, HEIGHT_M / 2.0 - 0.3, HALF))],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::transport::trucks::liveries::LIVERIES;

    const KINDS: [Tractor; 2] = [Tractor::Conventional, Tractor::CabOver];

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        p.as_float3()
            .unwrap()
            .iter()
            .map(|&p| Vec3::from(p))
            .collect()
    }

    fn bounds(parts: &[Part]) -> [Vec3; 2] {
        let all: Vec<Vec3> = parts.iter().flat_map(|(_, m)| points(m)).collect();
        [
            all.iter().copied().reduce(Vec3::min).unwrap(),
            all.iter().copied().reduce(Vec3::max).unwrap(),
        ]
    }

    #[test]
    fn a_truck_is_as_long_as_it_drives_and_stands_on_its_wheels() {
        for kind in KINDS {
            let shape = kind.shape();
            let [low, high] = bounds(&tractor(kind));
            assert!(low.y.abs() < 0.05, "{kind:?} {low}");
            assert!((high.x - shape.overhang as f32).abs() < 0.2, "{high}");
            let mut parts = trailer(kind);
            parts.push((None, container(0)));
            let [low, high] = bounds(&parts);
            assert!(low.y.abs() < 0.05 && (high.y - HEIGHT_M).abs() < 0.01);
            let long = shape.overhang + shape.pin - f64::from(low.x);
            assert!((long - shape.length).abs() < 0.2, "{kind:?} {long}");
        }
    }

    #[test]
    fn the_container_clears_the_cab_on_any_bend() {
        for kind in KINDS {
            let [(cab, half)] = solid(kind)[0];
            let gap = cab.x - half.x + kind.shape().pin as f32;
            // The container's front corners swing about the pin.
            assert!(gap > NOSE + 0.5, "{kind:?} {gap}");
        }
    }

    #[test]
    fn bodies_look_outward() {
        let mut b = Builder::default();
        loft(&mut b, &[[2.0, 0.0, 2.0, 1.0], [-2.0, 0.0, 2.0, 1.0]], 0.2);
        for [p, q, r] in b.faces() {
            let out = (p + q + r) / 3.0 - Vec3::Y;
            assert!((q - p).cross(r - p).dot(out) > 0.0, "{p} {q} {r}");
        }
    }

    #[test]
    fn a_containers_sides_read_from_left_to_right() {
        for livery in 0..LIVERIES.len() {
            let mesh = container(livery);
            let at = points(&mesh);
            let normals = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap();
            let normals = normals.as_float3().unwrap();
            let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no texture places");
            };
            let [x, y] = origin(livery);
            let inside = |uv: &[f32; 2]| {
                let (u, v) = (uv[0] * ATLAS[0] as f32, uv[1] * ATLAS[1] as f32);
                u > x as f32 && v > y as f32 && u < (x + SIDE[0]) as f32 && v < (y + SIDE[1]) as f32
            };
            assert!(uv.iter().all(inside));
            for side in [-1.0f32, 1.0] {
                let mut wall: Vec<(f32, f32)> = (0..at.len())
                    .filter(|&k| normals[k][2] * side > 0.9 && at[k].z * side > 1.1)
                    .map(|k| (at[k].x * side, uv[k][0]))
                    .collect();
                assert!(wall.len() > 100);
                wall.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert!(wall.first().unwrap().1 < wall.last().unwrap().1);
            }
        }
    }

    #[test]
    fn trucks_look_and_keep_to_the_side_their_country_does() {
        let at = |lat, lon| manners(timefly_core::geo::latlon_to_geo(lat, lon), YearCe(2026.0));
        let new_york = at(40.7, -74.1);
        assert_eq!(
            (new_york.tractor, new_york.left),
            (Tractor::Conventional, false)
        );
        let london = at(51.5, -0.3);
        assert_eq!((london.tractor, london.left), (Tractor::CabOver, true));
        assert!(at(-33.9, 151.1).left && !at(48.9, 2.4).left);
        assert_eq!(at(-33.9, 151.1).tractor, Tractor::Conventional);
    }
}
