//! Four houses for gods. One of them's got two gods in, and they've each got their own front door.
use super::*;

/// The two big towers at the front, leaning in a bit. The door's between them, and it looks along `+z`.
fn pylon(s: &mut Site, c: Colour, [z, l, t]: [f32; 3], lo: f32, h: f32, worn: f32) {
    let door = 0.12 * l;
    let half = 0.5 * (l - door);
    for (i, d) in [-1., 1.].into_iter().enumerate() {
        let x = d * 0.5 * (door + half);
        let h = h - worn * (1 + 2 * i) as f32;
        s.taper(c, [x, z, half, t], lo - 0.5, lo + h, [0.9 * half, 0.66 * t]);
        if worn < 0.1 {
            let top = [x, z, 0.94 * half, 0.78 * t];
            s.taper(tone(c, 10), top, lo + h, lo + h + 0.04 * h, [half, 0.9 * t]);
        }
    }
    s.block(c, [0., z, door + 1.2, 0.5 * t], lo + 0.46 * h, lo + 0.6 * h);
    s.block(
        [206, 142, 82],
        [0., z + 0.26 * t, 0.7 * door, 0.2],
        lo + 0.52 * h,
        lo + 0.56 * h,
    );
}

/// The front of the dark bit: a row of columns with low walls between, so that you can nearly see in.
fn hall(s: &mut Site, c: Colour, [z, l, deep]: [f32; 3], lo: f32, h: f32, n: usize) {
    let step = 0.8 * l / (n - 1) as f32;
    for i in 0..n {
        let x = -0.4 * l + step * i as f32;
        for k in 0..3 {
            let at = Vec2::new(x, z - 1.6 - 0.3 * deep * k as f32);
            lotus(s, c, at, lo, [0.1 * h, 0.84 * h]);
        }
        if i + 1 < n && (2 * i + 2) != n {
            s.block(
                tone(c, -6),
                [x + 0.5 * step, z - 1.4, step - 0.2 * h, 0.7],
                lo,
                lo + 0.4 * h,
            );
        }
    }
    for d in [-1., 1.] {
        s.block(
            c,
            [0.47 * l * d, z - 0.5 * deep, 0.06 * l, deep],
            lo - 0.4,
            lo + h,
        );
    }
    s.block(c, [0., z - deep, l, 1.2], lo - 0.4, lo + h);
    s.block(
        tone(c, 6),
        [0., z - 0.5 * deep, l, deep + 0.6],
        lo + 0.84 * h,
        lo + h,
    );
}

