//! A palace that was a thank-you present, a pagoda in a garden, and thirty houses pretending to be one.
use super::*;

/// Blenheim. The queen said thank you for winning, and then they had a row about who was paying.
pub(super) fn blenheim(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let gold: Colour = [214, 188, 136];
    let walls = Walls {
        wall: gold,
        trim: tone(gold, 14),
        roof: LEAD,
        pane: PANE,
    };
    // +z is the front, with the big yard; -z is the garden.
    s.block([206, 190, 158], [0., 62., 92., 92.], 0., 0.63);
    let range = |s: &mut Site, plan: [f32; 4], eaves: f32, rows: &[[f32; 2]]| {
        Range {
            walls,
            plan,
            foot: 0.,
            eaves,
            ridge: eaves + 1.6,
            top: Top::Flat,
            rows,
            wide: 1.5,
            bay: 4.6,
            arched: true,
            dormers: false,
            chimneys: 0,
        }
        .build(s);
    };
    range(s, [0., -10., 96., 34.], 16., &[[2.2, 6.], [10.8, 3.]]);
    // The middle: a porch of columns as tall as the house, and a head's worth of attic behind it.
    s.block(gold, [0., -4., 26., 30.], 15., 25.);
    s.block(tone(gold, 12), [0., -4., 27., 31.], 24.2, 25.2);
    for t in bays(22., 5) {
        s.light(PANE, Vec3::new(t, 18.6, 11.04), Vec2::Y, [2., 4.4], true);
    }
    s.stairs([0., 17., 26., 9.], 0.6, 2.2);
    for t in bays(22., 6) {
        s.post(
            tone(gold, 16),
            Vec2::new(t, 11.6),
            &[(0.95, 2.), (0.8, 14.6), (1.1, 15.4)],
            s.steps(12, 8, 6),
        );
    }
    s.gabled(tone(gold, 12), [0., 10.6, 25., 4.], [15.6, 20.6]);
    // Four towers, with things on top that look like chess.
    for x in [-42., 42.] {
        for z in [-24., 4.] {
            let p = Vec2::new(x, z);
            s.block(gold, [x, z, 13., 13.], 0., 24.);
            s.block(tone(gold, 12), [x, z, 14., 14.], 23.2, 24.2);
            glaze(s, None, [x, z, 13., 13.], &[3., 10.8, 18.], [1.6, 3.4, 4.4]);
            for (i, k) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let q = p + 5.2 * Vec2::new(i, k);
                s.block(gold, [q.x, q.y, 2., 2.], 24., 29.);
                s.post(GOLD, q, &[(0.4, 29.), (0.9, 30.2), (0., 31.6)], 8);
            }
        }
    }
    // The kitchens on one side and the horses on the other. The dinner had to walk four hundred metres.
    for side in [-1., 1.] {
        s.block(gold, [47. * side, 46., 5., 56.], 0., 8.);
        for t in bays(54., 14) {
            s.post(
                tone(gold, 16),
                Vec2::new(43. * side, 46. + t),
                &[(0.45, 0.6), (0.4, 6.6)],
                s.steps(9, 6, 4),
            );
        }
        s.block(tone(gold, 12), [45.4 * side, 46., 8., 57.], 6.6, 8.2);
        let x = 84. * side;
        for [dx, z, l, w] in [
            [0., 30., 66., 12.],
            [0., 86., 66., 12.],
            [-27., 58., 12., 56.],
            [27., 58., 12., 56.],
        ] {
            range(s, [x + dx, z, l, w], 9., &[[1.6, 3.], [6., 1.8]]);
        }
        let p = Vec2::new(57. * side, 58.);
        s.block(gold, [p.x, p.y, 9., 9.], 0., 17.);
        s.light(
            OAK,
            point(p - Vec2::X * 4.52 * side, 0.6),
            Vec2::NEG_X * side,
            [4., 6.6],
            false,
        );
        s.post(gold, p, &[(3.2, 17.), (3.2, 21.)], 8);
        s.post(COPPER, p, &[(3.6, 21.), (2., 24.), (0., 25.)], 8);
    }
    // The garden's front has got a king's head on it, thirty tonnes of him, that they'd taken off somebody else.
    s.block(tone(gold, 10), [0., -27.6, 18., 2.], 15.6, 21.);
    s.boulder([226, 220, 206], Vec2::new(0., -28.4), 22.4, 1.7);
    let y = 0.64;
    if phase == "building" {
        for (x, z) in [(-20., 24.), (22., 22.), (34., 24.)] {
            s.block(OAK, [x, z, 0.5, 0.5], 0.4, 19.);
            s.beam(
                OAK,
                Vec3::new(x, 19., z),
                Vec3::new(x + 6., 22., z - 5.),
                0.3,
            );
            s.rod(
                DARK,
                Vec3::new(x + 6., 22., z - 5.),
                Vec3::new(x + 6., 12., z - 5.),
                0.05,
            );
        }
        for i in 0..5 {
            s.block(
                gold,
                [-26. + 5. * i as f32, 34., 2.4, 1.6],
                y,
                y + 1.2 + 0.6 * (i % 2) as f32,
            );
        }
        folk(
            s,
            &[(-24., 38.), (-20., 37.), (-12., 38.), (6., 30.), (8., 31.)],
            y,
        );
    } else {
        folk(
            s,
            &[
                (2., 30.),
                (4., 31.),
                (-10., 40.),
                (-12., 41.),
                (16., 60.),
                (-30., 70.),
            ],
            y,
        );
    }
    if phase == "now" {
        // Water in patterns, on the side where nobody can see it unless they pay.
        for side in [-1., 1.] {
            let p = Vec2::new(-74., -18. + 15. * side);
            s.ring(tone(gold, 14), p, [6.4, 7.2], 0., 1.1);
            s.post(
                [92, 142, 162],
                p,
                &[(6.4, 0.), (6.4, 0.9)],
                s.steps(20, 14, 8),
            );
            s.post([222, 234, 238], p, &[(0.14, 0.9), (0.3, 3.4), (0., 4.2)], 6);
        }
    }
    for i in 0..18 {
        let p = Vec2::new(-112. + 13.2 * i as f32, -52. - 9. * odd(i));
        tree(s, p, 11. + 6. * odd(i + 7), i);
    }
}

