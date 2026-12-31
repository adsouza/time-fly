//! Sermermiut, where the ice comes out. `+z` is the fjord. Everyone who ever lived here had the same view.
use super::*;

const MOSS: Colour = [128, 136, 84];
const PEAT: Colour = [104, 88, 66];
const GNEISS: Colour = [138, 132, 126];
const BERG: Colour = [222, 236, 242];
const DEEP: Colour = [78, 116, 136];

pub(super) fn shore(s: &mut Site) {
    let phase = s.phase.unwrap_or("boardwalk");
    // The map has this bit as sea, so the land's been brought along.
    s.polygon(DEEP, &super::shore([112., 100.], 3), -40., -0.4);
    let land: Vec<Vec2> = super::shore([84., 46.], 5)
        .iter()
        .map(|p| *p + Vec2::new(0., -38.))
        .collect();
    s.polygon(GNEISS, &land, -40., 3.4);
    let green: Vec<Vec2> = land
        .iter()
        .map(|p| 0.86 * (*p - Vec2::new(0., -38.)) + Vec2::new(0., -39.))
        .collect();
    s.polygon(MOSS, &green, 3.2, 4.6);
    for i in 0..s.steps(34, 22, 12) {
        let a = TAU * odd(i);
        let p = Vec2::new(76. * a.cos(), -38. + 40. * a.sin());
        s.boulder(
            tone(GNEISS, 10 * (i as i32 % 3) - 10),
            p,
            3.,
            1.6 + 2.6 * odd(i + 9),
        );
    }
    bergs(s);
    match phase {
        "saqqaq" => {
            for (x, z) in [(-30., -34.), (-8., -44.), (18., -32.)] {
                tent(s, Vec2::new(x, z), 2.4);
            }
            folk(
                s,
                &[(-24., -28.), (-22., -27.), (4., -30.), (24., -28.)],
                4.6,
            );
        }
        "dorset" => {
            for (x, z) in [(-22., -40.), (10., -36.)] {
                tent(s, Vec2::new(x, z), 2.8);
            }
            bear(s, Vec2::new(44., -30.));
            folk(s, &[(-16., -32.), (2., -30.)], 4.6);
        }
        "thule" => {
            for (i, (x, z)) in houses().into_iter().enumerate() {
                turf_house(s, Vec2::new(x, z), i, false);
            }
            for (x, turn) in [(-20., 0.1), (-12., -0.1)] {
                s.placed(Vec2::new(x, -14.), turn, |s| kayak(s));
            }
            for (x, z) in [(4., -22.), (7., -21.), (10., -23.)] {
                dog(s, Vec2::new(x, z));
            }
            folk(
                s,
                &[
                    (-26., -22.),
                    (-24., -21.),
                    (-6., -26.),
                    (18., -24.),
                    (30., -30.),
                ],
                4.6,
            );
        }
        _ => {
            for (i, (x, z)) in houses().into_iter().enumerate() {
                turf_house(s, Vec2::new(x, z), i, true);
            }
            if phase == "boardwalk" {
                let way = [
                    (60., -66.),
                    (34., -56.),
                    (12., -46.),
                    (-8., -27.),
                    (-34., -20.),
                ]
                .map(|(x, z)| Vec2::new(x, z));
                for (i, w) in way.windows(2).enumerate() {
                    s.strip(
                        [176, 156, 124],
                        [w[0], w[1]],
                        [4.4, 5.3 + 0.02 * i as f32],
                        1.8,
                    );
                }
                folk(
                    s,
                    &[(34., -56.), (13., -46.4), (-8., -27.), (-33., -20.4)],
                    5.3,
                );
            }
        }
    }
}

fn houses() -> [(f32, f32); 6] {
    [
        (-44., -38.),
        (-26., -46.),
        (-6., -38.),
        (14., -54.),
        (26., -36.),
        (44., -44.),
    ]
}

