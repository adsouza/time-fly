//! Three places with a beach, and who's been on it.
use super::*;

/// Velho Airão, on the Rio Negro, which is the colour of tea. The river's at `+z`.
pub(super) fn airao(s: &mut Site) {
    let phase = s.phase.unwrap_or("kept");
    let half = [180., 150.];
    let edge = |p: Vec2| 34. - p.y + 6. * (0.045 * p.x).sin();
    let high =
        |p: Vec2| 4.2 * ease(0., 14., edge(p)) + 0.5 * (0.07 * p.x).sin() * ease(20., 40., edge(p));
    let opened = |p: Vec2| (p / Vec2::new(66., 30.)).length() < 1. + 0.1 * (0.2 * p.x).sin();
    let street = !matches!(phase, "quiet" | "ruins");
    ground(s, half, [110, 92], high, |p, _, _| {
        let d = edge(p);
        if d < 0. {
            mix([112, 88, 58], [44, 38, 34], -0.05 * d)
        } else if d < 12. {
            [214, 202, 172]
        } else if street && opened(p) {
            mix(
                [146, 158, 88],
                [186, 164, 122],
                0.5 + 0.7 * (0.13 * p.x).sin() * (0.2 * p.y).cos(),
            )
        } else {
            tone(FLOOR, (12. * (0.12 * p.x).sin()) as i32)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let clear = match phase {
        "quiet" => 0.,
        "village" => 0.8,
        "ruins" => 0.5,
        _ => 1.,
    };
    let row = [
        (-46., -4.),
        (-27., -2.),
        (-9., -6.),
        (12., -3.),
        (31., -5.),
        (49., -2.),
    ];
    let ruined = matches!(phase, "ruins" | "kept");
    jungle(s, half, 620, 17., true, hi, |p| {
        let house = ruined && row.iter().any(|&(x, z)| p.distance(Vec2::new(x, z)) < 9.);
        edge(p) > 15. && (p / Vec2::new(66., 30.)).length() > clear && !house
    });
    // Pink dolphins. They come up and breathe out, and go down again and don't explain.
    for (x, z, t) in [(-20., 62., 0.4), (24., 70., 2.8), (30., 74., 2.7)] {
        if s.near() {
            s.placed(Vec2::new(x, z), t, |s| {
                s.taper(
                    [226, 152, 156],
                    [0., 0., 2.2, 0.6],
                    LOW - 0.2,
                    LOW + 0.4,
                    [0.9, 0.2],
                );
            });
        }
    }
    match phase {
        "village" => {
            for (i, (x, z)) in row.into_iter().enumerate() {
                hut(s, [x, z + 3. * odd(i), 8., 5.6], hi(Vec2::new(x, z)), 2.4);
            }
            // The priests' house, with the cross on the wrong way up for a bird to sit on.
            let y = hi(Vec2::new(0., -20.));
            s.block(LIME, [0., -20., 8., 14.], y - 0.5, y + 4.);
            s.placed(Vec2::new(0., -20.), 0.5 * PI, |s| {
                s.ridged(THATCH, [0., 0., 15., 9.4], y + 3.9, 3.6);
            });
            pane(s, SOOT, Vec3::new(0., y, -13.), Vec2::Y, [1.6, 2.6]);
            s.block(OAK, [0., -6., 0.24, 0.24], y - 0.4, y + 4.4);
            s.block(OAK, [0., -6., 1.8, 0.24], y + 3.2, y + 3.44);
            folk(
                s,
                &[(-14., 6.), (-12., 7.), (6., 4.), (20., 6.)],
                hi(Vec2::new(0., 6.)),
            );
        }
        "rubber" | "going" => {
            rubber_town(s, phase, row, &hi);
        }
        "ruins" | "kept" => {
            rubber_ruins(s, phase, row, &hi);
        }
        _ => {}
    }
}

fn rubber_town(s: &mut Site, phase: &str, row: [(f32, f32); 6], hi: &dyn Fn(Vec2) -> f32) {
    let rich = phase == "rubber";
    for (i, (x, z)) in row.into_iter().enumerate() {
        let y = hi(Vec2::new(x, z)) + 0.5;
        let paint = [
            [226, 196, 132],
            [156, 186, 192],
            [232, 222, 202],
            [206, 142, 122],
        ][i % 4];
        let c = if rich {
            paint
        } else {
            mix(paint, [152, 146, 126], 0.5)
        };
        s.block(c, [x, z, 13., 9.], y - 1., y + 4.6);
        s.block(LIME, [x, z, 13.4, 9.4], y + 4.5, y + 4.9);
        s.ridged([172, 92, 66], [x, z, 13.4, 9.4], y + 4.8, 2.6);
        for k in 0..4 {
            let at = Vec3::new(
                x - 4.8 + 3.2 * k as f32,
                y + if k == 1 { 0. } else { 1. },
                z + 4.5,
            );
            pane(
                s,
                if rich { PANE } else { SOOT },
                at,
                Vec2::Y,
                [1.4, if k == 1 { 3.2 } else { 2.2 }],
            );
        }
    }
    let q = hi(Vec2::new(0., 14.)) + 0.3;
    for i in 0..9 {
        let z = 24. + 4. * i as f32;
        for x in [-3., 3.] {
            s.block(OAK, [x, z, 0.4, 0.4], -1., q);
        }
    }
    s.block([152, 122, 92], [0., 38., 7., 40.], q - 0.3, q);
    let balls = if rich { 26 } else { 3 };
    for i in 0..balls {
        // Rubber comes in balls. That's how it comes.
        let p = Vec2::new(-2. + 1.3 * (i % 4) as f32, 24. + 1.3 * (i / 4) as f32);
        s.boulder([62, 56, 52], p, q + 0.4, 0.56);
    }
    if rich {
        steamer(s, Vec2::new(18., 60.));
        folk(s, &[(-1., 34.), (1., 38.), (0., 42.)], q);
        folk(
            s,
            &[(-20., 7.), (-18., 8.), (4., 8.), (22., 7.), (24., 6.)],
            hi(Vec2::new(0., 7.)),
        );
    } else {
        canoe(s, OAK, Vec2::new(12., 52.), 0.6, &[(0., 0.), (1.4, 0.)]);
        folk(s, &[(-6., 7.)], hi(Vec2::new(-6., 7.)));
    }
}

fn rubber_ruins(s: &mut Site, phase: &str, row: [(f32, f32); 6], hi: &dyn Fn(Vec2) -> f32) {
    for (i, (x, z)) in row.into_iter().enumerate() {
        let y = hi(Vec2::new(x, z)) - 0.6;
        let c = tone([172, 152, 126], (14. * (i as f32).sin()) as i32);
        let h = 2.2 + 2. * odd(i + 5);
        for side in [-1., 1.] {
            s.broken(c, [x, z + 4.2 * side, 13., 0.8], y, h);
            s.broken(c, [x + 6.1 * side, z, 0.8, 9.], y, 0.8 * h);
        }
        // There's a tree standing on this wall. It's got its roots down both sides, like legs.
        let p = Vec2::new(x - 4. + 8. * odd(i + 15), z + 4.2);
        for k in 0..5 {
            let q = p + Vec2::new(2. * k as f32 - 4., 0.5 * (k % 2) as f32 + 0.3);
            s.beam([142, 126, 106], point(p, y + h), point(q, y), 0.16);
        }
        tree(s, LEAF, p, y + 0.8 * h, 8. + 5. * odd(i + 25));
    }
    if phase == "kept" {
        let p = Vec2::new(-28., 16.);
        hut(s, [p.x, p.y, 7., 5.], hi(p), 2.3);
        folk(
            s,
            &[(-20., 13.), (2., 5.), (4., 6.)],
            hi(Vec2::new(-10., 8.)),
        );
        launch(s, LIME, Vec2::new(-22., 40.), 1.4, LOW, &[]);
    }
}

/// A river steamer, with a chimney and somewhere to be cross about the heat.
fn steamer(s: &mut Site, p: Vec2) {
    s.placed(p, 0.06, |s| {
        s.taper(
            [232, 226, 212],
            [0., 0., 28., 6.],
            LOW - 0.6,
            LOW + 1.4,
            [32., 7.],
        );
        for y in [1.4, 4.] {
            s.block([222, 214, 196], [-1., 0., 24., 5.], LOW + y, LOW + y + 2.3);
            s.block(
                [152, 122, 92],
                [-1., 0., 27., 7.],
                LOW + y + 2.3,
                LOW + y + 2.6,
            );
            for i in 0..10 {
                for z in [-3.2, 3.2] {
                    s.block(
                        LIME,
                        [-13. + 2.7 * i as f32, z, 0.16, 0.16],
                        LOW + y,
                        LOW + y + 2.4,
                    );
                }
            }
        }
        s.post(
            SOOT,
            Vec2::new(5., 0.),
            &[(0.6, LOW + 6.), (0.6, LOW + 12.)],
            10,
        );
    });
}

/// Barra Velha, on the coast where the ships came in. The sea's at `+x`, and the river's on the left of it.
pub(super) fn pataxo(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [190., 160.];
    let edge = |p: Vec2| 46. - p.x + 7. * (0.04 * p.y).sin();
    let high = |p: Vec2| {
        let d = edge(p);
        2. * ease(0., 12., d)
            + 6. * ease(24., 60., d)
            + 0.6 * (0.06 * p.x).sin() * ease(40., 60., d)
    };
    ground(s, half, [116, 98], high, |p, y, _| {
        let d = edge(p);
        if d < 0. {
            let wave = ((0.32 * d).sin() - 0.86).max(0.) * 6. * ease(-50., -10., d);
            mix(mix([132, 190, 182], [52, 122, 146], -0.03 * d), LIME, wave)
        } else if y < 3.4 {
            [238, 222, 182]
        } else {
            let k = (0.11 * p.x).sin() * (0.1 * p.y).cos();
            mix([142, 156, 86], [186, 172, 122], 0.4 + 0.6 * k)
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let homes = !matches!(phase, "quiet" | "ships");
    let ring = Vec2::new(-34., 0.);
    jungle(s, half, 420, 11., true, hi, |p| {
        edge(p) > 70. - 20. * (0.07 * p.y).sin() && (!homes || p.distance(ring) > 40.)
    });
    for i in 0..s.steps(40, 34, 20) {
        let p = Vec2::new(6. + 22. * odd(i + 9), -110. + 220. * odd(i + 109));
        if edge(p) > 15. {
            // Coconuts only came afterwards. They got here by boat, like everybody who's early.
            if phase == "quiet" || phase == "ships" {
                tree(s, [92, 122, 66], p, hi(p), 4.);
            } else {
                palm(s, p, hi(p) - 0.2, 9. + 4. * odd(i + 209));
            }
        }
    }
    match phase {
        "ships" => {
            for (x, z, k) in [(116., -40., 1.), (128., 20., 0.8), (104., 62., 0.7)] {
                nau(s, Vec2::new(x, z), k);
            }
            launch(
                s,
                OAK,
                Vec2::new(62., 8.),
                0.1,
                LOW,
                &[(-1., 0.), (0., 0.4), (1., -0.3)],
            );
            folk(
                s,
                &[(36., 4.), (37., 7.), (35., 9.), (34., 2.), (30., 12.)],
                hi(Vec2::new(35., 6.)),
            );
        }
        "village" | "few" | "now" => {
            let n = match phase {
                "village" => 11,
                "few" => 4,
                _ => 16,
            };
            for i in 0..n {
                let a = TAU * i as f32 / n as f32 + 0.2;
                let p = ring + (24. + 6. * (i % 2) as f32) * Vec2::from_angle(a);
                let y = hi(p);
                if phase == "now" && i % 3 == 0 {
                    // A round one, for everybody. The roof does all the work.
                    s.post([172, 122, 82], p, &[(4., y - 0.5), (4., y + 2.2)], 12);
                    s.post(THATCH, p, &[(5.6, y + 2.), (3., y + 4.4), (0., y + 7.)], 14);
                    pane(s, SOOT, Vec3::new(p.x + 3.96, y, p.y), Vec2::X, [1.3, 2.]);
                } else if phase == "now" {
                    cottage(
                        s,
                        [[232, 212, 172], [172, 92, 66]],
                        [p.x, p.y, 7., 5.],
                        y + 0.2,
                        2.6,
                    );
                } else {
                    hut(s, [p.x, p.y, 7., 5.], y, 2.2);
                }
            }
            let g = hi(ring);
            folk(
                s,
                &[(-34., 2.), (-31., -4.), (-37., -3.), (-40., 5.), (-30., 6.)]
                    [..if phase == "few" { 3 } else { 5 }],
                g,
            );
            for i in 0..3 {
                let p = Vec2::new(33., -16. + 5. * i as f32);
                s.placed(p, 0.2, |s| {
                    s.taper(OAK, [0., 0., 6., 0.9], hi(p) - 0.2, hi(p) + 0.6, [7., 1.2]);
                });
            }
        }
        _ => {
            folk(s, &[(34., 3.), (35., 6.)], hi(Vec2::new(34., 4.)));
        }
    }
}

/// A ship with a cross on each sail. `k` is how much of one.
fn nau(s: &mut Site, p: Vec2, k: f32) {
    s.placed(p, 0.3, |s| {
        s.taper(
            [112, 82, 58],
            [0., 0., 20. * k, 6. * k],
            LOW - 0.8,
            LOW + 3. * k,
            [25. * k, 8. * k],
        );
        s.block(
            [126, 92, 64],
            [-9.6 * k, 0., 6. * k, 7. * k],
            LOW + 2.9 * k,
            LOW + 6. * k,
        );
        s.block(
            [126, 92, 64],
            [9.6 * k, 0., 4. * k, 5. * k],
            LOW + 2.9 * k,
            LOW + 5. * k,
        );
        for (x, h) in [(-7.4, 14.), (0., 21.), (7.4, 16.)] {
            s.beam(
                OAK,
                Vec3::new(x * k, LOW, 0.),
                Vec3::new(x * k, LOW + h * k, 0.),
                0.22 * k,
            );
            let [lo, hi] = [LOW + 0.38 * h * k, LOW + 0.92 * h * k];
            let w = 0.44 * h * k;
            s.block(LIME, [(x + 0.6) * k, 0., 0.3 * k, w], lo, hi);
            for side in [-0.17, 0.17] {
                let at = (x + 0.6 + side) * k;
                s.block(
                    [182, 52, 46],
                    [at, 0., 0.04, 0.16 * w],
                    lo + 0.1 * w,
                    hi - 0.1 * w,
                );
                s.block(
                    [182, 52, 46],
                    [at, 0., 0.05, 0.6 * w],
                    0.5 * (lo + hi) - 0.08 * w,
                    0.5 * (lo + hi) + 0.08 * w,
                );
            }
        }
    });
}

/// Superagüi: mud, mangroves, and somebody small and gold. The bay's at `+z`.
pub(super) fn superagui(s: &mut Site) {
    let phase = s.phase.unwrap_or("gold");
    let half = [170., 140.];
    let edge = |p: Vec2| 30. - p.y + 7. * (0.05 * p.x).sin();
    let high =
        |p: Vec2| 1.6 * ease(0., 10., edge(p)) + 0.4 * (0.08 * p.x).sin() * ease(14., 30., edge(p));
    ground(s, half, [104, 88], high, |p, _, _| {
        let d = edge(p);
        if d < 0. {
            mix([152, 160, 132], [82, 112, 108], -0.04 * d)
        } else if d < 13. {
            [228, 216, 182]
        } else {
            tone(
                [122, 142, 78],
                (14. * (0.1 * p.x).sin() * (0.13 * p.y).cos()) as i32,
            )
        }
    });
    let hi = |p: Vec2| high(p) + LOW - 0.1;
    let homes = phase != "quiet";
    jungle(s, half, 520, 14., true, hi, |p| {
        edge(p) > 15. && (!homes || (p / Vec2::new(60., 28.)).length() > 1.)
    });
    for i in 0..s.steps(70, 44, 0) {
        // Mangroves. They're standing on tiptoe, so as not to get their knees wet.
        let x = if i % 2 == 0 {
            -124. + 50. * odd(i + 5)
        } else {
            74. + 50. * odd(i + 5)
        };
        let p = Vec2::new(x, 34. + 24. * odd(i + 105));
        if (p / Vec2::from(half)).length() > 0.76 {
            continue;
        }
        for k in 0..5 {
            let q = p + 1.5 * Vec2::from_angle(1.26 * k as f32);
            s.rod(
                [132, 112, 88],
                point(q, LOW - 0.3),
                point(p, LOW + 1.8),
                0.08,
            );
        }
        s.boulder([86, 122, 66], p, LOW + 3.4, 2.1);
    }
    for i in 0..9 {
        let at = Vec3::new(
            -50. + 12. * i as f32,
            24. + 4. * odd(i + 3),
            20. + 14. * odd(i + 33),
        );
        glider(s, [72, 142, 82], at, 0.2, 0.9);
    }
    if homes {
        let n = [7, 9, 10][usize::from(phase == "fishing") + 2 * usize::from(phase == "gold")];
        for i in 0..n {
            let p = Vec2::new(-46. + 19. * (i % 6) as f32, 4. - 14. * (i / 6) as f32);
            let paint = match phase {
                "colony" => [226, 220, 204],
                "fishing" => [152, 128, 98],
                _ => [[122, 172, 186], [232, 196, 122], [206, 132, 112]][i % 3],
            };
            let roof = if phase == "gold" {
                [172, 96, 72]
            } else {
                THATCH
            };
            cottage(s, [paint, roof], [p.x, p.y, 8., 6.], hi(p) + 0.3, 2.7);
        }
    }
    let g = hi(Vec2::new(0., 14.));
    match phase {
        "colony" => {
            // Somebody painting it. He's come from Switzerland, and it's the wrong shape, and he likes it.
            let p = Vec2::new(16., 13.);
            for a in [0., 2.1, 4.2] {
                s.rod(
                    OAK,
                    point(p + 0.6 * Vec2::from_angle(a), g - 0.1),
                    point(p, g + 1.6),
                    0.05,
                );
            }
            s.block(LIME, [p.x, p.y + 0.12, 1., 0.06], g + 0.8, g + 1.6);
            folk(s, &[(16., 11.8), (-10., 12.), (-8., 13.), (-26., 12.)], g);
            canoe(s, OAK, Vec2::new(-6., 42.), 0.3, &[(0., 0.)]);
        }
        "fishing" | "gold" => {
            for (i, x) in [-24., -14., 6., 30.].into_iter().enumerate() {
                let c = [
                    [72, 122, 162],
                    [226, 172, 72],
                    [186, 72, 62],
                    [232, 228, 216],
                ][i];
                canoe(
                    s,
                    if phase == "gold" { c } else { OAK },
                    Vec2::new(x, 40. + 3. * (i % 2) as f32),
                    0.4 + 0.3 * i as f32,
                    &[],
                );
            }
            for i in 0..3 {
                // Nets, hung up. They're all hole.
                let x = -20. + 9. * i as f32;
                for z in [12., 17.] {
                    s.block(OAK, [x, z, 0.16, 0.16], g - 0.3, g + 2.);
                }
                for k in 0..5 {
                    let y = g + 0.4 + 0.36 * k as f32;
                    s.rod(
                        [122, 152, 142],
                        Vec3::new(x, y, 12.),
                        Vec3::new(x, y, 17.),
                        0.03,
                    );
                }
            }
            folk(s, &[(-14., 14.), (2., 14.), (4., 15.)], g);
        }
        _ => {}
    }
    // The gold ones. They were here at every date. Nobody'd said so.
    let p = Vec2::new(64., 6.);
    let y = hi(p);
    s.beam([132, 112, 92], point(p, y - 0.4), point(p, y + 6.4), 0.3);
    s.boulder(LEAF, p, y + 8.2, 2.6);
    s.beam(
        [132, 112, 92],
        point(p, y + 3.6),
        Vec3::new(p.x - 4.6, y + 4.4, p.y + 1.4),
        0.16,
    );
    if s.near() {
        for i in 0..4 {
            let t = 0.3 + 0.2 * i as f32;
            let at = Vec2::new(p.x - 4.6 * t, p.y + 1.4 * t);
            let f = y + 3.7 + 0.8 * t;
            let gold = [226, 152, 56];
            s.taper(gold, [at.x, at.y, 0.34, 0.26], f, f + 0.44, [0.2, 0.2]);
            s.block(
                [42, 38, 36],
                [at.x, at.y + 0.04, 0.24, 0.24],
                f + 0.42,
                f + 0.64,
            );
            s.rod(
                [42, 38, 36],
                point(at, f + 0.06),
                point(at - Vec2::new(0.1, 0.1), f - 0.6),
                0.04,
            );
        }
    }
    if phase == "gold" {
        folk(s, &[(59., 13.), (60.4, 13.6)], hi(Vec2::new(60., 13.)));
    }
}
