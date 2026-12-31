//! Willemstad: a row of Dutch houses that somebody coloured in, and a bridge that floats. `-x` is over the
//! water in Otrobanda, `+x` is the quay on the Punda side and `+z` is the open sea.
use super::*;

pub(super) fn harbour(s: &mut Site) {
    let phase = s.phase.unwrap_or("lights");
    s.block(PAVING, [118., -62., 72., 176.], -3., 1.6);
    s.block(PAVING, [-94., -20., 22., 60.], -3., 1.6);
    let painted = phase != "white";
    row(s, painted);
    let bridge = matches!(phase, "bridge" | "lights");
    if bridge {
        pontoons(s, phase == "lights");
    } else {
        for (x, z, a) in [(40., -14., 0.2), (-20., 8., 2.9), (4., -34., 1.2)] {
            s.placed(Vec2::new(x, z), a, |s| {
                dockyard::boat(s, 9., -0.3);
                s.beam(OAK, Vec3::new(0., 0.4, 0.), Vec3::new(0., 7., 0.), 0.1);
                s.block(LIME, [1.6, 0., 3., 0.07], 1.6, 6.2);
            });
        }
    }
    let people: &[(f32, f32)] = &[
        (90., -20.),
        (92., -40.),
        (93., -41.),
        (89., -66.),
        (94., -88.),
        (90., 6.),
        (91., 8.),
        (96., 14.),
        (-90., -10.),
        (-92., 2.),
        (92., -120.),
    ];
    folk(s, people, 1.6);
}

/// The Handelskade. First they were all white, till the governor said the glare gave people headaches. He'd
/// got shares in the paint shop.
fn row(s: &mut Site, painted: bool) {
    const PAINT: [Colour; 9] = [
        [238, 196, 84],
        [84, 138, 182],
        [206, 98, 74],
        [120, 168, 120],
        [232, 160, 96],
        [150, 190, 206],
        [214, 128, 134],
        [236, 214, 140],
        [108, 148, 140],
    ];
    let widths = [11., 9., 12., 8., 13., 9., 10., 14., 9., 11., 10.];
    let mut z = -23.;
    for (i, w) in widths.into_iter().enumerate() {
        let c = if painted {
            PAINT[(5 * i) % 9]
        } else {
            [240, 238, 228]
        };
        let tall = [10.4, 8.6, 11.6, 9.6][i % 4];
        let deep = if i == 0 { 27. } else { 22. };
        gabled(
            s,
            c,
            [101. + 0.5 * deep, z - 0.5 * w, deep, w - 0.3],
            tall,
            i % 3,
        );
        z -= w;
    }
}

/// One merchant's house, with its curly gable to the water.
fn gabled(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], tall: f32, kind: usize) {
    const TRIM: Colour = [246, 244, 236];
    s.block(c, [x, z, l, w], 1.5, 1.6 + tall);
    let rise = 0.52 * w;
    s.ridged([190, 88, 62], [x + 0.4, z, l - 0.8, w], 1.5 + tall, rise);
    let front = x - 0.5 * l;
    // The gable, wider at the bottom and with a bump on each step.
    let steps: &[(f32, f32)] = match kind {
        0 => &[(1., 0.24), (0.76, 0.52), (0.5, 0.82), (0.3, 1.2)],
        1 => &[(1., 0.16), (0.62, 0.7), (0.38, 1.12)],
        _ => &[(1., 0.3), (0.7, 0.74), (0.42, 1.16)],
    };
    let mut lo = 1.6 + tall;
    for &(k, h) in steps {
        let hi = 1.6 + tall + h * rise;
        s.block(c, [front + 0.3, z, 0.6, k * w], lo - 0.1, hi);
        s.block(
            TRIM,
            [front + 0.3, z, 0.8, k * w + 0.3],
            hi - 0.1,
            hi + 0.18,
        );
        if s.near() {
            for side in [-1., 1.] {
                s.medal(
                    TRIM,
                    Vec3::new(front - 0.03, hi + 0.2, z + 0.5 * k * w * side - 0.5 * side),
                    Vec2::NEG_X,
                    0.55,
                );
            }
        }
        lo = hi;
    }
    s.medal(
        TRIM,
        Vec3::new(front - 0.04, lo - 0.5, z),
        Vec2::NEG_X,
        0.18 * w,
    );
    let n = (w / 2.7) as usize;
    let floors = (tall / 3.4) as usize;
    for k in 0..floors {
        let y = 1.9 + 3.5 * k as f32;
        for i in 0..n {
            let q = z + (i as f32 - 0.5 * (n as f32 - 1.)) * (w - 1.) / n as f32;
            pane(
                s,
                TRIM,
                Vec3::new(front - 0.03, y, q),
                Vec2::NEG_X,
                [1.7, 2.7],
            );
            pane(
                s,
                if k == 0 { OAK } else { [66, 104, 92] },
                Vec3::new(front - 0.09, y + 0.1, q),
                Vec2::NEG_X,
                [1.2, 2.3],
            );
        }
    }
    s.medal(
        PANE,
        Vec3::new(front - 0.05, 1.7 + tall, z),
        Vec2::NEG_X,
        0.8,
    );
}

/// Sixteen boats with a road on. One end's on a hinge, and there's an engine on the other end, so when a ship
/// comes the whole bridge gets out of the way.
fn pontoons(s: &mut Site, lights: bool) {
    let n = 15;
    for i in 0..n {
        let x = -76. + 152. * i as f32 / (n - 1) as f32;
        let hull: Vec<Vec2> = [
            (-2., -7.),
            (0., -9.6),
            (2., -7.),
            (2., 7.),
            (0., 9.6),
            (-2., 7.),
        ]
        .map(|(a, b)| Vec2::new(x + a, b))
        .to_vec();
        s.polygon([92, 98, 100], &hull, -0.8, 1.);
    }
    s.block([166, 138, 104], [0., 0., 167., 9.8], 1., 1.62);
    for side in [-1., 1.] {
        s.beam(
            LIME,
            Vec3::new(-83., 2.7, 4.7 * side),
            Vec3::new(83., 2.7, 4.7 * side),
            0.07,
        );
        for i in 0..=s.steps(42, 20, 8) {
            let x = -83. + 166. * i as f32 / s.steps(42, 20, 8) as f32;
            s.rod(
                LIME,
                Vec3::new(x, 1.5, 4.7 * side),
                Vec3::new(x, 2.7, 4.7 * side),
                0.05,
            );
        }
    }
    s.block(LIME, [78., 3.2, 3., 2.6], 1.5, 4.2);
    s.hipped([190, 88, 62], [78., 3.2, 3.8, 3.4], [4.1, 5.2]);
    if lights {
        for i in 0..8 {
            let x = -70. + 20. * i as f32;
            let k = s.steps(10, 6, 4);
            let at = |j: usize| {
                let t = PI * j as f32 / k as f32;
                Vec3::new(x, 1.6 + 7.2 * t.sin(), -4.8 * t.cos())
            };
            for j in 0..k {
                s.rod(LIME, at(j), at(j + 1), 0.13);
                s.boulder([255, 226, 150], Vec2::new(x, at(j).z), at(j).y - 0.2, 0.26);
            }
        }
        folk(
            s,
            &[
                (-40., 1.),
                (-38., 2.),
                (-10., -1.),
                (14., 1.),
                (40., 0.),
                (60., -2.),
            ],
            1.62,
        );
    } else {
        folk(s, &[(-40., 1.), (14., 1.), (50., 0.)], 1.62);
    }
}
