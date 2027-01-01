//! Water going down, water going along, and water that can't decide.
use super::*;
use crate::world::falls::Fall;

/// The delta of the Tana: half of it's land, until you go and stand on it. The sea's off along `+x`.
pub(super) fn tana(s: &mut Site) {
    let phase = s.phase.unwrap_or("ramsar");
    let mid = |x: f32| 26. * (0.018 * x).sin() + 6.;
    let off = |p: Vec2| (p.y - mid(p.x)).abs();
    let pond = |p: Vec2| {
        ((p - Vec2::new(-62., -68.)) / Vec2::new(54., 30.)).length() + 0.16 * slow(p, 0.08)
    };
    let isle = |p: Vec2| (p - Vec2::new(-62., -68.)).length() < 11.;
    let high = |p: Vec2| {
        LOW + 0.9
            * ease(13., 19., off(p))
            * ease(0.84, 1.05, pond(p)).max(if isle(p) { 1. } else { 0. })
    };
    let paddy = |p: Vec2| phase != "quiet" && p.x > 8. && p.x < 84. && p.y > 48. && p.y < 92.;
    ground(s, [180., 140.], [128, 100], high, |p, _, _| {
        if off(p) < 14. {
            return [132, 118, 86];
        }
        if pond(p) < 0.92 && !isle(p) {
            return mix(WET, [92, 132, 82], 0.3 + slow(p, 0.13));
        }
        if paddy(p) {
            let edge = (p.x / 19.).fract().min((p.y / 14.6).fract()) < 0.16;
            return if edge { [142, 118, 78] } else { [122, 172, 72] };
        }
        mix([132, 150, 74], [176, 168, 92], 0.5 + 0.7 * slow(p, 0.045))
    });
    // The herons' wood. It's only eleven metres across, and five thousand of them won't hear of anywhere else.
    let c = Vec2::new(-62., -68.);
    for i in 0..s.steps(13, 9, 6) {
        let p = c + Vec2::from_angle(2.4 * i as f32) * 2.6 * (i as f32).sqrt();
        s.tree(p, high(c) - 0.4, 5.5 + 2.5 * odd(i));
        for k in 0..s.steps(3, 0, 0) {
            let q = p + 1.2 * Vec2::from_angle(2.1 * k as f32 + i as f32);
            let col = [[240, 240, 236], [142, 152, 164], [62, 62, 68]][k % 3];
            bird(s, col, q, k as f32, high(c) + 5. + 1.2 * odd(i + k), 0.);
        }
    }
    for i in 0..s.steps(40, 20, 0) {
        let t = odd(i + 90);
        let p = c + Vec2::from_angle(TAU * odd(i + 2)) * (15. + 15. * t);
        bird(s, [240, 240, 236], p, i as f32, LOW, 0.6);
    }
    for i in 0..9 {
        let x = -120. + 26. * i as f32;
        hippo(
            s,
            Vec2::new(x, mid(x) + 6. * (odd(i + 4) - 0.5)),
            i as f32,
            LOW,
        );
    }
    for i in 0..s.steps(46, 30, 12) {
        // Topi. They stand on a small hill if there's a small hill.
        let p = Vec2::new(20. + 120. * odd(i), -104. + 62. * odd(i + 200));
        if (p / Vec2::new(180., 140.)).length() < 0.76 && off(p) > 22. {
            beast(s, KOB_BLACK, p, 0.6 * odd(i + 5), high(p));
        }
    }
    for i in 0..s.steps(16, 12, 7) {
        let x = -128. + 17. * i as f32;
        let side = if i % 2 == 0 { 21. } else { -21. };
        let p = Vec2::new(x, mid(x) + side);
        if (p / Vec2::new(180., 140.)).length() < 0.76 && !paddy(p) {
            palm(s, p, high(p), 8. + 4. * odd(i));
        }
    }
    if phase == "quiet" {
        return;
    }
    for i in 0..8 {
        let p = Vec2::new(-48. + 8. * i as f32, 62. + 10. * odd(i + 12));
        if !paddy(p + Vec2::X * 4.) {
            hut(s, p, high(p), 2.2);
        }
    }
    folk(
        s,
        &[(22., 60.), (27., 66.), (41., 61.), (55., 78.), (-30., 58.)],
        LOW + 0.9,
    );
    canoe(s, Vec2::new(-16., mid(-16.)), 0.4, LOW);
    canoe(s, Vec2::new(48., mid(48.) + 3.), -0.3, LOW);
    for i in 0..s.steps(18, 12, 6) {
        let p = Vec2::new(-108. + 46. * odd(i + 41), 34. + 26. * odd(i + 61));
        if off(p) > 20. {
            cow(s, p, 0.4, high(p), i);
        }
    }
    if phase == "ramsar" {
        let p = Vec2::new(-22., -58.);
        for (x, z) in [(-1.4, -1.4), (1.4, -1.4), (1.4, 1.4), (-1.4, 1.4)] {
            s.rod(
                OAK,
                Vec3::new(p.x + x, LOW, p.y + z),
                Vec3::new(p.x + 0.8 * x, LOW + 6., p.y + 0.8 * z),
                0.14,
            );
        }
        s.block(OAK, [p.x, p.y, 3., 3.], LOW + 4., LOW + 4.25);
        s.ridged(THATCH, [p.x, p.y, 4., 4.], LOW + 6., 1.5);
        folk(s, &[(p.x - 0.5, p.y), (p.x + 0.6, p.y + 0.3)], LOW + 4.25);
    }
}

