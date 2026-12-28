//! The horse buses: the knifeboard bus of the 1850s and the garden seat bus of the 1880s, with
//! the pair of horses each has before it. The horses, the pole between them and the front wheels
//! turn about the front axle, so they are modelled apart ([`team`]), standing over it.
use super::*;
use std::f32::consts::{PI, TAU};

use timefly_geom::{oval, profile};

/// A horse bus's body.
pub struct Body {
    /// Its highest point, and half its width (m).
    pub top: f32,
    pub side: f32,
    /// Where it starts behind its horses, and where its saloon ends (m along the bus).
    pub front: f32,
    pub back: f32,
    /// How high its line's name stands, and how far out, and the same for its destination (m).
    pub name: (f32, f32),
    pub end: (f32, f32),
    /// The radii (m) of its front and back wheels, and how far apart a pair is.
    wheels: [f32; 2],
    apart: f32,
    /// The colour of the wheels: the General had them all yellow by the end of the century.
    spokes: Paint,
}

pub const KNIFEBOARD: Body = Body {
    top: 3.02,
    side: 1.0,
    front: 0.5,
    back: -3.0,
    name: (1.19, 0.915),
    end: (2.05, 0.93),
    wheels: [0.44, 0.58],
    apart: 0.93,
    spokes: Paint::Livery,
};
pub const GARDEN_SEAT: Body = Body {
    top: 3.4,
    side: 1.15,
    front: 0.82,
    back: -2.7,
    name: (1.28, 0.975),
    end: (2.68, 1.135),
    wheels: [0.46, 0.62],
    apart: 1.02,
    spokes: Paint::Fixed(YELLOW),
};

pub fn body(kind: Kind) -> Option<&'static Body> {
    match kind {
        Kind::Knifeboard => Some(&KNIFEBOARD),
        Kind::GardenSeat => Some(&GARDEN_SEAT),
        _ => None,
    }
}

/// Where a horse bus's body starts, behind its horses.
pub(super) fn body_front(kind: Kind) -> Option<f32> {
    body(kind).map(|b| b.front)
}

/// The colours of the lines in [`routes`]' order. The Royal Blues, and the red Favorite, are in
/// Moore's "Omnibuses and Cabs" (1902); the others are from the colours he lists.
const LIVERIES: [[u8; 3]; 5] = [
    [34, 58, 118],
    [150, 34, 30],
    [44, 88, 54],
    [88, 54, 36],
    [196, 158, 58],
];

pub(super) fn livery(route: usize) -> [u8; 3] {
    LIVERIES[route % LIVERIES.len()]
}

/// The coats of a team, with its manes and tails: bay, chestnut and grey.
pub const COATS: [([u8; 3], [u8; 3]); 3] = [
    ([112, 64, 36], [36, 30, 27]),
    ([152, 82, 42], [150, 96, 56]),
    ([190, 186, 178], [140, 134, 128]),
];

/// The saloon: panels that lean out from the floor, windows, and a cornice.
fn saloon(shapes: &mut Shapes, [front, back]: [f32; 2], side: f32, ys: [f32; 5]) {
    let [floor, waist, sill, head, roof] = ys;
    let b = -back;
    let paint = shapes.of(Paint::Livery);
    hull(
        paint,
        &[
            level(floor, front - 0.1, b, side - 0.2, 0.03),
            level(waist, front, b, side - 0.04, 0.03),
            level(sill, front, b, side, 0.03),
        ],
    );
    hull(
        paint,
        &[
            level(head, front, b, side, 0.03),
            level(roof, front, b, side, 0.03),
        ],
    );
    hull(
        shapes.fixed(GLASS),
        &[
            level(sill, front - 0.02, b - 0.02, side - 0.03, 0.03),
            level(head, front - 0.02, b - 0.02, side - 0.03, 0.03),
        ],
    );
    let (y, high) = ((sill + head) / 2.0, head - sill);
    for k in 0..=5 {
        let x = (back + 0.05).lerp(front - 0.05, k as f32 / 5.0);
        for z in [-side + 0.02, side - 0.02] {
            block(shapes.fixed(CREAM), [x, y, z], [0.08, high, 0.05]);
        }
    }
    for z in [-side + 0.05, 0.0, side - 0.05] {
        block(
            shapes.fixed(CREAM),
            [front - 0.02, y, z],
            [0.05, high, 0.08],
        );
    }
    // The door at the back.
    let black = shapes.fixed(BLACK);
    span(
        black,
        [back - 0.015, floor + 0.05, -0.34],
        [back, head, 0.34],
    );
}

