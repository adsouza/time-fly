//! Studenica, the mother of Serbia's churches: a ring of wall with a white marble church in the
//! middle, a small one of a king beside it, and the monks' houses along the wall. The wall and the
//! churches stand where the map has them.
//!
//! `+x` is east, `+z` south.
use super::*;

const MARBLE: Colour = [236, 232, 220];
const ROSE: Colour = [196, 112, 92];
const MONKS: Colour = [230, 224, 208];
/// The ring wall, from the west gate round by the south.
const WALL: [[f32; 2]; 22] = [
    [-59., 1.],
    [-54., 21.],
    [-47., 34.],
    [-32., 45.],
    [-11., 53.],
    [5., 54.],
    [17., 53.],
    [33., 47.],
    [44., 41.],
    [51., 36.],
    [57., 31.],
    [60., 23.],
    [62., 14.],
    [61., -6.],
    [54., -23.],
    [48., -33.],
    [32., -44.],
    [19., -50.],
    [-14., -55.],
    [-35., -48.],
    [-49., -34.],
    [-60., -13.],
];

pub(super) fn monastery(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let line = WALL.map(Vec2::from);
    s.polygon(GRASS, &line, 0., LOW);
    each_side(&line, |a, b, out| {
        let way = b - a;
        s.placed(0.5 * (a + b) - out * 0.6, way.to_angle(), |s| {
            s.block(RUBBLE, [0., 0., way.length(), 1.2], 0., 5.);
            s.taper(
                CLAY,
                [0., 0., way.length() + 0.1, 1.9],
                5.,
                5.6,
                [way.length(), 0.1],
            );
        });
    });
    gates(s);
    virgin(s, stage != "nemanja");
    if stage != "nemanja" {
        kings(s);
        nicholas(s, Vec2::new(16., 37.));
        nicholas(s, Vec2::new(-2., 30.));
    }
    houses(s, stage);
    s.block(FLAGS, [-37., -3., 30., 3.], 0., LOW + 0.1);
    for i in 0..s.steps(12, 8, 5) {
        let way = radial(i, 12);
        s.cypress(
            way * Vec2::new(40., 34.) + Vec2::new(4., 3.),
            LOW,
            8. + 4. * spread(i),
        );
    }
}

/// Two round towers at the west gate.
fn gates(s: &mut Site) {
    for z in [-5., 7.] {
        let p = Vec2::new(-58.4, z);
        s.post(RUBBLE, p, &[(3.6, 0.), (3.4, 7.4)], s.steps(14, 9, 6));
        s.post(CLAY, p, &[(4., 7.4), (0., 10.4)], s.steps(14, 9, 6));
    }
    s.block(RUBBLE, [-58., 1., 4., 8.6], 3.8, 6.8);
    saddle(s, CLAY, [-58., 1., 4., 8.6], 6.8, 2.);
}

