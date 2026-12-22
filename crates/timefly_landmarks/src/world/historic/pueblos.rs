use super::*;

/// Each column steps back from the plaza separately. Vigas and ladders
/// project from the sunward wall, keeping the upper terraces accessible.
fn adobe_row(s: &mut Site, [x, z]: [f32; 2], bays: &[u8], depth: f32, c: Colour) {
    for (i, &levels) in bays.iter().enumerate() {
        let u = x + (i as f32 - (bays.len() - 1) as f32 * 0.5) * 6.;
        for floor in 0..levels {
            let y = 3. * floor as f32;
            let d = depth - floor as f32 * 2.5;
            let face = z + d;
            s.with_finish(Finish::Plaster, |s| {
                s.taper(c, [u, z + d / 2., 6., d], y, y + 3., [5.85, d - 0.3]);
            });
            if s.near() {
                s.block(SHADE, [u, face - 0.1, 0.8, 0.4], y + 1.1, y + 2.1);
                for dx in [-2., -1., 0., 1., 2.] {
                    s.block(WOOD, [u + dx, face, 0.18, 1.2], y + 2.5, y + 2.7);
                }
            }
            if s.full() && i % 3 == 1 {
                for dx in [1., 1.7] {
                    s.rod(
                        WOOD,
                        Vec3::new(u + dx, y, face + 1.4),
                        Vec3::new(u + dx, y + 4., face - 0.2),
                        0.075,
                    );
                }
                for j in 1..8 {
                    let a = 0.45 * j as f32;
                    s.block(
                        WOOD,
                        [u + 1.35, face + 1.4 - 0.4 * a, 0.8, 0.1],
                        y + a,
                        y + a + 0.09,
                    );
                }
            }
        }
    }
}

/// Hlauuma, North House (Taos Pueblo).
pub(super) fn taos_north(s: &mut Site) {
    let clay = [181, 122, 83];
    if s.phase == Some("early") {
        adobe_row(s, [0., -7.], &[1, 1, 2, 2, 2, 1, 1, 1], 14., clay);
        return;
    }
    adobe_row(
        s,
        [0., -17.],
        &[1, 2, 2, 3, 2, 3, 3, 4, 4, 5, 5, 4, 3, 4, 3, 2, 1, 2, 1, 1],
        25.,
        clay,
    );
    for x in [-38., 24.] {
        adobe_row(s, [x, 9.], &[1, 1, 2, 1, 1], 10., clay);
    }
}

/// Hlaukwima, South House (Taos Pueblo).
pub(super) fn taos_south(s: &mut Site) {
    adobe_row(
        s,
        [0., -13.],
        &[1, 2, 3, 3, 2, 2, 1, 3, 4, 3, 3, 2, 2, 2, 1, 1],
        20.,
        [171, 111, 77],
    );
    adobe_row(s, [16., 8.], &[1, 1, 1, 1, 1, 1], 9., SAND);
}

/// Sky City mesa houses (Acoma Pueblo).
pub(super) fn acoma_rows(s: &mut Site) {
    let stone = [196, 152, 108];
    if s.phase == Some("damage") {
        adobe_row(s, [-28., -4.], &[1, 1, 1, 1], 9., stone);
        return;
    }
    adobe_row(
        s,
        [0., -7.],
        &[1, 2, 2, 2, 1, 2, 2, 1, 2, 2, 1, 2, 2, 1, 1, 1, 1, 1],
        13.,
        stone,
    );
    if s.phase != Some("early") {
        for z in [-38., 22.] {
            adobe_row(
                s,
                [-6., z],
                &[
                    2, 2, 3, 3, 2, 2, 3, 3, 3, 2, 2, 1, 2, 2, 2, 3, 3, 2, 1, 1, 1,
                ],
                15.,
                stone,
            );
        }
    }
}

/// San Estévan del Rey Mission (Acoma Pueblo).
pub(super) fn san_estevan(s: &mut Site) {
    s.with_finish(Finish::Plaster, |s| {
        let h = if s.phase == Some("mission") { 11. } else { 5. };
        let clay = [183, 135, 97];
        s.taper(clay, [8., -7., 47., 19.], 0., h, [45., 17.]);
        court(s, clay, [-26., 0., 27., 50.], 1., 0., 1.6);
        if h > 5. {
            court(s, clay, [9., 13., 42., 19.], 5., 0., 4.);
            for z in [-14., 0.] {
                s.taper(clay, [-14., z, 6., 6.], 0., 15., [4., 4.]);
                s.block(SHADE, [-16.4, z, 0.6, 2.], 11., 13.);
            }
            s.block(WOOD, [-15.5, -7., 0.6, 3.], 0., 5.);
        }
    });
}

/// Spruce Tree House (Mesa Verde).
pub(super) fn spruce_tree_house(s: &mut Site) {
    let early = s.phase == Some("early");
    let ruin = s.phase == Some("ruin");
    // Successive sections of the cliff recede towards the ends of the alcove.
    s.with_finish(Finish::Stone, |s| {
        for i in -5..=5 {
            let x = i as f32 * 8.;
            let setback = x * x * 0.005;
            s.block([149, 94, 64], [x, -18. + setback, 8., 8.], 0., 19.8);
            s.taper(
                [184, 127, 84],
                [x, -9. + setback, 8., 19.],
                14.,
                20.,
                [8., 29.],
            );
            if early && i > 0 {
                continue;
            }
            for j in 0..2 {
                let z = -10. + setback + j as f32 * 6.;
                let h = if early {
                    3.
                } else {
                    (2 + (i + 5) % 3 - j) as f32 * 2.8
                };
                if ruin {
                    court(s, SAND, [x, z, 7.8, 5.8], 0.55, 0., h * 0.7);
                } else {
                    s.block(SAND, [x, z, 7.8, 5.8], 0., h);
                    s.block(SHADE, [x, z + 2.9, 1., 0.2], h - 2., h - 0.7);
                }
            }
        }
        for i in 0..if early { 3 } else { 8 } {
            let x = (i as f32 - 3.5) * 10.;
            let centre = Vec2::new(x, 6. + 0.006 * x * x);
            s.ring(SAND, centre, [3.2, 3.9], 0., 1.3);
            if !ruin {
                s.turn(WOOD, centre.to_array(), &[(3.5, 1.2), (3.5, 1.5)]);
            }
        }
    });
}
