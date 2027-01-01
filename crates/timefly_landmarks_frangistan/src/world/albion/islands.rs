//! Two rocks in the Atlantic. On one the people came to be by themselves, and on the other they were and it got them down.
use super::*;

const SEA: [Colour; 2] = [[62, 106, 122], [36, 72, 98]];

fn puffin(s: &mut Site, p: Vec2, lo: f32, turn: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.post(
            DARK,
            Vec2::ZERO,
            &[(0.09, lo), (0.13, lo + 0.14), (0.08, lo + 0.27)],
            6,
        );
        s.block([240, 238, 232], [0.08, 0., 0.1, 0.16], lo + 0.04, lo + 0.2);
        s.boulder([238, 236, 230], Vec2::new(0.02, 0.), lo + 0.31, 0.08);
        s.block([226, 122, 52], [0.12, 0., 0.1, 0.05], lo + 0.27, lo + 0.34);
    });
}

/// A round hut of dry stones, like half an egg: `r` round and `h` high, with its door towards `way`.
fn beehive(s: &mut Site, p: Vec2, lo: f32, [r, h]: [f32; 2], way: Vec2) {
    let c: Colour = [146, 140, 130];
    let line: Vec<_> = (0..=s.steps(9, 6, 4))
        .map(|i| {
            let t = i as f32 / s.steps(9, 6, 4) as f32;
            (
                r * (1. - t * t).max(0.).sqrt().max(0.02),
                lo - 0.4 + t * (h + 0.4),
            )
        })
        .collect();
    s.post(c, p, &line, s.steps(14, 10, 7));
    s.square_pane(DARK, point(p + 0.985 * r * way, lo), way, [0.7, 1.1]);
    if s.near() {
        for i in 0..14 {
            let v = Vec2::from_angle(TAU * odd(i + 3));
            let t = 0.2 + 0.6 * odd(i + 40);
            let q = p + v * r * (1. - t * t).sqrt();
            s.boulder(tone(c, (30. * odd(i)) as i32 - 15), q, lo + t * h, 0.17);
        }
    }
}

