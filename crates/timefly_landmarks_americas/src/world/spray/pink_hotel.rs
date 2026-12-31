//! The Hotel das Cataratas, which is pink. `+z` is the falls, and all the good bedrooms.
use super::*;

const PINK: Colour = [226, 150, 138];
const ROOF: Colour = [172, 96, 72];
const TALL: f32 = 7.6;

pub(super) fn hotel(s: &mut Site) {
    let phase = s.phase.unwrap_or("two-wings");
    s.block([112, 146, 82], [0., 4., 172., 72.], 0., LOW);
    s.block([206, 190, 164], [0., 14., 96., 9.], 0.4, LOW + 0.1);
    s.block([206, 190, 164], [0., 32., 6., 28.], 0.4, LOW + 0.1);
    range(s, [0., 0., 74., 13.]);
    middle(s);
    if phase != "alone" {
        range(s, [-60., -7., 42., 12.]);
        s.placed(Vec2::new(-78., -20.), 0.5 * PI, |s| {
            range(s, [0., 0., 22., 11.])
        });
    }
    if phase == "two-wings" {
        range(s, [60., -7., 42., 12.]);
        s.placed(Vec2::new(78., -20.), 0.5 * PI, |s| {
            range(s, [0., 0., 22., 11.])
        });
        // Two swims: one here, and one you mustn't, over there.
        s.block(LIME, [30., 27., 26., 13.], 0.3, LOW + 0.12);
        s.block([92, 176, 196], [30., 27., 23., 10.], 0.3, LOW + 0.24);
        coati(s, Vec2::new(-14., 22.));
        coati(s, Vec2::new(-16., 24.));
        coati(s, Vec2::new(-11., 25.));
    }
    folk(
        s,
        &[(-3., 20.), (3., 22.), (12., 13.), (-20., 14.), (22., 19.)],
        LOW + 0.1,
    );
    for (x, z) in [
        (-66., 30.),
        (-40., 26.),
        (62., 32.),
        (74., 12.),
        (-80., 10.),
    ] {
        palm(s, Vec2::new(x, z), 0.3, 13.);
    }
}

/// Two floors of bedrooms with white frames and green shutters.
fn range(s: &mut Site, [x, z, l, w]: [f32; 4]) {
    s.block(LIME, [x, z, l + 0.5, w + 0.5], 0., 1.1);
    s.block(PINK, [x, z, l, w], 0.9, TALL);
    s.block(LIME, [x, z, l + 0.7, w + 0.7], TALL - 0.4, TALL);
    s.hipped(ROOF, [x, z, l + 2., w + 2.], [TALL, TALL + 3.6]);
    let n = (l / if s.near() { 3.7 } else { 7.4 }) as usize;
    for i in 0..n {
        let u = x + l * ((i as f32 + 0.5) / n as f32 - 0.5);
        for y in [1.5, 4.6] {
            for v in [-1., 1.] {
                let at = Vec3::new(u, y, z + v * 0.5 * w);
                if s.near() {
                    pane(
                        s,
                        [84, 128, 104],
                        at + Vec3::Y * 0.02,
                        Vec2::Y * v,
                        [2.5, 1.9],
                    );
                }
                sash(s, LIME, at + Vec3::Z * 0.06 * v, Vec2::Y * v, [1.1, 1.7]);
            }
        }
    }
}

/// The middle, with arches to leave your suitcase under and a tower for looking out of.
fn middle(s: &mut Site) {
    s.block(PINK, [0., 5., 22., 8.], 0.9, TALL + 0.8);
    s.block(LIME, [0., 5., 22.8, 8.8], TALL + 0.5, TALL + 0.9);
    s.hipped(ROOF, [0., 5., 24., 10.], [TALL + 0.9, TALL + 4.6]);
    for i in 0..5 {
        s.light(
            DARK,
            Vec3::new(-8.4 + 4.2 * i as f32, 0.9, 9.03),
            Vec2::Y,
            [2.6, 3.5],
            false,
        );
        sash(
            s,
            LIME,
            Vec3::new(-8.4 + 4.2 * i as f32, 5.2, 9.03),
            Vec2::Y,
            [1.3, 1.9],
        );
    }
    s.block(PINK, [0., 0., 6., 6.], TALL, TALL + 8.4);
    s.block(LIME, [0., 0., 6.7, 6.7], TALL + 8., TALL + 8.5);
    s.hipped(ROOF, [0., 0., 7.4, 7.4], [TALL + 8.5, TALL + 11.]);
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(3.03 * v, TALL + 5.), v, [2.2, 2.6], false);
    }
}

/// A coati. It's not looking at you. It's looking at your sandwich.
fn coati(s: &mut Site, p: Vec2) {
    if !s.near() {
        return;
    }
    let c = [128, 92, 66];
    let y = LOW + 0.3;
    s.beam(c, point(p, y), point(p + Vec2::X * 0.5, y), 0.14);
    s.rod(
        c,
        point(p + Vec2::X * 0.5, y + 0.05),
        point(p + Vec2::X * 0.85, y - 0.05),
        0.07,
    );
    s.rod(
        [82, 62, 50],
        point(p, y),
        point(p - Vec2::X * 0.25, y + 0.7),
        0.05,
    );
}
