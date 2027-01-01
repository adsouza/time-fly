//! Three mills, and what the people who owned them thought everybody ought to do on their day off. And a farm.
use super::*;

/// Salts Mill: the biggest room in the world, for making llamas' cousins into frocks.
pub(super) fn salts(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let black = phase == "black";
    let c = if black { [92, 84, 74] } else { HONEY };
    let y = 0.64;
    s.block([164, 154, 134], [0., 14., 176., 64.], 0., y);
    let hi = shed(s, c, [0., 0., 166., 18.], y, [6., 3.7], 3.4);
    // Two towers in the front with lids like an Italian house, because he'd seen a picture of one.
    for x in [-22., 22.] {
        s.block(c, [x, 1., 10., 21.], 0., hi + 3.4);
        s.block(tone(c, 12), [x, 1., 11.4, 22.4], hi + 3., hi + 3.8);
        for dx in [-3., 3.] {
            s.block(c, [x + dx, 8.4, 3.4, 3.4], hi + 3.6, hi + 9.4);
            s.ridged(SLATE, [x + dx, 8.4, 4.4, 4.4], hi + 9.4, 1.6);
            s.light(
                DARK,
                Vec3::new(x + dx, hi + 5., 10.13),
                Vec2::Y,
                [1.1, 3.],
                true,
            );
        }
        for k in 0..5 {
            for dx in [-2.4, 2.4] {
                s.light(
                    [96, 112, 122],
                    Vec3::new(x + dx, y + 1.2 + 4.2 * k as f32, 11.54),
                    Vec2::Y,
                    [1.5, 2.8],
                    true,
                );
            }
        }
    }
    for h in [8., hi - 0.4] {
        s.block(tone(c, 14), [0., 0., 166.8, 18.8], h, h + 0.4);
    }
    // The other bit goes out of the back, down to the river, so from the sky it's a letter T. Not for Titus. He says.
    shed(s, c, [0., -52., 20., 86.], y, [5., 3.7], 3.2);
    for i in 0..5 {
        for e in [-1., 1.] {
            shed(
                s,
                c,
                [e * (24. + 11. * i as f32), -42., 10.6, 60.],
                y,
                [1., 4.2],
                2.6,
            );
        }
    }
    // The chimney's sixty-eight metres of somebody not wanting to look at a chimney. It had a crown on, once.
    let p = Vec2::new(-46., 26.);
    s.block(c, [p.x, p.y, 8., 8.], 0., 9.);
    for k in 0..s.steps(6, 4, 2) {
        let n = s.steps(6, 4, 2) as f32;
        let w = |t: f32| 6.2 - 2.4 * t;
        let [a, b] = [k as f32 / n, (k + 1) as f32 / n];
        s.block(
            c,
            [p.x, p.y, w(0.5 * (a + b)), w(0.5 * (a + b))],
            9. + 59. * a,
            9. + 59. * b,
        );
    }
    s.block(tone(c, 10), [p.x, p.y, 5., 5.], 66.4, 68.);
    if phase == "new" {
        s.block(tone(c, 14), [p.x, p.y, 5.4, 5.4], 67.8, 72.);
        for (dx, dz) in [(-2., -2.), (2., -2.), (-2., 2.), (2., 2.)] {
            s.block(tone(c, 18), [p.x + dx, p.y + dz, 1., 1.], 71.8, 74.);
        }
    }
    if phase != "now" {
        smoke(s, p, 74., 4.);
    }
    // Everybody, coming out for the party, or going in for the rest of their lives, or coming to look at a picture of a dog.
    let n = if phase == "new" { 44 } else { 18 };
    let crowd: Vec<_> = (0..n)
        .map(|i| (-34. + 72. * odd(i), 16. + 18. * odd(i + 60)))
        .collect();
    folk(s, &crowd, y);
    if phase == "new" {
        for i in 0..14 {
            let x = -68. + 10.4 * i as f32;
            s.rod(
                OAK,
                Vec3::new(x, hi + 2., 9.),
                Vec3::new(x, hi + 7., 9.),
                0.07,
            );
            s.block(
                [[186, 52, 46], [58, 82, 142], [232, 226, 206]][i % 3],
                [x + 1., 9., 1.9, 0.08],
                hi + 5.4,
                hi + 6.8,
            );
        }
    }
    if phase == "now" {
        for i in 0..8 {
            tree(s, Vec2::new(6. + 10. * i as f32, 40.), 8. + 3. * odd(i), i);
        }
    }
}

