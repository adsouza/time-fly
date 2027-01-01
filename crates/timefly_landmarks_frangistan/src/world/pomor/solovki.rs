//! The Solovetsky Monastery on its island in the White Sea: walls of boulders as big as sheep, round towers
//! with wooden hats, and white churches inside. `+x` is east, `+z` south.
use super::*;

const ROUND: Colour = [150, 132, 118];
const LICHEN: Colour = [176, 128, 84];

/// The wall's corners, and which of them have towers.
const WALL: [(f32, f32, bool); 8] = [
    (-86., -224., true),
    (12., -236., true),
    (34., -194., true),
    (28., -156., true),
    (58., 40., true),
    (-26., 118., true),
    (-98., 46., true),
    (-88., -88., true),
];

pub(super) fn monastery(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.placed(Vec2::new(18., 55.), 0., |s| {
        s.polygon(GRASS, &WALL.map(|(x, z, _)| Vec2::new(x, z)), 0., 0.62);
        if phase == "wood" {
            stockade(s);
        } else {
            boulders(s);
            churches(s, phase == "now");
        }
    });
}

fn boulders(s: &mut Site) {
    let n = WALL.len();
    for i in 0..n {
        let [a, b] = [WALL[i], WALL[(i + 1) % n]].map(|(x, z, _)| Vec2::new(x, z));
        let along = b - a;
        let l = along.length();
        s.placed(0.5 * (a + b), along.y.atan2(along.x), |s| {
            s.with_finish(Finish::Stone, |s| {
                s.taper(ROUND, [0., 0., l, 6.4], 0., 7.4, [l, 4.4]);
                s.block(BRICK, [0., 0., l, 2.], 7.3, 9.4);
            });
            s.gabled(SHAKES, [0., 0., l, 6.4], [9.3, 11.6]);
            if s.near() {
                // The biggest stones stick out at the foot, orange with lichen.
                let k = (l / 5.) as usize;
                for j in 0..k {
                    let x = (j as f32 + 0.5) * l / k as f32 - 0.5 * l;
                    let r = 1.1 + 0.4 * ((j * 7) % 5) as f32 * 0.4;
                    for z in [-1., 1.] {
                        let c = if (i + j) % 3 == 0 { LICHEN } else { ROUND };
                        s.boulder(c, Vec2::new(x, 3. * z), 0.4 + 1.6 * ((j * 3) % 3) as f32, r);
                    }
                    s.square_pane(DARK, Vec3::new(x, 7.9, -1.02), Vec2::NEG_Y, [0.8, 0.8]);
                    s.square_pane(DARK, Vec3::new(x, 7.9, 1.02), Vec2::Y, [0.8, 0.8]);
                }
            }
        });
    }
    for (i, (x, z, tower)) in WALL.into_iter().enumerate() {
        if !tower {
            continue;
        }
        let p = Vec2::new(x, z);
        let r = if i == 3 || i == 2 { 6. } else { 8.6 };
        let k = s.steps(18, 12, 8);
        s.with_finish(Finish::Stone, |s| {
            s.post(
                ROUND,
                p,
                &[(r, 0.), (0.88 * r, 11.4), (0.88 * r, 12.4), (0., 12.4)],
                k,
            );
        });
        for j in 0..6 {
            let v = Vec2::from_angle(std::f32::consts::FRAC_PI_3 * j as f32);
            for y in [3., 8.6] {
                s.square_pane(
                    DARK,
                    point(p + (0.99 - 0.011 * y) * r * v, y),
                    v,
                    [0.9, 0.9],
                );
            }
        }
        s.post(
            SHAKES,
            p,
            &[
                (1.02 * r, 12.3),
                (0.3 * r, 21.),
                (0.3 * r, 23.6),
                (0., 27.6),
            ],
            k,
        );
        s.post(LOG, p, &[(0.27 * r, 20.8), (0.27 * r, 23.8)], 8);
    }
}

/// The fence of the first century, with a church of logs, a hall and huts inside.
fn stockade(s: &mut Site) {
    log_box(s, [-6., -14., 9., 9.], [0.4, 8.]);
    log_box(s, [0.6, -14., 4.4, 6.], [0.4, 5.]);
    s.gabled(SHAKES, [0.8, -14., 6., 7.6], [4.9, 7.6]);
    s.taper(SHAKES, [-6., -14., 11., 11.], 7.9, 9.2, [8., 8.]);
    s.post(LOG, Vec2::new(-6., -14.), &[(4.2, 8.8), (4.2, 11.)], 8);
    tent(
        s,
        [SHAKES, SHAKES],
        Vec2::new(-6., -14.),
        4.6,
        [10.9, 21.],
        8,
    );
    for (i, (x, z)) in [
        (-10., -50.),
        (-36., -20.),
        (-38., 6.),
        (14., 10.),
        (20., -36.),
        (-30., -70.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), 0.35 * i as f32, |s| {
            let l = if i == 0 { 16. } else { 8. };
            log_box(s, [0., 0., l, 7.], [0.4, 3.8]);
            s.gabled(SHAKES, [0., 0., l + 2., 8.6], [3.7, 7.]);
        });
    }
    let line = [(-70., -96.), (28., -100.), (46., 30.), (-64., 30.)].map(Vec2::from);
    for i in 0..4 {
        let [a, b] = [line[i], line[(i + 1) % 4]];
        logs(s, [a, b], [0.4, 4.6]);
        log_box(s, [a.x, a.y, 6., 6.], [0.4, 8.]);
        s.taper(SHAKES, [a.x, a.y, 8., 8.], 7.9, 12.4, [0.4, 0.4]);
    }
}

