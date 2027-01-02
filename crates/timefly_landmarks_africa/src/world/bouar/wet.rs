//! Water that's stopped, water that's falling off something, and water that's sitting in a hole.
use super::*;

/// A shoebill. It's as tall as a boy and it's got a shoe on its face. It doesn't move. I waited.
fn shoebill(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [132, 142, 156];
    s.placed(p, turn, |s| {
        for z in [-0.1, 0.1] {
            s.block([72, 70, 72], [0., z, 0.05, 0.05], lo - 0.1, lo + 0.6);
        }
        s.boulder(c, Vec2::ZERO, lo + 0.5, 0.26);
        s.block(c, [0.14, 0., 0.14, 0.14], lo + 0.8, lo + 1.2);
        s.boulder(c, Vec2::new(0.16, 0.), lo + 1.14, 0.14);
        s.block([216, 186, 126], [0.38, 0., 0.3, 0.16], lo + 1.12, lo + 1.3);
    });
}

/// The Sudd. The Nile gets here and lies down.
pub(super) fn sudd(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [260., 220.];
    let cut = |p: Vec2| {
        let a = (p.y - 20. - 42. * (0.014 * p.x).sin()).abs() - 13.;
        let b = (p.x + 50. + 30. * (0.02 * p.y).sin()).abs() - 8.;
        let c = (p.y + 92. - 20. * (0.02 * p.x).cos()).abs() - 9.;
        a.min(b).min(c)
    };
    let camp = Vec2::new(64., -36.);
    let isle = |p: Vec2| ease(46., 30., (p - camp).length() + 4. * slow(p, 0.1));
    let high = move |p: Vec2| {
        let side = ease(256., 214., p.x.abs()) * ease(216., 174., p.y.abs());
        LOW + side * (0.8 * ease(0., 4., cut(p)) + 1.3 * isle(p))
    };
    ground(s, half, [132, 112], high, |p, _, _| {
        if cut(p) < 1.4 && isle(p) < 0.4 {
            return mix([76, 106, 112], [56, 84, 96], 0.5 + 0.7 * slow(p, 0.02));
        }
        let reed = mix([92, 142, 62], [132, 156, 76], 0.5 + 0.8 * slow(p, 0.03));
        mix(reed, [176, 146, 106], isle(p))
    });
    let n = s.steps(1500, 800, 260);
    for i in 0..n {
        let v = Vec2::from_angle(2.4 * i as f32) * odd(i + 500).sqrt();
        let p = v * Vec2::new(190., 158.);
        let d = cut(p);
        if d < 2. || d > 15. || isle(p) > 0.1 {
            continue;
        }
        let y = high(p);
        let h = 2.8 + 1.6 * odd(i);
        let rows = [
            (0.2, y - 0.3),
            (0.24, y + 0.7 * h),
            (1., y + 0.94 * h),
            (0.2, y + h),
        ];
        s.post(tone([104, 150, 70], (i % 4) as i32 * 9 - 14), p, &rows, 5);
    }
    // The cow camp. Everybody's got somewhere to be tied up and there's a smoky fire to keep off me.
    let y = LOW + 2.1;
    for i in 0..if now { 26 } else { 34 } {
        let p = camp + Vec2::from_angle(2.4 * i as f32) * (6. + 18. * odd(i));
        cow(s, p, 6. * odd(i + 60), high(p), i);
        if s.near() {
            s.block(
                OAK,
                [p.x + 1.6, p.y, 0.1, 0.1],
                high(p) - 0.2,
                high(p) + 0.7,
            );
        }
    }
    for i in 0..5 {
        let p = camp + Vec2::from_angle(1.3 * i as f32) * 27.;
        let y = high(p);
        s.post(
            THATCH,
            p,
            &[(2.5, y - 0.2), (2.1, y + 1.3), (0., y + 3.2)],
            9,
        );
    }
    for v in [Vec2::new(-4., 3.), Vec2::new(5., -6.)] {
        let p = camp + v;
        s.post(
            [202, 200, 196],
            p,
            &[(0.5, y - 0.1), (0.3, y + 0.4), (0., y + 0.7)],
            7,
        );
        folk(s, &[(p.x + 1.4, p.y), (p.x + 1.2, p.y + 1.3)], y);
    }
    let lechwe = Beast {
        coat: [92, 62, 50],
        size: [1.4, 0.9, 0.42],
        horns: 0.8,
    };
    for i in 0..if now { 24 } else { 40 } {
        let p = Vec2::new(-20. + 9. * (i % 9) as f32, 66. + 8. * (i / 9) as f32);
        let p = p + 5. * Vec2::new(odd(i), odd(i + 31));
        if cut(p) > 2. {
            beast(s, lechwe, p, 6. * odd(i), high(p));
        }
    }
    for i in 0..5 {
        let p = Vec2::new(
            -10. + 15. * i as f32,
            20. + 42. * (0.014 * (-10. + 15. * i as f32)).sin() + 16.,
        );
        shoebill(s, p, 1.2 + i as f32, high(p));
    }
    for i in 0..5 {
        let x = -110. + 9. * i as f32;
        hippo(
            s,
            Vec2::new(x, 20. + 42. * (0.014 * x).sin() + 5. * odd(i)),
            6. * odd(i),
            LOW,
        );
    }
    if !now {
        for i in 0..7 {
            let p = Vec2::new(-130. + 8. * i as f32, 76. + 9. * odd(i));
            elephant(s, p, 0.3, high(p), if i == 4 { 0.5 } else { 1. });
        }
    }
    canoe(s, Vec2::new(30., 20. + 42. * 0.42_f32.sin()), 0.4, LOW);
    for (x, z, h) in [(92., -30., 9.), (52., -62., 7.)] {
        let p = Vec2::new(x, z);
        bush(s, p, high(p), h, 2);
    }
}

