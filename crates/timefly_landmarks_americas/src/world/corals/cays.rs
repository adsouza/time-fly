//! Low islands: more birds than island.
use super::*;

/// Half Moon Caye, from the woody end to the sandy end. The light's at the origin.
const CAYE: [(f32, f32, f32); 9] = [
    (-640., -165., 40.),
    (-500., -110., 100.),
    (-300., -10., 108.),
    (-130., 40., 88.),
    (-20., 10., 58.),
    (90., -40., 34.),
    (230., -80., 26.),
    (380., -50., 20.),
    (455., 20., 14.),
];

/// Half Moon Caye, which has a lighthouse at one end and four thousand boobies at the other.
pub(super) fn half_moon(s: &mut Site) {
    let phase = s.phase.unwrap_or("fallen");
    let high = |p: Vec2| {
        let d = along(p, &CAYE);
        if d < 0. {
            1.7 * ease(2., -14., d) + 0.5 * ease(-14., -50., d)
        } else {
            -34. * ease(1., 64., d)
        }
    };
    isle(s, [780., 330.], [196, 84], high, |p, y, _| {
        if y < 0.1 {
            [122, 182, 174]
        } else if y < 1.75 || p.x > 110. {
            SAND
        } else if p.x < -70. {
            FLOOR
        } else {
            tone([178, 180, 122], (10. * (0.1 * p.x).sin()) as i32)
        }
    });
    // The orange ones are ziricotes. Every one of them's got somebody sitting in it.
    for i in 0..s.steps(520, 330, 150) {
        let p = Vec2::new(-680. + 610. * odd(i + 5), -210. + 340. * odd(i + 505));
        if along(p, &CAYE) > -14. {
            continue;
        }
        let h = 6. + 4. * odd(i + 1005);
        let c = if i % 4 == 0 {
            [214, 122, 62]
        } else {
            tone(LEAF, (24. * odd(i + 1505)) as i32 - 12)
        };
        tree(s, c, p, high(p), h);
        if p.x < -320. {
            bird(s, FEATHER, p, TAU * odd(i + 77), high(p) + 1.02 * h, 1.);
        }
    }
    for i in 0..s.steps(30, 22, 12) {
        let p = Vec2::new(-90. + 330. * odd(i + 40), -110. + 130. * odd(i + 140));
        if along(p, &CAYE) < -9. && p.length() > 24. {
            palm(s, p, high(p) - 0.2, 8. + 4. * odd(i + 240));
        }
    }
    // Frigate birds. They don't get wet, they get other people's lunch.
    for i in 0..12 {
        let at = Vec3::new(
            -560. + 40. * i as f32,
            26. + 16. * odd(i + 3),
            -120. + 130. * odd(i + 63),
        );
        glider(s, SOOT, at, TAU * odd(i + 9), 2.4);
    }
    let g = 2.1;
    let roof = [164, 74, 62];
    match phase {
        "tower" => {
            tower(s, 15.);
            cottage(s, [LIME, roof], [-26., 6., 12., 7.], g, 3.);
            folk(s, &[(-12., 9.), (-26., 14.)], g);
        }
        "steel" => {
            tower(s, 15.);
            frame(s, 15., 24., LIME);
            cottage(s, [LIME, roof], [-26., 6., 12., 7.], g, 3.);
            folk(s, &[(-12., 9.)], g);
        }
        "fallen" => {
            // It had a lie down.
            s.taper(LIME, [0., 0., 6.4, 6.4], g - 0.4, g + 1.6, [5.8, 5.8]);
            for k in 0..5 {
                s.placed(
                    Vec2::new(6. + 4.4 * k as f32, 5. + 1.8 * k as f32),
                    0.4,
                    |s| {
                        s.taper(
                            tone(LIME, -8 * (k % 2)),
                            [0., 0., 4., 4.6 - 0.4 * k as f32],
                            g - 0.5,
                            g + 2.3 - 0.2 * k as f32,
                            [3.6, 2.2],
                        );
                    },
                );
            }
            s.placed(Vec2::new(-14., -14.), 0., |s| {
                frame(s, g - 0.2, 24., [206, 208, 206]);
                s.block([54, 68, 104], [0., 1.6, 2., 0.2], 21., 23.);
            });
            deck(s, Vec2::new(-346., 6.), high);
            for i in 0..5 {
                let p = Vec2::new(-46. - 9. * i as f32, 58. + 2. * odd(i));
                s.ridged([222, 178, 82], [p.x, p.y, 3.4, 3.], g - 0.4, 2.);
            }
            launch(
                s,
                LIME,
                Vec2::new(-60., -112.),
                0.2,
                0.,
                &[(-1., 0.), (1., 0.)],
            );
            folk(s, &[(-20., 18.), (-52., 48.), (-60., 46.)], g);
        }
        _ => {}
    }
}

