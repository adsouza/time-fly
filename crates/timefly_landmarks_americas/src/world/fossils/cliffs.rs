//! Two cliffs that keep falling down, which is how anybody found out.
use super::*;

const SEA: Colour = [92, 122, 126];
const MUD: Colour = [156, 118, 92];

/// Miguasha. `+z` is the bay. There were fish in here with nearly-arms.
pub(super) fn miguasha(s: &mut Site) {
    const BANDS: [Colour; 4] = [
        [150, 146, 130],
        [172, 164, 142],
        [132, 130, 120],
        [160, 150, 128],
    ];
    let phase = s.phase.unwrap_or("museum");
    let edge = |x: f32| 40. + 5. * (0.05 * x).sin() + 2.5 * (0.17 * x + 1.).sin();
    ground(
        s,
        [170., 120.],
        [96, 88],
        |p| 26. * ease(edge(p.x) + 9., edge(p.x), p.y).min(1.) * ease(-112., -50., p.y),
        |p, y, _| {
            if y > 24. || p.y < 20. {
                [110, 142, 84]
            } else if y < 0.8 {
                [172, 160, 136]
            } else {
                layer(&BANDS, y, 2.3)
            }
        },
    );
    s.block(SEA, [0., 84., 210., 44.], -1., 1.45);
    for i in 0..s.steps(46, 26, 12) {
        let p = Vec2::new(-128. + 256. * odd(i), -62. + 84. * odd(i + 60));
        let shut = p.length() < 40. || p.x.abs() < 16. && p.y > 0.;
        if (p / Vec2::new(132., 90.)).length() < 0.95 && !shut {
            fir(s, p, 26.2 * ease(-112., -50., p.y), 9. + 5. * odd(i + 120));
        }
    }
    for i in 0..s.steps(40, 20, 8) {
        let p = Vec2::new(-90. + 180. * odd(i + 300), 52. + 6. * odd(i + 340));
        s.boulder(BANDS[i % 4], p, LOW - 0.1, 0.4 + 0.9 * odd(i + 380));
    }
    match phase {
        "gesner" => {
            folk(s, &[(4., 53.), (7., 54.)], LOW);
            s.block([206, 196, 172], [9.6, 53., 0.8, 0.6], LOW - 0.1, LOW + 0.7);
            hull(s, Vec2::new(16., 66.), 5., 1.4);
        }
        "museum" => {
            museum(s, 26.4);
            stairs(s, 26.4);
            folk(s, &[(-3., 52.), (2., 53.), (18., 54.)], LOW);
            folk(s, &[(-14., 22.), (-8., 24.)], 26.7);
            // The Prince of Miguasha. He'd got elbows, and he hadn't told anybody.
            fish(s, Vec3::new(34., 26.6, 18.), 5.);
        }
        _ => {}
    }
}

fn museum(s: &mut Site, y: f32) {
    let wall = [196, 178, 148];
    for (x, z, l, w, h) in [
        (-6., -8., 38., 18., 5.4),
        (8., 4., 18., 22., 6.6),
        (-30., -18., 14., 12., 4.4),
    ] {
        s.block(wall, [x, z, l, w], y - 1.4, y + h);
        s.hipped(
            [92, 108, 104],
            [x, z, l + 2.4, w + 2.4],
            [y + h - 0.1, y + h + 3.4],
        );
    }
    s.block(PANE, [8., 15.04, 14., 0.14], y + 0.8, y + 5.2);
    if s.near() {
        for i in 0..6 {
            s.block(
                LIME,
                [1.4 + 2.64 * i as f32, 15.12, 0.24, 0.2],
                y + 0.7,
                y + 5.3,
            );
        }
    }
    for i in 0..5 {
        pane(
            s,
            PANE,
            Vec3::new(-22. + 4.6 * i as f32, y + 1.2, 1.04),
            Vec2::Y,
            [2.2, 2.4],
        );
    }
}

