//! Shallow water with something large in it, minding its own business.
use super::*;

const LAGOON: Colour = [104, 152, 148];
const SEDGE: Colour = [152, 148, 88];

/// A mangrove, up on its elbows.
fn mangrove(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let c = tone([72, 104, 58], (22. * odd(seed)) as i32 - 11);
    if s.full() {
        for i in 0..4 {
            let a = Vec2::from_angle(TAU * (i as f32 + odd(seed + 9)) / 4.);
            s.rod(
                [122, 98, 82],
                Vec3::new(p.x + 0.34 * h * a.x, lo - 0.3, p.y + 0.34 * h * a.y),
                Vec3::new(p.x, lo + 0.4 * h, p.y),
                0.03 * h,
            );
        }
    } else {
        s.block(
            [122, 98, 82],
            [p.x, p.y, 0.1 * h, 0.1 * h],
            lo - 0.3,
            lo + 0.5 * h,
        );
    }
    s.boulder(c, p, lo + 0.7 * h, 0.42 * h);
}

/// The middle of the canal, at `x`.
fn bend(x: f32) -> f32 {
    12. * (0.028 * x).sin() + 5. * (0.061 * x + 1.).sin()
}

/// The canal from the lagoon at `-x` to the sea, which is a long way off at `+x`.
pub(super) fn xlapak(s: &mut Site) {
    let phase = s.phase.unwrap_or("float");
    let wide = match phase {
        "quiet" => 1.4,
        "left" => 2.6,
        _ => 4.6,
    };
    let lagoon = |p: Vec2| p.x + 104. + 9. * (0.05 * p.y).sin();
    let hump = |p: Vec2| p.distance(Vec2::new(-34., -27.));
    let high = |p: Vec2| {
        let bank = ease(wide, wide + 3., (p.y - bend(p.x)).abs()).min(ease(0., 6., lagoon(p)));
        0.5 * bank + 1.1 * ease(17., 9., hump(p))
    };
    ground(s, [170., 124.], [136, 100], high, |p, y, _| {
        if y < 0.2 {
            let k = ease(0., -40., lagoon(p));
            tone(LAGOON, (16. * k) as i32)
        } else if y > 0.8 {
            [138, 142, 92]
        } else {
            tone(
                SEDGE,
                (12. * (0.06 * p.x + (0.05 * p.y).sin()).sin()) as i32,
            )
        }
    });
    let g = LOW + 0.4;
    for i in 0..s.steps(150, 100, 50) {
        let x = -96. + 230. * odd(i + 4);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let off = wide + 2. + 26. * odd(i + 104).powi(2);
        let p = Vec2::new(x, bend(x) + side * off);
        if hump(p) > 15. && (p / Vec2::new(170., 124.)).length() < 0.8 {
            mangrove(s, p, g, 4. + 4. * odd(i + 204), i);
        }
    }
    if phase == "left" {
        // It's putting the canal away.
        for i in 0..16 {
            let x = -80. + 13. * i as f32;
            mangrove(
                s,
                Vec2::new(x, bend(x) + 2. * odd(i) - 1.),
                LOW,
                5.,
                i + 400,
            );
        }
    }
    if phase != "quiet" {
        lookout(s, Vec2::new(-34., -27.), phase);
    }
    let on = |x: f32| Vec2::new(x, bend(x));
    let way = |x: f32| (on(x + 1.) - on(x - 1.)).to_angle();
    match phase {
        "trade" => {
            let wood = [122, 92, 66];
            for x in [-74., -20., 44.] {
                canoe(s, wood, on(x), way(x), &[(-2., 0.), (2., 0.)]);
                s.placed(on(x), way(x), |s| {
                    s.block([206, 178, 132], [-0.6, 0., 0.9, 0.8], LOW, LOW + 0.9);
                    s.block([88, 142, 118], [0.6, 0., 0.7, 0.7], LOW, LOW + 0.7);
                });
            }
            for (x, z) in [(-22., -36.), (-46., -34.)] {
                hut(s, [x, z, 4.4, 3.4], g + 0.5, 2.);
            }
            folk(s, &[(-28., -20.), (-26., -21.), (-40., -18.)], g + 0.9);
        }
        "float" => {
            // You put the life jacket on upside down, like a nappy. Then you sit in it and go.
            for i in 0..7 {
                let x = -14. + 9. * i as f32;
                let p = on(x) + Vec2::new(0., 1.6 * odd(i) - 0.8);
                s.block([236, 122, 42], [p.x, p.y, 0.7, 0.8], LOW - 0.1, LOW + 0.2);
                folk(s, &[(p.x, p.y)], LOW - 0.9);
            }
            launch(
                s,
                LIME,
                Vec2::new(-122., -4.),
                0.2,
                LOW,
                &[(-1., 0.), (1., 0.)],
            );
            let [a, b] = [on(-60.), on(-30.)];
            for i in 0..12 {
                let p = a.lerp(b, i as f32 / 11.) - Vec2::new(0., 7.);
                s.block([172, 142, 104], [p.x, p.y, 2.9, 1.8], g, g + 0.5);
            }
        }
        _ => {}
    }
    for i in 0..5 {
        let p = Vec2::new(20. + 14. * i as f32, 50. + 8. * odd(i));
        bird(s, FEATHER, p, TAU * odd(i + 3), g, 1.2);
    }
}

