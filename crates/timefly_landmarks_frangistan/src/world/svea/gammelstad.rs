//! Gammelstad, a church with a town of cottages round it that nobody lived in. The farms were so far away
//! that people came on Saturday, slept here, and went home on Sunday. `+x` is the altar's end.
use super::*;

const WALL: Colour = [206, 196, 180];
const RED: Colour = [170, 92, 70];

pub(super) fn town(s: &mut Site) {
    let old = s.phase == Some("new");
    church(s);
    yard(s);
    if !old {
        belfry(s);
    }
    cottages(s, old);
    if old {
        folk(s, &[(-34., 6.), (-35., 4.), (-10., 26.), (-11., 27.)], 0.62);
    } else {
        folk(
            s,
            &[
                (-34., 6.),
                (-35., 4.),
                (-10., 26.),
                (-11., 27.),
                (-9., 28.),
                (50., 20.),
                (51., 21.),
                (-52., -20.),
            ],
            0.62,
        );
    }
}

/// The biggest country church in the north, of forty sorts of stone, with patterns in brick on its gables.
fn church(s: &mut Site) {
    let c = [0., 0., 48., 17.];
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, c, 0., 10.);
        s.block(WALL, [-13., 12., 9., 8.], 0., 5.6);
        s.block(WALL, [14., -11.6, 10., 7.], 0., 5.4);
    });
    s.ridged(SHAKES, [0., 0., 47.4, 18.6], 9.9, 14.);
    for e in [-1., 1.] {
        gable(
            s,
            Vec2::new(24. * e, 0.),
            Vec2::new(e, 0.),
            8.7,
            [9.9, 24.6],
        );
    }
    s.ridged(SHAKES, [-13., 11.6, 9.8, 8.4], 5.6, 5.2);
    gable(s, Vec2::new(-13., 16.), Vec2::Y, 4.6, [5.5, 11.4]);
    s.ridged(SHAKES, [14., -11.4, 10.8, 7.6], 5.4, 4.6);
    for side in [-1., 1.] {
        for x in [-18., -3., 6., 18.] {
            if side < 0. && x > 10. {
                continue;
            }
            let v = Vec2::new(0., side);
            s.light(PLASTER, Vec3::new(x, 2.6, 8.5 * side), v, [2.9, 5.6], false);
            s.light(PANE, Vec3::new(x, 2.9, 8.55 * side), v, [2.3, 5.], false);
        }
    }
    s.light(PANE, Vec3::new(24.04, 3.4, 0.), Vec2::X, [3.4, 7.4], true);
    s.light(
        OAK,
        Vec3::new(-24.04, 0.6, 0.),
        Vec2::NEG_X,
        [2.4, 4.4],
        true,
    );
    s.light(OAK, Vec3::new(-13., 0.6, 16.05), Vec2::Y, [2.4, 3.8], true);
}

/// A gable with white hollows in red brick: `[lo, hi]` its foot and its tip.
fn gable(s: &mut Site, p: Vec2, out: Vec2, half: f32, [lo, hi]: [f32; 2]) {
    s.placed(p, facing(out), |s| {
        s.placed(Vec2::new(0., -0.5), 0.5 * PI, |s| {
            s.roof_end(RED, 0., half + 0.6, [lo, hi], 1.)
        });
        if !s.near() {
            return;
        }
        for i in -2..=2 {
            let x = i as f32 * 0.34 * half;
            let high = (hi - lo) * (1. - x.abs() / half) - 0.24 * (hi - lo);
            s.light(
                PLASTER,
                Vec3::new(x, lo + 0.8, 0.05),
                Vec2::Y,
                [0.2 * half, high],
                true,
            );
        }
    });
}

