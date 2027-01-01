//! Stones that were a tool, stones that were a crowd, and a stone that's been used as paper.
use super::*;
use crate::sculpt::{carve, melt};

/// Olorgesailie: a dry lake with the washing-up still in it.
pub(super) fn axes(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    let high = |p: Vec2| {
        let step = 2.2 * ease(-10., -19., p.y + 5. * slow(p, 0.05))
            + 3.4 * ease(-34., -44., p.y + 6. * slow(p, 0.06));
        LOW + step + 0.25 * slow(p, 0.14)
    };
    ground(s, [88., 74.], [66, 56], high, |p, y, steep| {
        if steep > 0.25 {
            return [232, 226, 212];
        }
        mix(
            mix([222, 212, 192], [186, 166, 132], 0.5 + 0.6 * slow(p, 0.08)),
            [176, 152, 112],
            (y - 3.) / 3.,
        )
    });
    thorns(s, [80., 66.], 20, &high, &|p| {
        p.y < -26. || p.y > 34. || p.x.abs() > 50.
    });
    // Nobody's lost one of these. There are too many. Somebody was just enjoying themselves.
    for i in 0..s.steps(150, 70, 24) {
        let p = Vec2::from_angle(TAU * odd(i)) * Vec2::new(22., 9.) * odd(i + 200).sqrt()
            + Vec2::new(2., 6.);
        let (y, a) = (high(p), TAU * odd(i + 400));
        let c = [[92, 88, 84], [112, 100, 90], [76, 74, 76]][i % 3];
        s.placed(p, a, |s| {
            s.taper(c, [0., 0., 0.62, 0.36], y - 0.08, y + 0.17, [0.3, 0.1])
        });
    }
    // And an elephant, or it was.
    let [x, z] = [30., 12.];
    let y = high(Vec2::new(x, z));
    for k in 0..s.steps(8, 5, 0) {
        let u = x + 0.5 * k as f32;
        s.rod(
            LIME,
            Vec3::new(u, y + 0.1, z),
            Vec3::new(u + 0.3, y + 0.55, z + 1.3),
            0.07,
        );
    }
    s.beam(
        LIME,
        Vec3::new(x - 0.6, y + 0.12, z),
        Vec3::new(x + 4.4, y + 0.12, z),
        0.14,
    );
    s.boulder(LIME, Vec2::new(x - 1.5, z), y - 0.1, 0.8);
    match phase {
        "found" => {
            for (x, z) in [(-22., -2.), (-26., 3.), (-22., 9.)] {
                tent(s, [212, 204, 178], Vec2::new(x, z), high(Vec2::new(x, z)));
            }
            s.block([172, 152, 122], [2., 6., 14., 7.], LOW - 0.3, LOW + 0.1);
            folk(
                s,
                &[(-6., 4.), (-3., 7.), (4., 10.), (9., 3.), (30., 15.)],
                high(Vec2::new(0., 6.)),
            );
        }
        "walk" => {
            walkway(s);
            for (x, l) in [(2., 24.), (31., 9.)] {
                let z = if x < 9. { 5. } else { 12. };
                for (dx, dz) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let q = Vec2::new(x + 0.48 * l * dx, z + 5.6 * dz);
                    s.rod(
                        OAK,
                        Vec3::new(q.x, high(q) - 0.3, q.y),
                        Vec3::new(q.x, LOW + 4.6, q.y),
                        0.12,
                    );
                }
                s.ridged([168, 162, 152], [x, z, l + 1.6, 13.], LOW + 4.4, 1.6);
            }
        }
        _ => {}
    }
}

/// Planks on legs, so that nobody else joins in.
fn walkway(s: &mut Site) {
    let y = LOW + 1.5;
    s.block(OAK, [6., 14.4, 62., 1.5], y, y + 0.16);
    s.block(OAK, [-24., 6., 1.5, 18.], y, y + 0.16);
    for i in 0..s.steps(16, 9, 5) {
        let x = -24. + 60. * i as f32 / 15.;
        for z in [13.8, 15.] {
            s.rod(
                OAK,
                Vec3::new(x, LOW - 0.4, z),
                Vec3::new(x, y + 1.1, z),
                0.07,
            );
        }
    }
    for z in [13.8, 15.] {
        s.rod(
            OAK,
            Vec3::new(-24., y + 1.1, z),
            Vec3::new(36., y + 1.1, z),
            0.05,
        );
    }
    folk(
        s,
        &[(0., 14.4), (1.6, 14.3), (7., 14.5), (29., 14.4)],
        y + 0.16,
    );
}

