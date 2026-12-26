//! Haghpat, a monastery of dark stone on a shelf over the gorge of the Debed: churches, halls for
//! meeting and burying, a library with jars in its floor, and a bell tower like nothing else.
//!
//! `+x` is east, `+z` south.
use super::*;

const DARK: Colour = [138, 128, 114];
const DARKER: Colour = [116, 108, 98];
const MOSS: Colour = [126, 130, 104];
const LOOK: [Colour; 2] = [DARK, MOSS];

pub(super) fn monastery(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.block(TURF, [0., 0., 84., 100.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        s.placed(Vec2::new(-12., 26.), 0.09, |s| {
            let c = Cross4 {
                size: [16.4, 13.4],
                arms: [6.8, 6.8],
                at: 0.,
                low: 9.4,
                high: 13.,
                rise: 2.8,
            };
            cruciform(s, LOOK, c);
            crown(s, LOOK, Vec2::ZERO, [3.8, 14., 19.4, 25.], 16);
        });
        s.placed(Vec2::new(-31., 40.), -0.36, |s| {
            s.block(DARK, [0., 0., 13., 9.4], 0., 6.6);
            saddle(s, MOSS, [0., 0., 13., 9.4], 6.6, 3.);
            s.panel(NIGHT, Vec2::new(-6.5, 0.), Vec2::NEG_X, [1.6, 2.8], LOW);
            if stage == "bagratuni" {
                crown(s, LOOK, Vec2::ZERO, [2.4, 8., 11.4, 14.6], 8);
            }
        });
        if stage == "bagratuni" {
            return;
        }
        great_hall(s);
        later(s);
        s.placed(Vec2::new(26., 6.), 0., bells);
        walls(s);
    });
    for i in 0..s.steps(12, 8, 4) {
        let p = Vec2::new(-34. + 70. * spread(i * 3), -20. - 24. * spread(i * 5 + 2));
        s.tree(p, LOW, 5. + 4. * spread(i));
    }
}

/// The meeting hall before the great church, four thick columns and crossed arches under a hole
/// for the light. Its doors stand open.
fn great_hall(s: &mut Site) {
    s.placed(Vec2::new(-29., 24.), 0., |s| {
        let (l, w, top) = (14., 18., 7.4);
        s.room(
            DARK,
            [0., 0., l, w],
            1.2,
            [0., top],
            [[2., 3.4], [2., 3.4], [2., 3.4], [0.; 2]],
        );
        for [x, z] in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
            s.post(
                DARKER,
                Vec2::new(2.7 * x, 3.2 * z),
                &[(0.75, 0.), (0.6, 0.8), (0.6, 4.), (0.9, 4.6)],
                8,
            );
        }
        for k in [-1., 1.] {
            s.block(DARKER, [2.7 * k, 0., 0.9, w - 2.], 4.6, 5.6);
            s.block(DARKER, [0., 3.2 * k, l - 2., 0.9], 4.6, 5.6);
            // The roof leaves the middle open.
            s.block(
                MOSS,
                [k * 0.25 * (l + 3.6), 0., 0.5 * (l - 3.6), w],
                top,
                top + 0.7,
            );
            s.block(
                MOSS,
                [0., k * 0.25 * (w + 3.6), 3.6, 0.5 * (w - 3.6)],
                top,
                top + 0.7,
            );
        }
        belfry(
            s,
            LOOK,
            Vec2::ZERO,
            [2.7, top + 0.7, top + 3., top + 5.4],
            8,
        );
    });
}