/// The lighthouse, up to `top`.
fn tower(s: &mut Site, top: f32) {
    s.post(
        LIME,
        Vec2::ZERO,
        &[(3.2, 1.6), (2.2, top - 0.6), (2.9, top - 0.3), (2.9, top)],
        12,
    );
    s.post(PANE, Vec2::ZERO, &[(1.4, top), (1.4, top + 2.2)], 8);
    s.post(
        [164, 74, 62],
        Vec2::ZERO,
        &[(1.8, top + 2.1), (0., top + 3.6)],
        8,
    );
    for y in [4., 9.] {
        pane(
            s,
            PANE,
            Vec3::new(0., y, 2.9 - 0.06 * y),
            Vec2::Y,
            [0.8, 1.4],
        );
    }
}

/// A lamp on a thing made of sticks, from `lo` to `top`.
fn frame(s: &mut Site, lo: f32, top: f32, c: Colour) {
    let at = |i: usize, t: f32| {
        let a = Vec2::from_angle(TAU * (i as f32 + 0.5) / 4.) * (2.3 - 1.3 * t);
        Vec3::new(a.x, lo + t * (top - lo), a.y)
    };
    let n = 4;
    for i in 0..4 {
        s.beam(c, at(i, 0.), at(i, 1.), 0.12);
        for k in 0..n {
            let [a, b] = [k as f32 / n as f32, (k + 1) as f32 / n as f32];
            s.rod(c, at(i, a), at(i + 1, b), 0.06);
            s.rod(c, at(i, b), at(i + 1, b), 0.06);
        }
    }
    s.block(c, [0., 0., 2.8, 2.8], top - 0.1, top + 0.1);
    s.post(
        [232, 206, 122],
        Vec2::ZERO,
        &[(0.5, top), (0.4, top + 1.3)],
        6,
    );
}

/// A floor in the tree-tops, for being looked at by boobies.
fn deck(s: &mut Site, p: Vec2, high: impl Fn(Vec2) -> f32) {
    let g = high(p);
    for (x, z) in [(-2.4, -2.4), (2.4, -2.4), (2.4, 2.4), (-2.4, 2.4)] {
        s.block(OAK, [p.x + x, p.y + z, 0.3, 0.3], g - 0.4, g + 9.4);
    }
    s.block([172, 142, 104], [p.x, p.y, 5.6, 5.6], g + 8., g + 8.3);
    for z in [-2.7, 2.7] {
        s.block(OAK, [p.x, p.y + z, 5.6, 0.12], g + 9.2, g + 9.4);
    }
    s.beam(
        OAK,
        Vec3::new(p.x + 6.4, g, p.y),
        Vec3::new(p.x + 2.8, g + 8.1, p.y),
        0.3,
    );
    folk(
        s,
        &[(p.x - 1., p.y), (p.x + 1., p.y - 1.), (p.x, p.y + 1.4)],
        g + 8.3,
    );
}

const LAYSAN: Colour = [244, 242, 236];