/// The Mbi falls. It goes under the bridge looking perfectly all right.
pub(super) fn mbi(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 190.];
    let lip = |p: Vec2| p.y + 52. + 6. * slow(Vec2::new(p.x, 3.), 0.06);
    let low = |p: Vec2| p.y - 30. + 5. * slow(Vec2::new(p.x, 8.), 0.07);
    let gorge = |p: Vec2| p.x.abs() - 44. - 8. * slow(p, 0.03);
    let high = move |p: Vec2| {
        let side = ease(186., 132., p.x.abs()) * ease(-186., -136., p.y) * ease(186., 130., p.y);
        let bank = ease(-4., 34., gorge(p)) * ease(-20., 20., lip(p));
        let steps = 30. * ease(4., -6., lip(p)) + 11. * ease(4., -6., low(p));
        let fill = (41. - steps) * 0.8 * bank;
        LOW + side * (4. + steps + fill + 1.2 * slow(p, 0.05)).max(0.)
    };
    let run = |p: Vec2| {
        let mid = if lip(p) > 0. {
            8. * (0.045 * p.y).sin()
        } else {
            0.
        };
        (p.x - mid).abs() - if lip(p) > 0. { 8. } else { 34. }
    };
    ground(s, half, [116, 116], high, |p, _, steep| {
        if steep > 1.2 {
            return mix([116, 96, 82], [82, 76, 70], 0.5 + 0.8 * slow(p, 0.1));
        }
        if run(p) < 0. {
            return mix([132, 152, 142], [112, 132, 122], 0.5 + 0.8 * slow(p, 0.05));
        }
        if gorge(p) < 16. && lip(p) > -4. {
            return mix([62, 108, 54], [92, 128, 62], 0.5 + 0.8 * slow(p, 0.06));
        }
        mix([132, 148, 76], [172, 150, 92], 0.5 + 0.8 * slow(p, 0.04))
    });
    let pool = LOW + 15.;
    for (x, wide) in [(-25., 13.), (-9., 11.), (7., 15.), (26., 16.)] {
        spill(s, &high, [x, -40.], [LOW + 43., pool + 1.], wide);
    }
    spill(
        s,
        &high,
        [8. * 1.18_f32.sin(), 42.],
        [LOW + 13.6, LOW + 4.6],
        13.,
    );
    for i in 0..s.steps(34, 20, 8) {
        let p = Vec2::new(-36. + 72. * odd(i), -36. + 120. * odd(i + 26));
        if lip(p) > 12. && !(-12. ..12.).contains(&low(p)) {
            s.boulder([106, 96, 90], p, high(p) - 0.9, 1. + 1.6 * odd(i));
        }
    }
    wood(s, half, if now { 190 } else { 260 }, 11., high, |p| {
        run(p) < 6.
            || lip(p).abs() < 12. && p.x.abs() < 56.
            || low(p).abs() < 12.
            || gorge(p) > 20. && slow(p, 0.03) > 0.1
    });
    let p = Vec2::new(-66., -84.);
    bush(s, p, high(p), 19., 1);
    if now {
        let p = Vec2::new(-50., -66.);
        folk(s, &[(-50., -66.), (-48.6, -65.4), (-52., -66.)], high(p));
    } else {
        for i in 0..5 {
            let p = Vec2::new(-80. + 7. * i as f32, -104. + 9. * odd(i));
            beast(s, KOB, p, 6. * odd(i), high(p));
        }
    }
}