fn stairs(s: &mut Site, y: f32) {
    let n = s.steps(26, 13, 6);
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let at = [-4., 34. + 17. * t, 2.6, 17.4 / n as f32];
        let top = y + 0.4 - (y - 1.) * t;
        s.block([176, 146, 108], at, top - 0.4, top);
    }
    for x in [-5.3, -2.7] {
        s.rod(
            OAK,
            Vec3::new(x, y + 1.3, 34.),
            Vec3::new(x, 2.4, 51.),
            0.09,
        );
    }
}

/// A fish made of metal, `l` long, on a post.
fn fish(s: &mut Site, at: Vec3, l: f32) {
    let c = [122, 136, 132];
    let p = Vec2::new(at.x, at.z);
    s.block(OAK, [p.x, p.y, 0.4, 0.4], at.y - 1., at.y + 2.2);
    let y = at.y + 2.6;
    let shape = [
        (-0.5, 0.),
        (-0.3, 0.11),
        (0.2, 0.09),
        (0.34, 0.03),
        (0.5, 0.13),
        (0.46, 0.),
        (0.5, -0.13),
        (0.34, -0.03),
        (0.2, -0.09),
        (-0.3, -0.11),
    ];
    for k in 0..shape.len() {
        let [a, b] = [shape[k], shape[(k + 1) % shape.len()]]
            .map(|(x, h)| Vec3::new(p.x + l * x, y + l * h, p.y));
        let mid = Vec3::new(p.x, y, p.y);
        for (out, d) in [(Vec3::Z, 0.12), (Vec3::NEG_Z, -0.12)] {
            let lift = d * Vec3::Z;
            face(s.m.part(c), &[mid + 2. * lift, a, b], out);
        }
    }
}

fn hull(s: &mut Site, p: Vec2, l: f32, lo: f32) {
    let v = [
        (-0.5, -0.14),
        (0.3, -0.14),
        (0.5, 0.),
        (0.3, 0.14),
        (-0.5, 0.14),
    ]
    .map(|(x, z)| p + l * Vec2::new(x, z));
    s.polygon(OAK, &v, lo - 0.2, lo + 0.6);
}

/// Joggins. The layers lean, so that a walk along the beach is a walk through a very long time. `+z` is
/// the sea, which goes a long way out and then comes back all at once.
pub(super) fn joggins(s: &mut Site) {
    const BANDS: [Colour; 6] = [
        [138, 122, 104],
        [168, 146, 118],
        [96, 88, 84],
        [156, 116, 92],
        [174, 156, 130],
        [58, 54, 54],
    ];
    let phase = s.phase.unwrap_or("centre");
    let edge = |x: f32| 22. + 4. * (0.045 * x).sin() + 2. * (0.21 * x).sin();
    ground(
        s,
        [190., 110.],
        [112, 84],
        |p| 23. * ease(edge(p.x) + 8., edge(p.x), p.y) * ease(-102., -50., p.y),
        |p, y, _| {
            if y > 21.4 || p.y < 6. {
                [126, 148, 88]
            } else if y < 0.8 {
                MUD
            } else {
                // Twenty degrees or so.
                layer(&BANDS, y + 0.36 * (p.x + 200.), 3.1)
            }
        },
    );
    s.block(SEA, [0., 80., 240., 36.], -1., 1.4);
    // Trees that have been standing up for 310 million years. Nobody's told them they can sit.
    for (i, (x, y, h)) in [
        (-46., 6., 3.),
        (8., 3.4, 3.4),
        (41., 9., 2.6),
        (74., 4., 3.),
        (-88., 8., 2.6),
    ]
    .into_iter()
    .enumerate()
    {
        let z = edge(x) + 3.4 + 0.4 * odd(i);
        s.post(
            [82, 74, 70],
            Vec2::new(x, z),
            &[(0.95, y - 1.2), (0.6, y), (0.46, y + h), (0., y + h + 0.1)],
            s.steps(10, 7, 5),
        );
    }
    for i in 0..s.steps(60, 30, 12) {
        let p = Vec2::new(-120. + 240. * odd(i + 3), 33. + 20. * odd(i + 80));
        s.boulder(BANDS[i % 5], p, LOW - 0.1, 0.4 + 0.8 * odd(i + 160));
    }
    match phase {
        "lyell" => {
            folk(s, &[(5., 33.), (10., 34.), (12., 36.)], LOW);
            // Two people looking down a tree. There was somebody in it.
            s.post(
                [82, 74, 70],
                Vec2::new(8., 35.),
                &[(0.6, 0.4), (0.5, 1.6)],
                8,
            );
            hull(s, Vec2::new(26., 58.), 6., 1.4);
        }
        "pit" => {
            pit(s);
            folk(s, &[(-34., 2.), (-28., 3.), (-18., -6.)], 23.6);
        }
        "centre" => {
            centre(s, 23.4);
            stairs(s, 22.);
            folk(
                s,
                &[(6., 34.), (11., 35.), (30., 38.), (34., 38.), (-4., 48.)],
                LOW,
            );
            folk(s, &[(16., 6.), (20., 8.)], 23.7);
        }
        _ => {}
    }
}

