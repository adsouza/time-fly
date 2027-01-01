//! Ditches, heaps and squares of salt. Uganda.
use super::*;

const GRASS: [Colour; 2] = [[156, 156, 86], [126, 142, 76]];

/// Bigo: a ditch with a bank by it, all the way round, and then another one. The river's at `-z`.
pub(super) fn bigo(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    let sharp = if phase == "dug" { 1. } else { 0.6 };
    // Each ring is a middle and two halves; the first two share a ditch.
    let rings = [
        (Vec2::new(-16., 6.), Vec2::new(25., 30.)),
        (Vec2::new(26., 4.), Vec2::new(23., 27.)),
        (Vec2::new(60., 10.), Vec2::new(13., 15.)),
        (Vec2::new(-4., -38.), Vec2::new(13., 11.)),
    ];
    let gate = move |p: Vec2| {
        ease(
            4.,
            2.2,
            p.x.abs().min((p.x - 29.).abs()).min((p.x + 24.).abs()),
        ) * ease(0., 8., p.y)
    };
    let line = move |p: Vec2| {
        let mut best = 99.0_f32;
        for (c, h) in rings {
            let q = p - c;
            let d = ((q / h).length() - 1.) * h.min_element() + 0.8 * (3. * q.y.atan2(q.x)).sin();
            if d.abs() < best.abs() {
                best = d
            }
        }
        // And the long one, outside, that goes right round from the swamp to the river.
        let q = p - Vec2::new(0., -40.);
        let long = q.length() * (1. + 0.05 * (4. * q.y.atan2(q.x)).sin()) - 98.;
        if long.abs() < best.abs() { long } else { best }
    };
    let river = |p: Vec2| -p.y - 74. - 4. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let d = line(p);
        let dig = 3.4 * ease(2.6, 1.1, d.abs());
        let bank = 2.8 * ease(2.4, 0.8, (d + 4.).abs());
        let dry = ease(0., -10., river(p));
        LOW + 0.2 + 4.2 * dry + sharp * dry * (1. - gate(p)) * (bank - dig) + 0.3 * slow(p, 0.07)
    };
    ground(s, [112., 100.], [150, 134], high, |p, y, _| {
        let d = line(p);
        if river(p) > -1. {
            return if river(p) > 4. {
                [96, 142, 146]
            } else {
                [112, 142, 82]
            };
        }
        let c = mix(GRASS[0], GRASS[1], 0.5 + 0.8 * slow(p, 0.06));
        let bare = if phase == "dug" {
            ease(7.5, 5., (d + 1.8).abs())
        } else {
            0.5 * ease(2.4, 1., d.abs())
        };
        mix(
            c,
            [186, 116, 76],
            bare * (1. - gate(p)) * ease(LOW + 1., LOW + 3., y + 3.),
        )
    });
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    // Three heaps, for standing on and pointing.
    for (x, z) in [(-20., 2.), (28., 0.), (8., 42.)] {
        let y = at(x, z);
        s.post(
            GRASS[1],
            Vec2::new(x, z),
            &[(7., y - 0.6), (4., y + 1.8), (0., y + 2.5)],
            12,
        );
    }
    match phase {
        "dug" => {
            for (i, (x, z)) in [
                (-28., 10.),
                (-8., 14.),
                (-14., -8.),
                (20., 12.),
                (36., 10.),
                (32., -10.),
                (60., 8.),
            ]
            .into_iter()
            .enumerate()
            {
                hut(s, Vec2::new(x, z), at(x, z), 2.8 + 0.3 * (i % 2) as f32);
            }
            for i in 0..14 {
                let p = Vec2::from_angle(1.2 + 0.09 * i as f32) * 27. + Vec2::new(-16., 6.);
                folk(s, &[(p.x, p.y)], high(p));
            }
            folk(s, &[(-20., 2.)], at(-20., 2.) + 2.3);
        }
        "dig" => {
            // They've dug a ditch across the ditch, to find out about the ditch.
            let y = at(14., 44.);
            s.block(
                [122, 76, 52],
                [8., 42., 1.8, 14.],
                at(8., 42.) + 0.2,
                at(8., 42.) + 2.62,
            );
            for (x, z) in [(28., 60.), (36., 62.)] {
                let v = at(x, z);
                s.block(WHITE, [x, z, 4.6, 3.6], v - 0.2, v + 1.4);
                s.ridged(WHITE, [x, z, 5., 4.4], v + 1.3, 1.6);
            }
            s.block(
                OAK,
                [20., 50., 2.4, 1.2],
                at(20., 50.) + 0.7,
                at(20., 50.) + 0.9,
            );
            folk(
                s,
                &[(12., 40.), (12., 46.), (20., 52.), (4., 50.), (15., 42.)],
                y,
            );
        }
        _ => {}
    }
    if phase != "dug" {
        for i in 0..14 {
            let p = Vec2::new(-44. + 90. * odd(i), 48. + 14. * odd(i + 20));
            if p.x < 2. || p.x > 44. {
                cow(s, p, 6. * odd(i + 40), high(p), i);
            }
        }
        folk(s, &[(-34., 60.)], at(-34., 60.));
    }
    for i in 0..26 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 88.) * (0.7 + 0.22 * odd(i));
        if river(p) < -8. && line(p).abs() > 7. && !(p.y > 30. && p.x.abs() < 50.) {
            thorn(s, p, high(p), 4. + 2. * odd(i + 5));
        }
    }
    for i in 0..s.steps(40, 24, 10) {
        let p = Vec2::new(-94. + 188. * odd(i), 0.);
        let z = -74. - 4. * (0.05 * p.x).sin() + 2. * odd(i + 60);
        if (Vec2::new(p.x, z) / Vec2::new(112., 100.)).length() < 0.95 {
            s.post(
                [126, 152, 86],
                Vec2::new(p.x, z),
                &[(0.9, LOW - 0.4), (1.4, LOW + 2.6), (0., LOW + 3.4)],
                5,
            );
        }
    }
}