pub(in crate::world) fn palm(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([142, 122, 96], p, &[(0.3, lo - 0.4), (0.18, lo + h)], 5);
    for k in 0..s.steps(8, 6, 4) {
        let v = Vec2::from_angle(TAU * k as f32 / 8. + p.x);
        let q = p + 2.8 * v;
        s.beam(
            [98, 132, 66],
            Vec3::new(p.x, lo + h, p.y),
            Vec3::new(q.x, lo + h - 0.9, q.y),
            0.2,
        );
    }
}

/// Sheldrick Falls in the Shimba Hills. The water leaves the top along `+z`.
pub(super) fn sheldrick(s: &mut Site) {
    let phase = s.phase.unwrap_or("found");
    let lip = |x: f32| 3. + 2. * (0.13 * x).sin() - 0.012 * x * x;
    let stream = |z: f32| 3. * (0.07 * z).sin() * ease(8., 24., z.abs());
    let high = |p: Vec2| {
        let rim = ease(1., -1., (p.y - lip(p.x)) / 3.2);
        let sides = 9. * ease(9., 44., (p.x - stream(p.y)).abs()) * (1. - rim);
        LOW + 25. * rim + sides + 0.7 * slow(p, 0.09) * ease(4., 10., (p.x - stream(p.y)).abs())
    };
    let pool = |p: Vec2| ((p - Vec2::new(0., 15.)) / Vec2::new(9., 7.)).length() < 1.;
    let wet = |p: Vec2| pool(p) || (p.x - stream(p.y)).abs() < 2.6 && (p.y > 15. || p.y < lip(p.x));
    ground(s, [104., 96.], [86, 80], high, |p, _, steep| {
        if wet(p) {
            return [112, 146, 138];
        }
        if steep > 0.45 {
            return mix([122, 104, 84], [92, 108, 72], 0.5 + slow(p, 0.3));
        }
        if p.y < lip(p.x) && p.x.abs() > 32. {
            [150, 158, 84]
        } else {
            FLOOR
        }
    });
    let lo = high(Vec2::new(0., 12.));
    s.waterfall(Fall {
        lip: Vec3::new(0., LOW + 25.2, lip(0.) - 3.2),
        out: Vec2::Y,
        wide: 5.,
        drop: 25. - lo.max(LOW) + LOW,
        throw: 8.,
    });
    forest(s, [112., 104.], 210, high, |p| {
        wet(p)
            || (p.x - stream(p.y)).abs() < 8.
            || p.y.abs() < 13. && p.x.abs() < 15.
            || p.y < -4. && p.x.abs() > 34.
    });
    for i in 0..s.steps(13, 9, 5) {
        // Sable. This is the only place in the whole country that's got them, and they know.
        let p = Vec2::new(-46. - 12. * odd(i), -12. - 32. * odd(i + 30));
        let b = Beast {
            coat: if i % 3 == 0 {
                [52, 42, 38]
            } else {
                [132, 82, 52]
            },
            size: [1.9, 1.35, 0.52],
            horns: 0.95,
        };
        beast(s, b, p, 0.8 * odd(i + 60), high(p));
    }
    match phase {
        "quiet" => {
            for (i, x) in [44., 50., 56., 60.].into_iter().enumerate() {
                let p = Vec2::new(x, -20. - 5. * i as f32);
                elephant(s, p, 2.4, high(p), 1. - 0.12 * i as f32);
            }
        }
        "found" => {
            // Somebody flew over, and looked down at the right moment.
            s.placed(Vec2::new(-14., 30.), 0.5, |s| {
                let y = 62.;
                s.beam(
                    [226, 222, 210],
                    Vec3::new(-3.6, y, 0.),
                    Vec3::new(3., y, 0.),
                    0.6,
                );
                s.block([206, 72, 52], [0.8, 0., 1.6, 10.6], y + 0.6, y + 0.8);
                s.block([206, 72, 52], [-3.4, 0., 0.9, 3.2], y + 0.1, y + 0.25);
                s.block([206, 72, 52], [-3.5, 0., 0.9, 0.12], y, y + 1.5);
            });
        }
        _ => {
            folk(
                s,
                &[(6., 23.), (7.4, 24.), (9., 22.)],
                high(Vec2::new(7.4, 23.)),
            );
            for (x, z) in [(-2., 15.), (2.2, 16.)] {
                s.figure(
                    [196, 142, 104],
                    Vec2::new(x, z),
                    high(Vec2::new(x, z)) - 0.7,
                    1.7,
                );
            }
        }
    }
}

