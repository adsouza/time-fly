//! Four woods at the bottom of the world, one of which is mostly a rock, and one mostly a lake.
use super::*;
use timefly_landmarks_kit::world::falls::Fall;

/// Lamington: a footpath that's gone up the trees, because the top's where everybody is.
pub(super) fn treetops(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let half = [170., 150.];
    let high = |p: Vec2| 2. + 20. * ease(150., -60., p.y) + 2. * wobble(p, 0.05, 0.06);
    let farm = |p: Vec2| (p - Vec2::new(-70., 40.)) / Vec2::new(54., 40.);
    let cleared = phase != "quiet";
    let line = [(-26., 8.), (4., -8.), (34., -2.), (62., -22.)];
    ground(s, half, [116, 102], high, |p, _, _| {
        if cleared && farm(p).length() < 1. {
            [146, 172, 86]
        } else {
            mix(
                [72, 98, 50],
                [112, 104, 66],
                0.4 + 0.6 * wobble(p, 0.13, 0.11),
            )
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let near_walk = |p: Vec2| along(p, &line.map(|(x, z)| (x, z, 0.)));
    jungle(s, half, 700, [22., 9.], lo, |p| {
        !(cleared && farm(p).length() < 1.2)
            && near_walk(p) > 6.5
            && !(p.x > -34. && p.x < 40. && p.y > 6. && p.y < 60.)
    });
    for i in 0..s.steps(60, 44, 20) {
        let p = Vec2::new(-34. + 84. * odd(i + 5), 10. + 46. * odd(i + 505));
        if !(cleared && farm(p).length() < 1.2) {
            tree_fern(s, p, lo(p), 3. + 2.6 * odd(i + 905));
        }
    }
    // The strangler. It started at the top as a seed in some droppings, and it's been very patient.
    let fig = Vec2::new(4., -14.);
    let y = lo(fig);
    for k in 0..9 {
        let v = Vec2::from_angle(0.7 * k as f32);
        s.beam(
            [156, 142, 122],
            point(fig + 2.2 * v, y - 0.5),
            point(fig + 0.9 * v.rotate(Vec2::from_angle(0.5)), y + 21.),
            0.42,
        );
    }
    for k in 0..6 {
        let v = Vec2::from_angle(1.05 * k as f32);
        s.boulder(
            tone([62, 102, 52], k * 5 - 12),
            fig + 5. * v,
            y + 24. + (k % 2) as f32,
            4.6,
        );
    }
    s.boulder([72, 112, 56], fig, y + 27.6, 5.);
    for (i, (x, z)) in [(-8., 30.), (-3., 34.), (3., 29.), (8., 33.)]
        .into_iter()
        .enumerate()
    {
        // Bowerbirds and parrots, in their best things.
        let p = Vec2::new(x, z);
        let c = [[206, 46, 52], [232, 192, 62], [52, 112, 176], [206, 46, 52]][i];
        if s.near() {
            s.taper(
                c,
                [p.x, p.y, 0.5, 0.3],
                lo(p) + 0.1,
                lo(p) + 0.44,
                [0.4, 0.2],
            );
            s.boulder(c, p + Vec2::X * 0.26, lo(p) + 0.56, 0.14);
        }
    }
    if !cleared {
        return;
    }
    let at = |x: f32, z: f32| lo(Vec2::new(x, z));
    let slab = [[162, 132, 98], [142, 138, 132]];
    match phase {
        "farm" => {
            cottage(s, slab, [-78., 36., 9., 6.], at(-78., 36.) + 0.4, 2.8);
            for i in 0..8 {
                let p = Vec2::new(-92. + 7. * i as f32, 56. - 4. * (i % 3) as f32);
                beast(
                    s,
                    [[152, 92, 62], [226, 214, 196]][i % 2],
                    p,
                    0.9 * i as f32,
                    lo(p),
                    [1.7, 0.7, 0.8],
                    0.8,
                );
            }
        }
        _ => {
            for (x, z, l) in [(-86., 30., 16.), (-62., 26., 14.), (-74., 50., 12.)] {
                cottage(s, slab, [x, z, l, 7.], at(x, z) + 0.6, 3.);
            }
            folk(s, &[(-70., 38.), (-66., 40.), (-80., 42.)], at(-70., 40.));
        }
    }
    if phase == "walk" {
        // Nine swinging bits, on ropes. You walk up to where the birds are, and they walk off.
        let mut pts = vec![];
        for (i, (x, z)) in line.into_iter().enumerate() {
            let p = Vec2::new(x, z);
            let up = [6., 15., 15.4, 14.][i] + 26.;
            pts.push(Vec3::new(x, up, z));
            s.post([132, 112, 92], p, &[(0.6, lo(p) - 0.5), (0.4, up + 3.4)], 7);
            s.block(OAK, [x, z, 2.6, 2.6], up - 0.24, up);
            if i > 0 {
                s.boulder([82, 122, 62], p, up + 6.4, 4.);
            }
        }
        for w in pts.windows(2) {
            for i in 0..8 {
                let [a, b] = [i, i + 1].map(|k| {
                    let t = k as f32 / 8.;
                    w[0].lerp(w[1], t) - Vec3::Y * 5. * t * (1. - t)
                });
                s.beam(OAK, a, b, 0.32);
                let side = 0.7 * point(Vec2::new((b - a).x, (b - a).z).normalize().perp(), 0.);
                for k in [-1., 1.] {
                    s.rod(
                        SOOT,
                        a + k * side + 1.1 * Vec3::Y,
                        b + k * side + 1.1 * Vec3::Y,
                        0.05,
                    );
                }
            }
            let m = w[0].lerp(w[1], 0.5);
            folk(s, &[(m.x, m.z)], m.y - 1.);
        }
        // The way up.
        s.beam(OAK, Vec3::new(-44., at(-44., 14.), 14.), pts[0], 0.5);
    }
}

/// The Barron Falls, by Kuranda. It's either shouting or it's nearly off, and there's a train stops to see which.
pub(super) fn barron(s: &mut Site) {
    let phase = s.phase.unwrap_or("wire");
    let half = [250., 220.];
    let face = |x: f32| -58. + 12. * (0.05 * x).sin() + 0.003 * x * x;
    let river = [(-60., -220., 13.), (10., -140., 14.), (0., -58., 16.)];
    let run = [(0., 20., 8.), (-16., 90., 8.), (4., 220., 9.)];
    // Which side of the edge: more than nothing is out over the gorge.
    let out = |p: Vec2| p.y - face(p.x);
    let gorge = |p: Vec2| p.x.abs() - 62. - 0.1 * (p.y + 60.).max(0.);
    let high = |p: Vec2| {
        let top = 122. + 5. * wobble(p, 0.04, 0.05) + 20. * ease(60., 160., p.x.abs());
        let bed = top - 7. * ease(10., 0., along(p, &river));
        let slope = 118. * ease(104., -4., out(p));
        let lumps = 9. * wobble(p, 0.12, 0.1) * ease(0., 14., out(p)) * ease(104., 60., out(p));
        let floor = 2. + 3. * ease(0., 12., along(p, &run));
        let fall = (slope + lumps).max(floor);
        let t = ease(-6., 12., gorge(p)).max(ease(3., -3., out(p)));
        (fall * (1. - t) + bed * t) - 70. * ease(120., 210., p.y) * t
    };
    let full = phase == "quiet" || phase == "rail";
    let stream = |p: Vec2| {
        // Three ways down between the lumps, or one if they've got it all in the pipe.
        let w = if full { 9. } else { 3.4 };
        let t = p.x + 7. * (0.06 * p.y).sin();
        let one = t.abs() - w;
        if full {
            one.min((t - 30.).abs() - 7.).min((t + 31.).abs() - 8.)
        } else {
            one
        }
    };
    ground(s, half, [150, 134], high, |p, _, steep| {
        let wet = if out(p) < 0. {
            along(p, &river)
        } else if out(p) > 100. {
            along(p, &run)
        } else if gorge(p) < -4. {
            stream(p)
        } else {
            9.
        };
        if wet < 0. {
            return if out(p) > 0. && out(p) < 100. {
                [240, 244, 242]
            } else {
                [132, 152, 116]
            };
        }
        if gorge(p) < -2. && out(p) > 0. && out(p) < 108. {
            return mix(
                [132, 116, 104],
                [168, 146, 126],
                0.5 + 0.6 * wobble(p, 0.15, 0.13),
            );
        }
        mix([72, 108, 52], [132, 122, 102], 0.8 * steep - 0.7)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let track: f32 = -82.;
    jungle(s, half, 860, [17., 7.], lo, |p| {
        (gorge(p) > 14. || out(p) < -8.) && along(p, &river) > 6. && (p.x - track).abs() > 11.
    });
    let ways: &[(f32, f32)] = if full {
        &[(-31., 14.), (0., 17.), (29., 12.)]
    } else {
        &[(0., 6.)]
    };
    for &(x, w) in ways {
        for (d, drop) in [(1.5, 22.), (30., 24.), (58., 30.)] {
            let p = Vec2::new(x, face(x) + d);
            s.waterfall(Fall {
                lip: point(p, high(p) + 1.4),
                out: Vec2::Y,
                wide: w,
                drop,
                throw: 13.,
            });
        }
    }
    if phase == "quiet" {
        return;
    }
    // The railway goes along a shelf that people had to be let down on ropes to dig.
    let y = 129.;
    s.block([152, 136, 116], [track, 54., 9., 128.], 108., y);
    for x in [-0.7, 0.7] {
        s.block(SOOT, [track + x, 54., 0.16, 128.], y, y + 0.2);
    }
    let old = phase == "rail";
    let coach = if old { [122, 62, 52] } else { [146, 46, 56] };
    s.block(
        if old { SOOT } else { [62, 92, 142] },
        [track, 20., 2.8, 9.],
        y + 0.7,
        y + 3.6,
    );
    if old {
        s.post(
            SOOT,
            Vec2::new(track, 16.6),
            &[(0.4, y + 3.), (0.5, y + 5.2)],
            8,
        );
        for k in 0..3 {
            s.boulder(
                [216, 214, 210],
                Vec2::new(track - 0.8 * k as f32, 17. + 3. * k as f32),
                y + 6.6 + 1.6 * k as f32,
                0.9 + 0.5 * k as f32,
            );
        }
    }
    coaches(s, track, y, coach);
    s.block([176, 162, 142], [track + 5., 50., 4., 50.], y - 2., y + 0.7);
    s.block(LIME, [track + 6.9, 50., 0.12, 50.], y + 1.6, y + 1.76);
    let seen: Vec<_> = (0..7)
        .map(|i| (track + 5.6, 34. + 4.6 * i as f32))
        .collect();
    folk(s, &seen, y + 0.7);
    if !full {
        // A wall across the top. It's sent most of the river down a pipe to make the lights go.
        let p = Vec2::new(0., -76.);
        s.block(
            [176, 170, 162],
            [p.x, p.y, 44., 2.4],
            high(p) - 8.,
            high(p) + 2.4,
        );
    }
    if phase == "wire" {
        sky_wire(s, &lo);
    }
}

fn coaches(s: &mut Site, track: f32, y: f32, coach: [u8; 3]) {
    for i in 0..4 {
        let q = 33. + 13. * i as f32;
        s.block(coach, [track, q, 2.8, 12.], y + 0.7, y + 3.4);
        s.ridged(LIME, [track, q, 3.1, 12.2], y + 3.3, 0.5);
        for k in 0..5 {
            pane(
                s,
                SOOT,
                Vec3::new(track + 1.42, y + 1.8, q - 4.6 + 2.3 * k as f32),
                Vec2::X,
                [1.4, 1.],
            );
        }
    }
}

fn sky_wire(s: &mut Site, lo: &dyn Fn(Vec2) -> f32) {
    let a = Vec3::new(-170., 172., -150.);
    let b = Vec3::new(180., 158., -84.);
    for e in [a, a.lerp(b, 0.5), b] {
        let p = Vec2::new(e.x, e.z);
        let foot = lo(p).min(e.y - 20.);
        s.taper(
            [152, 158, 156],
            [p.x, p.y, 2.6, 2.6],
            foot - 1.,
            e.y,
            [1.2, 1.2],
        );
        s.block([152, 158, 156], [p.x, p.y, 1., 7.], e.y - 0.4, e.y + 0.3);
    }
    for d in [-3., 3.] {
        let off = d * Vec3::Z;
        s.rod(SOOT, a + off, b + off, 0.07);
        for i in 0..5 {
            let m = (a + off).lerp(b + off, 0.13 + 0.17 * i as f32);
            s.rod(SOOT, m, m - 2.4 * Vec3::Y, 0.05);
            s.block([72, 142, 92], [m.x, m.z, 2.2, 1.6], m.y - 4.4, m.y - 2.4);
        }
    }
}

/// Dove Lake, under Cradle Mountain, in Tasmania. The shed's only small. Everybody takes its picture.
pub(super) fn dove(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [290., 280.];
    let lake = |p: Vec2| {
        let q = (p - Vec2::new(0., 10.)) / Vec2::new(104., 124.);
        (q.length() + 0.07 * (3. * q.y.atan2(q.x)).sin() - 1.) * 110.
    };
    // Two horns, with a dip between. Something enormous sat on it.
    let saw = |x: f32| {
        let horn = |at: f32, w: f32, h: f32| h * ease(w, 0., (x - at).abs());
        100. + horn(-46., 60., 62.)
            + horn(56., 74., 78.)
            + 5. * (0.21 * x).sin()
            + 4. * (0.37 * x + 1.).sin()
    };
    let high = |p: Vec2| {
        let l = lake(p);
        let shore =
            1. + 7. * ease(0., 26., l) + 10. * ease(60., 130., p.x.abs()) * ease(0., 60., l);
        let z = p.y + 196.;
        let rock = saw(p.x) * ease(-46., -6., z) * ease(74., 4., z) * ease(220., 120., p.x.abs());
        if l < 0. {
            0.2
        } else {
            shore.max(rock) + wobble(p, 0.09, 0.1)
        }
    };
    ground(s, half, [164, 156], high, |p, y, steep| {
        if lake(p) < 0. {
            return mix(
                [42, 62, 76],
                [62, 86, 98],
                0.5 + 0.5 * wobble(p, 0.05, 0.08),
            );
        }
        if lake(p) < 5. {
            return [206, 200, 188];
        }
        let c = mix(
            [142, 142, 84],
            [176, 158, 96],
            0.5 + 0.6 * wobble(p, 0.08, 0.07),
        );
        if y > 26. && steep > 0.5 {
            return tone([132, 128, 132], (16. * (0.5 * p.x).sin()) as i32);
        }
        c
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // Stone pipes, stood on end. It's what the whole mountain's made of.
    for i in 0..s.steps(44, 30, 12) {
        let x = -96. + 4.4 * i as f32 * 44. / s.steps(44, 30, 12) as f32;
        let p = Vec2::new(x, -193. + 7. * odd(i + 3));
        let top = saw(x) - 3. + 4. * odd(i + 103);
        s.post(
            tone([126, 122, 128], (i % 5) as i32 * 5 - 10),
            p,
            &[(2.8, top - 42.), (2.2, top)],
            6,
        );
    }
    jungle(s, half, 420, [7., 0.], lo, |p| {
        lake(p) > 12. && lake(p) < 110. && p.y > -130. && !(p.x.abs() < 40. && p.y > 110.)
    });
    for i in 0..s.steps(260, 170, 40) {
        // Buttongrass. It's all pom-poms.
        let p = Vec2::new(-190. + 380. * odd(i + 41), 60. + 150. * odd(i + 741));
        if lake(p) > 8. {
            s.boulder(
                mix([196, 172, 92], [152, 152, 82], odd(i + 941)),
                p,
                lo(p) + 0.2,
                0.8,
            );
        }
    }
    let old = Vec2::new(30., 160.);
    let y = lo(old);
    if matches!(phase, "quiet" | "waldheim") {
        // A tiger that's really a sort of kangaroo. There were still some. They could open their mouths very wide.
        for (d, t) in [(Vec2::ZERO, 0.4), (Vec2::new(5., 3.), 0.9)] {
            let p = old + d;
            beast(s, [186, 152, 106], p, t, lo(p), [1.4, 0.44, 0.5], 0.5);
            if s.near() {
                s.placed(p, t, |s| {
                    for k in 0..6 {
                        s.block(
                            [72, 56, 46],
                            [-0.62 + 0.15 * k as f32, 0., 0.06, 0.46],
                            lo(p) + 0.6,
                            lo(p) + 1.02,
                        );
                    }
                    s.rod(
                        [186, 152, 106],
                        Vec3::new(-0.7, y + 0.9, 0.),
                        Vec3::new(-1.5, y + 0.7, 0.),
                        0.07,
                    );
                });
            }
        }
    }
    for i in 0..5 {
        // Wombats. Their poo's square. I've counted the sides.
        let p = Vec2::new(-26. - 6. * i as f32, 156. + 5. * (i % 2) as f32);
        beast(
            s,
            [126, 106, 88],
            p,
            1.3 * i as f32,
            lo(p),
            [0.9, 0.56, 0.5],
            0.16,
        );
    }
    if phase == "waldheim" {
        let p = Vec2::new(-60., 196.);
        s.block(
            [152, 132, 108],
            [p.x, p.y, 14., 7.],
            lo(p) - 0.4,
            lo(p) + 3.,
        );
        s.ridged([142, 128, 112], [p.x, p.y, 15., 8.4], lo(p) + 2.9, 4.4);
        s.block(
            [142, 136, 130],
            [p.x + 5., p.y - 3., 1.6, 1.6],
            lo(p) + 2.,
            lo(p) + 8.4,
        );
        pane(
            s,
            SOOT,
            Vec3::new(p.x, lo(p), p.y + 3.54),
            Vec2::Y,
            [1.2, 2.1],
        );
        folk(s, &[(p.x + 2., p.y + 6.)], lo(p));
    }
    if matches!(phase, "shed" | "now") {
        // On the shore, with its feet in.
        let p = Vec2::new(16., 131.);
        let y = 1.4 + LOW;
        for x in [-2.6, 2.6] {
            for z in [-4.4, 0., 4.4] {
                s.block(OAK, [p.x + x, p.y + z, 0.3, 0.3], -0.5, y + 2.);
            }
        }
        s.block([142, 126, 106], [p.x, p.y, 6., 10.], y - 0.6, y + 2.2);
        s.placed(p, TAU / 4., |s| {
            s.ridged([124, 112, 98], [0., 0., 11., 7.2], y + 2.1, 3.4)
        });
        pane(
            s,
            SOOT,
            Vec3::new(p.x, y - 0.5, p.y - 5.02),
            Vec2::NEG_Y,
            [3.4, 2.5],
        );
        launch(
            s,
            [152, 122, 92],
            Vec2::new(16., 118.),
            -1.5,
            0.3 + LOW,
            &[(0., 0.)],
        );
        if phase == "now" {
            folk(
                s,
                &[
                    (4., 139.),
                    (0., 141.),
                    (-4., 140.),
                    (26., 141.),
                    (30., 140.),
                ],
                lo(Vec2::new(0., 140.)),
            );
            for i in 0..14 {
                let q = Vec2::new(-52. + 7. * i as f32, 148.);
                s.block(OAK, [q.x, q.y, 7., 1.5], lo(q) - 0.2, lo(q) + 0.3);
            }
        }
    }
}

/// Ubirr, in Kakadu. A rock with a lot of ceilings, and a flat green forever on one side of it.
pub(super) fn ubirr(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let half = [230., 200.];
    let marsh = |p: Vec2| p.x + 40. + 16. * (0.03 * p.y).sin();
    let pool = |p: Vec2| wobble(p, 0.045, 0.036) + 0.4 * wobble(p, 0.09, 0.07);
    let high = |p: Vec2| {
        1. + 3. * ease(0., 26., marsh(p)) + 0.6 * wobble(p, 0.05, 0.06) * ease(0., 10., marsh(p))
    };
    ground(s, half, [132, 116], high, |p, _, _| {
        if marsh(p) < 0. {
            return if pool(p) > 0.42 {
                [112, 152, 168]
            } else {
                mix(
                    [112, 168, 66],
                    [146, 186, 82],
                    0.5 + 0.6 * wobble(p, 0.08, 0.1),
                )
            };
        }
        mix(
            [196, 146, 96],
            [176, 152, 88],
            0.5 + 0.6 * wobble(p, 0.06, 0.05),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // It's been a beach, and it's been under a beach. It's in layers, and every layer's got a hat on.
    let tones = [
        [188, 132, 96],
        [212, 166, 122],
        [162, 108, 84],
        [196, 146, 106],
    ];
    for (i, (x, z, l, w, h)) in [
        (0., 0., 62., 40., 26.),
        (46., 22., 44., 34., 19.),
        (30., -36., 50., 30., 22.),
        (-6., 40., 30., 24., 14.),
        (86., -10., 36., 40., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        let c = Vec2::new(x, z);
        let n = 5;
        for k in 0..n {
            let t = k as f32 / n as f32;
            let grow = 1. - 0.34 * t + if k % 2 == 1 { 0.1 } else { 0. };
            let y = lo(c) - 1. + t * h;
            s.placed(
                c + Vec2::new(
                    1.4 * wobble(Vec2::splat(k as f32), 2.1, 0.7),
                    0.8 * k as f32,
                ),
                0.22 * i as f32 + 0.06 * k as f32,
                |s| {
                    s.taper(
                        tones[(k + i) % 4],
                        [0., 0., l * grow, w * grow],
                        y,
                        y + h / n as f32 + 0.3,
                        [l * grow * 0.95, w * grow * 0.93],
                    );
                },
            );
        }
    }
    // A ceiling to sit under. There are pictures up there, and they're not mine to copy down for you.
    let den = Vec2::new(-34., 6.);
    s.taper(
        [206, 158, 116],
        [den.x + 6., den.y, 30., 26.],
        lo(den) + 8.,
        lo(den) + 14.,
        [24., 22.],
    );
    s.taper(
        [176, 122, 90],
        [den.x + 14., den.y, 14., 22.],
        lo(den) - 1.,
        lo(den) + 9.,
        [16., 23.],
    );
    jungle(s, half, 260, [10., 5.], lo, |p| {
        marsh(p) > 14. && p.distance(Vec2::new(28., 0.)) > 78. && !(p.x < 0. && p.y.abs() < 60.)
    });
    for i in 0..34 {
        // Magpie geese, thousands of them. I've only done the ones at the front.
        let p = Vec2::new(-74. - 40. * odd(i + 3), -70. + 140. * odd(i + 303));
        if s.near() && pool(p) < 0.4 {
            s.boulder(LIME, p, lo(p) + 0.6, 0.4);
            s.rod(
                SOOT,
                point(p, lo(p) + 0.8),
                point(p + 0.3 * Vec2::X, lo(p) + 1.5),
                0.08,
            );
        }
    }
    let floor = lo(den);
    let shoot = phase == "hides";
    if shoot || phase == "quiet" {
        folk(s, &[(-40., 2.), (-42., 6.), (-39., 10.), (-44., 9.)], floor);
        s.post(
            [232, 142, 62],
            den - Vec2::new(10., 0.),
            &[(0.5, floor), (0., floor + 1.1)],
            6,
        );
    }
    if shoot {
        for i in 0..9 {
            // They were brought here from a very long way off, and let go, and there got to be lots.
            let p = Vec2::new(-70. - 9. * (i % 5) as f32, 24. + 9. * (i / 5) as f32);
            beast(
                s,
                [82, 76, 78],
                p,
                0.8 * i as f32,
                lo(p),
                [2., 0.9, 1.],
                0.8,
            );
            if s.near() {
                s.rod(
                    [176, 168, 152],
                    point(p + Vec2::new(0.6, -0.8), lo(p) + 1.9),
                    point(p + Vec2::new(0.6, 0.8), lo(p) + 1.9),
                    0.07,
                );
            }
        }
        for i in 0..3 {
            let p = Vec2::new(-22. + 9. * i as f32, 74.);
            s.ridged([186, 162, 126], [p.x, p.y, 6., 5.], lo(p) + 1.8, 1.8);
            for (a, b) in [(-2.4, -2.), (-2.4, 2.), (2.4, -2.), (2.4, 2.)] {
                s.block(OAK, [p.x + a, p.y + b, 0.2, 0.2], lo(p) - 0.4, lo(p) + 2.);
            }
        }
    }
    if phase == "park" {
        // Everybody goes up and sits on the top and waits for the sun to go in. Then they clap it.
        let y = lo(Vec2::ZERO) + 25.;
        let sat: Vec<_> = (0..9)
            .map(|i| (-12. + 2.2 * i as f32, 1. + 3. * (i % 2) as f32))
            .collect();
        folk(s, &sat, y);
        folk(s, &[(-42., 4.), (-43., 8.)], floor);
    }
}