/// Ntusi: two heaps, called the man and the woman, and some basins for a great many cows.
pub(super) fn ntusi(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let (man, woman) = (Vec2::new(-34., 14.), Vec2::new(34., 18.));
    let pans = [
        (Vec2::new(-22., -36.), 17.0_f32),
        (Vec2::new(16., -42.), 20.),
        (Vec2::new(52., -34.), 13.),
    ];
    let pan = move |p: Vec2| {
        pans.iter()
            .map(|&(c, r)| (p - c).length() / r)
            .fold(9.0_f32, f32::min)
    };
    let high = |p: Vec2| {
        let heaps = [man, woman].map(|c| 4. * ease(1., 0.25, (p - c).length() / 20.));
        let q = pan(p);
        LOW + 2.8 + heaps[0].max(heaps[1]) - 2. * ease(0.95, 0.6, q)
            + 1.5 * ease(0.95, 1.06, q) * ease(1.34, 1.14, q)
            + 0.4 * slow(p, 0.06)
    };
    ground(s, [104., 90.], [104, 90], high, |p, _, _| {
        let q = pan(p);
        if q < if busy { 0.68 } else { 0.4 } {
            return [122, 156, 152];
        }
        let c = mix(GRASS[0], GRASS[1], 0.5 + 0.8 * slow(p, 0.06));
        let bare = if busy {
            ease(1.4, 1.1, q)
                .max(0.8 * ease(1., 0.7, (p - man).length().min((p - woman).length()) / 20.))
        } else {
            ease(0.9, 0.6, q)
        };
        mix(c, [176, 132, 102], bare)
    });
    for i in 0..s.steps(90, 50, 12) {
        // It's all crumbs: pots and bones and broken grinding stones. A heap's only tidying up that nobody finished.
        let c = [man, woman][i % 2] + Vec2::from_angle(2.4 * i as f32) * 17. * odd(i).sqrt();
        let what: Colour = [[236, 226, 206], [156, 92, 66], [172, 166, 156]][i % 3];
        if busy || i % 4 == 0 {
            s.boulder(what, c, high(c) - 0.1, 0.3 + 0.2 * odd(i + 50));
        }
    }
    if busy {
        for i in 0..12 {
            let p = Vec2::new(-72. + 13. * i as f32, 46. + 10. * odd(i));
            hut(s, p, high(p), 2.6);
        }
        for (k, c) in [man, woman].into_iter().enumerate() {
            let p = c + Vec2::new(3., 16.);
            folk(s, &[(p.x, p.y), (p.x - 3., p.y - 6.)], high(p));
            s.block(
                [176, 142, 96],
                [p.x + 1., p.y, 0.7, 0.7],
                high(p),
                high(p) + 0.6 + 0.1 * k as f32,
            );
        }
        folk(
            s,
            &[(0., 30.), (4., 32.), (-6., 26.)],
            high(Vec2::new(0., 30.)),
        );
    }
    for i in 0..if busy { 40 } else { 9 } {
        let (c, r) = pans[i % 3];
        let p = c + Vec2::from_angle(2.1 * i as f32) * r * (0.78 + 0.6 * odd(i));
        cow(s, p, 6. * odd(i + 30), high(p), i);
    }
    for i in 0..22 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(92., 80.) * (0.74 + 0.2 * odd(i));
        if p.y < 30. && pan(p) > 1.5 {
            thorn(s, p, high(p), 4. + 2. * odd(i + 5));
        }
    }
}

