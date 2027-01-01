//! Up at the top, and two places that only feel like it.
use super::*;

/// Something large with four legs. `c` is all of it, and `[l, w, h]` is its middle, held up on `leg`.
fn beast(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, [l, w, h]: [f32; 3], leg: f32) {
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., l, w],
            lo + leg,
            lo + leg + h,
            [0.8 * l, 0.7 * w],
        );
        s.taper(
            c,
            [0.62 * l, 0., 0.4 * l, 0.6 * w],
            lo + leg + 0.2 * h,
            lo + leg + 0.9 * h,
            [0.24 * l, 0.44 * w],
        );
        for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            let q = [0.36 * a * l, 0.3 * b * w, 0.18 * l, 0.26 * w];
            s.block(c, q, lo - 0.1, lo + leg + 0.2 * h);
        }
    });
}

/// A white bear.
fn bear(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    beast(
        s,
        [242, 236, 216],
        p,
        turn,
        lo,
        [1.8 * k, 0.9 * k, 0.8 * k],
        0.6 * k,
    );
    if s.full() {
        s.placed(p, turn, |s| {
            s.block(
                SOOT,
                [1.52 * k, 0., 0.1 * k, 0.16 * k],
                lo + 1.04 * k,
                lo + 1.16 * k,
            );
        });
    }
}

/// A mammoth. It's got its winter coat on. It's always got its winter coat on.
fn mammoth(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    let c = [118, 78, 52];
    beast(s, c, p, turn, lo, [2.6 * k, 1.5 * k, 1.4 * k], 1.1 * k);
    s.placed(p, turn, |s| {
        s.boulder(c, Vec2::new(1.3 * k, 0.), lo + 2.5 * k, 0.6 * k);
        s.rod(
            c,
            Vec3::new(1.9 * k, lo + 2.1 * k, 0.),
            Vec3::new(2.2 * k, lo + 0.4 * k, 0.),
            0.14 * k,
        );
        for z in [-0.3, 0.3] {
            let ivory = [238, 228, 200];
            let [a, b, d] = [
                Vec3::new(1.8 * k, lo + 1.8 * k, z * k),
                Vec3::new(2.7 * k, lo + 1.2 * k, 1.7 * z * k),
                Vec3::new(3.2 * k, lo + 1.7 * k, 1.1 * z * k),
            ];
            s.rod(ivory, a, b, 0.09 * k);
            s.rod(ivory, b, d, 0.07 * k);
        }
    });
}