/// Skellig Michael. They wanted somewhere quiet, and there's six hundred steps to it, so it was.
pub(super) fn skellig(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [250., 200.];
    // Two points with a saddle between them. The monks took the lower one. A hermit had the other.
    let peaks = |p: Vec2| {
        let one = 186. * (1. - (p - Vec2::new(74., 6.)).length() / 118.).max(0.);
        let two = 226.
            * (1. - ((p - Vec2::new(-70., -4.)) / Vec2::new(1., 0.86)).length() / 122.).max(0.);
        let ridge = (p.x * 0.21).sin() * (p.y * 0.12).cos();
        (one.max(two) + 10. * ridge * ease(0., 30., one.max(two))).max(0.)
    };
    let shelf = Vec2::new(66., 26.);
    let level = 138.;
    let high = |p: Vec2| {
        let raw = 1.2 + peaks(p) - 5. * ease(4., 0., peaks(p));
        let q = ((p - shelf) / Vec2::new(26., 13.)).length();
        raw + (level - raw) * ease(1.25, 0.95, q)
    };
    s.land(
        half.into(),
        [s.steps(170, 100, 50), s.steps(136, 80, 40)],
        high,
        |p, steep| {
            if (p / Vec2::from(half)).length() > 0.99 {
                return None;
            }
            let y = high(p);
            if peaks(p) < 1.5 {
                let t = (p / Vec2::from(half)).length();
                return Some(mix(
                    [176, 202, 206],
                    mix(SEA[0], SEA[1], 1.6 * t - 0.4),
                    peaks_near(p, &peaks),
                ));
            }
            let c = tone(ROCK, (24. * wobble(p, 0.21, 0.26)) as i32 - 10);
            let c = mix([72, 72, 70], c, (y - 4.) / 14.);
            Some(mix(
                c,
                [112, 142, 72],
                (1.25 - 1.15 * steep) * ease(26., 60., y),
            ))
        },
    );
    crown(s, half.into(), [170, 136], |_| ROCK, high);
    s.block(ROCK, [-70., -4., 60., 60.], 0., 100.);
    s.block(ROCK, [84., 0., 50., 40.], 0., 90.);
    let y = level + 0.02;
    if phase != "quiet" {
        // Steps, up the only bit that isn't quite straight up.
        let path = [
            Vec2::new(26., 128.),
            Vec2::new(4., 84.),
            Vec2::new(18., 58.),
            Vec2::new(2., 34.),
            Vec2::new(22., 24.),
            Vec2::new(42., 30.),
        ];
        for w in path.windows(2) {
            let n = s.steps(
                (w[0].distance(w[1]) / 1.6) as usize,
                (w[0].distance(w[1]) / 4.) as usize,
                3,
            );
            for k in 0..n {
                let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
                let h = high(p);
                if peaks(p) > 1.5 {
                    s.block([176, 170, 158], [p.x, p.y, 2., 1.5], h - 1.6, h + 0.5);
                }
            }
        }
        // The wall that holds the garden up. If you leant over it you'd be in the sea in about five seconds.
        let rim: Vec<_> = (0..=20)
            .map(|i| shelf + Vec2::from_angle(0.1 + 0.145 * i as f32) * Vec2::new(24., 12.))
            .collect();
        for w in rim.windows(2) {
            s.walling([138, 132, 122], [w[0], w[1]], 1.2, [y - 9., y + 0.9]);
        }
        let all = [
            (-14., -3., 2.7, 5.),
            (-7., -5., 2.4, 4.6),
            (0., -6., 2.3, 4.4),
            (7., -5., 2.4, 4.6),
            (13., -3., 2.2, 4.2),
            (-18., 3., 2., 3.8),
        ];
        for (i, (dx, dz, r, h)) in all.into_iter().enumerate() {
            let p = shelf + Vec2::new(dx, dz);
            let h = if phase == "left" && i == 5 { 1.6 } else { h };
            beehive(s, p, y, [r, h], Vec2::Y);
        }
        // The chapel's a boat, upside down.
        let p = shelf + Vec2::new(5., 5.);
        s.ridged([146, 140, 130], [p.x, p.y, 5.4, 4.], y - 0.2, 3.3);
        s.square_pane(DARK, Vec3::new(p.x - 2.6, y, p.y), Vec2::NEG_X, [0.6, 1.2]);
        for i in 0..8 {
            let q = shelf + Vec2::new(-10. + 1.1 * i as f32, 5. + 0.8 * (i % 2) as f32);
            s.block(
                [152, 148, 138],
                [q.x, q.y, 0.3, 0.1],
                y - 0.2,
                y + 0.5 + 0.4 * odd(i),
            );
        }
        s.block(
            [152, 148, 138],
            [shelf.x - 1., shelf.y + 5.6, 0.7, 0.24],
            y - 0.2,
            y + 2.1,
        );
    }
    match phase {
        "monks" => {
            for (x, z) in [(-4., 1.), (2., 0.), (9., 1.)] {
                let p = shelf + Vec2::new(x, z);
                if s.near() {
                    s.figure([122, 98, 76], p, y, 1.7);
                }
            }
            s.block(
                [112, 142, 72],
                [shelf.x + 14., shelf.y + 4., 6., 4.],
                y - 0.2,
                y + 0.3,
            );
        }
        "left" => {}
        "now" => {
            let who: Vec<_> = (0..11)
                .map(|i| (shelf.x - 12. + 2.3 * i as f32, shelf.y + 1.2 * odd(i)))
                .collect();
            folk(s, &who, y);
            // The lighthouse is on the other side, where it can see America coming.
            let q = Vec2::new(-148., 44.);
            let h = high(q).max(8.);
            s.post(
                [238, 236, 228],
                q,
                &[(3., h - 6.), (2.4, h + 9.)],
                s.steps(14, 10, 7),
            );
            s.post(
                [72, 92, 102],
                q,
                &[(1.7, h + 9.), (1.7, h + 11.4), (0., h + 13.)],
                8,
            );
        }
        _ => {}
    }
    for i in 0..s.steps(150, 0, 0) {
        let p = Vec2::new(-10. + 80. * odd(i), 20. + 70. * odd(i + 200));
        let h = high(p);
        if (24. ..120.).contains(&h) {
            puffin(s, p, h, TAU * odd(i + 400));
        }
    }
    // The other rock's white. It isn't snow.
    for i in 0..s.steps(70, 24, 0) {
        let a = TAU * odd(i);
        let p = Vec2::new(150. * a.cos(), 120. * a.sin()) * (0.5 + 0.7 * odd(i + 70));
        let h = 60. + 150. * odd(i + 140);
        let v = Vec2::from_angle(a + 1.4) * 1.1;
        for side in [-1., 1.] {
            s.beam(
                [242, 242, 238],
                point(p, h),
                point(p + side * v, h + 0.35),
                0.09,
            );
        }
    }
}