/// The driver's bench and footboard, up at the roof's front, and the lamp below.
fn box_seat(shapes: &mut Shapes, front: f32, deck: f32) {
    let wood = shapes.fixed(WOOD);
    block(wood, [front - 0.3, deck + 0.42, 0.0], [0.42, 0.07, 1.0]);
    block(wood, [front - 0.52, deck + 0.66, 0.0], [0.06, 0.42, 1.0]);
    let paint = shapes.of(Paint::Livery);
    block(paint, [front - 0.3, deck + 0.2, 0.0], [0.36, 0.38, 0.9]);
    block(paint, [front, deck - 0.06, 0.0], [0.26, 0.05, 1.1]);
    block(paint, [front + 0.12, deck + 0.04, 0.0], [0.04, 0.24, 1.1]);
    for z in [-0.62, 0.62] {
        block(
            shapes.fixed(GREY),
            [front + 0.03, deck - 0.5, z],
            [0.12, 0.2, 0.12],
        );
    }
}

/// The back axle and its springs.
fn running_gear(shapes: &mut Shapes, kind: Kind, body: &Body, floor: f32) {
    let axle = back_axle(kind, body);
    let ends = [-1.0, 1.0].map(|s| axle + Vec3::Z * (s * body.apart));
    let black = shapes.fixed(BLACK);
    taper(black, ends[0], ends[1], 0.035, 0.035);
    for z in [-0.6, 0.6] {
        let (y, high) = ((axle.y + floor) / 2.0, floor - axle.y);
        block(black, [axle.x, y, z], [0.8, 0.05, 0.06]);
        block(black, [axle.x, y, z], [0.1, high, 0.06]);
    }
}

fn back_axle(kind: Kind, body: &Body) -> Vec3 {
    let build = kind.build();
    let x = build.length_m / 2.0 - build.front_m - build.wheelbase_m;
    Vec3::new(x as f32, body.wheels[1], 0.0)
}

/// Seats back to back along the roof's middle, reached by iron rungs beside the door.
pub(super) fn knifeboard(shapes: &mut Shapes) {
    let body = &KNIFEBOARD;
    let (front, back, side) = (body.front - 0.25, body.back, 0.92);
    let floor = 0.72;
    saloon(shapes, [front, back], side, [floor, 1.05, 1.32, 1.9, 2.16]);
    hull(
        shapes.fixed(CREAM),
        &[
            level(2.16, front + 0.12, -back + 0.06, side + 0.07, 0.06),
            level(2.21, front + 0.12, -back + 0.06, side + 0.07, 0.06),
            level(2.3, front, -back - 0.04, 0.45, 0.06),
        ],
    );
    let middle = (front - 0.6 + back) / 2.0;
    let long = front - 0.6 - back - 0.2;
    let wood = shapes.fixed(WOOD);
    block(wood, [middle, 2.42, 0.0], [long, 0.3, 0.34]);
    block(wood, [middle, 2.59, 0.0], [long, 0.05, 0.86]);
    block(wood, [middle, 2.8, 0.0], [long, 0.44, 0.06]);
    box_seat(shapes, front + 0.2, 2.1);
    // The conductor's step, and the rungs up.
    let black = shapes.fixed(BLACK);
    block(black, [back - 0.17, 0.46, -0.1], [0.34, 0.05, 1.0]);
    for z in [-0.4, 0.2] {
        block(black, [back - 0.1, 0.6, z], [0.04, 0.3, 0.04]);
    }
    for k in 0..6 {
        let y = 0.9 + 0.26 * k as f32;
        block(black, [back - 0.09, y, 0.62], [0.03, 0.03, 0.34]);
        for z in [0.46, 0.78] {
            block(black, [back - 0.05, y, z], [0.1, 0.03, 0.03]);
        }
    }
    let rail = [
        Vec3::new(back - 0.1, 2.2, 0.46),
        Vec3::new(back - 0.1, body.top, 0.46),
    ];
    taper(black, rail[0], rail[1], 0.018, 0.018);
    running_gear(shapes, Kind::Knifeboard, body, floor);
}