/// Xlapak, which only means "old walls", because nobody left a note.
fn lookout(s: &mut Site, p: Vec2, phase: &str) {
    let stone = if phase == "trade" {
        [226, 206, 178]
    } else {
        [168, 162, 146]
    };
    let g = 1.5;
    s.placed(p, 0.1, |s| {
        s.block(stone, [0., 0., 9., 8.], g - 0.4, g + 0.8);
        if phase == "left" {
            s.broken(stone, [0., 0., 6.4, 5.4], g + 0.7, 2.6);
            return;
        }
        s.taper(stone, [0., 0., 6.4, 5.4], g + 0.8, g + 3.9, [6., 5.]);
        s.block(tone(stone, 10), [0., 0., 6.8, 5.8], g + 3.6, g + 4.1);
        s.block(stone, [0., 0., 6., 5.], g + 4.1, g + 4.8);
        s.block([112, 58, 48], [0., 2.66, 1.2, 0.16], g + 0.8, g + 2.8);
        s.block(tone(stone, 12), [0., 4.6, 2.4, 1.4], g - 0.4, g + 0.4);
    });
}

/// A wading bird on a good deal of leg.
fn wader(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 0.12, 0.12], lo - 0.4, lo + 0.9);
        s.taper(c, [0., 0., 0.8, 0.4], lo + 0.8, lo + 1.24, [0.4, 0.2]);
        s.rod(
            c,
            Vec3::new(0.3, lo + 1.1, 0.),
            Vec3::new(0.5, lo + 1.8, 0.),
            0.07,
        );
        s.block(SOOT, [0.66, 0., 0.3, 0.12], lo + 1.68, lo + 1.84);
    });
}

const FLAMINGO: Colour = [236, 132, 124];

/// Flamingo, at the bottom of Florida, where there aren't usually any. The bay's at `+z`.
pub(super) fn flamingo(s: &mut Site) {
    let phase = s.phase.unwrap_or("lodge");
    let dug = matches!(phase, "pink" | "lodge");
    let shore = |p: Vec2| 26. - p.y + 6. * (0.03 * p.x).sin();
    let cut = |p: Vec2| (p.x - 78.).abs() - if p.y > -40. { 16. } else { 7. };
    let high = |p: Vec2| {
        let land = ease(0., 6., shore(p));
        0.6 * if dug {
            land.min(ease(0., 2., cut(p)))
        } else {
            land
        }
    };
    ground(s, [190., 130.], [136, 92], high, |p, y, _| {
        if y < 0.2 {
            if dug && cut(p) < 0. {
                [82, 104, 92]
            } else {
                tone([146, 162, 138], (10. * (0.05 * p.x).sin()) as i32)
            }
        } else if y < 0.55 {
            [206, 198, 168]
        } else if dug && (p.y + 44.).abs() < 5. && p.x < 60. {
            [152, 150, 144]
        } else {
            tone(
                [122, 142, 82],
                (9. * (0.05 * p.x + 0.04 * p.y).sin()) as i32,
            )
        }
    });
    let g = LOW + 0.5;
    for i in 0..s.steps(110, 74, 36) {
        let p = Vec2::new(-150. + 300. * odd(i + 6), -104. + 126. * odd(i + 106));
        let back = p.y < -58. || phase == "quiet" || p.x.abs() > 112.;
        let wet = dug && cut(p) < 6.;
        if back && !wet && (p / Vec2::new(190., 130.)).length() < 0.8 {
            mangrove(s, p, g, 5. + 4. * odd(i + 206), i);
        }
    }
    let flock = match phase {
        "quiet" => 90,
        "village" => 16,
        "pink" => 0,
        _ => 7,
    };
    for i in 0..flock {
        let p = Vec2::new(
            -90. + 1.1 * i as f32 + 12. * odd(i),
            48. + 22. * odd(i + 50),
        );
        wader(s, FLAMINGO, p, TAU * odd(i + 90), LOW);
    }
    for i in 0..12 {
        let p = Vec2::new(-130. + 21. * i as f32, 36. + 7. * odd(i + 20));
        wader(s, FEATHER, p, TAU * odd(i + 120), LOW);
    }
    match phase {
        "village" => fishing_village(s, g),
        "pink" | "lodge" => visitors(s, phase, g),
        _ => {}
    }
}