/// Nought near the rock, where the water's white, and one further out.
fn peaks_near(p: Vec2, peaks: &impl Fn(Vec2) -> f32) -> f32 {
    let near = (0..8).any(|k| peaks(p + 7. * Vec2::from_angle(0.785 * k as f32)) > 1.5);
    if near { 0. } else { 1. }
}

/// Village Bay, St Kilda: one street, one bay, and thirty-six people who voted to go.
pub(super) fn kilda(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [230., 210.];
    // +z is the sea. The hill goes round behind like the back of a chair.
    let shore = |x: f32| 96. - 0.0016 * x * x + 5. * (0.05 * x).sin();
    let high = |p: Vec2| {
        let d = shore(p.x) - p.y;
        let back = ease(20., 270., d) + 0.7 * ease(90., 230., p.x.abs()) * ease(-40., 90., d);
        (1.2 + 5. * ease(0., 12., d) + 104. * back + 2. * wobble(p, 0.05, 0.04) * ease(10., 60., d))
            .min(122.)
    };
    s.land(
        half.into(),
        [s.steps(150, 90, 46), s.steps(136, 82, 42)],
        high,
        |p, steep| {
            if (p / Vec2::from(half)).length() > 0.99 {
                return None;
            }
            let d = shore(p.x) - p.y;
            if d < 0. {
                return Some(mix([152, 186, 188], mix(SEA[0], SEA[1], -d / 60.), -d / 8.));
            }
            if d < 9. {
                return Some([196, 188, 168]);
            }
            let c = mix(
                [92, 132, 66],
                [128, 146, 78],
                0.5 + 0.6 * wobble(p, 0.06, 0.07),
            );
            Some(mix(c, ROCK, 2.1 * steep - 1.))
        },
    );
    crown(s, half.into(), [150, 136], |_| [92, 132, 66], high);
    s.block(ROCK, [0., -150., 300., 60.], 0., 50.);
    let lo = |x: f32, z: f32| high(Vec2::new(x, z));
    let street = |i: f32| {
        Vec2::new(
            -104. + 13.4 * i,
            34. - 0.0022 * (-104. + 13.4 * i) * (-104. + 13.4 * i) + 6.,
        )
    };
    let dry: Colour = [142, 136, 126];
    let lived = phase != "quiet";
    if lived {
        // A wall all the way round, to keep the sheep out of the dinner.
        let n = s.steps(40, 24, 12);
        let at = |k: usize| {
            let a = PI * k as f32 / n as f32;
            Vec2::new(-132. * a.cos(), 58. - 118. * a.sin())
        };
        for k in 0..n {
            let [a, b] = [at(k), at(k + 1)];
            let [y, z] = [a, b].map(high);
            s.walling(dry, [a, b], 1., [y.min(z) - 0.6, y.max(z) + 1.2]);
        }
        // Little stone cupboards, twelve hundred of them, with the wind for a fridge. Mostly there's a puffin in.
        for i in 0..s.steps(190, 100, 40) {
            let p = Vec2::new(-200. + 400. * odd(i), -150. + 200. * odd(i + 300));
            let y = high(p);
            if (p / Vec2::from(half)).length() > 0.93
                || shore(p.x) - p.y < 20.
                || (p.y - street(8.).y).abs() < 9.
            {
                continue;
            }
            s.placed(p, 0.4 * odd(i + 9), |s| {
                s.taper(dry, [0., 0., 3.4, 1.9], y - 0.8, y + 1.3, [2.8, 1.3]);
                s.taper(
                    [108, 138, 72],
                    [0., 0., 3., 1.5],
                    y + 1.28,
                    y + 1.9,
                    [1.8, 0.6],
                );
                s.square_pane(DARK, Vec3::new(1.6, y, 0.), Vec2::X, [0.5, 0.7]);
            });
        }
    }
    let cottages = phase != "quiet" && phase != "blackhouses";
    for i in 0..16 {
        let p = street(i as f32);
        let y = high(p);
        if lived && !cottages || cottages && i % 2 == 1 {
            // The old ones: walls as thick as a cow, with a cow in.
            let q = if cottages {
                p
            } else {
                p + Vec2::new(0., -3. * odd(i))
            };
            s.placed(q, 0.5 * PI, |s| {
                s.taper(dry, [0., 0., 10., 5.6], y - 1., y + 1.9, [9.4, 5.]);
                if phase == "blackhouses" {
                    s.ridged([172, 148, 96], [0., 0., 9., 4.6], y + 1.7, 1.7);
                } else {
                    s.block([98, 126, 66], [0., 0., 7.4, 3.2], y + 1.6, y + 1.94);
                }
                s.square_pane(DARK, Vec3::new(5., y, 0.), Vec2::X, [0.9, 1.4]);
            });
        } else if cottages {
            kilda_cottage(s, phase, i, p, y);
        }
    }
    if cottages {
        // The church, with a school stuck on the side. There were eight in it at the end.
        let p = Vec2::new(98., 62.);
        let y = high(p);
        s.block([206, 198, 180], [p.x, p.y, 13., 7.], y - 1.5, y + 4.);
        s.ridged(SLATE, [p.x, p.y, 13.6, 7.8], y + 3.95, 3.);
        for x in [-4., 0., 4.] {
            s.light(
                PANE,
                Vec3::new(p.x + x, y + 1.2, p.y + 3.52),
                Vec2::Y,
                [1., 2.2],
                true,
            );
        }
    }
    let y = |x: f32, z: f32| lo(x, z);
    match phase {
        "blackhouses" => folk(
            s,
            &[
                (-10., 46.),
                (-7., 47.),
                (20., 45.),
                (22., 46.),
                (-40., 44.),
                (50., 40.),
            ],
            y(0., 46.),
        ),
        "cottages" => {
            // It's their parliament. It meets every morning, in the street, to decide if they'll do any work.
            let who: Vec<_> = (0..13)
                .map(|i| (-8. + 1.5 * i as f32, 47. + 0.6 * (i % 2) as f32))
                .collect();
            folk(s, &who, y(0., 47.));
            s.placed(Vec2::new(-20., 90.), 0.3, |s| {
                s.taper(OAK, [0., 0., 6., 1.6], 1.2, 2.4, [7.4, 2.2]);
            });
        }
        "now" => {
            // Some long green huts, for watching rockets from.
            for (i, (x, z)) in [(64., 64.), (76., 52.), (58., 52.)].into_iter().enumerate() {
                let q = y(x, z);
                s.block(
                    [92, 112, 82],
                    [x, z, 16., 6.],
                    q - 1.5,
                    q + 3. + 0.2 * i as f32,
                );
                glaze(s, None, [x, z, 16., 6.], &[q + 1.], [1.2, 1.1, 2.6]);
            }
            folk(s, &[(-10., 46.), (-8., 47.), (0., 46.)], y(-6., 46.));
        }
        _ => {}
    }
    kilda_sheep(s, lived, &high);
    kilda_birds(s);
}