/// Kibiro. The lake's at `+z`, the cliff's at `-z`, and the gardens are in between, and nothing grows in them.
pub(super) fn kibiro(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let shore = |p: Vec2| 70. + 4. * (0.05 * p.x).sin() - p.y;
    let stream = |p: Vec2| p.x - 6. * (0.07 * p.y).sin();
    let high = |p: Vec2| {
        let gully = 9. * ease(12., 3., stream(p).abs());
        let cliff = (44. * ease(-34., -84., p.y + 4. * (0.11 * p.x).sin())
            - gully * ease(-34., -60., p.y))
        .max(0.);
        LOW + 2. * ease(0., 9., shore(p)) + cliff + 0.12 * slow(p, 0.08)
    };
    let plot = |p: Vec2| p.y > -28. && p.y < 30. && stream(p).abs() > 3. && p.x.abs() < 46.;
    ground(s, [108., 98.], [144, 130], high, |p, y, steep| {
        if y < LOW + 0.5 {
            return [112, 146, 156];
        }
        if p.y < 66. && stream(p).abs() < 1.9 {
            return [156, 186, 182];
        }
        if plot(p) {
            // Everybody's got her own, and her mum had it before.
            let (a, b) = ((p.x / 7.5).floor() as i32, (p.y / 7.).floor() as i32);
            return [[186, 172, 152], [156, 136, 116], [212, 202, 186]]
                [(a * 2 + b * 5).rem_euclid(3) as usize];
        }
        mix(
            mix([172, 156, 96], [146, 146, 82], 0.5 + 0.8 * slow(p, 0.07)),
            [156, 112, 82],
            1.1 * steep,
        )
    });
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    if s.full() {
        for i in 0..13 {
            for k in 0..8 {
                let p = Vec2::new(-45. + 7.5 * i as f32, -24.5 + 7. * k as f32);
                if plot(p)
                    && plot(p + Vec2::new(3., 0.))
                    && plot(p - Vec2::new(3., 0.))
                    && odd(i + 13 * k) > 0.35
                {
                    for d in [-1., 1.] {
                        s.boulder(
                            [142, 132, 122],
                            p + Vec2::new(3.6 * d, 2.8),
                            at(p.x, p.y) - 0.1,
                            0.34,
                        );
                    }
                    if (i + k) % 3 == 0 {
                        // That's the earth with the salt in. They scrape it up and use it again tomorrow.
                        let v = at(p.x, p.y);
                        s.post([196, 182, 162], p, &[(1.2, v - 0.1), (0., v + 0.8)], 8);
                    }
                }
            }
        }
    }
    for i in 0..16 {
        let p = Vec2::new(-38. + 76. * odd(i), -22. + 46. * odd(i + 20));
        if stream(p).abs() > 3. {
            folk(s, &[(p.x, p.y)], high(p));
        }
    }
    for (i, x) in [-58., -48., -38., -28., 22., 32., 42., 52., 62.]
        .into_iter()
        .enumerate()
    {
        let z = 46. + 6. * odd(i);
        if phase == "now" && i % 3 == 1 {
            s.block(
                [196, 152, 112],
                [x, z, 6., 4.6],
                at(x, z) - 0.5,
                at(x, z) + 2.6,
            );
            s.ridged([172, 176, 178], [x, z, 7., 5.8], at(x, z) + 2.5, 1.4);
        } else {
            hut(s, Vec2::new(x, z), at(x, z), 2.5);
        }
    }
    for x in [-16., 14.] {
        boiling(s, x, at(x, 38.));
    }
    for i in 0..4 {
        canoe(
            s,
            Vec2::new(-40. + 26. * i as f32, 78. + 3. * odd(i)),
            0.3 + 0.2 * i as f32,
            LOW + 0.1,
        );
    }
    if phase == "hole" {
        trench(s, [30., 60.], at(30., 60.));
    }
    for i in 0..26 {
        let p = Vec2::new(-92. + 184. * odd(i), -36. - 50. * odd(i + 40));
        if stream(p).abs() > 9. && (p / Vec2::new(108., 98.)).length() < 0.9 {
            bush(s, p, high(p), 4., i);
        }
    }
}