/// The churchyard's wall with two gates that are small houses.
fn yard(s: &mut Site) {
    let [l, w] = [88., 56.];
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.block(STONE, [0., 0.5 * w * side, l, 1.4], 0., 2.2);
            for e in [-1., 1.] {
                s.block(STONE, [0.5 * l * side, e * 15.8, 1.4, 24.4], 0., 2.2);
            }
            s.block(WALL, [0.5 * l * side, -3.2, 7., 2.], 0., 4.4);
            s.block(WALL, [0.5 * l * side, 3.2, 7., 2.], 0., 4.4);
        }
    });
    for side in [-1., 1.] {
        s.block(WALL, [0.5 * l * side, 0., 7., 8.4], 4., 5.);
        s.ridged(SHAKES, [0.5 * l * side, 0., 8., 9.4], 5., 4.4);
    }
    if s.near() {
        for i in 0..18 {
            let p = Vec2::new(-34. + 8. * (i % 9) as f32, if i < 9 { -21. } else { 22. });
            s.block(STONE, [p.x, p.y, 0.8, 0.25], 0., 1.5);
        }
    }
}

/// The bell tower of 1851, standing by itself.
fn belfry(s: &mut Site) {
    let p = [-34., -18.];
    for (d, lo, hi) in [(8., 0., 9.), (6.8, 8.9, 17.), (5.6, 16.9, 23.)] {
        s.block(WHITE, [p[0], p[1], d, d], lo, hi);
        s.block(STONE, [p[0], p[1], d + 0.7, d + 0.7], hi - 0.4, hi + 0.1);
        for v in SIDES {
            let c = if lo > 10. { DARK } else { PANE };
            s.light(
                c,
                point(Vec2::from(p) + 0.5 * d * v, lo + 2.2),
                v,
                [1.6, 3.8],
                false,
            );
        }
    }
    s.post(
        DARK,
        p.into(),
        &[(4.2, 23.), (3.2, 25.6), (1.2, 27.4), (1., 29.), (0., 32.)],
        8,
    );
    s.post(GOLD, p.into(), &[(0.4, 31.6), (0.5, 32.2), (0., 32.8)], 6);
}

/// The cottages, in rows as crooked as teeth: red, with white round the windows and the shutters shut.
fn cottages(s: &mut Site, old: bool) {
    let mut i = 0;
    for (z, turn) in [
        (-64., 0.06),
        (-50., -0.03),
        (-38., 0.02),
        (38., 0.04),
        (50., -0.05),
        (63., 0.03),
    ] {
        for k in 0..11 {
            i += 1;
            let x = -72. + 14.4 * k as f32 + 2.4 * ((i * 7) % 5) as f32 * 0.5;
            if old && i % 5 != 0 {
                continue;
            }
            row(
                s,
                Vec2::new(x, z + 1.2 * ((i * 3) % 3) as f32),
                turn,
                i,
                old,
            );
        }
    }
    for side in [-1., 1.] {
        for k in 0..4 {
            i += 1;
            if old && i % 3 != 0 {
                continue;
            }
            row(
                s,
                Vec2::new(side * 62., -24. + 16. * k as f32),
                0.5 * PI + 0.05 * side,
                i,
                old,
            );
        }
    }
}

fn row(s: &mut Site, p: Vec2, turn: f32, i: usize, old: bool) {
    let l = 8.6 + 0.8 * (i % 4) as f32;
    let paint = if old { LOG } else { FALU };
    let roof = if old { GRASS } else { SHAKES };
    s.placed(p, turn, |s| {
        let c = [0., 0., l, 5.6];
        cottage(s, [paint, roof], c, [3., 5.4]);
        if !s.near() {
            return;
        }
        for side in [-1., 1.] {
            let v = Vec2::new(0., side);
            s.square_pane(
                if old { OAK } else { WHITE },
                Vec3::new(0., 0.7, 2.82 * side),
                v,
                [1.1, 1.9],
            );
            for x in [-0.3, 0.3] {
                s.square_pane(WHITE, Vec3::new(x * l, 1.25, 2.82 * side), v, [1.2, 1.2]);
                s.square_pane(
                    if i.is_multiple_of(3) { WHITE } else { PANE },
                    Vec3::new(x * l, 1.4, 2.86 * side),
                    v,
                    [0.8, 0.9],
                );
            }
        }
        chimney(s, STONE, Vec2::new(0.8, 0.), [4.8, 6.4]);
    });
}
