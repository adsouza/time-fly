//! Preah Vihear: the summit courts on the brink of the Dangrek cliff, and the first of the gates
//! that lead up to them. `+x` runs east, and the way up runs along `+z`, southward.
use super::*;

/// The court before the largest gate, the outer court and the inner one, over the model's foot.
const LOW: f32 = 0.66;
const MIDDLE: f32 = 7.;
const HIGH: f32 = 10.;
const ROCK: Colour = [138, 122, 104];
/// The enclosures' middle line.
const AXIS: f32 = -3.;

pub(super) fn summit(s: &mut Site) {
    let look = Look::of(s);
    let c = if look == Look::New { SANDSTONE } else { ROCK };
    s.block(c, [0., 0., 120., 244.], 0., LOW);
    // Bare rock, rising to the cliff's edge in the south and narrowing to a prow.
    for (y, at) in [
        ([0., 3.], [-22., 24.]),
        ([3., 5.], [-20., 24.]),
        ([5., MIDDLE], [-18., 24.]),
    ] {
        let half = 56. - 1.2 * y[1];
        s.polygon(ROCK, &prow(half, at), y[0], y[1]);
    }
    s.block(PATH, [AXIS, 32., 74., 96.], MIDDLE - 0.1, MIDDLE + 0.1);
    third_gate(s, look);
    avenue(s, look);
    courts(s, look);
    if look == Look::Lost {
        s.jungle([0., 0., 112., 236.], 60, |p| {
            let clear = Vec2::new(p.x - AXIS, p.y - 30.).abs();
            if p.y > 96. || clear.x < 19. && p.y > -20. {
                None
            } else {
                Some(if p.y > -14. { MIDDLE } else { LOW })
            }
        });
    } else {
        s.jungle([0., -46., 112., 40.], 26, |p| {
            ((p.x - AXIS).abs() > 11.).then_some(LOW)
        });
        for i in 0..s.steps(16, 12, 8) {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let p = Vec2::new(side * (42. + 5. * spread(i)), -12. + 6. * i as f32);
            s.tree(p, MIDDLE - 0.3, 6. + 4. * spread(i + 3));
        }
    }
}

/// The rock's outline from `z0` south to the point of the cliff.
fn prow(half: f32, [z0, z1]: [f32; 2]) -> Vec<Vec2> {
    [
        (-half, z0),
        (half, z0),
        (half, z1),
        (0.86 * half, 74.),
        (0.5 * half, 106.),
        (0.12 * half, 121.),
        (-0.16 * half, 121.),
        (-0.6 * half, 102.),
        (-0.92 * half, 70.),
        (-half, z1),
    ]
    .map(|(x, z)| Vec2::new(x, z))
    .into()
}

fn tiled(look: Look, tone: Colour) -> [Colour; 2] {
    if look == Look::New {
        [SANDSTONE, TILE]
    } else {
        [tone, MOSS]
    }
}

/// The third gate, the largest: a cross of halls with a long wing either way, on a plinth.
fn third_gate(s: &mut Site, look: Look) {
    let floor = 3.6;
    let tone = tiled(look, SANDSTONE);
    for (i, step) in [0_f32, 1.2, 2.4].into_iter().enumerate() {
        let out = 2.2 - i as f32;
        s.block(
            tone[0],
            [-2., -107., 103. + 2. * out, 16. + 2. * out],
            step.max(0.5),
            step + 1.2,
        );
    }
    s.block(tone[0], [AXIS + 1., -92., 15., 18.], 0.5, floor);
    s.climb(
        tone[0],
        Vec3::new(AXIS, LOW, -121.),
        Vec3::new(AXIS, floor, -114.5),
        6.,
        0.5,
    );
    let hall = |high, rise, whole| Hall {
        tone,
        high,
        rise,
        whole,
    };
    let new = look == Look::New;
    // The middle hall runs with the way up; the wings step down from it.
    s.long_hall(&hall(5.4, 4.2, true), [AXIS + 1., -100., 7.6, 27.], floor);
    for side in [-1., 1.] {
        let x = AXIS + 1. + side * 12.;
        s.long_hall(
            &hall(4.6, 3.2, new || side < 0.),
            [x, -107., 15., 6.4],
            floor,
        );
        let x = AXIS + 1. + side * 33.4;
        s.long_hall(&hall(3.8, 2.6, new), [x, -107., 26., 5.6], floor);
        let x = AXIS + 1. + side * 47.;
        s.long_hall(&hall(3.6, 2.4, new), [x, -100., 5.4, 17.], LOW);
    }
    // The two long halls behind it.
    for (x, l) in [(-35.5, 35.), (31., 36.)] {
        s.block(tone[0], [x, -76., l + 2., 11.], 0.5, 1.6);
        s.long_hall(&hall(4., 3., new), [x, -76., l, 8.6], 1.6);
    }
    if look != Look::New {
        s.strewn(tone[0], [30., -92., 44., 12.], LOW, s.steps(26, 16, 8), 1.5);
        s.strewn(
            tone[0],
            [-34., -92., 40., 12.],
            LOW,
            s.steps(18, 10, 6),
            1.3,
        );
    }
}