/// Edfu, which took a hundred and eighty years and is for a falcon.
pub(super) fn edfu(s: &mut Site) {
    let phase = s.phase.unwrap_or("clean");
    let deep = if phase == "sand" { 12. } else { 0. };
    let hole = |p: Vec2| ((p - Vec2::new(0., 20.)) / Vec2::new(34., 46.)).length();
    let high = |p: Vec2| {
        LOW + 0.2
            + deep * ease(2.1, 1.2, hole(p)) * (0.9 + 0.1 * slow(p, 0.1))
            + 0.3 * slow(p, 0.06)
    };
    ground(s, [104., 132.], [70, 88], high, |p, _, _| sandy(p));
    let y = LOW + 0.3;
    let new = phase == "new";
    let c: Colour = if new { [232, 212, 172] } else { STONE };
    pylon(s, c, [54., 76., 11.], y, 35., 0.);
    for d in [-1., 1.] {
        for u in [0.24, 0.38] {
            // Flagpoles go in those slots. They had flags you could see from the river.
            let x = d * u * 76.;
            s.block(DARK, [x, 58.6, 1.3, 1.6], y, y + 17.);
            if new {
                s.rod(
                    OAK,
                    Vec3::new(x, y, 60.4),
                    Vec3::new(x, y + 42., 58.6),
                    0.35,
                );
                s.block([196, 62, 54], [x + 1.6, 58.6, 3., 0.12], y + 39., y + 41.5);
            }
        }
        s.block(c, [23. * d, 3., 1.8, 92.], y - 0.5, y + 10.);
        for i in 0..9 {
            lotus(
                s,
                tone(c, 4),
                Vec2::new(17.6 * d, 46. - 5. * i as f32),
                y,
                [0.85, 8.4],
            );
        }
        s.block(c, [19.8 * d, 26., 6., 46.], y + 8.4, y + 9.4);
        falcon(s, Vec2::new(5.6 * d, 62.), y);
    }
    hall(s, c, [2., 40., 18.], y, 15.6, 6);
    s.block(c, [0., -38., 33., 46.], y - 0.4, y + 10.6);
    s.block(tone(c, -8), [0., -38., 12., 30.], y + 10.6, y + 11.6);
    s.block(c, [0., -64., 47.8, 1.8], y - 0.5, y + 10.);
    match phase {
        "new" => {
            // He's off to see his wife. She lives a hundred and seventy kilometres down the river.
            s.block([206, 156, 72], [0., 76., 1.4, 5.], y + 1.2, y + 1.7);
            s.block([206, 156, 72], [0., 76., 1.2, 1.8], y + 1.7, y + 3.3);
            folk(
                s,
                &[
                    (-1.2, 73.),
                    (1.2, 73.),
                    (-1.2, 79.),
                    (1.2, 79.),
                    (-6., 82.),
                    (-7., 79.),
                    (6., 83.),
                    (7.4, 80.),
                ],
                y,
            );
        }
        "sand" => {
            for i in 0..s.steps(30, 22, 12) {
                let p = Vec2::new(-28. + 56. * odd(i), -60. + 62. * odd(i + 60));
                let y = y + if p.x.abs() < 16. { 11.2 } else { 12.2 };
                let at = [p.x, p.y, 5. + 2. * odd(i + 9), 5.];
                s.block(
                    tone(MUD, (26. * odd(i + 3)) as i32 - 10),
                    at,
                    y - 2.2,
                    y + 2.6 + odd(i + 33),
                );
            }
            folk(
                s,
                &[(4., 30.), (6., 31.), (-4., 24.)],
                high(Vec2::new(4., 30.)),
            );
        }
        _ => folk(
            s,
            &[(2., 70.), (3.4, 71.), (-5., 74.), (0., 20.), (9., 66.)],
            y,
        ),
    }
}

/// A granite falcon, three metres high, in a tall hat. He's not looking at anybody in particular.
fn falcon(s: &mut Site, p: Vec2, y: f32) {
    let c: Colour = [92, 90, 96];
    s.block(c, [p.x, p.y, 1.7, 2.4], y - 0.2, y + 0.5);
    s.taper(c, [p.x, p.y, 1.3, 1.7], y + 0.5, y + 2.4, [0.9, 0.9]);
    s.block(c, [p.x, p.y + 0.1, 0.8, 0.9], y + 2.4, y + 3.1);
    s.taper(
        tone(c, 22),
        [p.x, p.y + 0.1, 0.9, 0.9],
        y + 3.1,
        y + 4.,
        [0.4, 0.4],
    );
    s.block(
        [206, 162, 82],
        [p.x, p.y + 0.62, 0.2, 0.3],
        y + 2.5,
        y + 2.75,
    );
}

