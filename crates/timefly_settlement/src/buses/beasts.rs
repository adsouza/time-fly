//! The animals that draw the buses and carts: horses, mules, oxen and zebu, in rows, with their
//! harness and their stride.
use super::*;
use std::f32::consts::{PI, TAU};

use timefly_core::transport::buses::carts::{Beast, NOSE_M, ROW_M, Team as Hitch};
use timefly_geom::{oval, profile};

use super::wheels::{Body, back_axle, body};

/// How far (m) an animal goes in one stride, both diagonal pairs of legs once; the frames of it,
/// and the frame in which it stands.
const STRIDE_M: f32 = 1.9;
const FRAMES: usize = 8;

const HORN: [u8; 3] = [206, 196, 168];
const YOKE: [u8; 3] = [110, 80, 52];

/// The parts of a cart or horse bus that move.
pub struct Team {
    /// The pole or shafts, the reins and the front axle: over that axle.
    pub rig: Parts,
    /// A row of the animals but for their legs, with their harness, as they stand before that
    /// axle ([`timefly_core::transport::buses::drive::Bus::team`]).
    pub row: Parts,
    /// The pole that each further row pulls by, in its own place.
    pub leading: Parts,
    /// The animals' legs: through a stride, and last as they stand.
    pub legs: Vec<Parts>,
    /// The pairs of wheels: the front one over the front axle, unless there are but two wheels,
    /// and the back one in the cart's own place.
    pub front: Option<Wheels>,
    pub back: Wheels,
}

/// A pair of wheels about their axle, and where that is.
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

/// The coat of the animals before the cart `id`, and the colour of their manes and tails.
pub fn coat(beast: Beast, id: usize) -> [[u8; 3]; 2] {
    let coats = match beast {
        // Bay, chestnut and grey.
        Beast::Horse => [
            [[112, 64, 36], [36, 30, 27]],
            [[152, 82, 42], [150, 96, 56]],
            [[190, 186, 178], [140, 134, 128]],
        ],
        Beast::Mule => [
            [[84, 62, 48], [38, 30, 26]],
            [[128, 112, 96], [58, 48, 42]],
            [[60, 48, 42], [32, 26, 24]],
        ],
        Beast::Ox => [
            [[142, 78, 44], [96, 52, 32]],
            [[196, 172, 136], [150, 124, 92]],
            [[72, 54, 44], [40, 32, 28]],
        ],
        Beast::Zebu => [
            [[212, 206, 194], [92, 86, 80]],
            [[190, 172, 146], [96, 80, 66]],
            [[158, 154, 150], [66, 62, 60]],
        ],
    };
    coats[id % coats.len()]
}

/// How far (m) from their pole the animals of a row walk.
fn places(hitch: Hitch) -> Vec<f32> {
    match hitch.abreast {
        1 => vec![0.0],
        _ => vec![-abreast_m(hitch.beast), abreast_m(hitch.beast)],
    }
}

fn abreast_m(beast: Beast) -> f32 {
    match beast {
        Beast::Horse | Beast::Mule => 0.44,
        Beast::Ox | Beast::Zebu => 0.5,
    }
}

/// How far (m) from the point it turns about to the noses of a cart's nearest row.
fn reach(kind: Kind) -> f32 {
    let rows = kind.team().map_or(1, |t| t.rows);
    (kind.build().front_m - ROW_M * f64::from(rows - 1)) as f32
}