/// Eight houses, and the smoke they live in.
fn fishing_village(s: &mut Site, g: f32) {
    for i in 0..8 {
        stilts(
            s,
            Vec2::new(-104. + 25. * i as f32, 2. - 8. * odd(i + 2)),
            i,
            g,
        );
    }
    jetty(s, Vec2::new(-10., 40.), 30.);
    canoe(s, OAK, Vec2::new(-4., 58.), 1.4, &[(0., 0.)]);
    // A bucket on fire, for the mosquitoes. They come round to look at it.
    for i in 0..3 {
        let p = Vec2::new(-80. + 60. * i as f32, 18.);
        s.block(SOOT, [p.x, p.y, 0.6, 0.6], g - 0.2, g + 0.6);
        s.boulder([176, 174, 168], p, g + 2.2, 0.8);
        s.boulder([192, 190, 184], p + Vec2::new(1., 0.4), g + 3.8, 1.2);
    }
    folk(
        s,
        &[(-60., 14.), (-58., 15.), (-10., 30.), (20., 14.)],
        g - 0.1,
    );
}

/// The visitor centre, the marina, and wherever you were meant to sleep.
fn visitors(s: &mut Site, phase: &str, g: f32) {
    centre(s, phase == "pink", g);
    jetty(s, Vec2::new(70., 6.), 20.);
    for (x, z) in [(76., -12.), (84., 2.), (86., -26.)] {
        launch(s, LIME, Vec2::new(x, z), 1.5, LOW, &[]);
    }
    // A manatee, being a rock.
    s.taper(
        [126, 122, 116],
        [82., 14., 2.6, 1.2],
        LOW - 0.3,
        LOW + 0.3,
        [1.4, 0.5],
    );
    s.block([98, 102, 82], [66., -30., 3.6, 0.7], g - 0.1, g + 0.34);
    folk(s, &[(-10., 14.), (-8., 14.6), (40., 6.)], g - 0.1);
    if phase == "lodge" {
        for i in 0..4 {
            boxes(s, Vec2::new(-128. + 24. * i as f32, -22.), g);
        }
    } else {
        s.block(LIME, [-96., -16., 60., 9.], g - 0.4, g + 5.6);
        s.block([122, 126, 122], [-96., -16., 62., 11.], g + 5.6, g + 6.);
        for i in 0..12 {
            let x = -123.4 + 5. * i as f32;
            for y in [0.8, 3.6] {
                pane(s, PANE, Vec3::new(x, g + y, -11.5), Vec2::Y, [2., 1.4]);
            }
        }
    }
}

/// A house on legs, in case the sea comes in to see who's there.
fn stilts(s: &mut Site, p: Vec2, i: usize, g: f32) {
    let wall = tone([178, 162, 138], (26. * odd(i + 40)) as i32 - 13);
    for (x, z) in [(-3., -2.), (3., -2.), (3., 2.), (-3., 2.)] {
        s.block(OAK, [p.x + x, p.y + z, 0.34, 0.34], g - 0.4, g + 2.);
    }
    s.block(wall, [p.x, p.y, 7.4, 5.4], g + 1.9, g + 4.6);
    s.ridged(THATCH, [p.x, p.y, 8.6, 6.8], g + 4.5, 2.);
    pane(
        s,
        PANE,
        Vec3::new(p.x, g + 2.1, p.y + 2.7),
        Vec2::Y,
        [1., 1.9],
    );
    s.beam(
        OAK,
        Vec3::new(p.x, g - 0.2, p.y + 5.),
        Vec3::new(p.x, g + 2., p.y + 2.8),
        0.3,
    );
}

