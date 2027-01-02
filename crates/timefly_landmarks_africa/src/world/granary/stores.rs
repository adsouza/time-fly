//! A cupboard, a mosque with lots of hats on, and a church that's in the wrong place and doesn't mind.
use super::*;

/// Qasr al-Haj. It's a round building that's all cupboards. Everybody in the village has got one, and nobody's allowed
/// to look in anybody else's.
pub(super) fn haj(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [64., 58.];
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.06) * ease(19., 30., p.length());
    ground(s, half, [60, 54], high, |p, _, _| {
        if p.length() < 24. {
            return [206, 166, 118];
        }
        sandy(p)
    });
    let y = LOW + 0.5;
    let c: Colour = [204, 166, 122];
    let top = y + 8.3;
    let n = s.steps(28, 28, 14);
    let turn = TAU / n as f32;
    // The gate's at the front, so there's no cupboards there.
    for i in 0..n {
        let a = 0.5 * PI + turn * i as f32;
        let v = Vec2::from_angle(a);
        let deep = 5.;
        let p = v * (18. - 0.5 * deep);
        let wide = 2. * 18. * (0.5 * turn).tan() + 0.06;
        let gate = i == 0;
        let worn = if now { 0.5 * odd(i + 5) } else { 0. };
        s.placed(p, a - 0.5 * PI, |s| {
            let lo = if gate { y + 3.1 } else { y - 1. };
            s.block(
                tone(c, (i % 3) as i32 * 3),
                [0., 0., wide, deep],
                lo,
                top - worn,
            );
            if gate {
                for x in [-1., 1.] {
                    let side = [x * 0.37 * wide, 0., 0.26 * wide, deep];
                    s.block(tone(c, 4), side, y - 1., y + 3.2);
                }
            } else {
                cupboards(s, c, y, [wide, deep], [i, n]);
            }
        });
    }
    // The gate sticks out a bit, so you know where to be let in.
    s.block(tone(c, 9), [-3.2, 18.4, 2.2, 2.4], y - 1., y + 5.4);
    s.block(tone(c, 9), [3.2, 18.4, 2.2, 2.4], y - 1., y + 5.4);
    s.block(tone(c, 9), [0., 18.4, 4.4, 2.4], y + 3.1, y + 5.4);
    for i in 0..9 {
        let p = Vec2::from_angle(2.4 * i as f32) * (6. + 2. * odd(i));
        // That's a jar for oil. You could have a bath in it. You'd never get it off.
        let q = Vec2::new(p.x, p.y);
        if !now || i < 3 {
            let r = 0.5 + 0.1 * odd(i);
            s.post(
                [186, 116, 82],
                q,
                &[(0.6 * r, y - 0.1), (r, y + 0.5), (0.5 * r, y + 1.1)],
                9,
            );
        }
    }
    if now {
        folk(s, &[(1., 3.), (2.6, 2.), (0., 26.)], y);
    } else {
        for i in 0..4 {
            let p = Vec2::new(-16. + 4. * i as f32, 29. + 2. * odd(i));
            camel(s, p, 0.4 * i as f32, high(p));
        }
        folk(
            s,
            &[(1., 3.), (3., 2.), (-2., -4.), (0., 24.), (-9., 27.)],
            y,
        );
    }
    for i in 0..s.steps(18, 14, 7) {
        let p = Vec2::from_angle(0.35 * i as f32) * Vec2::new(46., 41.) * (0.92 + 0.14 * odd(i));
        if p.y > 24. && p.x.abs() < 14. {
            continue;
        }
        bush(s, p, high(p), 3. + 1.5 * odd(i), i);
    }
}

/// Four cupboards, one on top of the other, and some sticks to climb up by. Granny doesn't get the top one.
fn cupboards(s: &mut Site, c: Colour, y: f32, [wide, deep]: [f32; 2], [i, n]: [usize; 2]) {
    if !s.near() {
        return;
    }
    let inside = -0.5 * deep - 0.04;
    let narrow = wide * (13. / 18.);
    for f in 0..4 {
        let lo = y + 0.25 + 2. * f as f32;
        let x = 0.1 * narrow * (odd(i * 4 + f) - 0.5);
        s.block(
            tone(c, 12),
            [x, inside, 0.52 * narrow, 0.1],
            lo - 0.14,
            lo + 1.45,
        );
        let shut = odd(i * 3 + f + n) < 0.4;
        let door: Colour = if shut { [132, 98, 68] } else { DARK };
        s.block(door, [x, inside - 0.04, 0.36 * narrow, 0.1], lo, lo + 1.3);
        if f > 0 {
            let p = Vec3::new(x + 0.3 * narrow, lo - 0.2, inside + 0.2);
            s.rod(OAK, p, p - Vec3::Z * 0.9, 0.06);
        }
    }
    let out = 0.5 * deep + 0.03;
    for f in 1..4 {
        let lo = y + 1.3 + 2. * f as f32;
        s.block(DARK, [0., out, 0.24, 0.08], lo, lo + 0.4);
    }
}