/// The nineteen at Kalokol. They laughed.
pub(super) fn pillars(s: &mut Site) {
    let phase = s.phase.unwrap_or("pebbles");
    let high = |p: Vec2| LOW + 0.3 + 0.3 * slow(p, 0.08) + 0.5 * ease(13., 8., p.length());
    ground(s, [72., 62.], [96, 84], high, |p, _, _| {
        if p.length() < 9.5 {
            return [132, 112, 96];
        }
        mix([196, 168, 132], [152, 124, 100], 0.5 + 0.7 * slow(p, 0.1))
    });
    let y = high(Vec2::ZERO);
    let dark: [Colour; 3] = [[76, 68, 66], [92, 80, 74], [64, 60, 62]];
    for i in 0..s.steps(64, 40, 20) {
        let v = Vec2::from_angle(TAU * i as f32 / 64.) * (9.2 + 0.5 * odd(i));
        s.boulder(dark[i % 3], v, y - 0.35, 0.44 + 0.2 * odd(i + 70));
    }
    for i in 0..19 {
        let p = Vec2::new(-5.2 + 2.6 * (i % 5) as f32, -4.2 + 2.7 * (i / 5) as f32)
            + Vec2::new(odd(i) - 0.5, odd(i + 20) - 0.5) * 1.3;
        // All of them lean, except one. He didn't laugh until the end.
        let tall = if i == 12 {
            2.5
        } else {
            1.1 + 0.8 * odd(i + 40)
        };
        let lean = if i == 12 {
            Vec2::ZERO
        } else {
            0.75 * Vec2::from_angle(TAU * odd(i + 60))
        };
        let top = p + lean;
        s.beam(
            dark[i % 3],
            Vec3::new(p.x, y - 0.5, p.y),
            Vec3::new(top.x, y + tall, top.y),
            0.24,
        );
        if phase == "pebbles" {
            for k in 0..s.steps(9, 4, 0) {
                let q = p + 0.75 * Vec2::from_angle(2.4 * k as f32) * (0.6 + 0.5 * odd(i * 9 + k));
                s.boulder([172, 156, 138], q, y - 0.06, 0.13 + 0.07 * odd(k + i));
            }
        }
    }
    thorns(s, [64., 54.], 11, &high, &|p| p.length() > 24.);
    let crowd: &[(f32, f32)] = match phase {
        "new" => &[
            (-10., 12.),
            (-8., 13.),
            (-6., 12.4),
            (11., 9.),
            (12.4, 7.),
            (4., 13.),
        ],
        _ => &[(-9., 10.6), (11., 4.), (12., 5.4)],
    };
    folk(s, crowd, LOW + 0.3);
    if phase == "new" {
        for i in 0..s.steps(12, 6, 0) {
            let p = Vec2::new(24. + 14. * odd(i), 14. + 14. * odd(i + 9));
            cow(s, p, TAU * odd(i + 30), high(p), i);
        }
    }
}

const HILL: Vec2 = Vec2::new(54., 40.);

/// Kakapel: a hill of one stone, with its bottom scooped out. It looks along `+z`.
fn whale(p: Vec3) -> f32 {
    let b = 0.5 * (0.4 * p.x + 0.3 * p.y).sin() + 0.4 * (0.6 * p.z - 0.4 * p.x).sin();
    let out = (p.xz() / (HILL - 1.)).length();
    let soil = 0.9 * (p.y - (2. + 2.8 * ease(6., -24., p.z)) * (1. - out.powi(14)));
    let ball = |c: Vec3, r: Vec3| (((p - c) / r).length() - 1.) * 0.8 * r.min_element() + 0.6 * b;
    let big = ball(Vec3::new(-2., 9., -9.), Vec3::new(33., 15.5, 17.));
    let side = ball(Vec3::new(30., 5., -5.), Vec3::new(12., 7., 10.));
    // Three hollows, and the middle one's got the best wall.
    let mut d = big.min(side);
    for (x, w, lift) in [(-17., 5.5, 0.), (-2., 8.5, 1.1), (13., 5., 0.)] {
        let roof = p.y - (6.4 + lift + 0.34 * (p.z + 1.)) - 0.15 * b;
        let hollow = (-1. + 0.12 * b - p.z)
            .max(roof)
            .max((p.x - x).abs() - w)
            .max(1. - p.y);
        d = carve(d, hollow, 0.4);
    }
    let d = melt(d, soil, 0.5);
    -melt(-d, (1. - out) * 16., 1.)
}

