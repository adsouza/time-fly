//! Hills with holes in, and what comes out of the holes.
use super::*;

/// Puts a sheet of water over the edge at `x`, looking for the edge from `from` and going back. Says where it landed.
fn spill(
    s: &mut Site,
    high: &dyn Fn(Vec2) -> f32,
    [x, from]: [f32; 2],
    [top, foot]: [f32; 2],
    wide: f32,
) -> Vec3 {
    let mut z = from;
    while high(Vec2::new(x, z)) < top && z > from - 90. {
        z -= 1.;
    }
    let y = high(Vec2::new(x, z));
    s.block([142, 176, 176], [x, z - 6., wide, 16.], y - 2., y + 0.4);
    let throw = 0.2 * (y - foot) + 3.;
    s.waterfall(Fall {
        lip: Vec3::new(x, y + 0.3, z + 2.),
        out: Vec2::Y,
        wide,
        drop: y - foot,
        throw,
    });
    Vec3::new(x, foot, z + 2. + throw)
}

/// The Nyakazu fault. The hill came undone down the middle. It's called a fault but nobody's saying whose.
pub(super) fn nyakazu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [320., 320.];
    let gap = |p: Vec2| {
        let mid = 20. * (0.014 * p.y).sin();
        let w = 20. + 0.13 * (p.y + 170.).max(0.);
        (p.x - mid).abs().max(-150. - p.y) - w + 7. * slow(p, 0.05)
    };
    let high = move |p: Vec2| {
        let side = ease(314., 250., p.x.abs()) * ease(-314., -250., p.y) * ease(314., 190., p.y);
        let wall = 128. * ease(-6., 16., gap(p));
        LOW + side * (4. + 16. * ease(-46., -8., gap(p)) + wall + 3. * slow(p, 0.03)).max(0.)
    };
    ground(s, half, [132, 132], high, |p, y, steep| {
        if steep > 1.2 {
            let t = 0.5 + 0.9 * (0.21 * y + 1.4 * slow(p, 0.03)).sin() * 0.5;
            return mix([196, 176, 156], [142, 122, 112], t);
        }
        if gap(p) < 0. {
            return mix([62, 102, 56], [92, 122, 66], 0.5 + 0.8 * slow(p, 0.05));
        }
        mix([156, 146, 86], [172, 132, 92], 0.5 + 0.8 * slow(p, 0.03))
    });
    spill(s, &high, [-4., -158.], [LOW + 138., LOW + 20.], 4.);
    for i in 0..s.steps(120, 80, 34) {
        let z = -130. + 300. * odd(i);
        let w = 16. + 0.11 * (z + 170.);
        let p = Vec2::new(20. * (0.014 * z).sin() + w * (2. * odd(i + 130) - 1.), z);
        bush(s, p, high(p), 7. + 5. * odd(i + 9), i);
    }
    let top = Vec2::new(-96., -30.);
    let y = high(top);
    if now {
        folk(
            s,
            &[(-74., -30.), (-75., -28.), (-76., -31.)],
            high(Vec2::new(-75., -30.)),
        );
        for i in 0..5 {
            let p = top + Vec2::new(-22. + 9. * i as f32, -30. + 9. * odd(i));
            cow(s, p, 6. * odd(i), high(p), i);
        }
    } else {
        // Some soldiers had a camp up here, a long way from home. You couldn't creep up on them from that side.
        for i in 0..6 {
            let p = top + Vec2::new(-26. + 9. * (i % 3) as f32, -8. + 10. * (i / 3) as f32);
            s.ridged([226, 216, 192], [p.x, p.y, 5., 4.], high(p) - 0.2, 2.6);
        }
        s.rod(
            [152, 126, 96],
            Vec3::new(-88., y - 1., -14.),
            Vec3::new(-88., y + 8., -14.),
            0.08,
        );
        folk(
            s,
            &[(-92., -14.), (-90., -13.), (-84., -22.)],
            high(Vec2::new(-90., -15.)),
        );
    }
    wood(s, half, if now { 90 } else { 130 }, 7., high, |p| {
        gap(p) < 22. || slow(p, 0.03) > 0.4 || p.distance(top) < 40.
    });
    let p = Vec2::new(-120., -110.);
    bush(s, p, high(p), 15., 1);
}

