//! The troughs' models: a hull closed at both ends, its rim, and the water or hay in it, with the
//! blocks, trestles or feet its make stands on.

use std::collections::HashMap;

use bevy_math::{Quat, Vec2, Vec3};
use timefly_core::settlement::troughs::{Holds, Make, Size};
use timefly_geom::Builder;

const WATER: [u8; 3] = [62, 84, 92];
const HAY: [u8; 3] = [196, 170, 98];
/// How far (m) the water stands below the rim, and the hay's top above it.
const WATER_DROP_M: f32 = 0.07;
const HAY_HEAP_M: f32 = 0.06;
/// How far (m) a trough and its feet go on into the ground, which dips under its length.
const FOOT_M: f32 = 0.25;
/// The sides of a hollowed log's round underside.
const LOG_SIDES: usize = 8;

/// What the ground carries a hull on.
#[derive(Clone, Copy, PartialEq)]
enum Footing {
    /// It stands on the ground itself.
    None,
    /// Two blocks across it.
    Blocks,
    /// Two pairs of thin legs.
    Legs,
}

/// How a make is built: its colour, its walls' thickness and how far its sides lean in towards
/// the bottom (shares of its width), how much of its height the hull takes, and its footing.
struct Build {
    colour: [u8; 3],
    wall: f32,
    lean: f32,
    hull: f32,
    footing: Footing,
}

fn build(make: Make) -> Build {
    let (colour, wall, lean, hull, footing) = match make {
        Make::Log => ([112, 88, 62], 0.11, 0.0, 0.6, Footing::Blocks),
        Make::Stone => ([150, 146, 136], 0.15, 0.05, 0.74, Footing::Blocks),
        Make::Clay => ([170, 134, 96], 0.17, -0.06, 1.0, Footing::None),
        Make::Plank => ([126, 100, 70], 0.06, 0.14, 0.58, Footing::Legs),
        Make::Iron => ([58, 66, 60], 0.05, 0.12, 0.62, Footing::Legs),
        Make::Concrete => ([168, 166, 160], 0.13, 0.05, 1.0, Footing::None),
        Make::Steel => ([160, 166, 170], 0.04, 0.0, 1.0, Footing::None),
    };
    Build {
        colour,
        wall,
        lean,
        hull,
        footing,
    }
}

/// Adds a flat convex polygon to face the way `toward` points, whichever way its corners run.
fn facing(b: &mut Builder, corners: &[Vec3], toward: Vec3) {
    let up = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
    let mut points = corners.to_vec();
    if up.dot(toward) < 0.0 {
        points.reverse();
    }
    let fan: Vec<[usize; 3]> = (2..points.len()).map(|i| [0, i - 1, i]).collect();
    b.add(&points, &fan);
}

/// The hull's cross-section, across (x) and up (y), from the rim's one edge down round to the
/// other: `half` its half width at the rim, `top` its height, `bottom` its underside's.
fn section(make: Make, half: f32, top: f32, bottom: f32, lean: f32) -> Vec<Vec2> {
    if make == Make::Log {
        return (0..=LOG_SIDES)
            .map(|i| {
                let a = std::f32::consts::PI * i as f32 / LOG_SIDES as f32;
                Vec2::new(-half * a.cos(), top - (top - bottom) * a.sin())
            })
            .collect();
    }
    let foot = half * (1.0 - 2.0 * lean);
    vec![
        Vec2::new(-half, top),
        Vec2::new(-foot, bottom),
        Vec2::new(foot, bottom),
        Vec2::new(half, top),
    ]
}

