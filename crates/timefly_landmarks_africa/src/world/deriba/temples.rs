//! Places for gods, one after another. The Nile's always just over there, so nobody had to carry anything very far.
use super::*;

const STONE: Colour = [206, 166, 116];

/// Soleb. The king made it for a god, and then his son changed the name on it, and then somebody else changed it back. `+x` is the front, and the river.
pub(super) fn soleb(s: &mut Site) {
    let new = s.phase == Some("new");
    let half = [134., 92.];
    let high = |p: Vec2| LOW + 0.9 + if new { 0. } else { 0.4 * slow(p, 0.06) };
    ground(s, half, [100, 72], high, |p, _, _| sand(p));
    let y = LOW + 0.9;
    for (x, l, h) in [(44., 46., 14.), (6., 40., 12.)] {
        for d in [-1., 1.] {
            let z = d * (0.25 * l + 2.2);
            if new {
                s.taper(
                    tone(STONE, 6),
                    [x, z, 7., 0.5 * l - 2.],
                    y - 0.6,
                    y + h,
                    [5., 0.5 * l - 4.],
                );
                s.block([142, 102, 72], [x + 3.6, z, 0.5, 0.5], y, y + h + 3.);
                s.block(
                    [196, 52, 46],
                    [x + 3.6, z + 1., 0.1, 1.8],
                    y + h + 1.6,
                    y + h + 2.8,
                );
            } else {
                let v = if d < 0. { 0.72 * h } else { 0.32 * h };
                s.broken(tone(STONE, 2), [x, z, 6.6, 0.5 * l - 2.], y - 0.6, v);
            }
        }
    }
    // The ones that stand about looking like rushes tied in a bunch. They're really holding up a ceiling, or they were.
    for i in 0..28 {
        let (a, b) = (i % 7, i / 7);
        let p = Vec2::new([36., 32., 20., 16.][b], -15. + 5. * a as f32);
        rushes(s, p, y, 9.4, new || (i * 5 + b) % 7 < 2, new);
    }
    for i in 0..24 {
        let p = Vec2::new(-4. - 4.6 * (i % 6) as f32, [-11., -4., 4., 11.][i / 6]);
        rushes(s, p, y, 11., new || i % 11 == 3 || i % 11 == 4, new);
    }
    if new {
        for z in [-20.6, 20.6] {
            s.walling(
                STONE,
                [Vec2::new(44., z), Vec2::new(-44., z * 0.88)],
                1.6,
                [y - 0.6, y + 10.],
            );
        }
        s.block(tone(STONE, -6), [-38., 0., 18., 36.], y - 0.6, y + 9.);
        s.block(tone(STONE, 8), [-17., 0., 30., 30.], y + 11.3, y + 12.2);
    } else {
        for z in [-20.6, 18.] {
            crumbly(
                s,
                STONE,
                [Vec2::new(40., z), Vec2::new(-46., z * 0.88)],
                1.6,
                [y, 2.4],
                (z.abs() * 3.) as usize,
            );
        }
        for i in 0..50 {
            let p = Vec2::new(-46. + 98. * odd(i), -18. + 36. * odd(i + 60));
            s.taper(
                tone(STONE, (i % 3) as i32 * 6 - 6),
                [p.x, p.y, 1.8, 1.4],
                y - 0.5,
                y + 0.6 + 0.7 * odd(i + 9),
                [1.5, 1.1],
            );
        }
    }
    for i in 0..16 {
        // Those are sheep, lying down with their arms out. They're guarding it. They've been told not to get up.
        let p = Vec2::new(56. + 7. * (i / 2) as f32, if i % 2 == 0 { -4. } else { 4. });
        if new || i % 5 == 1 {
            s.block(tone(STONE, 4), [p.x, p.y, 3.2, 1.3], y - 0.4, y + 0.6);
            s.taper(
                tone(STONE, 12),
                [p.x - 0.3, p.y, 2.4, 0.9],
                y + 0.6,
                y + 1.4,
                [2., 0.6],
            );
            s.block(tone(STONE, 12), [p.x + 1., p.y, 0.6, 0.6], y + 1., y + 2.);
        }
    }
    for i in 0..if new { 36 } else { 4 } {
        let p = Vec2::new(56. + 60. * odd(i), -2.4 + 4.8 * odd(i + 50));
        folk(s, &[(p.x, p.y)], y);
    }
    for i in 0..9 {
        let p = Vec2::new(122., -72. + 17. * i as f32);
        palm(s, p, high(p), 9. + 3. * odd(i));
    }
}

