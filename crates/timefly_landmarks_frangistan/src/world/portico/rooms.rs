//! Places where the point's inside, or underneath, or round the edge of the grass.
use super::*;

/// The Scrovegni chapel, Padua: a plain brick shed, and the inside of it's the sky.
pub(super) fn scrovegni(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block(TURF, [0., 0., 92., 62.], 0., y - 0.01);
    // It's in what's left of a Roman arena, so the garden's wall's an oval and used to have lions behind it.
    let old: Colour = [186, 168, 142];
    let n = s.steps(40, 26, 14);
    let at = |i: usize| Vec2::from_angle(TAU * i as f32 / n as f32) * Vec2::new(43., 29.);
    for i in 0..n {
        if (i * 40 / n) % 7 != 3 {
            s.walling(
                tone(old, (12. * odd(i)) as i32),
                [at(i), at(i + 1)],
                1.6,
                [0., 2.6 + 2.6 * odd(i + 8)],
            );
        }
    }
    let [x0, x1, w] = [-14., 8., 10.];
    let hi = 13.6;
    // Hollow, so you can look in, because otherwise there's nothing to write home about at all.
    let blue: Colour = [48, 78, 146];
    for e in [-1., 1.] {
        s.walling(
            BRICK,
            [Vec2::new(x0, 0.5 * e * w), Vec2::new(x1, 0.5 * e * w)],
            0.9,
            [0., hi],
        );
        s.walling(
            blue,
            [
                Vec2::new(x0 + 0.5, e * (0.5 * w - 0.55)),
                Vec2::new(x1, e * (0.5 * w - 0.55)),
            ],
            0.2,
            [y, hi - 0.2],
        );
        for t in along(20., 7) {
            s.block(
                tone(BRICK, 10),
                [x0 + 11. + t, e * (0.5 * w + 0.6), 0.6, 0.4],
                0.,
                hi,
            );
        }
        if s.near() {
            // The whole story, in rows, like a comic. Everybody in it looks as if they've just heard.
            for row in 0..3 {
                for (k, t) in along(20., 6).enumerate() {
                    let c = [
                        [196, 142, 92],
                        [172, 82, 72],
                        [206, 188, 142],
                        [102, 132, 98],
                        [186, 112, 132],
                    ][(k * 2 + row) % 5];
                    let z = e * (0.5 * w - 0.67);
                    s.light(
                        c,
                        Vec3::new(x0 + 11. + t, 3.4 + 2.7 * row as f32, z),
                        Vec2::Y * -e,
                        [2.7, 2.1],
                        false,
                    );
                }
            }
        }
    }
    for z in along(w, 6) {
        if z.abs() > 1.6 {
            s.block(BRICK, [x0, z, 0.9, w / 6. + 0.04], 0., hi);
        }
    }
    s.block(BRICK, [x0, 0., 0.9, 3.4], 5., hi);
    s.light(
        PANE,
        Vec3::new(x0 - 0.47, 7., 0.),
        Vec2::NEG_X,
        [2.4, 4.6],
        true,
    );
    s.gable(BRICK, [x0, 0., 0.9, w + 0.8], hi, 3.8);
    s.ridged(TILE, [0.5 * (x0 + x1), 0., x1 - x0 + 0.6, w + 1.6], hi, 4.);
    s.block(
        [196, 176, 152],
        [0.5 * (x0 + x1), 0., x1 - x0, w - 1.],
        0.,
        y,
    );
    let end = [
        (x1, -2.8),
        (x1 + 4.5, -2.8),
        (x1 + 7., -1.4),
        (x1 + 7., 1.4),
        (x1 + 4.5, 2.8),
        (x1, 2.8),
    ]
    .map(Vec2::from);
    s.polygon(BRICK, &end, 0., 11.);
    s.polygon(
        TILE,
        &end.map(|p| (p - Vec2::new(x1 + 3., 0.)) * 1.12 + Vec2::new(x1 + 3., 0.)),
        11.,
        11.6,
    );
    s.block(BRICK, [x1 + 3., 4.4, 3.4, 3.4], 0., 17.);
    s.ridged(TILE, [x1 + 3., 4.4, 4.2, 4.2], 17., 1.8);
    match phase {
        "now" => {
            // You have to sit in the glass box first, for a quarter of an hour, and dry.
            let glass: Colour = [146, 178, 182];
            s.block(glass, [-6., 12., 18., 5.], y, 4.);
            s.block(DARK, [-6., 12., 18.6, 5.6], 4., 4.3);
            for t in along(18., 7) {
                s.rod(
                    DARK,
                    Vec3::new(-6. + t, y, 14.54),
                    Vec3::new(-6. + t, 4., 14.54),
                    0.06,
                );
            }
            folk(s, &[(6., 14.), (7.2, 14.4), (8.4, 14.), (9.6, 14.5)], y);
        }
        _ => {
            // The palace, that it was only the chapel for. It got sold for the bricks.
            for (plan, hi) in [([-4., -17., 38., 11.], 14.), ([-28., -10., 11., 24.], 12.)] {
                house(s, tone(BRICK, 12), plan, hi, 3., &[2., 8.]);
            }
            folk(s, &[(-18., 1.), (-19.4, 2.), (-20., -1.), (-22., 1.6)], y);
            if phase == "building" {
                for z in [6.2, 7.6] {
                    for t in along(20., 5) {
                        s.rod(
                            OAK,
                            Vec3::new(-3. + t, y, z),
                            Vec3::new(-3. + t, 14.6, z),
                            0.1,
                        );
                    }
                }
                for h in [4.6, 9., 13.] {
                    s.block(OAK, [-3., 6.9, 21., 1.6], h, h + 0.14);
                }
                folk(s, &[(-6., 6.9), (2., 6.9)], 9.14);
            }
        }
    }
    for i in 0..9 {
        let v = Vec2::from_angle(0.7 * i as f32 + 0.3) * Vec2::new(34., 22.);
        if v.y > -5. || phase == "now" {
            tree(s, v, 7. + 3. * odd(i), i);
        }
    }
}