/// The animals and wheels of a cart or horse bus.
pub fn team(kind: Kind) -> Option<Team> {
    let (hitch, body) = (kind.team()?, body(kind)?);
    let middle = Vec3::X * (reach(kind) - NOSE_M as f32);
    let mut row = Shapes::default();
    for z in places(hitch) {
        beast(&mut row, hitch.beast, middle + Vec3::Z * z);
    }
    let cattle = matches!(hitch.beast, Beast::Ox | Beast::Zebu);
    if cattle && hitch.abreast > 1 {
        yoke(&mut row, middle);
    }
    let mut leading = Shapes::default();
    if hitch.rows > 1 {
        let back = middle + Vec3::new(0.5 - ROW_M as f32, 0.95, 0.0);
        let front = middle + Vec3::new(0.5, 1.0, 0.0);
        taper(leading.fixed(BLACK), back, front, 0.03, 0.03);
    }
    let legs = (0..=FRAMES).map(|frame| {
        let mut shapes = Shapes::default();
        for (k, z) in places(hitch).into_iter().enumerate() {
            let late = 0.3 * k as f32;
            let phase = TAU * (frame as f32 / FRAMES as f32 + late);
            let at = middle + Vec3::Z * z;
            legs(
                &mut shapes,
                hitch.beast,
                at,
                (frame < FRAMES).then_some(phase),
            );
        }
        shapes.parts()
    });
    let wheels = |radius: f32, axle: Vec3| {
        let mut shapes = Shapes::default();
        for z in [-body.apart, body.apart] {
            wheels::wheel(&mut shapes, body.rim, radius, z);
        }
        Wheels {
            parts: shapes.parts(),
            axle,
        }
    };
    let [front, back] = body.wheels;
    let mut rig = Shapes::default();
    if front > 0.0 {
        pole(&mut rig, kind, &body);
    }
    Some(Team {
        rig: rig.parts(),
        row: row.parts(),
        leading: leading.parts(),
        legs: legs.collect(),
        front: (front > 0.0).then(|| wheels(front, Vec3::Y * front)),
        back: wheels(back, back_axle(kind, &body)),
    })
}

/// The box (centre and half size, m) that a fly bumps into round a row of animals, in the row's
/// own place.
pub fn solid(kind: Kind) -> (Vec3, Vec3) {
    let across = kind.team().map_or(0.0, |t| places(t)[0].abs());
    let half = Vec3::new(1.15, 0.85, across + 0.34);
    (Vec3::new(reach(kind) - half.x, half.y, 0.0), half)
}

/// The front axle, the pole or shafts from it, the bar the animals pull by and their traces and
/// reins.
fn pole(shapes: &mut Shapes, kind: Kind, body: &Body) {
    let Some(hitch) = kind.team() else { return };
    let reach = reach(kind);
    let middle = reach - NOSE_M as f32;
    // The front axle's place along the bus.
    let pivot = (kind.build().length_m / 2.0 - kind.build().front_m) as f32;
    let axle = body.wheels[0];
    let black = shapes.fixed(BLACK);
    let across = |z: f32| Vec3::new(0.0, axle, z);
    taper(black, across(-body.apart), across(body.apart), 0.035, 0.035);
    block(black, [0.0, axle + 0.16, 0.0], [0.5, 0.06, 1.2]);
    let wood = shapes.fixed(WOOD);
    let shafts: &[f32] = if hitch.abreast == 1 {
        &[-0.36, 0.36]
    } else {
        &[0.0]
    };
    for z in shafts {
        let from = Vec3::new(0.0, axle + 0.1, *z);
        let tip = Vec3::new(middle + 0.6, 1.0, *z * 0.9);
        taper(wood, from, tip, 0.045, 0.032);
    }
    let bar = middle - 1.05;
    block(
        wood,
        [bar, axle + 0.24, 0.0],
        [0.07, 0.07, 0.75 * f32::from(hitch.abreast)],
    );
    if matches!(hitch.beast, Beast::Ox | Beast::Zebu) {
        return;
    }
    let black = shapes.fixed(BLACK);
    for z in places(hitch) {
        for side in [-0.27, 0.27] {
            let from = Vec3::new(bar, axle + 0.26, z + side);
            let to = Vec3::new(middle + 0.55, 1.12, z + side);
            taper(black, from, to, 0.016, 0.016);
        }
        let [x, y, hands] = body.hands();
        let hands = Vec3::new(x - pivot, y, hands + z * 0.2);
        reins(black, Vec3::new(middle, 0.0, z), hands);
    }
}