fn churches(s: &mut Site, now: bool) {
    // The Transfiguration, whose walls lean in, on a high floor.
    let c = Vec2::new(-6., -14.);
    s.block(WHITE, [c.x, c.y, 34., 38.], 0., 6.);
    s.taper(WHITE, [c.x, c.y, 26., 27.], 5.9, 26., [24., 25.]);
    let two = [WHITE, if now { LEAD } else { SHAKES }];
    for v in SIDES {
        let (half, side) = if v.x != 0. {
            (12., 12.5 * v.perp())
        } else {
            (12.5, 12. * v.perp())
        };
        strips(
            s,
            WHITE,
            [c + (half + 0.4) * v - side, c + (half + 0.4) * v + side],
            v,
            [8., 25.8],
            3,
        );
        scallops(
            s,
            two,
            [c + half * v - side, c + half * v + side],
            v,
            26.,
            3,
            5.,
        );
    }
    s.block(WHITE, [c.x, c.y, 17., 17.], 25.9, 30.);
    drum(
        s,
        two,
        c,
        4.2,
        [29.9, 38.4],
        if now { Cap::Onion } else { Cap::Helmet },
    );
    for (x, z) in [(-9., -9.), (-9., 9.), (9., -9.), (9., 9.)] {
        let p = c + Vec2::new(x, z);
        s.block(WHITE, [p.x, p.y, 6., 6.], 25.9, 28.);
        drum(
            s,
            two,
            p,
            2.2,
            [27.9, 33.],
            if now { Cap::Onion } else { Cap::Helmet },
        );
    }
    // The Dormition and the great dining room, one white block with small windows and three little domes.
    let d = Vec2::new(-10., -94.);
    s.block(WHITE, [d.x, d.y, 44., 34.], 0., 15.);
    s.taper(two[1], [d.x, d.y, 45., 35.], 14.9, 20., [28., 1.]);
    for v in SIDES {
        let (half, long) = if v.x != 0. { (22., 34.) } else { (17., 44.) };
        for t in bays(long, 7) {
            for y in [3., 9.] {
                s.light(
                    DARK,
                    point(d + half * v + t * v.perp(), y),
                    v,
                    [1.4, 2.6],
                    false,
                );
            }
        }
    }
    for z in [-8., 0., 8.] {
        drum(s, two, d + Vec2::new(17., z), 1.5, [15.5, 21.5], Cap::Onion);
    }
    // The covered walk that joins them.
    s.block(WHITE, [-13., -56., 6., 42.], 0., 8.6);
    s.gabled(two[1], [-13., -56., 7.2, 43.], [8.5, 11.]);
    for t in bays(42., 7) {
        for x in [-1., 1.] {
            s.light(
                DARK,
                Vec3::new(-13. + 3.02 * x, LOW, -56. + t),
                Vec2::new(x, 0.),
                [3.6, 5.],
                false,
            );
        }
    }
    if !now {
        return;
    }
    // The bell tower of 1777 on that walk.
    let b = Vec2::new(-7., -44.);
    s.block(WHITE, [b.x, b.y, 10., 10.], 0., 20.);
    s.post(
        WHITE,
        b,
        &[(4.8, 19.9), (4.8, 31.), (5.3, 31.2), (5.3, 32.), (0., 32.)],
        8,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5));
        s.light(DARK, point(b + 4.46 * v, 21.6), v, [2., 7.], false);
    }
    s.post(
        LEAD,
        b,
        &[(5.2, 31.9), (4., 34.6), (1.6, 36.), (1.4, 38.), (0.2, 42.)],
        8,
    );
    // Rows of cells round the yard.
    for [x, z, l, w, h] in [
        [-79., -40., 12., 60., 9.],
        [-77., 0., 14., 26., 9.],
        [-50., 32., 62., 13., 10.],
        [30., -40., 14., 32., 9.],
        [31., 30., 14., 40., 9.],
        [-42., -174., 66., 12., 10.],
        [32., -100., 12., 40., 10.],
        [4., -198., 26., 12., 8.],
    ] {
        let long = l > w;
        s.block(WHITE, [x, z, l, w], 0., h);
        s.gabled(IRON, [x, z, l + 1., w + 1.], [h - 0.1, h + 3.4]);
        for t in bays(l.max(w), (l.max(w) / 5.) as usize) {
            for k in [-1., 1.] {
                let (at, v) = if long {
                    (Vec2::new(x + t, z + 0.5 * k * w), Vec2::new(0., k))
                } else {
                    (Vec2::new(x + 0.5 * k * l, z + t), Vec2::new(k, 0.))
                };
                for y in [2., 5.8] {
                    s.square_pane(PANE, point(at, y), v, [1.1, 1.7]);
                }
            }
        }
    }
    // Saint Nicholas, and the Trinity.
    drum(
        s,
        [WHITE, LEAD],
        Vec2::new(2., -50.),
        1.6,
        [15., 21.],
        Cap::Onion,
    );
    s.block(WHITE, [2., -50., 9., 11.], 0., 15.2);
    s.block(WHITE, [25., -28., 18., 24.], 0., 14.);
    s.taper(LEAD, [25., -28., 19., 25.], 13.9, 17., [6., 8.]);
    drum(
        s,
        [WHITE, LEAD],
        Vec2::new(25., -28.),
        3.4,
        [16., 22.],
        Cap::Onion,
    );
}