/// The church of the Virgin: polished marble below, a red dome of twelve sides on a square above, and
/// the big plastered porch that King Radoslav added in the 1230s.
fn virgin(s: &mut Site, porch: bool) {
    let c = Vec2::new(-1., -2.);
    s.placed(c, 0.07, |s| {
        s.with_finish(Finish::Stone, |s| {
            s.block(MARBLE, [1., 0., 20., 8.4], 0., 9.2);
            for z in [-1., 1.] {
                // The side doors' porches.
                s.block(MARBLE, [4., z * 5.4, 4.6, 3.], 0., 5.6);
                s.placed(Vec2::new(4., z * 5.4), 0.5 * PI, |s| {
                    saddle(s, LEAD, [0., 0., 3., 4.6], 5.6, 1.6);
                });
            }
            apse(s, MARBLE, LEAD, Vec2::new(11., 0.), [2.8, 7.4]);
            for z in [-3., 3.] {
                apse(s, MARBLE, LEAD, Vec2::new(11., z), [1.2, 5.8]);
            }
        });
        saddle(s, LEAD, [1., 0., 20., 8.4], 9.2, 2.6);
        s.block(ROSE, [4., 0., 7.6, 7.6], 9.2, 12.4);
        let n = 12;
        s.post(ROSE, Vec2::new(4., 0.), &[(3.6, 12.2), (3.6, 17.)], n);
        s.post(
            LEAD,
            Vec2::new(4., 0.),
            &[(3.9, 17.), (3.4, 18.6), (2., 20.), (0., 20.8)],
            s.steps(18, 12, 8),
        );
        cross(s, Vec2::new(4., 0.), 20.7, 1.5);
        if s.near() {
            for i in 0..12 {
                let way = Vec2::from_angle((i as f32 + 0.5) * TAU / 12.);
                pane(
                    s,
                    NIGHT,
                    point(Vec2::new(4., 0.) + way * 3.5, 13.2),
                    way,
                    [0.7, 2.8],
                );
            }
            for z in [-1., 1.] {
                for x in [-5., -1., 9.] {
                    s.panel(NIGHT, Vec2::new(x, 4.2 * z), Vec2::Y * z, [1., 2.4], 4.4);
                }
                // Small blind arches hang under the marble's eaves.
                let ends = [Vec2::new(-9., 4.2 * z), Vec2::new(11., 4.2 * z)];
                s.blind([208, 202, 188], ends, Vec2::Y * z, 18, [8.2, 0.7, 0.8]);
            }
            s.panel(NIGHT, Vec2::new(13.8, 0.), Vec2::X, [1.4, 3.], 2.6);
        }
        if porch {
            s.block(MONKS, [-14., 0., 10.6, 12.], 0., 8.6);
            s.placed(Vec2::new(-14., 0.), 0., |s| {
                saddle(s, LEAD, [0., 0., 10.6, 12.], 8.6, 2.4)
            });
            for z in [-6.8, 6.8] {
                apse(s, MONKS, LEAD, Vec2::new(-13., z), [2.4, 5.]);
            }
            s.panel(BEAM, Vec2::new(-19.3, 0.), Vec2::NEG_X, [2., 3.6], LOW);
        } else {
            s.panel(BEAM, Vec2::new(-9., 0.), Vec2::NEG_X, [2., 3.6], LOW);
        }
    });
}

/// King Milutin's little church of 1314, a cube with one dome.
fn kings(s: &mut Site) {
    s.placed(Vec2::new(-21., 21.), 0., |s| {
        s.block(MONKS, [0., 0., 9.6, 7.4], 0., 6.);
        for turn in [0., 0.5 * PI] {
            s.placed(Vec2::ZERO, turn, |s| {
                saddle(s, LEAD, [0., 0., 8.6, 4.4], 6., 1.8)
            });
        }
        lantern(s, MONKS, LEAD, Vec2::ZERO, [2.2, 6.6, 10.4, 12.4]);
        apse(s, MONKS, LEAD, Vec2::new(4.6, 0.), [1.8, 4.6]);
        s.panel(BEAM, Vec2::new(-4.8, 0.), Vec2::NEG_X, [1.4, 2.5], LOW);
        cross(s, Vec2::ZERO, 12.3, 1.);
    });
}

fn nicholas(s: &mut Site, p: Vec2) {
    s.block(RUBBLE, [p.x, p.y, 8.4, 5.], 0., 4.6);
    saddle(s, CLAY, [p.x, p.y, 8.4, 5.], 4.6, 2.2);
    apse(s, RUBBLE, CLAY, p + Vec2::X * 4.2, [1.5, 3.8]);
}

/// The monks' rooms and the hall where they eat, along the inside of the wall.
fn houses(s: &mut Site, stage: &str) {
    let hall = [-46., 15. - 37., 9., 18.];
    s.placed(Vec2::new(hall[0], hall[1]), 0.5, |s| {
        s.block(RUBBLE, [0., 0., hall[2], hall[3]], 0., 6.);
        hip(s, CLAY, [0., 0., hall[2], hall[3]], 6., 2.8);
    });
    let look = Look {
        foot: RUBBLE,
        wall: MONKS,
        wood: BEAM,
    };
    if stage == "now" {
        for [x, z, l, turn] in [
            [-32., 36., 26., 0.62],
            [-6., 46., 24., 0.16],
            [-29., -36., 20., -0.7],
        ] {
            konak(s, look, [x, z, l, 7.4], turn, [0., 3.2, 6.8]);
        }
        // The bell tower over the west side.
        s.block(RUBBLE, [-49., 14., 6., 6.], 0., 13.);
        s.taper(CLAY, [-49., 14., 7., 7.], 13., 16., [0.1, 0.1]);
        s.placed(Vec2::new(-49., 14.), 0., |s| {
            windows(s, NIGHT, [6., 6.], 9.6, 2.2)
        });
    }
}