fn jetty(s: &mut Site, p: Vec2, long: f32) {
    s.block(
        [162, 138, 108],
        [p.x, p.y, 2.2, long],
        LOW + 0.7,
        LOW + 0.95,
    );
    for i in 0..5 {
        let z = p.y - 0.5 * long + long * (i as f32 + 0.5) / 5.;
        for x in [-1., 1.] {
            s.block(OAK, [p.x + x, z, 0.26, 0.26], 0.2, LOW + 1.5);
        }
    }
}

/// The visitor centre: two pink boxes on legs, with a windy bit in the middle where you look at the bay.
fn centre(s: &mut Site, fresh: bool, g: f32) {
    let pink: Colour = if fresh {
        [232, 176, 168]
    } else {
        [242, 158, 152]
    };
    for x in [-30., 26.] {
        for i in 0..5 {
            for z in [-5., 5.] {
                let q = x - 14. + 7. * i as f32;
                s.block(pink, [q, z - 4., 0.7, 0.7], g - 0.4, g + 3.4);
            }
        }
        s.block(pink, [x, -4., 31., 13.], g + 3.3, g + 7.6);
        s.block(LIME, [x, -4., 33., 15.], g + 7.6, g + 8.1);
        for z in [-6.5, 6.5] {
            for i in 0..6 {
                let q = x - 12.5 + 5. * i as f32;
                pane(
                    s,
                    PANE,
                    Vec3::new(q, g + 4.5, z - 4.),
                    z.signum() * Vec2::Y,
                    [3., 1.9],
                );
            }
        }
    }
    s.block([206, 198, 184], [-2., -4., 25.6, 9.], g + 3.3, g + 3.6);
    s.block(LIME, [-2., -4., 25.6, 11.], g + 7.7, g + 8.);
    s.beam(
        [206, 198, 184],
        Vec3::new(-2., g - 0.2, 20.),
        Vec3::new(-2., g + 3.3, 0.6),
        0.8,
    );
    folk(s, &[(-6., -2.), (2., -1.4), (4., -2.)], g + 3.6);
}

/// Somewhere to stay that used to be a box for going on ships.
fn boxes(s: &mut Site, p: Vec2, g: f32) {
    for (x, z) in [
        (-7., -3.),
        (0., -3.),
        (7., -3.),
        (-7., 3.),
        (0., 3.),
        (7., 3.),
    ] {
        s.block(
            [122, 126, 128],
            [p.x + x, p.y + z, 0.5, 0.5],
            g - 0.4,
            g + 4.3,
        );
    }
    for (k, c) in [[122, 152, 148], [206, 200, 188]].into_iter().enumerate() {
        let y = g + 4.2 + 2.8 * k as f32;
        s.block(c, [p.x, p.y, 17., 7.4], y, y + 2.8);
        for i in 0..4 {
            pane(
                s,
                PANE,
                Vec3::new(p.x - 6. + 4. * i as f32, y + 0.4, p.y + 3.7),
                Vec2::Y,
                [2.2, 1.9],
            );
        }
    }
    s.block([112, 116, 118], [p.x, p.y, 18., 9.], g + 9.8, g + 10.1);
}

/// A grey whale's round part, from `rings` of (along, up, how fat).
fn round(s: &mut Site, rings: &[(f32, f32, f32)]) {
    let n = s.steps(10, 7, 5);
    let at = |k: usize, i: usize| {
        let (x, y, r) = rings[k];
        let a = TAU * (i % n) as f32 / n as f32;
        Vec3::new(x, y + r * a.sin(), 0.94 * r * a.cos())
    };
    for k in 0..rings.len() - 1 {
        for i in 0..n {
            let q = [at(k, i), at(k + 1, i), at(k + 1, i + 1), at(k, i + 1)];
            let mid = 0.25 * (q[0] + q[1] + q[2] + q[3]);
            let core = Vec3::new(mid.x, 0.5 * (rings[k].1 + rings[k + 1].1), 0.);
            // Barnacles. They're not paying.
            let c = if (k * 5 + i * 3) % 7 == 0 {
                [168, 168, 164]
            } else {
                [112, 118, 122]
            };
            face(s.m.part(c), &q, (mid - core).normalize());
        }
    }
}

