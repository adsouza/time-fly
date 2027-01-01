//! Kernavė, an early capital of the Lithuanian dukes: castles of logs on steep hills over the Neris, with
//! wooden steps between them. The people who lived there burned them in 1390, so that nobody else should
//! have them. `+x` is the east.
use super::*;

/// The hills: middle, length and width of the top, height, and how far the slope goes out.
const HILLS: [([f32; 2], [f32; 2], f32, f32); 4] = [
    // The Altar, low and in the middle; Mindaugas' Throne; Lizdeika's; and the Castle Hill.
    ([0., 14.], [30., 24.], 9., 17.),
    ([6., -48.], [46., 26.], 15., 21.),
    ([-74., -4.], [44., 30.], 15., 21.),
    ([74., 10.], [52., 34.], 15., 21.),
];
const SLOPE: Colour = [104, 138, 76];
const TOP: Colour = [126, 152, 88];

pub(super) fn hills(s: &mut Site) {
    let old = s.phase == Some("castles");
    for (i, (at, [l, w], h, out)) in HILLS.into_iter().enumerate() {
        s.placed(at.into(), 0.15 * i as f32 - 0.2, |s| {
            let ring = |t: f32| -> Vec<Vec2> {
                let n = 16;
                (0..n)
                    .map(|k| {
                        let v = Vec2::from_angle(TAU * k as f32 / n as f32);
                        let r = 1. + 0.05 * (3. * TAU * k as f32 / n as f32 + i as f32).sin();
                        r * Vec2::new((0.5 * l + t * out) * v.x, (0.5 * w + t * out) * v.y)
                    })
                    .collect()
            };
            for k in 0..4 {
                let t = k as f32 / 4.;
                let [lo, hi] = [ring(1. - t), ring(0.75 - t)];
                for j in 0..lo.len() {
                    let m = (j + 1) % lo.len();
                    let line = [
                        point(lo[j], h * t),
                        point(lo[m], h * t),
                        point(hi[m], h * (t + 0.25)),
                        point(hi[j], h * (t + 0.25)),
                    ];
                    face(s.m.part(SLOPE), &line, point(lo[j] + lo[m], 60.));
                }
                let [a, b] = [l + 1.7 * out * (1. - t), w + 1.7 * out * (1. - t)];
                let y = h * (t + 0.125);
                s.m.collide(Vec3::new(0., 0.5 * y, 0.), Vec3::new(0.8 * a, y, 0.8 * b));
            }
            s.polygon(TOP, &ring(0.), h - 0.4, h);
            if old {
                castle(s, i, [l, w], h, &ring(-0.06));
            }
        });
    }
    if old {
        town(s);
    }
    ways(s, old);
}

/// A wall of logs along the edge, and what stood inside.
fn castle(s: &mut Site, i: usize, [l, w]: [f32; 2], h: f32, edge: &[Vec2]) {
    let n = edge.len();
    for k in 0..n {
        let [a, b] = [edge[k], edge[(k + 1) % n]];
        if k == 3 {
            // The gate, under a tower.
            let m = 0.5 * (a + b);
            s.placed(m, facing(m.normalize()), |s| {
                log_box(s, [0., -1., 5., 5.], [h, h + 8.]);
                s.taper(SHAKES, [0., -1., 7., 7.], h + 7.9, h + 11.4, [0.2, 0.2]);
                s.square_pane(DARK, Vec3::new(0., h + 0.1, 1.98), Vec2::Y, [2.4, 3.2]);
            });
            continue;
        }
        if i == 0 {
            continue;
        }
        logs(s, [a, b], [h, h + 3.4]);
        let line = [a, b].map(|p| point(p, h + 3.7));
        s.beam(SHAKES, line[0], line[1], 0.8);
    }
    let hall = |s: &mut Site, [x, z, l, w]: [f32; 4], tall: f32| {
        log_box(s, [x, z, l, w], [h, h + tall]);
        s.placed(Vec2::new(x, z), 0., |s| {
            s.ridged(SHAKES, [0., 0., l + 1.6, w + 1.6], h + tall, 0.6 * w);
            for e in [-1., 1.] {
                s.roof_end(
                    LOG,
                    e * 0.5 * l,
                    0.5 * w,
                    [h + tall, h + tall + 0.52 * w],
                    0.3,
                );
            }
            s.square_pane(
                DARK,
                Vec3::new(0., h + 0.1, 0.5 * w + 0.25),
                Vec2::Y,
                [1.3, 2.],
            );
        });
    };
    match i {
        0 => {
            // A fire that was never let go out.
            for k in 0..8 {
                let v = 3.4 * Vec2::from_angle(0.25 * PI * k as f32);
                s.boulder(STONE, v, h - 0.2, 0.7);
            }
            s.post(
                [226, 128, 52],
                Vec2::ZERO,
                &[(1.2, h), (0.8, h + 1.), (0., h + 2.6)],
                7,
            );
            folk(s, &[(5., 1.), (-4., 4.), (0., -6.)], h);
        }
        1 => {
            hall(s, [-6., 0., 17., 8.], 5.2);
            hall(s, [12., -3., 7., 6.], 3.);
            log_box(s, [8., 6., 5., 5.], [h, h + 9.]);
            s.taper(SHAKES, [8., 6., 6.6, 6.6], h + 8.9, h + 13., [0.2, 0.2]);
            folk(s, &[(3., 5.), (4., 6.)], h);
        }
        _ => {
            for k in 0..4 {
                let (a, b) = ((k % 2) as f32 - 0.5, (k / 2) as f32 - 0.5);
                hall(s, [0.46 * l * a, 0.44 * w * b, 8., 5.4], 2.8);
            }
            folk(s, &[(0., 0.), (2., 1.)], h);
        }
    }
}

