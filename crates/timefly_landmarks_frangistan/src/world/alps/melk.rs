//! Melk Abbey on its rock over the Danube. `+x` runs west, down to the river's bend; `+z` is north, the
//! river's side. The church stands between two halls that reach out to a curved terrace.
use super::*;

const YELLOW: Colour = [232, 192, 104];
const TRIM: Colour = [246, 238, 216];
const ROOF: Colour = [156, 84, 62];
const ROCK: Colour = [142, 134, 116];
const NAVE: f32 = 8.;

pub(super) fn abbey(s: &mut Site) {
    if s.phase == Some("castle") {
        old(s);
        return;
    }
    rock(s);
    s.with_finish(Finish::Plaster, |s| {
        wings(s);
        church(s);
        terrace(s);
        gatehouse(s);
    });
    for side in [-1., 1.] {
        tree(s, Vec2::new(-262., 8. + side * 26.), 11., 1);
    }
}

fn rock(s: &mut Site) {
    let line = [
        Vec2::new(-60., -28.),
        Vec2::new(56., -28.),
        Vec2::new(74., 4.),
        Vec2::new(56., 38.),
        Vec2::new(-60., 74.),
    ];
    s.with_finish(Finish::Stone, |s| {
        for w in line.windows(2) {
            s.strip(ROCK, [w[0], w[1]], [-26., 0.62], 4.);
            for t in [0.2, 0.5, 0.8] {
                s.boulder(ROCK, w[0].lerp(w[1], t), -14., 6.);
            }
        }
    });
}

fn range(s: &mut Site, plan: [f32; 4], [eaves, ridge]: [f32; 2], rows: &[[f32; 2]]) {
    Range {
        walls: Walls {
            wall: YELLOW,
            trim: TRIM,
            roof: ROOF,
            pane: PANE,
        },
        plan,
        foot: 0.,
        eaves,
        ridge,
        top: Top::Hip,
        rows,
        wide: 1.4,
        bay: 5.4,
        arched: false,
        dormers: false,
        chimneys: 2,
    }
    .build(s);
}

/// The south front is 240 m long. Behind it are the emperor's stairs, and yards one after another.
fn wings(s: &mut Site) {
    let three: &[[f32; 2]] = &[[2., 2.2], [7., 2.6], [12.4, 2.6]];
    range(s, [-94., -18.5, 254., 13.], [18., 25.], three);
    range(s, [-116., 34., 110., 12.], [18., 25.], three);
    for x in [-73., -172., -215.] {
        range(s, [x, 8., 12., 42.], [18., 25.], three);
    }
    range(
        s,
        [-34., 62., 66., 12.],
        [13., 19.],
        &[[2., 2.2], [7., 2.6]],
    );
    range(
        s,
        [-73., 52., 12., 28.],
        [13., 19.],
        &[[2., 2.2], [7., 2.6]],
    );
    s.block(SAND, [-119., 8., 80., 40.], 0., LOW);
    s.block(SAND, [-40., 45., 54., 22.], 0., LOW);
    s.block(SAND, [-193., 8., 30., 40.], 0., LOW);
    let n = s.steps(20, 14, 8);
    let p = Vec2::new(-122., 8.);
    s.post(TRIM, p, &[(5., 0.), (5., 1.3)], n);
    s.post(WATER, p, &[(4.5, 0.), (4.5, 1.36)], n);
    s.post(
        TRIM,
        p,
        &[(0.8, 1.), (0.6, 3.), (1.8, 3.4), (0.4, 3.8), (0.3, 5.)],
        8,
    );
    // The two halls: the marble one in the south, the library in the north.
    for z in [-18.5, 32.] {
        range(
            s,
            [36., z, 34., 13.],
            [19., 25.],
            &[[2., 2.4], [7.4, 5.2], [14., 2.]],
        );
        for y in [6., 18.2] {
            s.block(TRIM, [36., z, 34.8, 13.8], y, y + 0.7);
        }
    }
}