/// Karera. One river goes over, and another river goes over next to it to keep it company, and then they both go over
/// again.
pub(super) fn karera(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 190.];
    let first = |p: Vec2| p.y + 66. + 7. * slow(Vec2::new(p.x, 4.), 0.05);
    let second = |p: Vec2| p.y - 34. + 7. * slow(Vec2::new(p.x, 9.), 0.06);
    let hollow = |p: Vec2| p.x.abs() - 46. - 14. * ease(40., 120., p.y);
    let high = move |p: Vec2| {
        let side = ease(186., 130., p.x.abs()) * ease(-186., -136., p.y) * ease(186., 130., p.y);
        let bank = 24. * ease(-6., 40., hollow(p));
        let steps = 46. * ease(5., -7., first(p)) + 28. * ease(5., -7., second(p));
        let h = (4. + steps + bank * ease(-30., 30., first(p))).max(0.);
        LOW + side * (h + 1.6 * slow(p, 0.06) * ease(0., 20., hollow(p))).max(0.)
    };
    let run = |p: Vec2| {
        if first(p) > 0. {
            return (p.x - 9. * (0.05 * p.y).sin()).abs();
        }
        (p.x + 22.).abs().min((p.x - 20.).abs())
    };
    ground(s, half, [116, 116], high, |p, _, steep| {
        if steep > 1.3 {
            return mix([122, 108, 96], [86, 80, 74], 0.5 + 0.8 * slow(p, 0.1));
        }
        if run(p) < 3.6 {
            return [122, 162, 162];
        }
        if hollow(p) < 20. && first(p) > -4. {
            return mix([66, 112, 56], [96, 132, 66], 0.5 + 0.8 * slow(p, 0.06));
        }
        mix([132, 146, 76], [166, 146, 92], 0.5 + 0.8 * slow(p, 0.04))
    });
    let mid = LOW + 30.;
    spill(s, &high, [-22., -56.], [LOW + 76., mid + 2.], 7.);
    spill(s, &high, [20., -56.], [LOW + 76., mid + 2.], 4.5);
    spill(s, &high, [7., 44.], [LOW + 30., LOW + 5.], 9.);
    for i in 0..s.steps(26, 18, 8) {
        let p = Vec2::new(-34. + 68. * odd(i), -48. + 130. * odd(i + 26));
        if first(p) > 12. && !(0. ..14.).contains(&(second(p) + 8.)) {
            s.boulder([112, 104, 98], p, high(p) - 0.9, 1. + 1.5 * odd(i));
        }
    }
    wood(s, half, if now { 210 } else { 270 }, 10., high, |p| {
        run(p) < 11.
            || first(p).abs() < 12. && p.x.abs() < 50.
            || second(p).abs() < 12.
            || (hollow(p) > 20. && slow(p, 0.03) > 0.1)
    });
    let p = Vec2::new(-58., -92.);
    bush(s, p, high(p), 18., 1);
    if now {
        let p = Vec2::new(-16., 78.);
        folk(s, &[(-16., 78.), (-14.5, 79.), (-18., 80.)], high(p));
    } else {
        for i in 0..5 {
            let p = Vec2::new(-26. + 6. * i as f32, 76. + 9. * odd(i));
            beast(s, KOB, p, 6. * odd(i), high(p));
        }
    }
}

