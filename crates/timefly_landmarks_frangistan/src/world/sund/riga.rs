//! The House of the Blackheads in Riga, where unmarried merchants met. It was bombed in 1941, cleared away
//! in 1948 and built again for the town's 800th birthday. `-z` is the front, on the Town Hall Square.
use super::*;

const RED: Colour = [168, 78, 58];
const TRIM: Colour = [232, 222, 200];
const BLUE: Colour = [52, 88, 142];
const HALF: f32 = 6.;

pub(super) fn house(s: &mut Site) {
    s.block(COBBLES, [8., 8., 44., 66.], 0., 0.63);
    match s.phase {
        Some("gone") => empty(s),
        Some("first") => first(s),
        _ => rich(s),
    }
}

/// Nothing but the marks of the walls, and a few bricks.
fn empty(s: &mut Site) {
    s.block(EARTH, [0., 15., 12., 30.], 0., 0.7);
    s.rooms_broken(RED, [0., 15., 12.4, 30.4], 0.9, 1.1);
    s.block(EARTH, [14., 23., 16., 24.], 0., 0.68);
    for i in 0..s.steps(16, 8, 0) {
        let t = i as f32 * 2.4;
        let p = Vec2::new(4. + 9. * t.sin(), 16. + 12. * (1.7 * t).cos());
        s.placed(p, t, |s| s.block(RED, [0., 0., 0.7, 0.4], 0.5, 0.95));
    }
    folk(s, &[(-3., -9.), (-1.6, -9.6), (9., -6.)], 0.63);
}

fn body(s: &mut Site, eaves: f32, ridge: f32) {
    s.block(RED, [0., 15., 2. * HALF, 30.], 0., eaves);
    s.placed(Vec2::new(0., 15.), 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 29.6, 2. * HALF + 0.8], eaves, ridge - eaves);
        s.roof_end(RED, 14.7, HALF, [eaves, ridge], 0.5);
    });
}

fn first(s: &mut Site) {
    body(s, 10., 18.);
    let front = [Vec2::ZERO, Vec2::NEG_Y];
    steps_up(s, [RED, RED], front, HALF, [10., 20.], 6);
    for (i, t) in [-4., -2., 0., 2., 4.].into_iter().enumerate() {
        let high = [6., 7.4, 8.4, 7.4, 6.][i];
        s.light(
            TRIM,
            Vec3::new(t, 9.4, -0.02),
            Vec2::NEG_Y,
            [1.3, high],
            true,
        );
        s.light(
            RED,
            Vec3::new(t, 9.4, -0.06),
            Vec2::NEG_Y,
            [0.9, high - 0.5],
            true,
        );
        s.square_pane(DARK, Vec3::new(t, 10.6, -0.1), Vec2::NEG_Y, [0.7, 1.4]);
        if i != 2 {
            s.light(
                DARK,
                Vec3::new(t, 5.4, -0.02),
                Vec2::NEG_Y,
                [1.1, 2.4],
                true,
            );
        }
    }
    s.light(
        TRIM,
        Vec3::new(0., 0.6, -0.02),
        Vec2::NEG_Y,
        [3.8, 5.],
        true,
    );
    s.light(
        OAK,
        Vec3::new(0., 0.6, -0.08),
        Vec2::NEG_Y,
        [2.8, 4.3],
        true,
    );
    glaze(s, None, [0., 15., 12., 30.], &[1.8, 5.8], [0.9, 2., 4.2]);
    // The yard behind, with a shed and barrels.
    s.block(LOG, [13., 24., 9., 12.], 0., 3.4);
    s.gabled(SHAKES, [13., 24., 10., 13.], [3.3, 6.6]);
    for i in 0..5 {
        s.post(
            OAK,
            Vec2::new(8. + 1.3 * i as f32, 6. + (i % 2) as f32),
            &[(0.4, 0.6), (0.52, 1.1), (0.4, 1.6), (0., 1.6)],
            8,
        );
    }
    folk(s, &[(-3., -6.), (2., -4.), (9., 3.), (10.4, 3.4)], 0.63);
}

