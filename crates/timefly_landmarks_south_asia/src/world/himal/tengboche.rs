//! Tengboche, with Everest behind it. `+z` is the front, where the steps come up and the yaks don't.
use super::*;

const STONE: Colour = [164, 152, 136];
const EARTH: Colour = [164, 148, 116];
const SOOT: Colour = [74, 66, 60];

pub(super) fn gompa(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.polygon(TURF, &ring([62., 56.], 3), 0., LOW);
    s.block(EARTH, [0., 2., 50., 56.], 0.2, LOW + 0.08);
    if phase == "burnt" {
        return fallen(s, SOOT);
    }
    // The court, with rooms for the monks all round it, two floors high.
    s.block(STONE, [0., -2., 44., 46.], 0.1, 1.5);
    for x in [-1., 1.] {
        wing(s, [x * 18.5, 2., 7., 32.], 7.6, Vec2::new(-x, 0.));
    }
    wing(s, [-11., 17.6, 13., 7.], 7.6, Vec2::NEG_Y);
    wing(s, [11., 17.6, 13., 7.], 7.6, Vec2::NEG_Y);
    hall(s, phase == "now");
    gate(s);
    // A tall pole with one long flag on it, in the middle of the court.
    s.rod(OAK, Vec3::new(0., 1.4, 8.), Vec3::new(0., 15.4, 8.), 0.16);
    let part = s.m.part([232, 226, 214]);
    let q = [
        Vec3::new(0.2, 15., 8.),
        Vec3::new(1.4, 14.6, 8.),
        Vec3::new(1.4, 5., 8.),
        Vec3::new(0.2, 5., 8.),
    ];
    face(part, &q, Vec3::Z);
    face(part, &[q[3], q[2], q[1], q[0]], Vec3::NEG_Z);
    chorten(s, Vec2::new(-30., 38.), LOW, 7.4);
    // Monks dance in here once a year, in masks with too many teeth.
    folk(
        s,
        &[(-6., 4.), (-2., 1.), (4., 2.), (7., 6.), (-8., 9.)],
        1.5,
    );
    if phase == "now" {
        for (a, b) in [(-30., -22.), (-30., 24.)] {
            flags(s, Vec3::new(a, 6.6, 38.), Vec3::new(b, 7.8, 21.5));
        }
        lodge(s, Vec2::new(-42., 12.), [92, 140, 164]);
        lodge(s, Vec2::new(44., 16.), [92, 146, 110]);
        for (i, (x, z)) in [(20., 38.), (25., 41.), (31., 37.), (36., 42.)]
            .into_iter()
            .enumerate()
        {
            yak(s, Vec2::new(x, z), 0.4 * i as f32);
        }
        for (i, x) in [-10., -4., 2., 8.].into_iter().enumerate() {
            s.placed(Vec2::new(x, 44.), 0., |s| {
                let c = [
                    [232, 164, 58],
                    [206, 84, 60],
                    [232, 164, 58],
                    [84, 128, 170],
                ][i];
                s.post(
                    c,
                    Vec2::ZERO,
                    &[(1.7, LOW - 0.1), (1.3, LOW + 0.9), (0., LOW + 1.4)],
                    s.steps(9, 7, 5),
                );
            });
        }
        folk(s, &[(-12., 38.), (0., 40.), (16., 36.), (22., 36.)], LOW);
    }
}

/// A wing of small rooms, with its windows on the side that's `out`.
fn wing(s: &mut Site, [x, z, l, w]: [f32; 4], top: f32, out: Vec2) {
    s.taper(LIME, [x, z, l, w], 0.4, top, [l - 0.7, w - 0.7]);
    s.block(MAROON, [x, z, l - 0.3, w - 0.3], top - 1., top);
    s.block([112, 104, 96], [x, z, l + 0.8, w + 0.8], top, top + 0.35);
    let long = if out.x == 0. { l } else { w };
    let deep = if out.x == 0. { w } else { l };
    let n = (long / if s.near() { 3.2 } else { 6.4 }) as usize;
    for i in 0..n {
        let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
        for y in [2., 4.7] {
            for side in [1., -1.] {
                let at = Vec2::new(x, z) + 0.5 * deep * side * out + u * out.perp();
                window(s, point(at, y), side * out, [1.2, 1.4]);
            }
        }
    }
}

