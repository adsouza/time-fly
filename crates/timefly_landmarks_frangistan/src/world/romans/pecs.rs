//! The Cella Septichora at Pécs: a burial church with seven round ends that was never finished.
//! `+x` runs east.
use super::*;

/// The thickness of its walls.
const T: f32 = 1.15;
const CONCRETE: Colour = [176, 176, 172];
const GLASS: Colour = [158, 186, 190];

pub(super) fn cella(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        let now = s.phase == Some("now");
        let c = if now { WORN } else { RUBBLE };
        s.block(EARTH, [0., 0., 21., 11.], 0., 0.6);
        // Three round ends on each long side and one at the east.
        let mut k = 0;
        let mut round = |s: &mut Site, p: Vec2, out: f32, r: f32, wide: f32| {
            let n = s.steps(10, 6, 3);
            for i in 0..n {
                let on = |i: usize| {
                    let a = out + 2. * wide * (i as f32 / n as f32 - 0.5);
                    p + Vec2::from_angle(a) * r
                };
                k += 1;
                let hi = if now {
                    1. + 0.8 * spread(k)
                } else {
                    1.6 + 0.6 * spread(k / 3)
                };
                segment(&mut s.m, c, on(i), on(i + 1), 0., hi, T);
            }
        };
        for side in [-1., 1.] {
            for i in -1..=1 {
                let p = Vec2::new(5.9 * i as f32 - 1., side * 4.9);
                round(s, p, side * 0.5 * PI, 3.1, 0.5 * PI);
            }
        }
        round(s, Vec2::new(7.4, 0.), 0., 3.3, 0.5 * PI);
        for side in [-1., 1.] {
            // The slanting corners and the west wall, with its door.
            let turn = Vec2::new(7.6, side * 3.2);
            segment(&mut s.m, c, Vec2::new(7.7, side * 4.9), turn, 0., 1.5, T);
            let west = Vec2::new(-10.6, side * 1.2);
            segment(&mut s.m, c, west, Vec2::new(-10.6, side * 5.), 0., 1.7, T);
            let end = Vec2::new(-9.8, side * 4.9);
            segment(&mut s.m, c, Vec2::new(-10.6, side * 4.9), end, 0., 1.6, T);
        }
        if !now {
            // Stone and lime left lying when the builders went.
            s.strewn(PATCH, [-2., 0., 14., 7.], 0.6, s.steps(14, 7, 3), 0.7);
            for z in [-9.4, 9.2] {
                s.taper(PATCH, [-8., z, 4., 2.2], 0., 1.1, [2., 1.]);
            }
        }
    });
    if s.phase == Some("now") {
        cover(s);
    }
}

/// The visitor centre of 2007: a floor of glass over the ruin, level with the garden, on a kerb of
/// concrete, and the way in.
fn cover(s: &mut Site) {
    let (l, w, y) = (25., 18.6, 2.9);
    for side in [-1., 1.] {
        s.block(CONCRETE, [0., side * 0.5 * w, l, 0.5], 0., y);
        s.block(CONCRETE, [side * 0.5 * l, 0., 0.5, w - 0.6], 0., y);
    }
    // Panes with gaps between them, for the ruin under them to show.
    let n = 9;
    for i in 0..n {
        let x = (l - 0.6) * ((i as f32 + 0.5) / n as f32 - 0.5);
        s.block(STEEL, [x, 0., 0.16, w - 0.6], y - 0.3, y);
        s.with_finish(Finish::Glass, |s| {
            s.block(GLASS, [x, 0., 0.9, w - 0.6], y, y + 0.12);
        });
    }
    s.block(CONCRETE, [-10., -11., 8., 3.2], 0., 3.6);
    s.block(GLASS, [-10., -12.65, 5., 0.12], 0.3, 3.);
}
