//! Four places built round a yard: one for porters, and three for prayers.
use super::*;

/// The porters' inn at Bagamoyo. Its gate's at `+z`.
pub(super) fn serai(s: &mut Site) {
    let phase = s.phase.unwrap_or("still");
    let high = |p: Vec2| LOW + 0.5 + 0.3 * slow(p, 0.08);
    ground(s, [66., 62.], [44, 42], high, |p, _, _| {
        let c = mix([202, 176, 132], [156, 156, 92], 0.4 + 0.8 * slow(p, 0.1));
        mix([212, 186, 146], c, ease(18., 27., p.x.abs().max(p.y.abs())))
    });
    let y = high(Vec2::ZERO);
    if phase != "loads" {
        let roof: Colour = [176, 96, 72];
        for (x, z, l, w) in [
            (0., -19., 43., 5.),
            (19., 0., 5., 33.),
            (-19., 0., 5., 33.),
            (-12.4, 19., 18., 5.),
            (12.4, 19., 18., 5.),
        ] {
            s.block(WHITE, [x, z, l, w], y - 0.6, y + 3.4);
            s.ridged(roof, [x, z, l + 1., w + 1.2], y + 3.3, 1.5);
        }
        for i in 0..8 {
            let x = if i < 4 { -19.2 } else { 6.4 } + 4.2 * (i % 4) as f32;
            door(s, [x, 21.5], y, [1., 2.2]);
        }
        s.block(WHITE, [0., 0., 11., 9.], y - 0.6, y + 7.);
        s.ridged(roof, [0., 0., 12.4, 10.4], y + 6.9, 2.6);
        for x in [-3.4, 0., 3.4] {
            door(s, [x, 4.5], y, [1.1, 2.4]);
            door(s, [x, 4.5], y + 3.8, [1.1, 2.]);
        }
    }
    match phase {
        "loads" => {
            // That means put down your load. Some of them put it down and laughed. Some of them were tied together.
            for i in 0..s.steps(30, 18, 0) {
                let p = Vec2::new(
                    -26. + 9. * (i % 6) as f32 + 7. * odd(i),
                    -16. + 8. * (i / 6) as f32 + 6. * odd(i + 40),
                );
                let v = high(p);
                folk(s, &[(p.x, p.y)], v);
                if i % 2 == 0 {
                    s.rod(
                        [238, 230, 206],
                        Vec3::new(p.x + 0.7, v + 0.1, p.y - 0.8),
                        Vec3::new(p.x + 1., v + 0.3, p.y + 0.9),
                        0.1,
                    );
                }
            }
            for i in 0..4 {
                let p = Vec2::new(-20. + 13. * i as f32, -32. + 7. * odd(i));
                let v = high(p);
                s.block([192, 156, 112], [p.x, p.y, 8., 5.], v - 0.4, v + 2.4);
                s.ridged(THATCH, [p.x, p.y, 10., 7.], v + 2.3, 2.4);
                door(s, [p.x, p.y + 2.5], v, [1., 1.9]);
            }
            for i in 0..6 {
                let p = Vec2::new(28. + 1.5 * i as f32, 18.);
                folk(s, &[(p.x, p.y)], high(p));
                if i < 5 {
                    let v = high(p) + 1.1;
                    s.rod(
                        OAK,
                        Vec3::new(p.x, v, p.y),
                        Vec3::new(p.x + 1.5, v, p.y),
                        0.05,
                    );
                }
            }
        }
        "tax" => {
            for i in 0..10 {
                let p = Vec2::new(if i < 5 { -36. } else { 36. }, -24. + 11. * (i % 5) as f32);
                let v = high(p);
                s.ridged(THATCH, [p.x, p.y, 17., 6.], v + 1.9, 2.4);
                for (a, b) in [(-7., -2.), (-7., 2.), (7., -2.), (7., 2.)] {
                    s.rod(
                        OAK,
                        Vec3::new(p.x + a, v - 0.4, p.y + b),
                        Vec3::new(p.x + a, v + 2.3, p.y + b),
                        0.12,
                    );
                }
                folk(s, &[(p.x - 3., p.y), (p.x + 2., p.y + 0.6)], v);
            }
            for i in 0..8 {
                folk(s, &[(0.5 * odd(i), 24. + 2.6 * i as f32)], y);
            }
        }
        _ => {
            s.block([92, 112, 76], [5., 25., 2.4, 0.2], y + 0.6, y + 1.9);
            s.rod(
                OAK,
                Vec3::new(5., y - 0.3, 25.),
                Vec3::new(5., y + 1., 25.),
                0.07,
            );
            folk(s, &[(3., 27.), (7., 28.), (0., 12.)], y);
        }
    }
    for (i, (x, z)) in [(-48., 40.), (46., 42.), (-52., -44.), (50., -42.)]
        .into_iter()
        .enumerate()
    {
        let p = Vec2::new(x, z);
        palm_tree(s, p, high(p), 11. + 2. * odd(i));
    }
}