/// The middle of Sand Island, where everybody's an albatross. `+x` is east.
pub(super) fn midway(s: &mut Site) {
    let phase = s.phase.unwrap_or("birds");
    let paved = matches!(phase, "base" | "birds");
    let high = |p: Vec2| 0.9 * (0.5 + 0.5 * (0.05 * p.x).sin() * (0.06 * p.y).cos());
    let flat = |p: Vec2| (p.y - 62.).abs() < 24. || (p.y - 8.).abs() < 26. && p.x > 14.;
    let lie = move |p: Vec2| {
        if phase == "quiet" || !flat(p) {
            high(p)
        } else {
            0.1
        }
    };
    ground(s, [190., 134.], [96, 68], lie, |p, _, _| {
        if paved && (p.y - 62.).abs() < 18. {
            [142, 142, 138]
        } else if paved && (p.y - 8.).abs() < 20. && p.x > 20. {
            [164, 162, 154]
        } else if phase == "quiet" || (0.31 * p.x).sin() * (0.27 * p.y + 0.6).cos() > 0.5 {
            tone([176, 178, 122], if phase == "quiet" { 40 } else { 0 })
        } else {
            tone([142, 162, 98], (8. * (0.07 * p.x).cos()) as i32)
        }
    });
    let g = LOW + 0.05;
    if phase != "quiet" {
        cable_houses(s, phase, high);
        // Ironwoods. Somebody thought it was a bit bare.
        for i in 0..s.steps(46, 32, 18) {
            let p = Vec2::new(-150. + 300. * odd(i + 21), -106. + 30. * odd(i + 121));
            if (p / Vec2::new(190., 134.)).length() < 0.8 && p.y < -76. {
                tree(s, [98, 122, 92], p, high(p) + g, 11. + 6. * odd(i + 221));
            }
        }
    }
    if paved {
        hangar(s, Vec2::new(66., 4.), phase == "base", g);
    }
    if phase == "base" {
        flying_boat(s, Vec2::new(4., 14.), 0.5, g);
        s.block([206, 206, 198], [118., 4., 9., 9.], 0., 13.);
        s.block([176, 62, 54], [118., 4., 9.2, 9.2], 10.6, 12.);
        folk(s, &[(14., 24.), (17., 23.), (40., 30.)], g);
    }
    albatrosses(s, phase, lie, g);
}

/// Everybody.
fn albatrosses(s: &mut Site, phase: &str, lie: impl Fn(Vec2) -> f32, g: f32) {
    let paved = matches!(phase, "base" | "birds");
    let n = match phase {
        "quiet" => 330,
        "cable" => 220,
        "base" => 150,
        _ => 380,
    };
    for i in 0..s.steps(n, n / 3, 0) {
        let p = Vec2::new(-150. + 300. * odd(i + 31), -74. + 172. * odd(i + 1031));
        let busy = phase == "base" && (p.y - 62.).abs() < 19.;
        let indoors = phase != "quiet" && p.y < -34. && p.y > -70.
            || paved
                && (p - Vec2::new(66., 4.))
                    .abs()
                    .cmplt(Vec2::new(26., 22.))
                    .all();
        if (p / Vec2::new(190., 134.)).length() < 0.8 && !busy && !indoors {
            bird(s, LAYSAN, p, TAU * odd(i + 2031), lie(p) + g, 1.1);
        }
    }
    // They dance. It's a lot of nodding, and then they both look up.
    for i in 0..6 {
        let p = Vec2::new(-70. + 17. * i as f32, 30. + 3. * odd(i));
        for (k, t) in [(-0.8, 0.), (0.8, PI)] {
            bird(s, LAYSAN, p + Vec2::new(k, 0.), t, lie(p) + g, 1.3);
        }
    }
    if phase == "birds" {
        // Wisdom, and this year's.
        bird(
            s,
            LAYSAN,
            Vec2::new(-30., 20.),
            0.3,
            lie(Vec2::new(-30., 20.)) + g,
            1.5,
        );
        s.block([206, 52, 46], [-30., 20.4, 0.3, 0.16], g + 0.2, g + 0.8);
        s.boulder([132, 118, 104], Vec2::new(-29., 20.8), g + 0.7, 0.42);
        folk(
            s,
            &[(-20., 27.), (-18.6, 27.4)],
            lie(Vec2::new(-20., 27.)) + g,
        );
    }
}

