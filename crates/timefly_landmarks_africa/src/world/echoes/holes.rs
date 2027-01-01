//! Holes in rock: one that's been drawn in, one that's been eaten, and one where everybody was very quiet.
use super::*;

const NYERO: Vec2 = Vec2::new(38., 32.);
const KITUM: Vec2 = Vec2::new(58., 48.);
const GARAMA: Vec2 = Vec2::new(44., 40.);

/// A soft edge for a piece of ground, `out` being 1 where it stops.
fn edged(d: f32, out: f32) -> f32 {
    -melt(-d, (1. - out) * 16., 1.)
}

/// A round thing with radii `r`, measured about right.
fn ball(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    (((p - c) / r).length() - 1.) * 0.8 * r.min_element()
}

/// Nyero: one stone that weighs as much as a town, sitting on some others. It looks along `+z`.
fn balance(p: Vec3) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (NYERO - 1.)).length();
    let slope = 0.8 * (p.y - (2. + 3. * ease(12., -16., p.z)) * (1. - out.powi(4)) - 0.2 * b);
    let wall = ball(p, Vec3::new(0., 5., -10.), Vec3::new(17., 10., 9.)) + 0.3 * b;
    let roof = ball(
        p,
        Vec3::new(1., 17.2 + 0.07 * p.x, -5.),
        Vec3::new(17., 6.6, 12.5),
    ) + 0.9 * b;
    let next = ball(p, Vec3::new(-20., 6., -4.), Vec3::new(7.5, 7., 9.)) + 0.4 * b;
    let far = ball(p, Vec3::new(21., 5., -8.), Vec3::new(7., 6., 8.)) + 0.4 * b;
    // The front of the wall's as flat as a page.
    let flat = (-2.4 + 0.1 * b - p.z)
        .max(p.x.abs() - 14.)
        .max(p.y - 12.2)
        .max(2.6 - p.y);
    let rocks = carve(wall, flat, 0.3).min(roof).min(next).min(far);
    edged(melt(rocks, slope, 0.5), out)
}

