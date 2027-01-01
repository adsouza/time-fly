//! Three cold places: one with a lot of feet in it, one with a few, and one that moves.
use super::*;

/// The Putorana plateau, in Siberia. All its mountains have had their tops put away.
pub(super) fn reindeer(s: &mut Site) {
    let phase = s.phase.unwrap_or("reserve");
    let half = [280., 250.];
    let lake =
        |p: Vec2| (p.y - 22. + 9. * (0.022 * p.x).sin()).abs() - 34. - 5. * (0.05 * p.x).sin();
    let gully = |p: Vec2| (p.x - 52. - 5. * (0.05 * p.y).sin()).abs() - 3.;
    // Flat, and then down a bit, and flat, and then down a bit. It came out of the ground runny.
    let steps = |d: f32| {
        (0..5)
            .map(|i| {
                let at = 26. + 17. * i as f32;
                16. * ease(at, at + 5., d)
            })
            .sum::<f32>()
    };
    let high = |p: Vec2| {
        let d = lake(p) + 6. * (0.05 * p.x + 0.6).sin() + 3. * (0.13 * p.x).sin();
        let t = if p.y < 0. { 1. } else { 0.24 };
        let cut = if p.y < 0. {
            2.5 * ease(4., 0., gully(p))
        } else {
            0.
        };
        1.8 + 2. * ease(-1., 9., lake(p)) + t * steps(d) - cut
    };
    ground(s, half, [180, 160], high, |p, y, steep| {
        if lake(p) < 0. {
            return mix([112, 152, 166], [52, 92, 122], -lake(p) / 26.);
        }
        if gully(p) < 0. && p.y < -10. {
            return [222, 234, 238];
        }
        let c = mix(
            [142, 132, 72],
            [176, 112, 62],
            0.5 + 0.6 * wobble(p, 0.08, 0.1),
        );
        let c = mix(c, [152, 152, 142], (y - 46.) / 30.);
        mix(c, [92, 84, 80], 1.3 * steep - 0.6)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    firs(s, half, 300, 9., lo, |p| {
        (3. ..24.).contains(&lake(p)) && gully(p) > 6. && p.x.abs() > 34.
    });
    for i in 0..5 {
        // Down every step, without looking.
        let d = 26. + 17. * i as f32;
        let z = (0..240)
            .map(|k| 0. - 0.6 * k as f32)
            .find(|&z| {
                let p = Vec2::new(52., z);
                lake(p) + 6. * (0.05 * p.x + 0.6).sin() + 3. * (0.13 * p.x).sin() > d + 4.
            })
            .unwrap_or(-100.);
        let x = 52. + 5. * (0.05 * z).sin();
        s.waterfall(Fall {
            lip: Vec3::new(x, high(Vec2::new(x, z)) + 0.6, z),
            out: Vec2::Y,
            wide: 6.,
            drop: 16.,
            throw: 4.,
        });
    }
    // Everybody's going south. If there's a lake in the way, that's the lake's business.
    let grey = [[152, 132, 116], [186, 172, 156]];
    let size = [1.5, 0.56, 0.66, 0.8];
    let turn = 0.5 * PI;
    herd(
        s,
        grey,
        [Vec2::new(-8., 88.), Vec2::new(30., 30.)],
        90,
        turn,
        lo,
        size,
    );
    herd(
        s,
        grey,
        [Vec2::new(-4., -20.), Vec2::new(24., 6.)],
        26,
        turn,
        lo,
        size,
    );
    for i in 0..60 {
        // The swimmers are mostly noses and coat stands.
        let p = Vec2::new(-26. + 44. * odd(i + 3), -8. + 58. * odd(i + 303));
        if s.near() && lake(p) < -2. {
            let y = lo(p);
            s.taper(
                grey[i % 2],
                [p.x, p.y, 0.6, 1.4],
                y - 0.2,
                y + 0.3,
                [0.3, 1.],
            );
            s.boulder(grey[i % 2], p + Vec2::Y * 0.9, y + 0.5, 0.26);
            for k in [-1., 1.] {
                s.rod(
                    [206, 186, 156],
                    point(p + Vec2::new(0.1 * k, 0.8), y + 0.7),
                    point(p + Vec2::new(0.5 * k, 0.5), y + 1.5),
                    0.04,
                );
            }
        }
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    match phase {
        "hunters" => {
            for (x, z) in [(-86., 78.), (-76., 86.), (-94., 90.)] {
                let p = Vec2::new(x, z);
                s.post(
                    [146, 116, 86],
                    p,
                    &[(2.4, lo(p) - 0.3), (0.2, lo(p) + 4.4)],
                    s.steps(9, 7, 5),
                );
            }
            folk(s, &[(-80., 94.), (-84., 96.), (-72., 94.)], y(-80., 94.));
            canoe(
                s,
                [166, 132, 92],
                Vec2::new(-52., 34.),
                0.3,
                y(-52., 34.),
                2,
            );
        }
        "reserve" => {
            cabin(s, [-84., 82., 7., 5.], y(-84., 82.));
            folk(s, &[(-80., 90.), (-77., 91.)], y(-80., 90.));
        }
        _ => {}
    }
}

/// The shore at Blagodatnoye, in the Sikhote-Alin: a tiger, on a beach, in the snow if there's any.
pub(super) fn shore(s: &mut Site) {
    let phase = s.phase.unwrap_or("counted");
    let half = [220., 200.];
    let sea = |p: Vec2| p.x - 44. - 13. * (0.026 * p.y).sin() - 4. * (0.09 * p.y).sin();
    let pool = |p: Vec2| ((p - Vec2::new(-26., 40.)) / Vec2::new(26., 50.)).length();
    let head = |p: Vec2| {
        let q = (p - Vec2::new(58., -92.)) / Vec2::new(46., 32.);
        1. - q.length() - 0.1 * (5. * q.y.atan2(q.x)).sin()
    };
    let high = |p: Vec2| {
        let land = 1.8 + 3. * ease(2., -9., sea(p)) + 44. * ease(-62., -170., sea(p));
        let lake = 2.2 * ease(1.12, 0.96, pool(p));
        (land - lake).max(
            1.8 + 27. * ease(0., 0.34, head(p))
                + 2. * wobble(p, 0.12, 0.1) * ease(0.1, 0.4, head(p)),
        )
    };
    ground(s, half, [140, 128], high, |p, _, steep| {
        if head(p) > 0.02 {
            let c = mix([112, 132, 72], [142, 122, 76], 0.5 + wobble(p, 0.1, 0.1));
            return mix(c, [142, 132, 122], 1.4 * steep - 0.5);
        }
        if sea(p) > 0. {
            return mix([112, 156, 166], [42, 86, 122], sea(p) / 70.);
        }
        if pool(p) < 1. {
            return [82, 122, 142];
        }
        if sea(p) > -15. {
            return [202, 188, 158];
        }
        mix(
            [156, 142, 82],
            [186, 122, 62],
            0.5 + 0.6 * wobble(p, 0.09, 0.07),
        )
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let wood = |p: Vec2| sea(p) < -22. && pool(p) > 1.2 && head(p) < -0.3;
    let top = Vec2::new(-146., -50.);
    conifer(s, [62, 96, 62], top, lo(top), 20.);
    firs(s, half, 260, 16., lo, |p| {
        wood(p) && wobble(p, 0.05, 0.06) > -0.2
    });
    for i in 0..s.steps(420, 310, 200) {
        let u = Vec2::new(2. * odd(i + 11) - 1., 2. * odd(i + 1311) - 1.);
        let p = u * Vec2::from(half);
        if u.length() < 0.82 && wood(p) {
            let c = [[216, 142, 56], [186, 82, 46], [206, 172, 72]][i % 3];
            tree(s, c, p, lo(p), 9. + 5. * odd(i + 3311));
        }
    }
    for i in 0..12 {
        // Seals, on a rock, all pretending to be the rock.
        let p = Vec2::new(66. + 5. * (i % 4) as f32, -44. + 6. * (i / 4) as f32);
        if i % 4 == 0 {
            s.boulder([122, 114, 108], p + Vec2::X * 6., lo(p) - 0.6, 6.);
        }
        if s.near() {
            let q = p + Vec2::new(-1., 1.);
            s.placed(q, 0.8 * i as f32, |s| {
                let y = 2.4 + if i % 4 == 1 { 2.6 } else { 0. };
                let c = [[172, 168, 160], [122, 118, 114]][i % 2];
                s.taper(c, [0., 0., 1.9, 0.7], y - 0.3, y + 0.5, [1.3, 0.4]);
                s.boulder(c, Vec2::new(0.9, 0.), y + 0.56, 0.3);
            });
        }
    }
    let y = |x: f32, z: f32| lo(Vec2::new(x, z));
    let p = Vec2::new(28., 18.);
    match phase {
        "catchers" => {
            tiger(s, p, 1.2, lo(p));
            for (i, (x, z)) in [(20., -8.), (24., -10.), (29., -9.), (33., -7.)]
                .into_iter()
                .enumerate()
            {
                let c = [[72, 62, 56], [186, 152, 112]][i % 2];
                beast(s, c, Vec2::new(x, z), 1.4, y(x, z), [0.8, 0.26, 0.3], 0.34);
            }
            folk(
                s,
                &[(20., -16.), (25., -18.), (30., -17.), (15., -18.)],
                y(24., -17.),
            );
        }
        "sables" => {
            cabin(s, [-4., -26., 7., 5.], y(-4., -26.));
            folk(s, &[(0., -18.)], y(0., -18.));
        }
        "counted" => {
            tiger(s, p, 1.2, lo(p));
            for (x, z) in [(24., 11.), (30., 9.), (26., 7.)] {
                let q = Vec2::new(x, z);
                beast(s, [222, 146, 72], q, 1.3, lo(q), [0.9, 0.34, 0.36], 0.26);
            }
            cabin(s, [-4., -26., 7., 5.], y(-4., -26.));
            // They're listening to her on a wireless. She's only over there.
            folk(s, &[(1., -19.), (4., -20.)], y(1., -19.));
            let q = Vec2::new(4., -19.);
            s.rod(SOOT, point(q, lo(q) + 1.2), point(q, lo(q) + 2.7), 0.04);
            for k in 0..3 {
                let h = lo(q) + 1.8 + 0.4 * k as f32;
                s.rod(
                    SOOT,
                    Vec3::new(q.x - 0.5, h, q.y),
                    Vec3::new(q.x + 0.5, h, q.y),
                    0.03,
                );
            }
        }
        _ => {
            tiger(s, p, 1.2, lo(p));
            tiger(s, Vec2::new(25., 24.), 1.4, y(25., 24.));
        }
    }
}

/// The Margerie glacier, at the top of Glacier Bay. It walks into the sea at two metres a day.
pub(super) fn glacier(s: &mut Site) {
    let phase = s.phase.unwrap_or("ship");
    let half = [330., 300.];
    let all = phase == "ice";
    let mid = |x: f32| 26. * (0.011 * x + 0.4).sin();
    // It comes down out of -x, and stops at the water. Unless it's 1750, when it doesn't.
    let front = |z: f32| -44. + 9. * (0.06 * z).sin() + 5. * (0.17 * z + 1.).sin();
    let on = |p: Vec2| all || p.x < front(p.y);
    let side = |p: Vec2| (p.y - mid(p.x)).abs() - 74. - 0.18 * p.x.max(0.);
    let rock = |p: Vec2| {
        let teeth = 1. + 0.24 * (0.036 * p.x + 0.8).sin() + 0.12 * (0.09 * p.x).sin();
        118. * teeth * ease(0., 128., side(p)) + 4. * wobble(p, 0.1, 0.09) * ease(0., 20., side(p))
    };
    let cracks = |p: Vec2| (0.42 * p.x + 2. * (0.05 * p.y).sin()).sin() * (0.36 * p.y).cos();
    let ice = |p: Vec2| {
        if all {
            74. + 5. * cracks(p)
        } else {
            34. + 26. * ease(-60., -260., p.x) + 5. * cracks(p)
        }
    };
    let high = |p: Vec2| {
        let bed = 1.8 + rock(p);
        if on(p) { bed.max(ice(p)) } else { bed }
    };
    ground(s, half, [192, 174], high, |p, y, steep| {
        if on(p) && ice(p) >= 1.8 + rock(p) {
            let stripe = (0.16 * (p.y - mid(p.x))).sin();
            if stripe > 0.96 && steep < 0.6 && !all {
                return [132, 128, 126];
            }
            return mix(
                [240, 246, 250],
                [112, 178, 222],
                0.7 * steep - 0.2 - 0.3 * cracks(p),
            );
        }
        if side(p) < 0. {
            return mix([132, 172, 172], [82, 132, 146], (p.x + 40.) / 160.);
        }
        let c = mix(
            [92, 112, 72],
            [122, 116, 110],
            (y - 10.) / 34. + 0.3 * steep,
        );
        mix(c, [240, 244, 248], (y - 66.) / 26.)
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    // Stones it's brought with it. It's going to put them down when it gets there, and nobody asked for them.
    for (i, (x, z)) in [(-160., 30.), (-90., -34.), (40., 24.), (170., -20.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        if on(p) {
            s.block(
                tone([126, 122, 120], i as i32 * 5 - 8),
                [x, z, 5., 3.6],
                lo(p) - 3.,
                lo(p) + 2.,
            );
        }
    }
    if all {
        return;
    }
    if s.near() {
        for i in 0..150 {
            // Spikes, at the front, all leaning out to have a look.
            let z = mid(-44.) - 70. + 140. * odd(i + 3);
            let p = Vec2::new(front(z) - 2. - 12. * odd(i + 203), z);
            let y = ice(p);
            let c = mix([236, 244, 250], [132, 190, 228], odd(i + 403));
            s.taper(
                c,
                [p.x, p.y, 4., 3.4],
                y - 8.,
                y + 3. + 4. * odd(i + 603),
                [1.4, 1.2],
            );
        }
    }
    // Bits that have come off, going out to sea to be water.
    for i in 0..s.steps(70, 46, 24) {
        let p = Vec2::new(
            -28. + 210. * odd(i + 13).powi(2),
            -60. + 120. * odd(i + 213),
        );
        if side(p) < -6. && !on(p) {
            let r = 1. + 2.6 * odd(i + 413).powi(3);
            s.boulder([226, 240, 248], p, lo(p) + 0.2, r);
        }
    }
    for i in 0..9 {
        let p = Vec2::new(8. + 14. * odd(i + 33), -30. + 7. * i as f32);
        if s.near() {
            s.boulder([232, 244, 250], p, lo(p) + 0.1, 1.5);
            s.taper(
                [112, 108, 106],
                [p.x, p.y, 0.5, 1.4],
                lo(p) + 1.2,
                lo(p) + 1.9,
                [0.3, 0.9],
            );
        }
    }
    let y = lo(Vec2::new(90., 0.));
    match phase {
        "steamer" => {
            s.placed(Vec2::new(66., 6.), 2.6, |s| {
                s.taper(SOOT, [0., 0., 25., 5.], y - 0.6, y + 2.4, [29., 6.4]);
                s.block(LIME, [-1., 0., 15., 4.8], y + 2.3, y + 5.);
                s.post(
                    [186, 72, 52],
                    Vec2::new(-2., 0.),
                    &[(0.8, y + 4.8), (0.8, y + 9.)],
                    9,
                );
                s.block(OAK, [9., 0., 0.3, 0.3], y + 2.2, y + 11.);
                folk(s, &[(8., 1.), (10., -1.), (11., 0.6)], y + 2.4);
            });
        }
        "ship" => {
            // Three thousand people have come to see it, and they've brought their beds.
            s.placed(Vec2::new(104., 10.), 1.9, |s| {
                s.taper(
                    [36, 52, 86],
                    [0., 0., 128., 17.],
                    y - 0.8,
                    y + 7.,
                    [142., 20.],
                );
                for i in 0..5 {
                    let k = i as f32;
                    let q = [-3. - 1.5 * k, 0., 116. - 7. * k, 18.6 - 0.4 * k];
                    let b = y + 7. + 3. * k;
                    s.block(WHITE, q, b, b + 2.9);
                    if s.near() {
                        for z in [-1., 1.] {
                            for j in 0..18 {
                                let x = q[0] - 0.45 * q[2] + 0.9 * q[2] * j as f32 / 17.;
                                pane(
                                    s,
                                    [62, 86, 112],
                                    Vec3::new(x, b + 0.9, z * (0.5 * q[3] + 0.04)),
                                    Vec2::new(0., z),
                                    [2.6, 1.3],
                                );
                            }
                        }
                    }
                }
                s.taper(
                    [186, 46, 52],
                    [-24., 0., 9., 6.],
                    y + 22.,
                    y + 29.,
                    [6., 4.],
                );
                let who: Vec<_> = (0..14)
                    .map(|i| (36. + 0.9 * i as f32, 6. - 0.8 * (i % 3) as f32))
                    .collect();
                folk(s, &who, y + 22.);
            });
        }
        "canoes" => {
            for (x, z) in [(56., -20.), (64., -8.), (72., 6.)] {
                canoe(s, [122, 66, 46], Vec2::new(x, z), 2.9, y, 4);
            }
        }
        _ => {}
    }
}