/// Four houses for people who send telegrams, all in a row, with a balcony each.
fn cable_houses(s: &mut Site, phase: &str, high: impl Fn(Vec2) -> f32) {
    let old = phase == "birds";
    for i in 0..4 {
        let p = Vec2::new(-108. + 40. * i as f32, -52.);
        let g = LOW + high(p) - 0.2;
        if old && i % 2 == 1 {
            s.broken([178, 170, 158], [p.x, p.y, 20., 13.], g - 0.4, 1.6);
            continue;
        }
        let wall = if old { [206, 200, 186] } else { LIME };
        s.block(wall, [p.x, p.y, 20., 13.], g - 0.6, g + 8.);
        s.block([112, 116, 116], [p.x, p.y, 21., 19.4], g + 8., g + 8.4);
        s.block([176, 170, 158], [p.x, p.y, 21., 19.4], g + 3.8, g + 4.1);
        for z in [-9.4, 9.4] {
            for k in 0..6 {
                let x = p.x - 10. + 4. * k as f32;
                s.block(LIME, [x, p.y + z, 0.4, 0.4], g - 0.6, g + 8.);
            }
        }
        for (side, k) in [(1., 0), (-1., 0), (1., 1), (-1., 1)] {
            for j in 0..4 {
                pane(
                    s,
                    PANE,
                    Vec3::new(
                        p.x - 7.2 + 4.8 * j as f32,
                        g + 0.9 + 4.1 * k as f32,
                        p.y + 6.5 * side,
                    ),
                    side * Vec2::Y,
                    [1.3, 1.9],
                );
            }
        }
    }
}

/// A shed for flying boats, with the wind coming through it once they've gone.
fn hangar(s: &mut Site, p: Vec2, busy: bool, g: f32) {
    let c: Colour = if busy {
        [146, 152, 142]
    } else {
        [158, 132, 112]
    };
    s.block(c, [p.x, p.y - 17., 44., 2.], g - 0.6, g + 11.);
    for x in [-21., 21.] {
        s.block(c, [p.x + x, p.y, 2., 34.], g - 0.6, g + 11.);
    }
    let n = 8;
    for i in 0..n {
        let on = |k: usize| {
            let a = PI * k as f32 / n as f32;
            Vec2::new(p.x - 22.6 * a.cos(), g + 11. + 6. * a.sin())
        };
        if !busy && i % 3 == 1 {
            continue;
        }
        let [a, b] = [on(i), on(i + 1)];
        for (y, up) in [(0., Vec3::Y), (-0.4, Vec3::NEG_Y)] {
            let q = [
                Vec3::new(a.x, a.y + y, p.y - 18.),
                Vec3::new(b.x, b.y + y, p.y - 18.),
                Vec3::new(b.x, b.y + y, p.y + 17.),
                Vec3::new(a.x, a.y + y, p.y + 17.),
            ];
            face(s.m.part(tone(c, -14)), &q, up);
        }
    }
}

/// A grey boat with a wing on a stalk.
fn flying_boat(s: &mut Site, p: Vec2, turn: f32, g: f32) {
    let c = [112, 132, 152];
    s.placed(p, turn, |s| {
        s.taper(c, [1., 0., 12., 1.6], g + 0.7, g + 3.2, [15., 2.8]);
        s.taper(c, [-9., 0., 6., 1.2], g + 2., g + 3.6, [8., 0.8]);
        s.block(c, [1.4, 0., 2., 0.8], g + 3.2, g + 5.);
        s.block(tone(c, 10), [1.4, 0., 4.4, 31.], g + 4.9, g + 5.4);
        s.block(c, [-12., 0., 2.6, 0.3], g + 3.4, g + 7.2);
        s.block(c, [-12., 0., 2., 9.], g + 4.8, g + 5.1);
        for z in [-3.4, 3.4] {
            s.rod(
                SOOT,
                Vec3::new(3., g + 5., z),
                Vec3::new(4.8, g + 5., z),
                0.6,
            );
        }
        for z in [-1.8, 1.8] {
            s.block(SOOT, [2., z, 1.2, 0.4], g - 0.1, g + 1.1);
        }
        s.block(PANE, [6.2, 0., 1.6, 1.5], g + 3.1, g + 3.9);
    });
}

const RASA: [(f32, f32, f32); 6] = [
    (-400., 40., 60.),
    (-260., -30., 170.),
    (-40., -10., 210.),
    (170., 40., 180.),
    (330., -40., 110.),
    (420., -120., 50.),
];