/// A whale having a think, thirteen metres of it, with its back out. `k` is how big.
fn whale(s: &mut Site, p: Vec2, turn: f32, k: f32) {
    s.placed(p, turn, |s| {
        let y = LOW - 0.5 * k;
        round(
            s,
            &[
                (6.4 * k, y - 0.2, 0.05),
                (5.6 * k, y, 0.7 * k),
                (3.6 * k, y, 1.3 * k),
                (0.6 * k, y, 1.56 * k),
                (-2.6 * k, y, 1.1 * k),
                (-5.2 * k, y, 0.5 * k),
                (-6.4 * k, y, 0.1 * k),
            ],
        );
        if s.near() {
            // The blow, which is shaped like a heart if you're behind it.
            for z in [-0.6, 0.6] {
                s.rod(
                    [226, 234, 236],
                    Vec3::new(4. * k, y + 1.2 * k, 0.),
                    Vec3::new(3.8 * k, y + 4. * k, z * k),
                    0.18 * k,
                );
            }
        }
    });
}

/// A whale standing up to see what you are.
fn spy(s: &mut Site, p: Vec2, turn: f32, up: f32) {
    s.placed(p, turn, |s| {
        let r = 0.35 + 0.32 * up;
        s.post(
            [112, 118, 122],
            Vec2::ZERO,
            &[
                (r, 0.1),
                (0.94 * r, LOW + 0.45 * up),
                (0.58 * r, LOW + 0.84 * up),
                (0.16 * r, LOW + up),
            ],
            8,
        );
        s.block(
            [88, 92, 96],
            [0.86 * r, 0., 0.24, 0.5],
            LOW + 0.3 * up,
            LOW + 0.36 * up,
        );
        let foam = [142, 172, 172];
        s.post(
            foam,
            Vec2::ZERO,
            &[(1.7 * r, 0.2), (1.7 * r, LOW + 0.12)],
            8,
        );
    });
}

/// Two flat bits, going under, being waved with.
fn flukes(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        s.taper(
            [112, 118, 122],
            [0., 0., 1., 0.8],
            0.2,
            LOW + 2.4,
            [0.4, 0.3],
        );
        for z in [-1., 1.] {
            s.beam(
                [98, 104, 108],
                Vec3::new(0., LOW + 2.2, 0.),
                Vec3::new(-0.4, LOW + 3., 2.1 * z),
                0.24,
            );
        }
    });
}

