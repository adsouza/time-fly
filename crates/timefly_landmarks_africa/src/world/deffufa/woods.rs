//! Two places in the trees in Cameroon. One of them's for walking in and one of them's for being quiet in.
use super::*;

/// Korup. You go over the bridge, and it wobbles, and then it's the same wood it's been since before there was anybody. `+z` is downstream.
pub(super) fn korup(s: &mut Site) {
    let half = [118., 104.];
    let wet = |p: Vec2| (p.x - 7. * (0.03 * p.y).sin()).abs();
    let high =
        |p: Vec2| LOW + 9. * ease(21., 36., wet(p)) + 0.8 * slow(p, 0.05) * ease(30., 50., wet(p));
    ground(s, half, [104, 92], high, |p, y, steep| {
        if y < LOW + 0.3 {
            return mix([82, 104, 84], [104, 124, 98], 0.5 + 0.8 * slow(p, 0.05));
        }
        mix([82, 112, 56], [132, 96, 66], ease(0.3, 0.8, steep))
    });
    for i in 0..s.steps(18, 12, 0) {
        let p = Vec2::new(-18. + 36. * odd(i), -90. + 180. * odd(i + 40));
        s.boulder([92, 88, 84], p, LOW - 0.6, 1. + odd(i + 7));
    }
    let now = s.phase == Some("now");
    if now {
        bridge(s);
    }
    for (i, (x, z)) in [(44., 12.), (46., 15.), (49., 11.), (43., 17.), (52., 14.)]
        .into_iter()
        .enumerate()
    {
        // A drill. It's a monkey with a very serious face at one end and a very cheerful bottom at the other.
        let p = Vec2::new(x, z);
        drill(s, p, 2.6 + 0.5 * odd(i), high(p));
    }
    for i in 0..3 {
        let p = Vec2::new(-46. - 7. * i as f32, 24. + 6. * odd(i));
        elephant(s, p, 0.3, high(p), [1., 0.85, 0.5][i]);
    }
    if now {
        folk(s, &[(-4., 0.), (0., 0.), (4., 0.)], LOW + 8.8);
        folk(s, &[(36., 2.), (38., 0.)], high(Vec2::new(37., 1.)));
    }
    super::super::congo::forest(s, half, 230, high, |p| {
        wet(p) < 33.
            || p.y.abs() < 7.
            || p.distance(Vec2::new(47., 14.)) < 12.
            || p.distance(Vec2::new(-53., 26.)) < 15.
    });
}

/// It's planks, and wire, and being brave.
fn bridge(s: &mut Site) {
    let sag = |x: f32| LOW + 8.8 + 1.6 * (x / 36.).powi(2);
    let wire: Colour = [146, 142, 136];
    for d in [-1., 1.] {
        for z in [-1.1, 1.1] {
            s.block(OAK, [37. * d, z, 0.5, 0.5], LOW + 7., LOW + 15.);
        }
        s.block(OAK, [37. * d, 0., 0.5, 2.8], LOW + 14.4, LOW + 14.9);
    }
    let n = s.steps(24, 12, 8);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| -37. + 74. * k as f32 / n as f32);
        s.beam(
            [142, 112, 78],
            Vec3::new(a, sag(a), 0.),
            Vec3::new(b, sag(b), 0.),
            0.16,
        );
        for z in [-0.4, 0.4] {
            s.beam(
                [142, 112, 78],
                Vec3::new(a, sag(a), z),
                Vec3::new(b, sag(b), z),
                0.16,
            );
        }
        for z in [-1., 1.] {
            let rope = |x: f32| LOW + 10.4 + 4.2 * (x / 36.).powi(2);
            s.rod(
                wire,
                Vec3::new(a, rope(a), z),
                Vec3::new(b, rope(b), z),
                0.06,
            );
            s.rod(
                wire,
                Vec3::new(a, rope(a), z),
                Vec3::new(a, sag(a), 0.5 * z),
                0.04,
            );
        }
    }
}

