//! Nes on Vega, where people built houses for wild ducks. The eiders came in from the sea in spring, sat in
//! them, and paid with the softest feathers there are. `+x` is east.
use super::*;

const TURF: Colour = [116, 140, 82];
const ROCK: Colour = [150, 146, 140];

pub(super) fn village(s: &mut Site) {
    let old = s.phase == Some("farm");
    let homes: &[([f32; 4], f32, Colour)] = &[
        ([-14., -14., 12., 7.], 0.1, WHITE),
        ([6., -18., 13., 7.], -0.06, FALU),
        ([26., -12., 10., 6.5], 0.2, [222, 186, 110]),
        ([-32., -8., 9., 6.], -0.2, FALU),
    ];
    for &([x, z, l, w], turn, paint) in homes {
        s.placed(Vec2::new(x, z), turn, |s| {
            if old {
                // Turf up to the roof and over the top.
                s.taper(TURF, [0., 0., l + 2., w + 2.4], 0., 2., [l, w]);
                s.ridged(TURF, [0., 0., l + 0.4, w + 0.6], 1.9, 2.6);
                s.square_pane(OAK, Vec3::new(0., 0.4, 0.5 * w + 0.9), Vec2::Y, [1.1, 1.6]);
                s.block(LOG, [0., 0.5 * w + 0.4, 1.8, 0.9], 0., 2.2);
            } else {
                cottage(s, [paint, STONE], [0., 0., l, w], [4., 7.]);
                glaze(s, Some(WHITE), [0., 0., l, w], &[1.5], [0.9, 1.3, 2.6]);
                chimney(s, STONE, Vec2::new(1., 0.), [6.2, 8.2]);
            }
        });
    }
    if !old {
        boathouses(s);
    }
    ducks(s, if old { 7 } else { 14 });
    for i in 0..s.steps(24, 14, 8) {
        let v = Vec2::from_angle(2.4 * i as f32) * (18. + i as f32);
        s.boulder(
            ROCK,
            Vec2::new(1.2 * v.x, 0.8 * v.y),
            0.2,
            0.5 + 0.24 * (i % 4) as f32,
        );
    }
    for i in 0..3 {
        sheep(s, Vec2::new(36. + 3. * i as f32, 4. - 2. * i as f32), i);
    }
    folk(s, &[(-4., 2.), (-3., 1.), (12., 6.), (-20., 6.)], 0.62);
}

/// Red boathouses on posts, and a rack for the fish.
fn boathouses(s: &mut Site) {
    for (i, x) in [-24., -8., 10.].into_iter().enumerate() {
        let c = [x, 40., 9., 12.];
        for dx in [-3.8, 3.8] {
            for z in [35., 40., 45.] {
                s.block(OAK, [x + dx, z, 0.4, 0.4], 0., 1.5);
            }
        }
        let paint = if i == 1 { WHITE } else { FALU };
        s.block(paint, c, 1.4, 5.6);
        s.gabled(paint, c, [5.55, 9.]);
        s.ridged(STONE, [x, 40., 10., 12.8], 5.6, 3.7);
        s.square_pane(WHITE, Vec3::new(x, 1.4, 46.04), Vec2::Y, [3.4, 3.4]);
        s.square_pane(OAK, Vec3::new(x, 1.4, 46.08), Vec2::Y, [2.8, 3.1]);
    }
    s.block(LOG, [-7., 48., 50., 3.4], 1.1, 1.4);
    for i in 0..9 {
        s.block(OAK, [-31. + 6. * i as f32, 49.2, 0.35, 0.35], 0., 1.2);
    }
}

/// Houses for ducks: a box of stones and driftwood with a hole, dry seaweed inside, and a duck.
fn ducks(s: &mut Site, n: usize) {
    for i in 0..n {
        let p = Vec2::new(
            -34. + 9.6 * (i % 7) as f32 + 1.4 * (i / 7) as f32,
            5. + 7. * (i / 7) as f32 + 0.9 * ((i * 3) % 4) as f32,
        );
        s.placed(p, 0.4 * ((i * 5 % 7) as f32 - 3.), |s| {
            for z in [-0.75, 0.75] {
                s.block(ROCK, [0., z, 1.9, 0.4], 0., 1.3);
            }
            s.block(ROCK, [-0.8, 0., 0.4, 1.5], 0., 1.3);
            s.block(
                if i % 3 == 0 { LOG } else { TURF },
                [0., 0., 2.3, 2.1],
                1.25,
                1.6,
            );
            s.block([170, 144, 90], [0.1, 0., 1.4, 1.1], 0.5, 0.75);
            if s.near() {
                let [body, head] = if i % 3 == 1 {
                    [WHITE, DARK]
                } else {
                    [[128, 98, 70], [128, 98, 70]]
                };
                let x = if i % 4 == 0 { 1.9 } else { 0.5 };
                s.block(body, [x, 0., 0.56, 0.32], 0.68, 0.98);
                s.block(head, [x + 0.28, 0., 0.2, 0.18], 0.96, 1.16);
            }
        });
    }
}