/// One of the furrows of the Marakwet: a ditch that goes round a mountain, uphill if you don't look too hard.
/// The valley's off along `+z`, and the water goes along `+x`.
pub(super) fn furrow(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let z_at = |x: f32| -8. + 9. * (0.04 * x).sin();
    let y_at = |x: f32| LOW + 22. - 0.025 * x;
    let slope = |p: Vec2| {
        LOW + 22. + 24. * ease(-6., -76., p.y) - 21. * ease(-4., 52., p.y) + 1.6 * slow(p, 0.06)
    };
    let high = |p: Vec2| {
        let d = p.y - z_at(p.x);
        let shelf = y_at(p.x) - 0.3;
        let k = ease(5.5, 2.4, d.abs());
        k * shelf + (1. - k) * slope(p)
    };
    let ditch = phase != "quiet";
    let field = |p: Vec2| ditch && p.y > 46. && p.x.abs() < 82. && p.y < 76.;
    let bed = |p: Vec2| if ditch { high(p) } else { slope(p) };
    ground(s, [132., 102.], [112, 86], bed, |p, _, steep| {
        if field(p) {
            let edge = ((p.x + 200.) / 14.).fract().min((p.y / 15.).fract()) < 0.17;
            return if edge { [152, 112, 76] } else { [106, 156, 66] };
        }
        mix(
            mix([176, 142, 98], [142, 142, 82], 0.5 + 0.7 * slow(p, 0.07)),
            [146, 104, 78],
            1.4 * steep,
        )
    });
    let free = |p: Vec2| !field(p) && (p.y - z_at(p.x)).abs() > 7.;
    thorns(s, [120., 92.], 46, &bed, &free);
    for i in 0..s.steps(26, 18, 9) {
        let p = Vec2::new(-88. + 176. * odd(i), -56. + 84. * odd(i + 80));
        if free(p) && (p / Vec2::new(132., 102.)).length() < 0.76 {
            s.boulder([152, 126, 104], p, bed(p), 0.7 + 1.5 * odd(i + 160));
        }
    }
    if !ditch {
        for (i, x) in [-12., -7., 0., 6.].into_iter().enumerate() {
            let p = Vec2::new(x, 20. + 3. * odd(i));
            s.boulder([126, 112, 98], p, bed(p) + 0.2, 0.34);
        }
        return;
    }
    channel(s, z_at, y_at);
    for (i, (x, z)) in [
        (-58., 22.),
        (-50., 27.),
        (-41., 23.),
        (36., 26.),
        (45., 22.),
        (54., 28.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        if phase == "now" && i % 2 == 0 {
            s.block([196, 152, 112], [x, z, 6., 5.], bed(p) - 2., bed(p) + 2.5);
            s.ridged([162, 168, 172], [x, z, 7., 6.], bed(p) + 2.4, 1.3);
        } else {
            hut(s, p, bed(p), 2.3);
        }
    }
    let at = |x: f32, d: f32| (x, z_at(x) + d);
    folk(
        s,
        &[at(-24., 2.2), at(-21., 2.4), at(10., 2.2), at(31., 2.3)],
        y_at(0.) - 0.3,
    );
    folk(
        s,
        &[(-20., 58.), (-14., 61.), (24., 57.)],
        bed(Vec2::new(0., 59.)),
    );
}

/// The ditch itself: stones along the low side, stuffed with leaves, and a hollow log where there isn't any hill.
fn channel(s: &mut Site, z_at: impl Fn(f32) -> f32, y_at: impl Fn(f32) -> f32) {
    let n = s.steps(58, 29, 15);
    let at = |i: usize, d: f32, y: f32| {
        let x = -87. + 174. * i as f32 / n as f32;
        Vec3::new(x, y_at(x) + y, z_at(x) + d)
    };
    for i in 0..n {
        let gap = (i as f32 / n as f32 - 0.5).abs() < 0.07;
        let [a, b] = [at(i, 0., 0.), at(i + 1, 0., 0.)];
        s.beam([104, 156, 168], a, b, 0.42);
        if gap {
            for d in [-0.62, 0.62] {
                s.beam(OAK, at(i, d, 0.15), at(i + 1, d, 0.15), 0.24);
            }
        } else {
            s.beam([146, 126, 106], at(i, 1., 0.1), at(i + 1, 1., 0.1), 0.5);
            s.beam(
                [122, 104, 78],
                at(i, -0.9, 0.05),
                at(i + 1, -0.9, 0.05),
                0.4,
            );
        }
    }
    for i in 0..s.steps(70, 30, 0) {
        let p = at(i * n / 70, 1.1 + 0.4 * odd(i), 0.);
        s.boulder([162, 142, 122], p.xz(), p.y + 0.1, 0.3 + 0.3 * odd(i + 30));
    }
}
