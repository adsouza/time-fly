//! Tall things on short islands.
use super::*;

const REEF: Colour = [122, 178, 170];
const RUST: Colour = [152, 82, 58];

/// A low sandy island in the real sea, with a shelf of reef round it. `half` is how far the dry bit goes,
/// `shelf` how far the reef does.
fn cay(s: &mut Site, half: [f32; 2], shelf: f32, cells: [usize; 2], inside: Colour) {
    let far = [half[0] + shelf + 70., half[1] + shelf + 70.];
    isle(
        s,
        far,
        cells,
        move |p| cay_high(half, shelf, p),
        move |p, y, _| {
            if y < 0.3 {
                tone(REEF, (14. * (0.07 * p.x + (0.05 * p.y).sin()).sin()) as i32)
            } else if y < 1.75 {
                SAND
            } else {
                tone(inside, (8. * (0.12 * p.x + 0.1 * p.y).sin()) as i32)
            }
        },
    );
}

/// How far outside the dry bit `p` is, roughly in metres.
fn off(half: [f32; 2], p: Vec2) -> f32 {
    let a = p.to_angle();
    let k = 1. + 0.05 * (3. * a).sin() + 0.04 * (5. * a + 1.).sin();
    let r = (p / (k * Vec2::from(half))).length();
    (r - 1.) * half[0].min(half[1])
}

fn cay_high(half: [f32; 2], shelf: f32, p: Vec2) -> f32 {
    let d = off(half, p);
    if d < 0. {
        1.6 * ease(0., -10., d) + 0.5 * ease(-10., -26., d)
    } else {
        // It's half a metre deep for ages and then it's all of it deep.
        -0.6 * ease(0., 8., d) - 38. * ease(shelf, shelf + 40., d)
    }
}

/// The lamp part of a lighthouse, from `y` up: glass, a cap and a rail to hold.
fn lantern(s: &mut Site, y: f32, r: f32, cap: Colour) {
    s.post(LIME, Vec2::ZERO, &[(1.7 * r, y - 0.3), (1.7 * r, y)], 10);
    s.post(PANE, Vec2::ZERO, &[(r, y), (r, y + 1.9 * r)], 8);
    s.post(
        cap,
        Vec2::ZERO,
        &[
            (1.2 * r, y + 1.8 * r),
            (0.5 * r, y + 2.5 * r),
            (0., y + 3.1 * r),
        ],
        8,
    );
    if s.near() {
        for i in 0..10 {
            let a = Vec2::from_angle(TAU * i as f32 / 10.) * 1.6 * r;
            s.block(LIME, [a.x, a.y, 0.08, 0.08], y - 0.1, y + 0.9);
        }
    }
}

