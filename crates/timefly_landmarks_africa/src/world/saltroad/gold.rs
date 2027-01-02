//! Two towns at the bottom end of the desert. All the gold went through them, and then it went round them.
use super::*;

/// Flat stones, piled up very neatly.
const SCHIST: Colour = [142, 122, 106];

/// A tall house made of flat stones. The door's at `+z`.
fn stone_house(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, h: f32) {
    s.block(c, [x, z, l, w], lo - 0.8, lo + h);
    s.block(
        tone(c, 22),
        [x, z, l - 0.9, w - 0.9],
        lo + h - 0.1,
        lo + h + 0.05,
    );
    if !s.near() {
        return;
    }
    let at = Vec3::new(x, lo, z + 0.5 * w + 0.04);
    s.patch(DARK, at, Vec2::Y, [-0.5, 0.5], [0., 2.]);
    for u in [-0.3 * l, 0.3 * l] {
        for v in [3.2, 4.1] {
            // They're little three-cornered holes, for putting your lamp in.
            if v + 0.6 < h {
                s.patch(DARK, at, Vec2::Y, [u - 0.25, u + 0.25], [v, v + 0.5]);
            }
        }
    }
}

/// Kumbi Saleh. `+x` is east, and that's where the mosque's looking.
pub(super) fn kumbi(s: &mut Site) {
    let now = s.phase == Some("now");
    let high = |p: Vec2| {
        let mound = if now {
            1.6 * ease(0.98, 0.5, (p / Vec2::new(92., 80.)).length())
        } else {
            0.
        };
        LOW + 0.8 + mound + 0.25 * slow(p, 0.07)
    };
    ground(s, [106., 94.], [80, 70], high, |p, _, _| {
        let sand = mix([224, 184, 130], [206, 158, 106], 0.5 + 0.8 * slow(p, 0.05));
        if now {
            mix(
                sand,
                [146, 122, 102],
                0.7 * ease(1., 0.4, (p / Vec2::new(92., 80.)).length()),
            )
        } else {
            sand
        }
    });
    if now {
        kumbi_dug(s, &high);
    } else {
        kumbi_full(s, &high);
    }
}

fn kumbi_full(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    let y = LOW + 0.8;
    // The mosque's forty-six metres, and there's eleven more in town that'll say theirs is nicer.
    s.block(tone(SCHIST, 12), [6., 0., 30., 23.], y - 0.8, y + 5.4);
    s.block(tone(SCHIST, 30), [6., 0., 29., 22.], y + 5.3, y + 5.5);
    for z in [-11.2, 11.2] {
        s.block(tone(SCHIST, 12), [-16., z, 14., 0.8], y - 0.8, y + 3.);
    }
    s.block(tone(SCHIST, 12), [22.2, 0., 3., 4.], y - 0.8, y + 4.);
    for k in 0..5 {
        let z = -8.8 + 4.4 * k as f32;
        s.light(DARK, Vec3::new(-9.04, y, z), -Vec2::X, [2., 3.6], true);
    }
    s.taper(
        tone(SCHIST, 20),
        [-20.5, 8.4, 5.4, 5.4],
        y - 0.8,
        y + 15.,
        [3.8, 3.8],
    );
    s.block(SCHIST, [-20.5, 8.4, 4.4, 4.4], y + 14.9, y + 15.6);
    // The streets are only as wide as one donkey, because then there's more shade.
    let n = s.steps(132, 132, 132);
    for i in 0..n {
        let (a, b) = (i % 12, i / 12);
        let p = Vec2::new(-88. + 16. * a as f32, -75. + 15. * b as f32);
        let p = p + Vec2::new(2. * odd(i) - 1., 1.6 * odd(i + 50) - 0.8);
        let mosque = p.x.abs() < 38. && p.y.abs() < 21.;
        let avenue = p.y > 21. && p.y < 38. && p.x > -60.;
        if mosque || avenue || !inside(p, [106., 94.], 0.84) {
            continue;
        }
        let c = tone(SCHIST, (i % 5) as i32 * 7 - 14);
        let h = 4.6 + 3. * odd(i + 9);
        stone_house(s, c, [p.x, p.y, 12.6, 11.4], high(p), h);
        if i % 3 == 0 && s.full() {
            s.block(
                tone(c, 8),
                [p.x - 3., p.y - 2., 5., 5.],
                high(p) + h - 0.1,
                high(p) + h + 1.9,
            );
        }
    }
    for i in 0..12 {
        let p = Vec2::new(-46. + 6.4 * i as f32, 28. + 3. * odd(i));
        camel(s, p, 0.3 * odd(i + 4), high(p));
        if i % 2 == 0 {
            // The white ones are salt. The very little ones are the other thing.
            s.block(WHITE, [p.x, p.y + 2.6, 1.2, 0.5], y - 0.3, y + 0.8);
        }
    }
    for i in 0..26 {
        let p = Vec2::new(-52. + 92. * odd(i), 24. + 11. * odd(i + 21));
        folk(s, &[(p.x, p.y)], high(p));
    }
}