/// A coconut palm.
fn palm_tree(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([142, 122, 96], p, &[(0.3, lo - 0.3), (0.18, lo + h)], 6);
    for i in 0..s.steps(9, 7, 5) {
        let a = Vec2::from_angle(TAU * i as f32 / s.steps(9, 7, 5) as f32);
        let top = Vec3::new(p.x, lo + h, p.y);
        let mid = top + Vec3::new(1.5 * a.x, 0.5, 1.5 * a.y);
        let end = top + Vec3::new(3.2 * a.x, -0.9, 3.2 * a.y);
        s.beam([92, 132, 66], top, mid, 0.3);
        s.beam([86, 126, 62], mid, end, 0.26);
    }
}

/// A row of green roofs, side by side along `x`: `n` of them over [x, z, l, w].
fn naves(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], lo: f32, n: usize) {
    let one = l / n as f32;
    for i in 0..n {
        let at = x - 0.5 * l + one * (i as f32 + 0.5);
        s.ridged(c, [at, z, one, w], lo, 0.42 * one);
    }
}

/// A square minaret with a smaller one on top of it.
fn minaret(s: &mut Site, c: Colour, [x, z]: [f32; 2], lo: f32, [w, h]: [f32; 2]) {
    s.block(c, [x, z, w, w], lo - 0.6, lo + h);
    s.block(
        tone(c, 12),
        [x, z, w + 0.5, w + 0.5],
        lo + 0.9 * h,
        lo + 0.94 * h,
    );
    for (a, b) in [
        (-1., -1.),
        (-1., 1.),
        (1., -1.),
        (1., 1.),
        (0., 1.),
        (0., -1.),
        (1., 0.),
        (-1., 0.),
    ] {
        let k = 0.5 * w - 0.3;
        s.block(
            c,
            [x + a * k, z + b * k, 0.6, 0.6],
            lo + h - 0.1,
            lo + h + 0.9,
        );
    }
    s.block(
        c,
        [x, z, 0.46 * w, 0.46 * w],
        lo + h - 0.1,
        lo + h + 0.8 * w,
    );
    s.taper(
        GREEN,
        [x, z, 0.52 * w, 0.52 * w],
        lo + h + 0.8 * w,
        lo + h + 1.1 * w,
        [0.1, 0.1],
    );
    for v in [0.3, 0.55, 0.76] {
        door(s, [x, z + 0.5 * w], lo + v * h, [0.16 * w, 0.09 * h]);
    }
}