/// Puts a sheet of water over the edge at `x`, looking for the edge from `from` and going back.
fn spill(
    s: &mut Site,
    high: &dyn Fn(Vec2) -> f32,
    [x, from]: [f32; 2],
    [top, foot]: [f32; 2],
    wide: f32,
) {
    let mut z = from;
    while high(Vec2::new(x, z)) < top && z > from - 90. {
        z -= 1.;
    }
    let y = high(Vec2::new(x, z));
    s.block([142, 166, 156], [x, z - 6., wide, 16.], y - 2., y + 0.4);
    let throw = 0.2 * (y - foot) + 3.;
    s.waterfall(Fall {
        lip: Vec3::new(x, y + 0.3, z + 2.),
        out: Vec2::Y,
        wide,
        drop: y - foot,
        throw,
    });
}

/// The Blue Lake. They took the top of the mountain away in trains, and then they stopped, and it rained.
pub(super) fn blue(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [430., 360.];
    let hole = |p: Vec2| {
        let q = p / Vec2::new(150., 92.);
        q.length() * (1. + 0.08 * slow(p, 0.012))
    };
    let high = move |p: Vec2| {
        let side = ease(424., 300., p.x.abs()) * ease(354., 240., p.y.abs());
        let d = 150. * (hole(p) - 1.).max(0.);
        // Steps, all the way round, like somebody was going to put a lot of cushions on.
        let n = (d / 21.).floor();
        let up = 11. * (n + ease(0.45, 1., d / 21. - n));
        LOW + side * (2. + up.min(66.) + 2. * slow(p, 0.02) * ease(120., 160., d)).max(0.)
    };
    ground(s, half, [148, 124], high, |p, y, steep| {
        let d = 150. * (hole(p) - 1.);
        if d < 2. {
            return if now {
                mix([36, 96, 132], [22, 66, 108], 0.5 + 0.7 * slow(p, 0.01))
            } else {
                [132, 82, 66]
            };
        }
        let bare = mix([156, 96, 76], [122, 82, 76], 0.5 + 0.8 * slow(p, 0.02));
        let bare = if steep > 0.7 { tone(bare, -16) } else { bare };
        let green = mix([62, 112, 56], [96, 136, 66], 0.5 + 0.8 * slow(p, 0.02));
        if y > LOW + 62. || d > 150. {
            return green;
        }
        if now {
            mix(bare, green, 0.5 + 0.9 * slow(p, 0.03))
        } else {
            bare
        }
    });
    if now {
        for i in 0..s.steps(90, 60, 0) {
            let a = Vec2::from_angle(2.4 * i as f32);
            let p = a * Vec2::new(150., 92.) * (1.14 + 0.8 * odd(i));
            bush(s, p, high(p), 5. + 4. * odd(i + 9), i);
        }
        folk(
            s,
            &[(10., 108.), (11.4, 108.6), (8., 109.)],
            high(Vec2::new(10., 108.)),
        );
    } else {
        for i in 0..3 {
            let p = Vec2::new(-70. + 62. * i as f32, -12. + 30. * odd(i));
            digger(s, p, 2. * i as f32, high(p));
        }
        for i in 0..6 {
            let p = Vec2::new(-96. + 34. * i as f32, 30. * (0.9 * i as f32).sin() + 26.);
            lorry(s, p, 0.4 + 0.5 * i as f32, high(p));
        }
    }
    wood(s, half, 260, 17., high, |p| 150. * (hole(p) - 1.) < 142.);
    let p = Vec2::new(-246., -120.);
    bush(s, p, high(p), 24., 1);
}

/// A digger with a bucket on a long arm.
fn digger(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let c: Colour = [232, 176, 62];
        for z in [-2., 2.] {
            s.block(DARK, [0., z, 7., 1.3], lo - 0.2, lo + 1.4);
        }
        s.block(c, [-0.6, 0., 6.4, 4.6], lo + 1.4, lo + 5.4);
        let top = Vec3::new(7.4, lo + 9.4, 0.);
        s.beam(c, Vec3::new(2.4, lo + 2.4, 0.), top, 0.7);
        let low = Vec3::new(9.4, lo + 3.2, 0.);
        s.beam(c, Vec3::new(4.8, lo + 6., 0.), low, 0.5);
        s.block([92, 88, 90], [9.8, 0., 2., 2.4], lo + 1.6, lo + 3.6);
    });
}

/// A very big lorry. Its wheels are taller than anybody.
fn lorry(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    s.placed(p, turn, |s| {
        let c: Colour = [232, 176, 62];
        for x in [-2.2, 2.4] {
            s.block(DARK, [x, 0., 1.9, 4.2], lo - 0.1, lo + 1.8);
        }
        s.taper(c, [-0.8, 0., 5.4, 3.4], lo + 1.8, lo + 3.6, [6.4, 4.4]);
        s.block(c, [3.2, 0., 1.8, 3.4], lo + 1.5, lo + 3.9);
        if s.near() {
            s.boulder([126, 78, 66], Vec2::new(-0.9, 0.), lo + 2.6, 1.7);
        }
    });
}