fn kumbi_dug(s: &mut Site, high: &dyn Fn(Vec2) -> f32) {
    let y = LOW + 2.;
    let c = tone(SCHIST, 6);
    s.rooms_left(c, [0., 0., 46., 23.], [6, 3], 0.8, [y - 0.5, 1.1]);
    s.block(c, [24., 0., 2.6, 3.6], y - 0.5, y + 1.3);
    for (x, z, n, m) in [
        (-44., -26., 3, 2),
        (-8., -38., 2, 2),
        (34., -32., 3, 2),
        (-34., 34., 2, 3),
        (16., 36., 4, 2),
    ] {
        let lo = high(Vec2::new(x, z)) - 0.4;
        s.rooms_left(
            tone(SCHIST, (x * 0.2) as i32),
            [x, z, 7. * n as f32, 6. * m as f32],
            [n, m],
            0.8,
            [lo, 2.],
        );
    }
    for i in 0..s.steps(110, 60, 16) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(84., 73.) * odd(i + 3).sqrt();
        s.boulder(
            tone(SCHIST, (i % 4) as i32 * 9 - 16),
            p,
            high(p) - 0.15,
            0.35 + 0.4 * odd(i + 8),
        );
    }
    for (x, z, h) in [
        (-62., 4., 7.5),
        (58., 18., 6.),
        (40., 56., 6.5),
        (-20., -62., 6.),
    ] {
        let p = Vec2::new(x, z);
        thorn(s, p, high(p), h);
    }
    for (x, z) in [(64., -16.), (69., -11.)] {
        let p = Vec2::new(x, z);
        tent(s, [232, 226, 206], p, high(p));
    }
    folk(
        s,
        &[(-4., 14.), (8., 15.), (30., -2.), (-40., -14.), (60., -12.)],
        y,
    );
}