/// Cromford: the first place where the machine never got tired, so nobody else was allowed to.
pub(super) fn cromford(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let y = 0.64;
    s.block([148, 138, 120], [0., 0., 92., 66.], 0., y);
    // It isn't got any windows on the road side, low down. That's in case anybody came with a hammer.
    let lost = phase == "now";
    let floors = if lost { 3. } else { 5. };
    let first = phase == "new";
    let hi = shed(
        s,
        GRIT,
        [
            if first { -14. } else { -8. },
            20.,
            if first { 30. } else { 44. },
            9.,
        ],
        y,
        [floors, 2.9],
        if lost { 1.6 } else { 3. },
    );
    if !lost {
        s.block(OAK, [-8., 20., 2.4, 2.4], hi + 2., hi + 4.6);
        s.post(
            LEAD,
            Vec2::new(-8., 20.),
            &[(1.8, hi + 4.6), (0., hi + 6.)],
            8,
        );
        s.boulder(GOLD, Vec2::new(-8., 20.), hi + 3.4, 0.5);
    }
    // The water. It comes from a drain in a lead mine, so it's warm, so it doesn't freeze, so nobody gets the day off.
    let channel = |s: &mut Site, a: Vec2, b: Vec2, lo: f32| {
        s.walling(GRIT, [a, b], 2.8, [0., lo]);
        s.walling([92, 122, 128], [a, b], 1.6, [lo - 0.2, lo + 0.06]);
        let v = 1.1 * (b - a).perp().normalize();
        for v in [v, -v] {
            s.walling(tone(GRIT, 10), [a + v, b + v], 0.5, [lo - 0.4, lo + 0.5]);
        }
    };
    channel(s, Vec2::new(-46., 29.), Vec2::new(-32., 29.), 4.);
    let hub = Vec3::new(-28., 3.2, 26.6);
    let n = 16;
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| TAU * k as f32 / n as f32);
        let at = |a: f32, r: f32, z: f32| hub + Vec3::new(r * a.cos(), r * a.sin(), z);
        for z in [-0.8, 0.8] {
            s.beam(OAK, at(a, 2.9, z), at(b, 2.9, z), 0.1);
            if k % 2 == 0 {
                s.rod(OAK, at(a, 0., z), at(a, 2.9, z), 0.07);
            }
        }
        s.beam(OAK, at(a, 2.8, -0.8), at(a, 2.8, 0.8), 0.13);
    }
    if phase == "new" {
        for i in 0..6 {
            folk(s, &[(-2. + 3. * i as f32, 9. + 2. * odd(i))], y);
        }
        tree(s, Vec2::new(32., -14.), 11., 2);
        tree(s, Vec2::new(24., -24.), 13., 5);
        return;
    }
    // The second one was even taller. It caught fire in 1890, which cotton does if you so much as look at it.
    let second = [12., -14., 38., 9.];
    if phase == "town" {
        let hi = shed(s, GRIT, second, y, [7., 2.8], 3.);
        s.block(OAK, [12., -14., 2., 2.], hi + 2.2, hi + 4.6);
        s.post(
            LEAD,
            Vec2::new(12., -14.),
            &[(1.5, hi + 4.6), (0., hi + 5.8)],
            8,
        );
    } else {
        for z in [-18.5, -9.5] {
            s.walling(GRIT, [Vec2::new(-7., z), Vec2::new(31., z)], 0.9, [0., 1.4]);
        }
        for x in [-7., 31.] {
            s.walling(
                GRIT,
                [Vec2::new(x, -18.5), Vec2::new(x, -9.5)],
                0.9,
                [0., 1.6],
            );
        }
    }
    shed(s, GRIT, [-36., -4., 9., 34.], y, [4., 2.8], 2.6);
    shed(s, GRIT, [34., 14., 9., 28.], y, [3., 2.8], 2.4);
    // The gate shuts at six. If you're late you've lost today, and tomorrow for being late.
    for x in [18., 24.] {
        s.block(GRIT, [x, 26., 1.4, 1.4], 0., 4.4);
        s.boulder(GRIT, Vec2::new(x, 26.), 4.8, 0.7);
    }
    s.block(
        OAK,
        [
            if lost { 17. } else { 21. },
            if lost { 23. } else { 26. },
            if lost { 0.2 } else { 4.6 },
            if lost { 4.6 } else { 0.2 },
        ],
        0.9,
        3.6,
    );
    let crowd: Vec<_> = (0..16)
        .map(|i| (-22. + 44. * odd(i), -4. + 14. * odd(i + 30)))
        .collect();
    folk(s, &crowd, y);
}

