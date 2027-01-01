//! Drottningholm, the palace of the king and queen on an island in Lake Mälaren. `+z` is the garden's side
//! and `-z` the lake's; `+x` runs along the front, a little east of south.
use super::*;

const WALL: Colour = [236, 214, 164];
const TRIM: Colour = [214, 208, 194];
const ROOF: Colour = [84, 96, 92];

pub(super) fn palace(s: &mut Site) {
    if s.phase == Some("stone") {
        stone(s);
        return;
    }
    s.block(FLAGS, [0., -28., 150., 14.], 0., 0.63);
    s.block([206, 190, 158], [0., 30., 150., 18.], 0., 0.63);
    middle(s);
    for side in [-1., 1.] {
        s.placed(Vec2::ZERO, 0., |s| wing(s, side));
    }
    garden(s);
    if s.phase == Some("now") {
        s.post(WHITE, Vec2::ZERO, &[(0.12, 25.), (0.08, 33.)], 6);
        s.block([44, 96, 160], [1.7, 0., 3.2, 0.06], 30.4, 32.6);
        s.block([246, 206, 70], [1.7, 0., 3.2, 0.1], 31.3, 31.7);
        s.block([246, 206, 70], [1.3, 0., 0.4, 0.1], 30.4, 32.6);
        folk(
            s,
            &[
                (4., -30.),
                (6., -31.),
                (-14., 34.),
                (-15., 33.),
                (30., 36.),
                (-40., -29.),
            ],
            0.63,
        );
    } else {
        folk(s, &[(4., -30.), (-6., 33.), (-7.4, 34.), (22., 35.)], 0.63);
    }
}

/// The house that was here first, with round towers. It burned down in 1661.
fn stone(s: &mut Site) {
    let c = [0., 0., 46., 15.];
    s.block(PLASTER, c, 0., 13.);
    s.hipped(TILES, [0., 0., 47.4, 16.4], [13., 20.]);
    glaze(s, Some(STONE), c, &[1.6, 5.6, 9.4], [1.2, 2.1, 4.6]);
    for x in [-23., 23.] {
        for z in [-7., 7.] {
            s.post(
                PLASTER,
                Vec2::new(x, z),
                &[(3.4, 0.), (3.4, 16.)],
                s.steps(14, 10, 6),
            );
            s.post(
                COPPER,
                Vec2::new(x, z),
                &[(3.9, 15.9), (2.2, 19.), (0.4, 24.), (0., 25.4)],
                s.steps(14, 10, 6),
            );
        }
    }
    s.square_pane(OAK, Vec3::new(0., 0.6, -7.55), Vec2::NEG_Y, [2.2, 3.2]);
    for x in [-12., 0., 12.] {
        chimney(s, TILES, Vec2::new(x, 0.), [18., 22.5]);
    }
    for (i, x) in [-44., -34., 36., 46.].into_iter().enumerate() {
        tree(s, Vec2::new(x, 22. - 3. * (i % 2) as f32), 13., i);
    }
    folk(s, &[(2., -12.), (-3., -13.), (8., 14.)], 0.62);
}

/// The tall middle, three floors high with a black roof, and a porch of columns on the garden's side.
fn middle(s: &mut Site) {
    let c = [0., -1., 58., 32.];
    s.block(TRIM, [0., -1., 58.8, 32.8], 0., 2.);
    s.block(WALL, c, 1.9, 16.6);
    s.block(TRIM, [0., -1., 59.4, 33.4], 16.2, 17.);
    s.block(TRIM, [0., -1., 58.6, 32.6], 6.5, 6.9);
    s.hipped(ROOF, [0., -1., 59.6, 33.6], [17., 25.]);
    glaze(s, Some(TRIM), c, &[2.6, 7.6, 12.4], [1.5, 3., 4.1]);
    for (z, out) in [(-17., Vec2::NEG_Y), (15., Vec2::Y)] {
        s.placed(Vec2::new(0., z), facing(out), |s| {
            s.block(WALL, [0., 0.4, 16., 1.6], 1., 16.8);
            s.gabled(TRIM, [0., 0., 17., 3.], [16.9, 20.6]);
            for i in 0..3 {
                let x = 4.8 * (i as f32 - 1.);
                for y in [7.6, 12.4] {
                    s.square_pane(TRIM, Vec3::new(x, y - 0.2, 1.24), Vec2::Y, [2.2, 3.6]);
                    s.square_pane(PANE, Vec3::new(x, y, 1.28), Vec2::Y, [1.6, 3.1]);
                }
                s.light(DARK, Vec3::new(x, 0.9, 1.24), Vec2::Y, [2., 4.6], false);
            }
            for x in [-7.4, -2.4, 2.4, 7.4] {
                s.block(TRIM, [x, 1.4, 0.8, 0.5], 6.9, 16.3);
            }
            s.stairs([0., 3.6, 12., 4.], 0., 1.4);
        });
    }
    for x in [-20., -8., 8., 20.] {
        for z in [-6., 4.] {
            chimney(s, TRIM, Vec2::new(x, z), [20., 26.4]);
        }
    }
}

