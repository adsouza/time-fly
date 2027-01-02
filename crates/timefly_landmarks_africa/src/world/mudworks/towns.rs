//! A town full of peanuts, a cathedral made by hand, and a fort with six thousand people in.
use super::*;

const SEA: Colour = [82, 142, 162];
const SAND: Colour = [232, 212, 172];
const TILE: Colour = [186, 98, 72];

/// A merchant's house: the shop downstairs, him upstairs, and a balcony to shout from. It looks along `+z`.
fn shop(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, [c, shut]: [Colour; 2], old: bool) {
    let h = 7.2;
    if old {
        s.rooms_left(c, [x, z, l, w], [3, 2], 0.6, [lo - 0.5, 6.]);
        for i in 0..7 {
            let p = Vec2::new(
                x - 0.4 * l + 0.8 * l * odd(i),
                z + (odd(i + 9) - 0.5) * 0.6 * w,
            );
            s.boulder(tone(c, -10), p, lo - 0.2, 0.9 + 0.5 * odd(i));
        }
        bush(s, Vec2::new(x + 2., z), lo, 6., 3);
        return;
    }
    s.block(c, [x, z, l, w], lo - 0.8, lo + h);
    s.block(tone(c, 14), [x, z, l + 0.3, w + 0.3], lo + 3.4, lo + 3.65);
    s.ridged(TILE, [x, z, l + 1., w + 1.], lo + h - 0.1, 0.24 * w);
    let front = z + 0.5 * w;
    let n = (l / 3.) as usize;
    for k in 0..if s.near() { n } else { 0 } {
        let u = x + l * ((k as f32 + 0.5) / n as f32 - 0.5);
        for (lo, [a, b]) in [(lo, [0., 2.6]), (lo + 3.7, [0.1, 2.3])] {
            s.patch(
                shut,
                Vec3::new(u, lo, front + 0.04),
                Vec2::Y,
                [-0.6, 0.6],
                [a, b],
            );
        }
    }
    s.block(OAK, [x, front + 0.8, l, 1.7], lo + 3.5, lo + 3.7);
    s.block(OAK, [x, front + 1.6, l, 0.08], lo + 4.5, lo + 4.6);
    for k in 0..=n {
        let u = x + l * (k as f32 / n as f32 - 0.5) * 0.98;
        s.rod(
            OAK,
            Vec3::new(u, lo - 0.2, front + 1.6),
            Vec3::new(u, lo + 6., front + 1.6),
            0.09,
        );
    }
    s.block(
        tone(TILE, -8),
        [x, front + 0.9, l + 0.4, 2.],
        lo + 5.9,
        lo + 6.1,
    );
}