/// The last avenue, between posts and serpents, up to the outer court.
fn avenue(s: &mut Site, look: Look) {
    let [a, b] = [-82., -38.];
    s.block(PATH, [AXIS, 0.5 * (a + b), 9., b - a], 0.5, 1.2);
    s.bud_posts(
        [Vec2::new(AXIS, a + 2.), Vec2::new(AXIS, b - 2.)],
        10.4,
        LOW - 0.1,
        4.,
    );
    s.climb(
        SANDSTONE,
        Vec3::new(AXIS, 1.2, b),
        Vec3::new(AXIS, MIDDLE, -19.),
        6.4,
        0.5,
    );
    for side in [-1., 1.] {
        let x = AXIS + side * 4.4;
        s.block(SANDSTONE, [x, b + 1., 1.4, 3.], 0.5, 2.4);
        s.naga(Vec2::new(x, b - 0.4), Vec2::NEG_Y, 2.2, 2.4);
        if look != Look::Lost {
            s.block(SANDSTONE, [x, -26., 1.2, 10.], 0.5, 4.8);
        }
    }
}

/// The two walled courts of the summit: libraries, halls and the holy tower.
fn courts(s: &mut Site, look: Look) {
    let tone = tiled(look, SANDSTONE);
    let c = tone[0];
    let new = look == Look::New;
    let hall = |high, rise, whole| Hall {
        tone,
        high,
        rise,
        whole,
    };
    // The second gate, across the front, with walls running back from it.
    s.long_hall(&hall(4.8, 3.6, true), [AXIS, -13., 13., 6.4], MIDDLE);
    s.long_hall(&hall(5., 4., true), [AXIS, -11., 5., 13.], MIDDLE);
    for side in [-1., 1.] {
        let x = AXIS + side * 16.4;
        s.block(c, [AXIS + side * 12., -13., 10., 1.], MIDDLE, MIDDLE + 3.8);
        s.block(c, [x, 7., 1., 40.], MIDDLE, MIDDLE + 3.4);
        // The libraries.
        let at = [AXIS + side * 11., -1., 4.4, 7.];
        s.long_hall(&hall(3.4, 2.6, new || side > 0.), at, MIDDLE);
        // Halls outside the wall, open to the court.
        let q = AXIS + side * 27.;
        s.block(c, [q, 40., 12., 25.], MIDDLE, MIDDLE + 0.8);
        s.long_hall(&hall(3.8, 2.8, new), [q, 40., 10., 23.], MIDDLE + 0.8);
    }
    // The hall of many pillars, and through it the first gate into the inner court.
    s.block(c, [AXIS, 14.5, 30., 27.], MIDDLE, MIDDLE + 1.2);
    let floor = MIDDLE + 1.2;
    let n = s.steps(7, 5, 3);
    for i in 0..n {
        for side in [-1., 1.] {
            let z = 4. + 17. * i as f32 / (n - 1) as f32;
            let at = [AXIS + side * 4.6, z, 0.8, 0.8];
            s.block(c, at, floor, floor + 4.2);
        }
    }
    for side in [-1., 1.] {
        let at = [AXIS + side * 4.6, 12.5, 0.9, 18.4];
        s.block(c, at, floor + 4.2, floor + 5.);
    }
    if new {
        s.gabled(TILE, [AXIS, 12.5, 10.6, 18.4], [floor + 5., floor + 8.6]);
    }
    // The inner court, its galleries closed to the cliff.
    let [x0, x1] = [AXIS - 17., AXIS + 17.];
    let [z0, z1] = [29., 75.];
    s.block(ROCK, [AXIS, 52., 36., 48.], MIDDLE, HIGH);
    s.climb(
        c,
        Vec3::new(AXIS, floor, 24.),
        Vec3::new(AXIS, HIGH, 28.),
        4.,
        MIDDLE,
    );
    for (at, whole) in [
        ([AXIS - 9.5, z0 + 2., 15., 4.], true),
        ([AXIS + 9.5, z0 + 2., 15., 4.], new),
        ([AXIS, z1 - 2., 34., 4.], true),
        ([x0 + 2., 52., 4., 38.], true),
        ([x1 - 2., 52., 4., 38.], new),
    ] {
        s.long_hall(&hall(3.6, 2.2, whole), at, HIGH);
    }
    s.prasat(
        c,
        Vec2::new(AXIS, z0 + 1.6),
        HIGH,
        [5.4, 9.],
        false,
        if new { 1. } else { 0.55 },
    );
    // The porch and the tower. Only a heap of its huge blocks is left.
    let floor = HIGH + 1.4;
    s.block(c, [AXIS, 52., 13., 26.], HIGH, floor);
    s.long_hall(&hall(4.6, 3.6, true), [AXIS, 46., 6.4, 13.], floor);
    let p = Vec2::new(AXIS, 58.);
    if new {
        s.prasat(c, p, floor, [9.6, 21.], false, 1.);
    } else {
        s.prasat(c, p, floor, [9.6, 21.], false, 0.3);
        s.strewn(c, [AXIS, 60., 19., 18.], HIGH, s.steps(46, 26, 12), 1.8);
        let peak = [(5., floor + 5.), (3.4, floor + 7.), (0., floor + 8.4)];
        s.post(c, p, &peak, s.steps(9, 7, 5));
    }
}