/// Low Isles, off Port Douglas.
pub(super) fn low_isles(s: &mut Site) {
    let phase = s.phase.unwrap_or("solar");
    let half = [106., 56.];
    cay(s, half, 60., [92, 76], [128, 146, 88]);
    let high = |p: Vec2| cay_high(half, 60., p);
    let clear = |p: Vec2| phase == "quiet" || p.length() > 14. && (p.y < 14. || p.x.abs() > 48.);
    for i in 0..s.steps(70, 48, 24) {
        let p = Vec2::new(-96. + 192. * odd(i + 2), -48. + 96. * odd(i + 102));
        if off(half, p) > -8. || !clear(p) {
            continue;
        }
        if i % 2 == 0 {
            palm(s, p, high(p) - 0.2, 9. + 5. * odd(i + 202));
        } else {
            tree(s, tone(LEAF, 10), p, high(p), 7. + 4. * odd(i + 302));
        }
    }
    for i in 0..26 {
        let p = Vec2::new(-90. + 180. * odd(i + 40), 62. + 12. * odd(i + 140));
        bird(s, FEATHER, p, TAU * odd(i + 240), -0.2, 0.8);
    }
    let g = 2.05;
    if phase != "quiet" {
        s.post(
            LIME,
            Vec2::ZERO,
            &[(3., g - 0.5), (3., g + 0.4), (2.6, g + 0.4)],
            12,
        );
        s.post(LIME, Vec2::ZERO, &[(2.6, g + 0.4), (1.7, g + 14.)], 12);
        lantern(s, g + 14.2, 1.3, [186, 60, 52]);
        for y in [5., 9.5] {
            pane(
                s,
                PANE,
                Vec3::new(0., g + y, 2.62 - 0.065 * y),
                Vec2::Y,
                [0.7, 1.1],
            );
        }
        for (i, x) in [-34., 28., 44.].into_iter().enumerate() {
            let legs = phase == "solar" && i > 0;
            let up = if legs { 2.2 } else { 0.4 };
            let roof = if legs { [186, 60, 52] } else { [172, 78, 64] };
            let z = 26. - 2. * i as f32;
            if legs {
                for q in [-4., 4.] {
                    s.block(LIME, [x + q, z, 0.5, 5.6], g - 0.4, g + up);
                }
            }
            cottage(s, [LIME, roof], [x, z, 11., 7.], g + up, 2.8);
        }
    }
    match phase {
        "camp" => {
            // They've come to count it.
            for i in 0..5 {
                let p = Vec2::new(-72. + 9. * i as f32, -8. + 3. * odd(i));
                s.ridged([206, 196, 160], [p.x, p.y, 5., 4.], high(p) - 0.3, 2.6);
            }
            cottage(
                s,
                [[172, 156, 128], [142, 146, 142]],
                [-62., 14., 16., 6.],
                g,
                2.8,
            );
            folk(s, &[(-60., 4.), (-57., 5.), (-40., 3.), (6., 10.)], g);
            // Up to the neck, with a bucket on.
            folk(s, &[(-30., 78.), (-26., 80.), (-18., 76.)], -0.9);
            s.block([186, 152, 92], [-18., 76., 0.6, 0.6], 0.4, 1.);
            launch(s, OAK, Vec2::new(-24., 86.), 0.4, 0., &[(0., 0.)]);
        }
        "solar" => {
            s.placed(Vec2::new(-76., -96.), 0.3, |s| {
                for z in [-3.6, 3.6] {
                    s.taper(LIME, [0., z, 17., 1.3], -0.8, 1.4, [20., 1.8]);
                }
                s.block(LIME, [-1., 0., 15., 9.], 1.3, 3.4);
                s.block(PANE, [-1., 0., 15.1, 9.1], 2.2, 2.9);
                s.block(LIME, [-1., 0., 0.3, 0.3], 3.4, 24.);
                folk(s, &[(8., 0.), (7., 2.)], 1.6);
            });
            folk(
                s,
                &[(-30., 78.), (-26., 80.), (-18., 76.), (-10., 80.)],
                -1.3,
            );
            for i in 0..5 {
                let x = -40. + 9. * i as f32;
                s.post(
                    [222, 86, 72],
                    Vec2::new(x, 50.),
                    &[(1.7, 3.6), (0., 4.3)],
                    7,
                );
                s.block(LIME, [x, 50., 0.1, 0.1], 0.6, 3.8);
            }
            s.placed(Vec2::new(8., -10.), 0., |s| {
                s.block([54, 68, 104], [0., 0., 4., 2.4], g + 0.6, g + 0.8);
            });
        }
        _ => {}
    }
}

