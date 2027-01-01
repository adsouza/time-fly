//! Roskilde Cathedral, one of the first big churches in brick, where Denmark keeps its kings and queens: forty
//! of them, with a chapel for whoever didn't fit. `+x` is the altar's end, a little south of east.
use super::*;

const RED: Colour = [168, 86, 66];
const TRIM: Colour = [204, 138, 108];
const CHURCH: Church = Church {
    look: Look {
        stone: RED,
        inside: [236, 230, 218],
        roof: TILES,
        pane: PANE,
        glass: [[196, 212, 218], [214, 204, 172]],
        pointed: true,
        pictures: false,
    },
    west: -35.,
    bay: 7.6,
    bays: 7,
    cross: 0.,
    arm: 0.,
    wing: 0.,
    choir: 1,
    nave: 5.4,
    side: 13.4,
    chevet: 13.4,
    arcade: 8.4,
    aisle: 11.6,
    sill: 15.2,
    wall: 23.,
    vault: 22.,
    ridge: 33.,
    facets: 7,
    chapel: 0.,
    flying: 0,
    gallery: true,
    outer: None,
};

pub(super) fn cathedral(s: &mut Site) {
    let phase = s.phase;
    s.block(COBBLES, [-54., 0., 16., 40.], 0., 0.63);
    CHURCH.build(s);
    towers(s, phase != Some("first"));
    if phase == Some("first") {
        folk(s, &[(-52., 2.), (-50., -4.), (-53., 8.)], 0.63);
        return;
    }
    magi(s);
    christian(s);
    if phase == Some("now") {
        frederik(s);
        octagon(s);
        for (i, (x, z)) in [
            (50., -30.),
            (56., 24.),
            (30., 34.),
            (24., -36.),
            (-58., 30.),
            (-60., -26.),
        ]
        .into_iter()
        .enumerate()
        {
            tree(s, Vec2::new(x, z), 12. + (i % 3) as f32, i);
        }
    }
    folk(
        s,
        &[(-54., 2.), (-52., -4.), (-55., 8.), (-50., 6.), (-56., -9.)],
        0.63,
    );
}

fn towers(s: &mut Site, done: bool) {
    let top = if done { 41. } else { 20. };
    s.block(RED, [-40., 0., 9.6, 8.], 0., if done { 26. } else { 20. });
    s.placed(Vec2::new(-40., 0.), 0., |s| {
        if done {
            s.ridged(TILES, [0., 0., 10., 8.6], 26., 7.);
            s.roof_end(RED, -4.8, 4.2, [26., 32.6], 0.5);
        }
    });
    for side in [-1., 1.] {
        let p = Vec2::new(-40.4, side * 8.8);
        s.block(RED, [p.x, p.y, 9.8, 9.8], 0., top);
        for v in SIDES {
            if v.y == -side || v.x > 0. && !done {
                continue;
            }
            for y in [2., 9., 15.] {
                if v.x > 0. && y < 24. {
                    continue;
                }
                s.light(TRIM, point(p + 4.93 * v, y), v, [2., 4.4], true);
                s.light(DARK, point(p + 4.98 * v, y + 0.2), v, [1.2, 3.8], true);
            }
        }
        if !done {
            // Not finished: a crane, and planks on poles.
            s.block(LOG, [p.x, p.y, 11.4, 11.4], 17., 17.3);
            s.block(LOG, [p.x, p.y, 0.6, 0.6], 20., 27.);
            let head = Vec3::new(p.x, 26.4, p.y);
            s.beam(LOG, head, head + Vec3::new(-7., 3., 0.), 0.4);
            s.rod(
                DARK,
                head + Vec3::new(-7., 3., 0.),
                head + Vec3::new(-7., -9., 0.),
                0.06,
            );
            s.block(STONE, [p.x - 7., p.y, 1.2, 1.2], 16.4, 17.4);
            continue;
        }
        for v in SIDES {
            for (y, n, h) in [(24., 2, 5.), (32., 3, 5.4)] {
                for t in bays(8., n) {
                    let at = point(p + 4.93 * v + t * v.perp(), y);
                    s.light(DARK, at, v, [1.3, h], true);
                }
            }
        }
        for y in [22.6, 31., 40.6] {
            s.block(TRIM, [p.x, p.y, 10.2, 10.2], y - 0.3, y);
        }
        // The spires, thin as needles, in copper.
        s.taper(COPPER, [p.x, p.y, 10.6, 10.6], 40.9, 45., [6.4, 6.4]);
        s.steep(COPPER, p, [3.4, 44.8, 73.4], 8);
        s.post(GOLD, p, &[(0.05, 73.), (0.5, 73.6), (0., 74.2)], 8);
        s.rod(GOLD, point(p, 74.), point(p, 75.7), 0.08);
    }
    let l = CHURCH.look;
    let at = Vec3::new(-44.85, 0.6, 0.);
    s.light(TRIM, at, Vec2::NEG_X, [4.8, 7.6], true);
    s.light(l.stone, at - Vec3::X * 0.06, Vec2::NEG_X, [3.8, 6.8], true);
    s.light(OAK, at - Vec3::X * 0.12, Vec2::NEG_X, [2.8, 5.8], true);
    s.light(
        PANE,
        Vec3::new(-44.85, 10., 0.),
        Vec2::NEG_X,
        [4.4, 9.],
        true,
    );
}