/// Ushakovskoye, on Wrangel Island. The sea's at `+z`, and you can mostly walk on it.
pub(super) fn wrangel(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let half = [190., 160.];
    let edge = |p: Vec2| 44. - p.y + 6. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let hump = 0.7 * (0.06 * p.x).sin() * (0.08 * p.y).cos() * ease(10., 40., d);
        1.6 * ease(0., 10., d) + 12. * ease(80., 190., d) + hump
    };
    let old = phase == "mammoths";
    ground(s, half, [116, 98], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            // Ice in big plates, with the dark showing in between.
            let crack = (0.11 * p.x + 1.4 * (0.07 * p.y).sin()).sin()
                * (0.13 * p.y + (0.06 * p.x).cos()).sin();
            return if crack.abs() < 0.12 {
                [172, 200, 212]
            } else {
                [226, 236, 240]
            };
        }
        let k = (0.08 * p.x + 0.7 * (0.07 * p.y).sin()).sin() * (0.06 * p.y).cos();
        let green = if old { [142, 152, 82] } else { [136, 132, 96] };
        let base = mix(green, [156, 146, 126], 0.5 + 0.5 * k);
        mix(base, SNOW, ease(0.55, 0.9, k) + 0.16 * (y - 6.))
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    if old {
        for (i, (x, z, k)) in [
            (-30., 2., 1.),
            (-14., -8., 0.9),
            (4., 4., 1.),
            (16., -4., 0.5),
            (34., -14., 0.94),
            (-44., -20., 0.9),
        ]
        .into_iter()
        .enumerate()
        {
            let p = Vec2::new(x, z);
            mammoth(s, p, 0.4 + 0.7 * odd(i + 5), hi(p), k);
        }
        for i in 0..s.steps(200, 100, 0) {
            let p = Vec2::new(-90. + 180. * odd(i + 7), -60. + 90. * odd(i + 407));
            s.post(
                [176, 166, 92],
                p,
                &[(0.3, hi(p) - 0.1), (0.06, hi(p) + 0.6)],
                5,
            );
        }
        return;
    }
    let bears: &[(f32, f32, f32, f32)] = match phase {
        "bears" => &[
            (-8., 8., 0.4, 1.4),
            (-12., 11., 0.6, 0.6),
            (-13., 7., 0.2, 0.6),
            (40., 62., 2.4, 1.3),
            (-60., 70., 1., 1.4),
        ],
        "village" => &[(70., 76., 2., 1.3)],
        _ => &[
            (-22., 6., 2.7, 1.4),
            (6., -7., 0.4, 1.4),
            (9., -4., 0.8, 0.6),
            (40., 60., 1.4, 1.3),
            (-50., 74., 0.2, 1.3),
        ],
    };
    for &(x, z, t, k) in bears {
        let p = Vec2::new(x, z);
        bear(s, p, t, hi(p), k);
    }
    if phase == "bears" {
        for i in 0..9 {
            let p = Vec2::new(-90. + 24. * i as f32, 48. + 3. * odd(i + 4));
            // Walruses. They've come up for a talk.
            slug(s, p, TAU * odd(i + 14), hi(p), 3.);
        }
        return;
    }
    let on = phase == "village";
    let walls = if on {
        [
            [186, 122, 82],
            [122, 156, 166],
            [206, 186, 132],
            [146, 126, 106],
        ]
    } else {
        [
            [142, 128, 114],
            [132, 138, 138],
            [152, 142, 120],
            [126, 118, 110],
        ]
    };
    for i in 0..13 {
        let p = Vec2::new(
            -66. + 18. * (i % 7) as f32 + 5. * (i / 7) as f32,
            22. - 26. * (i / 7) as f32,
        );
        let l = [9., 12., 7., 14.][i % 4];
        if on || i % 4 != 2 {
            hut(
                s,
                [walls[i % 4], [112, 104, 100]],
                [p.x, p.y, l, 6.4],
                hi(p) + 0.3,
                2.7,
            );
            if on && s.near() {
                s.block(
                    [142, 92, 76],
                    [p.x + 0.2 * l, p.y, 0.7, 0.7],
                    hi(p) + 3.,
                    hi(p) + 5.6,
                );
            }
        } else {
            // This one's stopped being one.
            s.broken(walls[1], [p.x, p.y - 3., l, 0.3], hi(p) - 0.6, 2.);
            s.broken(walls[1], [p.x - 0.5 * l, p.y, 0.3, 6.], hi(p) - 0.6, 1.4);
            s.block(walls[1], [p.x + 1., p.y, 4., 2.6], hi(p) - 0.3, hi(p) + 0.5);
        }
    }
    let q = Vec2::new(44., -34.);
    for z in [-3., 3.] {
        s.beam(
            SOOT,
            Vec3::new(q.x, hi(q) - 0.5, q.y + z),
            Vec3::new(q.x, hi(q) + 15., q.y + z),
            0.16,
        );
    }
    s.rod(
        SOOT,
        Vec3::new(q.x, hi(q) + 14.6, q.y - 3.),
        Vec3::new(q.x, hi(q) + 14.6, q.y + 3.),
        0.08,
    );
    for i in 0..if on { 14 } else { 46 } {
        let p = Vec2::new(
            54. + 1.4 * (i % 10) as f32 + odd(i),
            12. + 1.4 * (i / 10) as f32 + odd(i + 60),
        );
        let c = if on { [92, 112, 132] } else { RUST };
        barrel(s, c, p, hi(p));
    }
    if on {
        folk(
            s,
            &[
                (-40., 14.),
                (-38., 13.),
                (-12., 14.),
                (10., 12.),
                (12., 14.),
            ],
            hi(Vec2::new(-20., 14.)),
        );
        // Dogs, on a string, with a sledge at the end. They think it's their idea.
        for i in 0..8 {
            let p = Vec2::new(-20. + 2. * (i / 2) as f32, 50. + 1.2 * (i % 2) as f32);
            beast(
                s,
                [[92, 82, 76], [226, 222, 214]][i % 2],
                p,
                0.,
                hi(p),
                [0.9, 0.36, 0.36],
                0.4,
            );
        }
        let y = hi(Vec2::new(-26., 50.6));
        s.block(OAK, [-26., 50.6, 3.4, 1.], y + 0.2, y + 0.4);
        s.rod(
            SOOT,
            Vec3::new(-24.3, y + 0.4, 50.6),
            Vec3::new(-13., y + 0.6, 50.6),
            0.03,
        );
        folk(s, &[(-26.4, 50.6)], y + 0.4);
    }
}