/// Rufisque. The sea's at `+z`, and it's all sacks between you and it.
pub(super) fn rufisque(s: &mut Site) {
    let nuts = s.phase == Some("nuts");
    let wet = |p: Vec2| p.y - 34. - 2. * (0.05 * p.x).sin();
    let high = |p: Vec2| LOW + 2. * ease(3., -9., wet(p)) + 0.12 * slow(p, 0.08);
    ground(s, [108., 94.], [90, 78], high, |p, y, _| {
        if y < LOW + 0.5 {
            SEA
        } else if wet(p) > -12. {
            SAND
        } else {
            mix([222, 196, 152], [206, 176, 132], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let y = LOW + 2.;
    let coats: [[Colour; 2]; 4] = [
        [[232, 206, 156], [82, 122, 132]],
        [[212, 156, 122], [96, 132, 96]],
        [[236, 226, 206], [122, 92, 72]],
        [[222, 186, 116], [72, 102, 142]],
    ];
    for i in 0..10 {
        let (row, k) = (i / 5, i % 5);
        let at = [-76. + 38. * k as f32, -14. - 34. * row as f32, 24., 12.];
        let old = !nuts && matches!(i, 1 | 5 | 8);
        shop(s, at, y, coats[(i * 3) % 4], old);
    }
    // The pier. The sea's too flat for big ships, so the nuts have got to go out to them.
    s.block([142, 116, 92], [0., 54., 4.6, 62.], LOW + 1.5, y + 0.3);
    for k in 0..9 {
        for d in [-2., 2.] {
            let z = 32. + 6.4 * k as f32;
            s.rod(
                OAK,
                Vec3::new(d, LOW - 0.6, z),
                Vec3::new(d, y + 0.2, z),
                0.2,
            );
        }
    }
    if nuts {
        for d in [-0.35, 0.35] {
            s.block([92, 88, 86], [d, 42., 0.1, 82.], y + 0.28, y + 0.42);
        }
        for k in 0..6 {
            // There isn't an engine. It's Pape pushing.
            let z = 8. + 11. * k as f32;
            s.block([122, 92, 72], [0., z, 1.5, 2.4], y + 0.5, y + 1.);
            s.boulder([206, 176, 126], Vec2::new(0., z), y + 0.8, 0.9);
            folk(s, &[(0., z - 2.)], y + 0.25);
        }
        for (i, (x, z, r)) in [
            (-38., 12., 8.),
            (-20., 16., 6.),
            (26., 13., 8.5),
            (46., 17., 6.5),
        ]
        .into_iter()
        .enumerate()
        {
            s.post(
                [212, 172, 112],
                Vec2::new(x, z),
                &[(r, y - 0.3), (0.5 * r, y + 0.45 * r), (0., y + 0.66 * r)],
                14,
            );
            for j in 0..4 {
                let p = Vec2::new(x - 4. + 2.6 * j as f32, z + r + 0.6);
                folk(s, &[(p.x, p.y)], y);
                s.boulder([216, 196, 156], p + Vec2::new(0.9, 0.3), y - 0.1, 0.5);
            }
            camel(s, Vec2::new(x - 8. - r, z - 2. + i as f32), 0.3, y);
        }
        for i in 0..7 {
            canoe(
                s,
                Vec2::new(-46. + 15. * i as f32, 62. + 14. * odd(i)),
                1.2 + 0.5 * odd(i),
                LOW + 0.1,
            );
        }
        ship(s, Vec2::new(-52., 82.), LOW);
    } else {
        for i in 0..9 {
            canoe(
                s,
                Vec2::new(-80. + 18. * i as f32, 38. + 4. * odd(i)),
                1.3 + 0.4 * odd(i),
                LOW + 0.3,
            );
        }
        for i in 0..14 {
            let p = Vec2::new(-80. + 160. * odd(i), 4. + 18. * odd(i + 20));
            folk(s, &[(p.x, p.y)], high(p));
        }
        let goat = Beast {
            coat: [226, 218, 206],
            size: [1.2, 0.9, 0.42],
            horns: 0.3,
        };
        for i in 0..6 {
            let p = Vec2::new(-46. + 12. * i as f32, 6. + 8. * odd(i));
            beast(s, goat, p, 6. * odd(i + 3), high(p));
        }
    }
    for i in 0..10 {
        let p = Vec2::new(-95. + 21. * i as f32, -30. - 3. * odd(i));
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
}

/// A big ship that's waiting a long way out, because it's shy of the bottom.
fn ship(s: &mut Site, p: Vec2, lo: f32) {
    s.placed(p, 0.15, |s| {
        let side = [
            (-15., 0.),
            (-12., 3.),
            (10., 3.),
            (17., 0.),
            (10., -3.),
            (-12., -3.),
        ];
        s.polygon([66, 58, 54], &side.map(Vec2::from), lo - 0.4, lo + 3.);
        s.polygon(
            OAK,
            &side.map(|(x, z)| Vec2::new(0.95 * x, 0.9 * z)),
            lo + 2.9,
            lo + 3.1,
        );
        for (x, h) in [(-7., 15.), (1., 18.), (8.5, 15.)] {
            s.rod(
                OAK,
                Vec3::new(x, lo + 2., 0.),
                Vec3::new(x, lo + h, 0.),
                0.22,
            );
            for k in 1..4 {
                let v = lo + h * (0.28 + 0.2 * k as f32);
                s.rod(
                    OAK,
                    Vec3::new(x, v, -4.5 + k as f32),
                    Vec3::new(x, v, 4.5 - k as f32),
                    0.12,
                );
                s.block(
                    [232, 224, 204],
                    [x, 0., 0.3, 8.6 - 2. * k as f32],
                    v - 0.5,
                    v + 0.1,
                );
            }
        }
    });
}

/// Navrongo. The front's at `+x`, with the bell, and it's sixty metres of mud to the other end.
pub(super) fn navrongo(s: &mut Site) {
    let phase = s.phase.unwrap_or("big");
    let high = |p: Vec2| LOW + 0.8 + 0.2 * slow(p, 0.05);
    ground(s, [96., 82.], [64, 54], high, |p, _, _| {
        mix(
            [206, 166, 122],
            [152, 156, 92],
            ease(26., 60., p.length()) - 0.3 * slow(p, 0.08),
        )
    });
    let y = LOW + 0.8;
    let c: Colour = [206, 172, 136];
    if phase == "chapel" {
        s.block(c, [4., 0., 17., 8.], y - 0.8, y + 3.4);
        s.ridged(THATCH, [4., 0., 19., 10.6], y + 3.2, 4.4);
        s.patch(
            DARK,
            Vec3::new(12.56, y, 0.),
            Vec2::X,
            [-0.8, 0.8],
            [0., 2.4],
        );
        s.rod(
            OAK,
            Vec3::new(13.6, y + 7., 0.),
            Vec3::new(13.6, y + 9.2, 0.),
            0.1,
        );
        s.rod(
            OAK,
            Vec3::new(13.6, y + 8.5, -0.6),
            Vec3::new(13.6, y + 8.5, 0.6),
            0.1,
        );
        for (x, z) in [(20., 2.), (22., -2.), (21., 6.)] {
            folk(s, &[(x, z)], y);
        }
        for i in 0..20 {
            let p = Vec2::new(18. + 1.8 * (i % 5) as f32, 14. + 2. * (i / 5) as f32);
            // They come back every morning. He's not allowed to stop telling them things.
            folk(s, &[(p.x, p.y)], y);
        }
    } else {
        s.block(c, [-2., 0., 56., 9.], y - 0.8, y + 7.);
        s.ridged(TIN, [-2., 0., 57., 10.4], y + 6.9, 2.9);
        for d in [-1., 1.] {
            s.block(c, [-2., 5.8 * d, 54., 3.4], y - 0.8, y + 4.2);
            s.girder(
                TIN,
                4.2,
                Vec3::new(-29.6, y + 4.5, 5.7 * d),
                Vec3::new(25.6, y + 4.5, 5.7 * d),
                [y + 4.1, y + 4.1],
            );
            for k in 0..10 {
                let x = -26.5 + 5.4 * k as f32;
                s.taper(c, [x + 2.7, 7.7 * d, 1.1, 1.5], y - 0.8, y + 4., [0.9, 0.5]);
                s.light(
                    DARK,
                    Vec3::new(x, y + 0.8, 7.54 * d),
                    Vec2::new(0., d),
                    [1.1, 2.2],
                    true,
                );
            }
        }
        // The front: one big tower with the bell, and a small one each side holding its hand.
        s.taper(c, [27.4, 0., 5.4, 5.4], y - 0.8, y + 11., [4.6, 4.6]);
        s.taper(
            tone(c, 10),
            [27.4, 0., 5.2, 5.2],
            y + 10.9,
            y + 13.,
            [0.3, 0.3],
        );
        for d in [-1., 1.] {
            s.taper(c, [27., 5.6 * d, 3.8, 3.8], y - 0.8, y + 7.6, [3.2, 3.2]);
            s.taper(
                tone(c, 10),
                [27., 5.6 * d, 3.7, 3.7],
                y + 7.5,
                y + 9.,
                [0.3, 0.3],
            );
            s.light(
                DARK,
                Vec3::new(28.9, y + 3., 5.6 * d),
                Vec2::X,
                [0.9, 1.8],
                true,
            );
        }
        s.light(DARK, Vec3::new(30.14, y, 0.), Vec2::X, [2., 3.4], true);
        for out in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
            let p = Vec2::new(27.4, 0.) + out * 2.42;
            s.light(
                [72, 56, 46],
                Vec3::new(p.x, y + 7.8, p.y),
                out,
                [1.4, 2.2],
                true,
            );
        }
        if phase == "paint" {
            painters(s, y);
        } else {
            for i in 0..24 {
                let p = Vec2::new(36. + 2. * (i % 6) as f32, -5. + 3. * (i / 6) as f32);
                folk(s, &[(p.x, p.y)], y);
            }
        }
    }
    for (i, (x, z)) in [
        (-62., 34.),
        (-36., 48.),
        (54., 44.),
        (-66., -30.),
        (60., -44.),
    ]
    .into_iter()
    .enumerate()
    {
        let p = Vec2::new(x, z);
        for (a, b) in [(0., 0.), (6.4, 1.), (3., 6.), (-3.6, 5.)] {
            s.post(
                tone(MUD, (i % 3) as i32 * 7 - 7),
                p + Vec2::new(a, b),
                &[(2.6, high(p) - 0.5), (2.4, high(p) + 2.5)],
                12,
            );
        }
        s.ring(
            tone(MUD, -6),
            p + Vec2::new(1.4, 3.),
            [5.9, 6.3],
            high(p) - 0.5,
            high(p) + 1.3,
        );
    }
    for i in 0..18 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(86., 72.) * (0.66 + 0.26 * odd(i));
        if !(p.y > 20. && p.x.abs() < 50.) {
            bush(s, p, high(p), 8. + 3. * odd(i + 4), i);
        }
    }
}

/// The ladies who did the walls. They used their hands, and a stone for the shiny bits.
fn painters(s: &mut Site, y: f32) {
    let (red, black, white): (Colour, Colour, Colour) =
        ([166, 72, 52], [62, 52, 48], [236, 228, 212]);
    for d in [-1., 1.] {
        for k in 0..8 {
            let x = -22.3 + 5.4 * k as f32;
            let w = |u: f32, v: f32| Vec3::new(x + u, y + v, 7.56 * d);
            for (j, c) in [red, black, white].into_iter().enumerate() {
                let v = 0.5 + 0.5 * j as f32;
                for t in 0..3 {
                    let u = -1.5 + t as f32;
                    s.rod(c, w(u - 0.1, v), w(u + 0.4, v + 0.34), 0.06);
                    s.rod(c, w(u + 0.4, v + 0.34), w(u + 0.9, v), 0.06);
                }
            }
        }
    }
    for i in 0..9 {
        let x = -22. + 5.4 * i as f32;
        folk(s, &[(x, 9.2)], y);
        s.post(
            [156, 92, 66],
            Vec2::new(x + 1., 9.8),
            &[(0.3, y - 0.1), (0.42, y + 0.35)],
            8,
        );
    }
}

/// Médine. The river's at `+z`, and that's where help comes from, if there's enough of it to float on.
pub(super) fn medine(s: &mut Site) {
    let phase = s.phase.unwrap_or("siege");
    let wet = |p: Vec2| p.y - 56. - 5. * (0.04 * p.x).sin();
    let high = |p: Vec2| LOW + 4. * ease(4., -14., wet(p)) + 0.3 * slow(p, 0.06);
    ground(s, [112., 98.], [92, 80], high, |p, y, _| {
        if y < LOW + 0.7 {
            [106, 136, 112]
        } else {
            mix([206, 142, 92], [172, 146, 92], 0.5 + 0.9 * slow(p, 0.06))
        }
    });
    let y = high(Vec2::ZERO);
    let c: Colour = if phase == "now" {
        [206, 172, 132]
    } else {
        [226, 198, 156]
    };
    let (a, b) = (24., 18.);
    for (x, z, l, w) in [
        (0., -b, 2. * a, 1.1),
        (-a, 0., 1.1, 2. * b),
        (a, 0., 1.1, 2. * b),
        (-14., b, 20., 1.1),
        (14., b, 20., 1.1),
    ] {
        s.block(c, [x, z, l, w], y - 1.4, y + 4.4);
        s.block(tone(c, 10), [x, z, l + 0.2, w + 0.3], y + 4.3, y + 4.6);
    }
    s.block(tone(c, 6), [0., b, 8.4, 1.8], y + 3.4, y + 5.8);
    for d in [-1., 1.] {
        // Two corners that stick out, so you can see round them.
        let p = Vec2::new(a * d, b * d);
        s.taper(c, [p.x, p.y, 8.4, 8.4], y - 1.6, y + 5.6, [7.8, 7.8]);
        s.battlements(c, [p.x, p.y, 7.8, 7.8], y + 5.5, 0.8);
        for v in [-2., 2.] {
            s.rod(
                [66, 64, 62],
                Vec3::new(p.x + 2. * d, y + 4.6, p.y + v),
                Vec3::new(p.x + 5. * d, y + 4.9, p.y + v),
                0.26,
            );
        }
    }
    for (x, z, l, w, h) in [
        (-13., -10., 15., 7., 5.8),
        (11., -11., 17., 6., 3.8),
        (17., 4., 6., 13., 3.6),
    ] {
        s.block(tone(c, 8), [x, z, l, w], y - 1., y + h);
        if phase == "now" || h > 5. {
            s.ridged(
                if phase == "siege" { THATCH } else { TILE },
                [x, z, l + 1., w + 1.],
                y + h - 0.1,
                2.2,
            );
        } else {
            s.block(
                tone(c, -14),
                [x, z, l + 0.3, w + 0.3],
                y + h - 0.1,
                y + h + 0.3,
            );
        }
        for k in 0..if s.near() { (l / 3.4) as usize } else { 0 } {
            let u = x - 0.5 * l + 1.8 + 3.2 * k as f32;
            s.light(
                DARK,
                Vec3::new(u, y, z + 0.5 * w + 0.04),
                Vec2::Y,
                [1., 2.3],
                true,
            );
        }
    }
    s.rod(
        OAK,
        Vec3::new(-3., y - 0.3, 2.),
        Vec3::new(-3., y + 13., 2.),
        0.13,
    );
    let flag: [Colour; 3] = if phase == "now" {
        [[36, 142, 82], [246, 212, 72], [206, 52, 52]]
    } else {
        [[52, 72, 142], [242, 242, 238], [206, 52, 52]]
    };
    s.m.flags.push(timefly_landmarks_kit::flags::Flag::new(
        Vec3::new(-3., y + 12.9, 2.),
        3.0,
        1.9,
        0.14,
        timefly_landmarks_kit::flags::Pattern::VerticalStripes(flag.to_vec()),
    ));
    let n = if phase == "siege" { 90 } else { 5 };
    for i in 0..n {
        // Six thousand. That's more than the school, all in the yard, for three months.
        let p = Vec2::new(-20. + 31. * odd(i), -3. + 18. * odd(i + 130));
        folk(s, &[(p.x, p.y)], y);
    }
    match phase {
        "siege" => {
            ladders(s, y, &high);
            gunboat(s, Vec2::new(40., 78.), LOW);
        }
        "train" => station(s, high(Vec2::new(-62., -30.))),
        _ => {
            station(s, high(Vec2::new(-62., -30.)));
            folk(
                s,
                &[(-4., 26.), (-2., 27.), (0., 26.)],
                high(Vec2::new(0., 26.)),
            );
        }
    }
    for i in 0..22 {
        let p = Vec2::new(-104. + 208. * odd(i), -40. - 50. * odd(i + 30));
        if (p / Vec2::new(112., 98.)).length() < 0.9
            && (p.x + 62.).abs() > 24.
            && (phase != "siege" || i % 3 == 0)
        {
            s.tree(p, high(p) - 0.3, 6. + 3. * odd(i + 5));
        }
    }
    for (x, z) in [(56., 20.), (-70., 24.)] {
        baobab(
            s,
            Vec3::new(x, high(Vec2::new(x, z)) - 0.4, z),
            13.,
            1.9,
            true,
        );
    }
}

/// The first station in the whole country, and the train's in.
fn station(s: &mut Site, y: f32) {
    let (x, z) = (-62., -34.);
    s.block([226, 196, 150], [x, z, 17., 7.], y - 1., y + 4.8);
    s.ridged(TILE, [x, z, 18.4, 8.6], y + 4.7, 2.4);
    for k in 0..4 {
        s.light(
            DARK,
            Vec3::new(x - 6.4 + 4.2 * k as f32, y, z + 3.54),
            Vec2::Y,
            [1.4, 2.8],
            true,
        );
    }
    for d in [-0.5, 0.5] {
        s.block(
            [92, 86, 82],
            [x + 4., z + 8. + d, 62., 0.12],
            y - 0.5,
            y + 0.66,
        );
    }
    let v = y + 0.6;
    s.block([52, 56, 56], [x + 14., z + 8., 5., 1.7], v + 0.5, v + 2.);
    s.block([52, 56, 56], [x + 12.4, z + 8., 1.8, 2.], v + 1.9, v + 3.1);
    s.post(
        [46, 46, 46],
        Vec2::new(x + 15.8, z + 8.),
        &[(0.26, v + 1.9), (0.36, v + 3.4)],
        8,
    );
    for k in 0..3 {
        s.block(
            [142, 92, 66],
            [x + 8. - 5. * k as f32, z + 8., 4.4, 1.9],
            v + 0.5,
            v + 2.4,
        );
    }
    folk(s, &[(x - 3., z + 5.4), (x, z + 5.), (x + 3., z + 5.6)], y);
}

/// The Basilic. She got stuck, and then it rained.
fn gunboat(s: &mut Site, p: Vec2, lo: f32) {
    s.placed(p, 0.1, |s| {
        let side = [
            (-12., 0.),
            (-10., 2.4),
            (8., 2.4),
            (13., 0.),
            (8., -2.4),
            (-10., -2.4),
        ];
        s.polygon([62, 62, 66], &side.map(Vec2::from), lo - 0.4, lo + 1.7);
        s.polygon(
            OAK,
            &side.map(|(x, z)| Vec2::new(0.94 * x, 0.9 * z)),
            lo + 1.6,
            lo + 1.8,
        );
        for d in [-1., 1.] {
            s.block([92, 66, 52], [-1., 2.9 * d, 5., 1.1], lo + 0.2, lo + 3.);
        }
        s.post(
            [52, 50, 50],
            Vec2::new(-1., 0.),
            &[(0.5, lo + 1.7), (0.5, lo + 7.)],
            9,
        );
        for (k, x) in [-7., 6.].into_iter().enumerate() {
            s.rod(
                OAK,
                Vec3::new(x, lo + 1.5, 0.),
                Vec3::new(x, lo + 11. - k as f32, 0.),
                0.16,
            );
        }
        for k in 0..3 {
            let t = k as f32;
            s.boulder(
                [136, 134, 134],
                Vec2::new(-1. - 1.8 * t, 0.),
                lo + 6.8 + 1.2 * t,
                0.8 + 0.35 * t,
            );
        }
        folk(s, &[(8., 0.), (3., 1.), (-5., -1.)], lo + 1.8);
    });
}

/// Everybody who wants to come in, and what they've brought to do it with.
fn ladders(s: &mut Site, y: f32, high: &dyn Fn(Vec2) -> f32) {
    for (x, z, t) in [
        (-12., -19.4, 0.),
        (4., -19.4, 0.),
        (15., -19.4, 0.),
        (-25.4, -4., 1.),
        (-25.4, 7., 1.),
    ] {
        for d in [-0.4, 0.4] {
            let (u, v) = if t > 0. { (0., d) } else { (d, 0.) };
            let out = if t > 0. { Vec2::NEG_X } else { Vec2::NEG_Y } * 2.;
            s.rod(
                [122, 146, 82],
                Vec3::new(x + u + out.x, y - 0.3, z + v + out.y),
                Vec3::new(x + u, y + 4.8, z + v),
                0.12,
            );
        }
    }
    for i in 0..s.steps(120, 60, 0) {
        let a = 2.7 + 2.9 * odd(i);
        let p = Vec2::from_angle(a) * (46. + 30. * odd(i + 200));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..14 {
        let p = Vec2::from_angle(2.9 + 0.19 * i as f32) * Vec2::new(94., 82.);
        tent(s, [226, 212, 186], p, high(p));
    }
}
