//! The Yungang caves: five emperors as five Buddhas, hollowed out of one sandstone bank. The
//! fourth lost his front wall, and has looked out over the plain ever since. `+x` runs east along
//! the bank, which looks out along `+z`.
use super::colossus::{Paint, Pose};
use super::*;
use crate::sculpt::{carve, egg};

const SANDSTONE: Colour = [190, 160, 118];
const HOLLOW: Colour = [104, 82, 60];
const DUSK: Colour = [160, 130, 94];
const CARVED: Colour = [204, 172, 128];
const LOESS: Colour = [186, 168, 122];
const DRY: Colour = [142, 142, 90];
const HALF: Vec2 = Vec2::new(66., 30.);
const FACE: f32 = 2.;
const FLOOR: f32 = LOW;

/// A cave of the first five: where it is along the bank, half its width, its depth, its height,
/// and who is inside.
struct Cave {
    x: f32,
    half: f32,
    deep: f32,
    high: f32,
    pose: Pose,
    tall: f32,
}

/// Caves 19 and 18, which still have their fronts.
const CLOSED: [Cave; 2] = [
    Cave {
        x: 25.,
        half: 9.6,
        deep: 13.,
        high: 17.6,
        pose: Pose::Crossed,
        tall: 16.8,
    },
    Cave {
        x: 49.,
        half: 8.4,
        deep: 11.,
        high: 16.6,
        pose: Pose::Standing,
        tall: 15.5,
    },
];

fn bank(p: Vec3, walled: bool) -> f32 {
    let ragged = 0.7 * (0.21 * p.x + 0.5 * (0.4 * p.y).sin()).sin() + 0.35 * (0.6 * p.x).sin();
    let beds = 0.35 * (1.3 * p.y + 0.5 * (0.08 * p.x).sin()).sin();
    let bend = ((p.x.abs() - 54.) / 14.).max(0.).powi(2);
    let face = p.z - FACE - ragged - beds + 0.09 * p.y + 9. * bend;
    let top = p.y - 20.4 - 0.14 * (FACE - p.z) + 0.6 * (0.13 * p.x).sin() + 5. * bend;
    let mut d = face
        .max(top)
        .max(-p.z - HALF.y + 1.)
        .max(p.x.abs() - HALF.x + 1.);
    for c in &CLOSED {
        let middle = Vec3::new(c.x, FLOOR + 0.42 * c.high, FACE - 1.8 - 0.5 * c.deep);
        let room = egg(p, middle, Vec3::new(c.half, 0.6 * c.high, 0.52 * c.deep));
        d = carve(d, room.max(FLOOR - p.y), 0.5);
        d = d.max(-front(p, c.x));
    }
    // Cave 20: a niche as deep as a house, with a round roof.
    let q = Vec3::new(p.x, p.y - FLOOR, p.z - FACE);
    let round = Vec2::new(q.x / 9.4, (q.y - 7.).max(0.) / 9.).length() - 1.;
    let niche = (round * 9.).max(-q.z - 11.).max(-q.y);
    d = carve(d, niche.max(if walled { q.z + 2.4 } else { -99. }), 0.5);
    if walled {
        d = d.max(-front(p, 0.));
    }
    // Small caves to the west, and niches between.
    for i in 0..5 {
        let c = Vec3::new(
            -19. - 7.4 * i as f32,
            3.4 + 1.6 * (i % 2) as f32,
            FACE - 1.4,
        );
        d = carve(d, egg(p, c, Vec3::new(1.9, 2.5, 3.2)), 0.3);
    }
    for i in 0..20 {
        let c = Vec3::new(
            -56. + 5.9 * i as f32 + 2. * spread(i),
            10.5 + 7. * spread(i * 3 + 1),
            FACE - 1.,
        );
        if c.x.abs() > 11. {
            d = carve(d, egg(p, c, Vec3::new(0.9, 1.2, 1.3)), 0.2);
        }
    }
    d
}

/// The door of a cave at `x`, and the window over it that lights the Buddha's face.
fn front(p: Vec3, x: f32) -> f32 {
    let q = Vec3::new(p.x - x, p.y - FLOOR, FACE - p.z);
    let door = Vec3::new(q.x.abs() - 1.9, (q.y - 2.6).abs() - 2.6, q.z.abs() - 4.);
    let light = Vec3::new(q.x.abs() - 2.5, (q.y - 10.9).abs() - 2.1, q.z.abs() - 4.);
    door.max_element().min(light.max_element())
}

pub(super) fn cliff(s: &mut Site) {
    let walled = s.phase == Some("walled");
    let shape = |p: Vec3| bank(p, walled);
    s.block(LOESS, [0., 0.5 * HALF.y, 2. * HALF.x, HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.15, 2., 3.8][s.steps(0, 1, 2)];
        let (lo, hi) = (point(-HALF, -cell), point(HALF, 27.));
        s.rock_skin(
            shape,
            [lo, hi],
            cell,
            [HOLLOW, DUSK, SANDSTONE],
            Some((17., DRY)),
        );
        s.solid_rock(HALF, 27., 1.5, shape);
    });
    let paint = if walled {
        Paint {
            skin: [222, 184, 136],
            robe: [166, 82, 58],
            hair: [66, 74, 92],
            fold: [128, 62, 48],
        }
    } else {
        Paint::stone(CARVED)
    };
    let fine = [44, 22, 11];
    let z = FACE - 6.8;
    s.carved_figure(
        Pose::Crossed,
        paint,
        Vec3::new(0., FLOOR, z),
        Vec2::Y,
        13.7,
        fine,
    );
    // A ring of flames behind him, and the one who still stands beside him.
    let flame: Vec<Vec2> = (0..=16)
        .map(|i| {
            let a = PI * i as f32 / 16.;
            Vec2::new(7.4 * a.cos(), 2. + 12.6 * a.sin().max(0.).powf(0.8))
        })
        .collect();
    let back = Vec3::new(0., FLOOR, FACE - 11.);
    s.relief([172, 112, 82], back, Vec2::Y, &flame, 0.5);
    for side in [1., -1.] {
        if side > 0. || walled {
            let at = Vec3::new(side * 7.2, FLOOR, FACE - 6.4);
            s.carved_figure(Pose::Standing, paint, at, Vec2::Y, 9.6, [30, 15, 8]);
        }
    }
    if walled {
        let room = [Vec3::new(-9., 0., -10.), Vec3::new(9., 17., 3.)];
        s.m.light(Vec3::new(0., 10., 0.), 13., room);
    }
    for c in &CLOSED {
        let back = FACE - 1.8 - 0.62 * c.deep;
        let at = Vec3::new(c.x, FLOOR, back);
        s.carved_figure(c.pose, Paint::stone(CARVED), at, Vec2::Y, c.tall, fine);
        let mid = Vec3::new(c.x, 9., FACE - 3.);
        let wide = Vec3::new(c.half, 9., 0.5 * c.deep + 3.);
        s.m.light(mid, 14., [mid - wide, mid + wide]);
    }
    if !walled {
        // Low walls round the court, and the stumps where a temple's posts stood.
        for i in 0..s.steps(10, 10, 6) {
            let x = 5.6 * i as f32 - 25.;
            s.block(GRANITE, [x, FACE + 7., 1., 1.], 0., LOW + 0.3);
        }
        for i in 0..s.steps(16, 12, 8) {
            let p = Vec2::new(8. * i as f32 - 60., 24. + 3. * spread(i));
            s.old_pine(p, 0., 6. + 3. * spread(i + 4), i);
        }
    }
}
