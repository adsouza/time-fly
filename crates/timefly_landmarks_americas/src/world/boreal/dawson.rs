//! The riverfront at Dawson, and the fishing place before it. `+z` is the river.
use super::*;

const LOG: Colour = [156, 124, 90];
const CANVAS: Colour = [228, 220, 198];
const WHITE: Colour = [238, 238, 232];
const RED: Colour = [176, 62, 52];

pub(super) fn front(s: &mut Site) {
    let phase = s.phase.unwrap_or("keno");
    s.block([164, 150, 130], [0., 17., 96., 12.], 0., 0.62);
    match phase {
        "fish" => fishing(s),
        "rush" => rush(s),
        "quiet" => quiet(s),
        _ => {
            s.placed(Vec2::new(0., 4.), PI, keno);
            for i in 0..10 {
                s.block(OAK, [-22. + 4. * i as f32, 4., 1., 8.], 0., 0.8);
            }
            folk(s, &[(-10., 14.), (-11., 15.), (6., 14.), (24., 15.)], 0.62);
        }
    }
}

/// Racks of king salmon, all red, drying. It's for the winter, and the winter's eight months.
fn fishing(s: &mut Site) {
    for (x, z) in [(-26., -4.), (0., -2.), (24., -5.)] {
        for a in [-6., 0., 6.] {
            for b in [-1.4, 1.4] {
                s.beam(
                    OAK,
                    Vec3::new(x + a, 0., z + b),
                    Vec3::new(x + a, 4., z),
                    0.16,
                );
            }
        }
        for (y, b) in [(2.2, -0.7), (2.2, 0.7), (3.4, 0.)] {
            s.beam(
                OAK,
                Vec3::new(x - 7., y, z + b),
                Vec3::new(x + 7., y, z + b),
                0.12,
            );
            for i in 0..s.steps(18, 10, 5) {
                let n = s.steps(18, 10, 5) as f32;
                let q = x - 6.4 + 12.8 * i as f32 / (n - 1.);
                s.block([206, 88, 66], [q, z + b, 0.36, 0.14], y - 1., y - 0.05);
            }
        }
    }
    for (x, z) in [(-36., -18.), (-14., -20.), (12., -19.), (36., -16.)] {
        s.dome_on([172, 146, 110], [x, z], 0., 3.4, 3.);
        pane(s, DARK, Vec3::new(x, 0.1, z + 3.2), Vec2::Y, [1.2, 1.5]);
        smoke(s, Vec3::new(x, 3.4, z), 0.8);
    }
    for x in [-20., 14.] {
        s.placed(Vec2::new(x, 18.), 0.1, |s| {
            s.polygon(
                [196, 164, 118],
                &[
                    Vec2::new(-3., 0.),
                    Vec2::new(-1.4, -0.5),
                    Vec2::new(1.4, -0.5),
                    Vec2::new(3., 0.),
                    Vec2::new(1.4, 0.5),
                    Vec2::new(-1.4, 0.5),
                ],
                0.62,
                1.1,
            )
        });
    }
    folk(
        s,
        &[
            (-24., 1.),
            (-22., 1.4),
            (2., 3.),
            (3., 2.),
            (22., 0.),
            (-12., -14.),
            (16., 15.),
        ],
        0.,
    );
}

/// Everyone in the world's here. Most of the gold had gone before they'd bought the shovel.
fn rush(s: &mut Site) {
    for i in 0..18 {
        let x = -44. + 5.2 * i as f32;
        for (j, z) in [2., -20., -27.].into_iter().enumerate() {
            if (i * 3 + j) % 5 == 0 {
                continue;
            }
            tent(
                s,
                Vec2::new(x + 1.2 * j as f32, z + 1.3 * ((i * 7 + j) % 3) as f32),
                (i + j) % 4,
            );
        }
    }
    for (i, x) in [-36., -24., -13., 0., 12., 25., 37.]
        .into_iter()
        .enumerate()
    {
        shop(s, Vec2::new(x, -9.), 5.4 + 0.9 * (i % 3) as f32, i, 0.);
    }
    for i in 0..9 {
        s.placed(
            Vec2::new(-42. + 10.4 * i as f32, 20.),
            0.5 * PI + 0.1 * (i % 3) as f32,
            |s| super::super::carib::boat(s, 6., 0.6),
        );
    }
    let crowd: Vec<(f32, f32)> = (0..34)
        .map(|i| (-44. + 2.7 * i as f32, 9. + 4.4 * ((0.618 * i as f32) % 1.)))
        .collect();
    folk(s, &crowd, 0.);
}

fn tent(s: &mut Site, p: Vec2, k: usize) {
    let [l, h] = [3.6 + 0.4 * k as f32, 2.4 + 0.2 * k as f32];
    s.gabled(CANVAS, [p.x, p.y, 3., l], [0.02, h]);
    pane(
        s,
        DARK,
        Vec3::new(p.x, 0.05, p.y + 0.5 * l),
        Vec2::Y,
        [0.7, 1.4],
    );
}