/// A right whale and hers, seen from on top. `up` is how much of them is out.
fn whale(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32, tail: bool) {
    let c = [58, 60, 68];
    s.placed(p, turn, |s| {
        if tail {
            // It's standing on its head. It does this so the wind will push it about.
            s.post(
                c,
                Vec2::ZERO,
                &[
                    (0.075 * k, lo - 0.6),
                    (0.05 * k, lo + 0.1 * k),
                    (0.022 * k, lo + 0.2 * k),
                ],
                8,
            );
            let tip = Vec3::new(0., lo + 0.18 * k, 0.);
            for z in [-1., 1.] {
                let at = |x: f32, y: f32, w: f32| tip + k * Vec3::new(x, y, z * w);
                let ring = [
                    at(0.06, 0., 0.),
                    at(0.05, 0.05, 0.14),
                    at(-0.04, 0.1, 0.24),
                    at(-0.05, 0.03, 0.),
                ];
                let mut back = ring;
                back.reverse();
                face(s.m.part(c), &ring, Vec3::Y);
                face(s.m.part(c), &back, Vec3::NEG_Y);
            }
            return;
        }
        s.taper(
            c,
            [0., 0., 0.7 * k, 0.24 * k],
            lo - 0.4,
            lo + 0.09 * k,
            [0.4 * k, 0.1 * k],
        );
        s.taper(
            c,
            [0.36 * k, 0., 0.24 * k, 0.16 * k],
            lo - 0.4,
            lo + 0.07 * k,
            [0.12 * k, 0.08 * k],
        );
        if s.near() {
            // It's got bits on its nose. That's how you tell which one it is.
            for (x, z) in [(0.4, 0.), (0.34, 0.04), (0.3, -0.04)] {
                s.boulder(
                    [222, 216, 202],
                    Vec2::new(x * k, z * k),
                    lo + 0.07 * k,
                    0.024 * k,
                );
            }
            for z in [-0.14, 0.14] {
                s.beam(
                    c,
                    Vec3::new(-0.44 * k, lo, 0.),
                    Vec3::new(-0.54 * k, lo + 0.1, z * k),
                    0.03 * k,
                );
            }
        }
    });
}