/// The pagoda at Kew: ten floors, eighty dragons, and nobody in it.
pub(super) fn pagoda(s: &mut Site) {
    let phase = s.phase.unwrap_or("dragons");
    let brick: Colour = [168, 142, 112];
    let red: Colour = [176, 62, 52];
    let green: Colour = [82, 122, 98];
    s.post([196, 188, 170], Vec2::ZERO, &[(9.6, 0.), (9.6, 0.7)], 8);
    let floors = 10;
    let dragons = phase == "new" || phase == "dragons";
    for i in 0..floors {
        let k = i as f32;
        // Every floor's a foot thinner and a foot shorter than the one it's standing on.
        let r = 4.1 - 0.17 * k;
        let lo = 0.66 + 4.75 * k - 0.032 * k * k;
        let hi = lo + 3.7;
        s.post(brick, Vec2::ZERO, &[(r, lo), (r, hi + 0.9)], 8);
        let grey: Colour = if dragons {
            if i % 2 == 0 { [232, 232, 224] } else { green }
        } else {
            [132, 140, 142]
        };
        s.post(
            grey,
            Vec2::ZERO,
            &[(r + 1.7, hi), (r + 1.5, hi + 0.12), (r + 0.1, hi + 1.)],
            8,
        );
        for j in 0..8 {
            let a = TAU * (j as f32 + 0.5) / 8.;
            let v = Vec2::from_angle(a);
            let at = v * r * 0.924;
            let c = if j % 2 == 0 { PANE } else { brick };
            s.light(tone(brick, 22), point(at, lo + 0.5), v, [1.5, 2.7], false);
            s.light(c, point(at + 0.02 * v, lo + 0.6), v, [1.1, 2.4], false);
            let corner = Vec2::from_angle(TAU * j as f32 / 8.);
            if s.near() {
                let next = Vec2::from_angle(TAU * (j + 1) as f32 / 8.);
                let rail = |y: f32, c2: Vec2| point(c2 * (r + 1.35), y);
                if i > 0 {
                    s.rod(red, rail(lo + 1., corner), rail(lo + 1., next), 0.05);
                    s.rod(red, rail(lo, corner), rail(lo + 1., corner), 0.05);
                }
            }
            if dragons && s.near() {
                // He's made of wood, and he's furious, and there's one on every corner.
                let p = corner * (r + 1.5);
                let up = corner * (r + 2.7);
                s.beam(
                    GOLD,
                    point(p - corner * 1.1, hi + 0.7),
                    point(p, hi + 0.35),
                    0.16,
                );
                s.beam(
                    tone(GOLD, 14),
                    point(p, hi + 0.35),
                    point(up, hi + 0.9),
                    0.13,
                );
                s.boulder([196, 66, 52], up, hi + 1., 0.2);
            }
        }
    }
    let top = 0.66 + 4.75 * 10. - 3.2;
    s.post(
        if dragons { GOLD } else { LEAD },
        Vec2::ZERO,
        &[
            (1.1, top),
            (0.3, top + 2.2),
            (0.5, top + 3.),
            (0.06, top + 3.6),
            (0., top + 5.4),
        ],
        8,
    );
    s.light(red, Vec3::new(0., 0.7, 3.84), Vec2::Y, [1.4, 2.8], false);
    let y = 0.64;
    match phase {
        "new" => folk(s, &[(3., 16.), (5., 17.), (6.2, 16.4), (-8., 13.)], y),
        "holes" => {
            // Somebody had cut a hole in every floor, and dropped things down the middle to see how they fell. It was secret.
            for x in [-1., 1.] {
                s.block([92, 96, 72], [7. * x + 3., 14., 5., 2.4], 0.6, 2.6);
            }
            s.block([112, 116, 122], [1., 9.6, 0.5, 1.8], 0.7, 1.3);
            folk(s, &[(2., 11.), (4., 12.), (0., 12.)], y);
        }
        _ => folk(
            s,
            &[
                (3., 16.),
                (5., 17.),
                (6.2, 16.4),
                (-8., 13.),
                (-9., 14.),
                (12., 20.),
            ],
            y,
        ),
    }
    for i in 0..16 {
        let v = Vec2::from_angle(TAU * i as f32 / 16. + 0.2);
        if v.y > 0.8 {
            continue;
        }
        tree(s, v * (30. + 9. * odd(i)), 12. + 7. * odd(i + 9), i);
    }
}

