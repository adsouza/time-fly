//! Sewell: a town for sixteen thousand people with no streets at all, only stairs. It's on the side of a
//! mountain, over a copper mine. `+z` is down.
use super::*;

const HALF: Vec2 = Vec2::new(70., 76.);
const HIGH: f32 = 54.;
const PAINT: [Colour; 6] = [
    [226, 178, 66],
    [184, 62, 50],
    [92, 140, 84],
    [78, 126, 164],
    [222, 120, 62],
    [226, 214, 184],
];
const SNOW: Colour = [240, 244, 248];
const ZINC: Colour = [150, 142, 134];

fn slope(p: Vec2) -> f32 {
    let ease = |t: f32| t.clamp(0., 1.);
    let t = ease((p.y + 62.) / 126.);
    let wave = 2.2 * (0.13 * p.x + 0.4).sin() * (0.11 * p.y + 1.).cos();
    let w = ease((p.x.abs() - 40.) / 8.);
    let edge = ease((HALF.x - 1. - p.x.abs()) / 15.).min(ease((p.y + HALF.y - 1.) / 13.));
    (HIGH * (1. - t) + wave * w * (1. - t)) * edge
}

pub(super) fn town(s: &mut Site) {
    let phase = s.phase.unwrap_or("saved");
    let begun = phase == "begun";
    s.land(HALF, [56, 60], slope, |p, steep| {
        let drift = (0.13 * p.x + 0.05 * p.y).sin() + (0.12 * p.y - 0.06 * p.x).cos();
        Some(if slope(p) < 0.4 {
            [136, 124, 112]
        } else if drift > 1.9 - 0.025 * slope(p) && steep < 0.9 {
            SNOW
        } else if drift < -0.6 {
            [128, 104, 88]
        } else {
            [146, 124, 106]
        })
    });
    s.heap(HALF, 4., slope);
    stairs(s, begun);
    if begun {
        for (x, z) in [(-14., 40.), (12., 44.), (-16., 26.), (14., 22.)] {
            let p = Vec2::new(x, z);
            let y = slope(p);
            s.block([172, 140, 100], [x, z, 12., 6.], y - 3., y + 3.4);
            s.ridged(ZINC, [x, z, 13., 7.], y + 3.3, 1.8);
            for i in 0..3 {
                sash(
                    s,
                    OAK,
                    Vec3::new(x - 4. + 4. * i as f32, y + 0.8, z + 3.03),
                    Vec2::Y,
                    [1.1, 1.4],
                );
            }
        }
        for i in 0..4 {
            super::super::antillas::mule(
                s,
                Vec2::new(5. + 0.8 * i as f32, 66. - 3.6 * i as f32),
                slope(Vec2::new(6., 66. - 3.6 * i as f32)),
                Vec2::NEG_Y,
                Some([150, 142, 130]),
            );
        }
        s.beam(
            OAK,
            Vec3::new(3., slope(Vec2::new(3., -58.)) - 1., -58.),
            Vec3::new(3., HIGH + 4., -58.),
            0.2,
        );
        s.block([196, 70, 58], [4.6, -58., 3., 0.1], HIGH + 2.4, HIGH + 3.9);
        folk(s, &[(-6., 71.), (-8., 70.), (14., 72.)], 0.);
        return;
    }
    let gone = matches!(phase, "gone" | "saved");
    for j in 0..5 {
        for side in [-1., 1.] {
            for i in 0..2 {
                let k = 2 * j + i + 3 * usize::from(side > 0.);
                if gone && (k * 7) % 11 < 4 {
                    if (k * 7) % 11 < 2 {
                        bare(s, j, side, i);
                    }
                    continue;
                }
                let mut c = PAINT[k % 6];
                if phase == "gone" {
                    c = tone(c, -30);
                }
                block_of(s, c, j, side, i, phase == "full");
            }
        }
    }
    let y = |z: f32| slope(Vec2::new(0., z));
    if phase == "full" {
        for (x, z) in [
            (1.4, 60.),
            (-1.2, 52.),
            (0.6, 47.),
            (-1.4, 38.),
            (1., 33.),
            (0., 20.),
            (1.5, 14.),
            (-1., 4.),
            (0.4, -8.),
            (-1.3, -14.),
            (1.1, -27.),
        ] {
            folk(s, &[(x, z)], y(z) + 0.8);
        }
        folk(
            s,
            &[
                (-10., 71.),
                (-9., 72.),
                (-13., 70.),
                (10., 71.),
                (14., 72.),
                (20., 70.),
            ],
            0.,
        );
    } else if phase == "saved" {
        folk(s, &[(-8., 71.), (-7., 72.), (6., 71.)], 0.);
        folk(s, &[(0.8, 40.)], y(40.) + 0.8);
    }
}

