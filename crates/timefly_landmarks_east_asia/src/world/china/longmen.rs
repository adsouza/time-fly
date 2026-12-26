//! The shrine of Fengxian at Longmen: nine giants in a hall with no roof, high over the river Yi.
//! `+x` runs north along the hill, which looks out along `+z` over the water.
use super::colossus::{Paint, Pose};
use super::*;
use crate::sculpt::{carve, egg};

const STONE: Colour = [172, 162, 144];
const HOLLOW: Colour = [104, 98, 88];
const DUSK: Colour = [146, 138, 122];
const PALE_STONE: Colour = [190, 178, 156];
const SCRUB: Colour = [116, 126, 80];
const HALF: Vec2 = Vec2::new(64., 46.);
/// The shrine's floor, half its width, its back wall and its open front.
const FLOOR: f32 = 17.;
const WIDE: f32 = 18.;
const BACK: f32 = -20.;
const FRONT: f32 = 20.;

/// The hill, less than nothing inside. `shrine` is whether the terrace is cut into it.
fn hill(p: Vec3, shrine: bool) -> f32 {
    let ragged = 1.3 * (0.13 * p.x + 0.8 * (0.06 * p.y).sin()).sin()
        + 0.8 * (0.31 * p.x + 0.17 * p.y).sin()
        + 0.5 * (0.6 * p.y + 0.2 * p.x).sin();
    let bend = ((p.x.abs() - 42.) / 24.).max(0.).powi(2);
    // A steep foot, a shoulder at the shrine's floor, and the hill leaning back above.
    let face = p.z - 25. - ragged + 0.42 * p.y + 14. * bend;
    let top = p.y - 47. + 0.25 * (p.z + 10.).max(0.) - 1.5 * (0.09 * p.x).sin() + 16. * bend;
    let mut d = face
        .max(top)
        .max(-p.z - HALF.y + 1.)
        .max(p.x.abs() - HALF.x + 1.);
    // The terrace stands out a little as a wall of rock.
    let sill = Vec3::new(p.x.abs() - WIDE - 5., p.y - FLOOR, p.z - FRONT - 2.);
    if shrine {
        d = d.min(sill.max_element().max(-p.z));
        let q = Vec3::new(
            p.x.abs() - WIDE - 0.05 * (p.y - FLOOR),
            FLOOR - p.y,
            BACK - p.z,
        );
        d = carve(d, q.max_element(), 0.6);
    }
    // Guyang, the oldest cave: a tall narrow room to the south. North of it, the three of Binyang.
    let guyang = Vec3::new((p.x + 38.).abs() - 3.2, (p.y - 8.).abs() - 5.2, -p.z - 2.);
    d = carve(d, guyang.max_element(), 1.);
    for i in 0..3 {
        let x = 33. + 8. * i as f32;
        let q = Vec3::new((p.x - x).abs() - 1.7, (p.y - 6.4).abs() - 3.4, -p.z + 6.);
        d = carve(d, q.max_element(), 0.5);
    }
    // Niches past counting.
    for i in 0..26 {
        let x = 100. * (spread(i * 5 + 3) - 0.5);
        if x.abs() < 25. {
            continue;
        }
        let y = 14. + 16. * spread(i * 7 + 1);
        let c = Vec3::new(x, y, 24. - 0.42 * y);
        d = carve(d, egg(p, c, Vec3::new(1.5, 1.8, 2.6)), 0.3);
    }
    d
}

pub(super) fn shrine(s: &mut Site) {
    let shrine = s.phase != Some("begun");
    let shape = |p: Vec3| hill(p, shrine);
    s.block([176, 170, 156], [0., 36., 2. * HALF.x, 20.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.7, 2.8, 5.2][s.steps(0, 1, 2)];
        let (lo, hi) = (point(-HALF, -cell), point(HALF, 54.));
        s.rock_skin(
            shape,
            [lo, hi],
            cell,
            [HOLLOW, DUSK, STONE],
            Some((30., SCRUB)),
        );
        s.solid_rock(HALF, 52., 3., shape);
    });
    let paint = Paint::stone(PALE_STONE);
    let small = [22, 12, 7];
    // The Buddha of Guyang cave.
    let at = Vec3::new(-38., 3., 2.);
    s.carved_figure(Pose::Crossed, paint, at, Vec2::Y, 7.8, small);
    let room = [Vec3::new(-43., 0., -4.), Vec3::new(-33., 16., 24.)];
    s.m.light(Vec3::new(-38., 9., 10.), 12., room);
    if shrine {
        giants(s);
        way_up(s);
    } else {
        // The masons' ladders and heaps of chips.
        for x in [-30., 34., 42.] {
            s.beam(TIMBER, Vec3::new(x, 0., 27.), Vec3::new(x, 15., 18.), 0.14);
            s.beam(
                TIMBER,
                Vec3::new(x + 0.9, 0., 27.),
                Vec3::new(x + 0.9, 15., 18.),
                0.14,
            );
            s.post(
                STONE,
                Vec2::new(x + 5., 32.),
                &[(3., 0.), (1.6, 1.3), (0., 2.)],
                7,
            );
        }
    }
    let ground = |p: Vec2| {
        (30..52)
            .rev()
            .map(|k| k as f32)
            .find(|&y| shape(point(p, y)) < 0.)
            .filter(|_| p.x.abs() > WIDE + 3. || p.y < BACK - 3.)
    };
    s.pines(HALF - 5., 150, [3., 6.], ground);
}