/// New Lanark: a whole town that belonged to one man, who'd got ideas. They were quite good ones.
pub(super) fn lanark(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [176, 162, 138];
    let half = [150., 74.];
    // +z is the river, going past in a hurry. -z is up.
    let high = |p: Vec2| {
        0.7 + 25. * ease(-22., -74., p.y) - 5. * ease(44., 52., p.y + 3. * (0.05 * p.x).sin())
            + 0.5 * wobble(p, 0.09, 0.1) * ease(-20., -34., p.y)
    };
    s.land(
        half.into(),
        [s.steps(96, 60, 32), s.steps(64, 40, 22)],
        high,
        |p, steep| {
            if high(p) < -2.4 {
                return Some([92, 104, 92]);
            }
            if p.y > -21. && steep < 0.3 {
                return Some(if p.y < 14. {
                    [156, 148, 130]
                } else {
                    [128, 142, 88]
                });
            }
            Some(mix(
                [88, 122, 64],
                [116, 138, 74],
                0.5 + 0.6 * wobble(p, 0.08, 0.09),
            ))
        },
    );
    let y = 0.74;
    let new = phase == "new";
    // The mills, in a row, with the river going in at one end and out at the other, a bit warmer.
    let mills: &[[f32; 3]] = match phase {
        "new" => &[[-62., 48., 5.]],
        "owen" => &[
            [-62., 48., 5.],
            [-6., 46., 5.],
            [50., 44., 5.],
            [104., 40., 5.],
        ],
        _ => &[[-62., 48., 3.], [-6., 46., 5.], [50., 44., 5.]],
    };
    for (i, &[x, l, floors]) in mills.iter().enumerate() {
        let hi = shed(s, c, [x, 26., l, 11.], y, [floors, 3.3], 2.8);
        s.block(tone(c, 6), [x, 26., 7., 14.], 0., hi + 0.4);
        s.ridged(SLATE, [x, 26., 7.6, 14.4], hi + 0.4, 2.);
        for k in 0..floors as usize {
            for e in [-1., 1.] {
                s.light(
                    [102, 118, 126],
                    Vec3::new(x, y + 1. + 3.3 * k as f32, 26. + 7.03 * e),
                    Vec2::Y * e,
                    [2.6, 2.1],
                    false,
                );
            }
        }
        if i < 3 {
            // Out it comes.
            s.block(DARK, [x + 14., 31.6, 3.4, 0.4], -2., 1.6);
        }
    }
    // The ditch that brings it, all the way from a waterfall, through a hill.
    s.block(tone(c, 10), [10., 15.6, 250., 5.], 0., 0.9);
    s.block([84, 112, 112], [10., 15.6, 250., 3.4], 0.5, 1.02);
    for x in [-62., -6., 50.] {
        s.block(OAK, [x + 20., 15.6, 3., 6.], 0.8, 1.2);
    }
    // Where everybody lived: one room each, with all of you in it, and a hole in the wall for a bed.
    let rows: &[[f32; 3]] = if new {
        &[[-20., 70., 3.]]
    } else {
        &[[-20., 70., 4.], [-104., 56., 3.], [66., 60., 3.]]
    };
    for &[x, l, floors] in rows {
        let hi = shed(s, c, [x, -14., l, 8.], y, [floors, 2.9], 3.);
        for t in bays_in(l, (l / 9.) as usize) {
            chimney(s, c, Vec2::new(x + t, -14.), [hi + 2., hi + 4.4]);
        }
    }
    if !new {
        // The bell. It rings for starting, and it rings for stopping, which is later.
        let p = Vec2::new(-20., -9.4);
        s.block(c, [p.x, p.y, 12., 2.], 0., 13.6);
        s.gabled(c, [p.x, p.y, 12.4, 2.4], [13.6, 16.6]);
        s.block(c, [p.x, p.y - 2., 2.6, 2.6], 13., 19.);
        s.light(
            DARK,
            Vec3::new(p.x, 16., p.y - 0.68),
            Vec2::Y,
            [1.3, 2.4],
            true,
        );
        s.ridged(SLATE, [p.x, p.y - 2., 3.2, 3.2], 19., 1.6);
        // Mr Owen's school. They did dancing, and maps, and nobody was hit. People came from all over to see if it was true.
        let hi = shed(
            s,
            tone(c, 14),
            [104., -30. + 34., 34., 11.],
            y,
            [2., 4.4],
            2.8,
        );
        s.gabled(tone(c, 18), [104., 10., 12., 1.6], [hi, hi + 2.6]);
        for t in [-4., -1.3, 1.3, 4.] {
            s.post(
                tone(c, 20),
                Vec2::new(104. + t, 11.2),
                &[(0.42, y), (0.36, hi)],
                s.steps(10, 7, 5),
            );
        }
        for i in 0..10 {
            let v = 3.2 * Vec2::from_angle(0.628 * i as f32) + Vec2::new(78., 5.);
            if s.near() && phase == "owen" {
                s.figure([[226, 220, 206], [186, 82, 72]][i % 2], v, y, 1.15);
            }
        }
        s.post(
            [152, 78, 58],
            Vec2::new(24., 6.),
            &[(1.8, 0.), (1.1, 26.), (1.3, 26.4), (1.3, 27.)],
            s.steps(8, 8, 6),
        );
    }
    folk(
        s,
        &[
            (-40., 6.),
            (-38., 7.),
            (-20., 2.),
            (4., 4.),
            (6., 5.),
            (36., 2.),
            (-70., 4.),
            (-72., 5.4),
        ],
        y,
    );
    for i in 0..s.steps(54, 40, 24) {
        let p = Vec2::new(-140. + 280. * odd(i), -28. - 42. * odd(i + 70));
        let lo = high(p);
        s.post([96, 78, 60], p, &[(0.3, lo - 0.6), (0.22, lo + 3.4)], 5);
        s.boulder(
            tone([76, 110, 58], (20. * odd(i + 4)) as i32),
            p,
            lo + 6.,
            3.2 + odd(i + 9),
        );
    }
}