/// Icebergs, stuck on the bottom, waiting. They're blue where they've turned over.
fn bergs(s: &mut Site) {
    for (i, (x, z, r, h)) in [
        (-70., 48., 26., 34.),
        (-22., 66., 22., 25.),
        (20., 40., 13., 13.),
        (56., 62., 30., 42.),
        (-40., 24., 8., 7.),
        (80., 26., 11., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        s.placed(Vec2::new(x, z), 0.9 * i as f32, |s| {
            s.taper(BERG, [0., 0., 1.5 * r, r], -8., 0.8 * h, [0.8 * r, 0.6 * r]);
            s.taper(
                tone(BERG, -8),
                [-0.4 * r, 0.1 * r, 0.7 * r, 0.8 * r],
                -8.,
                h,
                [0.16 * r, 0.3 * r],
            );
            s.taper(
                [156, 200, 222],
                [0.62 * r, -0.1 * r, 0.6 * r, 0.7 * r],
                -8.,
                0.5 * h,
                [0.3 * r, 0.2 * r],
            );
        });
    }
}

fn tent(s: &mut Site, p: Vec2, r: f32) {
    s.post(
        [168, 140, 108],
        p,
        &[(r, 4.5), (0.12, 4.6 + 1.3 * r)],
        s.steps(9, 7, 5),
    );
    for k in 0..s.steps(9, 6, 0) {
        let v = Vec2::from_angle(TAU * k as f32 / 9.);
        s.boulder(GNEISS, p + (r + 0.3) * v, 4.7, 0.36);
    }
}

/// A house of turf, with a very long low way in. You leave the cold down there, because it can't climb.
fn turf_house(s: &mut Site, p: Vec2, i: usize, empty: bool) {
    s.placed(p, 0.24 * (i as f32 - 2.5), |s| {
        if empty {
            s.ring(MOSS, Vec2::ZERO, [2.5, 4.2], 4.5, 5.3);
            s.block(PEAT, [0., 0., 3., 3.], 4.5, 4.7);
            for x in [-0.9, 0.9] {
                s.block(MOSS, [x, 6., 0.9, 5.], 4.5, 5.);
            }
            return;
        }
        s.post(
            PEAT,
            Vec2::ZERO,
            &[(4.2, 4.4), (3.9, 5.9), (2.4, 6.8), (0., 7.2)],
            s.steps(11, 8, 6),
        );
        s.beam(PEAT, Vec3::new(0., 4.9, 3.4), Vec3::new(0., 4.8, 9.), 0.9);
        pane(s, DARK, Vec3::new(0., 4.6, 9.3), Vec2::Y, [0.9, 0.9]);
        pane(
            s,
            [226, 206, 150],
            Vec3::new(1.4, 6., 3.5),
            Vec2::Y,
            [0.9, 0.6],
        );
    });
}

fn kayak(s: &mut Site) {
    let ring = [(-2.8, 0.), (0., 0.34), (2.8, 0.), (0., -0.34)].map(|(x, z)| Vec2::new(x, z));
    s.polygon([188, 160, 122], &ring, 4.5, 4.95);
}

fn dog(s: &mut Site, p: Vec2) {
    if !s.near() {
        return;
    }
    let c = [206, 200, 190];
    s.block(c, [p.x, p.y, 0.9, 0.34], 4.9, 5.3);
    s.block(c, [p.x + 0.55, p.y, 0.36, 0.3], 5.2, 5.6);
    for q in [-0.34, 0.34] {
        s.block(c, [p.x + q, p.y, 0.14, 0.3], 4.5, 4.95);
    }
    s.block(c, [p.x - 0.5, p.y, 0.14, 0.14], 5.2, 5.7);
}

/// A bear, who thinks this is his.
fn bear(s: &mut Site, p: Vec2) {
    let c = [236, 230, 212];
    s.beam(c, point(p, 5.9), point(p + Vec2::X * 1.4, 5.9), 0.62);
    s.boulder(c, p + Vec2::new(2.4, 0.), 6., 0.42);
    for (x, z) in [(-0.2, -0.36), (1.5, -0.36), (1.5, 0.36), (-0.2, 0.36)] {
        s.block(c, [p.x + x, p.y + z, 0.34, 0.3], 4.5, 5.6);
    }
}