/// The first gate a pilgrim meets: a cross of pillars with no walls, on a high plinth.
pub(super) fn first_gate(s: &mut Site) {
    let look = Look::of(s);
    let new = look == Look::New;
    s.block(PATH, [0., 0., 44., 52.], 0., 0.64);
    let red: Colour = if new { [176, 84, 62] } else { [184, 142, 112] };
    // The plinth, in three mouldings, shaped like the cross it carries.
    let floor = 2.6;
    for (i, y) in [0.5, 1.2, 1.9].into_iter().enumerate() {
        let out = 1.6 - 0.8 * i as f32;
        for [l, w] in [[24., 9.], [13., 27.]] {
            s.block(SANDSTONE, [0., 0., l + out, w + out], y, y + 0.7);
        }
    }
    for side in [-1., 1.] {
        s.climb(
            SANDSTONE,
            Vec3::new(0., 0.64, side * 21.),
            Vec3::new(0., floor, side * 14.),
            4.6,
            0.4,
        );
        s.climb(
            SANDSTONE,
            Vec3::new(side * 18., 0.64, 0.),
            Vec3::new(side * 12.4, floor, 0.),
            3.4,
            0.4,
        );
    }
    let high = 4.6;
    let missing = |i: usize| !new && matches!(i, 5 | 11 | 18 | 23);
    let mut count = 0;
    for (along, long) in [(Vec2::X, 21.6), (Vec2::Y, 25.)] {
        let n = 8;
        for i in 0..n {
            let u = long * (i as f32 / (n - 1) as f32 - 0.5);
            if u.abs() < 3. {
                continue;
            }
            for side in [-1., 1.] {
                count += 1;
                let p = along * u + along.perp() * side * 2.6;
                let top = if missing(count) { 2. } else { high };
                s.block(red, [p.x, p.y, 0.72, 0.72], floor, floor + top);
                if s.full() {
                    s.block(red, [p.x, p.y, 1., 1.], floor, floor + 0.4);
                }
            }
        }
        for side in [-1., 1.] {
            for end in [-1., 1.] {
                // The beams over them.
                if !new && side * end > 0. && along.x > 0. {
                    continue;
                }
                let long = 0.5 * long - 2.4;
                let p = along * end * (0.5 * long + 2.4) + along.perp() * side * 2.6;
                let size = along * long + along.perp().abs() * 0.9;
                s.block(
                    red,
                    [p.x, p.y, size.x, size.y],
                    floor + high,
                    floor + high + 0.8,
                );
            }
        }
        for end in [-1., 1.] {
            if !new && end > 0. && along.x > 0. {
                continue;
            }
            // A gable on each arm that curls up like a flame.
            let leaf = [
                [-3.6, 0.],
                [3.6, 0.],
                [3.9, 1.1],
                [2.3, 1.5],
                [0.9, 3.4],
                [0., 5.2],
                [-0.9, 3.4],
                [-2.3, 1.5],
                [-3.9, 1.1],
            ]
            .map(Vec2::from);
            let way = along * end;
            let p = way * (0.5 * long - 0.2);
            s.crest(red, point(p, floor + high + 0.8), way, &leaf, 0.6);
            let size = along * 0.6 + along.perp().abs() * 4.;
            s.m.collide(point(p, floor + high + 2.6), Vec3::new(size.x, 3.4, size.y));
            let q = way * (0.5 * long + 0.2);
            let size = along * 0.5 + along.perp().abs() * 6.;
            s.block(
                red,
                [q.x, q.y, size.x, size.y],
                floor + high,
                floor + high + 0.8,
            );
        }
        if new {
            let size = along * (long - 1.2) + along.perp().abs() * 7.;
            let y = floor + high + 0.8;
            s.gabled(TILE, [0., 0., size.x, size.y], [y, y + 4.2]);
        }
    }
    if !new {
        s.strewn(
            SANDSTONE,
            [15., 13., 12., 16.],
            0.64,
            s.steps(18, 10, 6),
            1.2,
        );
    }
    if look == Look::Lost {
        s.jungle([0., 0., 40., 48.], 26, |p| {
            (p.x.abs() > 13. && p.y.abs() > 8.).then_some(0.64)
        });
    }
}