/// The reins of the horse whose middle is over `at`, from its bit to the driver's hands.
pub(super) fn reins(black: &mut Builder, at: Vec3, hands: Vec3) {
    taper(black, at + Vec3::new(1.18, 1.52, 0.0), hands, 0.009, 0.009);
}

/// The beam across the necks of a pair of oxen, with the bows under them.
fn yoke(shapes: &mut Shapes, at: Vec3) {
    let x = at.x + 0.66;
    let wood = shapes.fixed(YOKE);
    taper(
        wood,
        Vec3::new(x, 1.5, -0.86),
        Vec3::new(x, 1.5, 0.86),
        0.055,
        0.055,
    );
    for z in [-0.5, 0.5] {
        for side in [-0.2, 0.2] {
            let top = Vec3::new(x, 1.5, z + side);
            taper(wood, top, top - Vec3::Y * 0.55, 0.018, 0.018);
        }
    }
}

fn beast(shapes: &mut Shapes, beast: Beast, at: Vec3) {
    match beast {
        Beast::Horse => horse(shapes, at, 0.13),
        Beast::Mule => horse(shapes, at, 0.27),
        Beast::Ox => cow(shapes, at, false),
        Beast::Zebu => cow(shapes, at, true),
    }
}

/// A harness horse without its legs, `at` the ground under its middle: head up, tail docked, in
/// a collar and blinkers. Its ears are `ears_m` long.
fn horse(shapes: &mut Shapes, at: Vec3, ears_m: f32) {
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
        taper(coat, ear, ear + Vec3::new(0.0, ears_m, 0.0), 0.03, 0.006);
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

/// An ox without its legs, its head low before the yoke, or a zebu, with its hump and its tall
/// horns.
fn cow(shapes: &mut Shapes, at: Vec3, humped: bool) {
    let v = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    let (withers, poll, muzzle) = (v(0.55, 1.2, 0.0), v(0.98, 1.38, 0.0), v(1.25, 1.05, 0.0));
    let coat = shapes.of(Paint::Coat);
    let trunk = [
        [-0.86, 1.12, 0.16, 0.14],
        [-0.72, 1.08, 0.33, 0.27],
        [-0.25, 1.0, 0.38, 0.32],
        [0.25, 1.02, 0.37, 0.29],
        [0.58, 1.08, 0.31, 0.21],
        [0.74, 1.12, 0.17, 0.13],
    ];
    profile(coat, &trunk.map(|[x, y, h, w]| [at.x + x, y, h, w]), at.z);
    taper(coat, withers, poll, 0.24, 0.14);
    taper(coat, poll + Vec3::new(0.0, 0.02, 0.0), muzzle, 0.14, 0.085);
    // The skin that hangs under its neck.
    oval(coat, v(0.74, 0.92, 0.0), Vec3::new(0.2, 0.22, 0.04));
    if humped {
        oval(coat, v(0.44, 1.46, 0.0), Vec3::new(0.21, 0.19, 0.12));
    }
    for z in [-1.0, 1.0] {
        let ear = poll + Vec3::new(-0.03, -0.02, 0.12 * z);
        let droop = Vec3::new(-0.05, if humped { -0.16 } else { -0.03 }, 0.17 * z);
        taper(coat, ear, ear + droop, 0.05, 0.02);
    }
    let mane = shapes.of(Paint::Mane);
    oval(mane, muzzle, Vec3::new(0.07, 0.075, 0.08));
    taper(mane, v(-0.86, 1.22, 0.0), v(-0.94, 0.6, 0.0), 0.03, 0.022);
    oval(mane, v(-0.94, 0.52, 0.0), Vec3::new(0.05, 0.12, 0.05));
    let horn = shapes.fixed(HORN);
    for z in [-1.0, 1.0] {
        let bend = |x: f32, y: f32, out: f32| poll + Vec3::new(x, y, out * z);
        let [a, b, c] = if humped {
            [
                bend(0.0, 0.1, 0.07),
                bend(-0.06, 0.34, 0.22),
                bend(-0.02, 0.6, 0.17),
            ]
        } else {
            [
                bend(0.0, 0.08, 0.09),
                bend(0.03, 0.14, 0.33),
                bend(0.12, 0.32, 0.4),
            ]
        };
        taper(horn, a, b, 0.034, 0.025);
        taper(horn, b, c, 0.025, 0.006);
    }
}

/// An animal's four legs: diagonal pairs swing together. `phase` is how far through its stride it
/// is (radians), or `None` as it stands.
fn legs(shapes: &mut Shapes, beast: Beast, at: Vec3, phase: Option<f32>) {
    let (hip_m, swing_m) = match beast {
        Beast::Horse | Beast::Mule => (1.08, 0.42),
        Beast::Ox | Beast::Zebu => (0.94, 0.34),
    };
    for (hip, half, fore) in [(0.5, 0.0, true), (-0.58, PI, false)] {
        for (z, other) in [(-0.14, 0.0), (0.14, PI)] {
            let (swing, lift) = phase.map_or((0.0, 0.0), |p| {
                let (sin, cos) = (p + half + other).sin_cos();
                // Forward with the hoof up, and back with it on the ground.
                (swing_m * sin, cos.max(0.0))
            });
            let top = at + Vec3::new(hip, hip_m, z);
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

#[cfg(test)]
mod tests {
    use super::super::tests::points;
    use super::*;

    fn all(parts: &Parts) -> Vec<Vec3> {
        parts.iter().flat_map(|(_, m)| points(m)).collect()
    }

    fn drawn() -> impl Iterator<Item = (Kind, Team)> {
        Kind::every().filter_map(|kind| Some((kind, team(kind)?)))
    }

    #[test]
    fn the_animals_reach_from_the_axle_to_the_front_of_the_cart() {
        for (kind, team) in drawn() {
            let nose = all(&team.row).iter().map(|p| p.x).fold(0.0, f32::max);
            assert!((nose - reach(kind)).abs() < 0.08, "{kind:?} {nose}");
            let (centre, half) = solid(kind);
            assert!((centre.x + half.x - reach(kind)).abs() < 1e-4);
            for parts in &team.legs {
                for p in all(parts) {
                    assert!(p.z.abs() < half.z, "{kind:?} {p}");
                    assert!(p.x > centre.x - half.x - 0.35, "{kind:?} {p}");
                }
            }
        }
        assert!(team(Kind::Routemaster).is_none());
        assert_eq!(drawn().count(), 20);
    }

    #[test]
    fn hooves_are_on_the_road_and_never_under_it() {
        for (kind, team) in drawn() {
            assert_eq!(team.legs.len(), FRAMES + 1);
            for parts in &team.legs {
                let low = all(parts).iter().map(|p| p.y).fold(9.0, f32::min);
                assert!((-0.01..0.03).contains(&low), "{kind:?} {low}");
            }
            for wheels in team.front.iter().chain([&team.back]) {
                let low = all(&wheels.parts).iter().map(|p| p.y).fold(9.0, f32::min);
                assert!((wheels.axle.y + low).abs() < 0.02, "{kind:?} {low}");
            }
        }
    }

    #[test]
    fn two_wheels_have_no_front_axle_and_long_teams_a_pole_between_their_rows() {
        for (kind, team) in drawn() {
            let Kind::Cart(cart) = kind else { continue };
            assert_eq!(team.front.is_none(), cart.two_wheeled(), "{cart:?}");
            assert_eq!(team.rig.is_empty(), cart.two_wheeled(), "{cart:?}");
            assert_eq!(team.leading.is_empty(), cart.team().rows == 1, "{cart:?}");
        }
    }

    #[test]
    fn legs_and_wheels_go_with_the_road() {
        let team = team(Kind::GardenSeat).unwrap();
        let (front, back) = (team.front.unwrap(), team.back);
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
}