/// Abydos: Seti's temple, with seven doors at the back for seven gods, and a wet place behind.
pub(super) fn abydos(s: &mut Site) {
    let new = s.phase == Some("new");
    let high = |p: Vec2| {
        LOW + 0.2 + 3.6 * ease(44., 18., p.y) + 3. * ease(-40., -84., p.y) + 0.3 * slow(p, 0.07)
    };
    ground(s, [104., 124.], [74, 88], high, |p, _, _| sandy(p));
    let y = LOW + 3.9;
    let c: Colour = if new {
        [240, 232, 210]
    } else {
        [216, 198, 162]
    };
    if new {
        pylon(s, c, [82., 62., 8.], LOW + 0.3, 20., 0.);
    }
    for d in [-1., 1.] {
        for (z, n) in [(60., 36.), (26., 26.)] {
            let base = high(Vec2::new(0., z + 12.)) - 2.;
            let at = [30. * d, z, 1.8, n];
            if new {
                s.block(c, at, base, base + 8.);
            } else {
                s.broken(tone(c, -12), at, base + 1.6, 1.8);
            }
        }
    }
    // Two slopes and some steps, for feeling important on.
    for (z, h) in [(40., 0.), (36., 1.2), (32., 2.4)] {
        s.block(tone(c, -8), [0., z, 11., 4.], LOW - 0.2, LOW + 0.9 + h);
    }
    for i in 0..12 {
        let x = -24.75 + 4.5 * i as f32;
        s.block(c, [x, 12., 1.9, 1.9], y - 0.4, y + 6.4);
        if new {
            s.block([92, 142, 152], [x, 13., 1.1, 0.16], y + 1.4, y + 5.6);
        }
    }
    s.block(c, [0., 10.4, 53., 6.4], y + 6.4, y + 8.);
    s.block(c, [0., 7., 53., 1.4], y - 0.4, y + 6.4);
    for i in 0..3 {
        s.patch(
            DARK,
            Vec3::new(-15. + 15. * i as f32, y, 7.72),
            Vec2::Y,
            [-1.1, 1.1],
            [0., 4.4],
        );
    }
    s.block(c, [0., -13., 53., 39.], y - 0.4, y + 7.4);
    // Seven long rooms, one each. It's so that there aren't any arguments.
    for i in 0..7 {
        s.block(
            tone(c, 10),
            [-21. + 7. * i as f32, -24., 5.4, 15.],
            y + 7.4,
            y + 8.5,
        );
    }
    s.block(c, [39., -20., 26., 24.], y - 0.6, y + 6.2);
    osireion(s, new, high(Vec2::new(0., -56.)));
    if new {
        folk(
            s,
            &[(0., 48.), (2., 50.), (-2., 51.), (0., 20.), (4., 19.)],
            high(Vec2::new(0., 48.)),
        );
    } else {
        for (x, z) in [(-40., 74.), (-46., 66.), (48., 78.), (44., 86.)] {
            let p = Vec2::new(x, z);
            palm(s, p, high(p), 9.);
        }
        // She's brought a cat, and a flask, and some flowers for somebody.
        folk(s, &[(12., 17.)], y);
        folk(s, &[(0., 50.), (1.8, 51.)], high(Vec2::new(0., 50.)));
        s.post(
            [216, 142, 72],
            Vec2::new(12.8, 17.4),
            &[(0.16, y), (0.1, y + 0.36), (0., y + 0.42)],
            6,
        );
    }
}

/// Great plain lumps of granite, round a floor with water on it.
fn osireion(s: &mut Site, new: bool, y: f32) {
    let c: Colour = [172, 126, 112];
    let at = [0., -58., 38., 26.];
    yard(s, [206, 186, 152], at, 2.4, 0., [y - 1.5, y + 3.]);
    s.block(
        if new { [92, 142, 132] } else { [92, 122, 82] },
        [0., -58., 33.2, 21.2],
        y - 1.,
        y + 0.7,
    );
    s.block(c, [0., -58., 24., 12.], y - 1., y + 1.3);
    for i in 0..5 {
        for d in [-1., 1.] {
            s.block(
                c,
                [-9.6 + 4.8 * i as f32, -58. + 4.2 * d, 2.1, 2.1],
                y + 1.2,
                y + 5.4,
            );
        }
    }
    for d in [-1., 1.] {
        let l = if new || d > 0. { 21.6 } else { 12. };
        s.block(
            tone(c, 8),
            [0.5 * (l - 21.6), -58. + 4.2 * d, l, 2.3],
            y + 5.4,
            y + 7.,
        );
    }
}