/// `n` places along a wall `long` metres long, evenly.
fn bays_in(long: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| ((i as f32 + 0.5) / n as f32 - 0.5) * long)
}

/// Hill Top: a farm that a rabbit paid for.
pub(super) fn hill_top(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c: Colour = [172, 166, 154];
    let y = 0.64;
    s.block(TURF, [0., 2., 58., 44.], 0., y - 0.02);
    let hi = shed(s, c, [0., -6., 13., 7.], y, [2., 2.5], 2.8);
    for x in [-5.6, 5.4] {
        s.post(
            c,
            Vec2::new(x, -6.),
            &[(0.75, hi + 1.4), (0.65, hi + 4.4)],
            s.steps(10, 8, 6),
        );
        // Two slates leaning on each other, to keep the rain out and the jackdaws guessing.
        for e in [-1., 1.] {
            s.beam(
                SLATE,
                Vec3::new(x + 0.5 * e, hi + 4.4, -6.),
                Vec3::new(x, hi + 5.2, -6.),
                0.12,
            );
        }
    }
    // A porch made of four bits of slate, like a house a child would draw.
    s.block(SLATE, [0.2, -1.4, 0.14, 1.9], y, y + 2.2);
    s.block(SLATE, [2.2, -1.4, 0.14, 1.9], y, y + 2.2);
    s.gabled(SLATE, [1.2, -1.4, 2.6, 2.], [y + 2.2, y + 3.1]);
    s.light(
        [92, 122, 78],
        Vec3::new(1.2, y, -2.44),
        Vec2::Y,
        [1.1, 2.],
        false,
    );
    if phase != "farm" {
        // The new bit's for the farmer, so that she could have the old bit, and be by herself in it.
        shed(s, tone(c, 8), [-9.6, -5., 6.6, 9.], y, [2., 2.6], 2.6);
    }
    // The path, and the beds, and everything in them all at once.
    s.block([152, 144, 128], [1.2, 9., 1.9, 19.], 0., y + 0.06);
    for e in [-1., 1.] {
        let x = 1.2 + 3.1 * e;
        s.block([112, 86, 64], [x, 9., 3.6, 17.], 0., y + 0.1);
        for i in 0..s.steps(44, 22, 8) {
            let q = Vec2::new(x - 1.5 + 3. * odd(i), 1.4 + 15.6 * odd(i + 50));
            let c = [
                [196, 92, 132],
                [226, 204, 92],
                [142, 108, 176],
                [92, 132, 72],
                [226, 222, 212],
            ][i % 5];
            s.boulder(c, q, y + 0.35 + 0.3 * odd(i + 9), 0.32 + 0.2 * odd(i + 3));
        }
    }
    let grit: Colour = [142, 138, 130];
    for [a, b] in [
        [(-29., 24.), (0., 24.)],
        [(2.6, 24.), (29., 24.)],
        [(29., 24.), (29., -20.)],
        [(-29., 24.), (-29., -20.)],
        [(-29., -20.), (29., -20.)],
    ] {
        s.walling(grit, [a.into(), b.into()], 0.6, [0., 1.7]);
    }
    for i in 0..5 {
        s.beam(
            OAK,
            Vec3::new(0.2 + 0.5 * i as f32, 0.7, 24.),
            Vec3::new(0.2 + 0.5 * i as f32, 1.8, 24.),
            0.05,
        );
    }
    // The vegetable patch, with a rake, and somebody who oughtn't to be there.
    for i in 0..5 {
        s.block(
            [104, 78, 58],
            [-15. + 1.8 * i as f32, 10., 1.1, 9.],
            0.,
            y + 0.14,
        );
        for k in 0..s.steps(8, 5, 3) {
            s.boulder(
                [104, 146, 78],
                Vec2::new(-15. + 1.8 * i as f32, 6.4 + 1. * k as f32),
                y + 0.3,
                0.3,
            );
        }
    }
    if s.near() {
        if phase == "beatrix" || phase == "now" {
            for (i, (x, z)) in [(5.8, 2.), (6.9, 3.2), (6.3, 4.)].into_iter().enumerate() {
                // Ducks. One of them hasn't got any sense at all.
                s.boulder([238, 236, 228], Vec2::new(x + 3., z), y + 0.3, 0.26);
                s.boulder(
                    [238, 236, 228],
                    Vec2::new(x + 3.22, z + 0.1),
                    y + 0.62,
                    0.13,
                );
                s.block(
                    [226, 162, 62],
                    [x + 3.4, z + 0.1, 0.16, 0.1],
                    y + 0.58,
                    y + 0.64,
                );
                if i == 0 {
                    s.boulder([92, 132, 176], Vec2::new(x + 3.18, z + 0.1), y + 0.72, 0.13);
                }
            }
        }
        if phase == "beatrix" {
            s.figure([122, 102, 82], Vec2::new(4.6, -0.6), y, 1.6);
            s.post(
                [152, 132, 96],
                Vec2::new(4.6, -0.6),
                &[(0.3, y + 1.58), (0.16, y + 1.72)],
                8,
            );
        } else if phase == "now" {
            folk(
                s,
                &[
                    (1., 14.),
                    (1.4, 15.),
                    (1., 16.4),
                    (1.5, 17.6),
                    (1., 19.),
                    (1.4, 20.4),
                    (1.1, 22.),
                ],
                y,
            );
        } else {
            folk(s, &[(-12., 4.)], y);
        }
    }
    for i in 0..7 {
        sheep(
            s,
            Vec2::new(12. + 14. * odd(i), -14. + 26. * odd(i + 20)),
            i,
        );
    }
    for (i, p) in [(-20., -10.), (20., -14.), (-22., 2.), (15., 18.)]
        .into_iter()
        .enumerate()
    {
        tree(s, p.into(), 6. + 2.4 * odd(i), i);
    }
}