/// The chapel of the Magi, two floors with stepped gables, from the 1460s.
fn magi(s: &mut Site) {
    let c = [-19., 19.6, 15., 13.];
    s.block(RED, c, 0., 13.);
    s.placed(Vec2::new(c[0], c[1]), 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 13., 15.4], 13., 8.);
    });
    steps_up(
        s,
        [RED, TRIM],
        [Vec2::new(c[0], 26.2), Vec2::Y],
        7.5,
        [13., 22.],
        6,
    );
    for x in [-3.8, 3.8] {
        for (y, h) in [(2., 4.), (7.4, 4.4)] {
            s.light(PANE, Vec3::new(c[0] + x, y, 26.2), Vec2::Y, [2.2, h], true);
        }
    }
    for x in [-3., -1., 1., 3.] {
        s.light(
            TRIM,
            Vec3::new(c[0] + x, 13.6, 26.24),
            Vec2::Y,
            [1.1, 5. - 0.8 * x.abs()],
            true,
        );
    }
}

/// Christian IV's: a high square room of red brick with a gable that curls.
fn christian(s: &mut Site) {
    let c = [-6., -20.4, 16., 14.];
    s.block(RED, c, 0., 16.);
    s.placed(Vec2::new(c[0], c[1]), 0.5 * PI, |s| {
        s.ridged(COPPER, [0., 0., 14., 16.4], 16., 8.);
    });
    let line = [
        (-8., 0.),
        (8., 0.),
        (8., 1.6),
        (6., 2.2),
        (5.6, 4.6),
        (3.6, 5.2),
        (3., 8.),
        (0., 10.),
        (-3., 8.),
        (-3.6, 5.2),
        (-5.6, 4.6),
        (-6., 2.2),
        (-8., 1.6),
    ]
    .map(Vec2::from);
    let face = Vec3::new(c[0], 16., c[1] - 7.);
    standing(s, RED, face, Vec2::NEG_Y, &line, 0.5);
    for x in [-4.6, 0., 4.6] {
        let at = Vec3::new(c[0] + x, 3., c[1] - 7.04);
        s.light(SAND, at - Vec3::Y * 0.3, Vec2::NEG_Y, [3., 10.6], true);
        s.light(PANE, at - Vec3::Z * 0.06, Vec2::NEG_Y, [2.3, 9.8], true);
    }
    for y in [2.2, 15.8] {
        s.block(SAND, [c[0], c[1], 16.5, 14.5], y - 0.4, y);
    }
}

/// Frederik V's: pale, with a dome, by somebody who had been to Rome.
fn frederik(s: &mut Site) {
    let p = Vec2::new(4., 24.6);
    let pale = [222, 206, 172];
    s.block(pale, [p.x, 17., 11., 8.], 0., 11.);
    s.block(pale, [p.x, p.y, 17., 12.], 0., 11.);
    s.block(WHITE, [p.x, p.y, 17.6, 12.6], 10.4, 11.);
    s.taper(LEAD, [p.x, p.y, 17.4, 12.4], 11., 13., [12., 10.]);
    let n = s.steps(20, 14, 8);
    s.post(pale, p, &[(5.4, 11.), (5.4, 14.), (0., 14.)], n);
    s.dome_on(COPPER, [p.x, p.y], 14., 5.6, 5.);
    s.post(WHITE, p, &[(0.9, 18.6), (0.9, 20.4), (0., 21.4)], 8);
    for x in [-5.4, 0., 5.4] {
        s.square_pane(PANE, Vec3::new(p.x + x, 4., p.y + 6.04), Vec2::Y, [2., 4.]);
    }
}

/// The newest, eight brick walls under a lid, on the lawn where the king wanted to look out at the fjord.
fn octagon(s: &mut Site) {
    let p = Vec2::new(-43.4, -36.);
    s.block(FLAGS, [p.x, p.y, 15., 15.], 0., LOW);
    s.post(RED, p, &[(4.6, 0.), (4.6, 4.6), (0., 4.6)], 8);
    s.post(COPPER, p, &[(5.1, 4.5), (5.1, 4.8), (0., 7.6)], 8);
    s.light(
        DARK,
        point(p - Vec2::X * 4.4, 0.7),
        Vec2::NEG_X,
        [1.8, 2.8],
        false,
    );
}