fn later(s: &mut Site) {
    // Hamazasp's house, the largest hall, on four columns.
    s.block(DARK, [-4., -3., 21.4, 22.], 0., 7.);
    s.taper(MOSS, [-4., -3., 22., 22.6], 7., 10., [6., 6.]);
    belfry(s, LOOK, Vec2::new(-4., -3.), [2.6, 9.6, 12., 14.4], 8);
    s.panel(NIGHT, Vec2::new(-14.7, -3.), Vec2::NEG_X, [2.2, 3.8], LOW);
    s.block(DARK, [10., -2.6, 7., 5.6], 0., 5.);
    saddle(s, MOSS, [10., -2.6, 7., 5.6], 5., 1.8);
    // The library and the vaulted passage with its carved crosses.
    s.block(DARK, [-2., 13.4, 8.4, 6.8], 0., 5.);
    s.taper(MOSS, [-2., 13.4, 9., 7.4], 5., 6.8, [1., 1.]);
    s.block(DARK, [-14.4, 14.4, 12.4, 6.8], 0., 4.6);
    saddle(s, MOSS, [-14.4, 14.4, 12.4, 6.8], 4.6, 1.8);
    s.block(DARK, [-27., 6., 10.4, 7.], 0., 6.);
    saddle(s, MOSS, [-27., 6., 10.4, 7.], 6., 2.2);
    crown(s, LOOK, Vec2::new(-27., 6.), [1.9, 7., 10., 12.6], 8);
    // The dining hall by the north wall.
    s.placed(Vec2::new(28., -40.), 0.12, |s| {
        s.block(DARK, [0., 0., 23., 13.4], 0., 6.);
        s.taper(MOSS, [0., 0., 23.6, 14.], 6., 9., [12., 3.]);
        for x in [-5.6, 5.6] {
            belfry(s, LOOK, Vec2::new(x, 0.), [1.5, 8.6, 10., 11.4], 6);
        }
    });
    if s.near() {
        for i in 0..7 {
            let p = Vec2::new(-14. + 4.6 * i as f32, -17.6 - 1.2 * spread(i));
            slab(s, p, 2.2 + 0.8 * spread(i * 3));
        }
    }
}

/// A carved stone with one tall cross on it.
fn slab(s: &mut Site, p: Vec2, h: f32) {
    s.block(TUFA, [p.x, p.y, 0.4, 1.2], 0., h);
    let at = point(p + Vec2::NEG_X * 0.2, 0.);
    pane(
        s,
        DARKER,
        at + Vec3::Y * 0.3 * h,
        Vec2::NEG_X,
        [0.16, 0.6 * h],
    );
    pane(s, DARKER, at + Vec3::Y * 0.62 * h, Vec2::NEG_X, [0.7, 0.16]);
}

/// The bell tower: a cross below, eight sides in the middle, and a little belfry on top.
fn bells(s: &mut Site) {
    s.block(DARK, [0., 0., 9.4, 6.4], 0., 8.);
    s.block(DARK, [0., 0., 6.4, 9.4], 0., 8.);
    for turn in [0., 0.5 * PI] {
        s.placed(Vec2::ZERO, turn, |s| {
            saddle(s, MOSS, [0., 0., 9.4, 6.4], 8., 2.6)
        });
    }
    s.post(DARK, Vec2::ZERO, &[(3.4, 7.), (3.4, 15.)], 8);
    s.post(MOSS, Vec2::ZERO, &[(3.8, 15.), (2.2, 16.4)], 8);
    belfry(s, LOOK, Vec2::ZERO, [2.4, 16., 19.6, 23.6], 7);
    s.panel(NIGHT, Vec2::new(-4.7, 0.), Vec2::NEG_X, [2., 3.6], LOW);
    for i in 0..s.steps(8, 8, 0) {
        let way = radial(i, 8);
        s.panel(NIGHT, way * 3.42, way, [0.7, 2.2], 11.4);
    }
}

fn walls(s: &mut Site) {
    let line = [
        [-41., 30.],
        [-40., -6.],
        [-20., -30.],
        [12., -49.],
        [41., -48.],
        [41., 10.],
        [30., 34.],
        [-14., 49.],
        [-38., 49.],
    ];
    let line = line.map(Vec2::from);
    each_side(&line, |a, b, _| {
        rampart(s, DARKER, [a, b], [0., 3.4], 1.2, 0.)
    });
    for i in [1, 3, 5] {
        s.post(
            DARKER,
            line[i] * 0.95,
            &[(3.2, 0.), (2.7, 7.)],
            s.steps(12, 9, 6),
        );
    }
}