/// Kom Ombo: everything's in twos. The river's along `+z`.
pub(super) fn ombo(s: &mut Site) {
    let phase = s.phase.unwrap_or("mended");
    let high =
        |p: Vec2| LOW + 0.1 + 7. * ease(58., 42., p.y) + 0.25 * slow(p, 0.08) * ease(50., 40., p.y);
    ground(s, [96., 104.], [70, 76], high, |p, _, steep| {
        if p.y > 58. {
            mix(WATER, [92, 142, 142], 0.5 + 0.5 * slow(p, 0.12))
        } else {
            mix(sandy(p), [142, 122, 86], 1.6 * steep)
        }
    });
    let y = LOW + 7.2;
    let new = phase == "two";
    let c: Colour = if new {
        [230, 206, 164]
    } else {
        [206, 172, 126]
    };
    if new {
        for x in [-15., 15.] {
            s.taper(c, [x * 1.5, 34., 16., 6.], y - 2., y + 15., [14.4, 4.]);
        }
        s.taper(c, [0., 34., 17., 6.], y - 2., y + 15., [15., 4.]);
        for x in [-11., 11.] {
            s.block(c, [x, 34., 5.6, 3.], y + 7.6, y + 10.);
        }
    } else {
        s.taper(c, [26., 34., 9., 6.], y - 2., y + 7., [7.6, 4.4]);
        for x in [0., -20.] {
            s.broken(c, [x, 34., 12., 5.], y - 0.4, 1.8);
        }
    }
    for i in 0..8 {
        for d in [-1., 1.] {
            let p = Vec2::new(21. * d, 29. - 3.6 * i as f32);
            if new {
                lotus(s, c, p, y, [0.9, 8.]);
            } else {
                s.post(c, p, &[(1., y - 0.3), (0.9, y + 1.2 + 1.6 * odd(i))], 12);
            }
        }
    }
    let h = 12.4;
    if phase == "river" {
        // The river had the front, and some people had the back, for a sugar factory.
        for i in 0..7 {
            let x = -18. + 6. * i as f32;
            let tall = [11., 11., 5., 11., 11., 7., 3.][i];
            s.post(
                c,
                Vec2::new(x, -4.),
                &[(1.3, y - 2.), (1.2, y + tall - 1.), (1.7, y + tall)],
                12,
            );
        }
        s.block(c, [-15., -4., 9., 2.6], y + 11., y + 12.6);
        s.block(c, [3., -4., 8., 2.6], y + 11., y + 12.6);
        s.rooms_left(c, [0., -30., 44., 40.], [2, 3], 1.6, [y - 0.1, 3.4]);
    } else {
        hall(s, c, [-2., 48., 14.], y, h, 7);
        for d in [-1., 1.] {
            s.block(
                tone(c, -12),
                [7.6 * d, -1.5, 3.2, 1.],
                y + 0.72 * h,
                y + 0.84 * h,
            );
            s.block(
                [206, 142, 82],
                [7.6 * d, -1.3, 2.6, 0.9],
                y + 0.86 * h,
                y + 0.94 * h,
            );
        }
        if new {
            s.block(c, [0., -32., 44., 32.], y - 0.4, y + 8.6);
        } else {
            s.rooms_left(c, [0., -32., 44., 32.], [2, 3], 1.6, [y - 0.1, 3.6]);
        }
    }
    let low = LOW + 0.4;
    for (x, z, t) in [(-34., 62., 0.3), (-22., 66., 2.), (30., 63., 1.)] {
        if phase != "mended" {
            croc(s, Vec2::new(x, z), t, low - 0.2);
        }
    }
    if phase == "mended" {
        folk(
            s,
            &[
                (7.6, 6.),
                (-7.6, 6.),
                (-6., 7.),
                (0., 20.),
                (9., 7.),
                (24., 40.),
            ],
            y,
        );
    } else {
        dhow(s, Vec2::new(8., 68.), 0.2, low - 0.2);
        folk(s, &[(7.6, 6.), (-7.6, 6.), (-3., 24.)], y);
    }
}