/// The old mosque at Awjila. It's got twenty-one pointy hats on, and it's so the hot goes up in the hats and leaves
/// everybody else alone.
pub(super) fn awjila(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [62., 56.];
    let high = |p: Vec2| LOW + 0.4 + 0.5 * slow(p, 0.05) * ease(22., 32., p.x.abs().max(p.y.abs()));
    ground(s, half, [56, 50], high, |p, _, _| sandy(p));
    let y = LOW + 0.4;
    let c: Colour = if now {
        [222, 190, 146]
    } else {
        [206, 168, 122]
    };
    let (l, w) = (28.5, 25.1);
    // A wall all round, for keeping the sand out. It does its best.
    for side in [-1., 1.] {
        s.block(tone(c, -6), [0., side * 17.3, 38.2, 0.5], y - 0.8, y + 1.5);
        let gap = if side > 0. { 7. } else { 0. };
        s.block(
            tone(c, -6),
            [side * 18.9, -0.5 * gap, 0.5, 34.1 - gap],
            y - 0.8,
            y + 1.5,
        );
    }
    let roof = y + 3.4;
    s.block(c, [0., 0., l, w], y - 1., roof);
    for side in [-1., 1.] {
        s.block(
            tone(c, 6),
            [0., side * (0.5 * w - 0.2), l, 0.4],
            roof - 0.1,
            roof + 0.5,
        );
        let short = [side * (0.5 * l - 0.2), 0., 0.4, w - 0.8];
        s.block(tone(c, 6), short, roof - 0.1, roof + 0.5);
    }
    for i in 0..21 {
        let (row, k) = (i / 6, i % 6);
        let x = 11. - 4.7 * row as f32;
        let z = -9.8 + 3.95 * k as f32;
        let h = 2.5 + 0.9 * odd(i);
        let r = 1.72;
        s.post(
            tone(c, 9 - (i % 3) as i32 * 4),
            Vec2::new(x, z),
            &[
                (r, roof - 0.1),
                (0.86 * r, roof + 0.36 * h),
                (0.5 * r, roof + 0.74 * h),
                (0., roof + h),
            ],
            s.steps(14, 10, 7),
        );
        if s.near() {
            let at = Vec2::new(x + 0.84 * r, z);
            s.block(DARK, [at.x, at.y, 0.3, 0.26], roof + 0.5, roof + 0.85);
        }
    }
    // The tall bit, for shouting from. It isn't very tall. It isn't a very big village.
    s.taper(c, [13., 11.4, 2.6, 2.4], roof - 0.1, roof + 3.7, [1.9, 1.8]);
    s.block(tone(c, 8), [13., 11.4, 2.3, 2.2], roof + 3.6, roof + 3.9);
    s.block(DARK, [14.1, 11.4, 0.2, 0.7], roof + 1.8, roof + 3.);
    s.block([126, 92, 62], [-6., 12.58, 1.2, 0.1], y - 0.1, y + 2.);
    for z in [-3., 7.] {
        s.block([126, 92, 62], [14.28, z, 0.1, 1.2], y - 0.1, y + 2.);
    }
    if s.near() {
        for z in 0..5 {
            s.block(
                DARK,
                [14.28, -9. + 4. * z as f32, 0.08, 0.4],
                y + 2.3,
                y + 2.8,
            );
        }
    }
    for i in 0..s.steps(24, 18, 9) {
        let p = Vec2::from_angle(0.2618 * i as f32) * Vec2::new(44., 39.) * (0.9 + 0.2 * odd(i));
        if p.x > 20. && p.y.abs() < 14. {
            continue;
        }
        palm(s, p, high(p), 7. + 2. * odd(i));
    }
    let mut people = vec![(22., 2.), (23., 4.), (21.5, 7.)];
    if !now {
        people.extend([(25., -3.), (26., -4.), (16.6, 8.)]);
        for i in 0..3 {
            let p = Vec2::new(28. + 3. * i as f32, -10. + 4. * i as f32);
            camel(s, p, 1.2 + 0.3 * i as f32, high(p));
        }
    }
    folk(s, &people, y);
}

