//! La Compañía in Quito. It took the Jesuits 160 years, and all the inside is gold. `-x` is the front.
use super::*;

const ANDESITE: Colour = [148, 146, 140];
const WALL: Colour = [232, 226, 212];
const GLAZE: Colour = [112, 150, 120];

pub(super) fn compania(s: &mut Site) {
    let phase = s.phase.unwrap_or("front");
    s.block(PAVING, [-44., 0., 12., 34.], 0., 0.63);
    if phase == "first" {
        // Half a church, with the end open and people using it anyway.
        body(s, [WALL, ANDESITE], [-6., 36.], [0., 13.], 9.);
        for i in 0..5 {
            s.beam(
                OAK,
                Vec3::new(-7. - 2. * (i % 2) as f32, 0.6, -10. + 5. * i as f32),
                Vec3::new(-7., 12., -10. + 5. * i as f32),
                0.16,
            );
        }
        s.broken(ANDESITE, [-20., -12., 26., 1.4], 0., 3.);
        s.broken(ANDESITE, [-20., 12., 26., 1.4], 0., 2.6);
        folk(s, &[(-14., 0.), (-15., 3.), (-20., -4.), (-40., 2.)], 0.63);
        return;
    }
    s.block(WALL, [2., 0., 72., 27.], 0., 9.);
    s.block(WALL, [2., 0., 72., 12.4], 8.9, 13.6);
    s.block(tone(WALL, -16), [2., 0., 72.6, 13.], 13.5, 14.);
    let c: Vec<Vec2> = (0..10)
        .map(|i| Vec2::from_angle(PI * i as f32 / 9.))
        .collect();
    for w in c.windows(2) {
        let q = |v: Vec2, x: f32| Vec3::new(x, 13.9 + 3. * v.y, 6. * v.x);
        face(
            s.m.part(GLAZE),
            &[q(w[0], -33.), q(w[0], 38.), q(w[1], 38.), q(w[1], -33.)],
            point(Vec2::new(0., w[0].x + w[1].x), w[0].y + w[1].y),
        );
    }
    dome(s, [WALL, GLAZE], Vec2::new(16., 0.), 5.6, [14., 5.4, 4.6]);
    for i in 0..5 {
        for side in [-1., 1.] {
            s.dome_on(GLAZE, [-22. + 10.6 * i as f32, 9.8 * side], 9., 3.4, 2.4);
        }
    }
    front(s);
    // The bell tower was the tallest thing in Quito, and in Quito that's asking for it.
    let p = Vec2::new(-28., -18.);
    if phase == "front" {
        Tower {
            at: p,
            half: 4.4,
            foot: 24.,
            wall: WALL,
            trim: ANDESITE,
            tiers: &[Tier(3.8, 8., 2), Tier(3., 6.4, 1)],
            bells: true,
            cap: (GLAZE, 5.),
        }
        .build(s);
    } else {
        s.block(WALL, [p.x, p.y, 8.8, 8.8], 0., 13.);
        s.broken(ANDESITE, [p.x, p.y, 8.8, 8.8], 13., 0.8);
    }
    folk(
        s,
        &[
            (-43., 2.),
            (-44., 3.),
            (-46., -7.),
            (-42., 12.),
            (-45., -13.),
        ],
        0.63,
    );
}

/// The front, all grey stone, with six columns twisted like barley sugar.
fn front(s: &mut Site) {
    let x = -34.;
    s.block(ANDESITE, [x, 0., 3., 27.], 0., 13.);
    cornice(s, tone(ANDESITE, 14), [x, 0., 3., 27.], 13.);
    s.block(ANDESITE, [x, 0., 3., 15.], 13.5, 20.4);
    s.block(tone(ANDESITE, 14), [x, 0., 3.6, 15.8], 20.3, 21.);
    s.taper(ANDESITE, [x, 0., 2.6, 9.], 21., 24., [2., 2.]);
    cross(s, Vec2::new(x, 0.), 24., 2.4);
    let f = x - 1.5;
    let out = Vec2::NEG_X;
    s.light(
        tone(ANDESITE, 14),
        Vec3::new(f - 0.04, 0.6, 0.),
        out,
        [4.6, 7.4],
        false,
    );
    s.light(OAK, Vec3::new(f - 0.1, 0.6, 0.), out, [3.2, 6.2], false);
    s.light(
        tone(ANDESITE, 14),
        Vec3::new(f - 0.04, 14.4, 0.),
        out,
        [4.4, 5.2],
        false,
    );
    s.light(PANE, Vec3::new(f - 0.1, 14.8, 0.), out, [3., 4.2], false);
    for side in [-1., 1.] {
        s.light(
            OAK,
            Vec3::new(f - 0.06, 0.6, 9.8 * side),
            out,
            [2.4, 4.4],
            false,
        );
        s.light(
            tone(ANDESITE, 20),
            Vec3::new(f - 0.06, 7.4, 9.8 * side),
            out,
            [2., 3.4],
            false,
        );
        s.figure(tone(ANDESITE, 30), Vec2::new(f - 0.3, 9.8 * side), 7.6, 2.2);
        for z in [3.2, 4.8, 6.4] {
            twist(s, Vec2::new(f - 0.6, z * side), 1.2, 8.6);
        }
        for z in [7.8, 11.8] {
            s.post(
                tone(ANDESITE, 14),
                Vec2::new(f - 0.4, z * side),
                &[(0.6, 0.6), (0.44, 1.2), (0.38, 11.6), (0.66, 12.6)],
                8,
            );
        }
        for z in [3.6, 6.] {
            s.post(
                tone(ANDESITE, 14),
                Vec2::new(f - 0.3, z * side),
                &[(0.4, 13.6), (0.3, 19.6), (0.5, 20.2)],
                8,
            );
        }
        s.taper(ANDESITE, [x, 10. * side, 2.4, 5.], 13.5, 17., [2., 0.8]);
    }
    s.block(tone(ANDESITE, 14), [f - 0.5, 0., 1.4, 15.], 8.6, 9.2);
}

fn twist(s: &mut Site, p: Vec2, lo: f32, hi: f32) {
    let c = tone(ANDESITE, 20);
    s.block(c, [p.x, p.y, 1.1, 1.1], 0., lo);
    let n = s.steps(14, 6, 2);
    for i in 0..n {
        let at = |i: usize| {
            let t = i as f32 / n as f32;
            point(
                p + 0.16 * Vec2::from_angle(4. * PI * t),
                lo + (hi - 0.5 - lo) * t,
            )
        };
        s.beam(c, at(i), at(i + 1), 0.36);
    }
    s.block(c, [p.x, p.y, 1., 1.], hi - 0.5, hi);
}