/// Petosiris was somebody's accountant, and he's got a tomb like a temple. It looks along `+z`.
pub(super) fn petosiris(s: &mut Site) {
    let new = s.phase == Some("new");
    let high = |p: Vec2| {
        let bank = if new { 0. } else { 3.4 };
        LOW + 0.2
            + bank * ease(19., 30., p.length())
            + 0.5 * slow(p, 0.08) * ease(16., 30., p.length())
    };
    ground(s, [84., 84.], [64, 64], high, |p, _, _| sandy(p));
    let y = LOW + 0.3;
    let c: Colour = if new {
        [238, 224, 192]
    } else {
        [220, 198, 156]
    };
    for d in [-1., 1.] {
        s.taper(c, [5.1 * d, 0., 1.9, 7.], y - 0.3, y + 6., [1.5, 6.6]);
    }
    for (i, x) in [-3., -1.2, 1.2, 3.].into_iter().enumerate() {
        lotus(s, tone(c, 6), Vec2::new(x, 2.9), y, [0.42, 5.]);
        if i != 1 {
            let u = [-3.9, 0., 2.1, 3.9][i];
            s.block(tone(c, -6), [u, 2.8, 1., 0.5], y, y + 2.4);
        }
    }
    s.block(c, [0., 0., 11.4, 7.], y + 5., y + 6.);
    s.taper(tone(c, 6), [0., 0., 11.4, 7.], y + 6., y + 6.7, [12.2, 7.8]);
    s.block(c, [0., -3., 11., 0.8], y - 0.3, y + 5.);
    s.block(c, [0., -6.6, 7.4, 7.], y - 0.3, y + 4.8);
    if new {
        for (x, u) in [(-1.2, 0), (1.2, 1)] {
            s.block(
                [[186, 92, 66], [82, 132, 142]][u],
                [x, -2.5, 1.4, 0.2],
                y + 2.,
                y + 4.,
            );
        }
    }
    // An altar with four horns on, like a table upside down.
    let p = Vec2::new(5., 11.);
    s.block(c, [p.x, p.y, 1.2, 1.2], y - 0.2, y + 1.7);
    s.block(c, [p.x, p.y, 1.6, 1.6], y + 1.7, y + 2.);
    for (a, b) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        s.taper(
            c,
            [p.x + 0.6 * a, p.y + 0.6 * b, 0.4, 0.4],
            y + 2.,
            y + 2.6,
            [0.08, 0.08],
        );
    }
    for i in 0..6 {
        s.block(
            tone(c, -10),
            [0., 8. + 2.6 * i as f32, 3., 2.3],
            y - 0.2,
            y + 0.24,
        );
    }
    let rest = [
        (-22., -4.),
        (-24., 12.),
        (22., -10.),
        (25., 6.),
        (-14., -22.),
        (12., -24.),
    ];
    for (i, (x, z)) in rest.into_iter().enumerate() {
        if new {
            continue;
        }
        let v = high(Vec2::new(x, z));
        let at = [x, z, 7., 6.];
        s.block(
            tone([216, 196, 160], -6 * (i % 3) as i32),
            at,
            v - 3.,
            v + 2. + 2.4 * odd(i),
        );
        s.block(DARK, [x, z + 2.95, 1.2, 0.2], v - 0.2, v + 1.7);
    }
    if new {
        for i in 0..5 {
            // Ibises. They're going to be posted to a god. Nobody's mentioned it.
            bird(
                s,
                [242, 238, 230],
                Vec2::new(-8. - 1.7 * i as f32, 13. + 2. * odd(i)),
                i as f32,
                y,
                0.5,
            );
        }
        folk(s, &[(0., 16.), (1.6, 18.), (-1.4, 20.), (4., 13.)], y);
    } else {
        folk(s, &[(0., 9.), (-3., 12.), (-4., 11.), (7., 14.)], y);
        let at = Vec2::new(-12., 15.);
        tent(s, [226, 218, 196], at, high(at));
    }
}