/// Vlamingh Head, at the top of Ningaloo: a lighthouse on a hill, looking at whales. The sea's at `-z`.
pub(super) fn vlamingh(s: &mut Site) {
    let phase = s.phase.unwrap_or("still");
    let shore = |p: Vec2| p.y + 116. - 0.34 * p.x.abs() + 6. * (0.05 * p.x).sin();
    let high = |p: Vec2| {
        let hill = 40. * ease(96., 14., (p / Vec2::new(1.25, 0.9)).length());
        let gully = 3.4 * (0.09 * p.x).sin() * ease(4., 14., hill) * ease(39., 26., hill);
        2.4 * ease(0., 14., shore(p)) + (hill - gully.abs()) * ease(0., 30., shore(p))
    };
    ground(s, [210., 170.], [110, 90], high, |p, y, steep| {
        if y < 0.15 {
            if shore(p) < -34. {
                [62, 118, 142]
            } else {
                [112, 176, 172]
            }
        } else if shore(p) < 20. {
            SAND
        } else {
            let k = (10. * (0.06 * p.x + 0.05 * p.y).sin()) as i32;
            mix(tone([176, 138, 98], k), [166, 112, 82], 2.5 * steep - 1.2)
        }
    });
    for i in 0..s.steps(150, 90, 0) {
        let p = Vec2::new(-170. + 340. * odd(i + 5), -90. + 220. * odd(i + 205));
        if (p / Vec2::new(210., 170.)).length() < 0.8 && shore(p) > 26. && p.length() > 26. {
            s.boulder([142, 144, 92], p, high(p) + 0.8, 0.5 + 0.7 * odd(i + 405));
        }
    }
    let g = high(Vec2::ZERO) + LOW - 0.3;
    if phase != "quiet" {
        let wall = if phase == "dark" {
            [206, 196, 176]
        } else {
            LIME
        };
        s.block([176, 166, 148], [0., 0., 12., 12.], g - 2., g + 0.5);
        s.post(wall, Vec2::ZERO, &[(3., g + 0.4), (2.4, g + 9.6)], 12);
        lantern(s, g + 10., 1.6, LIME);
        pane(s, OAK, Vec3::new(0., g + 0.5, 3.), Vec2::Y, [1.2, 2.2]);
        for x in [-26., 28.] {
            let p = Vec2::new(x, 74.);
            cottage(
                s,
                [wall, [152, 156, 152]],
                [x, 74., 16., 10.],
                high(p) + LOW,
                3.4,
            );
        }
    }
    match phase {
        "radar" => {
            // It's for listening to aeroplanes before they've come.
            let p = Vec2::new(34., 6.);
            let y = high(p) + LOW;
            s.block([112, 122, 92], [p.x, p.y, 7., 6.], y - 7., y + 3.);
            for (x, z) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                s.beam(
                    SOOT,
                    Vec3::new(p.x + 2. * x, y + 2.8, p.y + 2. * z),
                    Vec3::new(p.x + 0.6 * x, y + 13., p.y + 0.6 * z),
                    0.12,
                );
            }
            for k in 0..4 {
                let y = y + 8.6 + 1.5 * k as f32;
                s.block(SOOT, [p.x, p.y - 1., 9., 0.14], y, y + 0.14);
            }
            for k in 0..7 {
                let x = p.x - 4.4 + 1.46 * k as f32;
                s.block(SOOT, [x, p.y - 1., 0.12, 0.12], y + 8.6, y + 13.2);
            }
            folk(
                s,
                &[(28., 12.), (26., 12.6)],
                high(Vec2::new(27., 12.)) + LOW,
            );
            for x in [60., 70., 80.] {
                let p = Vec2::new(x, 60.);
                s.ridged([128, 136, 104], [x, 60., 7., 6.], high(p) + LOW - 0.4, 3.);
            }
        }
        "still" | "light" => {
            // Turtles, going up the beach like somebody moving a wardrobe.
            for i in 0..9 {
                let x = -50. + 13. * i as f32;
                let z = 0.34 * x.abs() - 108. + 8. * odd(i + 1);
                s.placed(Vec2::new(x, z), PI / 2. + odd(i) - 0.5, |s| {
                    turtle(s, high(Vec2::new(x, z)) + LOW - 0.1);
                });
            }
            let y = high(Vec2::new(8., 9.)) + LOW;
            folk(s, &[(8., 9.), (9.4, 9.6), (-8., 9.)], y - 0.3);
        }
        _ => {}
    }
    // Somebody very big going past.
    s.taper(
        [72, 82, 96],
        [-30., -132., 11., 3.],
        0.2,
        LOW + 1.,
        [6., 0.9],
    );
    s.taper(
        [72, 82, 96],
        [-37., -132., 1., 4.6],
        LOW + 0.3,
        LOW + 0.9,
        [0.4, 3.6],
    );
}

/// A sea turtle, heading along `+x`.
fn turtle(s: &mut Site, y: f32) {
    if !s.near() {
        return;
    }
    s.taper([104, 112, 74], [0., 0., 1.1, 0.9], y, y + 0.42, [0.6, 0.4]);
    s.block([142, 142, 104], [0.7, 0., 0.32, 0.24], y + 0.1, y + 0.32);
    for z in [-0.6, 0.6] {
        s.block([124, 128, 92], [0.3, z, 0.3, 0.6], y, y + 0.12);
    }
}