/// Benches across the roof with an aisle between them, boards along its edge, and a stair up
/// from the platform at the back.
pub(super) fn garden_seat(shapes: &mut Shapes) {
    let body = &GARDEN_SEAT;
    let (front, back, side) = (body.front - 0.2, body.back, 0.98);
    let (floor, deck) = (0.78, 2.36);
    saloon(
        shapes,
        [front, back],
        side,
        [floor, 1.12, 1.42, 2.02, deck - 0.06],
    );
    let end = -(Kind::GardenSeat.build().length_m as f32) / 2.0;
    let wood = shapes.fixed(WOOD);
    span(
        wood,
        [back + 0.02, deck - 0.06, -body.side + 0.05],
        [front + 0.14, deck, body.side - 0.05],
    );
    span(
        wood,
        [end + 0.35, deck - 0.06, -body.side + 0.05],
        [back + 0.02, deck, 0.2],
    );
    // The boards that carry the ends of the route.
    let z = body.side - 0.02;
    let boards = shapes.fixed(CREAM);
    for z in [-z, z] {
        span(
            boards,
            [back, deck + 0.06, z - 0.015],
            [front + 0.14, deck + 0.5, z + 0.015],
        );
    }
    span(
        boards,
        [end + 0.35, deck + 0.06, -z - 0.015],
        [back, deck + 0.5, -z + 0.015],
    );
    for row in 0..5 {
        let x = back + 0.25 + 0.62 * row as f32;
        for z in [-0.6, 0.6] {
            let wood = shapes.fixed(WOOD);
            for slat in 0..4 {
                let along = 0.1 * slat as f32;
                block(wood, [x + along, deck + 0.44, z], [0.07, 0.03, 0.8]);
                let (lean, up) = (0.025 * slat as f32, 0.13 * slat as f32);
                let y = deck + 0.6 + up;
                block(wood, [x - 0.1 - lean, y, z], [0.03, 0.08, 0.8]);
            }
            let black = shapes.fixed(BLACK);
            for side in [-0.34, 0.34] {
                block(black, [x + 0.12, deck + 0.22, z + side], [0.3, 0.44, 0.03]);
                let y = deck + 0.7;
                block(black, [x - 0.12, y, z + side], [0.03, 0.68, 0.03]);
            }
        }
    }
    // The rail round the seats, over the boards.
    let black = shapes.fixed(BLACK);
    let y = body.top - 0.43;
    for z in [-z, z] {
        let ends = [back, front + 0.1].map(|x| Vec3::new(x, y, z));
        taper(black, ends[0], ends[1], 0.018, 0.018);
        for k in 0..5 {
            let x = back.lerp(front + 0.1, k as f32 / 4.0);
            block(black, [x, deck + 0.3, z], [0.03, 0.6, 0.03]);
        }
    }
    box_seat(shapes, front + 0.06, deck - 0.1);
    let platform = shapes.fixed(WOOD);
    span(
        platform,
        [end + 0.08, 0.5, -0.95],
        [back + 0.05, 0.58, 0.95],
    );
    let step = shapes.fixed(BLACK);
    block(step, [end + 0.5, 0.34, -0.9], [0.5, 0.04, 0.24]);
    block(step, [end + 0.5, 0.44, -0.94], [0.04, 0.2, 0.04]);
    let round = Vec3::new(end + 0.98, 0.0, 0.0);
    ns::stair(shapes, Paint::Livery, (round, [0.4, 0.95]), [0.58, deck]);
    running_gear(shapes, Kind::GardenSeat, body, floor);
}

/// How far (m) a horse goes in one stride, both diagonal pairs of legs once; the frames of it,
/// and the frame in which it stands.
const STRIDE_M: f32 = 1.9;
const FRAMES: usize = 8;

/// The parts of a horse bus that move.
pub struct Team {
    /// The horses but for their legs, the pole and the harness: over the front axle.
    pub horses: Parts,
    /// The horses' legs: through a stride, and last as they stand.
    pub legs: Vec<Parts>,
    /// The pairs of wheels, about their axles, and where these are: over the front axle, and in
    /// the bus's own place.
    pub wheels: [Wheels; 2],
}