/// The craftsmen's houses at the foot of the hills, each in its own yard.
fn town(s: &mut Site) {
    for i in 0..12 {
        let (a, b) = ((i % 6) as f32, (i / 6) as f32);
        let p = Vec2::new(-82. + 32. * a + 9. * b, 58. + 19. * b);
        s.placed(p, 0.2 * ((i * 5) % 7) as f32 - 0.6, |s| {
            log_box(s, [0., 0., 7., 5.], [0., 2.6]);
            s.ridged(SHAKES, [0., 0., 8.6, 6.6], 2.6, 2.8);
            for e in [-1., 1.] {
                s.roof_end(LOG, e * 3.5, 2.5, [2.6, 5.2], 0.3);
            }
            s.square_pane(DARK, Vec3::new(0.8, 0.6, 2.75), Vec2::Y, [1.1, 1.8]);
            logs(s, [Vec2::new(-6., 6.), Vec2::new(6., 6.)], [0.3, 1.4]);
            logs(s, [Vec2::new(-6., -4.5), Vec2::new(-6., 6.)], [0.3, 1.4]);
        });
    }
    folk(
        s,
        &[(-60., 68.), (-30., 67.), (10., 68.), (12., 69.), (44., 67.)],
        0.62,
    );
}

/// Steps of planks up each hill, with a rail.
fn ways(s: &mut Site, old: bool) {
    for (i, (at, [_, w], h, out)) in HILLS.into_iter().enumerate() {
        s.placed(at.into(), 0.15 * i as f32 - 0.2, |s| {
            let [lo, hi] = [0.5 * w + out + 1., 0.5 * w - 0.5];
            let n = s.steps(26, 13, 6);
            for k in 0..n {
                let t = (k as f32 + 0.5) / n as f32;
                let z = lo + (hi - lo) * t;
                s.block(
                    LOG,
                    [-6., z, 2., 0.9 * (lo - hi) / n as f32],
                    h * t - 0.1,
                    h * t + 0.35,
                );
            }
            if !old && s.near() {
                for x in [-7.1, -4.9] {
                    let rail = [Vec3::new(x, 1.4, lo), Vec3::new(x, h + 1.3, hi)];
                    s.beam(LOG, rail[0], rail[1], 0.14);
                }
            }
        });
    }
    if !old {
        folk(
            s,
            &[(-6., 46.), (30., 50.), (31., 51.5), (-40., 44.), (60., 50.)],
            0.62,
        );
        for (i, (x, z)) in [
            (-104., 44.),
            (-44., 62.),
            (38., 66.),
            (108., 52.),
            (112., -40.),
            (-112., -44.),
        ]
        .into_iter()
        .enumerate()
        {
            tree(s, Vec2::new(x, z), 9. + (i % 3) as f32, i);
        }
    }
}