/// Isla Rasa: nearly all the elegant terns there are, on one small flat island, shouting.
pub(super) fn rasa(s: &mut Site) {
    let phase = s.phase.unwrap_or("back");
    let hills = [
        (-230., -60., 27.),
        (60., 90., 33.),
        (270., -60., 24.),
        (-30., -130., 20.),
    ];
    let high = |p: Vec2| {
        let d = along(p, &RASA);
        if d > 0. {
            return -34. * ease(1., 60., d);
        }
        let hill = hills
            .iter()
            .map(|&(x, z, h)| h * ease(100., 14., p.distance(Vec2::new(x, z))))
            .fold(0., f32::max);
        4. * ease(1., -30., d) + hill
    };
    isle(s, [540., 330.], [136, 84], high, |p, y, steep| {
        if y < 0.4 {
            [112, 142, 138]
        } else if steep > 0.3 || y > 12. {
            tone([128, 104, 88], (10. * (0.07 * p.x).sin()) as i32)
        } else if y < 2. {
            [112, 98, 86]
        } else {
            // It's what you think it is.
            [212, 204, 186]
        }
    });
    let n = match phase {
        "quiet" => 800,
        "eggs" => 170,
        "house" => 36,
        _ => 880,
    };
    for i in 0..s.steps(n, n / 3, 0) {
        // In a crowd, each one as far from the next as it can peck.
        let mid = [(-90., 30.), (170., 10.), (-140., 90.)][i % 3];
        let r = 46. * odd(i + 13).sqrt();
        let p = Vec2::from(mid) + Vec2::from_angle(TAU * odd(i + 1013)) * r;
        if high(p) > 3.6 && high(p) < 9. {
            let c = if i % 5 == 0 { [142, 142, 146] } else { FEATHER };
            bird(s, c, p, TAU * odd(i + 2013), high(p) - 0.1, 0.9);
        }
    }
    for i in 0..n / 12 {
        let at = Vec3::new(
            -240. + 480. * odd(i + 3),
            20. + 26. * odd(i + 103),
            -120. + 240. * odd(i + 203),
        );
        glider(s, FEATHER, at, TAU * odd(i + 303), 1.6);
    }
    for i in 0..s.steps(24, 16, 0) {
        let p = Vec2::new(-280. + 600. * odd(i + 60), -110. + 230. * odd(i + 160));
        if high(p) > 10. {
            s.post(
                [98, 124, 82],
                p,
                &[(0.34, high(p) - 0.6), (0.3, high(p) + 4.)],
                6,
            );
        }
    }
    let bay = Vec2::new(-40., 236.);
    match phase {
        "eggs" => {
            for k in 0..2 {
                launch(
                    s,
                    [142, 112, 82],
                    bay + Vec2::new(12. * k as f32, 3.),
                    1.4,
                    0.,
                    &[(0., 0.)],
                );
            }
            for i in 0..7 {
                let p = Vec2::new(-100. + 16. * i as f32, 60. + 6. * odd(i));
                folk(s, &[(p.x, p.y)], high(p) - 0.1);
                s.block(
                    OAK,
                    [p.x + 1.2, p.y, 0.8, 0.8],
                    high(p) - 0.2,
                    high(p) + 0.5,
                );
            }
        }
        "house" | "back" => {
            let p = Vec2::new(-30., 150.);
            let g = high(p);
            s.block([152, 132, 114], [p.x, p.y, 7., 4.6], g - 1., g + 2.6);
            s.block([122, 106, 92], [p.x, p.y, 7.6, 5.2], g + 2.6, g + 2.9);
            pane(s, OAK, Vec3::new(p.x, g, p.y + 2.3), Vec2::Y, [1., 2.]);
            folk(s, &[(p.x + 5., p.y + 2.), (p.x + 6., p.y + 3.)], g - 0.1);
            if phase == "back" {
                for x in [-14., -20.] {
                    s.ridged([96, 132, 168], [p.x + x, p.y, 3.4, 2.8], g - 0.3, 1.9);
                }
                launch(s, LIME, bay, 1.4, 0., &[]);
            }
        }
        _ => {}
    }
}