fn terrace(j: usize, side: f32, i: usize) -> Vec2 {
    Vec2::new(
        side * (16. + 21. * i as f32),
        50. - 23. * j as f32 - 4. * i as f32,
    )
}

/// The big staircase up the middle, with landings, and rails for when it's all ice.
fn stairs(s: &mut Site, begun: bool) {
    let wide = if begun { 2. } else { 7. };
    let c = if begun {
        [172, 140, 100]
    } else {
        [156, 152, 144]
    };
    let n = s.steps(96, 48, 24);
    for i in 0..n {
        let z = 64. - 118. * (i as f32 + 0.5) / n as f32;
        let y = slope(Vec2::new(0., z));
        let d = 118. / n as f32;
        s.block(c, [0., z, wide, d], (y - 1.6).max(0.), y + 0.8);
    }
    if begun {
        return;
    }
    for x in [-3.3, 0., 3.3] {
        let m = s.steps(24, 12, 6);
        let at = |i: usize| {
            let z = 63. - 116. * i as f32 / m as f32;
            Vec3::new(x, slope(Vec2::new(0., z)) + 1.8, z)
        };
        for i in 0..m {
            s.rod([196, 64, 52], at(i), at(i + 1), 0.06);
            s.rod([196, 64, 52], at(i) - Vec3::Y, at(i), 0.06);
        }
    }
}

/// A block of flats, or rooms with four beds, up on its own flat bit. All of it's wood.
fn block_of(s: &mut Site, c: Colour, j: usize, side: f32, i: usize, busy: bool) {
    let p = terrace(j, side, i);
    let lo = slope(p + Vec2::new(0., 5.));
    let floors = 3 + (j + i) % 3;
    let hi = slope(p) + 3. * floors as f32;
    let [l, w] = [18., 9.];
    s.block(
        [146, 142, 134],
        [p.x, p.y, l + 1., w + 1.],
        (lo - 3.).max(0.),
        lo + 1.,
    );
    s.block(c, [p.x, p.y, l, w], lo + 0.9, hi);
    s.ridged(ZINC, [p.x, p.y, l + 1.2, w + 1.2], hi - 0.1, 2.3);
    let mut y = hi - 2.3;
    let n = s.steps(7, 5, 3);
    while y > lo + 1.4 {
        for v in [Vec2::Y, Vec2::NEG_Y] {
            for q in 0..n {
                let x = p.x + l * ((q as f32 + 0.5) / n as f32 - 0.5);
                let ground = slope(Vec2::new(x, p.y + 5.4 * v.y));
                if y > ground + 0.6 {
                    sash(
                        s,
                        LIME,
                        Vec3::new(x, y, p.y + (0.5 * w + 0.03) * v.y),
                        v,
                        [1.2, 1.5],
                    );
                }
            }
        }
        // A gallery along the front of every floor.
        s.block(OAK, [p.x, p.y + 0.5 * w + 0.7, l, 1.4], y - 0.75, y - 0.6);
        if s.near() {
            s.beam(
                OAK,
                Vec3::new(p.x - 0.5 * l, y + 0.3, p.y + 0.5 * w + 1.3),
                Vec3::new(p.x + 0.5 * l, y + 0.3, p.y + 0.5 * w + 1.3),
                0.06,
            );
        }
        y -= 3.;
    }
    // A way in from the stairs.
    let y = slope(Vec2::new(0., p.y)) + 0.7;
    if i == 0 {
        s.block(OAK, [side * 5.4, p.y + 5.2, 5., 1.6], y - 0.4, y);
    }
    if busy {
        let q = p + Vec2::new(6., -2.);
        s.post(DARK, q, &[(0.35, hi), (0.35, hi + 3.6)], 6);
    }
}

/// What's left after they've taken one down: the flat bit it stood on.
fn bare(s: &mut Site, j: usize, side: f32, i: usize) {
    let p = terrace(j, side, i);
    let lo = slope(p + Vec2::new(0., 5.));
    let up = slope(p);
    s.block(
        [146, 142, 134],
        [p.x, p.y, 19., 10.],
        (lo - 3.).max(0.),
        up + 0.7,
    );
    s.broken([146, 142, 134], [p.x, p.y - 4.6, 18., 0.7], up + 0.6, 0.9);
}