pub struct Wheels {
    pub parts: Parts,
    pub axle: Vec3,
}

/// How far round (radians) a wheel of this radius (m) is once the bus has come `driven_m`.
pub fn rolled(radius: f32, driven_m: f64) -> f32 {
    let round = f64::from(radius * TAU);
    -(driven_m.rem_euclid(round) / round) as f32 * TAU
}

/// Which of a team's [`Team::legs`] shows once the bus has come `driven_m` at `speed` m/s.
pub fn gait(driven_m: f64, speed: f64) -> usize {
    if speed < 0.15 {
        return FRAMES;
    }
    let round = driven_m.rem_euclid(f64::from(STRIDE_M)) / f64::from(STRIDE_M);
    (round * FRAMES as f64) as usize % FRAMES
}

/// The horses and wheels of a horse bus.
pub fn team(kind: Kind) -> Option<Team> {
    let body = body(kind)?;
    let reach = kind.build().front_m as f32;
    let mut horses = Shapes::default();
    pole(&mut horses, kind, body);
    for z in [-ABREAST_M, ABREAST_M] {
        horse(&mut horses, Vec3::new(reach - NOSE_M, 0.0, z));
    }
    let legs = (0..=FRAMES).map(|frame| {
        let mut shapes = Shapes::default();
        for (z, late) in [(-ABREAST_M, 0.0), (ABREAST_M, 0.3)] {
            let at = Vec3::new(reach - NOSE_M, 0.0, z);
            let phase = TAU * (frame as f32 / FRAMES as f32 + late);
            legs(&mut shapes, at, (frame < FRAMES).then_some(phase));
        }
        shapes.parts()
    });
    let wheels = |radius: f32, axle: Vec3| {
        let mut shapes = Shapes::default();
        for z in [-body.apart, body.apart] {
            wheel(&mut shapes, radius, z, body.spokes);
        }
        Wheels {
            parts: shapes.parts(),
            axle,
        }
    };
    let [front, back] = body.wheels;
    Some(Team {
        legs: legs.collect(),
        wheels: [
            wheels(front, Vec3::Y * front),
            wheels(back, back_axle(kind, body)),
        ],
        horses: horses.parts(),
    })
}

/// The box (centre and half size, m) that a fly bumps into round the horses, over the front
/// axle.
pub fn solid(kind: Kind) -> (Vec3, Vec3) {
    let reach = kind.build().front_m as f32;
    let half = Vec3::new(1.15, 0.85, ABREAST_M + 0.28);
    (Vec3::new(reach - half.x, half.y, 0.0), half)
}

/// How far (m) each horse walks from the pole, and its nose before its middle.
const ABREAST_M: f32 = 0.44;
const NOSE_M: f32 = 1.32;

/// The pole from the front axle, the bar the horses pull by and their traces and reins.
fn pole(shapes: &mut Shapes, kind: Kind, body: &Body) {
    let reach = kind.build().front_m as f32;
    // The front axle's place along the bus.
    let pivot = kind.build().length_m as f32 / 2.0 - reach;
    let axle = body.wheels[0];
    let black = shapes.fixed(BLACK);
    let across = |z: f32| Vec3::new(0.0, axle, z);
    taper(black, across(-body.apart), across(body.apart), 0.035, 0.035);
    block(black, [0.0, axle + 0.16, 0.0], [0.5, 0.06, 1.2]);
    let rump = reach - NOSE_M - 0.75;
    let wood = shapes.fixed(WOOD);
    let tip = Vec3::new(reach - 0.72, 1.0, 0.0);
    taper(wood, Vec3::new(0.0, axle + 0.1, 0.0), tip, 0.045, 0.032);
    let bar = rump - 0.3;
    block(wood, [bar, axle + 0.24, 0.0], [0.07, 0.07, 1.5]);
    let black = shapes.fixed(BLACK);
    for z in [-ABREAST_M, ABREAST_M] {
        for side in [-0.27, 0.27] {
            let from = Vec3::new(bar, axle + 0.26, z + side);
            let to = Vec3::new(reach - NOSE_M + 0.55, 1.12, z + side);
            taper(black, from, to, 0.016, 0.016);
        }
        // The reins, from the bit up to the driver.
        let bit = Vec3::new(reach - 0.14, 1.52, z);
        let hands = Vec3::new(body.front - 0.1 - pivot, body.top - 0.35, z * 0.25);
        taper(black, bit, hands, 0.009, 0.009);
    }
}