fn church(s: &mut Site) {
    s.block(YELLOW, [-12., NAVE, 74., 21.], 0., 24.);
    s.block(TRIM, [-12., NAVE, 74.8, 21.8], 23., 24.2);
    s.ridged(ROOF, [-12., NAVE, 75., 22.4], 24.2, 9.);
    s.block(YELLOW, [-18., NAVE, 16., 29.], 0., 24.);
    s.block(TRIM, [-18., NAVE, 16.8, 29.8], 23., 24.2);
    s.placed(Vec2::new(-18., NAVE), 0.5 * PI, |s| {
        s.ridged(ROOF, [0., 0., 30.4, 17.], 24.2, 9.);
    });
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        for x in [-44., -34., -4., 6., 16.] {
            for (y, h) in [(8., 5.), (15., 6.)] {
                let at = Vec3::new(x, y, NAVE + side * 10.56);
                s.light(TRIM, at, out, [3., h], false);
                s.light(
                    PANE,
                    at + point(out * 0.06, 0.4),
                    out,
                    [2.2, h - 0.7],
                    false,
                );
            }
        }
    }
    dome(s);
    front(s);
}

fn dome(s: &mut Site) {
    let p = Vec2::new(-18., NAVE);
    let n = s.steps(24, 16, 10);
    s.post(YELLOW, p, &[(9.4, 24.), (9.4, 40.)], n);
    for (r, y) in [(9.9, 29.), (10.2, 39.2)] {
        s.post(TRIM, p, &[(r, y), (r, y + 1.)], n);
    }
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let at = point(p + v * 9.36, 31.4);
        s.light(TRIM, at, v, [3.4, 6.8], false);
        s.light(PANE, at + point(v * 0.1, 0.5), v, [2.4, 5.8], false);
        s.post(
            TRIM,
            p + Vec2::from_angle(TAU * i as f32 / 8.) * 9.5,
            &[(0.6, 29.), (0.6, 39.4)],
            6,
        );
    }
    s.post(
        COPPER,
        p,
        &[
            (10., 40.2),
            (9.6, 43.6),
            (8.2, 47.2),
            (5.6, 50.4),
            (2.4, 52.2),
        ],
        n,
    );
    s.post(
        YELLOW,
        p,
        &[(2.1, 51.8), (2.1, 56.6), (2.6, 57.)],
        s.steps(12, 8, 6),
    );
    s.post(COPPER, p, &[(2.7, 57.), (2., 59.4), (0.2, 61.6)], 10);
    cross(s, p, 61.4, 2.4);
}

/// Two towers with clocks and green caps like crowns, and Christ with two angels between them.
fn front(s: &mut Site) {
    for side in [-1., 1.] {
        let p = Vec2::new(22., NAVE + side * 10.2);
        s.block(YELLOW, [p.x, p.y, 9.4, 9.4], 0., 38.);
        for y in [12., 24., 37.4] {
            s.block(TRIM, [p.x, p.y, 10.4, 10.4], y, y + 0.9);
        }
        for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            for k in [-1., 1.] {
                let q = p + v * 4.8 + v.perp() * k * 3.9;
                s.block(TRIM, [q.x, q.y, 1.2, 1.2], 0., 37.6);
            }
            let at = |y: f32| point(p + v * 4.76, y);
            s.light(DARK, at(26.4), v, [2.4, 6.4], false);
            s.medal([240, 234, 216], at(35.2), v, 1.5);
            s.medal([58, 62, 78], at(35.2) + point(v * 0.05, 0.), v, 1.2);
        }
        s.light(
            PANE,
            point(p + Vec2::X * 4.76, 15.),
            Vec2::X,
            [2.2, 6.],
            false,
        );
        let n = s.steps(12, 10, 8);
        s.post(
            COPPER,
            p,
            &[
                (6., 38.2),
                (5.6, 40.),
                (3.4, 41.6),
                (3.2, 45.),
                (4.4, 46.),
                (4., 48.6),
                (1.6, 51.),
                (1.2, 53.),
                (1.7, 54.),
                (0.2, 57.),
            ],
            n,
        );
        s.post(GOLD, p, &[(0.1, 56.6), (0.6, 57.4), (0.1, 58.2)], 8);
        cross(s, p, 58., 2.4);
    }
    let x = 26.6;
    s.block(YELLOW, [22., NAVE, 9., 11.2], 0., 25.);
    s.block(TRIM, [x, NAVE, 0.8, 11.4], 12., 13.);
    s.block(TRIM, [x, NAVE, 1., 11.4], 24.4, 25.4);
    s.light(TRIM, Vec3::new(x, LOW, NAVE), Vec2::X, [4.8, 8.], false);
    s.light(
        OAK,
        Vec3::new(x + 0.1, LOW, NAVE),
        Vec2::X,
        [3.4, 6.8],
        false,
    );
    s.light(TRIM, Vec3::new(x, 14.4, NAVE), Vec2::X, [5., 8.4], false);
    s.light(
        PANE,
        Vec3::new(x + 0.1, 15., NAVE),
        Vec2::X,
        [3.8, 7.],
        false,
    );
    s.figure(TRIM, Vec2::new(x - 0.6, NAVE), 25.4, 5.);
    for side in [-1., 1.] {
        s.figure(TRIM, Vec2::new(x - 0.6, NAVE + side * 3.6), 25.4, 3.6);
    }
}