/// Padua's garden, the oldest one that's still where it was put: a square in a circle, for finding out what makes you better.
pub(super) fn garden(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let r = 42.;
    let y = 0.64;
    s.block(TURF, [0., 0., 104., 104.], 0., 0.62);
    s.post(
        [204, 190, 160],
        Vec2::ZERO,
        &[(r, 0.), (r, y + 0.03)],
        s.steps(48, 30, 16),
    );
    let n = s.steps(48, 30, 16);
    for i in 0..n {
        let a = TAU * (i as f32 + 0.5) / n as f32;
        // Four ways in. The wall's for thieves. People came in the night, with bags, for the leaves.
        if (a * 4. / TAU).fract().min(1. - (a * 4. / TAU).fract()) < 0.045
            || phase == "new" && i % 2 == 0
        {
            continue;
        }
        let [p, q] = [i, i + 1].map(|k| (r + 0.6) * Vec2::from_angle(TAU * k as f32 / n as f32));
        s.walling([206, 188, 158], [p, q], 0.7, [0., 3.4]);
        if phase != "new" {
            s.walling(WHITE, [p, q], 0.9, [3.4, 3.7]);
        }
    }
    if phase != "new" {
        for v in SIDES {
            for e in [-2.6, 2.6] {
                let p = (r + 0.6) * v + e * v.perp();
                s.block(WHITE, [p.x, p.y, 1.1, 1.1], 0., 4.8);
                s.post([112, 132, 92], p, &[(0.5, 4.8), (0.2, 6.2), (0., 6.6)], 6);
            }
        }
    }
    // Hundreds of little beds, each with a kerb, and each with one thing in it, being itself.
    let half = 24.;
    for e in [-1., 1.] {
        for f in [-1., 1.] {
            let k = s.steps(5, 4, 2);
            for i in 0..k {
                for j in 0..k {
                    let w = (half - 3.) / k as f32;
                    let p = Vec2::new(
                        e * (3. + w * (i as f32 + 0.5)),
                        f * (3. + w * (j as f32 + 0.5)),
                    );
                    let seed = i * 7 + j * 3 + (e + 1.) as usize * 11 + (f + 1.) as usize * 17;
                    s.block(WHITE, [p.x, p.y, w - 0.8, w - 0.8], 0.4, y + 0.26);
                    s.block([98, 78, 58], [p.x, p.y, w - 1.2, w - 1.2], 0.4, y + 0.32);
                    let c = [
                        [92, 132, 72],
                        [142, 158, 92],
                        [122, 92, 142],
                        [214, 196, 92],
                        [196, 102, 112],
                        [72, 112, 82],
                    ][seed % 6];
                    for m in 0..s.steps(3, 1, 1) {
                        let q = p + Vec2::from_angle(2.1 * m as f32 + seed as f32) * 0.24 * w;
                        s.boulder(
                            c,
                            q,
                            y + 0.5 + 0.4 * odd(seed + m),
                            0.3 + 0.5 * odd(seed + m + 4),
                        );
                    }
                }
            }
        }
    }
    s.ring(WHITE, Vec2::ZERO, [1.7, 2.2], 0., y + 0.7);
    s.post(POND, Vec2::ZERO, &[(1.7, 0.), (1.7, y + 0.5)], 16);
    s.post(
        [214, 226, 230],
        Vec2::ZERO,
        &[(0.1, y + 0.5), (0.24, y + 2.6), (0., y + 3.)],
        6,
    );
    if phase != "new" {
        // The palm. It was already two hundred when Goethe came and looked at it, and had an idea about every leaf there is.
        let p = Vec2::new(-30., -14.);
        let glass: Colour = [172, 200, 200];
        for i in 0..5 {
            let v = Vec2::from_angle(TAU * i as f32 / 5. + 0.4) * 0.8;
            s.beam(
                [112, 92, 66],
                point(p + v * 0.4, y),
                point(p + v * 2.4, y + 7. + odd(i)),
                0.16,
            );
            for j in 0..6 {
                let u = Vec2::from_angle(TAU * j as f32 / 6. + i as f32) * 1.5;
                s.beam(
                    [92, 132, 72],
                    point(p + v * 2.4, y + 7. + odd(i)),
                    point(p + v * 2.4 + u, y + 7.4 + odd(i)),
                    0.08,
                );
            }
        }
        for i in 0..8 {
            let [a, b] = [i, i + 1].map(|k| p + 4.6 * Vec2::from_angle(TAU * k as f32 / 8.));
            s.rod(WHITE, point(a, y), point(a, y + 9.), 0.12);
            s.rod(WHITE, point(a, y + 9.), point(b, y + 9.), 0.12);
            s.rod(WHITE, point(a, y + 9.), point(p, y + 11.), 0.12);
            s.rod(WHITE, point(a, y + 4.5), point(b, y + 4.5), 0.08);
            s.walling(glass, [a, b], 0.1, [y, y + 1.2]);
        }
    }
    if phase == "now" {
        // And a new one, a hundred metres long, that's four sorts of weather in a row.
        s.block([152, 186, 186], [-3., 48., 78., 7.], y, 9.);
        for i in 0..14 {
            let x = -42. + 6. * i as f32;
            s.beam(WHITE, Vec3::new(x, y, 51.7), Vec3::new(x, 9.2, 51.7), 0.12);
            s.beam(
                WHITE,
                Vec3::new(x, 9.2, 51.7),
                Vec3::new(x, 9.2, 44.3),
                0.12,
            );
        }
    }
    folk(
        s,
        &[
            (1., 12.),
            (-1., 13.),
            (14., 1.),
            (15.4, 0.),
            (-26., -16.),
            (-25., -13.),
            (0., -31.),
            (1.4, -32.),
        ],
        y + 0.04,
    );
    for i in 0..12 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.4) / 12.) * (47. + 3. * odd(i));
        if v.y < 40. {
            tree(s, v, 9. + 5. * odd(i + 2), i);
        }
    }
}

