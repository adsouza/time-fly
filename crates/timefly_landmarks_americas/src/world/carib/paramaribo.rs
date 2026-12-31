//! The cathedral of Paramaribo, which is all wood, even the inside, and nobody painted the inside. `-x` is
//! the front.
use super::*;

const BUTTER: Colour = [236, 208, 132];
const SLATE_BLUE: Colour = [118, 130, 142];
const TRIM: Colour = [244, 240, 226];

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(PAVING, [-38., 0., 12., 34.], 0., 0.63);
    if phase == "theatre" {
        // A theatre called the Phoenix Risen Again, with an altar where the stage was.
        s.block([222, 214, 196], [-4., 0., 34., 15.], 0., 7.4);
        s.ridged(SHINGLE, [-4., 0., 35.6, 17.], 7.3, 6.);
        louvres(
            s,
            [84, 112, 90],
            [Vec2::new(-20., 7.53), Vec2::new(12., 7.53)],
            Vec2::Y,
            1.4,
            7,
            [1.6, 3.4],
        );
        louvres(
            s,
            [84, 112, 90],
            [Vec2::new(12., -7.53), Vec2::new(-20., -7.53)],
            Vec2::NEG_Y,
            1.4,
            7,
            [1.6, 3.4],
        );
        s.block(BRICK, [-22., 0., 2.4, 15.4], 0., 1.2);
        s.light(
            OAK,
            Vec3::new(-21.06, 1.2, 0.),
            Vec2::NEG_X,
            [2.6, 4.],
            false,
        );
        for z in [-5., 5.] {
            s.light(
                PANE,
                Vec3::new(-21.06, 2., z),
                Vec2::NEG_X,
                [1.4, 3.],
                false,
            );
        }
        cross(s, Vec2::new(-20., 0.), 13.2, 2.4);
        folk(s, &[(-34., 3.), (-36., -4.), (-35., -5.), (-38., 9.)], 0.63);
        return;
    }
    let [wall, trim] = if phase == "white" {
        [[214, 208, 192], TRIM]
    } else {
        [BUTTER, SLATE_BLUE]
    };
    s.block(BRICK, [-4., 0., 61., 17.4], 0., 1.);
    s.block(wall, [-6., 0., 54., 16.5], 0.9, 8.4);
    // The aisles, and the high middle with a row of windows.
    s.block(wall, [-6., 0., 54., 8.6], 8., 14.);
    s.ridged(SHINGLE, [-6., 0., 55., 10.4], 13.9, 5.4);
    for side in [-1., 1.] {
        let part = s.m.part(SHINGLE);
        let [a, b] = [-33.4, 21.4];
        face(
            part,
            &[
                Vec3::new(a, 8.2, 8.9 * side),
                Vec3::new(b, 8.2, 8.9 * side),
                Vec3::new(b, 11., 4.2 * side),
                Vec3::new(a, 11., 4.2 * side),
            ],
            Vec3::new(0., 1., 0.4 * side),
        );
        let v = Vec2::new(0., side);
        for i in 0..11 {
            let x = -29. + 4.7 * i as f32;
            if (x + 0.4).abs() > 6. {
                s.light(trim, Vec3::new(x, 2.2, 8.28 * side), v, [2.2, 4.8], true);
                s.light(PANE, Vec3::new(x, 2.4, 8.34 * side), v, [1.6, 4.3], true);
            }
            s.light(trim, Vec3::new(x, 11.4, 4.33 * side), v, [1.5, 2.2], false);
        }
        s.block(wall, [-0.4, 9.6 * side, 11.6, 5.], 0.9, 9.6);
        s.ridged(SHINGLE, [-0.4, 8.6 * side, 12.4, 8.], 9.5, 4.);
        s.light(
            trim,
            Vec3::new(-0.4, 2.2, 12.14 * side),
            v,
            [3.6, 6.2],
            true,
        );
        s.light(PANE, Vec3::new(-0.4, 2.5, 12.2 * side), v, [2.8, 5.6], true);
    }
    let apse: Vec<Vec2> = [
        (20., -7.),
        (26., -4.),
        (34., -3.),
        (34., 4.),
        (26., 5.),
        (20., 7.),
    ]
    .map(Vec2::from)
    .to_vec();
    s.polygon(wall, &apse, 0., 8.);
    s.hipped(SHINGLE, [27., 0.3, 15., 11.], [7.9, 11.6]);
    front(s, wall, trim, phase != "white");
    if phase == "now" {
        for z in [-24., 24.] {
            palm(s, Vec2::new(-36., z), 0.4, 13.);
        }
    }
    folk(
        s,
        &[
            (-37., 1.),
            (-38., 2.),
            (-40., -6.),
            (-37., 12.),
            (-10., 18.),
            (4., -20.),
        ],
        0.63,
    );
}

/// Two towers with a gable between, and planks everywhere.
fn front(s: &mut Site, wall: Colour, trim: Colour, done: bool) {
    let x = -33.4;
    s.block(wall, [x, 0., 3.6, 9.], 0.9, 15.);
    s.taper(wall, [x, 0., 3.6, 9.], 15., 21., [3.4, 0.6]);
    let out = Vec2::NEG_X;
    let f = x - 1.85;
    s.light(trim, Vec3::new(f, 1., 0.), out, [4.4, 5.6], true);
    s.light(OAK, Vec3::new(f - 0.06, 1., 0.), out, [3.4, 4.9], true);
    s.medal(trim, Vec3::new(f - 0.02, 11.2, 0.), out, 2.);
    s.medal(PANE, Vec3::new(f - 0.07, 11.2, 0.), out, 1.6);
    for side in [-1., 1.] {
        let p = Vec2::new(x, 7.4 * side);
        let tall = if done { 25. } else { 17. };
        s.block(wall, [p.x, p.y, 6., 6.], 0., tall);
        for y in [8.4, 14.2, 19.6] {
            if y < tall {
                s.block(trim, [p.x, p.y, 6.5, 6.5], y, y + 0.5);
            }
        }
        for v in SIDES {
            for (y, h) in [(2.6, 4.4), (9.6, 3.8), (15.2, 3.6)] {
                if y + h < tall {
                    s.light(trim, point(p + 3.03 * v, y), v, [1.9, h], true);
                    s.light(PANE, point(p + 3.08 * v, y + 0.2), v, [1.4, h - 0.5], true);
                }
            }
            if done {
                s.light(DARK, point(p + 3.04 * v, 20.6), v, [3., 3.6], true);
            }
        }
        if !done {
            s.hipped(SHINGLE, [p.x, p.y, 6.8, 6.8], [16.9, 19.]);
            continue;
        }
        cornice(s, trim, [p.x, p.y, 6., 6.], tall);
        // A pointed gable on each face and then the spike.
        for v in SIDES {
            let [a, b, c] = [
                point(p + 3.1 * v - 3. * v.perp(), 25.6),
                point(p + 3.1 * v + 3. * v.perp(), 25.6),
                point(p + 3.1 * v, 29.4),
            ];
            face(s.m.part(wall), &[a, b, c], point(v, 0.));
            face(s.m.part(SHINGLE), &[a, c, point(p, 29.4)], Vec3::Y);
            face(s.m.part(SHINGLE), &[b, c, point(p, 29.4)], Vec3::Y);
        }
        s.post(SHINGLE, p, &[(3.1, 26.6), (1.2, 34.), (0., 41.6)], 8);
        cross(s, p, 41., 3.);
    }
}