/// Tegdaoust. The mountain's at `-z`, and it's enormous, and nothing at all grows on it.
pub(super) fn tegdaoust(s: &mut Site) {
    let phase = s.phase.unwrap_or("gold");
    let cliff = |p: Vec2| -p.y - 54. - 5. * (0.07 * p.x).sin();
    let high = |p: Vec2| {
        let rock = 27. * ease(0., 14., cliff(p)) + 2. * ease(16., 30., cliff(p));
        let mound = if phase == "now" {
            2.2 * ease(1., 0.35, (p / Vec2::new(70., 46.)).length())
        } else {
            0.
        };
        LOW + 0.9 + rock + mound + 0.3 * slow(p, 0.06)
    };
    ground(s, [112., 100.], [112, 100], high, |p, _, _| {
        let sand = mix([232, 176, 116], [214, 148, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix(sand, [132, 92, 76], ease(-3., 6., cliff(p)))
    });
    if phase == "now" {
        for (x, z, n, m) in [
            (-26., -8., 4, 3),
            (4., -14., 3, 2),
            (22., 6., 3, 3),
            (-12., 20., 4, 2),
        ] {
            let lo = high(Vec2::new(x, z)) - 0.7;
            s.rooms_left(
                [176, 126, 94],
                [x, z, 6. * n as f32, 6. * m as f32],
                [n, m],
                0.8,
                [lo, 2.2],
            );
        }
        for i in 0..s.steps(60, 34, 10) {
            let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(64., 42.) * odd(i + 3).sqrt();
            s.boulder([150, 106, 82], p, high(p) - 0.15, 0.3 + 0.4 * odd(i + 8));
        }
        folk(
            s,
            &[(-10., 4.), (-8., 6.), (12., 16.)],
            high(Vec2::new(-9., 5.)),
        );
        for (x, z, h) in [(-58., 52., 6.), (46., 58., 6.5), (70., 24., 5.5)] {
            let p = Vec2::new(x, z);
            thorn(s, p, high(p), h);
        }
        return;
    }
    let sacked = phase == "sacked";
    for i in 0..60 {
        let (a, b) = (i % 10, i / 10);
        let p = Vec2::new(-63. + 14. * a as f32, -38. + 12.5 * b as f32);
        let p = p + Vec2::new(2. * odd(i) - 1., 1.6 * odd(i + 50) - 0.8);
        if (p.x + 4.).abs() < 9. || (p.y - 2.).abs() < 5. || !inside(p, [112., 100.], 0.8) {
            continue;
        }
        let c = tone([206, 152, 112], (i % 5) as i32 * 7 - 14);
        let y = high(p);
        if sacked && i % 3 != 1 {
            s.rooms_left(
                tone([150, 112, 88], -((i % 3) as i32) * 12),
                [p.x, p.y, 10., 8.4],
                [2, 1],
                0.7,
                [y - 0.5, 2.1],
            );
            if s.full() {
                // That's where it's been on fire.
                s.block([62, 54, 50], [p.x, p.y, 8.4, 7.], y - 0.4, y + 0.1);
            }
        } else {
            mudhouse(s, c, [p.x, p.y, 10., 8.4], y, 3.4 + 1.4 * odd(i + 9));
        }
    }
    gardens(s, &high, sacked);
    if sacked {
        for i in 0..s.steps(34, 20, 0) {
            let p = Vec2::new(-4. + 7. * (odd(i) - 0.5), -34. + 84. * odd(i + 40));
            camel(s, p, 0.5 * PI + 0.3 * odd(i), high(p));
        }
        return;
    }
    for i in 0..9 {
        let p = Vec2::new(-52. + 11. * i as f32, 2. + 3. * (odd(i) - 0.5));
        camel(s, p, 0.2 * odd(i), high(p));
        folk(s, &[(p.x + 2., p.y + 1.7), (p.x - 2., p.y - 1.6)], high(p));
    }
    for i in 0..5 {
        // Gold dust. There isn't any silver, so you have to cut a bit off if it's only bread.
        let p = Vec2::new(-4. + 3. * (i % 2) as f32, 12. + 5. * i as f32);
        s.block(
            [142, 82, 62],
            [p.x, p.y, 2.2, 1.4],
            high(p) - 0.3,
            high(p) + 0.7,
        );
        s.boulder([240, 196, 62], p, high(p) + 0.66, 0.32);
        folk(s, &[(p.x, p.y + 1.6)], high(p));
    }
}

/// Wheat you water with a bucket, and figs, and somebody's very proud of the cucumbers.
fn gardens(s: &mut Site, high: &dyn Fn(Vec2) -> f32, dry: bool) {
    for i in 0..21 {
        let p = Vec2::new(-54. + 18. * (i % 7) as f32, 46. + 9. * (i / 7) as f32);
        if !inside(p + Vec2::new(8. * p.x.signum(), 4.), [112., 100.], 0.86) {
            continue;
        }
        let y = high(p);
        let c: Colour = [[112, 152, 66], [206, 182, 92], [86, 132, 66]][i % 3];
        let c = if dry { mix(c, [172, 132, 92], 0.7) } else { c };
        s.block(c, [p.x, p.y, 15., 6.], y - 0.5, y + 0.6);
        palm(
            s,
            p + Vec2::new(8.6, 3.6 * (odd(i) - 0.5)),
            y,
            7. + 3. * odd(i + 3),
        );
    }
    for x in [-46., 8., 44.] {
        let p = Vec2::new(x, 41.);
        let y = high(p);
        s.ring([176, 132, 102], p, [0.9, 1.4], y - 0.4, y + 0.9);
        s.rod(
            OAK,
            Vec3::new(x - 2., y - 0.2, 41.),
            Vec3::new(x + 0.3, y + 3.2, 41.),
            0.1,
        );
        folk(s, &[(x + 1.9, 41.)], y);
    }
}
