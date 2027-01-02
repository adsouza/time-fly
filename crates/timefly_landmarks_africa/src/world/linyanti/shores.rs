//! Two places where the sea's got somebody in it who shouldn't be, or somebody on it who should.
use super::*;

/// Loango. Everybody's at the beach. I mean everybody. `+z` is the sea.
pub(super) fn loango(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [160., 142.];
    let shore = |p: Vec2| p.y - 34. - 4. * (0.03 * p.x).sin();
    let pond = |p: Vec2| ((p - Vec2::new(10., -56.)) / Vec2::new(92., 13.)).length();
    let high = |p: Vec2| {
        let sand = 2.6 * ease(3., -18., shore(p)) + 1.1 * ease(-18., -30., shore(p));
        LOW + sand * ease(0.9, 1.35, pond(p))
            + 0.3 * slow(p, 0.05) * ease(-20., -32., shore(p)) * ease(1.1, 1.5, pond(p))
    };
    ground(s, half, [122, 108], high, |p, y, _| {
        let d = shore(p);
        if y < LOW + 0.14 {
            return if d > -5. {
                let wave = (0.3 * d + 0.8 * (0.05 * p.x).sin()).sin();
                let sea = mix(
                    [86, 132, 142],
                    [226, 236, 232],
                    ease(0.3, 0.95, wave) * ease(34., 8., d),
                );
                mix([206, 188, 150], sea, ease(-3., 6., d))
            } else {
                [78, 92, 74]
            };
        }
        let c = mix([236, 216, 172], [132, 158, 84], ease(-22., -32., d));
        mix(c, [92, 122, 66], ease(-74., -84., d))
    });
    for i in 0..if now { 5 } else { 7 } {
        // They're hippos and they're in the sea. I went and checked and it was the sea.
        let p = Vec2::new(-46. + 13. * i as f32, 46. + 9. * odd(i));
        hippo(s, p, 1.2 + odd(i), LOW);
    }
    for i in 0..if now { 5 } else { 9 } {
        let p = Vec2::new(26. + 12. * i as f32, 14. + 6. * odd(i));
        elephant(
            s,
            p,
            3.1 + 0.3 * odd(i),
            high(p),
            [1., 0.9, 0.45, 0.95][i % 4],
        );
    }
    for i in 0..6 {
        let p = Vec2::new(-92. + 9. * i as f32, 8. + 7. * odd(i));
        let b = Beast {
            coat: [152, 82, 52],
            size: [2.1, 1.2, 0.7],
            horns: 0.35,
        };
        beast(s, b, p, odd(i), high(p));
    }
    for i in 0..5 {
        let p = Vec2::new(-22. + 11. * i as f32, 20. + 7. * odd(i + 4));
        leatherback(s, p, FRAC_PI_2 * 3., high(p));
    }
    for i in 0..s.steps(40, 20, 0) {
        let p = Vec2::new(-60. + 110. * odd(i), -56. + 14. * (odd(i + 60) - 0.5));
        bird(s, [206, 202, 196], p, TAU * odd(i), LOW, 0.3);
    }
    // That's a whale. That's only the bit of it that's not in the sea.
    let y = LOW - 0.3;
    s.taper([72, 78, 88], [-30., 92., 13., 4.], y, y + 1.9, [8., 1.]);
    s.taper(
        [72, 78, 88],
        [-33., 92., 1.6, 0.4],
        y + 1.5,
        y + 2.7,
        [0.5, 0.2],
    );
    s.post(
        [236, 242, 242],
        Vec2::new(-25., 92.),
        &[(0.3, y + 1.6), (0.6, y + 4.), (1.3, y + 5.4), (0., y + 6.)],
        7,
    );
    if now {
        folk(
            s,
            &[(0., 8.), (1.4, 8.6), (3., 8.)],
            high(Vec2::new(1., 8.)),
        );
    }
    forest(s, half, 150, high, |p| shore(p) > -74. || pond(p) < 1.5);
}

/// A leatherback. She's as big as a door, and she's come all this way to dig a hole.
fn leatherback(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let c: Colour = [62, 64, 72];
        s.taper(c, [0., 0., 1.9, 1.2], lo - 0.1, lo + 0.62, [1.2, 0.4]);
        s.block(c, [1.1, 0., 0.4, 0.36], lo + 0.14, lo + 0.46);
        for z in [-0.9, 0.9] {
            s.block(c, [0.5, z, 0.44, 1.], lo - 0.1, lo + 0.14);
        }
        s.block([206, 184, 142], [-4., 0., 5.6, 1.6], lo - 0.3, lo + 0.04);
    });
}

