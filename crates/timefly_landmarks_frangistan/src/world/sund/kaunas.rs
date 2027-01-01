//! Christ's Resurrection in Kaunas, begun by a small country that wanted to say thank you. It was a radio
//! works for nearly forty years before it was a church. `+x` is the altar's end.
use super::*;

const PLAIN: Colour = [238, 236, 228];
const GREY: Colour = [186, 184, 176];
const NAVE: [f32; 4] = [4., 0., 52., 15.];

pub(super) fn church(s: &mut Site) {
    let works = s.phase == Some("works");
    let wall = if works { GREY } else { PLAIN };
    s.block(FLAGS, [0., 0., 92., 50.], 0., 0.63);
    s.with_finish(Finish::Matte, |s| {
        // Low aisles, a high nave, and a flat roof you can walk on.
        s.block(wall, [2., 0., 57., 22.], 0., 15.);
        s.block(wall, NAVE, 14., 26.);
        s.block(tone(wall, -22), [4., 0., 50., 13.], 25.9, 26.2);
        for (h, w, l) in [(15., 22.6, 57.6), (26., 15.6, 52.6)] {
            s.block(
                wall,
                [if h > 20. { 4. } else { 2. }, 0., l, w],
                h - 0.6,
                h + 0.1,
            );
        }
        strips(s, wall, works);
        // The great tower over the door.
        let p = Vec2::new(-24.4, 0.);
        s.block(wall, [p.x, 0., 13.6, 13.6], 0., 38.);
        s.block(wall, [p.x, 0., 11., 11.], 37.9, 55.);
        s.block(wall, [p.x, 0., 8.6, 8.6], 54.9, 62.6);
        tower_lights(s, p, wall);
        for side in [-1., 1.] {
            // Stairs and a small chapel on both sides of it.
            s.block(wall, [-25., side * 9.4, 10., 5.4], 0., 20.);
            for y in [3., 9., 15.] {
                s.square_pane(
                    PANE,
                    Vec3::new(-30.04, y - 0.6, side * 9.4),
                    Vec2::NEG_X,
                    [1.2, 3.6],
                );
            }
        }
        // The small one over the altar.
        let q = Vec2::new(28., 0.);
        s.block(wall, [q.x, 0., 7.6, 12.], 0., 29.);
        s.block(wall, [q.x, 0., 6., 6.], 28.9, 37.6);
        for v in SIDES {
            s.square_pane(DARK, point(q + 3.04 * v, 30.6), v, [2.6, 5.4]);
        }
        if works {
            radio(s);
        } else {
            for (p, y, h) in [(p, 62.6, 7.4), (q, 37.6, 4.6)] {
                s.block(PLAIN, [p.x, p.y, 0.6, 0.6], y - 0.1, y + h);
                s.block(
                    PLAIN,
                    [p.x, p.y, 0.6, 0.6 * h],
                    y + 0.6 * h,
                    y + 0.6 * h + 0.6,
                );
            }
        }
    });
    // The doors, up a wide flight.
    s.placed(Vec2::new(-31.2, 0.), 0.5 * PI, |s| {
        s.square_pane(DARK, Vec3::new(0., 2., 0.06), Vec2::Y, [6., 6.6]);
        for x in [-2., 0., 2.] {
            s.square_pane(OAK, Vec3::new(x, 2., 0.14), Vec2::Y, [1.7, 5.6]);
        }
        s.stairs([0., 4., 15., 8.], 0., 2.);
    });
    if !works {
        folk(s, &[(-41., 3.), (-42., -2.), (-44., 1.), (-40., -8.)], 0.63);
        for x in bays(48., 6) {
            // Somebody always goes up to look at the town.
            s.figure([92, 104, 128], Vec2::new(4. + x, 5.2), 26.2, 1.7);
        }
        for (i, (x, z)) in [
            (-38., 20.),
            (-20., 21.),
            (6., 21.),
            (26., 20.),
            (-38., -20.),
            (-10., -21.),
            (18., -21.),
        ]
        .into_iter()
        .enumerate()
        {
            tree(s, Vec2::new(x, z), 8. + (i % 3) as f32, i);
        }
    }
}

/// Tall narrow windows from the floor to the roof, between thin fins.
fn strips(s: &mut Site, wall: Colour, works: bool) {
    let n = s.steps(13, 13, 6);
    for t in bays(48., n) {
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            let x = 4. + t;
            s.square_pane(PANE, Vec3::new(x, 15.8, side * 7.54), v, [1.7, 8.6]);
            if works {
                // Three floors were put in, and a window for each.
                for y in [1.6, 6., 10.4] {
                    s.square_pane(PANE, Vec3::new(x, y, side * 11.04), v, [2.4, 2.6]);
                }
            } else {
                s.square_pane(PANE, Vec3::new(x, 2.6, side * 11.04), v, [1.3, 10.4]);
            }
            if s.near() {
                let x = x + 24. / n as f32;
                s.block(wall, [x, side * 11.2, 0.6, 0.8], 0., 15.1);
                s.block(wall, [x, side * 7.7, 0.6, 0.8], 15., 26.1);
            }
        }
    }
}

fn tower_lights(s: &mut Site, p: Vec2, wall: Colour) {
    for v in SIDES {
        for (half, lo, hi, n) in [(6.8, 12., 35., 3), (5.5, 40., 52.6, 3), (4.3, 56., 61., 3)] {
            if half > 6. && v.x > 0. {
                continue;
            }
            for t in bays(1.5 * half, n) {
                let at = point(p + (half + 0.04) * v + t * v.perp(), lo);
                s.square_pane(PANE, at, v, [0.24 * half, hi - lo]);
            }
            for k in [-1., 1.] {
                let q = p + (half - 0.1) * v + k * (half - 0.1) * v.perp();
                s.block(wall, [q.x, q.y, 0.9, 0.9], lo - 2., hi + 2.);
            }
        }
    }
}

/// What a works needs: a chimney, a shed, crates, and a mast to try the sets with.
fn radio(s: &mut Site) {
    s.post(
        BRICK,
        Vec2::new(32., -17.),
        &[(1.6, 0.), (1., 27.), (0., 27.)],
        10,
    );
    s.block(GREY, [14., 18., 34., 9.], 0., 5.4);
    s.block(LEAD, [14., 18., 34.6, 9.6], 5.3, 5.7);
    glaze(s, None, [14., 18., 34., 9.], &[2.], [2.6, 2., 3.6]);
    for i in 0..9 {
        let (x, k) = (-16. + 2.2 * (i % 5) as f32, (i / 5) as f32);
        s.block(
            LOG,
            [x, 18. + 0.3 * k, 1.8, 1.8],
            0.6 + 1.5 * k,
            2.1 + 1.5 * k,
        );
    }
    let y = 62.6;
    s.rod(
        LEAD,
        Vec3::new(-24.4, y, 0.),
        Vec3::new(-24.4, y + 5., 0.),
        0.1,
    );
    for k in [2., 3.4, 4.6] {
        s.rod(
            LEAD,
            Vec3::new(-24.4, y + k, -1.6),
            Vec3::new(-24.4, y + k, 1.6),
            0.06,
        );
    }
    folk(s, &[(-14., 14.6), (-12., 14.2), (-38., 5.)], 0.63);
}
