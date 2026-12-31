//! Morelia's cathedral, all pink. It took 84 years. The front looks north at the street and not at either
//! of the squares, which are both very nice.
use super::*;

const PINK: Colour = [204, 150, 130];
const PALE_PINK: Colour = [222, 178, 158];
const BLUE_TILE: Colour = [152, 172, 200];
const FRONT: f32 = -36.;

pub(super) fn cathedral(s: &mut Site) {
    let done = s.phase != Some("works");
    let c = [PINK, PALE_PINK];
    body(s, c, [FRONT + 8., 40.], [0., 15.], 14.);
    if !done {
        works(s);
        return;
    }
    body(s, c, [FRONT + 2., 38.], [0., 7.], 21.);
    body(s, c, [0., 16.], [0., 25.], 19.);
    dome(s, [PINK, BLUE_TILE], Vec2::new(8., 0.), 7.4, [21.6, 6., 8.]);
    dome(
        s,
        [PINK, BLUE_TILE],
        Vec2::new(26., 18.),
        3.6,
        [14.6, 2.6, 3.6],
    );
    s.block(PINK, [26., 18., 16., 10.], 0., 14.);
    s.block(PINK, [FRONT + 1.6, 0., 3.2, 27.], 0., 22.);
    cornice(s, PALE_PINK, [FRONT + 1.6, 0., 3.2, 27.], 22.);
    Front {
        x: FRONT,
        z: 0.,
        wide: 5.4,
        rows: &[9.4, 17., 23.],
        stone: PALE_PINK,
        columns: 2,
    }
    .build(s);
    for z in [-9.4, 9.4] {
        Front {
            x: FRONT,
            z,
            wide: 2.8,
            rows: &[8.4, 14.],
            stone: PALE_PINK,
            columns: 1,
        }
        .build(s);
    }
    for z in [-18.4, 18.4] {
        let p = Vec2::new(FRONT + 5., z);
        Tower {
            at: p,
            half: 5.6,
            foot: 24.,
            wall: PINK,
            trim: PALE_PINK,
            tiers: &[Tier(5., 11., 2), Tier(4.3, 9.4, 2), Tier(3.4, 7., 1)],
            bells: true,
            cap: (BLUE_TILE, 4.8),
        }
        .build(s);
        if s.near() {
            for y in [6., 13., 19.] {
                pane(
                    s,
                    PALE_PINK,
                    point(p - 5.6 * Vec2::X, y - 0.3),
                    Vec2::NEG_X,
                    [1.7, 2.8],
                );
                pane(
                    s,
                    PANE,
                    point(p - 5.64 * Vec2::X, y),
                    Vec2::NEG_X,
                    [1.1, 2.2],
                );
            }
        }
    }
    // The fence, and the trees that hide it.
    for side in [-1., 1.] {
        let z = 36. * side;
        for i in 0..9 {
            let x = FRONT - 8. + 10.6 * i as f32;
            s.block(PINK, [x, z, 1.1, 1.1], 0., 3.4);
            s.post(
                PALE_PINK,
                Vec2::new(x, z),
                &[(0.4, 3.4), (0.5, 4.), (0., 4.5)],
                6,
            );
            if i > 1 {
                laurel(s, Vec2::new(x - 5., z - 3.4 * side), 6.5);
            }
        }
        s.beam(
            DARK,
            Vec3::new(FRONT - 8., 2.6, z),
            Vec3::new(FRONT + 76.8, 2.6, z),
            0.07,
        );
        s.beam(
            DARK,
            Vec3::new(FRONT - 8., 1., z),
            Vec3::new(FRONT + 76.8, 1., z),
            0.07,
        );
    }
    s.block(PAVING, [FRONT - 4., 0., 9., 70.], 0., 0.64);
    folk(
        s,
        &[
            (-42., 4.),
            (-43., 5.),
            (-41., -10.),
            (-42., 16.),
            (-10., 31.),
        ],
        0.64,
    );
}

/// Forty years in: walls, a crane made of sticks, and a great many pink blocks.
fn works(s: &mut Site) {
    for z in [-18.4, 18.4] {
        s.block(PINK, [FRONT + 5., z, 11.2, 11.2], 0., 9.);
    }
    s.block(PINK, [FRONT + 1.6, 0., 3.2, 27.], 0., 7.);
    for side in [-1., 1.] {
        for i in 0..8 {
            let x = FRONT + 12. + 8. * i as f32;
            s.block(OAK, [x, 17.6 * side, 0.3, 0.3], 0., 17.);
        }
        for y in [5., 10., 15.] {
            s.block(OAK, [FRONT + 40., 17.2 * side, 58., 1.4], y, y + 0.2);
        }
    }
    s.beam(OAK, Vec3::new(-20., 14., 0.), Vec3::new(-20., 27., 0.), 0.4);
    s.beam(OAK, Vec3::new(-15., 24., 0.), Vec3::new(-32., 28., 0.), 0.3);
    s.rod(
        DARK,
        Vec3::new(-31.6, 27.8, 0.),
        Vec3::new(-31.6, 9., 0.),
        0.06,
    );
    s.block(PALE_PINK, [-31.6, 0., 1.4, 1.4], 8., 9.);
    for i in 0..14 {
        let p = [FRONT - 6. + 0.7 * (i % 3) as f32, -30. + 4.6 * i as f32];
        s.block(
            PALE_PINK,
            [p[0], p[1], 1.5, 1.2],
            0.,
            0.9 + 0.8 * (i % 2) as f32,
        );
    }
    folk(
        s,
        &[
            (-40., 4.),
            (-41., 8.),
            (-39., -10.),
            (-42., 16.),
            (-38., 20.),
            (-40., -20.),
        ],
        0.,
    );
}