/// The Kibira. It's so high up that the trees are in the clouds, and it's so wet that the trees have got plants on them,
/// and the plants have got plants on them.
pub(super) fn kibira(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [210., 190.];
    let edge = |p: Vec2| p.y - 70. + 12. * slow(p, 0.03);
    let high = move |p: Vec2| {
        let side = ease(206., 140., p.x.abs()) * ease(-186., -120., p.y) * ease(186., 110., p.y);
        let hills = 44. * ease(110., -70., p.y) * (1. + 0.3 * slow(p, 0.022));
        LOW + side * (6. + hills).max(0.)
    };
    ground(s, half, [110, 100], high, |p, _, _| {
        if now && edge(p) > 4. {
            // That's tea, in rows, with a haircut.
            let row = (0.36 * p.y).sin() > -0.5;
            return if row { [96, 152, 66] } else { [122, 122, 72] };
        }
        mix([56, 92, 52], [82, 112, 58], 0.5 + 0.8 * slow(p, 0.05))
    });
    forest(s, half, if now { 280 } else { 330 }, high, |p| {
        (now && edge(p) > -4.) || p.distance(Vec2::new(10., 44.)) < 17.
    });
    for i in 0..s.steps(150, 90, 0) {
        // And that's bamboo. It's grass that got the wrong idea.
        let p = Vec2::new(-90. + 50. * odd(i), 10. + 40. * odd(i + 150));
        let y = high(p);
        let v = 0.9 * Vec2::from_angle(6. * odd(i));
        let tip = Vec3::new(p.x + v.x, y + 6. + 3. * odd(i), p.y + v.y);
        s.rod([132, 156, 86], Vec3::new(p.x, y - 0.3, p.y), tip, 0.12);
    }
    for i in 0..if now { 6 } else { 9 } {
        let p = Vec2::new(0. + 3.4 * (i % 4) as f32, 39. + 4. * (i / 4) as f32);
        ape(
            s,
            p,
            1.2 + 1.4 * odd(i),
            high(p),
            0.8 + 0.3 * odd(i),
            [58, 52, 50],
        );
    }
    if now {
        let all: Vec<_> = (0..9)
            .map(|i| (-70. + 15. * i as f32, 92. + 12. * odd(i)))
            .collect();
        for q in all {
            folk(s, &[q], high(q.into()));
        }
    } else {
        for i in 0..4 {
            let p = Vec2::new(-40. + 12. * i as f32, 92. + 8. * odd(i));
            elephant(s, p, 0.3, high(p), if i == 2 { 0.5 } else { 0.9 });
        }
    }
}

/// The Ruvubu. It means the river with hippos in. It's the most sensible name of anything.
pub(super) fn ruvubu(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [230., 180.];
    let river = |p: Vec2| (p.y - 24. - 34. * (0.017 * p.x).sin()).abs() - 15.;
    let high = move |p: Vec2| {
        let side = ease(226., 180., p.x.abs()) * ease(-176., -130., p.y) * ease(176., 130., p.y);
        let d = river(p);
        LOW + side
            * ease(0., 6., d)
            * (1.6 + 1.4 * ease(20., 50., d) + 20. * ease(60., 130., d) + 0.5 * slow(p, 0.05))
    };
    ground(s, half, [132, 104], high, |p, _, _| {
        let d = river(p);
        if d < 1. {
            return mix([132, 118, 82], [102, 106, 82], ease(0., -14., d));
        }
        let wet = [92, 136, 66];
        let dry = mix([162, 152, 82], [136, 142, 76], 0.5 + 0.8 * slow(p, 0.035));
        mix(wet, dry, ease(8., 30., d))
    });
    for i in 0..if now { 12 } else { 20 } {
        let x = -60. + 9. * i as f32;
        let p = Vec2::new(x, 24. + 34. * (0.017 * x).sin() + 16. * (odd(i) - 0.5));
        hippo(s, p, 6. * odd(i), LOW);
    }
    for i in 0..3 {
        let x = 60. + 8. * i as f32;
        let p = Vec2::new(x, 24. + 34. * (0.017 * x).sin() - 20.);
        croc(s, p, 0.3, high(p));
    }
    for i in 0..if now { 10 } else { 24 } {
        // Buffalo. They look at you like you owe them money.
        let p = Vec2::new(-90. + 9. * (i % 8) as f32, -46. + 11. * (i / 8) as f32);
        let p = p + 5. * Vec2::new(odd(i), odd(i + 40));
        let b = Beast {
            coat: [84, 76, 72],
            size: [2.4, 1.4, 0.9],
            horns: 0.5,
        };
        beast(s, b, p, 6. * odd(i), high(p));
    }
    for i in 0..9 {
        let p = Vec2::new(40. + 8. * i as f32, -30. + 20. * odd(i));
        beast(s, KOB, p, 6. * odd(i), high(p));
    }
    for i in 0..s.steps(160, 90, 0) {
        // Papyrus, all along the edge.
        let x = -170. + 340. * odd(i);
        let side = if i % 2 == 0 { 1. } else { -1. };
        let p = Vec2::new(
            x,
            24. + 34. * (0.017 * x).sin() + side * (18. + 3. * odd(i + 9)),
        );
        let y = high(p);
        s.post(
            [112, 152, 72],
            p,
            &[(0.1, y - 0.3), (0.5, y + 2.6), (0.1, y + 3.)],
            5,
        );
    }
    if !now {
        for i in 0..5 {
            let p = Vec2::new(-20. + 11. * i as f32, 92. + 12. * odd(i));
            elephant(s, p, 0.4, high(p), if i == 3 { 0.5 } else { 1. });
        }
    } else {
        folk(s, &[(-10., 88.), (-8., 88.6)], high(Vec2::new(-9., 88.)));
    }
    wood(s, half, 130, 8., high, |p| {
        river(p) < 24. || slow(p, 0.03) > 0.2
    });
    let p = Vec2::new(-60., -118.);
    bush(s, p, high(p), 14., 1);
}

