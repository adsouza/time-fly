//! Takht-e Soleyman: a wall with 38 towers round a hilltop lake, the royal fire of the Sasanians
//! and the summer palace of a Mongol khan.
//!
//! `+x` runs south and `+z` west. The wall and the lake follow OpenStreetMap's outlines.
use super::*;

/// The top of the hill inside the walls, over the foot of the walls outside.
const T: f32 = 5.;
const RING: [[f32; 2]; 20] = [
    [-191., -84.],
    [-206., -48.],
    [-203., 6.],
    [-198., 58.],
    [-168., 101.],
    [-97., 138.],
    [-35., 158.],
    [91., 157.],
    [129., 137.],
    [158., 96.],
    [183., 46.],
    [192., -15.],
    [185., -60.],
    [171., -90.],
    [145., -116.],
    [87., -142.],
    [29., -152.],
    [-37., -153.],
    [-115., -137.],
    [-172., -113.],
];
const LAKE: [[f32; 2]; 20] = [
    [20., -62.],
    [10., -66.],
    [1., -62.],
    [-10., -43.],
    [-13., -27.],
    [-5., -3.],
    [24., 21.],
    [39., 26.],
    [50., 30.],
    [61., 26.],
    [73., 31.],
    [85., 19.],
    [85., 9.],
    [88., -6.],
    [78., -19.],
    [75., -34.],
    [63., -36.],
    [56., -50.],
    [46., -52.],
    [36., -63.],
];
const TILE_TURQ: Colour = [72, 148, 156];
const LAKE_BLUE: Colour = [44, 104, 122];
const FIRED: Colour = [178, 108, 74];

#[derive(Clone, Copy, PartialEq)]
enum Age {
    Fire,
    Sacked,
    Khan,
    Worn,
}

pub(super) fn fort(s: &mut Site) {
    let age = match s.phase {
        Some("temple") => Age::Fire,
        Some("sacked") => Age::Sacked,
        Some("palace") => Age::Khan,
        _ => Age::Worn,
    };
    let ring = RING.map(|p| Vec2::from(p) + Vec2::new(7., -2.));
    let green = if age == Age::Fire { GRASS } else { SCRUB };
    s.polygon(green, &ring, 0., T);
    let lake = LAKE.map(|p| Vec2::from(p) + Vec2::new(7., -2.));
    let mid = lake.iter().sum::<Vec2>() / lake.len() as f32;
    let rim: Vec<_> = lake.iter().map(|&p| mid + (p - mid) * 1.06).collect();
    s.polygon([206, 196, 170], &rim, T - 1., T + 0.35);
    s.polygon(LAKE_BLUE, &lake, T - 1., T + 0.5);
    s.block(EARTH, [-104., 0., 126., 146.], T - 1., T + 0.3);
    s.with_finish(Finish::Stone, |s| wall(s, &ring, age));
    s.with_finish(Finish::Brick, |s| {
        fire_temple(s, age);
        arcades(s, age);
        khan(s, age);
    });
}

fn wall(s: &mut Site, ring: &[Vec2], age: Age) {
    let whole = matches!(age, Age::Fire);
    let n = ring.len();
    let mut round = 0.;
    for i in 0..n {
        round += ring[i].distance(ring[(i + 1) % n]);
    }
    // 38 towers a third of a side apart, but for the two gates.
    let step = round / 38.;
    let (mut from, mut tower) = (0., 0);
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let long = a.distance(b);
        let way = (b - a) / long;
        // Gates on the north, by the temple, and the south-east.
        let gate = i == 2 || i == 14;
        let hi = if whole {
            11.4
        } else {
            7. + 3.4 * spread(i * 3)
        };
        if gate {
            let mid = 0.5 * (a + b);
            for (p, q) in [(a, mid - way * 2.2), (mid + way * 2.2, b)] {
                segment(&mut s.m, RUBBLE, p, q, 0., hi, 3.8);
            }
            segment(
                &mut s.m,
                RUBBLE,
                mid - way * 2.2,
                mid + way * 2.2,
                0.,
                T,
                3.8,
            );
            segment(
                &mut s.m,
                RUBBLE,
                mid - way * 2.2,
                mid + way * 2.2,
                T + 6.,
                hi.max(12.),
                3.8,
            );
            for side in [-1., 1.] {
                let p = mid + way * side * 5.;
                s.roundel(RUBBLE, p.into(), &[(3.2, 0.), (3., 12.4)]);
            }
        } else {
            let m = if whole { 1 } else { s.steps(4, 2, 1) };
            for k in 0..m {
                let at = |k: usize| a + way * long * k as f32 / m as f32;
                let drop = if whole { 0. } else { 3. * spread(i * 7 + k) };
                segment(&mut s.m, RUBBLE, at(k), at(k + 1), 0., hi - drop, 3.8);
            }
        }
        while from < long {
            let p = a + way * from;
            let h = if whole {
                12.6
            } else {
                6. + 5. * spread(tower + 40)
            };
            s.roundel(RUBBLE, p.into(), &[(3.4, 0.), (3.1, h)]);
            from += step;
            tower += 1;
        }
        from -= long;
    }
}