/// The tomb of Idris, with its pointed green hat. The way in's at `+z`.
pub(super) fn idriss(s: &mut Site) {
    let old = s.phase == Some("tomb");
    let high = |p: Vec2| LOW + 0.6 + 7. * ease(30., -44., p.y) + 0.2 * slow(p, 0.09);
    ground(s, [66., 66.], [52, 52], high, |p, _, _| {
        if old {
            mix([176, 166, 106], [142, 146, 86], 0.5 + 0.8 * slow(p, 0.08))
        } else {
            mix([206, 196, 176], [186, 176, 152], 0.5 + 0.7 * slow(p, 0.1))
        }
    });
    if old {
        let p = Vec2::new(0., -4.);
        let v = high(p);
        s.block([222, 206, 176], [p.x, p.y, 7., 7.], v - 0.9, v + 4.);
        s.post(
            [226, 212, 184],
            p,
            &[(3., v + 3.9), (2.7, v + 5.4), (1.6, v + 6.7), (0., v + 7.3)],
            12,
        );
        door(s, [p.x, p.y + 3.5], v, [1.2, 2.3]);
        folk(
            s,
            &[(1., 4.), (-1.4, 5.), (5., 8.)],
            high(Vec2::new(0., 5.)),
        );
        for i in 0..9 {
            let p = Vec2::new(-46. + 11. * i as f32, -34. + 9. * odd(i));
            let v = high(p);
            s.block([206, 176, 136], [p.x, p.y, 6.4, 5.], v - 1., v + 2.8);
            door(s, [p.x, p.y + 2.5], v, [1., 1.9]);
        }
        wood(s, [62., 62.], 46, 7., high, |p| {
            p.length() < 18. || p.y < -22.
        });
        return;
    }
    let y = high(Vec2::new(0., -6.));
    s.block(WHITE, [0., -6., 56., 48.], LOW - 0.6, y + 5.);
    // You can't go in. There's a plank across, and that's how you know where you've got to stop.
    naves(s, GREEN, [-17., -6., 22., 44.], y + 4.9, 4);
    naves(s, GREEN, [19., -22., 18., 16.], y + 4.9, 3);
    s.block([196, 176, 142], [12., 4., 26., 22.], y + 4.9, y + 5.2);
    s.block(WHITE, [6., -20., 13., 13.], y + 4.9, y + 10.);
    s.taper(GREEN, [6., -20., 15., 15.], y + 9.9, y + 18., [0.3, 0.3]);
    s.taper(
        [226, 196, 92],
        [6., -20., 0.5, 0.5],
        y + 17.8,
        y + 19.6,
        [0.1, 0.1],
    );
    s.block(WHITE, [22., 4., 9., 9.], y + 4.9, y + 7.6);
    s.taper(GREEN, [22., 4., 10.4, 10.4], y + 7.5, y + 12.6, [0.3, 0.3]);
    minaret(s, WHITE, [-2., 9.], y + 4.6, [4.6, 15.]);
    let v = high(Vec2::new(0., 20.));
    for x in [-20., -12., -4., 4., 12., 20.] {
        door(s, [x, 18.], v, [2.2, 3.4]);
    }
    s.beam(
        OAK,
        Vec3::new(-3., v + 1.2, 19.),
        Vec3::new(11., v + 1.2, 19.),
        0.16,
    );
    for i in 0..s.steps(26, 16, 0) {
        let p = Vec2::new(-26. + 52. * odd(i), 24. + 18. * odd(i + 30));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for (i, x) in [-50., -40., 42., 52.].into_iter().enumerate() {
        for k in 0..4 {
            let p = Vec2::new(x, -38. + 18. * k as f32);
            let v = high(p);
            let c = tone(WHITE, -((26. * odd(i + 4 * k)) as i32));
            s.block(
                c,
                [p.x, p.y, 8.4, 9.],
                v - 1.2,
                v + 5. + 3. * odd(i + 4 * k + 9),
            );
            door(s, [p.x, p.y + 4.5], v, [1.1, 2.1]);
        }
    }
}

/// The Great Mosque of Taza. The prayer wall's at `+z`, and the yard's behind it.
pub(super) fn taza(s: &mut Site) {
    let first = s.phase == Some("first");
    let high = |p: Vec2| LOW + 0.6 + 0.15 * slow(p, 0.1);
    ground(s, [64., 62.], [40, 38], high, |p, _, _| {
        mix([196, 180, 146], [172, 156, 116], 0.5 + 0.8 * slow(p, 0.09))
    });
    let y = high(Vec2::ZERO);
    let c: Colour = [222, 204, 168];
    let (l, hall, back) = if first {
        (33., 24., 2.)
    } else {
        (72., 44., -14.)
    };
    let front = back + hall;
    s.block(c, [0., 0.5 * (back + front), l, hall], y - 0.6, y + 5.6);
    naves(
        s,
        GREEN,
        [0., 0.5 * (back + front), l - 1., hall - 1.],
        y + 5.5,
        if first { 7 } else { 11 },
    );
    // The yard, with a wall round it. There's nothing in it but sky, and they've kept it very clean.
    let deep = if first { 12. } else { 24. };
    let mid = back - 0.5 * deep;
    for d in [-1., 1.] {
        s.block(c, [0.5 * d * (l - 4.), mid, 4., deep], y - 0.6, y + 4.6);
    }
    s.block(c, [0., back - deep + 1., l, 3.], y - 0.6, y + 4.6);
    s.block(
        [232, 226, 212],
        [0., mid, l - 8., deep - 2.],
        y - 0.3,
        y + 0.4,
    );
    s.post(
        [176, 196, 196],
        Vec2::new(0., mid),
        &[(1.6, y + 0.3), (1.8, y + 1.1)],
        10,
    );
    minaret(
        s,
        [206, 176, 132],
        [0.5 * l - 2.6, back - deep + 3.],
        y,
        [4.6, 20.],
    );
    if !first {
        s.block(WHITE, [0., front - 5., 8., 8.], y + 5.4, y + 10.4);
        s.taper(
            GREEN,
            [0., front - 5., 9.2, 9.2],
            y + 10.3,
            y + 14.2,
            [0.3, 0.3],
        );
        s.block(WHITE, [0., back + 4., 7., 7.], y + 5.4, y + 9.8);
        s.taper(GREEN, [0., back + 4., 8., 8.], y + 9.7, y + 13., [0.3, 0.3]);
    }
    for i in 0..5 {
        let x = -0.36 * l + 0.18 * l * i as f32;
        door(s, [x, front], y, [1.8, 3.2]);
    }
    folk(
        s,
        &[
            (0., front + 5.),
            (2., front + 6.),
            (-9., front + 4.),
            (6., mid),
            (-6., mid + 2.),
        ],
        y + 0.3,
    );
    if first {
        for i in 0..12 {
            let p = Vec2::from_angle(TAU * (i as f32 + 0.3) / 12.) * Vec2::new(50., 48.);
            s.block(
                [206, 180, 140],
                [p.x, p.y, 8., 7.],
                y - 0.6,
                y + 3. + 1.6 * odd(i),
            );
            door(s, [p.x, p.y + 3.5], y, [1., 1.9]);
        }
    }
}

/// The mosque at Tinmal. The prayer wall's at `+z`, and the tower's standing on it.
pub(super) fn tinmal(s: &mut Site) {
    let phase = s.phase.unwrap_or("fallen");
    let high = |p: Vec2| {
        LOW + 0.6
            + 6. * ease(20., -66., p.y) * ease(23., 40., p.x.abs().max(p.y.abs()))
            + 0.2 * slow(p, 0.09)
    };
    ground(s, [84., 78.], [60, 56], high, |p, _, _| {
        mix([182, 122, 92], [146, 136, 82], 0.5 + 0.9 * slow(p, 0.06))
    });
    let y = LOW + 0.7;
    let c: Colour = [206, 142, 106];
    let built = phase == "built";
    let fallen = phase == "fallen";
    // Walls like a castle's. You'd think they were expecting somebody.
    for (k, (a, b)) in [
        ((-24., -21.), (24., -21.)),
        ((24., -21.), (24., 21.)),
        ((24., 21.), (-24., 21.)),
        ((-24., 21.), (-24., -21.)),
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        for i in 0..8 {
            let (p, q) = (a.lerp(b, i as f32 / 8.), a.lerp(b, (i as f32 + 1.) / 8.));
            let j = i + 8 * k;
            let h = if built {
                9.
            } else if fallen && j % 3 != 1 {
                1. + 2.6 * odd(j)
            } else {
                7. + 2. * odd(j + 50)
            };
            s.walling(
                tone(c, (14. * odd(j)) as i32 - 7),
                [p, q],
                1.6,
                [y - 1., y + h],
            );
            if built {
                let m = 0.5 * (p + q);
                s.block(c, [m.x, m.y, 1.5, 1.5], y + h - 0.1, y + h + 1.1);
            }
        }
    }
    let rows: [f32; 8] = [-16., -11.4, -6.9, -2.3, 2.3, 6.9, 11.4, 16.];
    for (i, x) in rows.into_iter().enumerate() {
        for k in 0..6 {
            let z = -14. + 5.4 * k as f32;
            if x.abs() < 10. && k < 2 {
                continue;
            }
            let j = i * 6 + k;
            let h = if fallen && j % 4 != 0 {
                0.7 + 1.8 * odd(j)
            } else {
                4.6
            };
            s.block([226, 206, 176], [x, z, 1., 1.5], y - 0.5, y + h);
            if h > 4. && k < 5 && !fallen {
                let (a, b) = (Vec3::new(x, y + 4.5, z), Vec3::new(x, y + 6., z + 2.7));
                let e = Vec3::new(x, y + 4.5, z + 5.4);
                s.beam([222, 200, 168], a, b, 0.8);
                s.beam([222, 200, 168], b, e, 0.8);
            }
        }
    }
    if built {
        naves(s, [156, 112, 76], [0., 3.4, 46., 33.], y + 7.6, 9);
        for d in [-1., 1.] {
            naves(s, [156, 112, 76], [16.8 * d, -16.4, 12.4, 7.], y + 7.6, 2);
        }
    }
    // The tower's on top of the bit you're meant to look at. It's the only one anywhere. They haven't said why.
    let h = if built {
        15.
    } else if fallen {
        6.
    } else {
        11.6
    };
    s.block(tone(c, 8), [0., 21.6, 9., 6.4], y - 1., y + h - 2.);
    if fallen {
        s.broken(tone(c, 8), [0., 21.6, 9., 6.4], y + h - 2.1, 1.4);
        for i in 0..s.steps(46, 30, 12) {
            let p = Vec2::new(-22. + 44. * odd(i), -16. + 42. * odd(i + 70));
            s.boulder(
                tone(c, (40. * odd(i)) as i32 - 24),
                p,
                y - 0.3,
                0.5 + 0.9 * odd(i + 140),
            );
        }
        for x in [-28., -12., 12., 28.] {
            s.rod(
                [166, 166, 166],
                Vec3::new(x, y - 0.3, 26.),
                Vec3::new(x, y + 7., 26.),
                0.1,
            );
        }
        for v in [2.4, 4.8] {
            s.rod(
                [166, 166, 166],
                Vec3::new(-28., y + v, 26.),
                Vec3::new(28., y + v, 26.),
                0.08,
            );
        }
    } else {
        s.block(tone(c, 8), [0., 21.6, 8.4, 5.8], y + h - 2.1, y + h);
    }
    door(s, [0., 24.8], y, [1.6, 2.8]);
    folk(
        s,
        &[(6., 30.), (7.4, 31.), (-10., 29.)],
        high(Vec2::new(0., 30.)),
    );
    for i in 0..9 {
        let p = Vec2::new(-62. + 15. * i as f32, 52. + 8. * odd(i));
        bush(s, p, high(p), 6.5, i);
    }
    for i in 0..7 {
        let p = Vec2::new(-54. + 18. * i as f32, -50. + 7. * odd(i));
        let v = high(p);
        s.block([176, 126, 96], [p.x, p.y, 9., 6.], v - 1., v + 3.2);
        door(s, [p.x, p.y + 3.], v, [1., 2.]);
    }
}