/// The prayer hall: three boxes, each a bit smaller, and a Buddha in it so big that he comes up through a
/// hole in the floor.
fn hall(s: &mut Site, new: bool) {
    let z = -14.;
    let tiers: [([f32; 2], f32, f32); 3] = [
        ([27., 19.], 1., 8.4),
        ([21., 14.], 8.4, 13.4),
        ([10., 8.], 13.4, 17.2),
    ];
    for (k, &([l, w], lo, hi)) in tiers.iter().enumerate() {
        let c = if new && k > 0 { MAROON } else { LIME };
        s.taper(c, [0., z, l, w], lo, hi, [l - 0.8, w - 0.8]);
        s.block(MAROON, [0., z, l - 0.3, w - 0.3], hi - 1.3, hi);
        for x in [-0.38, -0.13, 0.13, 0.38] {
            let foot = lo + 1.6;
            window(
                s,
                Vec3::new(x * l, foot, z + 0.5 * w - 0.06),
                Vec2::Y,
                [1.7, (hi - lo - 3.6).min(2.6)],
            );
        }
        let roof = if new { [176, 132, 62] } else { [120, 112, 102] };
        s.block(roof, [0., z, l + 1.8, w + 1.8], hi, hi + 0.5);
    }
    s.hipped(
        if new { GOLD } else { [120, 112, 102] },
        [0., z, 12.4, 10.4],
        [17.7, 20.],
    );
    s.post(
        GOLD,
        Vec2::new(0., z),
        &[(0.9, 19.8), (1., 20.6), (0.3, 21.2), (0., 22.4)],
        s.steps(10, 7, 5),
    );
    // A porch on red posts, and two deer with a wheel between them over it.
    s.block(STONE, [0., -2., 14., 6.], 1., 2.2);
    for x in [-6., -2., 2., 6.] {
        s.block(MAROON, [x, 0., 0.5, 0.5], 2.1, 6.4);
    }
    s.block(MAROON, [0., -1.6, 14., 6.], 6.3, 7.1);
    pane(
        s,
        [186, 92, 48],
        Vec3::new(0., 2.2, -4.4),
        Vec2::Y,
        [3.4, 3.6],
    );
    s.beam(GOLD, Vec3::new(0., 8.1, 1.), Vec3::new(0., 8.1, 1.2), 0.8);
    for x in [-1.8, 1.8] {
        s.boulder(GOLD, Vec2::new(x, 1.1), 7.2, 0.6);
    }
}

/// The gate at the front, in the middle, at the top of the steps.
fn gate(s: &mut Site) {
    for x in [-3., 3.] {
        s.block(LIME, [x, 18., 2.4, 5.], 0.4, 6.6);
    }
    s.block(MAROON, [0., 18., 8.4, 5.], 5.4, 7.4);
    s.hipped([176, 132, 62], [0., 18., 10.4, 7.4], [7.4, 9.6]);
    for i in 0..5 {
        let t = i as f32;
        s.block(STONE, [0., 22.6 + 0.8 * t, 6., 0.9], 0.2, 1.5 - 0.17 * t);
    }
}

/// What was left after the fire of 1989.
fn fallen(s: &mut Site, c: Colour) {
    s.block(tone(c, -20), [0., -2., 44., 46.], 0.1, 1.3);
    s.rooms_broken(c, [0., -14., 27., 19.], 1.1, 5.6);
    for (x, l, z, w) in [
        (-18.5, 7., 2., 32.),
        (18.5, 7., 2., 32.),
        (-11., 13., 17.6, 7.),
        (11., 13., 17.6, 7.),
    ] {
        s.rooms_broken(tone(c, 8), [x, z, l, w], 0.9, 3.4);
    }
    // One corner stayed up, to show how high it had been.
    s.block(c, [-12.6, -22.6, 2.4, 2.4], 1., 9.4);
    for i in 0..s.steps(34, 18, 7) {
        s.boulder(
            tone(c, 12 * (i as i32 % 3) - 14),
            Vec2::new(-20. + 40. * odd(i), -23. + 42. * odd(i + 50)),
            1.2,
            0.6 + 1.3 * odd(i + 90),
        );
    }
    for i in 0..7 {
        let p = Vec2::new(-10. + 20. * odd(i + 20), -20. + 13. * odd(i + 30));
        let v = Vec2::from_angle(TAU * odd(i + 40)) * 3.;
        s.rod(tone(OAK, -30), point(p - v, 1.6), point(p + v, 3.4), 0.2);
    }
    chorten(s, Vec2::new(-30., 38.), LOW, 7.4);
    folk(s, &[(-26., 30.), (-23., 32.), (4., 30.), (8., 31.)], LOW);
}

fn lodge(s: &mut Site, p: Vec2, roof: Colour) {
    s.block(STONE, [p.x, p.y, 8., 17.], 0.2, 5.6);
    s.ridged(roof, [p.x, p.y, 9.4, 18.4], 5.5, 2.);
    for i in 0..4 {
        let z = p.y - 6. + 4. * i as f32;
        for (x, out) in [(p.x + 4., Vec2::X), (p.x - 4., Vec2::NEG_X)] {
            for y in [1.4, 3.7] {
                window(s, Vec3::new(x, y, z), out, [1.3, 1.1]);
            }
        }
    }
}

/// A yak. Under the hair there is, they say, a yak.
fn yak(s: &mut Site, p: Vec2, turn: f32) {
    if !s.near() {
        return;
    }
    let c = [54, 46, 44];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.9, 0.9], LOW + 0.35, LOW + 1.45);
        s.boulder(c, Vec2::new(0.5, 0.), LOW + 1.3, 0.5);
        for (x, z) in [(-0.7, -0.3), (0.7, -0.3), (0.7, 0.3), (-0.7, 0.3)] {
            s.block(c, [x, z, 0.24, 0.24], LOW - 0.1, LOW + 0.5);
        }
        s.block(c, [1.25, 0., 0.6, 0.5], LOW + 0.7, LOW + 1.3);
        for z in [-1., 1.] {
            s.rod(
                LIME,
                Vec3::new(1.2, LOW + 1.3, 0.2 * z),
                Vec3::new(1.3, LOW + 1.75, 0.5 * z),
                0.05,
            );
        }
        // Somebody else's luggage.
        for z in [-0.65, 0.65] {
            s.block([206, 92, 62], [-0.2, z, 0.9, 0.4], LOW + 0.7, LOW + 1.5);
        }
    });
}
