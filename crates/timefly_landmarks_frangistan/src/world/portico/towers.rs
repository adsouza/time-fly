//! Tall things. Two of them were built to annoy the neighbours, one's got a bucket in, and one's a lamp.
use super::*;

/// Modena: a cathedral with lions holding up the porch, and a tower next door, holding a bucket.
pub(super) fn modena(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [222, 210, 188];
    let church = Church {
        look: Look {
            stone: c,
            inside: [172, 112, 86],
            roof: TILE,
            pane: PANE,
            glass: [[196, 206, 208], [212, 198, 160]],
            pointed: false,
            pictures: false,
        },
        west: -32.,
        bay: 7.4,
        bays: 7,
        cross: 0.,
        arm: 0.,
        wing: 0.,
        choir: 1,
        nave: 5.4,
        side: 12.2,
        chevet: 12.2,
        arcade: 9.,
        aisle: 13.4,
        sill: 16.,
        wall: 19.4,
        vault: 19.,
        ridge: 23.4,
        facets: 7,
        chapel: 0.,
        flying: 0,
        gallery: false,
        outer: None,
    };
    church.build(s);
    // A row of little arches all the way round, three at a time, like somebody practising threes.
    if s.near() {
        for e in [-1., 1.] {
            for t in along(58., 16) {
                let z = 12.24 * e;
                s.light(
                    tone(c, -40),
                    Vec3::new(-4. + t, 7.4, z),
                    Vec2::Y * e,
                    [2.5, 3.2],
                    true,
                );
                for dx in [-0.5, 0.5] {
                    s.rod(
                        WHITE,
                        Vec3::new(-4. + t + dx, 7.4, z + 0.12 * e),
                        Vec3::new(-4. + t + dx, 9.6, z + 0.12 * e),
                        0.09,
                    );
                }
            }
        }
    }
    // The front: a wheel of glass that somebody added, and a porch on two lions who were Roman, and got the job later.
    let x = -32.7;
    s.medal(WHITE, Vec3::new(x, 14.6, 0.), Vec2::NEG_X, 3.7);
    s.medal(
        [64, 88, 132],
        Vec3::new(x - 0.06, 14.6, 0.),
        Vec2::NEG_X,
        2.8,
    );
    s.light(DARK, Vec3::new(x, 0.7, 0.), Vec2::NEG_X, [3., 5.4], true);
    for z in [-2.4, 2.4] {
        s.block([186, 142, 122], [x - 3., z, 2.2, 1.1], 0.4, 1.7);
        s.boulder([186, 142, 122], Vec2::new(x - 4.2, z), 1.8, 0.6);
        s.post(WHITE, Vec2::new(x - 3., z), &[(0.28, 1.7), (0.26, 5.4)], 8);
    }
    s.block(WHITE, [x - 1.8, 0., 3.6, 6.], 5.4, 6.);
    s.gabled(WHITE, [x - 1.8, 0., 3.6, 5.6], [9.2, 10.8]);
    s.block(WHITE, [x - 1.6, 0., 3., 5.], 6., 9.2);
    for e in [-1., 1.] {
        s.post(
            tone(c, 8),
            Vec2::new(-32., 7.6 * e),
            &[(0.9, 0.), (0.9, 22.), (1.2, 22.), (1.2, 24.), (0., 27.)],
            8,
        );
    }
    // The tower, and it's called the Little Garland. It's the height of a big one.
    let p = Vec2::new(27., -21.);
    let new = phase == "new";
    let top = if new { 48. } else { 62. };
    s.block(c, [p.x, p.y, 11., 11.], 0., top);
    for k in 1..(if new { 5 } else { 7 }) {
        let y = 9.4 * k as f32;
        s.block(tone(c, 14), [p.x, p.y, 11.7, 11.7], y - 0.5, y + 0.2);
        for v in SIDES {
            for t in [-2., 2.] {
                s.light(
                    DARK,
                    point(p + 5.53 * v + t * v.perp(), y - 7.2),
                    v,
                    [1.2 + 0.2 * k as f32, 4.2],
                    true,
                );
            }
        }
    }
    if new {
        s.ridged(TILE, [p.x, p.y, 12., 12.], top, 3.);
    } else {
        s.block(WHITE, [p.x, p.y, 12.6, 12.6], top - 0.6, top + 1.);
        s.post(c, p, &[(4.4, top), (4.4, top + 6.)], 8);
        s.post(WHITE, p, &[(5., top + 6.), (5., top + 6.9)], 8);
        s.post(
            [196, 188, 172],
            p,
            &[(3.9, top + 6.9), (0.3, top + 22.6)],
            8,
        );
        s.boulder([206, 172, 82], p, top + 22.9, 0.7);
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * i as f32 / 8.);
            s.light(
                DARK,
                point(p + 4.1 * v.rotate(Vec2::from_angle(PI / 8.)), top + 1.),
                v.rotate(Vec2::from_angle(PI / 8.)),
                [1.4, 3.8],
                true,
            );
        }
    }
    if phase == "bucket" {
        // They'd fought a war with Bologna, and this is what they won.
        let q = Vec2::new(-39., 9.);
        s.post(OAK, q, &[(0.42, 0.7), (0.56, 1.5)], 10);
        folk(
            s,
            &[
                (-40.4, 9.4),
                (-39., 10.6),
                (-37.6, 9.8),
                (-38., 7.6),
                (-40.2, 7.8),
                (-41.6, 11.),
                (-36.6, 11.4),
            ],
            0.62,
        );
    }
    folk(
        s,
        &[
            (-42., -4.),
            (-44., -2.6),
            (-20., 18.),
            (-18., 19.),
            (4., 20.),
            (12., 18.),
        ],
        0.62,
    );
}

