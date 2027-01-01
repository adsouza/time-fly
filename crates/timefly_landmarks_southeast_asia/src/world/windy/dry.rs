//! Three wide places without much water: a hill with somebody important under it, a lot of sand, and a
//! bridge that isn't for the people on top.
use super::*;

/// The Ukok plateau, in the Altai. The hill's very small. What's under it isn't.
pub(super) fn ukok(s: &mut Site) {
    let phase = s.phase.unwrap_or("left");
    let half = [180., 160.];
    let high = |p: Vec2| {
        2. + 36.
            * ease(-50., -100., p.y + 8. * (0.04 * p.x).sin())
            * (0.8 + 0.2 * (0.05 * p.x).sin())
            + 0.8 * wobble(p, 0.06, 0.05)
    };
    ground(s, half, [110, 98], high, |p, y, _| {
        let c = mix(STEPPE, [172, 152, 92], 0.5 + 0.6 * wobble(p, 0.11, 0.09));
        mix(c, [236, 240, 242], 0.12 * (y - 14.))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let grey = [148, 142, 134];
    let y = lo(Vec2::ZERO);
    let ring = |s: &mut Site, from: f32, tall: f32| {
        for i in 0..s.steps(150, 90, 44) {
            let r = from + (11. - from) * odd(i + 9).sqrt();
            let p = Vec2::from_angle(TAU * odd(i + 409)) * r;
            let top = tall * (1. - (r / 11.5).powi(2));
            s.boulder(
                tone(grey, (i % 5) as i32 * 6 - 12),
                p,
                lo(p) + top,
                0.9 + 0.7 * odd(i + 809),
            );
        }
    };
    match phase {
        "burial" => {
            // A house made of logs, for underneath. There's a hole waiting for it.
            s.block([92, 74, 56], [0., 0., 9., 7.], y - 0.3, y + 0.34);
            for k in 0..4 {
                let q = y + 0.4 + 0.42 * k as f32;
                for z in [-2.2, 2.2] {
                    s.rod(OAK, Vec3::new(-3.2, q, z), Vec3::new(3.2, q, z), 0.22);
                }
                for x in [-2.8, 2.8] {
                    s.rod(
                        OAK,
                        Vec3::new(x, q + 0.2, -2.6),
                        Vec3::new(x, q + 0.2, 2.6),
                        0.22,
                    );
                }
            }
            s.ridged([122, 98, 72], [-9., 0., 5., 8.], y - 0.2, 1.8);
            for i in 0..6 {
                let p = Vec2::new(8. + 3.4 * (i % 3) as f32, -5. + 5. * (i / 3) as f32);
                griffin(s, p, 3. + 0.2 * i as f32, lo(p));
            }
            folk(
                s,
                &[
                    (-2., 6.),
                    (1., 7.),
                    (4., 6.4),
                    (-5., 7.),
                    (6., 9.),
                    (-8., 7.),
                ],
                y,
            );
            for (x, z) in [(-44., 30.), (-30., 40.), (-56., 44.)] {
                let p = Vec2::new(x, z);
                s.post(
                    [176, 142, 98],
                    p,
                    &[(2.6, lo(p) - 0.3), (0.2, lo(p) + 4.6)],
                    s.steps(9, 7, 5),
                );
            }
        }
        "mound" => {
            ring(s, 0., 1.5);
            // Tall stones in a row, going off to the east. Everybody important gets some.
            for i in 0..7 {
                let p = Vec2::new(18. + 4. * i as f32, 0.6 * (i % 2) as f32);
                s.block(grey, [p.x, p.y, 0.5, 0.3], lo(p) - 0.3, lo(p) + 1.3);
            }
        }
        "left" => {
            ring(s, 5.6, 0.7);
            for i in 0..4 {
                let p = Vec2::new(18. + 4. * i as f32, 0.6 * (i % 2) as f32);
                s.block(grey, [p.x, p.y, 0.5, 0.3], lo(p) - 0.3, lo(p) + 1.);
            }
        }
        _ => {}
    }
    let sheep = Vec2::new(60., 40.);
    if phase == "mound" || phase == "left" {
        let c = [[232, 226, 210], [92, 78, 70]];
        herd(
            s,
            c,
            [sheep, Vec2::new(34., 18.)],
            26,
            0.4,
            lo,
            [0.9, 0.5, 0.5, 0.3],
        );
        ger(s, Vec2::new(84., 62.), lo(Vec2::new(84., 62.)));
    } else {
        let c = [[176, 142, 102], [152, 118, 84]];
        herd(
            s,
            c,
            [sheep, Vec2::new(40., 22.)],
            14,
            0.4,
            lo,
            [1.7, 0.6, 0.7, 0.9],
        );
    }
}

/// A horse, dressed up as a griffin. It's got leather horns on. It's going to be ever so good about it.
fn griffin(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let c = [158, 92, 52];
    beast(s, c, p, turn, lo, [1.6, 0.6, 0.7], 0.8);
    if s.near() {
        s.placed(p, turn, |s| {
            s.beam(
                c,
                Vec3::new(0.7, lo + 1.3, 0.),
                Vec3::new(1.2, lo + 1.9, 0.),
                0.17,
            );
            s.beam(
                c,
                Vec3::new(1.1, lo + 1.92, 0.),
                Vec3::new(1.6, lo + 1.7, 0.),
                0.12,
            );
            s.block([186, 46, 42], [0., 0., 0.9, 0.64], lo + 1.44, lo + 1.56);
            for z in [-0.1, 0.1] {
                s.beam(
                    [226, 178, 72],
                    Vec3::new(1.15, lo + 2., z),
                    Vec3::new(0.9, lo + 2.6, 3. * z),
                    0.05,
                );
            }
        });
    }
}

/// Tsugeer Els, by Uvs Nuur. It's the furthest north that sand like this has got, and it isn't sorry.
pub(super) fn dunes(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [230., 210.];
    let stream = [
        (-230., 64., 2.4),
        (-120., 84., 3.),
        (-20., 66., 3.),
        (90., 92., 3.4),
        (230., 78., 3.6),
    ];
    // Each one's got a slow side and a quick side, and the wind's always changing which one it meant.
    let sand = |p: Vec2| {
        let t = p.y + 0.22 * p.x + 13. * (0.026 * p.x).sin() + 4. * (0.07 * p.x + 1.).sin();
        let u = (t / 47.).rem_euclid(1.);
        let k = if u < 0.7 {
            ease(0., 0.7, u)
        } else {
            ease(1., 0.7, u)
        };
        k * (13. + 6. * (0.019 * p.x + 0.9 * (t / 47.).floor()).sin())
    };
    let high = |p: Vec2| {
        let t = ease(46., 14., p.y + 8. * (0.05 * p.x).sin());
        1.6 + t * (4. + sand(p)) + 1.6 * ease(0., 12., along(p, &stream))
    };
    ground(s, half, [150, 137], high, |p, _, _| {
        let w = along(p, &stream);
        if w < 0. {
            return LAKE;
        }
        let t = ease(46., 14., p.y + 8. * (0.05 * p.x).sin());
        let grass = mix([112, 142, 72], STEPPE, w / 24.);
        mix(
            grass,
            mix(
                [226, 192, 132],
                [212, 172, 112],
                0.5 + 0.5 * wobble(p, 0.05, 0.31),
            ),
            1.3 * t,
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    for i in 0..s.steps(70, 50, 30) {
        let x = -170. + 340. * odd(i + 7);
        let p = Vec2::new(x, 72. + 34. * odd(i + 707));
        if along(p, &stream) > 2. && Vec2::new(p.x + 10., p.y - 118.).length() > 40. {
            tree(s, [132, 152, 76], p, lo(p), 6. + 4. * odd(i + 1407));
        }
    }
    let y = lo(Vec2::new(0., 120.));
    if phase != "quiet" {
        // A heap of stones, with a fence of stones to keep it in.
        for (x, z, r) in [(-62., 116., 8.), (-34., 122., 5.), (66., 120., 6.)] {
            let p = Vec2::new(x, z);
            for i in 0..s.steps(46, 30, 16) {
                let q = r * 0.6 * odd(i + 31).sqrt();
                let v = p + q * Vec2::from_angle(TAU * odd(i + 331));
                s.boulder(
                    tone([142, 132, 122], (i % 4) as i32 * 7 - 10),
                    v,
                    lo(v) + 0.26 * (r - 1.6 * q),
                    1. + 0.4 * odd(i + 631),
                );
            }
            for i in 0..s.steps(28, 20, 12) {
                let v = p + 1.4 * r * Vec2::from_angle(0.2244 * i as f32);
                s.boulder([132, 122, 112], v, lo(v) + 0.2, 0.5);
            }
        }
    }
    match phase {
        "mounds" => {
            let who: Vec<_> = (0..7).map(|i| (-70. + 4. * i as f32, 131.)).collect();
            folk(s, &who, lo(Vec2::new(-58., 131.)));
        }
        "herders" | "now" => {
            for i in 0..5 {
                let p = Vec2::new(-14. + 11. * i as f32, 112. + 7. * (i % 2) as f32);
                ger(s, p, lo(p));
            }
            folk(s, &[(-10., 124.), (4., 125.), (16., 124.), (26., 126.)], y);
        }
        _ => {}
    }
    for i in 0..9 {
        let p = Vec2::new(-96. + 9. * i as f32, 24. + 3. * (0.9 * i as f32).sin());
        camel(s, p, 0.12, lo(p));
    }
}

/// A camel with two humps, which is the right number up here.
fn camel(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    let c = [176, 132, 88];
    beast(s, c, p, turn, lo, [2.2, 0.8, 0.8], 1.1);
    if s.near() {
        s.placed(p, turn, |s| {
            for x in [-0.42, 0.4] {
                s.boulder(tone(c, -12), Vec2::new(x, 0.), lo + 2.1, 0.4);
            }
            s.beam(
                c,
                Vec3::new(1.1, lo + 1.5, 0.),
                Vec3::new(1.8, lo + 2.5, 0.),
                0.2,
            );
            s.beam(
                c,
                Vec3::new(1.7, lo + 2.5, 0.),
                Vec3::new(2.2, lo + 2.4, 0.),
                0.17,
            );
        });
    }
}

/// Hoh Xil. Every summer the antelopes go to have their babies. Somebody's put a railway in the way, and
/// then thought about it, and picked it up.
pub(super) fn wubei(s: &mut Site) {
    let phase = s.phase.unwrap_or("bridge");
    let half = [280., 180.];
    let brook = [
        (16., -86., 2.2),
        (4., -40., 3.),
        (-12., 50., 3.),
        (10., 180., 3.4),
    ];
    let high = |p: Vec2| {
        2. + 30.
            * ease(-90., -150., p.y + 9. * (0.03 * p.x).sin())
            * (0.7 + 0.3 * (0.05 * p.x).sin())
            + 0.9 * wobble(p, 0.05, 0.06)
            + 1.2 * ease(0., 9., along(p, &brook))
    };
    ground(s, half, [140, 90], high, |p, y, _| {
        if along(p, &brook) < 0. {
            return [132, 158, 162];
        }
        let c = mix(
            [172, 146, 104],
            [152, 146, 92],
            0.5 + 0.6 * wobble(p, 0.12, 0.1),
        );
        mix(c, [240, 242, 244], 0.14 * (y - 15.))
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let c = [[206, 166, 122], [222, 192, 152]];
    let size = [1.2, 0.42, 0.5, 0.72];
    let up = -0.5 * PI;
    match phase {
        "hunted" => {
            herd(
                s,
                c,
                [Vec2::new(30., 20.), Vec2::new(30., 24.)],
                7,
                up,
                lo,
                size,
            );
            for x in [-92., -86.] {
                let p = Vec2::new(x, 60.);
                tent(s, [112, 122, 92], [p.x, p.y], lo(p));
            }
        }
        _ => {
            herd(
                s,
                c,
                [Vec2::new(0., 20.), Vec2::new(66., 90.)],
                170,
                up,
                lo,
                size,
            );
            for (x, z) in [(-88., 60.), (-94., 66.)] {
                let p = Vec2::new(x, z);
                beast(s, [122, 116, 108], p, -0.7, lo(p), [1.1, 0.34, 0.4], 0.5);
            }
        }
    }
    if phase != "bridge" {
        return;
    }
    let stone = [186, 182, 174];
    let rise = |x: f32| 1.2 + 9.6 * ease(214., 128., x.abs());
    let n = 36;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| -252. + 14. * k as f32);
        let [p, q] = [a, b].map(|x| Vec3::new(x, rise(x), 0.));
        s.beam(stone, p - 0.9 * Vec3::Y, q - 0.9 * Vec3::Y, 0.9);
        for z in [-2., 2.] {
            let side = Vec3::new(0., -0.5, z);
            s.beam(stone, p + side, q + side, 0.5);
        }
        for z in [-0.75, 0.75] {
            let side = Vec3::new(0., 0.12, z);
            s.rod(SOOT, p + side, q + side, 0.09);
        }
        if rise(a) > 4. {
            let foot = lo(Vec2::new(a, 0.));
            s.block(stone, [a, 0., 1.6, 3.4], foot - 1., rise(a) - 1.2);
        }
    }
    let y = rise(0.) + 0.24;
    for i in 0..6 {
        let x = 86. - 27. * i as f32;
        let c = if i == 0 { [52, 112, 82] } else { [46, 92, 72] };
        s.block(c, [x, 0., 25.6, 2.9], y + 0.6, y + 3.7);
        s.ridged([172, 176, 174], [x, 0., 25.6, 2.9], y + 3.7, 0.5);
        s.block([232, 196, 72], [x, 0., 25.64, 2.96], y + 1.2, y + 1.36);
        if i > 0 {
            s.block(SOOT, [x, 0., 22., 2.98], y + 2., y + 2.9);
        }
        for k in [-9., 9.] {
            s.block(SOOT, [x + k, 0., 3., 2.2], y, y + 0.7);
        }
    }
    let p = Vec2::new(-120., 60.);
    s.block(OAK, [p.x, p.y, 12., 6.], lo(p) - 0.4, lo(p) + 1.6);
    folk(
        s,
        &[(-124., 58.), (-121., 58.6), (-118., 58.), (-116., 60.)],
        lo(p) + 1.6,
    );
}