/// Lady Mary's Square. The bank was so big they had to knock the square a bit wider so you could see all of it. And in
/// the corner there's a church, and it's an art shop.
pub(super) fn mariam(s: &mut Site) {
    let now = s.phase == Some("now");
    let y = LOW;
    let c: Colour = if now {
        [236, 216, 176]
    } else {
        [226, 202, 162]
    };
    // The square's the other side of the steps.
    s.block([196, 184, 166], [0., 17., 30., 22.], -0.5, y);
    let (l, w) = (17., 26.);
    s.block(c, [0., -8., l, w], -1., y + 11.);
    s.taper(
        TILES,
        [0., -8., l + 0.8, w - 0.4],
        y + 11.,
        y + 14.3,
        [0.3, w - 0.6],
    );
    for x in [-6.9, 6.9] {
        s.block(tone(c, -6), [x * 1.62, -8., 5.4, w - 2.], -1., y + 6.5);
        s.block(TILES, [x * 1.62, -8., 5.8, w - 1.6], y + 6.4, y + 6.8);
    }
    let front = 5.;
    // The front: flat posts that aren't holding anything up, and a pointy hat.
    for x in [-7.8, -3.4, 3.4, 7.8] {
        s.block(tone(c, 12), [x, front + 0.2, 1.1, 0.5], y - 0.5, y + 10.);
    }
    s.block(
        tone(c, 14),
        [0., front + 0.2, l + 0.8, 0.8],
        y + 9.9,
        y + 11.1,
    );
    let gable = [Vec2::new(-8.7, 0.), Vec2::new(8.7, 0.), Vec2::new(0., 3.6)];
    s.crest(
        tone(c, 6),
        Vec3::new(0., y + 11., front + 0.3),
        Vec2::Y,
        &gable,
        0.9,
    );
    s.block([122, 86, 62], [0., front + 0.05, 2.6, 0.2], y, y + 4.2);
    let round = Vec3::new(0., y + 7.2, front + 0.06);
    let eye: Vec<Vec2> = (0..12)
        .map(|i| 1.3 * Vec2::from_angle(TAU * i as f32 / 12.))
        .collect();
    s.crest([92, 112, 132], round, Vec2::Y, &eye, 0.2);
    for i in 0..3 {
        let i = i as f32;
        s.block(
            [206, 196, 180],
            [0., front + 1. + 0.5 * i, 8. + i, 1. + i],
            y - 0.3,
            y + 0.5 - 0.15 * i,
        );
    }
    // And the bell.
    let t = Vec2::new(-10.4, -17.);
    s.block(c, [t.x, t.y, 4.4, 4.4], -1., y + 17.);
    for (lo, out) in [(9., 0.5), (16.8, 0.8)] {
        s.block(
            tone(c, 12),
            [t.x, t.y, 4.4 + out, 4.4 + out],
            y + lo,
            y + lo + 0.5,
        );
    }
    for (dx, dz) in [(-1.6, -1.6), (1.6, -1.6), (-1.6, 1.6), (1.6, 1.6)] {
        s.block(c, [t.x + dx, t.y + dz, 1.2, 1.2], y + 17.2, y + 21.);
    }
    s.post(
        [156, 122, 72],
        t,
        &[(0.9, y + 18.6), (0.6, y + 19.6), (0.1, y + 20.2)],
        10,
    );
    s.block(tone(c, 12), [t.x, t.y, 5., 5.], y + 20.9, y + 21.5);
    s.taper(TILES, [t.x, t.y, 4.6, 4.6], y + 21.4, y + 25., [0.3, 0.3]);
    s.block(OAK, [t.x, t.y, 0.14, 0.14], y + 24.8, y + 26.6);
    s.block(OAK, [t.x, t.y, 0.9, 0.14], y + 25.7, y + 25.86);
    if s.near() {
        for i in 0..4 {
            let z = -17. + 6. * i as f32;
            for side in [-1., 1.] {
                s.block([92, 112, 132], [side * 8.53, z, 0.1, 1.5], y + 7.6, y + 10.);
            }
        }
    }
    // Every corner's got a Roman post in it. They had them lying about.
    for x in [-14., 14.] {
        let p = Vec2::new(x, 26.6);
        s.post([222, 214, 200], p, &[(0.34, y - 0.3), (0.28, y + 3.2)], 10);
        s.block([226, 218, 204], [p.x, p.y, 0.8, 0.8], y + 3.1, y + 3.5);
    }
    if now {
        for i in 0..4 {
            let p = Vec2::new(-9. + 6. * i as f32, 20.);
            s.post([92, 66, 48], p, &[(0.5, y - 0.1), (0.5, y + 0.75)], 8);
            folk(s, &[(p.x + 1.1, p.y), (p.x - 1.1, p.y + 0.2)], y);
        }
    } else {
        let all = [
            (0., 10.),
            (1.4, 10.6),
            (-6., 18.),
            (-5., 19.),
            (7., 16.),
            (9., 22.),
        ];
        folk(s, &all, y);
    }
    for x in [-8., 8.] {
        let p = Vec2::new(x, 12.);
        s.post([62, 62, 60], p, &[(0.1, y - 0.2), (0.07, y + 3.4)], 6);
        let glass = [(0.2, y + 3.3), (0.28, y + 3.8), (0., y + 4.)];
        s.post([242, 226, 172], p, &glass, 6);
    }
}

const TILES: Colour = [186, 104, 78];
