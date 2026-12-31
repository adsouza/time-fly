//! Red Bay: a factory with no roof on for most of the year, that turned whales into light. `-z` is the harbour.
use super::*;

const ROCK: Colour = [152, 142, 134];
const TILE: Colour = [190, 94, 66];

pub(super) fn station(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    // The end of an island, all rock and moss.
    let shore = |k: f32| -> Vec<Vec2> {
        [
            (-58., -14.),
            (-40., -22.),
            (-16., -19.),
            (6., -24.),
            (30., -20.),
            (55., -23.),
            (62., -2.),
            (54., 24.),
            (22., 33.),
            (-20., 30.),
            (-50., 22.),
        ]
        .map(|(x, z)| k * Vec2::new(x, z))
        .to_vec()
    };
    s.polygon(ROCK, &shore(1.05), -14., 1.);
    s.polygon([134, 140, 100], &shore(0.96), 0.9, 1.9);
    for i in 0..16 {
        let a = TAU * i as f32 / 16. + 0.2;
        s.boulder(
            ROCK,
            Vec2::new(58. * a.cos(), 24. * a.sin()),
            0.6,
            1.6 + 0.5 * (i % 3) as f32,
        );
    }
    match phase {
        "ovens" => {
            for (x, z) in [(-34., -10.), (30., -10.)] {
                ovens(s, Vec2::new(x, z));
            }
            cooper(s);
            barrels(s);
            s.placed(Vec2::new(0., -48.), 0.08, whaler);
            s.placed(Vec2::new(-34., -34.), 0.4, |s| chalupa(s, 6));
            s.placed(Vec2::new(36., -36.), -0.3, |s| chalupa(s, 0));
            folk(
                s,
                &[
                    (-37., -4.),
                    (-31., -4.),
                    (-28., -4.4),
                    (26., -4.),
                    (33., -4.),
                    (0., 8.),
                    (3., 7.),
                    (-12., -6.),
                ],
                1.9,
            );
        }
        "gone" => {
            graves(s);
            for (x, z) in [(-34., -10.), (30., -10.)] {
                ruin(s, Vec2::new(x, z), 1.);
            }
        }
        _ => {
            graves(s);
            for (x, z) in [(-34., -10.), (30., -10.)] {
                ruin(s, Vec2::new(x, z), 0.6);
            }
            // A path of planks, so that nobody treads on a whaler.
            for i in 0..8 {
                let x = -46. + 13. * i as f32;
                s.placed(
                    Vec2::new(x, 4. + 3. * (0.8 * i as f32).sin()),
                    0.2 * (0.8 * i as f32).cos(),
                    |s| {
                        s.block([176, 162, 138], [0., 0., 14., 1.4], 1.8, 2.54);
                    },
                );
            }
            s.placed(Vec2::new(-30., -34.), 0.4, |s| chalupa(s, 0));
            folk(s, &[(-20., 3.), (-19., 4.), (10., 6.)], 2.54);
        }
    }
}

/// Five big copper pots in a stone wall, with a fire under each. The fires burn what's left of the whale.
fn ovens(s: &mut Site, p: Vec2) {
    s.block(ROCK, [p.x, p.y, 18., 3.6], 1.8, 3.4);
    for i in 0..5 {
        let x = p.x - 7. + 3.5 * i as f32;
        s.post(
            [186, 116, 74],
            Vec2::new(x, p.y),
            &[(1.1, 3.3), (1.3, 4.1)],
            s.steps(12, 8, 6),
        );
        s.post(
            [226, 206, 140],
            Vec2::new(x, p.y),
            &[(1.15, 4.), (1.15, 4.12)],
            s.steps(12, 8, 6),
        );
        pane(
            s,
            [236, 124, 52],
            Vec3::new(x, 1.9, p.y - 1.83),
            Vec2::NEG_Y,
            [1.1, 0.9],
        );
    }
    for x in [-9.4, -3.1, 3.1, 9.4] {
        for z in [-4., 5.] {
            s.block(OAK, [p.x + x, p.y + z, 0.4, 0.4], 1.8, 6.4);
        }
    }
    s.ridged(TILE, [p.x, p.y + 0.5, 21., 11.], 6.3, 3.);
    smoke(s, Vec3::new(p.x + 11., 7.4, p.y), 2.);
}

