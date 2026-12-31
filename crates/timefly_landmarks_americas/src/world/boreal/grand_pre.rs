//! Grand-Pré. They made fields out of the bottom of the sea, and then they were told to leave. `-x` is the front
//! of the church.
use super::*;

const LOG: Colour = [150, 124, 96];
const STRAW: Colour = [196, 168, 104];
const STONE: Colour = [168, 156, 146];

pub(super) fn village(s: &mut Site) {
    let phase = s.phase.unwrap_or("memory");
    for (x, z) in [(-40., -24.), (-46., -17.), (-52., -26.), (-60., -20.)] {
        willow(s, Vec2::new(x, z), 1. + 0.1 * (x + z).sin());
    }
    match phase {
        "village" => {
            s.block(LOG, [0., 0., 22., 9.], 0., 5.);
            s.ridged(STRAW, [0., 0., 23.4, 11.], 4.9, 6.);
            s.block(LOG, [-7., 0., 2.4, 2.4], 9., 13.);
            s.taper([112, 104, 96], [-7., 0., 3., 3.], 12.9, 16.4, [0.2, 0.2]);
            cross(s, Vec2::new(-7., 0.), 16.2, 1.4);
            pane(s, OAK, Vec3::new(-11.03, 0.1, 0.), Vec2::NEG_X, [1.8, 2.8]);
            for side in [-1., 1.] {
                for i in 0..4 {
                    sash(
                        s,
                        LIME,
                        Vec3::new(-6. + 4.6 * i as f32, 1.8, 4.53 * side),
                        Vec2::new(0., side),
                        [1., 1.5],
                    );
                }
            }
            for (x, z) in [
                (-28., 20.),
                (-6., 26.),
                (18., 22.),
                (30., -8.),
                (8., -28.),
                (-18., -30.),
            ] {
                house(s, Vec2::new(x, z), 0.1 * x);
            }
            for (x, z) in [(-20., 10.), (0., 14.), (24., 6.)] {
                hay(s, Vec2::new(x, z));
            }
            folk(
                s,
                &[
                    (-16., 2.),
                    (-17., 3.),
                    (-15., -3.),
                    (-22., 18.),
                    (-4., 21.),
                    (20., 17.),
                    (8., -22.),
                ],
                0.,
            );
        }
        "burnt" => {
            for (x, z, l, w) in [
                (0., 0., 22., 9.),
                (-28., 20., 9., 6.),
                (-6., 26., 9., 6.),
                (18., 22., 9., 6.),
                (30., -8., 9., 6.),
                (8., -28., 9., 6.),
            ] {
                s.broken([88, 80, 74], [x, z, l, w], 0., 1.3);
                s.block(
                    [104, 92, 82],
                    [x + 0.3 * l, z, 1.6, 1.8],
                    0.,
                    3. + 0.1 * z.abs().min(9.),
                );
            }
        }
        _ => {
            memorial(s);
            evangeline(s, Vec2::new(-46., 4.));
            for k in 0..14 {
                let v = Vec2::from_angle(TAU * k as f32 / 14.);
                let p = Vec2::new(-46., 4.) + 5. * v;
                s.boulder(
                    if k % 2 == 0 {
                        [196, 84, 92]
                    } else {
                        [224, 188, 96]
                    },
                    p,
                    0.,
                    0.7,
                );
            }
            s.block([198, 184, 160], [-27., 0., 28., 3.], 0., 0.64);
            // A stone cross for the old graveyard, made of what somebody's chimney was made of.
            s.block(STONE, [24., 26., 2.4, 2.4], 0., 1.1);
            s.block(STONE, [24., 26., 0.7, 0.7], 1., 4.4);
            s.block(STONE, [24., 26., 0.7, 2.2], 2.9, 3.5);
            folk(s, &[(-34., 1.), (-35., -1.), (-16., 0.6), (20., 22.)], 0.64);
        }
    }
}