/// The curved terrace between the halls, with one great arch to let the evening in.
fn terrace(s: &mut Site) {
    let n = s.steps(12, 8, 6);
    let line: Vec<Vec2> = (0..=n)
        .map(|i| {
            let a = PI * (i as f32 / n as f32 - 0.5);
            Vec2::new(50. + 18. * a.cos(), 7. + 19. * a.sin())
        })
        .collect();
    let mut floor = line.clone();
    floor.extend([Vec2::new(27., 26.), Vec2::new(27., -12.)]);
    s.polygon(FLAGS, &floor, 0., LOW);
    for (i, w) in line.windows(2).enumerate() {
        let mid = 0.5 * (w[0] + w[1]);
        let long = w[0].distance(w[1]);
        let open = i + 1 == n / 2 || i == n / 2;
        s.placed(mid, (w[1] - w[0]).to_angle(), |s| {
            let wide = if open { long - 0.8 } else { long - 2. };
            s.bay(
                YELLOW,
                Vec2::ZERO,
                0.,
                [wide, 7.4, 9.],
                [long - wide, 4.],
                false,
            );
            s.block(TRIM, [0., 0., long + 0.4, 4.8], 9., 9.6);
            for z in [-2.1, 2.1] {
                s.block(TRIM, [0., z, long + 0.2, 0.4], 9.6, 10.7);
            }
        });
    }
}

/// The eastern front, by which everybody comes in, between two bastions.
fn gatehouse(s: &mut Site) {
    let x = -221.2;
    let out = Vec2::NEG_X;
    s.block(TRIM, [x - 0.2, 8., 1., 15.], 0., 19.);
    s.light(DARK, Vec3::new(x - 0.75, LOW, 8.), out, [4.4, 7.], false);
    s.relief(
        TRIM,
        Vec3::new(x - 0.3, 19., 8.),
        out,
        &[Vec2::new(-7.5, 0.), Vec2::new(7.5, 0.), Vec2::new(0., 4.)],
        0.9,
    );
    for side in [-1., 1.] {
        s.figure(TRIM, Vec2::new(x - 2.2, 8. + side * 5.), 1.4, 3.4);
        s.block(TRIM, [x - 2.2, 8. + side * 5., 1.6, 1.6], 0., 1.6);
        let p = Vec2::new(-244., 8. + side * 28.);
        s.block([214, 196, 160], [p.x, p.y, 17., 15.], -8., 7.);
        s.block(TRIM, [p.x, p.y, 17.8, 15.8], 6.4, 7.2);
    }
}

/// The margraves' castle, with the monks in it, before the great building began.
fn old(s: &mut Site) {
    rock(s);
    const STONE: Colour = [190, 176, 150];
    s.with_finish(Finish::Stone, |s| {
        let line = [
            Vec2::new(-120., -24.),
            Vec2::new(40., -24.),
            Vec2::new(58., 6.),
            Vec2::new(40., 34.),
            Vec2::new(-120., 40.),
        ];
        ringed(s, STONE, &line, [0., 6.], 1.6, true);
        s.block(STONE, [-8., NAVE, 46., 13.], 0., 14.);
        s.ridged(ROOF, [-8., NAVE, 47., 14.], 14., 9.);
        for side in [-1., 1.] {
            for x in bays(42., 6) {
                let at = Vec3::new(-8. + x, 5., NAVE + side * 6.55);
                s.light(PANE, at, Vec2::new(0., side), [1.5, 6.4], true);
            }
            tower(
                s,
                [STONE, ROOF],
                Vec2::new(18., NAVE + side * 7.),
                3.4,
                [22., 34.],
            );
        }
        for plan in [
            [-60., -16., 90., 10.],
            [-76., 30., 60., 10.],
            [-104., 6., 10., 34.],
        ] {
            s.range([STONE, ROOF], plan, 9., 5.);
        }
        tower(s, [STONE, ROOF], Vec2::new(-40., 26.), 5., [18., 25.]);
    });
}