fn rich(s: &mut Site) {
    body(s, 13.4, 23.);
    let out = Vec2::NEG_Y;
    let f = |x: f32, y: f32, d: f32| Vec3::new(x, y, -d);
    // The great gable: ledges, scrolls, and somebody standing on every corner.
    let tiers = [
        (HALF, 13.4),
        (5.1, 16.2),
        (3.9, 19.2),
        (2.7, 22.),
        (1.5, 24.6),
        (0.7, 26.6),
    ];
    for w in tiers.windows(2) {
        let [(half, lo), (next, hi)] = [w[0], w[1]];
        s.block(RED, [0., 0.4, 2. * half, 0.8], lo - 0.1, hi);
        s.block(TRIM, [0., 0.35, 2. * half + 0.5, 1.2], hi - 0.35, hi);
        for side in [-1., 1.] {
            let x = side * (0.5 * (half + next) + 0.15);
            s.post(
                TRIM,
                Vec2::new(x, 0.4),
                &[(0.34, hi), (0.18, hi + 0.7), (0.3, hi + 1.), (0., hi + 1.9)],
                6,
            );
            if s.near() {
                let curl: Vec<_> = (0..8)
                    .map(|i| 0.62 * Vec2::from_angle(0.25 * PI * i as f32))
                    .collect();
                s.relief(TRIM, f(side * (half - 0.7), lo + 0.9, 0.), out, &curl, 0.12);
            }
        }
    }
    s.block(RED, [0., 0.4, 1.4, 0.8], 24.5, 26.6);
    // St George on his horse is a weathercock now.
    s.rod(
        GOLD,
        Vec3::new(0., 26.6, 0.4),
        Vec3::new(0., 29.4, 0.4),
        0.07,
    );
    s.block(GOLD, [0.5, 0.4, 1.3, 0.1], 28.4, 29.2);
    for y in [5.2, 9.4, 13.4] {
        s.block(TRIM, [0., 0.1, 12.4, 0.7], y - 0.3, y);
    }
    for (y, n, wide, high) in [
        (1.6, 4, 1.5, 2.8),
        (5.8, 4, 1.7, 2.9),
        (9.9, 5, 1.4, 2.6),
        (19.4, 3, 0.9, 1.6),
        (22.2, 2, 0.8, 1.3),
    ] {
        let span = if y > 19. { 1.9 * n as f32 } else { 11.4 };
        for t in bays(span, n) {
            s.square_pane(TRIM, f(t, y - 0.15, 0.03), out, [wide + 0.5, high + 0.35]);
            s.square_pane(PANE, f(t, y, 0.08), out, [wide, high]);
        }
    }
    // The clock that knows the moon, the month and the day.
    let c = f(0., 16.3, 0.02);
    for (r, tone, d) in [
        (2.1, TRIM, 0.1),
        (1.85, BLUE, 0.16),
        (1.2, GOLD, 0.2),
        (0.95, BLUE, 0.24),
    ] {
        let n = s.steps(20, 12, 8);
        let disc: Vec<_> = (0..n)
            .map(|i| r * Vec2::from_angle(TAU * i as f32 / n as f32))
            .collect();
        s.relief(tone, c, out, &disc, d);
    }
    s.beam(
        GOLD,
        c + Vec3::new(0., 0., -0.3),
        c + Vec3::new(0.9, 1.1, -0.3),
        0.14,
    );
    glaze(
        s,
        Some(TRIM),
        [0., 15., 12., 30.],
        &[1.8, 5.8, 9.9],
        [1.2, 2.3, 4.2],
    );
    // The way in, up steps between two stone people.
    let x = 7.4;
    s.block(TRIM, [x, 1.6, 5.4, 4.4], 0., 6.4);
    s.block(RED, [x, 3.6, 5.2, 5.], 0., 8.6);
    s.ridged(TILES, [x, 3.6, 5.6, 5.4], 8.6, 2.4);
    s.light(DARK, f(x, 1.7, 0.62), out, [2., 3.4], false);
    for side in [-1., 1.] {
        s.post(
            STONE,
            Vec2::new(x + side * 1.8, -0.9),
            &[(0.4, 0.6), (0.4, 1.9), (0., 1.9)],
            6,
        );
        s.figure(STONE, Vec2::new(x + side * 1.8, -0.9), 1.9, 2.4);
    }
    s.stairs([x, -2.2, 3.4, 3.2], 0., 1.7);
    // The wide house at the back, and Schwab's house beside it.
    s.block(RED, [14., 23.6, 16., 25.], 0., 10.);
    s.taper(TILES, [14., 23.6, 16.8, 25.8], 9.9, 16., [1., 10.]);
    glaze(
        s,
        Some(TRIM),
        [14., 23.6, 16., 25.],
        &[1.8, 5.8],
        [1.2, 2.3, 4.],
    );
    s.block(PLASTER, [19.2, 5., 14.8, 10.], 0., 11.4);
    s.placed(Vec2::new(19.2, 5.), 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 9.6, 15.4], 11.4, 7.);
    });
    glaze(
        s,
        Some(RED),
        [19.2, 5., 14.8, 10.],
        &[1.6, 5.2, 8.6],
        [1.3, 2.2, 2.9],
    );
    let line = [
        (-7.4, 0.),
        (7.4, 0.),
        (7.4, 1.4),
        (5.6, 1.8),
        (5.2, 4.),
        (3.2, 4.6),
        (2.8, 7.),
        (1.2, 8.),
        (0., 9.2),
        (-1.2, 8.),
        (-2.8, 7.),
        (-3.2, 4.6),
        (-5.2, 4.),
        (-5.6, 1.8),
        (-7.4, 1.4),
    ]
    .map(Vec2::from);
    standing(s, PLASTER, Vec3::new(19.2, 11.4, 0.5), out, &line, 0.5);
    for (x, y) in [(-2., 12.4), (2., 12.4), (0., 16.)] {
        s.square_pane(PANE, Vec3::new(19.2 + x, y, -0.06), out, [1.2, 1.8]);
    }
    // Roland, with a sword as long as he is.
    let r = Vec2::new(-4., -19.);
    s.post(
        STONE,
        r,
        &[(1.8, 0.6), (1.7, 1.5), (0.9, 1.7), (0.7, 3.6), (0., 3.6)],
        8,
    );
    s.figure(STONE, r, 3.6, 3.4);
    s.beam(
        LEAD,
        point(r + Vec2::new(0.8, 0.), 3.8),
        point(r + Vec2::new(0.8, 0.), 7.4),
        0.14,
    );
    folk(
        s,
        &[
            (-9., -14.),
            (2., -12.),
            (6., -9.),
            (7.2, -9.4),
            (16., -8.),
            (-8., -4.),
        ],
        0.63,
    );
}