/// The boiling house. It's a roof and a lot of smoke.
fn boiling(s: &mut Site, x: f32, y: f32) {
    let z = 38.;
    for (a, b) in [(-3., -2.), (3., -2.), (-3., 2.), (3., 2.)] {
        s.rod(
            OAK,
            Vec3::new(x + a, y - 0.3, z + b),
            Vec3::new(x + a, y + 2.6, z + b),
            0.1,
        );
    }
    s.ridged(THATCH, [x, z, 8., 6.], y + 2.5, 2.);
    for d in [-1.6, 0., 1.6] {
        s.post(
            [96, 66, 52],
            Vec2::new(x + d, z),
            &[(0.3, y), (0.6, y + 0.5), (0.4, y + 0.8)],
            8,
        );
        s.boulder([232, 132, 52], Vec2::new(x + d, z + 0.5), y - 0.1, 0.24);
    }
    for k in 0..3 {
        s.boulder(
            [226, 226, 222],
            Vec2::new(x + 0.8 * k as f32, z - 1.),
            y + 5. + 1.9 * k as f32,
            0.9 + 0.35 * k as f32,
        );
    }
    folk(s, &[(x - 1., z + 2.6)], y);
}

/// A square hole with people looking in.
fn trench(s: &mut Site, [x, z]: [f32; 2], y: f32) {
    s.block([112, 82, 62], [x, z, 3.4, 3.4], y - 0.3, y + 0.07);
    s.block([52, 40, 34], [x, z, 2.8, 2.8], y - 0.2, y + 0.1);
    s.post(
        [142, 112, 86],
        Vec2::new(x + 5., z),
        &[(2.4, y - 0.1), (0., y + 1.5)],
        9,
    );
    s.block(OAK, [x - 4., z, 2., 1.], y + 0.7, y + 0.85);
    folk(
        s,
        &[
            (x, z - 2.6),
            (x + 2.6, z),
            (x - 4., z + 1.),
            (x - 3., z - 1.4),
        ],
        y,
    );
}
