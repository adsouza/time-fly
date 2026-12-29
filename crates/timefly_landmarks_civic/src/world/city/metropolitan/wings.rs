//! The blocks that nobody can enter: the wings along the avenue and those behind them, less the
//! halls that the other files hollow out.
use super::*;

/// The avenue's wings: from the middle to the corner pavilions, and the pavilions.
pub(super) const SOUTH_LINK: [f32; 4] = [-89., -31.5, 45., 78.5];
pub(super) const SOUTH_END: [f32; 4] = [-151.5, -89., 45., 90.7];
pub(super) const NORTH_LINK: [f32; 4] = [32., 90., 45., 78.5];
pub(super) const NORTH_END: [f32; 4] = [90., 153.5, 45., 89.8];
pub(super) const MIDDLE: [f32; 4] = [-31.5, 32., 45., 77.6];

type Mass = ([f32; 4], [f32; 2]);

pub(super) fn masses(s: &mut Site, age: Age) {
    let mut blocks: Vec<Mass> = vec![(SOUTH_LINK, [0., EAVES]), (SOUTH_END, [0., CORNER])];
    if s.near() && age == Age::Now {
        // Round the Egyptian gallery on the main floor and the Asian ones over it.
        blocks.extend([
            ([32., 90., 53.5, 78.5], [0., UPPER]),
            ([90., 137., 53.5, 89.8], [0., UPPER]),
            ([137., 153.5, 45., 89.8], [0., UPPER]),
            ([46.5, 90., 56.5, 78.5], [UPPER, EAVES]),
            ([90., 101., 56.5, 89.8], [UPPER, CORNER]),
            ([109.5, 153.5, 45., 54.], [UPPER, CORNER]),
            ([109.5, 153.5, 72., 89.8], [UPPER, CORNER]),
            ([141., 153.5, 54., 72.], [UPPER, CORNER]),
        ]);
    } else {
        blocks.extend([(NORTH_LINK, [0., EAVES]), (NORTH_END, [0., CORNER])]);
    }
    if !s.near() {
        blocks.push((MIDDLE, [0., CROWN]));
        blocks.push(([-9.5, 9.5, 14., 45.], [0., 23.5]));
    }
    let core = match age {
        Age::Avenue | Age::Knights => {
            blocks.extend([
                ([-52., -16., -57., 14.], [0., 20.]),
                ([-31.5, -9.5, 14., 45.], [0., 20.]),
                ([9.5, 32., 14., 45.], [0., 20.]),
            ]);
            OLD_BRICK
        }
        Age::Now => {
            blocks.extend([
                ([-89., -16., -57., 14.], [0., 22.]),
                ([-89., -9.5, 14., 45.], [0., 21.]),
                ([9.5, 113., 14., 45.], [0., 21.]),
            ]);
            LIMESTONE
        }
    };
    for (k, (wing, y)) in blocks.into_iter().enumerate() {
        let back = k >= 2 && wing[2] < 40.;
        s.block(if back { core } else { LIMESTONE }, rect(wing), y[0], y[1]);
        if y[1] > UPPER {
            s.roofing(rect(wing), y[1]);
        }
    }
    if age != Age::Now {
        let floors = [(6., 10., Head::Round), (13., 17., Head::Round)];
        let old = rect([-52., -16., -57., 14.]);
        s.windows([PANE, TRIM], old, &floors, [5., 2.]);
    } else {
        rockefeller(s);
        lehman(s);
        skylights(s);
    }
}

/// The long skylights over the galleries of paintings.
fn skylights(s: &mut Site) {
    if !s.near() {
        return;
    }
    for x in [-80., -66., -52., -38., -24.] {
        let at = [x, -22., 6., 60.];
        s.taper([126, 140, 150], at, 22., 23.8, [1., 56.]);
    }
}