/// Santa Maria delle Grazie, Milan. The dinner's in the low bit at the side.
pub(super) fn grazie(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [172, 100, 74];
    let y = 0.64;
    s.block(FLAGS, [0., 0., 104., 74.], 0., y);
    // One man did the front end, long and plain. Then the duke changed his mind, and it goes off like a firework.
    s.block(c, [-20., 0., 40., 30.], 0., 9.);
    s.ridged(TILE, [-20., 0., 40.6, 31.], 9., 9.);
    s.gable(c, [-39.8, 0., 0.9, 30.], 8.8, 9.2);
    s.medal(WHITE, Vec3::new(-40.3, 11.6, 0.), Vec2::NEG_X, 1.7);
    s.medal(DARK, Vec3::new(-40.34, 11.6, 0.), Vec2::NEG_X, 1.4);
    s.light(
        WHITE,
        Vec3::new(-40.05, y, 0.),
        Vec2::NEG_X,
        [4., 6.4],
        true,
    );
    s.light(OAK, Vec3::new(-40.1, y, 0.), Vec2::NEG_X, [2.6, 5.2], true);
    for z in [-9.6, -4.9, 4.9, 9.6] {
        s.block(tone(c, 10), [-40.2, z, 0.8, 0.8], 0., 13.);
        s.light(
            DARK,
            Vec3::new(-40.06, 4.4, 1.24 * z),
            Vec2::NEG_X,
            [1.1, 3.4],
            true,
        );
    }
    if phase != "new" {
        let box_: Colour = tone(c, 6);
        s.block(box_, [12., 0., 25., 25.], 0., 17.);
        for y in [5.4, 10.8, 16.4] {
            s.block(WHITE, [12., 0., 25.6, 25.6], y, y + 0.6);
        }
        let n = s.steps(16, 12, 7);
        for (p, r) in [
            (Vec2::new(12., 12.5), 8.4),
            (Vec2::new(12., -12.5), 8.4),
            (Vec2::new(27., 0.), 8.),
        ] {
            s.post(box_, p, &[(r, 0.), (r, 14.6)], n);
            for y in [5.4, 10.8, 14.2] {
                s.post(WHITE, p, &[(r + 0.35, y), (r + 0.35, y + 0.5)], n);
            }
            s.post(TILE, p, &[(r + 0.4, 14.7), (0., 18.6)], n);
        }
        // Round and round on top, sixteen sides, with a balcony for nobody.
        s.post(box_, Vec2::new(12., 0.), &[(12., 17.), (12., 26.)], 16);
        s.post(WHITE, Vec2::new(12., 0.), &[(12.5, 22.), (12.5, 22.5)], 16);
        s.post(TILE, Vec2::new(12., 0.), &[(12.7, 26.), (3., 32.)], 16);
        s.post(WHITE, Vec2::new(12., 0.), &[(1.9, 31.6), (1.9, 35.)], 8);
        s.post(TILE, Vec2::new(12., 0.), &[(2.4, 35.), (0., 37.)], 8);
        if s.near() {
            for i in 0..16 {
                let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 16.);
                for dx in [-1., 1.] {
                    let q = Vec2::new(12., 0.) + 12.2 * v + dx * v.perp();
                    s.rod(WHITE, point(q, 22.5), point(q, 25.6), 0.12);
                }
                s.light(
                    DARK,
                    point(Vec2::new(12., 0.) + 11.8 * v, 18.),
                    v,
                    [1.7, 3.],
                    true,
                );
            }
        }
    }
    // The dining room. It's got a door in it that somebody cut through the painting's feet.
    let [x, z, l, w] = [-22., 26., 36., 9.6];
    let wall: Colour = [206, 178, 142];
    let bombed = phase == "bombed";
    if bombed {
        // It all fell down but two walls. One was the one with the dinner on, behind a heap of sandbags.
        s.walling(
            wall,
            [
                Vec2::new(x - 0.5 * l, z - 0.5 * w),
                Vec2::new(x - 0.5 * l, z + 0.5 * w),
            ],
            0.9,
            [0., 10.],
        );
        s.walling(
            wall,
            [
                Vec2::new(x + 0.5 * l, z - 0.5 * w),
                Vec2::new(x + 0.5 * l, z + 0.5 * w),
            ],
            0.9,
            [0., 10.],
        );
        for i in 0..7 {
            s.block(
                [186, 168, 128],
                [
                    x - 0.5 * l + 0.9,
                    z,
                    0.9 - 0.04 * i as f32,
                    w - 1. - 0.5 * i as f32,
                ],
                0.8 * i as f32 + 0.4,
                0.8 * i as f32 + 1.24,
            );
        }
        for i in 0..s.steps(60, 34, 14) {
            let p = Vec2::new(x - 0.4 * l + 0.86 * l * odd(i), z - 5.6 + 11. * odd(i + 80));
            s.boulder(
                tone(wall, (30. * odd(i + 5)) as i32 - 34),
                p,
                0.5,
                0.6 + 1.1 * odd(i + 20),
            );
        }
        s.beam(
            OAK,
            Vec3::new(x - 8., 0.6, z + 4.),
            Vec3::new(x - 2., 6., z - 2.),
            0.24,
        );
        s.beam(
            OAK,
            Vec3::new(x + 4., 0.6, z - 5.),
            Vec3::new(x + 9., 5., z + 3.),
            0.24,
        );
    } else {
        house(s, wall, [x, z, l, w], 9., 3., &[4.4]);
    }
    if phase != "new" {
        // A square yard with frogs in it.
        s.block(TURF, [26., 27., 19., 13.], 0.4, y + 0.04);
        s.ring(WHITE, Vec2::new(26., 27.), [2., 2.5], 0., y + 0.6);
        s.post(POND, Vec2::new(26., 27.), &[(2., 0.), (2., y + 0.4)], 12);
        for [a, b] in [
            [(15., 19.), (37., 19.)],
            [(15., 35.), (37., 35.)],
            [(15., 19.), (15., 35.)],
            [(37., 19.), (37., 35.)],
        ]
        .map(|q| q.map(Vec2::from))
        {
            for t in along(1., 6) {
                let p = a.lerp(b, t + 0.5);
                s.post(WHITE, p, &[(0.2, y), (0.18, 3.8)], 6);
            }
            s.walling(c, [a, b], 0.7, [3.8, 5.2]);
        }
    }
    let crowd: &[(f32, f32)] = if bombed {
        &[(-44., 22.), (-45., 24.), (-20., 34.)]
    } else {
        &[
            (-46., 0.),
            (-47., 1.4),
            (-44., 20.),
            (-45., 21.4),
            (-46., 23.),
            (-44.6, 24.),
            (10., -30.),
        ]
    };
    folk(s, crowd, y);
}

