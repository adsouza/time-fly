//! The customs house at Portobelo. All the silver of Peru came through this door on mules. `-z` looks north
//! at the bay.
use super::*;

const PINKISH: Colour = [206, 172, 144];
const STONE_GREY: Colour = [152, 142, 128];

pub(super) fn customs(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    s.block(PAVING, [0., -18., 70., 16.], 0., 0.63);
    s.block(PAVING, [-34., 6., 12., 34.], 0., 0.63);
    let c = [0., 0., 54., 21.];
    match phase {
        "ruin" => {
            s.rooms_left(STONE_GREY, c, [6, 2], 1.1, [0., 7.6]);
            for i in 0..5 {
                s.tree(
                    Vec2::new(-18. + 9. * i as f32, 1. - 3. * (i % 2) as f32),
                    0.,
                    6. + (i % 3) as f32,
                );
            }
            s.broken(STONE_GREY, [0., 0., 50., 1.], 0., 5.);
        }
        _ => whole(s, c, phase == "museum"),
    }
    match phase {
        "silver" => fair(s),
        "ruin" => folk(s, &[(-30., -16.), (8., -15.)], 0.63),
        _ => {
            for i in 0..3 {
                gun(s, Vec2::new(-14. + 14. * i as f32, -24.), 0.6, Vec2::NEG_Y);
            }
            folk(
                s,
                &[
                    (-4., -15.),
                    (-5., -16.),
                    (12., -17.),
                    (20., -14.),
                    (-33., 2.),
                ],
                0.63,
            );
        }
    }
    for (x, z, h) in [(36., -14., 11.), (38., 10., 13.), (-40., 18., 12.)] {
        palm(s, Vec2::new(x, z), 0., h);
    }
}

/// Two floors, open arches along the bottom, and a stair at the end.
fn whole(s: &mut Site, [x, z, l, w]: [f32; 4], now: bool) {
    let wall = if now { PINKISH } else { LIME };
    s.block(wall, [x, z, l - 5., w - 5.], 0., 4.6);
    s.block(wall, [x, z, l, w], 4.5, 9.4);
    s.block(STONE_GREY, [x, z, l + 0.6, w + 0.6], 4.4, 4.8);
    s.hipped(
        if now { TILES } else { [168, 88, 60] },
        [x, z, l + 2.4, w + 2.4],
        [9.2, 14.],
    );
    for side in [-1., 1.] {
        let v = Vec2::new(0., side);
        for i in 0..=11 {
            let a = x - 0.5 * l + 0.9 + (l - 1.8) * i as f32 / 11.;
            s.block(STONE_GREY, [a, side * (0.5 * w - 0.6), 1.2, 1.2], 0., 4.5);
            if i < 11 {
                let b = a + (l - 1.8) / 22.;
                s.arch_bay(
                    STONE_GREY,
                    [b, side * (0.5 * w - 0.6), (l - 1.8) / 11. - 1.2, 1.],
                    2.8,
                    1.4,
                    4.5,
                );
                s.light(
                    OAK,
                    Vec3::new(b, 5.5, side * (0.5 * w + 0.02)),
                    v,
                    [1.5, 2.8],
                    false,
                );
                if i % 3 == 1 {
                    s.light(
                        DARK,
                        Vec3::new(b, 0.2, side * (0.5 * w - 2.48)),
                        v,
                        [2., 3.4],
                        false,
                    );
                }
            }
        }
        for i in 0..4 {
            s.light(
                OAK,
                Vec3::new(x + side * (0.5 * l + 0.02), 5.5, z - 7.2 + 4.8 * i as f32),
                Vec2::new(side, 0.),
                [1.5, 2.8],
                false,
            );
            s.arch_bay(
                STONE_GREY,
                [
                    x + side * (0.5 * l - 0.6),
                    z - 7.2 + 4.8 * i as f32,
                    1.,
                    3.6,
                ],
                2.8,
                1.4,
                4.5,
            );
        }
    }
}

/// The weeks of the fair: mules, tents, and silver in heaps in the street like firewood.
fn fair(s: &mut Site) {
    const BAR: Colour = [206, 210, 216];
    for i in 0..5 {
        let p = Vec2::new(-22. + 9. * i as f32, -14.6);
        for k in 0..4 {
            s.block(
                BAR,
                [p.x, p.y, 2.8 - 0.5 * k as f32, 1.8 - 0.36 * k as f32],
                0.6 + 0.36 * k as f32,
                0.94 + 0.36 * k as f32,
            );
        }
    }
    for i in 0..9 {
        mule(
            s,
            Vec2::new(-40. - 0.4 * (i % 2) as f32, 28. - 5.2 * i as f32),
            if i < 1 { 0. } else { 0.6 },
            Vec2::NEG_Y,
            Some(BAR),
        );
    }
    for i in 0..5 {
        let x = -20. + 11. * i as f32;
        let c: Colour = [
            [232, 226, 210],
            [196, 90, 74],
            [214, 172, 96],
            [120, 144, 160],
            [232, 226, 210],
        ][i];
        s.block([150, 126, 98], [x, -23., 4.6, 1.4], 0.6, 1.6);
        s.ridged(c, [x, -23., 6., 4.], 3., 1.4);
        for (a, b) in [(-2.8, -1.8), (2.8, -1.8), (-2.8, 1.8), (2.8, 1.8)] {
            s.block(OAK, [x + a, -23. + b, 0.14, 0.14], 0.6, 3.1);
        }
    }
    folk(
        s,
        &[
            (-24., -17.),
            (-16., -18.),
            (-14., -17.),
            (-6., -19.),
            (-2., -17.),
            (5., -18.),
            (9., -16.6),
            (16., -19.),
            (22., -17.),
            (27., -20.),
            (-36., 10.),
            (-36., -4.),
        ],
        0.63,
    );
}

/// A mule that looks along `way`, with a load on it if it's unlucky.
pub(in crate::world) fn mule(s: &mut Site, p: Vec2, lo: f32, way: Vec2, load: Option<Colour>) {
    if !s.near() {
        return;
    }
    let coat = [108, 84, 66];
    s.placed(p, turn(way), |s| {
        s.block(coat, [0., 0., 1.4, 0.5], lo + 0.75, lo + 1.35);
        s.beam(
            coat,
            Vec3::new(0.6, lo + 1.2, 0.),
            Vec3::new(1., lo + 1.8, 0.),
            0.17,
        );
        s.beam(
            coat,
            Vec3::new(0.95, lo + 1.8, 0.),
            Vec3::new(1.4, lo + 1.6, 0.),
            0.13,
        );
        for side in [-1., 1.] {
            s.rod(
                coat,
                Vec3::new(0.98, lo + 1.85, 0.08 * side),
                Vec3::new(0.94, lo + 2.2, 0.12 * side),
                0.05,
            );
            for x in [-0.55, 0.55] {
                s.rod(
                    coat,
                    Vec3::new(x, lo, 0.17 * side),
                    Vec3::new(x, lo + 0.8, 0.17 * side),
                    0.08,
                );
            }
            if let Some(c) = load {
                s.block(c, [0., 0.42 * side, 0.9, 0.34], lo + 0.8, lo + 1.3);
            }
        }
    });
}