/// Amédée: a lighthouse that stood in Paris first, to see if it could.
pub(super) fn amedee(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [92., 62.];
    cay(s, half, 60., [88, 78], [118, 142, 82]);
    let high = |p: Vec2| cay_high(half, 60., p);
    let clear = |p: Vec2| phase == "quiet" || p.length() > 13. && (p.x > 8. || p.y < -34.);
    for i in 0..s.steps(110, 74, 36) {
        let p = Vec2::new(-86. + 172. * odd(i + 2), -56. + 112. * odd(i + 102));
        if off(half, p) > -8. || !clear(p) {
            continue;
        }
        if i % 3 == 0 {
            palm(s, p, high(p) - 0.2, 8. + 5. * odd(i + 202));
        } else {
            tree(s, LEAF, p, high(p), 5. + 3. * odd(i + 302));
        }
    }
    let g = 2.05;
    // Striped sea snakes. They're terribly dangerous and they've never bitten anybody, they can't be bothered.
    for i in 0..5 {
        let p = Vec2::new(-50. + 24. * i as f32, 50. + 3. * odd(i));
        if s.full() && off(half, p) < -3. {
            for k in 0..6 {
                let c = if k % 2 == 0 { SOOT } else { [142, 172, 192] };
                let x = p.x + 0.24 * k as f32;
                s.block(
                    c,
                    [x, p.y + 0.1 * (k % 2) as f32, 0.24, 0.12],
                    g - 0.2,
                    g + 0.1,
                );
            }
        }
    }
    if phase != "quiet" {
        s.block([196, 188, 172], [0., 0., 15., 15.], g - 0.6, g + 1.);
        s.post(
            LIME,
            Vec2::ZERO,
            &[(5.6, g + 1.), (5.2, g + 5.6), (3.6, g + 6.)],
            12,
        );
        // Sixteen ribs, and it's all iron. It came in boxes with numbers on.
        s.post(
            LIME,
            Vec2::ZERO,
            &[
                (3.6, g + 6.),
                (2.9, g + 20.),
                (2.3, g + 36.),
                (2., g + 48.),
                (3., g + 49.6),
                (3., g + 50.),
            ],
            16,
        );
        lantern(s, g + 50.2, 1.6, LIME);
        for (i, y) in [10., 19., 28., 37., 45.].into_iter().enumerate() {
            let r = 3.5 - 0.034 * y;
            for (a, v) in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X]
                .into_iter()
                .enumerate()
            {
                if (a + i) % 2 == 0 {
                    pane(s, PANE, point(r * v, g + y), v, [0.7, 1.3]);
                }
            }
        }
        pane(s, OAK, Vec3::new(0., g + 1., 5.5), Vec2::Y, [1.4, 2.6]);
        for (x, z) in [(-26., 20.), (-26., -14.)] {
            cottage(s, [LIME, [176, 86, 68]], [x, z, 13., 7.], g, 3.);
        }
    }
    if phase == "now" {
        s.block([172, 148, 112], [-92., -44., 40., 2.6], 0.9, 1.2);
        for i in 0..6 {
            s.block(OAK, [-110. + 7. * i as f32, -44., 0.3, 2.8], -3., 1.7);
        }
        s.placed(Vec2::new(-116., -52.), 0.1, |s| {
            s.taper(LIME, [0., 0., 24., 5.], -0.8, 2., [28., 7.]);
            s.block(LIME, [-2., 0., 17., 5.6], 1.9, 4.6);
            s.block([62, 132, 162], [-2., 0., 17.1, 5.7], 2.8, 3.7);
        });
        for i in 0..8 {
            let x = -60. + 8. * i as f32;
            let c = [[222, 86, 72], [236, 196, 82]][i % 2];
            s.post(c, Vec2::new(x, 46.), &[(1.7, g + 2.2), (0., g + 2.9)], 7);
            s.block(LIME, [x, 46., 0.1, 0.1], g - 0.4, g + 2.4);
        }
        folk(
            s,
            &[
                (-40., 40.),
                (-36., 41.),
                (-20., 38.),
                (-60., -40.),
                (4., 9.),
            ],
            g,
        );
    } else if phase == "light" {
        folk(s, &[(-14., 6.), (-24., -8.)], g);
        launch(s, OAK, Vec2::new(-92., -40.), 0.6, 0., &[(0., 0.)]);
    }
}