/// A harness horse without its legs, `at` the ground under its middle: head up, tail docked, in
/// a collar and blinkers.
fn horse(shapes: &mut Shapes, at: Vec3) {
    let v = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    let (withers, poll, muzzle) = (v(0.5, 1.24, 0.0), v(0.93, 1.92, 0.0), v(1.24, 1.56, 0.0));
    let coat = shapes.of(Paint::Coat);
    let trunk = [
        [-0.76, 1.2, 0.17, 0.15],
        [-0.62, 1.21, 0.3, 0.25],
        [-0.2, 1.17, 0.32, 0.27],
        [0.25, 1.18, 0.33, 0.25],
        [0.55, 1.24, 0.28, 0.21],
        [0.68, 1.29, 0.16, 0.13],
    ];
    profile(coat, &trunk.map(|[x, y, h, w]| [at.x + x, y, h, w]), at.z);
    taper(coat, withers, poll - Vec3::new(0.02, 0.03, 0.0), 0.22, 0.11);
    taper(coat, poll, muzzle, 0.115, 0.07);
    oval(coat, muzzle, Vec3::new(0.08, 0.075, 0.07));
    for z in [-0.06, 0.06] {
        let ear = poll + Vec3::new(-0.02, 0.08, z);
        taper(coat, ear, ear + Vec3::new(0.0, 0.13, 0.0), 0.03, 0.006);
    }
    let mane = shapes.of(Paint::Mane);
    for k in 0..6 {
        let t = k as f32 / 5.0;
        let p = withers.lerp(poll, t) + Vec3::new(-0.1, 0.12, 0.0) * (1.0 - 0.3 * t);
        oval(mane, p, Vec3::new(0.08, 0.07, 0.03));
    }
    taper(mane, v(-0.76, 1.33, 0.0), v(-0.92, 0.95, 0.0), 0.06, 0.05);
    let black = shapes.fixed(BLACK);
    // The collar, the pad on its back, and the bridle's blinkers.
    let lean = Vec3::new(0.12, 0.5, 0.0).normalize() * 0.05;
    let neck = v(0.6, 1.33, 0.0);
    taper(black, neck - lean, neck + lean, 0.29, 0.27);
    block(black, [at.x + 0.12, 1.2, at.z], [0.1, 0.72, 0.55]);
    for z in [-0.11, 0.11] {
        let p = poll.lerp(muzzle, 0.3) + Vec3::Z * z;
        block(black, p.into(), [0.12, 0.1, 0.02]);
    }
}

/// A horse's four legs: diagonal pairs swing together. `phase` is how far through its stride it
/// is (radians), or `None` as it stands.
fn legs(shapes: &mut Shapes, at: Vec3, phase: Option<f32>) {
    for (hip, half, fore) in [(0.5, 0.0, true), (-0.58, PI, false)] {
        for (z, other) in [(-0.14, 0.0), (0.14, PI)] {
            let (swing, lift) = phase.map_or((0.0, 0.0), |p| {
                let (sin, cos) = (p + half + other).sin_cos();
                // Forward with the hoof up, and back with it on the ground.
                (0.42 * sin, cos.max(0.0))
            });
            let top = at + Vec3::new(hip, 1.08, z);
            let hoof = at + Vec3::new(hip + swing, 0.06 + 0.2 * lift, z);
            // A foreleg's knee bends forward, a hind leg's hock back.
            let bend = if fore { 0.03 + 0.16 * lift } else { -0.1 };
            let knee = top.lerp(hoof, 0.55) + Vec3::new(bend, 0.1 * lift, 0.0);
            let coat = shapes.of(Paint::Coat);
            taper(coat, top, knee, 0.12, 0.062);
            taper(coat, knee, hoof, 0.058, 0.042);
            let foot = hoof - Vec3::Y * 0.055;
            taper(shapes.fixed(BLACK), hoof, foot, 0.05, 0.066);
        }
    }
}