/// A shop with a big flat front, so that it looks like more shop. `lean` is what the ice in the ground does.
fn shop(s: &mut Site, p: Vec2, h: f32, i: usize, lean: f32) {
    let c = [[206, 178, 128], [158, 178, 172], [204, 142, 112], LOG][i % 4];
    let c = if lean > 0. { tone(c, -36) } else { c };
    s.block(
        tone(LOG, if lean > 0. { -30 } else { 0 }),
        [p.x, p.y, 9., 11.],
        0.,
        0.7 * h,
    );
    s.gabled(
        [118, 108, 98],
        [p.x, p.y, 9.6, 11.4],
        [0.7 * h - 0.1, 0.96 * h],
    );
    s.loft(
        c,
        Vec3::new(p.x, 0., p.y + 5.8),
        Vec3::new(p.x + lean, h, p.y + 5.8),
        Vec2::new(4.8, 0.3),
    );
    for x in [-2.8, 2.8] {
        sash(
            s,
            WHITE,
            Vec3::new(p.x + x + 0.3 * lean, 1.2, p.y + 6.12),
            Vec2::Y,
            [1.7, 1.7],
        );
    }
    pane(
        s,
        OAK,
        Vec3::new(p.x + 0.2 * lean, 0.1, p.y + 6.12),
        Vec2::Y,
        [1.3, 2.3],
    );
}

fn quiet(s: &mut Site) {
    for (i, x) in [-36., -13., 12., 37.].into_iter().enumerate() {
        shop(
            s,
            Vec2::new(x, -9.),
            5.4 + 0.9 * (i % 3) as f32,
            i,
            0.5 + 0.3 * (i % 2) as f32,
        );
    }
    for i in 0..9 {
        s.boulder(
            TURF,
            Vec2::new(-40. + 10. * i as f32, 3. + 2. * (i % 3) as f32),
            0.,
            1.2,
        );
    }
    folk(s, &[(-20., 13.)], 0.62);
}

/// The Keno: a hotel on a raft with a wheel at the back. She only needs water up to your knee.
fn keno(s: &mut Site) {
    let hull: Vec<Vec2> = [
        (-21., 0.),
        (-19., -2.6),
        (-14., -4.4),
        (16., -4.6),
        (17., -4.),
        (17., 4.),
        (16., 4.6),
        (-14., 4.4),
        (-19., 2.6),
    ]
    .map(|(x, z)| Vec2::new(x, z))
    .to_vec();
    s.polygon(WHITE, &hull, 0.8, 2.2);
    s.polygon([186, 172, 146], &hull, 2.1, 2.34);
    let deck = |s: &mut Site, [x, l, w]: [f32; 3], lo: f32, h: f32| {
        s.block(WHITE, [x, 0., l, w], lo, lo + h);
        s.block(
            [196, 184, 160],
            [x, 0., l + 1.8, w + 1.8],
            lo + h - 0.05,
            lo + h + 0.2,
        );
        let n = (l / 2.2) as usize;
        for side in [-1., 1.] {
            for i in 0..n {
                let q = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
                pane(
                    s,
                    if i % 3 == 1 { RED } else { PANE },
                    Vec3::new(
                        q,
                        lo + if i % 3 == 1 { 0.1 } else { 0.9 },
                        side * (0.5 * w + 0.03),
                    ),
                    Vec2::new(0., side),
                    [0.9, if i % 3 == 1 { 1.9 } else { 1. }],
                );
                s.rod(
                    WHITE,
                    Vec3::new(q, lo, side * (0.5 * w + 0.8)),
                    Vec3::new(q, lo + h, side * (0.5 * w + 0.8)),
                    0.06,
                );
            }
        }
    };
    deck(s, [1.6, 27., 7.4], 2.3, 2.9);
    deck(s, [1., 21., 6.4], 5.3, 2.5);
    deck(s, [-3., 9., 4.4], 7.9, 2.1);
    s.block(WHITE, [-5.4, 0., 3.4, 3.4], 10.1, 12.3);
    s.block(RED, [-5.4, 0., 4., 4.], 12.2, 12.5);
    for v in SIDES {
        pane(
            s,
            PANE,
            point(Vec2::new(-5.4, 0.) + 1.73 * v, 10.9),
            v,
            [2.6, 1.1],
        );
    }
    s.post(
        DARK,
        Vec2::new(-10., 0.),
        &[(0.55, 7.8), (0.55, 15.4), (0.75, 15.6), (0.75, 16.)],
        s.steps(12, 8, 6),
    );
    // The wheel. It's red, and it pushes.
    let hub = Vec3::new(20., 3.4, 0.);
    let n = s.steps(14, 10, 7);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        let r = Vec3::new(a.cos(), a.sin(), 0.);
        let p = hub + 2.7 * r;
        s.beam(RED, p - Vec3::Z * 3., p + Vec3::Z * 3., 0.4);
        for z in [-2.9, 2.9] {
            s.rod(RED, hub + Vec3::Z * z, p + Vec3::Z * z, 0.09);
        }
    }
    s.rod(DARK, hub - Vec3::Z * 3.6, hub + Vec3::Z * 3.6, 0.2);
    for z in [-3.5, 3.5] {
        s.beam(WHITE, Vec3::new(15., 2.6, z), Vec3::new(20.4, 3.4, z), 0.5);
    }
}