/// The Royal Crescent: thirty houses holding hands. The fronts match. The backs were everybody's own business.
pub(super) fn crescent(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    // Half an oval, open to +z, with the lawn in it.
    let (rx, rz) = (75., 52.);
    let at = |t: f32| {
        let a = PI * t;
        Vec2::new(-rx * a.cos(), 30. - rz * a.sin())
    };
    let soot = phase == "soot";
    let wall = if soot { [112, 102, 88] } else { BATH };
    let trim = tone(wall, 12);
    let houses = 30;
    let built = if phase == "building" { 17 } else { houses };
    let pave: Vec<_> = (0..=30).map(|i| at(i as f32 / 30.)).collect();
    for w in pave.windows(2) {
        s.walling(
            [188, 178, 160],
            [
                w[0] * 0.94 + Vec2::new(0., 1.8),
                w[1] * 0.94 + Vec2::new(0., 1.8),
            ],
            8.,
            [0., 0.64],
        );
    }
    for i in 0..built {
        let [a, b] = [i, i + 1].map(|k| at(k as f32 / houses as f32));
        let mid = 0.5 * (a + b);
        let along = (b - a).normalize();
        // Out is towards the grass.
        let mut out = along.perp();
        if out.dot(Vec2::new(0., 34.) - mid) < 0. {
            out = -out;
        }
        let long = a.distance(b);
        let back = mid - 7. * out;
        let deep = 15.;
        let line = [a, b, b - deep * out, a - deep * out];
        s.polygon(wall, &line, 0., 14.3);
        s.polygon(
            trim,
            &[a + 0.6 * out, b + 0.6 * out, b - 0.4 * out, a - 0.4 * out],
            12.6,
            13.6,
        );
        s.polygon(
            trim,
            &[a + 0.25 * out, b + 0.25 * out, b - 0.4 * out, a - 0.4 * out],
            4.7,
            5.2,
        );
        s.polygon(
            SLATE,
            &[a - 1.2 * out, b - 1.2 * out, b - 13.6 * out, a - 13.6 * out],
            14.2,
            16.4,
        );
        for (j, t) in bays(long, 3).enumerate() {
            let p = mid + t * along;
            for [y, h] in [[1.3, 2.6], [6., 2.9], [9.9, 1.9]] {
                if y < 2. && j == i % 3 {
                    let c = [[232, 230, 222], [62, 92, 78], [46, 58, 88]][i % 3];
                    s.square_pane(c, point(p + 0.03 * out, 0.7), out, [1.2, 2.6]);
                } else {
                    s.square_pane(PANE, point(p + 0.03 * out, y), out, [1.2, h]);
                }
            }
        }
        // A hundred and fourteen columns. Somebody's counted, and they had to go back twice.
        let n = 4;
        for k in 0..n {
            let q = a + (k as f32 + 0.5) / n as f32 * (b - a) + 0.35 * out;
            s.post(
                trim,
                q,
                &[(0.44, 5.2), (0.38, 12.), (0.56, 12.6)],
                s.steps(9, 6, 4),
            );
        }
        s.block(tone(wall, -16), [back.x, back.y, 1.6, 1.6], 16., 19.);
        if s.near() {
            for k in 0..4 {
                let q = back + (0.32 * k as f32 - 0.5) * Vec2::X;
                s.post(CHIMNEY_POT, q, &[(0.13, 19.), (0.11, 19.8)], 6);
            }
        }
    }
    let y = 0.64;
    // The ditch across the grass, so that the sheep can't come to tea. From the houses you can't see it.
    s.walling(
        TURF,
        [Vec2::new(-72., 40.), Vec2::new(72., 40.)],
        2.,
        [0., 0.66],
    );
    match phase {
        "building" => {
            let p = at(17.6 / 30.) * 0.98;
            for k in 0..4 {
                s.block(
                    BATH,
                    [p.x + 3. * k as f32 - 4., p.y + 7., 2., 1.4],
                    y,
                    y + 1.1,
                );
            }
            s.block(OAK, [p.x, p.y, 0.5, 0.5], 0.4, 16.);
            s.beam(OAK, point(p, 16.), point(p + Vec2::new(5., 5.), 18.), 0.25);
            folk(
                s,
                &[
                    (p.x - 3., p.y + 9.),
                    (p.x, p.y + 9.4),
                    (p.x + 4., p.y + 8.),
                    (p.x + 6., p.y + 10.),
                ],
                y,
            );
        }
        "soot" => {
            for i in 0..18 {
                sheep(
                    s,
                    Vec2::new(-46. + 92. * odd(i), 44. + 16. * odd(i + 60)),
                    i,
                );
            }
            folk(s, &[(-10., -10.), (-8., -10.4), (24., -4.)], y);
        }
        "new" => {
            for i in 0..18 {
                sheep(
                    s,
                    Vec2::new(-46. + 92. * odd(i), 44. + 16. * odd(i + 60)),
                    i,
                );
            }
            // They walk up it, and down it, in their best hats. That's all. They've come three days in a coach to do it.
            folk(
                s,
                &[
                    (-10., -10.),
                    (-8., -10.4),
                    (24., -4.),
                    (26., -4.4),
                    (-36., 2.),
                    (-34., 1.),
                    (4., -11.),
                ],
                y,
            );
        }
        _ => {
            for (i, (x, z)) in [(-24., 14.), (-10., 22.), (12., 12.), (30., 20.)]
                .into_iter()
                .enumerate()
            {
                let c = [
                    [196, 72, 62],
                    [72, 122, 162],
                    [222, 186, 82],
                    [122, 152, 92],
                ][i];
                s.block(c, [x, z, 2.4, 1.8], 0.5, 0.7);
                folk(s, &[(x + 0.5, z), (x - 0.6, z + 0.3)], 0.7);
            }
            folk(s, &[(-10., -10.), (-8., -10.4), (24., -4.)], y);
        }
    }
    for i in 0..10 {
        let p = Vec2::new(-90. + 20. * i as f32, 72. + 6. * odd(i));
        tree(s, p, 10. + 5. * odd(i + 3), i);
    }
}

const CHIMNEY_POT: Colour = [196, 132, 92];