/// Lays a trough standing on the ground at `at` with its long side along its own `x`, turned by
/// `yaw`, into `out`'s layers by colour.
pub(super) fn lay(
    out: &mut HashMap<[u8; 3], Builder>,
    (at, yaw): (Vec3, f32),
    size: Size,
    make: Make,
    holds: Holds,
) {
    let turn = Quat::from_rotation_y(yaw);
    let place = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let b = build(make);
    let (length, half, top) = (size.length / 2.0, size.width / 2.0, size.height);
    let wall = b.wall * size.width;
    // A low one has no room for feet.
    let raised = b.footing != Footing::None && top > 0.35;
    let bottom = if raised {
        top * (1.0 - b.hull)
    } else {
        -FOOT_M
    };
    let body = out.entry(b.colour).or_default();
    hull(
        body,
        &section(make, half, top, bottom, b.lean),
        length,
        turn,
        &place,
    );
    rim(body, [length, half], wall, top, turn, &place);
    if raised {
        footing(body, b.footing, [length, half], bottom, (at, turn));
    }
    let [x, z] = [length - wall, half - wall];
    match holds {
        Holds::Water => {
            let y = top - WATER_DROP_M;
            let quad = [(-x, -z), (x, -z), (x, z), (-x, z)].map(|(x, z)| place(x, y, z));
            facing(out.entry(WATER).or_default(), &quad, Vec3::Y);
        }
        Holds::Feed => hay(out.entry(HAY).or_default(), [x, z], top, &place),
    }
}

/// The hull's outside: its section drawn out along the trough, closed at both ends.
fn hull(
    b: &mut Builder,
    section: &[Vec2],
    length: f32,
    turn: Quat,
    place: &impl Fn(f32, f32, f32) -> Vec3,
) {
    let middle = (section[0] + section[section.len() - 1]) / 2.0;
    for pair in section.windows(2) {
        let out = (pair[0] + pair[1]) / 2.0 - middle;
        let quad = [
            place(-length, pair[0].y, pair[0].x),
            place(length, pair[0].y, pair[0].x),
            place(length, pair[1].y, pair[1].x),
            place(-length, pair[1].y, pair[1].x),
        ];
        facing(b, &quad, turn * Vec3::new(0.0, out.y, out.x));
    }
    for end in [-1.0, 1.0] {
        let face: Vec<Vec3> = section
            .iter()
            .map(|p| place(end * length, p.y, p.x))
            .collect();
        facing(b, &face, turn * Vec3::X * end);
    }
}

/// The walls' tops, `wall` m thick round a trough of half size `outer`, and their inner faces down
/// past what it holds.
fn rim(
    b: &mut Builder,
    outer: [f32; 2],
    wall: f32,
    top: f32,
    turn: Quat,
    place: &impl Fn(f32, f32, f32) -> Vec3,
) {
    const ROUND: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let inner = outer.map(|h| h - wall);
    let depth = WATER_DROP_M + 0.02;
    for k in 0..4 {
        let (p, q) = (ROUND[k], ROUND[(k + 1) % 4]);
        let corner = |c: (f32, f32), h: [f32; 2], y: f32| place(c.0 * h[0], y, c.1 * h[1]);
        let flat = [
            corner(p, outer, top),
            corner(q, outer, top),
            corner(q, inner, top),
            corner(p, inner, top),
        ];
        facing(b, &flat, Vec3::Y);
        let face = [
            corner(p, inner, top),
            corner(q, inner, top),
            corner(q, inner, top - depth),
            corner(p, inner, top - depth),
        ];
        let inward = -Vec3::new(p.0 + q.0, 0.0, p.1 + q.1);
        facing(b, &face, turn * inward);
    }
}

/// What carries the hull's underside, `bottom` m up.
fn footing(
    b: &mut Builder,
    kind: Footing,
    [length, half]: [f32; 2],
    bottom: f32,
    (at, turn): (Vec3, Quat),
) {
    // The feet reach into the hull, whose underside is round or leans in.
    let top = bottom + 0.06;
    let (centre_y, height) = ((top - FOOT_M) / 2.0, top + FOOT_M);
    let mut post = |x: f32, z: f32, size: [f32; 2]| {
        b.cuboid(
            at + turn * Vec3::new(x, centre_y, z),
            Vec3::new(size[0], height, size[1]),
            turn,
        );
    };
    for x in [-0.66, 0.66].map(|share| share * length) {
        match kind {
            Footing::Blocks => post(x, 0.0, [0.24, half * 1.5]),
            _ => [-0.6, 0.6]
                .into_iter()
                .for_each(|z| post(x, z * half, [0.07, 0.07])),
        }
    }
}

