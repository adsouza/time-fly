//! Digging. You take the ground off and there's an older ground.
use super::*;

/// Dry gullies, with a flat bit in the middle where the digging is. `c` is the two colours of the dirt.
fn gullies(s: &mut Site, half: [f32; 2], c: [Colour; 2]) -> impl Fn(Vec2) -> f32 + Copy + use<> {
    let high = move |p: Vec2| {
        let out = ease(17., 40., p.length());
        let fold = (0.085 * p.x + 1.3 * (0.05 * p.y).sin()).sin().abs();
        LOW + 1. + out * (1.2 + 6. * fold * ease(24., 62., p.length()) + 1.2 * slow(p, 0.06))
    };
    ground(s, half, [120, 104], high, |p, y, steep| {
        let band = mix(c[0], c[1], 0.5 + 0.5 * (1.05 * y).sin());
        let top = mix([156, 152, 92], [132, 142, 78], 0.5 + 0.8 * slow(p, 0.05));
        mix(band, top, ease(5., 8., y - LOW) * ease(0.6, 0.3, steep))
    });
    high
}

/// Somebody who was about as big as a pig and had two teeth, and that was plenty. He's lying on his side. `+x` is the front.
fn two_teeth(s: &mut Site, p: Vec2, turn: f32, y: f32, k: f32) {
    s.placed(p, turn, |s| {
        let mut bit = |r: [f32; 4], lo: f32, hi: f32| {
            s.block(BONE, r.map(|v| v * k), y + lo * k, y + hi * k);
        };
        bit([1.5, 0., 0.7, 0.6], -0.1, 0.5);
        bit([1.95, 0., 0.34, 0.34], -0.1, 0.34);
        for z in [-0.2, 0.2] {
            bit([2., z, 0.12, 0.08], -0.1, 0.42);
        }
        for i in 0..9 {
            let x = 0.95 - 0.3 * i as f32;
            bit([x, 0., 0.2, 0.18], -0.1, 0.24);
            if (1..7).contains(&i) {
                let w = 1.1 - 0.1 * i as f32;
                bit([x, 0.5 * w, 0.08, w], -0.1, 0.16);
                bit([x, -0.5 * w, 0.08, w], -0.1, 0.16);
            }
        }
        for (x, z) in [(0.8, 0.9), (0.8, -0.9), (-1.2, 0.8), (-1.2, -0.8)] {
            bit([x + 0.3, z, 0.7, 0.14], -0.1, 0.2);
            bit([x + 0.66, z * 1.3, 0.14, 0.5], -0.1, 0.18);
        }
    });
}

/// People kneeling about with little brushes. It's the slowest sort of sweeping.
fn team(s: &mut Site, y: f32, high: impl Fn(Vec2) -> f32) {
    folk(
        s,
        &[
            (4.6, 2.6),
            (5., -2.),
            (-5.4, 4.),
            (-6., -4.4),
            (9., 7.),
            (10.4, 6.4),
        ],
        y,
    );
    for i in 0..4 {
        let p = Vec2::new(-15. + 6.4 * i as f32, 19. + 1.5 * odd(i));
        tent(
            s,
            [
                [206, 176, 82],
                [72, 122, 156],
                [186, 92, 62],
                [122, 152, 96],
            ][i],
            p,
            high(p),
        );
    }
    s.block([206, 196, 172], [12., 3., 2.6, 1.3], y + 0.7, y + 0.8);
    for (x, z) in [(10.9, 2.5), (13.1, 2.5), (10.9, 3.5), (13.1, 3.5)] {
        s.block(OAK, [x, z, 0.12, 0.12], y - 0.2, y + 0.7);
    }
    for i in 0..3 {
        s.boulder(
            [236, 232, 222],
            Vec2::new(11.2 + 0.8 * i as f32, 3.),
            y + 0.74,
            0.34,
        );
    }
}

/// The Luangwa beds. Everybody here had tusks, and then nearly everybody in the world wasn't there any more.
pub(super) fn luangwa(s: &mut Site) {
    let half = [104., 92.];
    let high = gullies(s, half, [[146, 142, 128], [122, 116, 112]]);
    let y = LOW + 1.;
    two_teeth(s, Vec2::new(0., 0.), 0.4, y, 1.5);
    two_teeth(s, Vec2::new(-8., -5.), 2.3, y, 0.9);
    two_teeth(s, Vec2::new(8., -7.), 4.1, y, 0.7);
    if s.phase == Some("found") {
        team(s, y, high);
    } else {
        notice(s, Vec2::new(0., 12.), y);
        folk(s, &[(2., 14.), (3.2, 13.6)], y);
    }
    wood(s, half, 70, 10., high, |p| p.length() < 46.);
}

