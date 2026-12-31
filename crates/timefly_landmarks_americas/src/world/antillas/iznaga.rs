//! The tower of Manaca Iznaga: seven storeys to look down on the sugar cane, and on the slaves who cut it.
//! The bell told them when to start and stop. `+x` runs from the house to the tower.
use super::*;

const PALE_BRICK: Colour = [214, 200, 172];
const TRIM: Colour = [232, 222, 200];

pub(super) fn tower(s: &mut Site) {
    let work = s.phase == Some("work");
    let p = Vec2::new(26., 0.);
    let mut y = 0.;
    // Three square storeys and four with eight sides, each thinner than the one below.
    for (i, (h, r)) in [
        (8.4, 4.4),
        (7.4, 3.8),
        (6.6, 3.3),
        (6., 2.9),
        (5.2, 2.4),
        (4.6, 2.),
        (3.8, 1.6),
    ]
    .into_iter()
    .enumerate()
    {
        let sides = if i < 3 { 4 } else { 8 };
        let ring: Vec<Vec2> = (0..sides)
            .map(|k| {
                p + r
                    * (PI / sides as f32).cos().recip()
                    * Vec2::from_angle((k as f32 + 0.5) * TAU / sides as f32)
            })
            .collect();
        s.polygon(PALE_BRICK, &ring, y, y + h);
        let brim: Vec<Vec2> = ring.iter().map(|q| p + 1.12 * (*q - p)).collect();
        s.polygon(TRIM, &brim, y + h - 0.5, y + h);
        for k in 0..sides {
            let v = Vec2::from_angle(k as f32 * TAU / sides as f32);
            let wide = if i < 3 { 0.9 * r } else { 0.5 * r };
            s.light(
                TRIM,
                point(p + (r + 0.02) * v, y + 0.1 * h),
                v,
                [1.35 * wide, 0.76 * h],
                false,
            );
            s.light(
                DARK,
                point(p + (r + 0.07) * v, y + 0.1 * h),
                v,
                [wide, 0.68 * h],
                false,
            );
        }
        y += h;
    }
    s.post(
        PALE_BRICK,
        p,
        &[(1.3, y), (1.3, y + 0.6), (0.9, y + 1.8), (0., y + 2.6)],
        8,
    );
    house(s);
    if work {
        for i in 0..6 {
            hut(s, [-34. + 9. * i as f32, -36., 6., 4.4], 0., 2.3);
        }
        mill(s);
        for i in 0..14 {
            for j in 0..s.steps(3, 2, 1) {
                let q = [-40. + 6.4 * i as f32, 34. + 4.6 * j as f32];
                s.block(
                    [142, 164, 84],
                    [q[0], q[1], 5.6, 2.6],
                    0.,
                    2.6 + 0.3 * ((i + j) % 3) as f32,
                );
            }
        }
        folk(
            s,
            &[
                (-20., 30.),
                (-11., 30.6),
                (3., 30.),
                (16., 31.),
                (-26., -30.),
                (-8., -30.4),
                (28., 24.),
            ],
            0.,
        );
        s.figure([232, 226, 210], p + Vec2::new(0.4, 1.4), 38.6, 1.7);
    } else {
        s.block(PAVING, [4., 14., 40., 3.], 0., 0.63);
        for i in 0..5 {
            // Tablecloths on a line, for sale.
            let x = -8. + 6. * i as f32;
            s.rod(OAK, Vec3::new(x, 0., 18.), Vec3::new(x, 2.4, 18.), 0.06);
            if i < 4 {
                s.block(LIME, [x + 3., 18., 5., 0.06], 0.9, 2.3);
            }
        }
        // What's left of the big sugar pots.
        for i in 0..3 {
            s.post(
                [92, 84, 78],
                Vec2::new(-24. + 4. * i as f32, 20.),
                &[(0.6, 0.1), (1.3, 0.8), (1.4, 1.1), (1.2, 1.1), (0., 0.6)],
                10,
            );
        }
        folk(s, &[(-4., 15.), (3., 15.6), (12., 14.4), (20., 8.)], 0.63);
    }
    for (x, z, h) in [
        (-30., 18., 13.),
        (-34., -12., 15.),
        (40., -16., 14.),
        (44., 10., 12.),
        (10., -20., 16.),
    ] {
        palm(s, Vec2::new(x, z), 0., h);
    }
}

/// The owners' house, yellow, with a porch of arches along the front and the back.
fn house(s: &mut Site) {
    let wall = [226, 192, 122];
    s.block(PAVING, [-10., 0., 36., 19.], 0., 0.7);
    s.block(wall, [-10., 0., 34., 11.], 0.6, 5.6);
    s.hipped(TILES, [-10., 0., 37., 20.], [5.2, 9.2]);
    for side in [-1., 1.] {
        for i in 0..8 {
            let x = -26.4 + 4.7 * i as f32;
            s.block(LIME, [x, 8.8 * side, 0.7, 0.7], 0.6, 5.3);
            if i < 7 {
                s.arch_bay(LIME, [x + 2.35, 8.8 * side, 4., 0.6], 3.2, 1.4, 5.3);
                s.light(
                    OAK,
                    Vec3::new(x + 2.35, 0.7, 5.52 * side),
                    Vec2::new(0., side),
                    [1.7, 3.6],
                    false,
                );
            }
        }
    }
}

/// The boiling house with its chimney.
fn mill(s: &mut Site) {
    s.block(OLD_WALL, [40., -34., 22., 11.], 0., 4.6);
    s.ridged(TILES, [40., -34., 23.4, 12.8], 4.5, 3.6);
    s.post(
        PALE_BRICK,
        Vec2::new(54., -34.),
        &[(1.4, 0.), (0.9, 13.), (1.1, 13.2), (1.1, 13.8)],
        8,
    );
    for i in 0..4 {
        s.light(
            DARK,
            Vec3::new(32.4 + 5. * i as f32, 0.2, -28.5),
            Vec2::Y,
            [3., 3.6],
            false,
        );
    }
}
