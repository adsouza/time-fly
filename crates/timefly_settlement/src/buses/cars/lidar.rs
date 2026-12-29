//! What a car sees with that drives itself: the dome on its roof, under which a long-range lidar
//! turns, and the small ones at its corners.
//!
//! After photographs of Waymo's cars, and SlashGear's account of what is in the dome.
use super::*;

pub(super) const WHITE: [u8; 3] = [238, 240, 241];
pub(super) const PALE_BLUE: [u8; 3] = [178, 204, 220];
const DARK: [u8; 3] = [30, 31, 35];
/// The windows that the lidar looks out of.
const LENS: [u8; 3] = [92, 104, 126];
const GREEN: [u8; 3] = [96, 232, 196];

/// The dome (m): how high its foot is over the roof, its height with that, and its radius.
const FOOT_M: f32 = 0.09;
pub(super) const OVER_ROOF_M: f32 = 0.44;
const RADIUS: f32 = 0.24;
/// How often it turns in a second. The real ones turn ten times, which no screen can show.
pub const TURNS_A_SECOND: f32 = 1.6;

/// The part of a lidar that turns, about an upright axis through its origin.
pub struct Spinner {
    pub parts: Parts,
    /// Where on the car it goes.
    pub at: Vec3,
}

/// How far ahead of the car's middle the dome is.
const fn dome_x(car: Car) -> f32 {
    match car {
        Car::RobotaxiVan => 0.5,
        _ => -0.2,
    }
}

/// What turns on the roof of `kind`, if anything does.
pub fn spinner(kind: Kind) -> Option<Spinner> {
    let Kind::Car(car) = kind else { return None };
    if !car.is_robotaxi() {
        return None;
    }
    let mut shapes = Shapes::default();
    let tall = OVER_ROOF_M - FOOT_M;
    let at = |y: f32| Vec3::Y * y;
    let dark = shapes.fixed(DARK);
    round(dark, &[(0.0, RADIUS), (tall * 0.72, RADIUS)]);
    round(
        dark,
        &[
            (tall * 0.72, RADIUS),
            (tall * 0.9, RADIUS * 0.86),
            (tall, RADIUS * 0.5),
        ],
    );
    // Two windows, one broad and one narrow, so that it is seen to turn.
    for (turn, half) in [(0.0, 0.13), (0.5, 0.05)] {
        shapes.fixed(LENS).sheet(1, 6, |t, s| {
            let turn = std::f32::consts::TAU * (turn + half * (2.0 * t - 1.0));
            let out = RADIUS + 0.006;
            at(tall * (0.14 + 0.46 * s)) + Vec3::new(turn.cos(), 0.0, -turn.sin()) * out
        });
    }
    Some(Spinner {
        parts: shapes.round_parts(),
        at: Vec3::new(dome_x(car), shape(car).top + FOOT_M, 0.0),
    })
}

/// A closed round body about the upright axis through `(height, radius)` from the bottom up.
fn round(b: &mut Builder, rings: &[(f32, f32)]) {
    const SIDES: usize = 18;
    let ring = |(y, r): (f32, f32)| {
        std::array::from_fn::<Vec3, SIDES, _>(|k| {
            let turn = std::f32::consts::TAU * k as f32 / SIDES as f32;
            Vec3::new(r * turn.cos(), y, -r * turn.sin())
        })
    };
    for pair in rings.windows(2) {
        let (low, high) = (ring(pair[0]), ring(pair[1]));
        for k in 0..SIDES {
            let j = (k + 1) % SIDES;
            b.add(&[low[k], low[j], high[j], high[k]], &[[0, 1, 2], [0, 2, 3]]);
        }
    }
    let fan: Vec<[usize; 3]> = (1..SIDES - 1).map(|k| [0, k, k + 1]).collect();
    b.add(&ring(rings[rings.len() - 1]), &fan);
}

/// The foot of the dome, and the sensors at the corners.
pub(super) fn build(car: Car, shape: &Shape, shapes: &mut Shapes) {
    let (x, top) = (dome_x(car), shape.top);
    let foot = |y: f32, long: f32, side: f32| level(y, x + long, long - x, side, 0.14);
    hull(
        shapes.fixed(DARK),
        &[
            foot(top - 0.05, 0.62, 0.52),
            foot(top + 0.03, 0.56, 0.48),
            foot(top + FOOT_M, 0.3, 0.27),
        ],
    );
    // The lights that tell a rider which car is theirs.
    let front = Canvas::new([x + 0.44, top + 0.045, 0.0], Vec3::new(0.6, 0.8, 0.0));
    front.panel(shapes.of(Paint::Lit(GREEN)), 3, [0.0, 0.0], [0.2, 0.02]);
    let axles = Frame::of(Kind::Car(car), 0.0).axles;
    for z in [-1.0, 1.0] {
        // One stands out over each front wheel, and one at each corner behind.
        for (x, y) in [(axles[0] + 0.46, 0.84), (axles[1] - 0.62, 0.9)] {
            let side = z * (shape.out(x, y) + 0.05);
            let dark = shapes.fixed(DARK);
            let at = |up: f32| Vec3::new(x, y + up, side);
            taper(dark, at(-0.13), at(0.08), 0.085, 0.085);
            taper(dark, at(0.08), at(0.13), 0.085, 0.05);
            block(dark, [x, y - 0.03, side - z * 0.06], [0.16, 0.14, 0.12]);
            let lens = shapes.fixed(LENS);
            taper(lens, at(-0.06), at(0.03), 0.088, 0.088);
        }
        // Indicators in the front bumper.
        let nose = shape.slices[0];
        let at = [nose.x - 0.04, 0.62, z * (nose.half - 0.04)];
        block(shapes.fixed(INDICATOR), at, [0.1, 0.05, 0.1]);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::points;
    use super::*;

    #[test]
    fn a_lidar_turns_on_the_roof_of_what_drives_itself_and_of_nothing_else() {
        for kind in Kind::every() {
            let robot = matches!(kind, Kind::Car(car) if car.is_robotaxi());
            let Some(spinner) = spinner(kind) else {
                assert!(!robot, "{kind:?}");
                continue;
            };
            assert!(robot, "{kind:?}");
            let all: Vec<Vec3> = spinner.parts.iter().flat_map(|(_, m)| points(m)).collect();
            // It is as wide whichever way it is turned, and reaches the car's full height.
            let widest = all.iter().map(|p| p.xz().length()).fold(0.0, f32::max);
            assert!((widest - RADIUS).abs() < 0.01, "{widest}");
            let top = all.iter().map(|p| p.y).fold(0.0, f32::max) + spinner.at.y;
            assert!((top - height_m(kind)).abs() < 0.01, "{top}");
            // Its foot hides in what it stands on.
            let feet = model(kind);
            let under = feet.iter().flat_map(|(_, m)| points(m));
            let near = |p: &Vec3| (p.xz() - spinner.at.xz()).length() < 0.6;
            let foot = under.filter(near).map(|p| p.y).fold(0.0, f32::max);
            assert!((foot - spinner.at.y).abs() < 0.02, "{foot}");
        }
    }
}
