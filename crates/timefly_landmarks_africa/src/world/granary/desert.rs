//! Dry places. Somebody lived here, and they were ever so pleased with it, and they had it carved.
use super::*;

/// Ghirza. These are farmers' tombs, and the farmers had them done up like temples, with a picture of the farm on.
pub(super) fn ghirza(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [110., 84.];
    let high = |p: Vec2| LOW + 0.8 + 3.2 * ease(20., -66., p.y) + 0.6 * slow(p, 0.06);
    ground(s, half, [88, 68], high, |p, _, steep| {
        if steep > 0.3 {
            return [176, 136, 98];
        }
        sandy(p)
    });
    // The biggest one's got eight posts down the side and nobody else's has.
    let tombs: [(f32, f32, [usize; 2], f32); 6] = [
        (-42., -14., [5, 4], 1.15),
        (-20., -6., [4, 3], 1.),
        (0., -10., [4, 3], 1.),
        (19., -3., [3, 3], 0.9),
        (36., -11., [4, 3], 0.95),
        (54., -2., [3, 3], 0.85),
    ];
    for (i, (x, z, bays, k)) in tombs.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let whole = !now || i == 1;
        tomb(s, p, high(p), bays, k, [whole, now]);
    }
    if now {
        for i in 0..s.steps(46, 30, 10) {
            let p = Vec2::new(-62. + 128. * odd(i), -20. + 34. * odd(i + 60));
            let r = 0.5 + 0.7 * odd(i + 9);
            let y = high(p);
            s.placed(p, 3. * odd(i), |s| {
                s.block(
                    tone(LIMESTONE, (i % 3) as i32 * 7 - 9),
                    [0., 0., 2. * r, 1.2 * r],
                    y - 0.4,
                    y + 0.6 + 0.4 * r,
                );
            });
        }
        folk(s, &[(-20., 9.), (-18., 9.6)], high(Vec2::new(-19., 9.)));
    } else {
        // It's his grandad in there. They've brought him a goat.
        let people = [(-42., 2.), (-40., 2.6), (-38., 2.), (-22., 9.), (2., 7.)];
        folk(s, &people, high(Vec2::new(-20., 4.)));
        for i in 0..3 {
            let p = Vec2::new(-8. + 5. * i as f32, 22. + 3. * odd(i));
            camel(s, p, 0.3 * i as f32, high(p));
        }
        for i in 0..s.steps(36, 24, 10) {
            let p = Vec2::new(-64. + 11.6 * (i % 12) as f32, 36. + 8. * (i / 12) as f32);
            bush(s, p, high(p), 3.6 + odd(i), i);
        }
    }
}

/// One tomb: steps, a room with no door, and posts all round it with arches on.
fn tomb(s: &mut Site, p: Vec2, lo: f32, [nx, nz]: [usize; 2], k: f32, [whole, now]: [bool; 2]) {
    let bay = 1.9 * k;
    let (l, w) = (nx as f32 * bay, nz as f32 * bay);
    let c = tone(LIMESTONE, if now { -6 } else { 8 });
    s.placed(p, 0.12 * (odd((p.x + 90.) as usize) - 0.5), |s| {
        for i in 0..3 {
            let d = 2.4 - 0.7 * i as f32;
            let y = lo + 0.55 * i as f32;
            s.block(
                tone(c, 3 * i - 5),
                [0., 0., l + d, w + d],
                if i == 0 { lo - 1.6 } else { y - 0.02 },
                y + 0.58,
            );
        }
        let y = lo + 1.68;
        let tall = 2.7 * k;
        s.block(
            tone(c, -6),
            [0., 0., l - 2.1, w - 2.1],
            y - 0.1,
            y + tall + 0.9,
        );
        for i in 0..=nx {
            for j in 0..=nz {
                if i > 0 && i < nx && j > 0 && j < nz {
                    continue;
                }
                let gone = !whole && odd(i * 7 + j * 3 + nx) < 0.55;
                let q = Vec2::new(i as f32 * bay - 0.5 * l, j as f32 * bay - 0.5 * w);
                let h = if gone {
                    0.3 + tall * 0.3 * odd(i + j)
                } else {
                    tall
                };
                s.post(c, q, &[(0.24 * k, y - 0.05), (0.2 * k, y + h)], 8);
                if !gone {
                    s.block(
                        tone(c, 6),
                        [q.x, q.y, 0.56 * k, 0.56 * k],
                        y + h,
                        y + h + 0.24,
                    );
                }
            }
        }
        if !whole {
            return;
        }
        let y = y + tall + 0.22;
        for side in [-1., 1.] {
            let long = [0., side * 0.5 * w, l + 0.5, 0.5];
            let short = [side * 0.5 * l, 0., 0.5, w - 0.5];
            for (r, more) in [(long, 0), (short, -4)] {
                s.block(tone(c, more), r, y, y + 1.3);
                let wide = [
                    r[0] + 0.14 * side * f32::from(r[3] > 1.),
                    r[1],
                    r[2] + 0.3,
                    r[3] + 0.3,
                ];
                s.block(tone(c, 8 + more), wide, y + 1.28, y + 1.55);
            }
        }
        s.block(tone(c, -3), [0., 0., l - 0.4, w - 0.4], y + 0.9, y + 1.4);
        if s.near() {
            // The pictures. This one's a man with a camel doing the ploughing, and that's an ostrich minding its own
            // business.
            let z = 0.5 * w + 0.25;
            for i in 0..nx * 2 {
                let x = (i as f32 + 0.5) * 0.5 * bay - 0.5 * l;
                let t = y + 0.35;
                let wide = 0.3 + 0.2 * odd(i);
                s.block([156, 112, 82], [x, z + 0.03, wide, 0.08], t, t + 0.34);
                s.block(
                    [156, 112, 82],
                    [x + 0.2, z + 0.03, 0.1, 0.08],
                    t + 0.3,
                    t + 0.62,
                );
            }
        }
    });
}