/// Bologna's two: once there were a hundred. If your tower was taller you'd won, and it didn't matter what.
pub(super) fn bologna(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [176, 108, 78];
    let lean = |s: &mut Site, p: Vec2, half: [f32; 2], h: f32, out: Vec2, n: usize| {
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| k as f32 / n as f32);
            let q = p + out * 0.5 * (a + b);
            let w = 2. * (half[0] + (half[1] - half[0]) * 0.5 * (a + b));
            s.block(
                tone(c, if k % 2 == 0 { 0 } else { 5 }),
                [q.x, q.y, w, w],
                (h * a - 0.3).max(0.),
                h * b,
            );
            for (i, v) in SIDES.into_iter().enumerate() {
                if (i + k) % 3 == 0 && k > 0 {
                    s.light(
                        DARK,
                        point(q + (0.5 * w + 0.02) * v, h * a + 2.),
                        v,
                        [0.6, 1.5],
                        true,
                    );
                }
            }
        }
    };
    let n = s.steps(14, 9, 5);
    let many = phase == "many";
    // The Asinelli's one's got nearly five hundred stairs, and students won't go up it till they've passed.
    let tall = if many { 70. } else { 94. };
    let out = Vec2::new(1.3, 0.6);
    lean(s, Vec2::ZERO, [4.3, 3.2], tall, out, n);
    if many {
        s.block(OAK, [out.x, out.y, 8.6, 8.6], tall - 1., tall + 1.6);
    } else {
        s.block(tone(c, 10), [out.x, out.y, 7.6, 7.6], tall - 1.2, tall);
        for v in SIDES {
            let q = out + 3.7 * v;
            s.merlons(
                c,
                [q - 3.6 * v.perp(), q + 3.6 * v.perp()],
                tall,
                1.8,
                [1., 1.2, 0.5],
            );
        }
        s.post(c, out, &[(1.7, tall), (1.7, tall + 2.6)], 8);
        s.post(
            LEAD,
            out,
            &[(1.9, tall + 2.6), (1.1, tall + 4.), (0., tall + 4.6)],
            8,
        );
        s.rod(DARK, point(out, tall + 4.2), point(out, tall + 6.4), 0.07);
    }
    s.ring([196, 178, 152], Vec2::ZERO, [4.6, 8.6], 0., 5.4);
    // The Garisenda had a sit-down on one side straight away. They took the top off, to stop it going over.
    let g = Vec2::new(17., -9.);
    let short = if many { 60. } else { 48. };
    lean(
        s,
        g,
        [3.75, 3.6],
        short,
        Vec2::new(-1.4, 2.9) * (short / 48.),
        s.steps(10, 7, 4),
    );
    if many {
        // There'd have been one of these on every corner, all pretending not to look at each other.
        for (i, (x, z, h)) in [
            (-34., -22., 52.),
            (36., 22., 44.),
            (-30., 26., 61.),
            (44., -30., 38.),
            (4., -42., 47.),
            (-52., 4., 35.),
        ]
        .into_iter()
        .enumerate()
        {
            lean(
                s,
                Vec2::new(x, z),
                [3.4, 2.9],
                h,
                Vec2::new(0.5 - odd(i), 0.5 - odd(i + 9)),
                s.steps(6, 4, 2),
            );
            s.block(OAK, [x, z, 7., 7.], h - 0.6, h + 1.4);
        }
        // And a bridge, so high up that it was mainly for being seen on.
        s.beam(OAK, Vec3::new(4., 30., -2.), Vec3::new(13., 30., -7.), 0.5);
    }
    if phase == "now" {
        // It's shut. It's got a red wall of boxes round it in case it can't wait ten years.
        s.ring([188, 62, 48], g, [9.4, 10.6], 0., 3.);
        s.beam(
            [72, 92, 112],
            Vec3::new(30., 0.6, 4.),
            point(g + Vec2::new(-1., 4.6), 22.),
            0.35,
        );
        s.beam(
            [72, 92, 112],
            Vec3::new(8., 0.6, 14.),
            point(g + Vec2::new(-3., 5.4), 22.),
            0.35,
        );
    }
    s.block(FLAGS, [4., 2., 116., 96.], 0., 0.63);
    let crowd: Vec<_> = (0..12)
        .map(|i| (-24. + 44. * odd(i), 14. + 16. * odd(i + 30)))
        .collect();
    folk(s, &crowd, 0.65);
}