pub(super) fn nyero(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let cell = [0.95, 1.6, 2.9][s.steps(0, 1, 2)];
    s.rock_skin(
        balance,
        [
            Vec3::new(-NYERO.x, -2., -NYERO.y),
            Vec3::new(NYERO.x, 28., NYERO.y),
        ],
        cell,
        [[122, 108, 98], [172, 152, 136], [196, 178, 160]],
        Some((1.3, [142, 146, 84])),
    );
    s.solid_rock(NYERO, 27., 1.9, balance);
    for i in 0..s.steps(26, 17, 8) {
        let p = Vec2::from_angle(2.4 * i as f32 + 0.4) * NYERO * (0.56 + 0.34 * odd(i));
        if p.y < -14. || p.x.abs() > 24. {
            s.tree(p, top_of(balance, p, 27.) - 0.4, 3.4 + 2.4 * odd(i + 50));
        }
    }
    if s.near() {
        let wall = |x: f32, y: f32| {
            let mut z = 1.;
            while balance(Vec3::new(x, y, z)) > 0.02 && z > -9. {
                z -= 0.04;
            }
            Vec3::new(x, y, z + 0.05)
        };
        // Nobody knows who did them, and there's nobody to ask what they're for.
        for (i, &(x, y, r)) in [
            (-9., 5.2, 0.9),
            (-6.2, 6.6, 1.1),
            (-3.2, 5., 0.8),
            (-0.4, 6.8, 1.3),
            (2.6, 5.2, 0.9),
            (5.4, 6.7, 1.),
            (8.4, 5.3, 0.8),
            (-5.4, 8.9, 0.8),
            (4.4, 9., 0.9),
        ]
        .iter()
        .enumerate()
        {
            if phase == "paint" && i > 6 {
                continue;
            }
            circles(s, RED, [x, y, r], 4, &wall);
        }
        // That's a long thing with lines in. It's a boat, or it's a bean.
        for k in 0..9 {
            let x = -2. + 0.5 * k as f32;
            let h = 0.5 * (1. - ((k as f32 - 4.) / 4.6).powi(2)).max(0.).sqrt();
            s.rod(RED, wall(x, 9. - h), wall(x, 9. + h), 0.05);
            if k < 8 {
                s.rod(RED, wall(x, 9.), wall(x + 0.5, 9.), 0.05);
            }
        }
    }
    let y = top_of(balance, Vec2::new(0., 3.), 6.);
    let front = |x: f32, z: f32| top_of(balance, Vec2::new(x, z), 6.);
    match phase {
        "paint" => {
            s.rod(
                OAK,
                Vec3::new(4., front(4., -0.6), -0.4),
                Vec3::new(4., 7.6, -2.),
                0.12,
            );
            s.rod(
                OAK,
                Vec3::new(5.2, front(5., -0.6), -0.4),
                Vec3::new(5.2, 7.6, -2.),
                0.12,
            );
            for k in 0..7 {
                let t = k as f32 / 7.;
                let (v, z) = (3.2 + 4.2 * t, -0.5 - 1.5 * t);
                s.rod(OAK, Vec3::new(4., v, z), Vec3::new(5.2, v, z), 0.07);
            }
            folk(s, &[(4.6, -1.2)], 5.4);
            folk(s, &[(1., 1.), (-2., 1.6)], y);
            s.post(
                [146, 82, 62],
                Vec2::new(2.4, 1.),
                &[(0.3, y - 0.1), (0.46, y + 0.3)],
                8,
            );
        }
        "gifts" => {
            folk(
                s,
                &[(-4., 4.), (-2., 5.), (0., 4.), (2., 5.), (4., 4.)],
                y - 0.2,
            );
            for (i, x) in [-1.6, -0.6, 0.4, 1.4].into_iter().enumerate() {
                let c: Colour = [[156, 92, 62], [226, 206, 152]][i % 2];
                s.post(
                    c,
                    Vec2::new(x, 0.),
                    &[(0.24, y - 0.1), (0.4, y + 0.3), (0.24, y + 0.5)],
                    8,
                );
            }
        }
        _ => {
            let v = front(10., 10.);
            for d in [-0.9, 0.9] {
                s.rod(
                    OAK,
                    Vec3::new(10. + d, v - 0.3, 10.),
                    Vec3::new(10. + d, v + 1.7, 10.),
                    0.07,
                );
            }
            s.block([82, 112, 72], [10., 10., 2.4, 0.12], v + 0.7, v + 1.8);
            folk(s, &[(-3., 6.), (-1., 7.), (1., 6.)], front(0., 6.));
        }
    }
}

/// Kitum. It's a cave because it was delicious.
fn eaten(p: Vec3, deep: f32) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (KITUM - 1.)).length();
    let cliff =
        3. + 21. * ease(6., -6., p.z + 2. * (0.12 * p.x).sin()) + 3. * ease(-10., -40., p.z);
    let rock = 0.55 * (p.y - cliff * (1. - out.powi(8)) - 0.5 * b);
    let soil = p.y - 2. * (1. - out.powi(12));
    let c = Vec3::new(p.x / (19. + 0.5 * b), 0., (p.z - 4.) / deep);
    let hall = (Vec2::new(c.x, c.z).length() - 1.) * 10. + 0.9 * b;
    let roof = p.y - (8.4 - 0.1 * (4. - p.z)) - 0.5 * b;
    edged(
        melt(carve(rock, hall.max(roof).max(1.9 - p.y), 0.5), soil, 0.4),
        out,
    )
}

