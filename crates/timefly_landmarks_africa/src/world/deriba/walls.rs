//! Things people put walls round. One's for trading in, one's for nobody knows what, and one's for a church.
use super::*;

/// Al Khandaq. It's a river town, and it got rich, and then the boats got a railway. `+x` is the river.
pub(super) fn khandaq(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let half = [150., 140.];
    let shore = |p: Vec2| p.x - 74. - 8. * (0.03 * p.y).sin();
    let mound = |p: Vec2| {
        ease(
            46.,
            30.,
            ((p - Vec2::new(28., -18.)) / Vec2::new(1., 1.2)).length(),
        )
    };
    let high =
        |p: Vec2| LOW + 3. * ease(4., -8., shore(p)) + 6. * mound(p) * ease(4., -8., shore(p));
    ground(s, half, [110, 102], high, |p, y, _| {
        if y < LOW + 0.3 {
            return [76, 106, 96];
        }
        mix([86, 126, 62], sand(p), ease(22., 34., -shore(p)))
    });
    let mud: Colour = [176, 128, 88];
    let y = LOW + 9.;
    for (i, side) in sides([28., -18., 44., 52.]).into_iter().enumerate() {
        if busy {
            s.walling(mud, side, 3., [LOW + 2., y + 5.]);
        } else {
            crumbly(s, mud, side, 3., [y - 2., 6.4], i * 23);
        }
        let h = if busy || i == 1 { 8. } else { 4. + i as f32 };
        s.taper(
            tone(mud, 8),
            [side[0].x, side[0].y, 8.4, 8.4],
            LOW + 2.,
            y + h,
            [6., 6.],
        );
    }
    for i in 0..48 {
        let (a, b) = (i % 6, i / 6);
        let p = Vec2::new(
            -112. + 21. * a as f32 + 3. * odd(i),
            -116. + 32. * b as f32 + 5. * odd(i + 60),
        );
        if p.distance(Vec2::new(28., -18.)) < 50. || shore(p) > -34. {
            continue;
        }
        merchant(s, p, high(p), busy || i % 4 == 0, i);
    }
    if busy {
        for i in 0..7 {
            dhow(
                s,
                Vec2::new(88. + 7. * odd(i), -96. + 30. * i as f32),
                FRAC_PI_2,
                LOW,
            );
        }
        for i in 0..8 {
            let p = Vec2::new(-20. + 7. * i as f32, 62. + 3. * odd(i));
            camel(s, p, 0., high(p));
        }
    }
    for i in 0..if busy { 50 } else { 9 } {
        let p = Vec2::new(-30. + 66. * odd(i), 44. + 40. * odd(i + 50));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..26 {
        let p = Vec2::new(54. + 9. * odd(i), -128. + 10. * i as f32);
        palm(s, p, high(p), 8. + 4. * odd(i));
    }
}

/// A rich person's house. It's mud like everybody's, but there's an upstairs, and somebody's done a pattern on the door.
fn merchant(s: &mut Site, p: Vec2, y: f32, whole: bool, i: usize) {
    let c = tone([196, 150, 106], (i % 3) as i32 * 7 - 7);
    let [x, z] = p.to_array();
    if !whole {
        for (k, side) in sides([x, z, 14., 12.]).into_iter().enumerate() {
            crumbly(s, c, side, 1., [y, 2.2 + 3. * odd(i + k)], i * 4 + k);
        }
        return;
    }
    s.taper(c, [x, z, 14., 12.], y - 0.5, y + 3.8, [13.4, 11.4]);
    s.block(tone(c, -10), [x, z, 12.6, 10.6], y + 3.7, y + 4.);
    if i.is_multiple_of(2) {
        s.taper(
            tone(c, 6),
            [x - 3., z - 2., 7., 6.],
            y + 3.8,
            y + 6.8,
            [6.6, 5.6],
        );
        for d in [-3.1, 3.1] {
            s.taper(
                tone(c, 6),
                [x - 3. + d, z + 0.8, 0.7, 0.7],
                y + 6.6,
                y + 7.7,
                [0.2, 0.2],
            );
        }
    }
    s.patch(
        WHITE,
        Vec3::new(x, y, z + 6.03),
        Vec2::Y,
        [-1.4, 1.4],
        [0., 3.1],
    );
    s.patch(
        [112, 76, 52],
        Vec3::new(x, y, z + 6.1),
        Vec2::Y,
        [-0.7, 0.7],
        [0., 2.3],
    );
}

/// Gala Abou Ahmed. It's a castle in the middle of nothing. `+z` is east. There wasn't even somebody to keep out.
pub(super) fn gala(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let half = [132., 156.];
    let high = |p: Vec2| {
        LOW + 1.
            + 0.4 * slow(p, 0.05)
            + 5. * ease(0.35, 1., slow(p, 0.03))
                * ease(1., 1.18, (p / Vec2::new(96., 124.)).length())
    };
    ground(s, half, [104, 122], high, |p, _, _| sand(p));
    let y = LOW + 1.;
    let c: Colour = [152, 112, 90];
    for (i, [a, b]) in sides([0., 0., 120., 180.]).into_iter().enumerate() {
        let way = (b - a).normalize();
        let mid = a.lerp(b, 0.5);
        // There's only two ways in, and they've each got stairs up to the top of the wall.
        let gate = if i == 1 || i == 2 { 4. } else { 0. };
        for (k, [a, b]) in [[a, mid - gate * way], [mid + gate * way, b]]
            .into_iter()
            .enumerate()
        {
            if whole {
                s.walling(c, [a, b], 5., [y - 0.6, y + 5.2]);
                s.walling(tone(c, 8), [a, b], 3., [y + 5.1, y + 6.]);
            } else {
                crumbly(s, c, [a, b], 6., [y, 4.2], i * 31 + k * 11);
            }
        }
        let h = if whole || i == 2 { 7. } else { 3.4 };
        s.taper(
            tone(c, -6),
            [a.x, a.y, 13., 13.],
            y - 0.6,
            y + h,
            [10., 10.],
        );
    }
    for i in 0..12 {
        let p = Vec2::new(-36. + 24. * (i % 4) as f32, -56. + 44. * (i / 4) as f32);
        if whole {
            mudhouse(s, tone(MUD, 8), [p.x, p.y, 13., 9.], y, 3.);
        } else if i % 3 != 1 {
            for (k, side) in sides([p.x, p.y, 13., 9.]).into_iter().enumerate() {
                crumbly(s, tone(c, 10), side, 0.9, [y, 1.1], i * 5 + k);
            }
        }
    }
    for i in 0..if whole { 9 } else { 3 } {
        let p = Vec2::new(4. * odd(i) - 2., 100. + 5. * i as f32);
        if whole {
            cow(s, p, -FRAC_PI_2, high(p), i);
        } else {
            camel(s, p, -FRAC_PI_2, high(p));
        }
    }
    for i in 0..if whole { 30 } else { 3 } {
        let p = Vec2::new(-20. + 40. * odd(i), -24. + 30. * odd(i + 50));
        folk(s, &[(p.x, p.y)], y);
    }
    if whole {
        for i in 0..7 {
            let p = Vec2::new(-112. + 36. * i as f32, 140. - 5. * odd(i));
            thorn(s, p, high(p), 5. + 2. * odd(i));
        }
    }
}

/// Muxima, on the Kwanza. There's a fort at the top for shouting from and a church at the bottom for being sorry in. The river's at `+z`.
pub(super) fn kwanza(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [136., 124.];
    let shore = |p: Vec2| p.y - 58. - 5. * (0.04 * p.x).sin();
    let fort = Vec2::new(-46., -66.);
    let hill = |p: Vec2| ease(74., 22., p.distance(fort));
    let high = |p: Vec2| LOW + 2.4 * ease(3., -6., shore(p)) + 26. * hill(p);
    ground(s, half, [112, 102], high, |p, y, steep| {
        if y < LOW + 0.3 {
            return mix([122, 112, 82], [98, 108, 88], ease(0., 40., shore(p)));
        }
        let grass = mix([142, 156, 82], [172, 158, 92], 0.5 + 0.8 * slow(p, 0.05));
        mix(
            grass,
            [182, 128, 92],
            ease(0.5, 0.9, steep) + 0.6 * ease(26., 12., shore(p).abs()),
        )
    });
    let y = LOW + 2.4;
    church(s, Vec2::new(18., 22.), y);
    let top = LOW + 28.4;
    let c: Colour = [206, 192, 166];
    for side in sides([fort.x, fort.y, 30., 26.]) {
        s.walling(c, side, 1.8, [top - 3., top + 3.4]);
        s.merlons(c, side, top + 3.4, 3., [1.8, 1., 0.9]);
        s.taper(
            tone(c, 8),
            [side[0].x, side[0].y, 7., 7.],
            top - 4.,
            top + 4.4,
            [5.6, 5.6],
        );
    }
    s.block(WHITE, [fort.x, fort.y - 4., 14., 7.], top - 1., top + 3.);
    s.ridged(
        [176, 96, 66],
        [fort.x, fort.y - 4., 15., 8.4],
        top + 2.9,
        1.7,
    );
    for i in 0..if now { 16 } else { 8 } {
        let p = Vec2::new(44. + 15. * (i % 5) as f32, -42. + 18. * (i / 5) as f32);
        if now {
            s.block(
                [216, 202, 176],
                [p.x, p.y, 9., 7.],
                high(p) - 0.5,
                high(p) + 2.8,
            );
            s.ridged(
                if i % 2 == 0 { TIN } else { [176, 96, 66] },
                [p.x, p.y, 10., 8.],
                high(p) + 2.7,
                1.4,
            );
        } else {
            hut(s, p, high(p) - 0.1, 2.8);
        }
    }
    for i in 0..if now { 90 } else { 16 } {
        let p = Vec2::new(-8. + 56. * odd(i), 36. + 10. * odd(i + 90));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..6 {
        let p = Vec2::new(-90. + 34. * i as f32, 84. + 14. * odd(i));
        canoe(s, p, 0.3 * odd(i), LOW + 0.05);
    }
    for i in 0..30 {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(116., 104.) * (0.8 + 0.16 * odd(i));
        if shore(p) < -12. && p.distance(fort) > 40. && (p.x < -10. || p.y < -52.) {
            bush(s, p, high(p), 5. + 4. * odd(i), i);
        }
    }
}

/// Our Lady of Muxima. It means heart. People write her letters, and she's got thousands, and she's never late answering because nobody's asked when.
fn church(s: &mut Site, p: Vec2, y: f32) {
    let [x, z] = p.to_array();
    let trim: Colour = [96, 132, 176];
    s.block(WHITE, [x, z - 6., 12., 24.], y - 0.6, y + 7.);
    s.placed(Vec2::new(x, z - 6.), FRAC_PI_2, |s| {
        s.ridged([182, 102, 72], [0., 0., 23.2, 13.], y + 6.9, 3.2)
    });
    let gable = [
        (-6.2, 0.),
        (6.2, 0.),
        (6.2, 7.6),
        (3.2, 9.4),
        (0., 11.6),
        (-3.2, 9.4),
        (-6.2, 7.6),
    ]
    .map(|(u, v)| Vec2::new(u, v));
    s.relief(WHITE, Vec3::new(x, y, z + 6.), Vec2::Y, &gable, 0.5);
    s.block(WHITE, [x - 8.4, z + 3.6, 4.8, 4.8], y - 0.6, y + 11.);
    s.post(
        [182, 102, 72],
        Vec2::new(x - 8.4, z + 3.6),
        &[(3.5, y + 11.), (0., y + 14.6)],
        4,
    );
    for (u, v, w, h) in [
        (0., 0., 1.1, 3.4),
        (-3.2, 4.6, 0.5, 1.6),
        (3.2, 4.6, 0.5, 1.6),
        (0., 6., 0.6, 1.4),
    ] {
        s.patch(
            trim,
            Vec3::new(x + u, y + v - 0.2, z + 6.56),
            Vec2::Y,
            [-w - 0.2, w + 0.2],
            [0., h + 0.4],
        );
        s.patch(
            DARK,
            Vec3::new(x + u, y + v, z + 6.62),
            Vec2::Y,
            [-w, w],
            [0., h],
        );
    }
    s.patch(
        DARK,
        Vec3::new(x - 8.4, y + 8., z + 6.06),
        Vec2::Y,
        [-0.7, 0.7],
        [0., 2.],
    );
    s.block(trim, [x, z - 6., 12.1, 24.1], y - 0.2, y + 0.9);
}