/// The wing for the arts of Africa, Oceania and the Americas, whose wall to the south is a slope
/// of glass 60 m long.
fn rockefeller(s: &mut Site) {
    s.block(LIMESTONE, rect([-145.7, -89., -17., 45.]), 0., 20.5);
    s.roofing(rect([-145.7, -89., -17., 45.]), 20.5);
    let (foot, head) = (-152., -145.7);
    let p = |x: f32, y: f32, z: f32| v(x, y, z);
    s.with_finish(Finish::Glass, |s| {
        let b = s.m.part([64, 86, 98]);
        let pane = [
            p(foot, 1., -16.),
            p(foot, 1., 45.),
            p(head, 20., 45.),
            p(head, 20., -16.),
        ];
        face(b, &pane, v(-1., 0.3, 0.));
        for (z, out) in [(-16., -1.), (45., 1.)] {
            let end = [p(foot, 1., z), p(head, 20., z), p(head, 1., z)];
            face(b, &end, v(0., 0., out));
        }
    });
    s.block(TRIM, rect([foot - 0.4, head, -17., 45.]), 0., 1.);
    for k in 0..5 {
        let (y, t) = (3. + 3.8 * k as f32, (k as f32 + 0.5) / 5.);
        let x = foot + (head - foot) * t;
        s.m.collide(v((x + head) / 2., y, 14.), v(head - x, 3.9, 61.));
    }
    if s.near() {
        net(s, [30, 9], 0.07, |u, t| {
            p(foot, 1., -16.).lerp(p(head, 20., -16.), t) + Vec3::Z * 61. * u + v(-0.06, 0.02, 0.)
        });
    }
}

/// The Robert Lehman Wing of 1975: a diamond on the museum's axis, under a pyramid of glass.
fn lehman(s: &mut Site) {
    s.block(LIMESTONE, rect([-15., 16., -67., -57.]), 0., 13.);
    let diamond = [
        v2(-28., -66.5),
        v2(29., -66.5),
        v2(29., -76.),
        v2(5., -99.),
        v2(-4., -99.),
        v2(-28., -76.),
    ];
    s.polygon(LIMESTONE, &diamond, 0., 12.5);
    s.with_finish(Finish::Glass, |s| {
        s.taper([86, 108, 122], [0.5, -79., 25., 20.], 12.5, 19., [1.5, 1.5]);
    });
}

/// The blocks on the park side of the staircase, less the halls among them.
pub(super) fn behind(s: &mut Site, age: Age) {
    let near = s.near();
    let mut blocks: Vec<(Colour, Mass)> = Vec::new();
    match age {
        Age::Avenue | Age::Knights => {
            // The armor's halls are hollow where they can be seen into.
            let hollow = near && age == Age::Knights;
            let south = if hollow { -9. } else { 14. };
            if !hollow {
                blocks.push((LIMESTONE, ([50., 113., -14., 14.], [0., EAVES])));
            }
            blocks.extend([
                (OLD_BRICK, ([16., 50., -57., south], [0., 20.])),
                (OLD_BRICK, ([-16., 16., -57., -39.], [0., 20.])),
                // The American Wing of 1924, and the bank whose front it was given.
                (OLD_BRICK, ([90., 118., -58., -30.], [0., 14.])),
            ]);
        }
        Age::Now => {
            blocks.extend([
                (LIMESTONE, ([-16., 16., -57., -39.], [0., 20.])),
                (LIMESTONE, ([16., 53., -57., -26.], [0., 22.])),
                (LIMESTONE, ([118.8, 141., -80., -23.], [0., 21.])),
                (LIMESTONE, ([92., 118.8, -80., -23.], [0., 21.])),
            ]);
            if !near {
                blocks.extend([
                    (LIMESTONE, ([16., 53., -26., 14.], [0., 20.])),
                    (LIMESTONE, ([53., 113., -14., 14.], [0., EAVES])),
                    (STEEL, ([53., 92., -57., -14.], [0., 21.])),
                    (LIMESTONE, ([92., 120., -23., -17.], [0., 12.])),
                ]);
            } else {
                blocks.extend([(LIMESTONE, ([16., 51.5, -14.5, -9.], [0., 20.]))]);
            }
        }
    }
    if !near {
        blocks.push((LIMESTONE, ([-16., 16., -39., 14.], [0., 22.])));
    }
    for (c, (wing, y)) in blocks {
        s.block(c, rect(wing), y[0], y[1]);
        s.roofing(rect(wing), y[1]);
    }
    let floors = [(6., 9.6, Head::Flat), (13., 17.4, Head::Flat)];
    match age {
        Age::Avenue | Age::Knights => {
            let old = rect([16., 50., -57., 14.]);
            s.windows([PANE, TRIM], old, &floors, [5., 1.8]);
            let bank = Wall::new([104., -58.], [0., -1.], s.lod);
            s.window_rows([PANE, MARBLE], bank, 26., &floors[..1], [4., 1.5]);
        }
        Age::Now => {
            // Slots of glass in the American Wing's plain walls.
            for (at, out, len) in [
                ([115., -80.], [0., -1.], 44.),
                ([141., -52.], [1., 0.], 50.),
            ] {
                let side = Wall::new(at, out, s.lod);
                s.window_rows([PANE, TRIM], side, len, &[(3., 18., Head::Flat)], [9., 2.2]);
            }
        }
    }
}