/// The fire's domed room in its ring of passages, north of the lake.
fn fire_temple(s: &mut Site, age: Age) {
    let p = Vec2::new(-104., 0.);
    let whole = age == Age::Fire;
    let mean = if age == Age::Sacked { 4.6 } else { 2.6 };
    // The precinct, 160 m square, crowded with halls and storerooms.
    for side in [-1., 1.] {
        for (at, h) in [
            ([p.x, side * 74., 132., 5.], 6.),
            ([p.x + side * 62., 0., 5., 146.], 6.),
        ] {
            if whole {
                s.block(FIRED, at, T, T + h);
            } else {
                s.broken(FIRED, at, T, 0.4 * mean);
            }
        }
    }

    if whole {
        s.room(
            FIRED,
            [p.x, p.y, 24., 24.],
            2.4,
            [T, T + 7.],
            [[3., 4.4]; 4],
        );
        s.block(ROOF, [p.x, p.y, 24.6, 24.6], T + 7., T + 7.6);
        s.block(FIRED, [p.x, p.y, 13.4, 13.4], T + 7., T + 9.6);
        s.turn(
            FIRED,
            p.into(),
            &[
                (6.3, T + 9.6),
                (5.9, T + 11.6),
                (4.6, T + 13.2),
                (2.4, T + 14.2),
                (0., T + 14.5),
            ],
        );
        // Pillared halls leading to it, and the smaller temple beside.
        for (x, z, l, w, h) in [
            (34., 0., 38., 15., 7.5),
            (6., -34., 30., 16., 6.),
            (-34., -26., 24., 26., 6.),
            (-34., 28., 24., 30., 6.4),
            (14., 38., 40., 20., 6.),
            (40., -44., 24., 30., 5.6),
        ] {
            s.block(FIRED, [p.x + x, p.y + z, l, w], T, T + h);
            s.block(
                ROOF,
                [p.x + x, p.y + z, l + 0.6, w + 0.6],
                T + h,
                T + h + 0.6,
            );
        }
        s.cupola(FIRED, p + Vec2::new(-34., -26.), T + 6.6, 5., 4.2);
        return;
    }
    // Thick brick piers round the fire's place, with the start of an arch or two.
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let h = mean + 3.2 * spread((x + 3. * z + 8.) as usize);
        s.taper(
            FIRED,
            [p.x + 6. * x, p.y + 6. * z, 4.4, 4.4],
            T,
            T + h,
            [3.4, 3.],
        );
    }
    for side in [-1., 1.] {
        s.broken(FIRED, [p.x, p.y + side * 11.4, 25., 1.8], T, 0.7 * mean);
        s.broken(FIRED, [p.x + side * 11.4, p.y, 1.8, 20.], T, 0.7 * mean);
        s.broken(FIRED, [p.x + 34., p.y + side * 7., 36., 1.8], T, 0.6 * mean);
        s.broken(
            FIRED,
            [p.x + 6., p.y - 34. + side * 8., 30., 1.6],
            T,
            0.5 * mean,
        );
        s.broken(
            FIRED,
            [p.x - 34. + side * 12., p.y - 26., 1.8, 26.],
            T,
            0.6 * mean,
        );
        s.broken(
            FIRED,
            [p.x - 34., p.y + 28. + side * 15., 24., 1.8],
            T,
            0.6 * mean,
        );
        s.broken(
            FIRED,
            [p.x + 14. + side * 20., p.y + 38., 1.8, 20.],
            T,
            0.5 * mean,
        );
    }
    for k in 0..4 {
        for side in [-1., 1.] {
            let at = [p.x + 20. + 9. * k as f32, p.y + side * 3.8, 2., 2.];
            s.block(FIRED, at, T, T + 1. + 1.6 * spread(k + 20));
        }
    }
}