pub(super) fn kitum(s: &mut Site) {
    let phase = s.phase.unwrap_or("big");
    let deep = if phase == "lick" { 10. } else { 30. };
    let rock = move |p: Vec3| eaten(p, deep);
    let cell = [1.35, 2.2, 4.][s.steps(0, 1, 2)];
    s.rock_skin(
        rock,
        [
            Vec3::new(-KITUM.x, -2., -KITUM.y),
            Vec3::new(KITUM.x, 31., KITUM.y),
        ],
        cell,
        [[92, 84, 78], [142, 128, 112], [172, 156, 134]],
        Some((1.2, [92, 122, 62])),
    );
    s.solid_rock(KITUM, 29., 2.4, rock);
    for i in 0..s.steps(70, 44, 18) {
        let p = Vec2::from_angle(2.4 * i as f32) * KITUM * (0.3 + 0.6 * odd(i + 3));
        let front = p.y > -4. && p.x.abs() < 24.;
        if front || p.y > -9. && p.y < 2. {
            continue;
        }
        s.tree(p, top_of(rock, p, 30.) - 0.5, 6. + 5. * odd(i + 40));
    }
    let y = 2.;
    let herd = [
        (-5., 24., -1.5, 1.),
        (0., 16., -1.6, 0.9),
        (3., 9., -1.4, 1.),
        (5., 12., -1.5, 0.5),
        (-9., 2., -2.4, 0.9),
        (9., 0., -0.9, 0.8),
    ];
    for &(x, z, turn, k) in &herd[..if phase == "people" { 0 } else { 6 }] {
        // They go in when it's dark, and they feel along the wall with their noses, and nobody puts a light on.
        elephant(s, Vec2::new(x, z), turn, y - 0.05, k);
    }
    for i in 0..s.steps(26, 16, 5) {
        let p = Vec2::new(-16. + 32. * odd(i), 2. + 8. * odd(i + 30));
        s.boulder([156, 140, 120], p, y - 0.2, 0.3 + 0.5 * odd(i + 60));
    }
    if phase == "people" {
        for (x, z) in [(-10., 1.), (-3., -2.), (8., 1.)] {
            hut(s, Vec2::new(x, z), y, 2.2);
        }
        for i in 0..7 {
            cow(
                s,
                Vec2::new(-14. + 4.6 * i as f32, 12. + 5. * odd(i)),
                5. * odd(i + 8),
                y,
                i,
            );
        }
        s.boulder([232, 122, 52], Vec2::new(3., 5.), y - 0.1, 0.5);
        folk(s, &[(1., 5.), (5., 5.), (3., 7.5), (-6., 6.), (12., 9.)], y);
    }
    if phase == "big" {
        folk(s, &[(19., 24.), (20.4, 25.), (21., 23.)], y);
        for i in 0..10 {
            let c: Colour = [62, 50, 44];
            let p = Vec3::new(
                -12. + 24. * odd(i),
                7.2 + 3. * odd(i + 20),
                8. + 6. * odd(i + 40),
            );
            if s.near() {
                for d in [-1., 1.] {
                    s.rod(c, p, p + Vec3::new(0.5 * d, 0.3, 0.), 0.07);
                }
            }
        }
    }
}

/// Garama, under the volcano: a place where the lava went away and left its sleeve.
fn sleeve(p: Vec3) -> f32 {
    let b = bumps(p);
    let out = (p.xz() / (GARAMA - 1.)).length();
    let cone = 31. * ease(40., 2., (p.xz() - Vec2::new(8., -16.)).length()).powf(1.4);
    let soil = 0.6 * (p.y - (2.6 + cone) * (1. - out.powi(8)) - 0.35 * b);
    let lip = ball(p, Vec3::new(-12., 2.4, 6.), Vec3::new(13., 6.6, 9.)) + 0.5 * b;
    let hole = ball(p, Vec3::new(-12., 1.9, 12.), Vec3::new(7.4, 4.2, 15.)).max(2.3 - p.y);
    edged(carve(melt(lip, soil, 0.8), hole, 0.4), out)
}