fn kilda_cottage(s: &mut Site, phase: &str, i: usize, p: Vec2, y: f32) {
    let gone = phase == "left" || phase == "now" && i > 10;
    s.block([196, 188, 172], [p.x, p.y, 9.8, 5.2], y - 1., y + 2.5);
    for x in [-4.6, 4.6] {
        s.block([196, 188, 172], [p.x + x, p.y, 0.7, 1.2], y + 2.4, y + 4.7);
    }
    if !gone {
        s.ridged([92, 98, 104], [p.x, p.y, 9.8, 5.6], y + 2.45, 1.8);
    }
    s.square_pane(OAK, Vec3::new(p.x, y, p.y + 2.63), Vec2::Y, [0.9, 1.9]);
    for x in [-2.8, 2.8] {
        s.square_pane(
            PANE,
            Vec3::new(p.x + x, y + 0.9, p.y + 2.63),
            Vec2::Y,
            [0.8, 1.1],
        );
    }
}

fn kilda_sheep(s: &mut Site, lived: bool, high: &dyn Fn(Vec2) -> f32) {
    for i in 0..s.steps(46, 24, 0) {
        let p = Vec2::new(-150. + 300. * odd(i + 5), -110. + 150. * odd(i + 105));
        let h = high(p);
        if s.near() && lived && h > 9. {
            // The sheep are brown and very small, and nobody's told them that everybody's gone.
            s.block([98, 74, 58], [p.x, p.y, 0.8, 0.36], h + 0.3, h + 0.75);
            s.boulder([84, 62, 50], p + Vec2::X * 0.5, h + 0.8, 0.16);
        }
    }
}

fn kilda_birds(s: &mut Site) {
    for i in 0..s.steps(60, 26, 0) {
        let p = Vec2::new(-170. + 340. * odd(i + 15), 40. + 130. * odd(i + 115));
        let h = 16. + 60. * odd(i + 215);
        let v = Vec2::from_angle(6.2 * odd(i + 315)) * 0.8;
        for side in [-1., 1.] {
            s.beam(
                [236, 238, 238],
                point(p, h),
                point(p + side * v, h + 0.25),
                0.08,
            );
        }
    }
}