/// The square of arcades round the lake.
fn arcades(s: &mut Site, age: Age) {
    let mid = Vec2::new(44., -20.);
    for side in [-1., 1.] {
        for (at, on_x) in [
            ([mid.x, mid.y + side * 77., 156., 5.], true),
            ([mid.x + side * 77., mid.y, 5., 150.], false),
        ] {
            match age {
                Age::Fire | Age::Khan => {
                    let (n, long) = (s.steps(26, 13, 1), if on_x { at[2] } else { at[3] });
                    for i in 0..n {
                        let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                        let k = 0.36 * long / n as f32;
                        let pier = if on_x {
                            [at[0] + u, at[1], k, 4.4]
                        } else {
                            [at[0], at[1] + u, 4.4, k]
                        };
                        s.block(FIRED, pier, T, T + 4.4);
                    }
                    s.block(FIRED, at, T + 4., T + 5.6);
                }
                Age::Sacked => s.broken(FIRED, at, T, 1.8),
                Age::Worn => s.broken(FIRED, at, T, 0.7),
            }
        }
    }
}

/// The open vault between the temple and the lake, and what the khan built onto it.
fn khan(s: &mut Site, age: Age) {
    let p = Vec2::new(-44., 58.);
    let tall = T + 15.;
    // Two great piers of the vault: today only one stands.
    for side in [-1., 1.] {
        let hi = match age {
            Age::Worn if side > 0. => T + 2.4,
            Age::Worn => T + 12.6,
            _ => T + 12.,
        };
        s.taper(FIRED, [p.x, p.y + side * 7.2, 20., 4.6], T, hi, [17., 3.8]);
    }
    if matches!(age, Age::Fire | Age::Khan) {
        let n = s.steps(10, 6, 4);
        let mut line = vec![
            Vec2::new(-7.4, 0.),
            Vec2::new(-7.4, 7.),
            Vec2::new(7.4, 7.),
            Vec2::new(7.4, 0.),
        ];
        line.extend((0..=n).map(|i| Vec2::from_angle(PI * i as f32 / n as f32) * 5.));
        s.pierced(FIRED, Vec3::new(p.x, T + 9., p.y), Vec2::Y, &line, 18.);
        s.m.collide(Vec3::new(p.x, T + 15.2, p.y), Vec3::new(18., 1.6, 14.8));
    }
    if age == Age::Khan {
        s.block(TILE_TURQ, [p.x + 9.2, p.y, 0.4, 19.], T + 13., tall + 1.4);
        // Halls round it, with star-shaped tiles, and two eight-sided rooms at the west.
        for (x, z, l, w, h) in [
            (-4., 26., 34., 26., 7.),
            (24., 78., 21., 21., 8.),
            (-34., 74., 26., 20., 6.),
        ] {
            let at = [p.x + x, p.y + z - 6., l, w];
            s.block(FIRED, at, T, T + h);
            s.block(
                TILE_TURQ,
                [at[0], at[1], l + 0.3, w + 0.3],
                T + h - 1.6,
                T + h - 0.4,
            );
            s.block(ROOF, [at[0], at[1], l + 0.2, w + 0.2], T + h, T + h + 0.5);
        }
        for side in [-1., 1.] {
            let c = p + Vec2::new(-4. + side * 14., 46.);
            s.post(FIRED, c, &[(7., T), (7., T + 8.)], 8);
            s.post(TILE_TURQ, c, &[(7.2, T + 8.), (0., T + 14.)], 8);
        }
        let c = Vec2::new(-104., 0.);
        s.cupola(TILE_TURQ, c, T + 8., 7., 8.);
        s.block(FIRED, [c.x, c.y, 16., 16.], T, T + 8.);
    } else if age == Age::Worn {
        for side in [-1., 1.] {
            s.broken(FIRED, [p.x - 4., p.y + 20. + side * 12., 34., 1.8], T, 1.8);
            s.broken(FIRED, [p.x + 24. + side * 10., p.y + 72., 1.8, 21.], T, 1.4);
        }
    }
}