/// A fat pillar like a bundle of rushes, or the stump of one.
fn rushes(s: &mut Site, p: Vec2, y: f32, h: f32, up: bool, bright: bool) {
    let c = tone(STONE, if bright { 16 } else { 4 });
    let n = s.steps(12, 8, 5);
    if !up {
        s.post(c, p, &[(1.1, y - 0.5), (1., y + 1.3)], n);
        return;
    }
    s.post(
        c,
        p,
        &[
            (1.3, y - 0.5),
            (1.2, y + 0.4),
            (0.95, y + 0.5),
            (1.05, y + 0.66 * h),
            (0.8, y + 0.78 * h),
            (1.15, y + 0.84 * h),
            (0.85, y + h),
        ],
        n,
    );
    s.block(tone(c, -6), [p.x, p.y, 1.9, 1.9], y + h, y + h + 0.7);
}

/// Dokki Gel. There was a palace that was nearly all legs, and then it was knocked down, and then there were seven kings in a hole.
pub(super) fn dokki(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [112., 100.];
    let pit = |p: Vec2| {
        if phase == "now" {
            ease(3.4, 2.2, p.distance(Vec2::new(-34., 20.)))
        } else {
            0.
        }
    };
    let high = |p: Vec2| LOW + 1.8 - 1.1 * pit(p);
    ground(s, half, [124, 110], high, |p, _, _| {
        mix([206, 168, 126], [182, 142, 102], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 1.8;
    match phase {
        "palace" => legs(s, y),
        "fort" => fort(s, y),
        _ => dug(s, y),
    }
    for i in 0..10 {
        let p = Vec2::new(-90. + 20. * i as f32, -84. + 6. * odd(i));
        palm(s, p, y, if i == 4 { 13. } else { 8. + 3. * odd(i) });
    }
    for i in 0..if phase == "now" { 6 } else { 30 } {
        let p = Vec2::new(-44. + 88. * odd(i), 42. + 18. * odd(i + 40));
        folk(s, &[(p.x, p.y)], y);
    }
}

/// One thousand four hundred posts. I did count. Then somebody talked to me and I had to start again.
fn legs(s: &mut Site, y: f32) {
    let wall: Colour = [186, 136, 92];
    let ring: Vec<Vec2> = (0..28)
        .map(|i| Vec2::from_angle(TAU * i as f32 / 28.) * Vec2::new(27.5, 24.5))
        .collect();
    for i in 0..28 {
        if !(6..8).contains(&i) {
            s.walling(wall, [ring[i], ring[(i + 1) % 28]], 1.4, [y - 0.5, y + 4.6]);
        }
    }
    let step = [1.24, 2.2, 5.][s.steps(0, 1, 2)];
    let n = (26. / step) as i32;
    for a in -n..=n {
        for b in -n..=n {
            let p = Vec2::new(a as f32, b as f32) * step;
            if (p / Vec2::new(26., 23.)).length() < 0.97 && p.x.abs() > 1.6 {
                s.block([146, 102, 66], [p.x, p.y, 0.3, 0.3], y - 0.3, y + 4.4);
            }
        }
    }
    // Only half a roof, so you can see in.
    let back: Vec<Vec2> = (14..=28).map(|i| ring[i % 28] * 1.04).collect();
    s.polygon(tone(THATCH, 4), &back, y + 4.5, y + 5.);
    for x in [-5., 5.] {
        s.block([212, 176, 76], [x * 0.3, -19., 1.1, 1.1], y - 0.3, y + 1.);
        s.block([212, 176, 76], [x * 0.3, -19.5, 1.1, 0.2], y + 1., y + 2.2);
    }
    for (x, z, l, w) in [
        (-66., -14., 17., 12.),
        (64., -24., 15., 15.),
        (62., 24., 13., 10.),
    ] {
        s.placed(Vec2::new(x, z), 0.2, |s| {
            s.post(
                wall,
                Vec2::ZERO,
                &[
                    (0.5 * (l + w) * 0.5, y - 0.5),
                    (0.5 * (l + w) * 0.48, y + 4.4),
                ],
                20,
            );
            s.post(
                THATCH,
                Vec2::ZERO,
                &[
                    (0.3 * (l + w), y + 4.1),
                    (0.14 * (l + w), y + 7.),
                    (0., y + 8.6),
                ],
                20,
            );
        });
    }
}

/// The Egyptians came and flattened it and made theirs, and theirs was square. That's how you can tell.
fn fort(s: &mut Site, y: f32) {
    let c: Colour = [196, 152, 106];
    for side in sides([0., 0., 124., 104.]) {
        let [a, b] = side;
        let way = (b - a).normalize();
        if a.y > 0. && b.y > 0. {
            let mid = a.lerp(b, 0.5);
            s.walling(c, [a, mid - 5. * way], 3.6, [y - 0.5, y + 6.]);
            s.walling(c, [mid + 5. * way, b], 3.6, [y - 0.5, y + 6.]);
        } else {
            s.walling(c, side, 3.6, [y - 0.5, y + 6.]);
        }
        for k in 0..6 {
            let p = a.lerp(b, k as f32 / 6.);
            s.block(tone(c, 6), [p.x, p.y, 6., 6.], y - 0.5, y + 7.2);
        }
    }
    for (x, w) in [(-26., 15.), (0., 19.), (26., 15.)] {
        s.block(tone(STONE, 14), [x, -18., w, 40.], y - 0.5, y + 6.);
        for d in [-1., 1.] {
            s.taper(
                tone(STONE, 20),
                [x + 0.3 * w * d, 4., 0.44 * w, 4.],
                y - 0.5,
                y + 9.,
                [0.38 * w, 2.6],
            );
        }
        s.patch(DARK, Vec3::new(x, y, 2.04), Vec2::Y, [-0.5, 0.5], [0., 3.]);
    }
    for i in 0..8 {
        let p = Vec2::new(-48. + 7. * (i % 2) as f32, -30. + 8. * (i / 2) as f32);
        s.post(
            tone(MUD, 14),
            p,
            &[(2.6, y - 0.4), (2.3, y + 2.4), (0.6, y + 4.)],
            12,
        );
    }
    for i in 0..8 {
        let p = Vec2::new(44. + 8. * (i % 2) as f32, -34. + 10. * (i / 2) as f32);
        mudhouse(s, tone(MUD, 6), [p.x, p.y, 6., 7.], y, 3.);
    }
}

/// Lots of low lines, and a hole, and the kings. They were all in bits. Somebody was cross and then somebody was careful.
fn dug(s: &mut Site, y: f32) {
    let c: Colour = [176, 128, 88];
    for i in 0..26 {
        let a = TAU * i as f32 / 26.;
        let at = |a: f32| Vec2::from_angle(a) * Vec2::new(27.5, 24.5);
        s.walling(c, [at(a), at(a + 0.2)], 1.2, [y - 0.4, y + 0.6]);
    }
    for i in 0..s.steps(150, 70, 0) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(24., 21.) * (i as f32 / 150.).sqrt();
        s.block(tone(c, 12), [p.x, p.y, 0.7, 0.7], y - 0.3, y + 0.3);
    }
    for (x, z, l, w) in [
        (-60., -30., 22., 40.),
        (56., -28., 20., 42.),
        (60., 30., 24., 18.),
    ] {
        for side in sides([x, z, l, w]) {
            crumbly(
                s,
                tone(STONE, -4),
                side,
                1.,
                [y, 1.3],
                (x.abs() + z.abs()) as usize,
            );
        }
    }
    for k in 0..7 {
        let p = Vec2::new(-48. + 4.4 * k as f32, 27.);
        king(s, p, y, 2.9 - 0.24 * ((k as f32 - 3.).abs()));
    }
}

/// A king in shiny black stone, with one foot in front, because he was just going.
fn king(s: &mut Site, p: Vec2, y: f32, h: f32) {
    let c: Colour = [62, 60, 66];
    s.block([196, 186, 170], [p.x, p.y, 1.4, 1.8], y - 0.3, y + 0.6);
    let y = y + 0.6;
    for (x, z) in [(-0.2, -0.1), (0.2, 0.36)] {
        s.block(c, [p.x + x, p.y + z, 0.3, 0.36], y, y + 0.48 * h);
    }
    s.taper(
        c,
        [p.x, p.y, 0.7, 0.4],
        y + 0.44 * h,
        y + 0.82 * h,
        [1., 0.4],
    );
    for d in [-0.56, 0.56] {
        s.block(c, [p.x + d, p.y, 0.2, 0.26], y + 0.4 * h, y + 0.8 * h);
    }
    s.block(c, [p.x, p.y, 0.36, 0.4], y + 0.8 * h, y + 0.94 * h);
    s.post(
        [206, 166, 72],
        p,
        &[(0.24, y + 0.93 * h), (0.16, y + h), (0., y + 1.04 * h)],
        6,
    );
}

/// Banganarti. People walked here to ask an angel for things, and they wrote it on the wall in case he forgot. `-z` is east.
pub(super) fn banganarti(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let half = [98., 88.];
    let high = |p: Vec2| LOW + 0.9 + 1.6 * ease(50., 16., p.length());
    ground(s, half, [84, 76], high, |p, _, _| sand(p));
    let y = high(Vec2::ZERO);
    let red: Colour = [176, 102, 76];
    let wall = [0., 0., 92., 78.];
    for (i, side) in sides(wall).into_iter().enumerate() {
        if whole {
            s.walling(tone(MUD, 8), side, 2.4, [LOW, LOW + 5.4]);
            s.block(tone(MUD, 2), [side[0].x, side[0].y, 7., 7.], LOW, LOW + 7.);
        } else {
            crumbly(s, tone(MUD, 8), side, 2.4, [LOW + 1., 2.2], i * 17);
        }
    }
    if whole {
        upper_church(s, y, red);
        for i in 0..8 {
            let x = -32. + 9. * i as f32;
            mudhouse(s, tone(MUD, 12), [x, -33., 8., 7.], LOW + 0.9, 3.2);
        }
    } else {
        for (i, (rect, h)) in [
            ([0., 0., 24., 21.], 3.2),
            ([0., -8., 24., 5.], 3.4),
            ([0., 1., 13., 11.], 2.4),
        ]
        .into_iter()
        .enumerate()
        {
            for (k, side) in sides(rect).into_iter().enumerate() {
                crumbly(
                    s,
                    tone(red, i as i32 * 6),
                    side,
                    0.9,
                    [y, h],
                    i * 13 + k * 5,
                );
            }
        }
        // They put a roof over it, so the writing doesn't get wet. It's the same height as the old one was.
        for x in [-15., -5., 5., 15.] {
            for z in [-13., 13.] {
                s.block([122, 126, 130], [x, z, 0.4, 0.4], y - 1., y + 7.4);
            }
        }
        s.ridged(TIN, [0., 0., 34., 29.], y + 7.3, 3.2);
    }
    for i in 0..if whole { 46 } else { 5 } {
        let p = Vec2::new(-34. + 68. * odd(i), 16. + 18. * odd(i + 50));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..9 {
        let p = Vec2::from_angle(0.7 * i as f32) * Vec2::new(82., 72.);
        palm(s, p, high(p), 8. + 3. * odd(i));
    }
}

/// The top church. It's the same whichever side you look at it from, except the back's got seven kings in.
fn upper_church(s: &mut Site, y: f32, red: Colour) {
    s.block(red, [0., 0., 24., 21.], y - 0.8, y + 5.6);
    for side in sides([0., 1.6, 30., 24.]) {
        let [a, b] = side;
        if a.y < 0. && b.y < 0. {
            continue;
        }
        for k in 0..7 {
            let p = a.lerp(b, k as f32 / 6.);
            s.block(WHITE, [p.x, p.y, 0.9, 0.9], y - 0.8, y + 3.6);
        }
        s.walling(tone(red, 8), side, 1., [y + 3.4, y + 4.3]);
    }
    s.block(tone(red, 14), [0., 1.6, 29., 23.], y + 4.1, y + 4.4);
    for k in 0..7 {
        s.dome_on(
            tone(WHITE, -6),
            [-9.6 + 3.2 * k as f32, -8.4],
            y + 5.5,
            1.5,
            1.3,
        );
    }
    s.post(WHITE, Vec2::ZERO, &[(3.8, y + 5.4), (3.8, y + 7.2)], 12);
    s.dome_on(tone(red, 10), [0., 0.], y + 7.2, 3.7, 3.);
    s.rod(
        [212, 176, 76],
        Vec3::new(0., y + 10., 0.),
        Vec3::new(0., y + 10.5, 0.),
        0.06,
    );
}

/// Sai. It's a town in a square, and then ever so long after somebody put a fort on its corner. `+x` is the river.
pub(super) fn sai(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [112., 150.];
    let shore = |p: Vec2| p.x - 84. - 5. * (0.04 * p.y).sin();
    let high = |p: Vec2| {
        LOW + 4.4 * ease(3., -9., shore(p)) + 0.3 * slow(p, 0.05) * ease(-9., -20., shore(p))
    };
    ground(s, half, [90, 120], high, |p, y, _| {
        if y < LOW + 0.3 {
            return [72, 102, 92];
        }
        mix([92, 132, 66], sand(p), ease(1.5, 4., y - LOW))
    });
    let y = LOW + 4.4;
    let mud: Colour = [182, 136, 94];
    let wall = [0., 0., 118., 238.];
    for (i, side) in sides(wall).into_iter().enumerate() {
        if phase == "town" {
            s.walling(mud, side, 4.4, [y - 0.6, y + 7.]);
            let [a, b] = side;
            for k in 0..8 {
                let p = a.lerp(b, k as f32 / 8.);
                s.block(tone(mud, 6), [p.x, p.y, 6.6, 6.6], y - 0.6, y + 8.4);
            }
        } else {
            crumbly(
                s,
                mud,
                side,
                4.,
                [y, if phase == "fort" { 2.6 } else { 1.7 }],
                i * 19,
            );
        }
    }
    sai_temple(s, Vec2::new(4., 62.), y, phase == "town");
    for i in 0..40 {
        let (a, b) = (i % 5, i / 5);
        let p = Vec2::new(-46. + 20. * a as f32, -102. + 17. * b as f32);
        if phase == "town" {
            if b < 8 && (b != 4 || a < 1) {
                mudhouse(
                    s,
                    tone(MUD, (i % 3) as i32 * 6),
                    [p.x, p.y, 15., 11.],
                    y,
                    3.2,
                );
            }
        } else if !(a > 2 && b < 4) {
            for (k, side) in sides([p.x, p.y, 15., 11.]).into_iter().enumerate() {
                crumbly(s, tone(mud, 8), side, 0.9, [y, 1.1], i * 4 + k);
            }
        }
    }
    if phase != "town" {
        sai_fort(s, y, phase == "fort");
    }
    for i in 0..if phase == "now" { 6 } else { 34 } {
        let p = Vec2::new(8. + 40. * odd(i), -12. + 34. * odd(i + 50));
        folk(s, &[(p.x, p.y)], y);
    }
    for i in 0..12 {
        let p = Vec2::new(76., -132. + 24. * i as f32);
        palm(s, p, high(p), 9. + 3. * odd(i));
    }
}

/// The stone bit in the middle of the mud bit. Gods get stone.
fn sai_temple(s: &mut Site, p: Vec2, y: f32, whole: bool) {
    if whole {
        s.block(tone(STONE, 10), [p.x - 6., p.y, 30., 15.], y - 0.5, y + 6.);
        for d in [-1., 1.] {
            s.taper(
                tone(STONE, 18),
                [p.x + 12., p.y + 5.6 * d, 4., 9.],
                y - 0.5,
                y + 9.,
                [2.6, 7.6],
            );
        }
    } else {
        for (k, side) in sides([p.x - 4., p.y, 32., 15.]).into_iter().enumerate() {
            crumbly(s, tone(STONE, 10), side, 1.4, [y, 1.5], 70 + k * 6);
        }
        for i in 0..6 {
            s.post(
                tone(STONE, 14),
                p + Vec2::new(-10. + 5. * i as f32, 3.),
                &[(0.7, y - 0.4), (0.66, y + 0.8 + odd(i))],
                10,
            );
        }
    }
}

/// The fort. A Sultan who'd never been here said have one, so they had one.
fn sai_fort(s: &mut Site, y: f32, whole: bool) {
    let c: Colour = [166, 122, 86];
    let rect = [34., -78., 48., 62.];
    for (i, side) in sides(rect).into_iter().enumerate() {
        if whole {
            s.walling(c, side, 2.6, [y - 0.6, y + 6.4]);
        } else {
            crumbly(s, c, side, 2.6, [y, 5.4], 100 + i * 13);
        }
        // One tower's always been too fat to fall down.
        let h = if whole || i == 1 { 8.6 } else { 3.4 + i as f32 };
        s.post(
            tone(c, 8),
            side[0],
            &[(5., y - 0.6), (4.4, y + h)],
            s.steps(14, 10, 7),
        );
    }
    if whole {
        for i in 0..6 {
            let p = Vec2::new(22. + 20. * (i % 2) as f32, -98. + 18. * (i / 2) as f32);
            mudhouse(s, tone(MUD, 4), [p.x, p.y, 13., 8.], y, 3.4);
        }
    }
}