pub(super) fn kakapel(s: &mut Site) {
    let phase = s.phase.unwrap_or("museum");
    let cell = [1.1, 1.8, 3.4][s.steps(0, 1, 2)];
    s.rock_skin(
        whale,
        [
            Vec3::new(-HILL.x, -2., -HILL.y),
            Vec3::new(HILL.x, 27., HILL.y),
        ],
        cell,
        [[112, 100, 92], [156, 142, 128], [186, 172, 156]],
        Some((1.5, [122, 142, 76])),
    );
    s.solid_rock(HILL, 26., 2., whale);
    let top = |p: Vec2| {
        let mut y = 26.;
        while whale(Vec3::new(p.x, y, p.y)) > 0. && y > 0. {
            y -= 0.25;
        }
        y
    };
    for i in 0..s.steps(34, 22, 11) {
        let p = Vec2::from_angle(2.4 * i as f32 + 0.7) * HILL * (0.6 + 0.3 * odd(i));
        if top(p) < 8. && !(p.y > -4. && p.x.abs() < 27.) {
            s.tree(p, top(p) - 0.4, 4.5 + 4. * odd(i + 50));
        }
    }
    if s.near() {
        drawn(s, phase);
    }
    let y = top(Vec2::new(0., 12.));
    match phase {
        "museum" => {
            s.block([206, 186, 152], [32., 25., 9., 6.], y - 0.8, y + 3.);
            s.ridged([166, 92, 66], [32., 25., 10.4, 7.4], y + 2.9, 1.9);
            folk(
                s,
                &[(-4., 7.), (-2., 8.), (0., 7.4), (3., 9.), (26., 20.)],
                y - 0.1,
            );
        }
        "circles" => folk(s, &[(-4., 3.), (1., 3.4)], y),
        "cattle" => {
            for i in 0..7 {
                let p = Vec2::new(-14. + 5. * i as f32, 15. + 6. * odd(i));
                cow(s, p, 0.3 + odd(i), top(p), i);
            }
            folk(s, &[(-3., 3.), (16., 14.)], y);
        }
        _ => folk(s, &[(-5., 3.), (2., 3.4), (8., 8.)], y),
    }
}

/// Everybody's had a go at the same wall, and nobody's rubbed anybody out.
fn drawn(s: &mut Site, phase: &str) {
    let wall = |x: f32, y: f32| {
        let mut z = 3.;
        while whale(Vec3::new(x, y, z)) > 0.02 && z > -6. {
            z -= 0.04;
        }
        Vec3::new(x, y, z + 0.04)
    };
    let red: Colour = [150, 62, 46];
    let white: Colour = [234, 228, 214];
    let loop_ = |s: &mut Site, c: Colour, [x, y, r]: [f32; 3], t: f32| {
        for j in 0..14 {
            let [a, b] = [j, j + 1].map(|j| r * Vec2::from_angle(TAU * j as f32 / 14.));
            s.rod(c, wall(x + a.x, y + a.y), wall(x + b.x, y + b.y), t);
        }
    };
    if phase == "quiet" {
        return;
    }
    for (x, y, r) in [
        (-8., 4.4, 0.8),
        (-5.4, 5.4, 0.9),
        (-2.6, 4.4, 0.7),
        (0.4, 5.6, 0.9),
        (3., 4.5, 0.75),
    ] {
        for k in 0..3 {
            loop_(
                s,
                if k == 1 { white } else { red },
                [x, y, r * (1. - 0.3 * k as f32)],
                0.05,
            );
        }
    }
    if phase == "circles" {
        return;
    }
    for (i, (x, y)) in [(-7., 5.4), (-3.9, 4.), (-1.4, 5.1), (1.7, 4.2), (4.2, 5.4)]
        .into_iter()
        .enumerate()
    {
        let c = if i % 2 == 0 { red } else { white };
        for k in 0..3 {
            let h = y - 0.14 + 0.14 * k as f32;
            s.rod(c, wall(x - 0.62, h), wall(x + 0.55, h), 0.09);
        }
        s.rod(c, wall(x + 0.55, y + 0.1), wall(x + 0.95, y + 0.02), 0.11);
        for dx in [-0.55, -0.35, 0.3, 0.5] {
            s.rod(c, wall(x + dx, y), wall(x + dx, y - 0.62), 0.045);
        }
        for dx in [0.42, 1.12] {
            s.rod(c, wall(x + 0.75, y + 0.12), wall(x + dx, y + 0.5), 0.04);
            s.rod(
                c,
                wall(x + dx, y + 0.5),
                wall(x + 0.6 * dx + 0.3, y + 0.85),
                0.035,
            );
        }
    }
    if phase == "cattle" {
        return;
    }
    for i in 0..9 {
        let (x, y) = (-9. + 1.8 * i as f32, 3.6 + 2.4 * odd(i + 3));
        for k in 0..3 {
            let d = 0.28 * k as f32;
            s.rod(white, wall(x + d, y), wall(x + d, y + 1.), 0.045);
            s.rod(
                white,
                wall(x - 0.1, y + 0.2 + d),
                wall(x + 0.7, y + 0.2 + d),
                0.045,
            );
        }
    }
}