pub(super) fn garama(s: &mut Site) {
    let phase = s.phase.unwrap_or("park");
    let cell = [1.15, 1.9, 3.4][s.steps(0, 1, 2)];
    s.rock_skin(
        sleeve,
        [
            Vec3::new(-GARAMA.x, -2., -GARAMA.y),
            Vec3::new(GARAMA.x, 38., GARAMA.y),
        ],
        cell,
        [[62, 58, 58], [92, 86, 82], [112, 106, 96]],
        Some((1.9, [92, 126, 62])),
    );
    s.solid_rock(GARAMA, 36., 2.1, sleeve);
    let y = |x: f32, z: f32| top_of(sleeve, Vec2::new(x, z), 36.);
    let fields = phase == "fields";
    for i in 0..s.steps(150, 84, 24) {
        // Bamboo. It's grass that got ideas.
        let p = Vec2::from_angle(2.4 * i as f32) * GARAMA * (0.3 + 0.62 * odd(i + 3));
        let (v, front) = (y(p.x, p.y), p.y > 8. && p.x.abs() < 24.);
        if front || v > 24. || fields && v < 13. || (p - Vec2::new(-12., 6.)).length() < 12. {
            continue;
        }
        let h = 5. + 2.6 * odd(i + 20);
        let c: Colour = [[142, 166, 82], [122, 152, 72], [162, 172, 96]][i % 3];
        for k in 0..s.steps(3, 2, 1) {
            let q = Vec2::from_angle(2.1 * k as f32) * 0.5;
            let top = Vec3::new(p.x + 2.4 * q.x, v + h, p.y + 2.4 * q.y);
            s.rod(c, Vec3::new(p.x + q.x, v - 0.4, p.y + q.y), top, 0.1);
            s.boulder(tone(c, -12), Vec2::new(top.x, top.z), v + h - 1.8, 1.);
        }
    }
    for i in 0..s.steps(120, 70, 20) {
        // Up there it's trees with beards on.
        let p =
            Vec2::new(8., -16.) + Vec2::from_angle(2.4 * i as f32) * (5. + 2.1 * (i as f32).sqrt());
        let v = y(p.x, p.y);
        if v > 11. && (p / GARAMA).length() < 0.9 && !(fields && v < 17.) {
            bush(s, p, v - 0.3, 3.2 + odd(i + 6), i);
        }
    }
    match phase {
        "home" => {
            folk(s, &[(-13., 13.), (-10., 14.), (-14., 17.), (-8., 18.)], 2.3);
            folk(s, &[(8., 22.), (10., 23.)], y(9., 22.));
            s.boulder([232, 122, 52], Vec2::new(-11., 17.), 2.2, 0.5);
            for (x, z) in [(6., 14.), (14., 16.)] {
                // It's only leaves. They'll make another one where they're going.
                s.post(
                    [112, 136, 72],
                    Vec2::new(x, z),
                    &[
                        (2., y(x, z) - 0.4),
                        (1.6, y(x, z) + 1.1),
                        (0., y(x, z) + 2.),
                    ],
                    9,
                );
            }
        }
        "fields" => {
            for i in 0..11 {
                for k in 0..4 {
                    let (x, z) = (-27. + 5.4 * i as f32, 20. + 4.4 * k as f32);
                    if (Vec2::new(x, z) / GARAMA).length() > 0.84 || (x + 12.).abs() < 7. && z < 26.
                    {
                        continue;
                    }
                    let c: Colour =
                        [[152, 116, 72], [112, 152, 72], [172, 162, 82]][(i * 2 + k) % 3];
                    s.block(c, [x, z, 4.8, 3.8], y(x, z) - 0.5, y(x, z) + 0.34);
                }
            }
            for (x, z) in [(10., 13.), (20., 10.)] {
                hut(s, Vec2::new(x, z), y(x, z), 2.4);
            }
            folk(s, &[(2., 24.), (8., 28.), (-2., 30.)], y(3., 26.) + 0.3);
        }
        _ => {
            for (i, (x, z)) in [(4., 15.), (8., 18.), (14., 14.), (18., 18.), (-24., 16.)]
                .into_iter()
                .enumerate()
            {
                let v = y(x, z);
                let c: Colour = [122, 152, 72];
                s.rod(c, Vec3::new(x, v - 0.3, z), Vec3::new(x, v + 6., z), 0.14);
                s.boulder([142, 166, 82], Vec2::new(x, z), v + 5., 1.1);
                lemur(
                    s,
                    Vec3::new(x, v + 1.6 + 0.6 * i as f32, z + 0.4),
                    [[226, 146, 52], [62, 56, 58]],
                    1.5,
                );
            }
            folk(
                s,
                &[
                    (-10., 20.),
                    (-12., 21.),
                    (-7., 22.),
                    (-9., 23.),
                    (-14., 15.),
                ],
                2.3,
            );
        }
    }
}