/// Crespi d'Adda: Mr Crespi built everybody a house, and a church, and a bath, and in the end a grave.
pub(super) fn crespi(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block(TURF, [0., 0., 206., 136.], 0., 0.62);
    let first = phase == "new";
    let trim: Colour = [206, 122, 82];
    // The mill: sheds with sawteeth on, and stars made of brick, because he wanted it to be nice.
    for i in 0..9 {
        let x = -88. + 11. * i as f32;
        if first && i > 4 {
            break;
        }
        s.block([216, 186, 142], [x, -44., 10.8, 40.], 0., 6.4);
        s.ridged(TILE, [x, -44., 10.8, 40.4], 6.4, 2.8);
        s.block(trim, [x, -23.8, 11., 0.5], 5.6, 6.4);
        s.gable([216, 186, 142], [x, -23.9, 10.8, 0.6], 6.4, 2.8);
        s.light(PANE, Vec3::new(x, 1.4, -23.66), Vec2::Y, [4., 3.8], true);
    }
    for (x, h) in [(-24., 52.), (-14., 46.)] {
        if first && x > -20. {
            continue;
        }
        let p = Vec2::new(if first { -28. } else { x + 40. }, -44.);
        s.block([206, 166, 122], [p.x, p.y, 5.4, 5.4], 0., 8.);
        s.post(
            trim,
            p,
            &[(2.1, 8.), (1.3, h), (1.7, h + 0.4), (1.7, h + 1.6)],
            8,
        );
    }
    s.block([152, 144, 128], [0., -17., 204., 7.], 0., y + 0.03);
    // Every family's got half of one of these, and a garden, all the way down, and nobody had been asked what they'd like.
    let rows = if first { 1 } else { 3 };
    for r in 0..rows {
        let z = 1. + 21. * r as f32;
        for i in 0..(if first { 5 } else { 8 }) {
            let x = -72. + 21. * i as f32;
            house(
                s,
                [[222, 196, 152], [214, 178, 136], [226, 206, 170]][(i + r) % 3],
                [x, z, 11., 8.6],
                6.4,
                2.4,
                &[1.4, 4.],
            );
            s.block([104, 84, 62], [x + 8.4, z, 3.4, 7.], 0., y + 0.1);
            if s.near() {
                for k in 0..5 {
                    s.boulder(
                        [98, 138, 74],
                        Vec2::new(x + 8.4, z - 2.8 + 1.4 * k as f32),
                        y + 0.3,
                        0.42,
                    );
                }
            }
            s.walling(
                OAK,
                [Vec2::new(x - 7.4, z + 6.), Vec2::new(x + 11., z + 6.)],
                0.14,
                [0., y + 0.9],
            );
        }
        s.block([176, 164, 140], [0., z + 9.6, 200., 3.6], 0., y + 0.03);
    }
    if !first {
        // The church is a copy of the one where he came from, because his mum liked it.
        let p = Vec2::new(-92., 8.);
        s.block([232, 210, 170], [p.x, p.y, 13., 13.], 0., 11.);
        for v in SIDES {
            let q = p + 7.6 * v;
            s.post([232, 210, 170], q, &[(3.6, 0.), (3.6, 8.)], 12);
            s.post(TILE, q, &[(3.8, 8.), (0., 10.)], 12);
        }
        s.post(WHITE, p, &[(6.6, 11.), (6.6, 17.)], 8);
        s.post(TILE, p, &[(7., 17.), (1.4, 21.)], 8);
        s.post(WHITE, p, &[(1.2, 20.6), (1.2, 23.4), (0., 25.)], 8);
        // His castle. It's very hard to be modest in one of these.
        let q = Vec2::new(-90., -12. + 44.);
        s.block([176, 162, 142], [q.x, q.y, 18., 15.], 0., 14.);
        glaze(
            s,
            Some(trim),
            [q.x, q.y, 18., 15.],
            &[2., 8.],
            [1.6, 3., 4.4],
        );
        s.block([176, 162, 142], [q.x + 6., q.y - 5., 6.4, 6.4], 0., 28.);
        for (c, [w, d], hi) in [
            (q, [9., 7.5], 14.),
            (q + Vec2::new(6., -5.), [3.2, 3.2], 28.),
        ] {
            for v in SIDES {
                let e = c + v * Vec2::new(w, d);
                let u = v.perp() * Vec2::new(w, d);
                s.merlons([176, 162, 142], [e - u, e + u], hi, 2., [1.1, 1.4, 0.6]);
            }
        }
        // And at the end of the road he's got a big pointy one, and they've each got a small cross, all the same.
        let t = Vec2::new(94., 2.);
        s.ring([172, 160, 142], t, [0., 7.], 0., 1.6);
        s.block([172, 160, 142], [t.x, t.y, 9., 9.], 0., 4.);
        for k in 0..5 {
            let w = 7.6 - 1.4 * k as f32;
            s.block(
                tone([172, 160, 142], 4 * k),
                [t.x, t.y, w, w],
                4. + 2.8 * k as f32,
                6.8 + 2.8 * k as f32,
            );
        }
        if s.near() {
            for i in 0..30 {
                let q = Vec2::new(86. + 3. * (i % 6) as f32, 16. + 3.4 * (i / 6) as f32);
                s.block(WHITE, [q.x, q.y, 0.2, 0.2], 0.4, y + 0.9);
                s.block(WHITE, [q.x, q.y, 0.2, 0.6], y + 0.5, y + 0.66);
            }
        }
    }
    let crowd: Vec<_> = (0..if phase == "now" { 6 } else { 18 })
        .map(|i| (-70. + 90. * odd(i), -19. + 4. * odd(i + 44)))
        .collect();
    folk(s, &crowd, y + 0.04);
    for i in 0..18 {
        tree(
            s,
            Vec2::new(-80. + 9.4 * i as f32, -11.4),
            7. + 2. * odd(i),
            i,
        );
    }
}