/// Ptolemais. All this is a lid. Underneath it's seventeen long rooms full of water, and nobody'd know, except for the
/// little holes to drop a bucket down.
pub(super) fn ptolemais(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [92., 84.];
    let high = |p: Vec2| LOW + 0.5 + 0.5 * slow(p, 0.05) * ease(44., 56., p.x.abs().max(p.y.abs()));
    ground(s, half, [76, 70], high, |p, _, _| {
        if p.x.abs() < 40. && (p.y - 42.).abs() < 5. {
            return [196, 176, 146];
        }
        if now {
            mix([172, 132, 92], [152, 142, 86], 0.5 + 0.8 * slow(p, 0.06))
        } else {
            mix([196, 166, 122], [182, 152, 112], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let y = LOW + 0.5;
    let c = LIMESTONE;
    // A square that's been lifted up to put the water in.
    let top = y + 1.7;
    s.block(tone(c, -8), [0., 0., 66., 62.], y - 1., top);
    s.block(tone(c, 2), [0., 0., 62., 58.], top - 0.1, top + 0.12);
    let flat = top + 0.12;
    for i in 0..4 {
        let i = i as f32;
        s.block(
            tone(c, 4),
            [0., 31. + 0.5 * i, 22., 1. + i],
            y - 0.8,
            top - 0.4 * i,
        );
    }
    // The humps are the ceilings, showing through: eight one way, and nine the other.
    for i in 0..17 {
        let (x, z, long) = if i < 8 {
            (-22. + 6.2 * i as f32, 8., 20.)
        } else {
            (-25. + 6.2 * (i - 8) as f32, -14., 18.)
        };
        if now {
            s.taper(
                tone(c, -14),
                [x, z, 4.6, long],
                flat - 0.05,
                flat + 0.62,
                [1.8, long - 2.],
            );
        }
        for k in 0..s.steps(3, 3, 0) {
            let q = Vec2::new(x, z + (k as f32 - 1.) * 6.);
            let up = if now { flat + 0.6 } else { flat };
            s.block(tone(c, 10), [q.x, q.y, 1.3, 1.3], up - 0.1, up + 0.34);
            s.block(DARK, [q.x, q.y, 0.7, 0.7], up + 0.3, up + 0.38);
        }
    }
    // Posts all the way round, with curly tops. Three have been stood up again.
    for i in 0..44 {
        let (k, f) = (i / 11, (i % 11) as f32 * 0.2 - 1.);
        let p = [
            Vec2::new(28. * f, -26.5),
            Vec2::new(28., 26.5 * f),
            Vec2::new(-28. * f, 26.5),
            Vec2::new(-28., -26.5 * f),
        ][k];
        let up = !now || (24..27).contains(&i);
        if !up && odd(i) < 0.5 {
            continue;
        }
        let h = if up { 6.6 } else { 0.7 + 1.5 * odd(i + 4) };
        s.block(tone(c, 4), [p.x, p.y, 1.3, 1.3], flat - 0.1, flat + 0.35);
        s.post(
            tone(c, 14),
            p,
            &[(0.45, flat + 0.3), (0.37, flat + h)],
            s.steps(10, 8, 6),
        );
        if up {
            s.block(
                tone(c, 10),
                [p.x, p.y, 1.4, 0.9],
                flat + h - 0.05,
                flat + h + 0.5,
            );
        }
    }
    let eaves = flat + 7.05;
    if now {
        let long = [-28. * -0.6 - 16.8 - 5.6, 26.5, 1., 1.];
        s.block(tone(c, 6), long, flat - 0.1, flat + 0.5);
        for i in 0..s.steps(40, 26, 8) {
            let p = Vec2::from_angle(2.4 * i as f32) * (40. + 26. * odd(i));
            let z = high(p);
            s.block(
                tone(c, (i % 3) as i32 * 8 - 12),
                [p.x, p.y, 1.8, 1.],
                z - 0.3,
                z + 0.8,
            );
        }
        for i in 0..s.steps(16, 12, 6) {
            let p = Vec2::from_angle(0.39 * i as f32) * (58. + 8. * odd(i));
            bush(s, p, high(p), 3. + 2. * odd(i), i);
        }
        folk(s, &[(-6., 20.), (-4., 21.)], flat);
    } else {
        for side in [-1., 1.] {
            s.block(tone(c, 8), [0., 26.5 * side, 57.4, 1.2], eaves, eaves + 1.3);
            s.block(tone(c, 6), [28. * side, 0., 1.2, 51.8], eaves, eaves + 1.3);
        }
        let buckets = [
            (-10., 8.),
            (4., 9.),
            (16., -12.),
            (-2., 38.),
            (1., 38.),
            (9., 42.),
        ];
        folk(s, &buckets[..3], flat);
        folk(s, &buckets[3..], y);
        // An arch, for the Emperor. He didn't come, but he'd have had to go under it.
        for x in [-9., -3.4, 3.4, 9.] {
            s.block(
                tone(c, 4),
                [44. + 0.2 * x, 42. + x, 2.6, 1.9],
                y - 0.5,
                y + 5.8,
            );
        }
        s.block(tone(c, 10), [44., 42., 5.4, 21.], y + 5.7, y + 8.2);
    }
}

/// The Haua Fteah. It's the biggest doorway you ever saw, and behind it there's a hundred and fifty thousand years of
/// people having their tea and dropping the bones.
pub(super) fn haua(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [150., 130.];
    let mouth = |x: f32| ease(54., 40., x.abs());
    let high = move |p: Vec2| {
        let cliff = 31. * ease(-16., -27., p.y + 7. * mouth(p.x) + 2. * slow(p, 0.05));
        let hill = 9. * ease(60., -40., p.y) + 5. * slow(p, 0.022) * ease(0., -50., p.y);
        let side = ease(138., 96., p.x.abs());
        LOW + 0.6 + (cliff + hill.max(0.)) * side * ease(-126., -84., p.y)
    };
    let green = phase == "ice";
    ground(s, half, [136, 118], high, move |p, _, steep| {
        if steep > 0.9 {
            return mix([206, 176, 142], [166, 126, 98], 0.5 + 0.9 * slow(p, 0.09));
        }
        if green {
            return mix([142, 152, 92], [176, 166, 112], 0.5 + 0.8 * slow(p, 0.03));
        }
        mix([156, 112, 78], [142, 142, 82], 0.5 + 0.8 * slow(p, 0.04))
    });
    // The hole. It goes back eighty steps and it's got its own weather.
    let y = high(Vec2::new(0., -12.));
    let arch: Vec<Vec2> = (0..=14)
        .map(|i| {
            let a = PI * i as f32 / 14.;
            Vec2::new(39. * a.cos(), 17.5 * a.sin().max(0.).powf(0.7))
        })
        .collect();
    s.crest(
        [74, 54, 46],
        Vec3::new(0., y - 0.5, -15.5),
        Vec2::Y,
        &arch,
        1.2,
    );
    let inner: Vec<Vec2> = arch.iter().map(|v| *v * Vec2::new(0.78, 0.7)).collect();
    s.crest(
        [46, 34, 32],
        Vec3::new(4., y - 0.5, -15.2),
        Vec2::Y,
        &inner,
        1.2,
    );
    for i in 0..s.steps(17, 17, 9) {
        let a = PI * (i as f32 + 0.5) / s.steps(17, 17, 9) as f32;
        let (x, h) = (42. * a.cos(), 19. * a.sin().max(0.).powf(0.7));
        s.boulder(
            tone([196, 162, 128], (i % 3) as i32 * 7 - 7),
            Vec2::new(x, -17.5),
            y + h - 2.6,
            3.6 + 1.2 * odd(i),
        );
    }
    let at = |x: f32, z: f32| high(Vec2::new(x, z));
    match phase {
        "ice" => {
            // That's a whistle made out of a bone. It only plays one song, but it's a good one.
            fire(s, Vec2::new(-4., 0.), at(-4., 0.));
            let round = [
                (-7., 1.),
                (-6., 3.),
                (-2., 3.),
                (-1., 0.),
                (9., -3.),
                (11., -2.),
            ];
            folk(s, &round, at(-4., 1.));
            for i in 0..8 {
                let p = Vec2::new(40. + 7. * i as f32, 46. + 22. * odd(i));
                goat(s, p, 3. * odd(i), high(p), i);
            }
        }
        "goats" => {
            for i in 0..22 {
                let p = Vec2::new(-26. + 46. * odd(i), -6. + 22. * odd(i + 30));
                goat(s, p, 6. * odd(i), high(p), i);
            }
            folk(s, &[(14., 4.), (16., 12.)], at(14., 6.));
            for i in 0..s.steps(22, 22, 11) {
                let a = PI * i as f32 / s.steps(22, 22, 11) as f32;
                let p = Vec2::new(-4., 2.) + Vec2::from_angle(a) * Vec2::new(25., 17.);
                s.boulder([176, 152, 122], p, high(p) - 0.3, 0.8);
            }
        }
        _ => {
            // They dug a hole fourteen metres deep with a spoon. They're still going.
            let p = Vec2::new(-4., -3.);
            let y = at(p.x, p.y);
            s.block([156, 126, 92], [p.x, p.y, 14., 11.], y - 0.6, y + 0.75);
            s.block([62, 46, 38], [p.x, p.y, 11., 8.], y + 0.7, y + 0.8);
            for x in [-5.5, 0., 5.5] {
                for z in [-4., 4.] {
                    let q = p + Vec2::new(x, z);
                    s.rod(
                        [196, 196, 192],
                        Vec3::new(q.x, y, q.y),
                        Vec3::new(q.x, y + 2., q.y),
                        0.07,
                    );
                }
            }
            for z in [-4., 4.] {
                let a = Vec3::new(p.x - 5.5, y + 1.9, p.y + z);
                s.rod([196, 196, 192], a, a + Vec3::X * 11., 0.06);
            }
            folk(s, &[(6., 3.), (7.4, 2.), (-14., 2.), (-4., 7.)], y);
            for i in 0..4 {
                let q = Vec2::new(16. + 2.4 * i as f32, 6.);
                let y = high(q);
                s.block([86, 112, 142], [q.x, q.y, 1.4, 1.], y - 0.1, y + 0.65);
            }
        }
    }
    wood(s, half, if green { 60 } else { 110 }, 5., high, |p| {
        (p.x.abs() < 52. && p.y > -34. && p.y < 34.) || slow(p, 0.03) > 0.4 || high(p) > 34.
    });
}

/// A fire, and it's the only one for miles.
fn fire(s: &mut Site, p: Vec2, lo: f32) {
    s.post([72, 62, 58], p, &[(1.1, lo - 0.2), (0.9, lo + 0.2)], 9);
    s.post([232, 142, 52], p, &[(0.5, lo + 0.1), (0., lo + 1.2)], 7);
}

/// A goat. There's been one in here for eight thousand years. Not the same one.
fn goat(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    if !s.near() {
        return;
    }
    let c = [[62, 52, 48], [206, 186, 156], [142, 96, 66]][i % 3];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1., 0.4], lo + 0.4, lo + 0.85);
        s.block(c, [0.6, 0., 0.36, 0.24], lo + 0.75, lo + 1.1);
        for x in [-0.36, 0.36] {
            s.block(tone(c, -14), [x, 0., 0.12, 0.34], lo - 0.1, lo + 0.45);
        }
    });
}