/// One drill, sitting down, thinking about fruit.
fn drill(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let fur: Colour = [96, 86, 66];
        s.boulder(fur, Vec2::ZERO, lo + 0.1, 0.5);
        s.boulder(fur, Vec2::new(0.4, 0.), lo + 0.56, 0.28);
        s.block([42, 38, 38], [0.68, 0., 0.3, 0.26], lo + 0.6, lo + 0.84);
        s.block(
            [206, 102, 146],
            [-0.5, 0., 0.14, 0.34],
            lo + 0.14,
            lo + 0.44,
        );
        for z in [-0.2, 0.2] {
            s.rod(
                fur,
                Vec3::new(0.34, lo + 0.5, z),
                Vec3::new(0.44, lo, z),
                0.09,
            );
        }
    });
}

/// Bimbia. People were kept here and then they were put on ships. It's a quiet one. The sea's at `+z`.
pub(super) fn bimbia(s: &mut Site) {
    let half = [116., 124.];
    let shore = |p: Vec2| p.y - 34. - 6. * (0.05 * p.x).sin();
    let isle = |p: Vec2| ((p - Vec2::new(30., 96.)) / Vec2::new(26., 17.)).length();
    let high = |p: Vec2| {
        let land = 1.2 * ease(3., -4., shore(p)) + 7. * ease(-10., -48., shore(p));
        LOW + land.max(4.6 * ease(1.05, 0.7, isle(p)))
            + 0.4 * slow(p, 0.05) * ease(0., -20., shore(p))
    };
    ground(s, half, [104, 110], high, |p, y, _| {
        if y < LOW + 0.3 {
            return mix([82, 132, 126], [62, 112, 118], ease(0., 50., shore(p)));
        }
        if shore(p) > -7. && shore(p) < 6. {
            return [112, 98, 84];
        }
        mix([92, 128, 62], [112, 142, 72], 0.5 + 0.8 * slow(p, 0.05))
    });
    let brick: Colour = [156, 112, 88];
    let yard = [-8., -26., 44., 26.];
    for (i, side) in sides(yard).into_iter().enumerate() {
        let y = high(side[0].lerp(side[1], 0.5));
        crumbly(s, tone(brick, -10), side, 0.9, [y, 2.6], i * 11 + 2);
    }
    for i in 0..12 {
        let p = Vec2::new(-26. + 7.2 * (i % 6) as f32, if i < 6 { -33. } else { -19. });
        let y = high(p);
        s.block(
            tone(brick, (i % 3) as i32 * 6),
            [p.x, p.y, 1.1, 1.1],
            y - 0.6,
            y + 1.6 + 1.8 * odd(i),
        );
    }
    // Some steps, and a little bridge, so you can come and see. Nobody's mended the rest. I think that's right.
    for k in 0..14 {
        let z = 26. - 3. * k as f32;
        let p = Vec2::new(-44., z);
        let y = high(p);
        s.block([196, 190, 180], [p.x, z, 3., 3.1], y - 0.6, y + 0.3);
    }
    s.block([166, 132, 92], [-44., 34., 2.6, 16.], LOW + 1.3, LOW + 1.6);
    for z in [28., 34., 40.] {
        for d in [-1.2, 1.2] {
            s.block(OAK, [-44. + d, z, 0.2, 0.2], LOW - 0.6, LOW + 2.6);
        }
    }
    let gun = Vec2::new(8., 20.);
    let y = high(gun);
    s.block([112, 98, 84], [gun.x, gun.y, 1.6, 2.2], y - 0.4, y + 0.6);
    s.rod(
        [62, 60, 62],
        Vec3::new(gun.x, y + 0.8, gun.y - 1.4),
        Vec3::new(gun.x, y + 1., gun.y + 1.5),
        0.24,
    );
    folk(
        s,
        &[(-40., 10.), (-38., 11.), (-37., 9.), (4., 18.)],
        high(Vec2::new(-39., 10.)),
    );
    super::super::congo::forest(s, half, 170, high, |p| {
        (shore(p) > -9. && isle(p) > 0.72) || p.x.abs() < 50. && (-44. ..30.).contains(&p.y)
    });
}
