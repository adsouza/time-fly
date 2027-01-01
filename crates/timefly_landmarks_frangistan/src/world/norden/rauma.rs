//! The church of the Holy Cross in Rauma, which grey friars built, left, and other people moved into a
//! hundred years later. `+x` is the altar's end, nearly east.
use super::*;

const GRANITE: Colour = [152, 146, 142];
const BRICK: Colour = [174, 96, 74];

pub(super) fn church(s: &mut Site) {
    let old = s.phase == Some("friars");
    let c = [2., 0., 36., 15.];
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, c, 0., 8.4);
        s.block(GRANITE, [12., -10.6, 11., 7.], 0., 5.4);
        s.block(GRANITE, [-4., 10., 7., 6.], 0., 4.8);
    });
    s.ridged(SHAKES, [2., 0., 35.4, 16.4], 8.3, 11.6);
    for e in [-1., 1.] {
        end(
            s,
            Vec2::new(2. + 18. * e, 0.),
            Vec2::new(e, 0.),
            7.7,
            [8.3, 20.2],
        );
    }
    s.ridged(SHAKES, [12., -10.4, 11.8, 7.8], 5.4, 5.);
    s.ridged(SHAKES, [-4., 9.6, 7.8, 6.6], 4.8, 4.6);
    end(s, Vec2::new(-4., 13.), Vec2::Y, 3.6, [4.8, 9.8]);
    for side in [-1., 1.] {
        for x in [-11., 5., 13.] {
            if side < 0. && x > 0. {
                continue;
            }
            let v = Vec2::new(0., side);
            s.light(PLASTER, Vec3::new(x, 2.6, 7.5 * side), v, [2.3, 4.6], true);
            s.light(PANE, Vec3::new(x, 2.9, 7.55 * side), v, [1.7, 4.], true);
        }
    }
    s.light(PANE, Vec3::new(20.04, 3., 0.), Vec2::X, [2.6, 6.], true);
    s.light(OAK, Vec3::new(-4., 0.6, 13.05), Vec2::Y, [1.9, 3.2], true);
    if old {
        s.light(
            OAK,
            Vec3::new(-16.04, 0.6, 0.),
            Vec2::NEG_X,
            [2., 3.8],
            true,
        );
        friary(s);
    } else {
        tower(s);
        for (i, (x, z)) in [
            (-34., -16.),
            (-30., 20.),
            (30., 18.),
            (34., -8.),
            (10., 26.),
            (-12., -24.),
        ]
        .into_iter()
        .enumerate()
        {
            tree(s, Vec2::new(x, z), 12. + (i % 3) as f32, i);
        }
        for side in [-1., 1.] {
            s.block(GRANITE, [0., 30. * side, 84., 1.], 0., 1.3);
        }
        folk(s, &[(-32., 2.), (-33., 1.), (-4., 17.), (-3., 18.)], 0.62);
    }
}

/// A gable of brick over the granite, with white hollows.
fn end(s: &mut Site, p: Vec2, out: Vec2, half: f32, [lo, hi]: [f32; 2]) {
    s.placed(p, facing(out), |s| {
        s.placed(Vec2::new(0., -0.5), 0.5 * PI, |s| {
            s.roof_end(BRICK, 0., half + 0.5, [lo, hi], 1.)
        });
        if s.near() {
            for i in -2..=2 {
                let x = 0.32 * half * i as f32;
                let high = (hi - lo) * (0.76 - x.abs() / half);
                s.light(
                    PLASTER,
                    Vec3::new(x, lo + 0.6, 0.05),
                    Vec2::Y,
                    [0.17 * half, high],
                    true,
                );
            }
        }
    });
}

/// The bell tower of 1816, made from the stones of another church. It's white on top, for the ships.
fn tower(s: &mut Site) {
    let p = Vec2::new(-20.5, 0.);
    s.with_finish(Finish::Stone, |s| {
        s.block(GRANITE, [p.x, 0., 9., 9.], 0., 17.)
    });
    s.block(WHITE, [p.x, 0., 9.6, 9.6], 16.8, 17.6);
    s.block(WHITE, [p.x, 0., 7., 7.], 17.5, 23.6);
    s.block(WHITE, [p.x, 0., 7.8, 7.8], 23.4, 24.);
    for v in SIDES {
        s.light(DARK, point(p + 3.5 * v, 18.4), v, [1.8, 4.], false);
        s.light(PANE, point(p + 4.5 * v, 8.), v, [1.4, 3.], false);
    }
    s.post(
        WHITE,
        p,
        &[(4.2, 24.), (2.6, 26.4), (2.2, 28.), (0.3, 36.4), (0., 37.)],
        8,
    );
    s.post(GOLD, p, &[(0.35, 36.8), (0.45, 37.4), (0., 38.)], 6);
    s.light(
        OAK,
        Vec3::new(-25.04, 0.6, 0.),
        Vec2::NEG_X,
        [2., 3.6],
        false,
    );
}

/// The friars' wooden rooms round a yard on the north side.
fn friary(s: &mut Site) {
    for c in [[-10., -26., 26., 7.], [-20., -15., 6.4, 14.]] {
        s.block(LOG, c, 0., 3.4);
        s.gabled(LOG, c, [3.35, 6.4]);
        s.ridged(SHAKES, [c[0], c[1], c[2] + 0.8, c[3] + 0.8], 3.4, 3.4);
        glaze(s, None, c, &[1.3], [0.7, 1., 4.]);
    }
    if s.near() {
        for (x, z) in [(-9., -14.), (-7.6, -14.6), (-20., 8.), (-21., 10.)] {
            s.figure([124, 118, 110], Vec2::new(x, z), 0.62, 1.7);
        }
    }
    s.block(GRASS, [2., -20., 8., 3.], 0., 0.9);
}