/// Sanganeb, a ring of coral in the Red Sea with one address on it.
pub(super) fn sanganeb(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    // The reef's a long wall that comes up to just under the water, and the tower's on the end of it.
    let high = |p: Vec2| {
        let d = (p.x - 14. * (0.02 * p.y).sin()).abs() - 46.;
        let ends = p.y.abs() - 190.;
        -0.7 - 38. * ease(0., 34., d.max(ends))
    };
    isle(s, [130., 270.], [52, 108], high, |p, _, _| {
        let k = (0.09 * p.x).sin() + (0.07 * p.y + 0.04 * p.x).cos();
        tone([112, 168, 158], (14. * k) as i32)
    });
    for i in 0..s.steps(120, 60, 0) {
        let p = Vec2::new(-40. + 80. * odd(i + 3), -170. + 340. * odd(i + 303));
        let c = [
            [206, 122, 132],
            [226, 176, 92],
            [132, 112, 172],
            [152, 176, 112],
        ][i % 4];
        s.boulder(c, p, -0.8, 0.6 + 0.8 * odd(i + 603));
    }
    if phase != "quiet" {
        // Two jetties, so there's always one the wind isn't at.
        for (z, long) in [(-76., 140.), (72., 132.)] {
            s.block([176, 166, 148], [0., z, 3., long], 1.4, 1.8);
            for i in 0..12 {
                let q = z - 0.5 * long + long * (i as f32 + 0.5) / 12.;
                for x in [-1.2, 1.2] {
                    s.block([152, 142, 128], [x, q, 0.4, 0.4], -1.6, 1.5);
                }
            }
        }
        s.block([196, 186, 166], [0., 0., 28., 22.], -1.6, 2.4);
        cottage(
            s,
            [[226, 216, 192], [186, 176, 152]],
            [-7., -7., 11., 6.],
            2.4,
            3.,
        );
    }
    match phase {
        "iron" => {
            let c = [172, 78, 62];
            let at = |i: usize, t: f32| {
                let a = Vec2::from_angle(TAU * (i as f32 + 0.5) / 4.) * (6. - 4.4 * t);
                Vec3::new(a.x, 2.4 + 46. * t, a.y)
            };
            s.post(LIME, Vec2::ZERO, &[(0.9, 2.4), (0.9, 48.)], 8);
            for i in 0..4 {
                s.beam(c, at(i, 0.), at(i, 1.), 0.24);
                for k in 0..7 {
                    let [a, b] = [k as f32 / 7., (k + 1) as f32 / 7.];
                    s.rod(c, at(i, a), at(i + 1, b), 0.1);
                    s.rod(c, at(i + 1, a), at(i, b), 0.1);
                    s.rod(c, at(i, b), at(i + 1, b), 0.12);
                }
            }
            lantern(s, 48.6, 1.6, LIME);
            folk(s, &[(5., 6.), (0., -40.)], 2.4);
        }
        "tower" | "park" => {
            s.post(
                [226, 222, 210],
                Vec2::ZERO,
                &[
                    (5., 2.4),
                    (3.4, 16.),
                    (2.7, 32.),
                    (2.3, 47.),
                    (3.4, 48.2),
                    (3.4, 48.6),
                ],
                16,
            );
            lantern(s, 48.8, 1.6, [226, 222, 210]);
            for i in 0..6 {
                let y = 8. + 6.4 * i as f32;
                let v = if i % 2 == 0 { Vec2::Y } else { Vec2::X };
                pane(s, PANE, point((4.5 - 0.055 * y) * v, y), v, [0.7, 1.2]);
            }
            folk(s, &[(6., 7.), (8., 7.4), (1., 60.)], 2.4);
            if phase == "park" {
                dive_boat(s, Vec2::new(76., 60.), 1.5, 0.);
                launch(
                    s,
                    SOOT,
                    Vec2::new(8., 140.),
                    1.2,
                    0.,
                    &[(-1., 0.), (1., 0.)],
                );
            }
        }
        _ => {}
    }
}