/// Mercury Island. It's four football pitches and there's sixteen thousand penguins on it, and nobody's queueing properly. `+x` is the land side.
pub(super) fn mercury(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [150., 340.];
    let edge = |p: Vec2| {
        let bend = p.x + 12. * (0.011 * p.y).sin();
        let wide = 42. + 8. * (0.03 * p.y + 1.).sin() + 4. * (0.09 * p.y).sin();
        // Somebody's nearly cut it in half.
        let waist = 1. - 0.45 * ease(34., 8., (p.y - 12.).abs());
        ((bend / (wide * waist)).powi(2) + (p.y / 262.).powi(2)).sqrt()
    };
    let high = |p: Vec2| {
        let d = edge(p);
        let lump = 0.72 + 0.28 * (0.023 * p.y + 0.6).sin();
        let waist = 1. - 0.6 * ease(40., 8., (p.y - 12.).abs());
        LOW + 38. * lump * waist * ease(1.02, 0.24, d).powf(0.8)
            + 0.9 * slow(p, 0.13) * ease(0.96, 0.7, d)
    };
    ground(s, half, [84, 168], high, |p, y, steep| {
        let d = edge(p);
        if y < LOW + 0.2 {
            return mix([206, 222, 222], [42, 88, 106], ease(1.02, 1.24, d));
        }
        let white = if phase == "heaps" { 1. } else { 0.55 };
        let rock = mix([112, 100, 96], [142, 130, 122], 0.5 + 0.8 * slow(p, 0.07));
        let c = mix(rock, [236, 230, 214], white * ease(1.5, 0.7, steep));
        mix([86, 82, 82], c, ease(0.5, 3.5, y - LOW))
    });
    for i in 0..s.steps(1400, 200, 0) {
        let p = Vec2::new(-46. + 92. * odd(i), -230. + 460. * odd(i + 2100));
        let d = edge(p);
        if (0.35..0.93).contains(&d) {
            if i % 4 == 0 {
                bird(s, [242, 238, 226], p, TAU * odd(i + 3), high(p), 0.1);
            } else {
                penguin(s, p, high(p));
            }
        }
    }
    let flat = Vec2::new(8., 12.);
    let y = high(flat);
    match phase {
        "heaps" => {}
        "diggers" => {
            // They're taking the poo away. In a ship. To put on turnips. I thought I'd got the wrong end of it but no.
            for i in 0..12 {
                let p = Vec2::new(-12. + 26. * odd(i), -40. + 90. * odd(i + 9));
                folk(s, &[(p.x, p.y)], high(p));
            }
            for i in 0..3 {
                ship(s, Vec2::new(96. + 10. * odd(i), -120. + 110. * i as f32));
            }
            for i in 0..5 {
                let p = Vec2::new(20., -22. + 13. * i as f32);
                let y = high(p);
                s.post([226, 214, 182], p, &[(3., y - 1.), (0.4, y + 2.)], 7);
            }
        }
        _ => {
            for (x, z, l) in [(6., 6., 9.), (8., 20., 13.)] {
                let p = Vec2::new(x, z);
                let v = high(p);
                s.block([206, 196, 176], [x, z, 6., l], v - 2.5, v + 2.8);
                s.ridged(TIN, [x, z, 7., l + 1.], v + 2.7, 1.4);
            }
            for i in 0..7 {
                let x = 22. + 5. * i as f32;
                s.block(OAK, [x, 14., 0.4, 0.4], LOW - 0.2, y.min(LOW + 6.));
            }
            s.block([172, 142, 102], [37., 14., 34., 1.8], LOW + 5.8, LOW + 6.1);
            folk(s, &[(12., 13.), (13., 14.)], y);
        }
    }
}

/// A penguin standing about. That's what most of it is.
fn penguin(s: &mut Site, p: Vec2, lo: f32) {
    if !s.near() {
        return;
    }
    if s.full() {
        s.block(DARK, [p.x, p.y, 0.3, 0.26], lo - 0.1, lo + 0.6);
        s.block(WHITE, [p.x + 0.13, p.y, 0.12, 0.2], lo, lo + 0.44);
    } else {
        s.block(DARK, [p.x, p.y, 0.3, 0.26], lo - 0.1, lo + 0.6);
    }
}

/// A ship with its sails put away, because it's going to be here all month.
fn ship(s: &mut Site, p: Vec2) {
    let y = LOW;
    s.taper(
        [72, 58, 48],
        [p.x, p.y, 6., 24.],
        y - 0.5,
        y + 3.4,
        [7., 28.],
    );
    s.block([176, 142, 98], [p.x, p.y, 6., 24.], y + 3.3, y + 3.6);
    for z in [-8., 0., 8.] {
        s.post(
            OAK,
            Vec2::new(p.x, p.y + z),
            &[(0.34, y + 3.), (0.2, y + 24.)],
            6,
        );
        for h in [11., 17.] {
            s.rod(
                [226, 216, 192],
                Vec3::new(p.x - 5., y + h, p.y + z),
                Vec3::new(p.x + 5., y + h, p.y + z),
                0.34,
            );
        }
    }
    s.rod(
        OAK,
        Vec3::new(p.x, y + 4., p.y + 13.),
        Vec3::new(p.x, y + 7., p.y + 21.),
        0.2,
    );
}