/// Puerto Pirámides. The bay's at `+z`.
pub(super) fn piramides(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [230., 190.];
    let edge = |p: Vec2| 14. - p.y + 0.0016 * p.x * p.x + 4. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        let arm = ease(84., 124., p.x.abs() + 5. * (0.08 * p.y).sin());
        let back = ease(60., 100., d);
        let gully = 1. + 0.12 * (0.16 * p.x + 0.1 * p.y).sin();
        2. * ease(0., 14., d) + 26. * arm.max(back) * ease(-4., 16., d) * gully
    };
    ground(s, half, [140, 116], high, |p, y, steep| {
        let d = edge(p);
        if d < 0. {
            mix([112, 172, 168], [48, 104, 132], -0.03 * d)
        } else if steep > 0.5 {
            // It's all layers. Each one used to be the bottom of the sea.
            tone([206, 188, 148], (12. * (0.45 * y).sin()) as i32)
        } else if y < 3. && d < 34. {
            [226, 212, 174]
        } else {
            let k = (0.12 * p.x).sin() * (0.13 * p.y).cos();
            mix([176, 162, 112], [142, 142, 88], 0.5 + 0.5 * k)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let sea = LOW + 0.1;
    let pods: &[(f32, f32, f32, f32, bool)] = match phase {
        "salt" => &[(70., 126., 0.3, 14., false)],
        "village" => &[(60., 122., 2.8, 14., true)],
        _ => &[
            (-36., 84., 0.4, 15., false),
            (-30., 91., 0.5, 5.6, false),
            (28., 104., 2.6, 14., true),
            (66., 118., 1., 14., false),
            (-84., 124., 2., 14., true),
            (0., 132., 0.2, 14., false),
        ],
    };
    for &(x, z, t, k, tail) in pods {
        whale(s, Vec2::new(x, z), t, sea, k, tail);
    }
    for i in 0..s.steps(150, 80, 0) {
        let p = Vec2::new(-150. + 300. * odd(i + 3), -120. + 110. * odd(i + 303));
        if edge(p) > 50. && (p / Vec2::from(half)).length() < 0.76 {
            s.boulder([132, 132, 82], p, high(p) + 0.8, 0.5 + 0.6 * odd(i + 603));
        }
    }
    if phase == "quiet" {
        for i in 0..14 {
            let p = Vec2::new(-60. + 120. * odd(i + 23), 13. + 5. * odd(i + 123));
            if edge(p) > 2. {
                slug(s, p, TAU * odd(i + 223), hi(p), 2.4 + 1.6 * odd(i + 323));
            }
        }
        return;
    }
    let houses = match phase {
        "salt" => 4,
        "village" => 9,
        "whales" => 14,
        _ => 24,
    };
    let paints = [
        [236, 230, 216],
        [222, 186, 142],
        [176, 196, 202],
        [226, 206, 162],
    ];
    for i in 0..houses {
        let row = i / 8;
        let p = Vec2::new(
            -54. + 15. * (i % 8) as f32 + 3. * row as f32,
            -8. - 15. * row as f32,
        );
        let l = [8., 10., 7.][i % 3];
        let c = if phase == "now" {
            paints[i % 4]
        } else {
            [172, 152, 122]
        };
        cottage(
            s,
            [c, if i % 2 == 0 { TIN } else { [162, 82, 66] }],
            [p.x, p.y, l, 6.],
            hi(p) + 0.2,
            2.8,
        );
    }
    let g = hi(Vec2::new(0., 4.));
    if matches!(phase, "salt" | "village") {
        salt_heaps(s, phase, g, sea);
    }
    if phase == "salt" {
        salt_carts(s, &hi);
    }
    if matches!(phase, "whales" | "now") {
        for (x, z, t) in [(-24., 74., 1.1), (40., 92., 2.)] {
            launch(
                s,
                [226, 122, 62],
                Vec2::new(x, z),
                t,
                sea,
                &[(-1.6, 0.4), (0., -0.4), (1.4, 0.3)],
            );
        }
        folk(s, &[(-12., 8.), (-9., 9.), (10., 7.), (22., 8.)], g);
    }
}

fn salt_heaps(s: &mut Site, phase: &str, g: f32, sea: f32) {
    // Salt, in a heap. It's what's left if you wait for the sea to go away.
    let n = if phase == "salt" { 4 } else { 1 };
    for i in 0..n {
        let p = Vec2::new(16. + 9. * i as f32, 6.);
        s.post([244, 242, 236], p, &[(3.6, g - 0.3), (0.5, g + 2.6)], 14);
    }
    for i in 0..6 {
        let z = 16. + 4.4 * i as f32;
        for x in [58.6, 61.4] {
            s.block(OAK, [x, z, 0.3, 0.3], -1., g + 0.3);
        }
    }
    s.block(OAK, [60., 25., 3.6, 32.], g + 0.1, g + 0.45);
    folk(s, &[(14., 1.6), (24., 10.), (59., 20.)], g);
    launch(s, OAK, Vec2::new(66., 40.), 1.5, sea, &[(0., 0.)]);
}

fn salt_carts(s: &mut Site, hi: &dyn Fn(Vec2) -> f32) {
    // It comes across the desert on carts. They're going to get it a train, and it'll be worth the wait.
    for i in 0..3 {
        let x = -40. + 13. * i as f32;
        let y = hi(Vec2::new(x, -1.));
        for z in [-0.9, 0.9] {
            s.beam(
                OAK,
                Vec3::new(x, y + 0.8, z - 1.1),
                Vec3::new(x, y + 0.8, z - 0.9),
                0.8,
            );
        }
        s.block(OAK, [x, -1., 3.4, 1.6], y + 0.9, y + 1.5);
        s.taper(
            [244, 242, 236],
            [x, -1., 3.1, 1.4],
            y + 1.4,
            y + 2.1,
            [1., 0.4],
        );
        beast(
            s,
            [122, 88, 62],
            Vec2::new(x + 4., -1.),
            0.,
            y,
            [1.7, 0.6, 0.7],
            0.9,
        );
    }
}

/// The lakes at Shiretoko, with bears, and a path up in the air so as not to be in the way of them.
pub(super) fn shiretoko(s: &mut Site) {
    let phase = s.phase.unwrap_or("path");
    let half = [180., 150.];
    let lake = |p: Vec2| {
        let v = (p - Vec2::new(18., -26.)) / Vec2::new(62., 34.);
        v.length() - 1. - 0.1 * (3. * v.y.atan2(v.x)).sin()
    };
    let high = |p: Vec2| {
        let hump = 0.8 * (0.07 * p.x).sin() * (0.06 * p.y).cos();
        (1.6 + hump) * ease(0., 0.24, lake(p)) + 9. * ease(-80., -150., p.y).max(0.)
    };
    let field = |p: Vec2| (p - Vec2::new(-40., 52.)).abs().max_element() < 44.;
    let farm = matches!(phase, "farm" | "left");
    ground(s, half, [110, 92], high, |p, _, _| {
        let d = lake(p);
        if d < 0.03 {
            return mix([92, 132, 146], [52, 92, 112], -1.6 * d);
        }
        if phase == "farm" && field(p) {
            return if (1.1 * p.x).sin() > 0. {
                [122, 98, 72]
            } else {
                [126, 146, 76]
            };
        }
        let k = (0.1 * p.x).sin() * (0.12 * p.y).cos();
        mix([112, 136, 72], [142, 152, 82], 0.5 + 0.5 * k)
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let path = [
        (-96., 44.),
        (-64., 26.),
        (-40., 30.),
        (-22., 18.),
        (6., 20.),
        (22., 12.),
    ];
    let walk = phase == "path";
    let inside = |p: Vec2| (p / Vec2::from(half)).length() < 0.76;
    for i in 0..s.steps(560, 380, 180) {
        let p = Vec2::new(-138. + 276. * odd(i + 3), -114. + 228. * odd(i + 703));
        let open = field(p) && phase != "quiet" || walk && off(p, &path) < 7. || p.length() < 9.;
        if lake(p) > 0.3 && inside(p) && !open {
            let h = 9. + 7. * odd(i + 1103);
            if i % 3 == 0 {
                let dark = tone([62, 92, 66], (16. * odd(i)) as i32 - 8);
                s.post(
                    dark,
                    p,
                    &[(0.24 * h, hi(p) + 0.12 * h), (0., hi(p) + 1.1 * h)],
                    7,
                );
                s.post(
                    [112, 92, 76],
                    p,
                    &[(0.3, hi(p) - 0.3), (0.3, hi(p) + 0.2 * h)],
                    5,
                );
            } else {
                tree(s, tone(LEAF, (34. * odd(i + 9)) as i32 - 12), p, hi(p), h);
            }
        }
    }
    if matches!(phase, "trust" | "path") {
        // They bought it back, one bit at a time, and planted it. You could have a bit as big as a room.
        let big = walk;
        for i in 0..81 {
            let p = Vec2::new(-78. + 9.4 * (i % 9) as f32, 14. + 9.4 * (i / 9) as f32);
            if walk && off(p, &path) < 6. || lake(p) < 0.3 || !inside(p) {
                continue;
            }
            let h = if big { 5. + 3. * odd(i + 33) } else { 1.3 };
            s.post(
                [72, 112, 72],
                p,
                &[(0.26 * h, hi(p) + 0.1 * h), (0., hi(p) + h)],
                6,
            );
        }
    }
    for i in 0..s.steps(70, 40, 0) {
        // Lily pads, for frogs to be on.
        let v = Vec2::from_angle(TAU * odd(i + 51)) * (0.6 + 0.3 * odd(i + 151));
        let p = Vec2::new(18., -26.) + v * Vec2::new(62., 34.);
        s.post([92, 136, 76], p, &[(0.7, LOW), (0.7, LOW + 0.08)], 8);
    }
    let brown = [102, 74, 54];
    let bears: &[(f32, f32, f32, f32)] = match phase {
        "farm" => &[],
        "path" => &[
            (-30., 12., 0.3, 1.1),
            (-33., 9., 0.6, 0.5),
            (-34., 14., 0.1, 0.5),
        ],
        _ => &[(-4., 14., 0.3, 1.1), (-8., 12., 0.6, 0.5)],
    };
    for &(x, z, t, k) in bears {
        let p = Vec2::new(x, z);
        beast(s, brown, p, t, hi(p), [1.8 * k, 0.9 * k, 0.8 * k], 0.6 * k);
    }
    for (x, z) in [(60., 18.), (64., 21.), (70., 17.)] {
        let p = Vec2::new(x, z);
        beast(
            s,
            [172, 122, 82],
            p,
            0.5 + 0.1 * x,
            hi(p),
            [1.3, 0.5, 0.6],
            0.8,
        );
    }
    if farm {
        bear_farm(s, phase, &hi);
    }
    if phase == "trust" {
        folk(
            s,
            &[(-50., 38.), (-41., 47.), (-31., 38.), (-59., 57.)],
            hi(Vec2::new(-45., 45.)),
        );
    }
    if walk {
        bear_walk(s, path, &high);
    }
}

fn bear_farm(s: &mut Site, phase: &str, hi: &dyn Fn(Vec2) -> f32) {
    for (x, z, l) in [(-34., 84., 9.), (-54., 88., 6.)] {
        let p = Vec2::new(x, z);
        let y = hi(p) + 0.2;
        if phase == "farm" {
            hut(s, [[142, 116, 88], [152, 132, 92]], [x, z, l, 6.], y, 2.5);
        } else {
            s.broken([142, 122, 98], [x, z - 3., l, 0.3], y - 0.6, 2.);
            s.block([132, 112, 88], [x + 1., z, l - 2., 3.], y - 0.6, y + 0.4);
        }
    }
    if phase == "farm" {
        folk(s, &[(-40., 60.), (-32., 58.)], hi(Vec2::new(-36., 59.)));
        let p = Vec2::new(-26., 60.);
        beast(s, [92, 66, 48], p, 0., hi(p), [1.8, 0.7, 0.9], 1.);
    }
}

fn bear_walk(s: &mut Site, path: [(f32, f32); 6], high: &dyn Fn(Vec2) -> f32) {
    // It's got a wire along it with a tickle in. The bears have tried it, once each.
    let deck = |p: Vec2| high(p).max(1.) + 3.2;
    let y = path.iter().map(|&p| deck(p.into())).fold(0., f32::max);
    for w in path.windows(2) {
        let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
        let v = b - a;
        s.placed(0.5 * (a + b), v.y.atan2(v.x), |s| {
            let l = v.length() + 1.4;
            s.block([172, 142, 104], [0., 0., l, 2.8], y - 0.3, y);
            for z in [-1.35, 1.35] {
                s.block([152, 122, 88], [0., z, l, 0.1], y + 0.9, y + 1.);
                s.block([152, 122, 88], [0., z, l, 0.06], y + 0.4, y + 0.5);
            }
            let n = (l / 3.4) as usize;
            for i in 0..=n {
                let x = -0.48 * l + 0.96 * l * i as f32 / n as f32;
                for z in [-1.3, 1.3] {
                    s.block([142, 112, 82], [x, z, 0.24, 0.24], -0.6, y + 1.);
                }
            }
        });
    }
    let end = Vec2::from(path[5]);
    s.block([172, 142, 104], [end.x, end.y, 8., 7.], y - 0.26, y + 0.03);
    folk(
        s,
        &[
            (end.x, end.y),
            (end.x + 1.8, end.y - 1.),
            (-30., 24.),
            (-52., 28.2),
        ],
        y + 0.03,
    );
}