/// The rangers' house at Tubbataha: about ten people, a sandbank, and nothing else at all.
pub(super) fn tubbataha(s: &mut Site) {
    let phase = s.phase.unwrap_or("station");
    let half = [48., 24.];
    cay(s, half, 150., [100, 88], SAND);
    let n = match phase {
        "quiet" => 240,
        _ => 170,
    };
    for i in 0..s.steps(n, n / 3, 0) {
        let a = Vec2::from_angle(TAU * odd(i + 4)) * odd(i + 504).sqrt();
        let p = a * Vec2::new(46., 22.);
        let c = [SOOT, FEATHER, [112, 92, 78]][i % 3];
        bird(s, c, p, TAU * odd(i + 804), cay_high(half, 150., p), 0.8);
    }
    for i in 0..18 {
        let at = Vec3::new(
            -60. + 120. * odd(i),
            9. + 16. * odd(i + 20),
            -40. + 80. * odd(i + 40),
        );
        glider(
            s,
            if i % 2 == 0 { SOOT } else { FEATHER },
            at,
            TAU * odd(i + 60),
            1.4,
        );
    }
    // The highest one's a frigatebird. It's waiting for somebody else to catch something.
    for z in [-1.1, 1.1] {
        s.rod(SOOT, Vec3::new(6., 28., 0.), Vec3::new(5.6, 28.3, z), 0.08);
    }
    match phase {
        "tent" => {
            s.ridged([142, 152, 122], [6., 0., 7., 5.], 1.7, 3.);
            s.block(OAK, [14., 2., 0.2, 0.2], 1.8, 8.);
            s.block([62, 92, 162], [15.4, 2., 2.6, 0.08], 6.6, 7.8);
            folk(s, &[(11., 3.), (12., 1.)], 2.05);
            launch(s, LIME, Vec2::new(10., 34.), 0.2, 0., &[]);
        }
        "station" => {
            let p = Vec2::new(-84., 30.);
            s.placed(p, 0.2, |s| {
                for (x, z) in [
                    (-7., -5.),
                    (0., -5.),
                    (7., -5.),
                    (-7., 5.),
                    (0., 5.),
                    (7., 5.),
                ] {
                    s.post(
                        [206, 200, 186],
                        Vec2::new(x, z),
                        &[(0.6, -2.), (0.6, 3.4)],
                        8,
                    );
                }
                s.block([206, 200, 186], [0., 0., 19., 14.], 3.2, 3.7);
                s.block(LIME, [0., 0., 13., 9.], 3.7, 6.9);
                s.block([72, 122, 162], [0., 0., 16., 12.], 6.9, 7.3);
                s.block([54, 68, 104], [-3., 0., 7., 4.], 7.5, 7.7);
                for i in 0..4 {
                    for z in [-4.5, 4.5] {
                        let x = -4.6 + 3.1 * i as f32;
                        pane(
                            s,
                            PANE,
                            Vec3::new(x, 4.6, z),
                            z.signum() * Vec2::Y,
                            [1.5, 1.2],
                        );
                    }
                }
                s.beam(OAK, Vec3::new(11., -0.6, 6.), Vec3::new(9., 3.4, 6.), 0.3);
                s.block(SOOT, [6., -3., 0.2, 0.2], 7.3, 14.);
                folk(s, &[(8.4, 0.), (8., 3.), (-8., 5.)], 3.7);
            });
            launch(s, LIME, p + Vec2::new(14., 18.), 0.3, 0., &[(0., 0.)]);
            launch(s, [226, 122, 62], p + Vec2::new(-4., 20.), 0.2, 0., &[]);
            // Somebody's washing. There's nobody to mind.
            for i in 0..5 {
                let c = [LIME, [196, 72, 62], [72, 112, 152]][i % 3];
                s.block(c, [-20. + 1.4 * i as f32, 4., 0.9, 0.06], 3., 3.9);
            }
            for x in [-21., -13.] {
                s.block(OAK, [x, 4., 0.14, 0.14], 1.8, 4.);
            }
            s.block(RUST, [30., -4., 5., 2.2], 1.8, 2.6);
        }
        _ => {}
    }
}