/// A coal mine: a wheel on legs, a shed, and a wharf for taking it all away.
fn pit(s: &mut Site) {
    let y = 23.;
    s.block([116, 92, 76], [-24., -10., 20., 11.], y - 1., y + 6.);
    s.ridged([88, 82, 80], [-24., -10., 21.6, 13.], y + 5.9, 3.4);
    s.block([148, 92, 76], [-10., -14., 2.2, 2.2], y - 1., y + 17.);
    for (x, z) in [(-46., -12.), (-40., -12.), (-40., -6.), (-46., -6.)] {
        s.beam(
            OAK,
            Vec3::new(x, y - 1., z),
            Vec3::new(-43. + 0.3 * (x + 43.), y + 13., -9. + 0.3 * (z + 9.)),
            0.26,
        );
    }
    s.beam(
        [72, 68, 66],
        Vec3::new(-43., y + 13.6, -9.2),
        Vec3::new(-43., y + 13.6, -8.8),
        2.,
    );
    s.beam(
        OAK,
        Vec3::new(-42., y + 12., -9.),
        Vec3::new(-33., y + 3., -9.),
        0.3,
    );
    for i in 0..9 {
        let z = 30. + 5. * i as f32;
        for x in [-31., -26.] {
            s.block(OAK, [x, z, 0.5, 0.5], 0.3, 7.2);
        }
    }
    s.block(tone(OAK, 26), [-28.5, 48., 7., 46.], 7., 7.6);
    s.beam(
        tone(OAK, 14),
        Vec3::new(-28.5, y, 18.),
        Vec3::new(-28.5, 8., 36.),
        0.9,
    );
    s.taper([52, 50, 52], [-28.5, 62., 5., 6.], 7.5, 10., [0.6, 0.6]);
}

/// The Fossil Centre: a long low roof with grass on it, sitting on the old mine's heap.
fn centre(s: &mut Site, y: f32) {
    s.block([176, 146, 112], [14., -8., 34., 15.], y - 1., y + 4.4);
    s.taper(
        [116, 142, 88],
        [14., -8., 38., 19.],
        y + 4.3,
        y + 6.4,
        [36., 6.],
    );
    s.block(PANE, [14., -0.46, 28., 0.14], y + 0.7, y + 3.8);
    for i in 0..9 {
        s.block(
            OAK,
            [0.4 + 3.4 * i as f32, -0.38, 0.3, 0.2],
            y + 0.5,
            y + 4.,
        );
    }
    s.block([92, 78, 68], [-6., -8., 6., 11.], y - 1., y + 6.8);
    // A windmill for the lights.
    s.rod(
        LIME,
        Vec3::new(44., y - 0.6, -20.),
        Vec3::new(44., y + 17., -20.),
        0.24,
    );
    for k in 0..3 {
        let a = TAU * k as f32 / 3. + 0.4;
        s.rod(
            LIME,
            Vec3::new(44., y + 17., -19.6),
            Vec3::new(44. + 4.6 * a.cos(), y + 17. + 4.6 * a.sin(), -19.6),
            0.13,
        );
    }
}