/// A wheel of wooden spokes in an iron tyre about the axle, its middle `z` along it.
fn wheel(shapes: &mut Shapes, radius: f32, z: f32, spokes: Paint) {
    const FELLOES: usize = 16;
    const SPOKES: usize = 10;
    let at = |t: f32, r: f32| {
        let (sin, cos) = (TAU * t).sin_cos();
        Vec3::new(cos * r, sin * r, z)
    };
    for k in 0..FELLOES {
        let t = k as f32 / FELLOES as f32;
        let turn = Quat::from_rotation_z(TAU * t);
        let long = TAU * radius / FELLOES as f32 * 1.06;
        for (paint, r, deep, wide) in [
            (Paint::Fixed(BLACK), radius - 0.012, 0.024, 0.07),
            (spokes, radius - 0.05, 0.055, 0.06),
        ] {
            let size = Vec3::new(deep, long, wide);
            shapes.of(paint).cuboid(at(t, r), size, turn);
        }
    }
    let wood = shapes.of(spokes);
    for k in 0..SPOKES {
        let t = k as f32 / SPOKES as f32;
        taper(wood, at(t, 0.05), at(t, radius - 0.05), 0.022, 0.016);
    }
    let axle = Vec3::Z * 0.1;
    let hub = Vec3::Z * z;
    taper(wood, hub - axle, hub + axle, 0.085, 0.085);
}

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;

    const HORSE_BUSES: [Kind; 2] = [Kind::Knifeboard, Kind::GardenSeat];

    fn all(parts: &Parts) -> Vec<Vec3> {
        parts.iter().flat_map(|(_, m)| points(m)).collect()
    }

    #[test]
    fn the_horses_reach_from_the_axle_to_the_front_of_the_bus() {
        for kind in HORSE_BUSES {
            let team = team(kind).unwrap();
            let reach = kind.build().front_m as f32;
            let nose = all(&team.horses).iter().map(|p| p.x).fold(0.0, f32::max);
            assert!((nose - reach).abs() < 0.06, "{nose} {reach}");
            let (centre, half) = solid(kind);
            assert!((centre.x + half.x - reach).abs() < 1e-4);
            for parts in &team.legs {
                for p in all(parts) {
                    assert!((p.z.abs() - half.z) < 0.0 && p.x > 0.8, "{p}");
                }
            }
        }
        assert!(team(Kind::Routemaster).is_none());
    }

    #[test]
    fn hooves_are_on_the_road_and_never_under_it() {
        let team = team(Kind::GardenSeat).unwrap();
        assert_eq!(team.legs.len(), FRAMES + 1);
        for parts in &team.legs {
            let low = all(parts).iter().map(|p| p.y).fold(9.0, f32::min);
            assert!((-0.01..0.03).contains(&low), "{low}");
        }
        for wheels in &team.wheels {
            let low = all(&wheels.parts).iter().map(|p| p.y).fold(9.0, f32::min);
            assert!((wheels.axle.y + low).abs() < 0.02, "{low}");
        }
    }

    #[test]
    fn legs_and_wheels_go_with_the_road() {
        let team = team(Kind::GardenSeat).unwrap();
        let [front, back] = &team.wheels;
        // Forward: the top of a wheel goes ahead.
        let quarter = f64::from(front.axle.y) * std::f64::consts::FRAC_PI_2;
        let turned = Quat::from_rotation_z(rolled(front.axle.y, quarter)) * Vec3::Y;
        assert!(turned.distance(Vec3::X) < 1e-4, "{turned}");
        assert!(rolled(back.axle.y, quarter).abs() < rolled(front.axle.y, quarter).abs());
        assert_eq!(gait(5.0, 0.0), FRAMES);
        let mut seen: Vec<usize> = (0..40).map(|k| gait(0.05 * f64::from(k), 3.0)).collect();
        seen.dedup();
        assert_eq!(seen[..FRAMES], [0, 1, 2, 3, 4, 5, 6, 7]);
    }

    #[test]
    fn every_line_has_a_colour() {
        assert_eq!(routes(Kind::Knifeboard).len(), LIVERIES.len());
    }
}