/// Talponia, Ivrea: flats for people who made typewriters. The name means Moleville. The grass is the roof of next door.
pub(super) fn talponia(s: &mut Site) {
    let r = 70.;
    let half = [92., 84.];
    // A bank bent in a half ring, with the windows on the inside of the bend, looking at a small wood.
    let high = |p: Vec2| {
        let d = p.length();
        let behind = p.y < 26.;
        let edge = if behind {
            1.
        } else {
            ((40. - p.y) / 14.).clamp(0., 1.)
        };
        let bank = if d > r + 1.2 { 7.2 * edge } else { 0.7 };
        let hill = 6.4 * (1. - (p - Vec2::new(0., 12.)).length() / 40.).max(0.);
        bank.max(0.7 + hill)
    };
    let turf: Colour = [104, 142, 72];
    let n = s.steps(48, 30, 16);
    let v = |i: f32| {
        let a = PI + PI * i / n as f32;
        Vec2::new(a.cos(), a.sin())
    };
    s.land(
        half.into(),
        [s.steps(96, 60, 32), s.steps(88, 56, 30)],
        high,
        |p, _| {
            let d = p.length();
            // The land stops where the flats are, so that they can have it.
            if d > r - 1.5 && d < r + 15. && p.y < 6. {
                return None;
            }
            Some(tone(
                turf,
                (14. * odd((p.x * 3.) as i32 as usize % 97)) as i32 - 7,
            ))
        },
    );
    let glass: Colour = [112, 142, 152];
    for i in 0..n {
        let [a, b] = [v(i as f32), v(i as f32 + 1.)];
        let slab = |s: &mut Site, c: Colour, r0: f32, r1: f32, lo: f32, hi: f32| {
            s.polygon(c, &[a * r0, a * r1, b * r1, b * r0], lo, hi)
        };
        slab(s, glass, r, r + 14., 0., 6.4);
        slab(s, [196, 190, 176], r - 0.9, r + 14.4, 3.3, 3.7);
        slab(s, [196, 190, 176], r - 0.9, r + 14.4, 6.4, 6.9);
        // The roof's paved. You can walk about on eighty-five families and they won't know unless you jump.
        slab(s, [176, 158, 136], r - 0.4, r + 14.4, 6.8, 7.2);
        s.walling(glass, [a * (r - 0.7), b * (r - 0.7)], 0.1, [7.2, 8.2]);
        if s.near() {
            s.rod(
                DARK,
                point(a * (r - 0.1), 0.6),
                point(a * (r - 0.1), 6.4),
                0.09,
            );
            if i % 6 == 3 {
                let q = 0.5 * (a + b) * (r + 9.);
                s.post([214, 226, 226], q, &[(1.1, 7.1), (1.1, 7.8), (0., 8.5)], 10);
            }
        }
    }
    folk(
        s,
        &[(0., -76.), (1.4, -77.), (-54., -54.), (56., -51.)],
        7.22,
    );
    folk(s, &[(-20., -62.), (22., -60.)], 0.72);
    for i in 0..16 {
        let p =
            Vec2::new(0., 12.) + Vec2::from_angle(2.4 * i as f32) * (4. + 7.4 * (i as f32).sqrt());
        let lo = high(p);
        s.post([96, 78, 60], p, &[(0.26, lo - 0.6), (0.2, lo + 3.)], 5);
        s.boulder([82, 122, 64], p, lo + 5.2, 2.6 + odd(i));
    }
}
