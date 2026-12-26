//! Mojiaoshan, the palace hill of Liangzhu, five thousand years old: earth carried up in baskets
//! until there was a hill in the rice, and halls on top. `+z` is south.
use super::*;

const LOAM: Colour = [158, 132, 92];
const RED_CLAY: Colour = [178, 118, 80];
const SAND: Colour = [214, 194, 142];
const THATCH: Colour = [172, 146, 92];
const REED: Colour = [190, 168, 118];
const POLE: Colour = [122, 92, 60];
const MEADOW: Colour = [112, 130, 70];
const GRAVEL: Colour = [204, 196, 176];
const HALF: Vec2 = Vec2::new(100., 62.);
const HIGH: f32 = 6.;

/// The seven house floors: `[x, z, length, width]`.
const FLOORS: [[f32; 4]; 7] = [
    [-56., -21., 34., 17.],
    [-12., -21., 36., 17.],
    [36., -21., 40., 18.],
    [-60., 14., 30., 17.],
    [-22., 15., 31., 16.],
    [18., 15., 32., 16.],
    [57., 14., 29., 17.],
];

/// The upper terrace on the platform: 180 by 97 m at its foot.
fn mound(p: Vec2) -> f32 {
    let q = Vec2::new(p.x.abs() - 78., p.y.abs() - 36.).max(Vec2::ZERO);
    let d = q.length();
    LOW + (HIGH - LOW) * (1. - eased(0., 13., d))
}

pub(super) fn palace_hill(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let lived_in = phase == "palace";
    let tone = move |p: Vec2, steep: f32| {
        Some(if phase != "palace" {
            MEADOW
        } else if steep > 0.2 {
            LOAM
        } else if mound(p) < 1.2 {
            SAND
        } else {
            RED_CLAY
        })
    };
    s.land(HALF, [60, 40], mound, tone);
    s.heap(HALF, 4., mound);
    for (i, &[x, z, l, w]) in FLOORS.iter().enumerate() {
        match phase {
            "palace" => {
                s.taper(
                    RED_CLAY,
                    [x, z, l, w],
                    HIGH - 0.5,
                    HIGH + 1.1,
                    [l - 2., w - 2.],
                );
                long_house(s, [x, z, l - 7., w - 7.], HIGH + 1.1);
            }
            "grass" => {
                s.taper(
                    MEADOW,
                    [x, z, l, w],
                    HIGH - 0.6,
                    HIGH + 0.9,
                    [l - 7., w - 7.],
                );
            }
            _ => {
                // Low frames of gravel show where each house stood, with a stump for each post.
                s.block(GRAVEL, [x, z, l - 5., w - 5.], HIGH - 0.4, HIGH + 0.9);
                for k in 0..s.steps(14, 14, 0) {
                    let u = (k / 2) as f32 / 6. - 0.5;
                    let v = if k % 2 == 0 { -0.5 } else { 0.5 };
                    let q = Vec2::new(x + u * (l - 8.), z + v * (w - 8.));
                    let h = 1.2 + 0.4 * spread(k + i);
                    s.post(POLE, q, &[(0.3, HIGH), (0.3, HIGH + h)], 6);
                }
            }
        }
    }
    if lived_in {
        // Steps down to the sand where everybody meets, and stores on legs.
        for x in [-40., 0., 40.] {
            let foot = Vec3::new(x, LOW, 51.);
            s.climb(POLE, foot, Vec3::new(x, HIGH, 36.), 5., 0.);
        }
        for i in 0..5 {
            store(s, Vec2::new(88., 22. * i as f32 - 44.));
        }
    } else {
        for i in 0..s.steps(16, 12, 6) {
            let side = if i % 2 == 0 { -1. } else { 1. };
            let p = Vec2::new(side * (82. + 12. * spread(i)), 110. * (spread(i * 5) - 0.5));
            s.tree(p, mound(p) - 0.2, 7. + 4. * spread(i + 2));
        }
    }
    if phase == "now" {
        s.block(GRAVEL, [0., -2., 150., 3.], HIGH - 0.4, HIGH + 0.1);
    }
}

/// A long house of poles and reeds, its thatch almost down to the ground.
fn long_house(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32) {
    s.block(REED, [x, z, l - 1., w - 1.2], lo, lo + 2.8);
    for i in 0..s.steps(8, 6, 0) {
        let u = x + (l - 0.6) * (i as f32 / (s.steps(8, 6, 2) - 1) as f32 - 0.5);
        for v in [-1., 1.] {
            let p = Vec2::new(u, z + v * 0.5 * w);
            s.post(POLE, p, &[(0.2, lo), (0.17, lo + 2.7)], s.steps(6, 5, 4));
        }
    }
    if s.near() {
        s.block(SHADE, [x, z + 0.5 * w - 0.56, 2.2, 0.12], lo, lo + 2.1);
    }
    let top = lo + 2.5 + 0.62 * w;
    s.taper(
        THATCH,
        [x, z, l + 2.4, w + 2.6],
        lo + 2.2,
        top,
        [0.78 * l, 0.5],
    );
    s.block(POLE, [x, z, 0.8 * l, 0.5], top - 0.15, top + 0.2);
    // The ridge poles cross at both ends.
    for side in [-1., 1.] {
        let u = x + side * 0.39 * l;
        for v in [-1., 1.] {
            let a = Vec3::new(u, top - 0.8, z + 0.9 * v);
            s.rod(POLE, a, Vec3::new(u, top + 1., z - 0.7 * v), 0.1);
        }
    }
}

/// A rice store on legs, out of the wet and away from the mice.
fn store(s: &mut Site, p: Vec2) {
    for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + Vec2::new(1.7 * a, 1.7 * b);
        s.post(POLE, q, &[(0.16, 0.), (0.15, LOW + 1.7)], 5);
    }
    s.block(REED, [p.x, p.y, 4.4, 4.4], LOW + 1.6, LOW + 3.6);
    s.taper(THATCH, [p.x, p.y, 6., 6.], LOW + 3.4, LOW + 6.2, [2., 0.3]);
}