fn cooper(s: &mut Site) {
    s.block([162, 132, 100], [0., 16., 12., 7.], 1.8, 5.);
    s.ridged(TILE, [0., 16., 13.4, 8.6], 4.9, 2.8);
    pane(s, DARK, Vec3::new(0., 1.9, 12.47), Vec2::NEG_Y, [2.4, 2.4]);
}

fn barrel(s: &mut Site, p: Vec2, lo: f32) {
    s.post(
        [170, 122, 78],
        p,
        &[(0.36, lo), (0.46, lo + 0.5), (0.36, lo + 1.)],
        s.steps(9, 7, 5),
    );
}

fn barrels(s: &mut Site) {
    for i in 0..9 {
        for j in 0..3 {
            barrel(
                s,
                Vec2::new(-6. + 1.1 * i as f32, -13. + 1.1 * j as f32),
                1.88,
            );
            if i % 3 != 2 && j == 1 {
                barrel(
                    s,
                    Vec2::new(-5.5 + 1.1 * i as f32, -12.4 + 0.6 * j as f32),
                    2.87,
                );
            }
        }
    }
}

/// A ship that came from Spain for the summer. One of these sank here with a thousand barrels on it.
fn whaler(s: &mut Site) {
    let ring = |k: f32, w: f32| -> Vec<Vec2> {
        [
            (-1., -0.62),
            (-0.4, -1.),
            (0.5, -0.94),
            (0.84, -0.5),
            (1., 0.),
            (0.84, 0.5),
            (0.5, 0.94),
            (-0.4, 1.),
            (-1., 0.62),
        ]
        .map(|(a, b)| Vec2::new(12. * k * a, w * b))
        .to_vec()
    };
    s.polygon([96, 70, 50], &ring(0.92, 3.), -2., 1.2);
    s.polygon([126, 90, 60], &ring(1., 3.8), 1.1, 4.);
    s.polygon([172, 140, 100], &ring(0.94, 3.4), 3.9, 4.06);
    s.taper([126, 90, 60], [-8.6, 0., 7., 6.4], 3.9, 7.4, [7., 4.6]);
    s.taper([126, 90, 60], [8.6, 0., 5., 4.6], 3.9, 6., [5.6, 3.]);
    for (x, h) in [(-7., 14.), (0., 20.), (7.6, 16.)] {
        s.beam(OAK, Vec3::new(x, 3., 0.), Vec3::new(x, h, 0.), 0.32);
        for y in [0.55 * h, 0.84 * h] {
            let w = 0.24 * h;
            s.beam(
                OAK,
                Vec3::new(x + 0.3, y, -w),
                Vec3::new(x + 0.3, y, w),
                0.2,
            );
            s.beam(
                [222, 212, 188],
                Vec3::new(x + 0.3, y - 0.5, -0.9 * w),
                Vec3::new(x + 0.3, y - 0.5, 0.9 * w),
                0.5,
            );
        }
    }
    s.beam(OAK, Vec3::new(10.6, 5.4, 0.), Vec3::new(18., 8.6, 0.), 0.26);
}

/// The little boats they chased them in. A whale's sixteen metres long, and this isn't.
fn chalupa(s: &mut Site, crew: usize) {
    super::super::carib::boat(s, 8., 0.1);
    for i in 0..crew {
        s.figure(
            [110, 84, 66],
            Vec2::new(-2.4 + 1. * i as f32, if i % 2 == 0 { -0.4 } else { 0.4 }),
            0.9,
            1.3,
        );
    }
}

fn graves(s: &mut Site) {
    for i in 0..14 {
        let p = Vec2::new(36. + 3. * (i % 5) as f32, 6. + 4. * (i / 5) as f32);
        s.strewn(ROCK, [p.x, p.y, 1.1, 2.2], 1.86, 6, 0.32);
    }
}

/// A row of burnt stones and a lot of broken tiles.
fn ruin(s: &mut Site, p: Vec2, more: f32) {
    s.broken(tone(ROCK, -34), [p.x, p.y, 18., 3.2], 1.8, 0.9 * more);
    s.strewn(TILE, [p.x, p.y + 4., 18., 7.], 1.86, 40, 0.3);
}