/// The Lanterna, at Genoa: one square tower standing on another square tower's head, on a rock, with a light on.
pub(super) fn lanterna(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = if phase == "first" {
        [156, 146, 132]
    } else {
        [206, 196, 176]
    };
    let rock: Colour = [132, 122, 110];
    // They dug nearly all the rock away for building the harbour, and they stopped when they got to this bit.
    let n = 14;
    let ring = |r: f32, k: usize| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                Vec2::from_angle(TAU * (i as f32 + 0.37) / n as f32)
                    * r
                    * (0.86 + 0.26 * odd(i + k))
            })
            .collect()
    };
    s.crag(
        &[rock, tone(rock, 10), tone(rock, -8), [122, 132, 92]],
        &[
            (ring(46., 0), -8.),
            (ring(42., 1), 12.),
            (ring(35., 2), 28.),
            (ring(30., 3), 34.),
        ],
        6.,
        0.07,
    );
    let foot = 33.;
    s.block(tone(c, -12), [0., 0., 34., 34.], 26., foot + 1.4);
    let first = phase == "first";
    let [a, b] = if first { [22., 38.] } else { [40., 68.] };
    let stage = |s: &mut Site, half: f32, lo: f32, hi: f32| {
        s.block(c, [0., 0., 2. * half, 2. * half], lo, hi);
        s.block(
            tone(c, 10),
            [0., 0., 2. * half + 1.6, 2. * half + 1.6],
            hi - 1.,
            hi,
        );
        for v in SIDES {
            let q = (half + 0.6) * v;
            let w = (half + 0.6) * v.perp();
            s.merlons(tone(c, 6), [q - w, q + w], hi, 1.9, [1.1, 1.3, 0.5]);
            for k in 0..3 {
                s.light(
                    DARK,
                    point((half + 0.02) * v, lo + 5. + (hi - lo - 8.) * k as f32 / 3.),
                    v,
                    [0.7, 1.7],
                    false,
                );
            }
        }
    };
    stage(s, 4.6, foot, foot + a);
    stage(s, 3.6, foot + a, foot + b);
    let y = foot + b;
    if first {
        // It was a bonfire, up there, made of heather. Somebody had to carry it up.
        s.post(DARK, Vec2::ZERO, &[(1.2, y), (1.7, y + 1.4)], 8);
        s.boulder([232, 142, 52], Vec2::ZERO, y + 1.6, 1.3);
        s.boulder([244, 204, 92], Vec2::ZERO, y + 2.7, 0.8);
    } else {
        s.post([232, 226, 212], Vec2::ZERO, &[(1.7, y), (1.7, y + 3.)], 12);
        s.post(
            [214, 226, 224],
            Vec2::ZERO,
            &[(1.5, y + 3.), (1.5, y + 6.)],
            12,
        );
        for i in 0..6 {
            let v = 1.56 * Vec2::from_angle(TAU * i as f32 / 6.);
            s.rod(LEAD, point(v, y + 3.), point(v, y + 6.), 0.07);
        }
        s.post(
            LEAD,
            Vec2::ZERO,
            &[(1.9, y + 6.), (1.2, y + 7.4), (0., y + 8.)],
            12,
        );
        // The city's flag, painted straight on, because a real one kept going to Corsica.
        for v in SIDES {
            s.panel_at(v, 4.64, foot + 24.);
        }
        s.walling(
            tone(c, -10),
            [Vec2::new(17., -17.), Vec2::new(17., 17.)],
            1.2,
            [foot, foot + 3.4],
        );
        s.walling(
            tone(c, -10),
            [Vec2::new(-17., -17.), Vec2::new(-17., 17.)],
            1.2,
            [foot, foot + 3.4],
        );
    }
    folk(
        s,
        &[(12., 8.), (13., 9.4), (-10., 11.), (9., -12.)],
        foot + 1.42,
    );
}

trait Shield {
    fn panel_at(&mut self, out: Vec2, half: f32, y: f32);
}

impl Shield for Site<'_> {
    /// A white shield with a red cross on it, on the wall that faces `out`.
    fn panel_at(&mut self, out: Vec2, half: f32, y: f32) {
        let q = half * out;
        self.light([236, 232, 222], point(q, y), out, [3.6, 4.8], false);
        self.light(
            [192, 48, 44],
            point(q + 0.03 * out, y),
            out,
            [0.8, 4.8],
            false,
        );
        self.light(
            [192, 48, 44],
            point(q + 0.03 * out, y + 2.2),
            out,
            [3.6, 0.8],
            false,
        );
    }
}