/// The Sitwe beds. He's nearly a dinosaur. He's the one just before. He didn't know there was going to be a queue.
pub(super) fn sitwe(s: &mut Site) {
    let half = [104., 92.];
    let high = gullies(s, half, [[176, 92, 72], [206, 162, 132]]);
    let y = LOW + 1.;
    // Long neck, long tail, thin legs. That's him.
    s.placed(Vec2::ZERO, 0.3, |s| {
        let n = s.steps(34, 24, 10);
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let p = Vec2::new(4.6 - 9.4 * t, 0.9 * (5. * t).sin());
            let w = 0.14 + 0.16 * (PI * (0.15 + 0.7 * t)).sin();
            s.block(BONE, [p.x, p.y, 0.24, w], y - 0.1, y + 0.22);
            if s.near() && (0.24..0.5).contains(&t) {
                s.block(BONE, [p.x, p.y, 0.08, 1.5], y - 0.1, y + 0.14);
            }
        }
        s.taper(BONE, [5.1, 0., 0.9, 0.4], y - 0.1, y + 0.4, [0.6, 0.2]);
        for (x, z) in [(2., 1.), (2., -1.), (-0.9, 1.3), (-0.9, -1.3)] {
            s.block(BONE, [x, z, 0.16, 1.4], y - 0.1, y + 0.2);
            s.block(BONE, [x + 0.5, 1.6 * z, 1., 0.14], y - 0.1, y + 0.18);
        }
    });
    two_teeth(s, Vec2::new(-7., 7.), 1.1, y, 1.3);
    if s.phase == Some("found") {
        team(s, y, high);
    } else {
        notice(s, Vec2::new(0., 12.), y);
        folk(s, &[(-2., 14.), (-3.2, 13.6)], y);
    }
    wood(s, half, 70, 10., high, |p| p.length() < 46.);
}

/// Manyikeni. It's a wall about as high as a sausage dog, and it was the poshest wall for miles.
pub(super) fn manyikeni(s: &mut Site) {
    let town = s.phase == Some("town");
    let half = [120., 106.];
    let high = |p: Vec2| {
        LOW + 0.9
            + 0.9 * ease(26., 15., p.length())
            + 0.4 * slow(p, 0.05) * ease(28., 44., p.length())
    };
    ground(s, half, [90, 80], high, |p, _, _| {
        let bare = mix([202, 172, 136], [182, 152, 116], 0.5 + 0.8 * slow(p, 0.06));
        let grass = mix([146, 156, 84], [172, 164, 98], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            bare,
            grass,
            if town {
                ease(50., 72., p.length())
            } else {
                ease(6., 24., p.length())
            },
        )
    });
    let y = LOW + 1.8;
    let n = s.steps(54, 40, 22);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        if (a - 1.57).abs() < 0.16 {
            continue;
        }
        let gone = !town && i * 7 % 11 < 3;
        let top = if town {
            1.1
        } else if gone {
            0.56
        } else {
            0.66 + 0.24 * odd(i)
        };
        let r = 10. + 0.5 * (3. * a).sin();
        let p = Vec2::from_angle(a) * r;
        s.placed(p, a, |s| {
            s.taper(
                tone([206, 196, 176], (i % 3) as i32 * 7 - 7),
                [0., 0., 1.3, 1.1 * TAU * r / n as f32],
                y - 0.5,
                y + top,
                [0.9, 1.1 * TAU * r / n as f32],
            );
        });
    }
    if town {
        hut(s, Vec2::new(-2.4, -2.6), y - 0.1, 3.2);
        hut(s, Vec2::new(4.6, 2.2), y - 0.1, 1.9);
        // That's the gong. He only gets to do it when somebody comes.
        s.block(OAK, [-4.6, 4., 0.16, 0.16], y - 0.3, y + 1.9);
        s.block(OAK, [-3.2, 4., 0.16, 0.16], y - 0.3, y + 1.9);
        s.block(OAK, [-3.9, 4., 1.6, 0.16], y + 1.8, y + 1.96);
        s.taper(
            [92, 86, 84],
            [-3.9, 4., 0.3, 0.2],
            y + 0.9,
            y + 1.7,
            [0.5, 0.24],
        );
        folk(s, &[(-3.9, 5.), (0., 3.), (1.2, 4.)], y);
        for i in 0..26 {
            let a = 0.241 * i as f32 * 2.;
            let p = Vec2::from_angle(a) * Vec2::new(44., 38.) * (0.72 + 0.34 * odd(i));
            if p.length() > 23. && !(p.y > 0. && p.x.abs() < 5.) {
                hut(s, p, high(p) - 0.1, 1.9 + 0.5 * odd(i + 3));
            }
        }
        for i in 0..24 {
            let p = Vec2::from_angle(2.4 * i as f32) * (14. + 34. * odd(i));
            if p.length() > 14. {
                folk(s, &[(p.x, p.y)], high(p));
            }
        }
        for i in 0..8 {
            let p = Vec2::new(-16. + 4. * i as f32, -56. - 7. * odd(i));
            cow(s, p, TAU * odd(i), high(p), i);
        }
    } else {
        notice(s, Vec2::new(5., 17.), high(Vec2::new(5., 17.)));
        folk(s, &[(2., 15.), (1., 3.), (-1., 2.)], y - 0.1);
    }
    wood(s, half, 110, 11., high, |p| {
        p.length() < if town { 66. } else { 24. } || p.y > 0. && p.x.abs() < 6.
    });
}