/// Hay heaped along the trough inside half size `[x, z]`, its ridge over the rim at `top`.
fn hay(b: &mut Builder, [x, z]: [f32; 2], top: f32, place: &impl Fn(f32, f32, f32) -> Vec3) {
    let low = top - WATER_DROP_M;
    let ridge = [-1.0, 1.0].map(|s| place(s * (x - z).max(x * 0.3), top + HAY_HEAP_M, 0.0));
    let edge = |sx: f32, sz: f32| place(sx * x, low, sz * z);
    for s in [-1.0, 1.0] {
        facing(
            b,
            &[edge(-1.0, s), edge(1.0, s), ridge[1], ridge[0]],
            Vec3::Y,
        );
        let end = ridge[usize::from(s > 0.0)];
        facing(b, &[edge(s, -1.0), edge(s, 1.0), end], Vec3::Y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::farms::Livestock;
    use timefly_core::settlement::troughs::{STREET_SIZE, size_for};

    fn drawn(size: Size, make: Make, holds: Holds) -> HashMap<[u8; 3], Builder> {
        let mut out = HashMap::new();
        lay(
            &mut out,
            (Vec3::new(3.0, 10.0, -2.0), 0.7),
            size,
            make,
            holds,
        );
        out
    }

    /// Every make, for every animal, keeps to its size over the ground and reaches down into it.
    #[test]
    fn a_trough_keeps_to_its_size_and_stands_in_the_ground() {
        let sizes = Livestock::ALL
            .map(size_for)
            .into_iter()
            .chain([STREET_SIZE]);
        for size in sizes {
            for make in Make::ALL {
                for holds in [Holds::Water, Holds::Feed] {
                    let layers = drawn(size, make, holds);
                    let points: Vec<Vec3> = layers
                        .values()
                        .flat_map(|b| b.positions())
                        .map(|p| Quat::from_rotation_y(-0.7) * (*p - Vec3::new(3.0, 10.0, -2.0)))
                        .collect();
                    let low = points.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                    let high = points.iter().map(|p| p.y).fold(f32::MIN, f32::max);
                    assert!((low + FOOT_M).abs() < 1e-3, "{make:?}: {low}");
                    assert!(high >= size.height - 1e-3 && high < size.height + 0.07);
                    for p in &points {
                        let grown = 1.13 * size.width / 2.0 + 1e-3;
                        assert!(p.x.abs() < size.length / 2.0 + 1e-3 && p.z.abs() < grown);
                    }
                }
            }
        }
    }

    /// The materials cull back faces: seen from outside and above, every face of the hull, rim and
    /// fill must turn toward the viewer.
    #[test]
    fn a_troughs_faces_turn_outward() {
        let centre = Vec3::new(3.0, 10.0, -2.0);
        for make in Make::ALL {
            let layers = drawn(STREET_SIZE, make, Holds::Water);
            let normal = |[a, b, c]: [Vec3; 3]| (b - a).cross(c - a).normalize();
            assert!(layers[&WATER].faces().all(|f| normal(f).y > 0.99));
            let hull = &layers[&build(make).colour];
            let outside = Quat::from_rotation_y(0.7) * Vec3::Z;
            // The long sides at the outer edge face out, and there is one on each side.
            for side in [-1.0, 1.0] {
                let outer = hull.faces().filter(|f| {
                    f.iter().any(|p| {
                        ((*p - centre).dot(outside) * side - STREET_SIZE.width / 2.0).abs() < 1e-3
                    }) && normal(*f).dot(outside).abs() > 0.5
                });
                let mut count = 0;
                for f in outer {
                    count += 1;
                    assert!(normal(f).dot(outside) * side > 0.0, "{make:?}");
                }
                assert!(count >= 2, "{make:?}: {count}");
            }
        }
    }
}
