//! Finca 6 in the Diquís delta: two round mounds of chiefs' houses with paved ramps, and great
//! spheres of stone in a line across the plaza. `+x` runs along the line, a little south of east.
use super::*;

const GABBRO: Colour = [106, 106, 104];
const COBBLES: Colour = [150, 144, 132];

/// The spheres set in the plaza: along the line, across it, and how wide they are.
const SPHERES: [(f32, f32, f32); 5] = [
    (-38.5, 30., 1.92),
    (-4., 30.6, 1.41),
    (38.5, 30., 1.7),
    (4., 22., 1.6),
    (15., 22., 1.5),
];

pub(super) fn plaza(s: &mut Site) {
    let phase = s.phase;
    let whole = phase == Some("village");
    let wild = phase == Some("wild");
    // Each mound: its middle, radius, height, the ramp's way out, length and width.
    let mounds = [
        (Vec2::new(-22., -58.), 15., 1.4, Vec2::NEG_X, [10.6, 11.4]),
        (Vec2::new(14., -46.), 12.5, 1.5, Vec2::Y, [18.5, 18.5]),
    ];
    s.with_finish(Finish::Stone, |s| {
        for (p, r, h, out, [run, wide]) in mounds {
            let top = if wild || phase == Some("now") {
                GRASS
            } else {
                EARTH
            };
            s.turn(COBBLES, p.into(), &[(r, 0.), (r - 0.15, h)]);
            s.turn(top, p.into(), &[(r - 0.6, h), (r - 0.9, h + 0.12)]);
            // The ramp, paved with river stones.
            let n = s.steps(8, 5, 3);
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let q = p + out * (r - 0.6 + run * (1. - t));
                let far = run / n as f32;
                let across = wide * (0.62 + 0.38 * (1. - t));
                let size = if out.x.abs() > 0.5 {
                    [far, across]
                } else {
                    [across, far]
                };
                let hi = 0.62 + (h - 0.62) * t;
                if !wild {
                    s.block(COBBLES, [q.x, q.y, size[0], size[1]], 0., hi);
                }
            }
            if whole {
                // The chief's round house: posts under a tall cone of palm.
                let k = 0.72 * r;
                for i in 0..s.steps(14, 10, 6) {
                    let q = p + radial(i, s.steps(14, 10, 6)) * (k - 1.);
                    s.post(TIMBER, q, &[(0.2, h), (0.18, h + 3.3)], 6);
                }
                roof(s, p, k, [h + 3., 1.25 * k]);
            }
        }
        for (i, (x, z, d)) in SPHERES.into_iter().enumerate() {
            // Banana drains cut the land about them, but these were never moved.
            let r = 0.5 * d;
            ball(
                s,
                Vec2::new(x, z),
                r,
                if wild { 0.35 } else { 0.62 } + 0.05 * (i % 2) as f32,
            );
        }
        for z in [-64.6, -51.4] {
            ball(s, Vec2::new(-49., z), 0.55, 0.62);
        }
        if phase == Some("now") {
            // More spheres brought back from gardens, in two rows on the grass.
            for i in 0..12 {
                let p = Vec2::new(36. + 4.6 * (i % 4) as f32, -36. + 5. * (i / 4) as f32);
                ball(s, p, 0.45 + 0.6 * spread(i + 2), 0.9);
            }
        }
    });
    if whole {
        for (i, (x, z)) in [
            (-46., -14.),
            (48., -20.),
            (-52., 6.),
            (54., 4.),
            (44., -58.),
            (-4., -14.),
        ]
        .into_iter()
        .enumerate()
        {
            let r = 4.4 + 1.4 * spread(i + 1);
            for j in 0..8 {
                let q = Vec2::new(x, z) + radial(j, 8) * (r - 0.8);
                s.post(TIMBER, q, &[(0.15, 0.), (0.13, 2.7)], 5);
            }
            roof(s, Vec2::new(x, z), r, [2.5, 1.3 * r]);
        }
    }
    if wild {
        s.forest([0., -14., 124., 118.], 74, [12., 25.], |p| {
            let clear = SPHERES.iter().all(|b| Vec2::new(b.0, b.1).distance(p) > 5.);
            (clear && mounds.iter().all(|m| m.0.distance(p) > m.1 + 2.)).then_some(0.)
        });
    } else if phase == Some("now") {
        for (i, (x, z)) in [
            (-58., 20.),
            (56., 34.),
            (-54., -34.),
            (58., -8.),
            (-10., 40.),
            (24., 44.),
        ]
        .into_iter()
        .enumerate()
        {
            s.tree(Vec2::new(x, z), 0., 11. + 5. * spread(i + 6));
        }
    }
}

/// A cone of palm leaves, open beneath.
fn roof(s: &mut Site, p: Vec2, r: f32, [eaves, rise]: [f32; 2]) {
    let n = s.steps(20, 12, 8);
    for i in 0..n {
        let [a, b] = [radial(i, n), radial(i + 1, n)].map(|w| point(p + w * r, eaves));
        let top = point(p, eaves + rise);
        let out = point(radial(2 * i + 1, 2 * n), 0.6);
        face(s.m.part(THATCH), &[a, b, top], out);
        let under = [a - Vec3::Y * 0.2, b - Vec3::Y * 0.2, top - Vec3::Y * 0.4];
        face(s.m.part(TIMBER), &under, -out);
    }
    for i in 0..5 {
        let t = (i as f32 + 0.5) / 5.;
        let k = 1.5 * r * (1. - t);
        s.m.collide(point(p, eaves + rise * t + 0.3), Vec3::new(k, rise / 5., k));
    }
}

/// A sphere `r` across the middle, `up` (as a share of its height) above the ground.
fn ball(s: &mut Site, p: Vec2, r: f32, up: f32) {
    let mid = r * (2. * up - 1.);
    let n = s.steps(8, 5, 4);
    let from = (-mid / r).clamp(-1., 1.).asin();
    let line: Vec<_> = (0..=n)
        .map(|i| {
            let a = from + (0.5 * PI - from) * i as f32 / n as f32;
            (r * a.cos(), (mid + r * a.sin()).max(0.))
        })
        .collect();
    s.turn(GABBRO, p.into(), &line);
}