/// The two corner houses of one end, the low wing round its yard, and the round room at the very end.
fn wing(s: &mut Site, side: f32) {
    let x = |v: f32| side * v;
    for (z, w) in [(-18.5, 19.), (18.5, 17.)] {
        let c = [x(34.5), z, 11., w];
        s.block(TRIM, [x(34.5), z, 11.6, w + 0.6], 0., 2.);
        s.block(WALL, c, 1.9, 16.);
        s.block(TRIM, [x(34.5), z, 12., w + 1.], 15.6, 16.4);
        s.hipped(ROOF, [x(34.5), z, 12.2, w + 1.2], [16.4, 22.4]);
        glaze(s, Some(TRIM), c, &[2.6, 7.6, 12.2], [1.4, 2.8, 3.5]);
    }
    for c in [
        [x(50.), -17.5, 32., 11.],
        [x(50.), 15.5, 32., 11.],
        [x(62.), -1., 8., 24.],
    ] {
        s.block(WALL, c, 0., 8.4);
        s.block(TRIM, [c[0], c[1], c[2] + 0.6, c[3] + 0.6], 8., 8.6);
        s.hipped(ROOF, [c[0], c[1], c[2] + 0.8, c[3] + 0.8], [8.6, 12.4]);
        glaze(s, Some(TRIM), c, &[1.4, 5.], [1.3, 2.4, 3.6]);
    }
    s.block(COBBLES, [x(49.), -1., 18., 22.], 0., 0.63);
    // The chapel at one end and the hall at the other look the same, so nobody's jealous.
    let p = Vec2::new(x(72.5), 1.);
    let n = s.steps(20, 12, 8);
    s.post(WALL, p, &[(8.4, 0.), (8.4, 11.)], n);
    s.post(TRIM, p, &[(8.9, 10.7), (8.9, 11.4)], n);
    s.post(
        COPPER,
        p,
        &[(8.8, 11.3), (8., 14.6), (5.4, 17.6), (2., 19.)],
        n,
    );
    s.post(WALL, p, &[(1.9, 18.6), (1.9, 21.4)], 8);
    s.post(
        COPPER,
        p,
        &[(2.3, 21.3), (1.4, 23.), (0.2, 24.2), (0., 26.)],
        8,
    );
    if s.near() {
        for i in 0..5 {
            let v = Vec2::from_angle(0.52 * (i as f32 - 2.)) * Vec2::new(side, 1.);
            s.light(PANE, point(p + 8.35 * v, 3.), v, [1.8, 6.], false);
        }
    }
}

/// The garden, all straight lines, with a round basin.
fn garden(s: &mut Site) {
    s.ring(TRIM, Vec2::new(0., 52.), [6., 6.8], 0., 1.1);
    s.post(
        [96, 142, 168],
        Vec2::new(0., 52.),
        &[(6.1, 0.), (6.1, 0.8), (0., 0.82)],
        s.steps(20, 12, 8),
    );
    s.figure(COPPER, Vec2::new(0., 52.), 0.8, 3.4);
    for side in [-1., 1.] {
        for (z, w) in [(47., 12.), (62., 12.)] {
            s.block([92, 128, 70], [side * 24., z, 26., 0.9], 0., 1.3);
            s.block([92, 128, 70], [side * 24., z + 0.8 * w, 26., 0.9], 0., 1.3);
            for e in [-1., 1.] {
                s.block(
                    [92, 128, 70],
                    [side * 24. + 12.6 * e, z + 0.4 * w, 0.9, 0.8 * w],
                    0.,
                    1.3,
                );
                s.post(
                    [74, 112, 66],
                    Vec2::new(side * 24. + 6. * e, z + 0.4 * w),
                    &[(1.1, 0.6), (0., 3.2)],
                    6,
                );
            }
        }
        for i in 0..5 {
            tree(
                s,
                Vec2::new(side * (44. + 5. * (i % 2) as f32), 44. + 7. * i as f32),
                11.,
                i,
            );
        }
    }
}