/// Rwihinda, the lake of birds. The islands float. You leave them on one side at night and in the morning they've gone
/// over to see what's on the other.
pub(super) fn rwihinda(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [190., 170.];
    let isles = [
        (-60., -40., 21.),
        (-8., -66., 12.),
        (34., -20., 24.),
        (-34., 30., 14.),
        (84., 34., 15.),
        (24., 66., 17.),
        (-100., 20., 11.),
    ];
    let inside = |p: Vec2| {
        isles
            .iter()
            .map(|&(x, z, r)| p.distance(Vec2::new(x, z)) - r + 2.4 * slow(p, 0.16))
            .fold(f32::MAX, f32::min)
    };
    let high = move |p: Vec2| LOW + 0.9 * ease(0., -3., inside(p));
    ground(s, half, [124, 110], high, |p, _, _| {
        if inside(p) < 0. {
            return mix([96, 142, 62], [142, 152, 76], 0.5 + 0.8 * slow(p, 0.1));
        }
        mix([72, 116, 122], [42, 86, 106], 0.5 + 0.7 * slow(p, 0.02))
    });
    let n = s.steps(330, 190, 80);
    for i in 0..n {
        let (x, z, r) = isles[i % 7];
        let v = Vec2::from_angle(2.4 * i as f32) * (0.84 * r * odd(i + 70).sqrt());
        let p = Vec2::new(x, z) + v;
        let y = LOW + 0.7;
        let h = if i == 2 { 5. } else { 3. + 1.4 * odd(i) };
        let rows = [
            (0.16, y - 0.4),
            (0.2, y + 0.7 * h),
            (0.9, y + 0.94 * h),
            (0.2, y + h),
        ];
        s.post(tone([112, 156, 76], (i % 4) as i32 * 9 - 14), p, &rows, 5);
    }
    for i in 0..if now { 26 } else { 46 } {
        let (x, z, r) = isles[i % 7];
        let p = Vec2::new(x, z) + Vec2::from_angle(1.7 * i as f32) * (r + 1. + 5. * odd(i));
        let c = [WHITE, [62, 58, 60], [152, 106, 76]][i % 3];
        bird(
            s,
            c,
            p,
            6. * odd(i),
            high(p) - 0.05,
            if i % 3 == 2 { 0. } else { 0.5 },
        );
    }
    // Pelicans. They've brought a bag.
    for i in 0..if now { 2 } else { 9 } {
        let p = Vec2::new(-20. + 5. * (i % 3) as f32, -6. + 5. * (i / 3) as f32);
        if s.near() {
            s.placed(p, 0.6 * i as f32, |s| {
                s.boulder(WHITE, Vec2::ZERO, LOW - 0.1, 0.6);
                s.block(WHITE, [0.5, 0., 0.2, 0.2], LOW + 0.5, LOW + 1.3);
                s.block([236, 186, 112], [0.9, 0., 0.7, 0.14], LOW + 1., LOW + 1.2);
            });
        }
    }
    canoe(s, Vec2::new(0., 20.), 0.5, LOW);
    if now {
        canoe(s, Vec2::new(60., 76.), 2.2, LOW);
    }
}