/// Vairocana, two disciples, two bodhisattvas, two kings of heaven and two guards.
fn giants(s: &mut Site) {
    let paint = Paint::stone(PALE_STONE);
    let y = FLOOR;
    // His seat is a lotus on eight sides, and a ring of flames stands behind him.
    let p = Vec2::new(0., BACK + 6.5);
    let seat = [
        (6.8, y - 0.5),
        (6.4, y + 1.2),
        (5.2, y + 1.6),
        (5.2, y + 2.6),
        (6.4, y + 3.4),
    ];
    s.post(PALE_STONE, p, &seat, 8);
    let h = 13.74;
    s.carved_figure(
        Pose::Crossed,
        paint,
        point(p, y + 3.4),
        Vec2::Y,
        h,
        [50, 26, 13],
    );
    let flame: Vec<Vec2> = (0..=16)
        .map(|i| {
            let a = PI * i as f32 / 16.;
            let tip = 1. + 0.22 * a.sin().max(0.).powi(9);
            Vec2::new(
                6.6 * a.cos(),
                3. + 14.6 * a.sin().max(0.).powf(0.8) * tip * 0.86,
            )
        })
        .collect();
    let back = Vec3::new(0., y, BACK + 0.2);
    s.relief(DUSK, back, Vec2::Y, &flame, 0.7);
    for side in [-1., 1.] {
        let inward = Vec2::new(-side, 0.35).normalize();
        let figures = [
            (Pose::Standing, 8.7, BACK + 4.6, 10.65, Vec2::Y),
            (
                Pose::Standing,
                14.,
                BACK + 6.6,
                13.25,
                Vec2::new(-0.35 * side, 1.).normalize(),
            ),
            (Pose::Guard, 14.8, -4.6, 10.5, inward),
            (Pose::Guard, 14.6, 3.8, 9.75, inward),
        ];
        for (i, (pose, x, z, h, way)) in figures.into_iter().enumerate() {
            let at = Vec3::new(side * x, y + 0.6, z);
            s.block(DUSK, [at.x, z, 4.2, 4.2], y - 0.4, y + 0.6);
            s.carved_figure(pose, paint, at, way, h - 0.6, [30, 16, 8]);
            if i == 1 {
                // Her tall crown.
                let crown = [(0.95, y + h - 1.2), (1.15, y + h - 0.2), (0.7, y + h + 0.6)];
                s.post(PALE_STONE, Vec2::new(at.x, z), &crown, s.steps(9, 6, 4));
            }
        }
    }
}

/// Steps from the river road to the terrace, up the face in two flights.
fn way_up(s: &mut Site) {
    let z = FRONT + 4.6;
    let mid = Vec3::new(-24., 8.6, z);
    s.climb(
        PALE_STONE,
        Vec3::new(4., 0., z + 3.4),
        mid + Vec3::Z * 3.4,
        3.2,
        0.,
    );
    s.block(PALE_STONE, [-26., z + 1.7, 4.4, 6.8], 0., 8.6);
    s.climb(PALE_STONE, mid, Vec3::new(0., FLOOR, z), 3.2, 0.);
    s.block(PALE_STONE, [3., z - 0.4, 6., 4.6], 0., FLOOR);
    if s.near() {
        for i in 0..18 {
            let x = -WIDE + 2.12 * i as f32;
            if (x - 3.).abs() > 3. {
                s.block(PALE_STONE, [x, FRONT + 1.2, 0.24, 0.24], FLOOR, FLOOR + 1.1);
            }
        }
    }
}
