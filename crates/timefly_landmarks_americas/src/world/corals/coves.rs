//! Islands people have been put on, or gone to on purpose with a spade.
use super::*;
use crate::world::falls::Fall;

const SEA: Colour = [92, 142, 152];

/// Wafer Bay on Cocos Island, where it rains every day and there's treasure, if you ask anybody but the
/// island. The bay's at `-z`.
pub(super) fn wafer(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let shore = |p: Vec2| p.y + 34. - 0.0022 * p.x * p.x + 5. * (0.05 * p.x).sin();
    let creek = |p: Vec2| (p.x - 24. - 12. * (0.04 * p.y).sin()).abs();
    let hill = |p: Vec2| {
        let side = ease(84., 122., p.x.abs());
        let back = ease(58., 100., p.y);
        88. * side.max(back) * ease(-14., 30., shore(p) + 0.3 * p.x.abs() - 16.)
    };
    let high = |p: Vec2| {
        let flat = 1.5 * ease(0., 12., shore(p)) * ease(3., 7., creek(p));
        flat + hill(p) * ease(4., 34., creek(p))
    };
    ground(s, [190., 150.], [120, 94], high, |p, y, steep| {
        if y < 0.2 {
            if shore(p) < 2. { SEA } else { [112, 142, 132] }
        } else if y < 1.45 {
            [206, 192, 158]
        } else if steep > 1.2 {
            [112, 98, 86]
        } else if y < 2. {
            tone([112, 142, 78], (9. * (0.08 * p.x).sin()) as i32)
        } else {
            [78, 98, 58]
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    wood(s, [180., 140.], 420, lo, |p| {
        let off = (p / Vec2::new(190., 150.)).length() < 0.8;
        off && shore(p) > 8. && creek(p) > 7. && (high(p) > 5. || phase == "quiet")
    });
    for i in 0..s.steps(20, 14, 8) {
        let x = -70. + 140. * i as f32 / 20.;
        let p = Vec2::new(x, -18. + 0.0022 * x * x + 3. * odd(i));
        if creek(p) > 8. {
            palm(s, p, lo(p), 9. + 5. * odd(i + 30));
        }
    }
    // Two hundred waterfalls. These are the ones that wanted to be looked at.
    for (x, z, out) in [
        (-114., 18., Vec2::X),
        (114., 34., Vec2::NEG_X),
        (-20., 92., Vec2::NEG_Y),
    ] {
        let p = Vec2::new(x, z);
        let y = high(p) + 0.8;
        s.waterfall(Fall {
            lip: Vec3::new(p.x, y, p.y),
            out,
            wide: 6.,
            drop: y - 3.,
            throw: 28.,
        });
    }
    let g = 1.5 + LOW - 0.1;
    match phase {
        "digging" => {
            cottage(s, [[206, 188, 158], THATCH], [-24., 10., 12., 7.], g, 2.8);
            hut(s, [-44., 14., 6., 4.6], g, 2.2);
            for i in 0..28 {
                let p = Vec2::new(-52. + 5. * (i % 7) as f32, 26. + 4. * (i / 7) as f32);
                s.boulder([122, 152, 72], p, lo(p) + 0.4, 0.8);
            }
            // He's sure it's this one. He's been sure for nineteen years.
            for (i, (x, z)) in [(2., 14.), (-6., 24.), (44., 12.), (52., 26.), (4., 34.)]
                .into_iter()
                .enumerate()
            {
                s.block(SOOT, [x, z, 2.6, 2.2], g - 0.4, g + 0.06);
                s.boulder([142, 112, 84], Vec2::new(x + 3., z), g + 0.3, 1.5);
                if i == 0 {
                    folk(s, &[(x - 2.2, z)], g);
                }
            }
            folk(s, &[(-22., 17.)], g);
        }
        "empty" => {
            s.broken([172, 158, 134], [-24., 10., 12., 7.], g - 0.4, 1.6);
            for i in 0..10 {
                let p = Vec2::new(-46. + 9. * i as f32, 14. + 14. * odd(i));
                if creek(p) > 6. {
                    tree(s, LEAF, p, lo(p), 7. + 3. * odd(i + 7));
                }
            }
        }
        "park" => {
            for (x, z, l) in [(-30., 8., 14.), (-50., 16., 10.), (46., 14., 11.)] {
                cottage(s, [[226, 218, 196], [92, 132, 104]], [x, z, l, 7.], g, 2.9);
            }
            // A bridge made out of fishing nets that weren't supposed to be there.
            let [a, b] = [Vec3::new(8., g + 1.8, -2.), Vec3::new(38., g + 1.8, 4.)];
            for i in 0..12 {
                let [t, u] = [i as f32 / 12., (i + 1) as f32 / 12.];
                let sag = |t: f32| a.lerp(b, t) - 4.8 * t * (1. - t) * Vec3::Y;
                s.beam([122, 146, 152], sag(t), sag(u), 0.4);
                for z in [-0.9, 0.9] {
                    let up = Vec3::new(0., 1.2, z);
                    s.rod([72, 132, 146], sag(t) + up, sag(u) + up, 0.07);
                    s.rod([72, 132, 146], sag(t), sag(t) + up, 0.04);
                }
            }
            for x in [8., 38.] {
                let z = if x < 20. { -2. } else { 4. };
                for q in [-1.1, 1.1] {
                    s.block(OAK, [x, z + q, 0.34, 0.34], g - 0.4, g + 3.4);
                }
            }
            launch(
                s,
                [226, 142, 62],
                Vec2::new(-6., -52.),
                1.4,
                LOW,
                &[(0., 0.)],
            );
            folk(s, &[(-20., 14.), (-18., 15.), (-4., -14.)], g);
        }
        _ => {}
    }
    for i in 0..10 {
        let at = Vec3::new(
            -60. + 120. * odd(i + 2),
            40. + 20. * odd(i + 12),
            -30. + 80. * odd(i + 22),
        );
        glider(s, FEATHER, at, TAU * odd(i + 32), 0.9);
    }
}

/// A macaw, which is on fire, and isn't bothered.
fn macaw(s: &mut Site, at: Vec3, turn: f32) {
    if !s.near() {
        return;
    }
    glider(s, [206, 52, 46], at, turn, 1.3);
    s.placed(Vec2::new(at.x, at.z), turn, |s| {
        let y = at.y;
        s.rod(
            [206, 52, 46],
            Vec3::new(-0.2, y, 0.),
            Vec3::new(-1., y - 0.1, 0.),
            0.05,
        );
        for z in [-0.5, 0.5] {
            s.rod(
                [62, 104, 186],
                Vec3::new(-0.04, y + 0.06, 0.6 * z),
                Vec3::new(-0.12, y + 0.12, 1.3 * z),
                0.07,
            );
        }
    });
}

/// The main camp on Coiba. The sea's at `+z`, and it has the same job as the wall.
pub(super) fn coiba(s: &mut Site) {
    let phase = s.phase.unwrap_or("empty");
    let shore = |p: Vec2| 58. - p.y + 7. * (0.026 * p.x).sin();
    let high = |p: Vec2| 1.4 * ease(0., 12., shore(p)) + 15. * ease(96., 150., shore(p));
    let camp = phase != "quiet";
    ground(s, [180., 134.], [90, 68], high, |p, y, _| {
        if y < 0.12 {
            SEA
        } else if y < 1.2 {
            SAND
        } else if phase == "prison" && (p.y + 6.).abs() < 30. && p.x.abs() < 76. {
            [176, 146, 108]
        } else if camp && y < 2. {
            tone([128, 148, 84], (9. * (0.07 * p.x).sin()) as i32)
        } else {
            FLOOR
        }
    });
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let clear = |p: Vec2| camp && p.x.abs() < 86. && p.y > -44.;
    wood(s, [170., 124.], 260, lo, |p| {
        (p / Vec2::new(180., 134.)).length() < 0.8 && shore(p) > 14. && !clear(p)
    });
    for i in 0..s.steps(18, 12, 6) {
        let x = -110. + 220. * i as f32 / 18.;
        let p = Vec2::new(x, 40. + 6. * odd(i));
        palm(s, p, lo(p), 9. + 5. * odd(i + 20));
    }
    for i in 0..5 {
        let at = Vec3::new(
            -40. + 16. * i as f32,
            20. + 3. * odd(i),
            6. - 9. * odd(i + 9),
        );
        macaw(s, at, 0.4 + 0.3 * odd(i + 5));
    }
    let g = 1.4 + LOW - 0.1;
    // There's a crocodile, and it hasn't escaped, it's always been here.
    s.taper(
        [92, 98, 74],
        [70., 52., 3.4, 0.8],
        g - 1.,
        g - 0.1,
        [2.6, 0.4],
    );
    match phase {
        "prison" => {
            for x in [-44., 0., 44.] {
                block(s, Vec2::new(x, -20.), g);
            }
            cottage(
                s,
                [[226, 206, 152], [152, 92, 72]],
                [-52., 18., 16., 9.],
                g,
                3.2,
            );
            s.block([226, 218, 202], [40., 16., 10., 8.], g - 0.4, g + 5.);
            s.ridged([152, 92, 72], [40., 16., 11., 9.], g + 5., 3.);
            s.block(LIME, [40., 20.2, 0.3, 0.3], g + 5., g + 9.6);
            s.block(LIME, [40., 20.2, 1.6, 0.3], g + 8.4, g + 8.7);
            jetty(s, 48.);
            for i in 0..10 {
                let p = Vec2::new(-22. + 4. * i as f32, 2. + 2. * odd(i));
                folk(s, &[(p.x, p.y)], g);
            }
            canoe(s, OAK, Vec2::new(-8., 82.), 0.3, &[]);
        }
        "empty" => {
            for (i, x) in [-44., 0., 44.].into_iter().enumerate() {
                s.broken([172, 170, 152], [x, -20., 34., 12.], g - 0.4, 3.2);
                for k in 0..5 {
                    let p = Vec2::new(x - 14. + 7. * k as f32, -20. + 6. * odd(k + 9 * i) - 3.);
                    tree(s, LEAF, p, g, 6. + 4. * odd(k + 5 * i + 3));
                }
            }
            s.broken([206, 192, 158], [-52., 18., 16., 9.], g - 0.4, 2.4);
            s.block([188, 180, 164], [40., 16., 10., 8.], g - 0.4, g + 5.);
            jetty(s, 20.);
            launch(
                s,
                LIME,
                Vec2::new(-14., 78.),
                0.3,
                LOW,
                &[(-1., 0.), (1., 0.)],
            );
            folk(s, &[(6., 20.), (8., 21.), (10., 19.6)], g);
        }
        _ => {}
    }
}

/// A long shed with small windows, high up.
fn block(s: &mut Site, p: Vec2, g: f32) {
    let wall = [206, 200, 176];
    s.block(wall, [p.x, p.y, 34., 12.], g - 0.4, g + 4.2);
    s.ridged([142, 92, 76], [p.x, p.y, 35.6, 14.], g + 4.2, 2.8);
    for side in [-1., 1.] {
        for i in 0..8 {
            pane(
                s,
                PANE,
                Vec3::new(p.x - 14. + 4. * i as f32, g + 2.7, p.y + 6. * side),
                side * Vec2::Y,
                [1.2, 0.8],
            );
        }
    }
    pane(s, OAK, Vec3::new(p.x, g, p.y + 6.05), Vec2::Y, [1.4, 2.2]);
}

fn jetty(s: &mut Site, long: f32) {
    s.block(
        [172, 166, 152],
        [0., 52. + 0.5 * long, 3.2, long],
        0.2,
        LOW + 1.2,
    );
}

/// The Morro do Pico: the inside of a volcano that's lost its outside. The beach is at `-z`.
pub(super) fn pico(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let shore = |p: Vec2| p.y + 182. - 14. * (0.02 * p.x).sin();
    let high = |p: Vec2| {
        let r = (p / Vec2::new(1.2, 1.)).length();
        (3. + 74. * ease(170., 40., r)) * ease(0., 30., shore(p))
    };
    ground(s, [260., 250.], [104, 100], high, |p, y, steep| {
        if y < 0.1 {
            [82, 162, 172]
        } else if shore(p) < 26. {
            SAND
        } else if steep > 0.72 {
            [122, 108, 94]
        } else if phase == "bare" {
            [166, 156, 98]
        } else {
            tone(
                [112, 136, 72],
                (9. * (0.04 * p.x + 0.05 * p.y).sin()) as i32,
            )
        }
    });
    let ring = |half: [f32; 2], at: [f32; 2], seed: usize| -> Vec<Vec2> {
        super::super::spray::shore(half, seed)
            .into_iter()
            .map(|p| p + Vec2::from(at))
            .collect()
    };
    // It leans. It's been leaning since before anybody could tell it about it.
    s.crag(
        &[
            [118, 118, 98],
            [128, 120, 110],
            [122, 113, 104],
            [131, 123, 113],
            [125, 117, 108],
            [132, 125, 114],
        ],
        &[
            (ring([72., 60.], [0., 0.], 3), 40.),
            (ring([56., 48.], [0., 0.], 4), 96.),
            (ring([49., 41.], [3., 0.], 5), 150.),
            (ring([40., 35.], [6., 0.], 6), 196.),
            (ring([29., 25.], [10., 0.], 7), 226.),
            (ring([13., 11.], [10., 0.], 8), 246.),
        ],
        14.,
        0.1,
    );
    s.crag(
        &[
            [120, 118, 100],
            [126, 118, 108],
            [130, 122, 112],
            [128, 121, 111],
        ],
        &[
            (ring([40., 34.], [-44., 20.], 13), 40.),
            (ring([31., 27.], [-42., 20.], 14), 104.),
            (ring([20., 17.], [-38., 18.], 15), 142.),
            (ring([7., 6.], [-34., 17.], 16), 162.),
        ],
        12.,
        0.1,
    );
    let lo = |p: Vec2| high(p) + LOW - 0.4;
    let n = if phase == "bare" { 22 } else { 420 };
    wood(s, [250., 240.], n, lo, |p| {
        (p / Vec2::new(260., 250.)).length() < 0.78
            && p.length() > 78.
            && shore(p) > 40.
            && !(phase == "fort" && p.distance(FORT) < 34.)
    });
    // Tropicbirds, and they've brought their own string.
    for i in 0..16 {
        let a = Vec2::from_angle(TAU * i as f32 / 16.) * (60. + 40. * odd(i + 3));
        let at = Vec3::new(a.x, 120. + 90. * odd(i + 23), a.y);
        glider(s, FEATHER, at, TAU * odd(i + 43), 1.4);
    }
    for i in 0..7 {
        let p = Vec2::new(-60. + 18. * i as f32, -206. + 7. * odd(i + 4));
        s.placed(p, 0.2 * odd(i), |s| {
            s.taper(
                [92, 102, 112],
                [0., 0., 1.5, 0.4],
                LOW - 0.2,
                LOW + 0.36,
                [0.9, 0.14],
            );
            s.taper(
                [82, 92, 102],
                [-0.1, 0., 0.4, 0.1],
                LOW + 0.3,
                LOW + 0.74,
                [0.1, 0.06],
            );
        });
    }
    match phase {
        "fort" => battery(s, high(FORT) + LOW - 0.2),
        "bare" => {
            for i in 0..12 {
                let p = Vec2::new(-116. + 15. * (i % 6) as f32, 122. + 14. * (i / 6) as f32);
                hut(s, [p.x, p.y, 6., 4.4], lo(p), 2.2);
            }
            for i in 0..9 {
                let p = Vec2::new(-104. + 9. * i as f32, 106. + 5. * odd(i));
                folk(s, &[(p.x, p.y)], lo(p));
            }
            // What's left of the wood. If you've got a tree you can make a raft.
            for i in 0..40 {
                let p = Vec2::new(-150. + 300. * odd(i + 7), 90. + 90. * odd(i + 77));
                s.block(
                    [142, 118, 92],
                    [p.x, p.y, 0.7, 0.7],
                    lo(p) - 0.4,
                    lo(p) + 0.5,
                );
            }
        }
        "park" => {
            for i in 0..8 {
                let p = Vec2::new(-120. + 26. * i as f32, 132. + 12. * odd(i));
                cottage(s, [LIME, [186, 112, 82]], [p.x, p.y, 10., 7.], lo(p), 2.8);
            }
            for i in 0..6 {
                let p = Vec2::new(-50. + 16. * i as f32, -164. + 4. * odd(i));
                folk(s, &[(p.x, p.y)], lo(p));
            }
            s.block([188, 60, 52], [10., 0., 1.4, 1.4], 245., 248.6);
        }
        _ => {}
    }
}

const FORT: Vec2 = Vec2::new(128., -96.);

/// A small fort with a big opinion about the French.
fn battery(s: &mut Site, g: f32) {
    let wall = [186, 172, 146];
    s.placed(FORT, 0.1, |s| {
        s.taper(wall, [0., 0., 44., 34.], g - 9., g + 2.4, [41., 31.]);
        for (x, z, l, w) in [
            (0., -14.6, 41., 1.8),
            (0., 14.6, 41., 1.8),
            (-19.6, 0., 1.8, 27.4),
            (19.6, 0., 1.8, 27.4),
        ] {
            s.block(tone(wall, 8), [x, z, l, w], g + 2.3, g + 3.5);
        }
        for i in 0..4 {
            let p = Vec2::new(-12. + 8. * i as f32, -11.4);
            super::super::antillas::gun(s, p, g + 2.4, Vec2::NEG_Y);
        }
        s.block(LIME, [0., 7., 16., 7.], g + 2.2, g + 5.4);
        s.ridged([176, 98, 72], [0., 7., 17., 8.4], g + 5.4, 2.4);
        s.block(OAK, [15., 10., 0.3, 0.3], g + 2.3, g + 13.);
        s.block(LIME, [17., 10., 4., 0.1], g + 10.4, g + 12.8);
        folk(s, &[(-8., -6.), (0., -7.), (6., -5.)], g + 2.4);
    });
}