/// San Ignacio lagoon. The desert's round the edge and the whales have come to have their babies.
pub(super) fn whales(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let shore = |p: Vec2| p.y - 62. + 9. * (0.028 * p.x).sin();
    let high = |p: Vec2| 1. * ease(0., 12., shore(p));
    ground(s, [190., 134.], [100, 70], high, |p, y, _| {
        if y < 0.12 {
            let k = ease(-30., 0., shore(p));
            tone(
                [72, 112, 122],
                (44. * k + 6. * (0.06 * p.x + 0.05 * p.y).sin()) as i32,
            )
        } else if y < 0.8 {
            SAND
        } else {
            [206, 184, 142]
        }
    });
    let pod: &[(f32, f32, f32)] = match phase {
        "quiet" => &[
            (-100., -30., 0.4),
            (-70., 6., 2.),
            (-30., -56., 1.),
            (6., -14., 3.),
            (40., -64., 5.2),
            (70., 0., 0.8),
            (104., -40., 2.6),
        ],
        "ship" => &[(-100., -30., 0.4), (-70., 6., 2.)],
        "few" => &[(6., -14., 3.)],
        "touch" => &[(-60., -50., 1.)],
        _ => &[
            (-104., -36., 0.4),
            (-70., 14., 2.),
            (-30., -66., 1.),
            (54., -64., 5.2),
            (104., -30., 2.6),
        ],
    };
    for (i, &(x, z, t)) in pod.iter().enumerate() {
        whale(s, Vec2::new(x, z), t, 1.);
        if i % 2 == 0 {
            let beside = Vec2::from_angle(t).perp() * 3.6;
            whale(s, Vec2::new(x, z) + beside, t + 0.1, 0.42);
        }
    }
    if matches!(phase, "quiet" | "now") {
        spy(s, Vec2::new(30., -28.), 1., 3.4);
        flukes(s, Vec2::new(-10., 24.), 0.6);
    }
    match phase {
        "ship" => bark(s, Vec2::new(44., -30.), 0.5),
        "touch" => {
            launch(
                s,
                [92, 142, 172],
                Vec2::ZERO,
                0.2,
                LOW,
                &[(-1.6, 0.), (1.4, -0.5)],
            );
            spy(s, Vec2::new(2.2, -2.9), 1.7, 1.9);
        }
        "now" => {
            for (x, z, t) in [(8., -14., 0.2), (-46., -20., 1.2), (74., 6., 2.4)] {
                launch(
                    s,
                    LIME,
                    Vec2::new(x, z),
                    t,
                    LOW,
                    &[(-2., 0.), (-0.6, 0.4), (0.8, -0.4), (2., 0.2)],
                );
            }
            spy(s, Vec2::new(9., -18.), 1.6, 1.8);
            for i in 0..8 {
                let x = -80. + 16. * i as f32;
                let z = 84. + 4. * odd(i);
                cottage(
                    s,
                    [[196, 206, 200], [122, 142, 152]],
                    [x, z, 6., 5.],
                    LOW + 0.9,
                    2.4,
                );
            }
            folk(s, &[(-20., 76.), (-18., 75.), (20., 77.)], LOW + 0.9);
        }
        _ => {}
    }
    // Ospreys have the tallest thing, whatever it is.
    s.block(OAK, [-90., 78., 0.3, 0.3], LOW, LOW + 7.);
    s.boulder([132, 112, 88], Vec2::new(-90., 78.), LOW + 7.1, 0.9);
}

/// A whaling ship. It's got no business here, and it knew exactly where to come.
fn bark(s: &mut Site, p: Vec2, turn: f32) {
    s.placed(p, turn, |s| {
        let g = LOW;
        s.taper(
            [62, 52, 46],
            [0., 0., 28., 5.6],
            g - 0.4,
            g + 4.,
            [34., 8.4],
        );
        s.block(LIME, [0., 0., 31., 8.], g + 3., g + 3.6);
        s.block([152, 128, 98], [0., 0., 32., 7.4], g + 3.9, g + 4.15);
        s.beam(
            OAK,
            Vec3::new(16., g + 4., 0.),
            Vec3::new(25., g + 7., 0.),
            0.3,
        );
        for (x, h) in [(9., 24.), (-1., 26.), (-12., 19.)] {
            s.beam(OAK, Vec3::new(x, g + 4., 0.), Vec3::new(x, g + h, 0.), 0.3);
            for (k, w) in [(0.42, 7.), (0.64, 5.6), (0.84, 4.)] {
                s.beam(
                    OAK,
                    Vec3::new(x, g + k * h, -w),
                    Vec3::new(x, g + k * h, w),
                    0.16,
                );
                s.block(
                    LIME,
                    [x, 0., 0.7, 1.8 * w],
                    g + k * h - 0.7,
                    g + k * h - 0.1,
                );
            }
        }
        // They're boiling something. You can smell it from up here.
        s.block([152, 82, 62], [4., 0., 3., 3.4], g + 4., g + 5.6);
        for (i, r) in [1., 1.5, 2.1].into_iter().enumerate() {
            let k = i as f32;
            s.boulder(
                [92, 88, 86],
                Vec2::new(3. - 2. * k, 1.6 * k),
                g + 8. + 3.6 * k,
                r,
            );
        }
        folk(s, &[(6.6, 1.), (6., -1.6), (-8., 0.)], g + 4.1);
    });
    for (x, z) in [(-40., 2.), (-52., -8.)] {
        canoe(
            s,
            LIME,
            p + Vec2::new(x, z),
            2.9,
            &[(-2., 0.), (-0.8, 0.), (0.6, 0.), (2., 0.)],
        );
    }
}