fn house(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        s.block(LOG, [0., 0., 9., 6.], 0., 2.8);
        s.ridged(STRAW, [0., 0., 10., 7.4], 2.7, 3.6);
        s.block(STONE, [3.4, 0., 1.3, 1.3], 4., 7.1);
        pane(s, OAK, Vec3::new(0., 0.1, 3.03), Vec2::Y, [1.1, 2.]);
        for x in [-2.8, 2.8] {
            sash(s, LIME, Vec3::new(x, 1.1, 3.03), Vec2::Y, [0.8, 1.]);
        }
    });
    smoke(s, Vec3::new(p.x + 3.4, 7.8, p.y), 0.7);
}

/// Salt hay, on a platform of posts so that the tide can go under it.
fn hay(s: &mut Site, p: Vec2) {
    for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.), (0., 0.)] {
        s.block(OAK, [p.x + x, p.y + z, 0.2, 0.2], 0., 0.9);
    }
    s.post(
        STRAW,
        p,
        &[(1.6, 0.8), (1.9, 2.), (1.2, 3.4), (0., 4.6)],
        s.steps(10, 7, 5),
    );
}

fn willow(s: &mut Site, p: Vec2, k: f32) {
    s.post(
        [112, 98, 82],
        p,
        &[(0.8 * k, 0.), (0.5 * k, 5. * k)],
        s.steps(8, 6, 4),
    );
    s.post(
        [138, 158, 104],
        p,
        &[
            (3.2 * k, 2.6 * k),
            (4.6 * k, 5. * k),
            (3.6 * k, 8.4 * k),
            (1.6 * k, 10.2 * k),
            (0., 10.8 * k),
        ],
        s.steps(11, 8, 5),
    );
}

/// The church that remembers. Nobody knows what the first one looked like, so this one looks like France.
fn memorial(s: &mut Site) {
    s.block(STONE, [0., 0., 19., 11.], 0., 5.6);
    s.ridged([112, 76, 66], [0., 0., 20., 12.4], 5.5, 7.4);
    s.block(STONE, [-9.6, 0., 1., 11.6], 0., 6.4);
    s.taper(STONE, [-9.6, 0., 1., 11.6], 6.3, 13.2, [1., 0.8]);
    s.block([112, 76, 66], [-6.4, 0., 3., 3.], 11., 14.4);
    s.block(LIME, [-6.4, 0., 2.6, 2.6], 14.3, 16.4);
    for v in SIDES {
        pane(
            s,
            DARK,
            point(Vec2::new(-6.4, 0.) + 1.33 * v, 14.7),
            v,
            [1.3, 1.4],
        );
    }
    s.post(
        [92, 96, 100],
        Vec2::new(-6.4, 0.),
        &[(2.1, 16.3), (0.7, 18.6), (0., 23.)],
        8,
    );
    cross(s, Vec2::new(-6.4, 0.), 22.6, 1.4);
    s.light(
        LIME,
        Vec3::new(-10.13, 0.1, 0.),
        Vec2::NEG_X,
        [2.7, 3.9],
        false,
    );
    s.light(
        OAK,
        Vec3::new(-10.19, 0.1, 0.),
        Vec2::NEG_X,
        [2.1, 3.4],
        false,
    );
    s.medal(LIME, Vec3::new(-10.13, 7.2, 0.), Vec2::NEG_X, 1.2);
    s.medal(PANE, Vec3::new(-10.19, 7.2, 0.), Vec2::NEG_X, 0.9);
    for side in [-1., 1.] {
        for i in 0..4 {
            let at = Vec3::new(-5.6 + 3.9 * i as f32, 1.6, 5.53 * side);
            let v = Vec2::new(0., side);
            s.light(LIME, at, v, [1.6, 2.9], false);
            s.light(PANE, at + point(0.06 * v, 0.2), v, [1.1, 2.4], false);
        }
    }
}

/// She isn't real. A man in America made her up in a poem, and people come here to look for her.
fn evangeline(s: &mut Site, p: Vec2) {
    s.block(STONE, [p.x, p.y, 2.4, 2.4], 0., 1.8);
    s.figure([92, 112, 100], p, 1.8, 2.7);
}
