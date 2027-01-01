//! Towns that've stopped. They were all the most important one, for a bit.
use super::*;

const CORAL: Colour = [232, 226, 210];
const BRICK: Colour = [166, 92, 66];

/// Suakin. They wanted a house so they went in the sea and got some. `+z` is south.
pub(super) fn suakin(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [236., 246.];
    let isle = |p: Vec2| (p / Vec2::new(192., 226.)).length() + 0.02 * (3. * p.y.atan2(p.x)).sin();
    let [near, far] = [Vec2::new(-132., 134.), Vec2::new(-214., 186.)];
    let bridge = |p: Vec2| {
        let t = ((p - near).dot(far - near) / (far - near).length_squared()).clamp(0., 1.);
        p.distance(near.lerp(far, t))
    };
    let main = |p: Vec2| p.distance(Vec2::new(-262., 222.)) - 62.;
    let high = |p: Vec2| {
        LOW + 1.5
            * ease(1.03, 0.98, isle(p))
                .max(ease(9., 6., bridge(p)))
                .max(ease(3., -3., main(p)))
    };
    ground(s, half, [118, 122], high, |p, y, _| {
        if y < LOW + 0.3 {
            return mix([92, 172, 166], [52, 126, 146], ease(1.02, 1.16, isle(p)));
        }
        mix([216, 196, 162], [192, 168, 134], 0.5 + 0.8 * slow(p, 0.05))
    });
    let y = LOW + 1.5;
    let mut i = 0;
    for a in 0..11 {
        for b in 0..13 {
            i += 1;
            let p = Vec2::new(
                -170. + 33. * a as f32 + 6. * odd(i),
                -198. + 33. * b as f32 + 6. * odd(i + 99),
            );
            if isle(p) > 0.9
                || p.distance(Vec2::new(0., 20.)) < 44.
                || p.distance(Vec2::new(-70., -70.)) < 30.
            {
                continue;
            }
            let rect = [p.x, p.y, 15. + 5. * odd(i + 7), 13. + 4. * odd(i + 8)];
            let h = [7.2, 10.6, 13.8][i % 3];
            match phase {
                "busy" => coral_house(s, rect, y, h, i),
                "left" if i % 3 == 0 => coral_house(s, rect, y, h, i),
                "now" if i % 29 == 5 => coral_house(s, rect, y, h, i),
                _ => coral_heap(s, rect, y, i),
            }
        }
    }
    mosque(s, Vec2::new(0., 20.), y, 17.);
    mosque(s, Vec2::new(-70., -70.), y, 14.);
    // The gate at the end of the little road. There wasn't a wall. They just liked having a gate.
    let g = near.lerp(far, 0.2);
    s.placed(g, 0.565, |s| {
        for z in [-5., 5.] {
            s.block(CORAL, [0., z, 6., 5.], y - 0.6, y + 7.);
        }
        s.block(CORAL, [0., 0., 6., 15.], y + 5., y + 8.);
        s.merlons(
            CORAL,
            [Vec2::new(3., -7.), Vec2::new(3., 7.)],
            y + 8.,
            2.2,
            [1.1, 0.6, 1.],
        );
    });
    boats_and_camels(s, phase, y);
}

/// Who's in. When it's busy there's ships, and when it isn't there's cats. There really are a lot of cats.
fn boats_and_camels(s: &mut Site, phase: &str, y: f32) {
    let busy = phase == "busy";
    for i in 0..if busy { 13 } else { 3 } {
        let a = -2.2 + 0.28 * i as f32;
        let p = Vec2::from_angle(a) * Vec2::new(212., 236.);
        dhow(s, p * Vec2::new(0.99, 0.96), a + FRAC_PI_2, LOW);
    }
    if busy {
        for i in 0..9 {
            camel(
                s,
                Vec2::new(-198. + 8.6 * i as f32, 176. - 5.5 * i as f32),
                -0.57,
                y,
            );
        }
    }
    for i in 0..if busy { 60 } else { 9 } {
        let p = Vec2::from_angle(2.4 * i as f32) * (8. + 20. * odd(i)) + Vec2::new(0., 52.);
        folk(s, &[(p.x, p.y)], y);
    }
    if !busy {
        for i in 0..s.steps(16, 0, 0) {
            let p = Vec2::new(-40. + 80. * odd(i), 60. + 30. * odd(i + 40));
            s.placed(p, TAU * odd(i + 9), |s| {
                let c = [[206, 142, 82], [62, 56, 54], [226, 220, 210]][i % 3];
                s.block(c, [0., 0., 0.5, 0.18], y + 0.12, y + 0.36);
                s.block(c, [0.28, 0., 0.18, 0.2], y + 0.28, y + 0.5);
                s.rod(
                    c,
                    Vec3::new(-0.24, y + 0.3, 0.),
                    Vec3::new(-0.42, y + 0.7, 0.),
                    0.03,
                );
            });
        }
    }
}

/// A white house made of coral, with wooden boxes stuck on so you can look out and nobody can look in.
fn coral_house(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, h: f32, i: usize) {
    s.block(
        tone(CORAL, (i % 3) as i32 * 4 - 4),
        [x, z, l, w],
        y - 0.6,
        y + h,
    );
    s.block(tone(CORAL, -14), [x, z, l - 1., w - 1.], y + h, y + h + 0.5);
    if !s.near() {
        return;
    }
    let wood: Colour = [112, 78, 54];
    for k in 0..(h / 3.4) as usize {
        let v = y + 1.2 + 3.3 * k as f32;
        for d in [-1., 1.] {
            if k == 0 {
                s.patch(
                    DARK,
                    Vec3::new(x, y, z + d * (0.5 * w + 0.04)),
                    Vec2::new(0., d),
                    [-0.8, 0.8],
                    [0., 2.6],
                );
            } else {
                for u in [-0.26, 0.26] {
                    s.block(
                        wood,
                        [x + u * l, z + d * (0.5 * w + 0.4), 2.4, 0.9],
                        v - 0.3,
                        v + 2.2,
                    );
                }
            }
        }
    }
}

/// The same house, a while after. Coral's very pretty but you've got to keep painting it.
fn coral_heap(s: &mut Site, rect: [f32; 4], y: f32, i: usize) {
    let [x, z, l, w] = rect;
    s.taper(
        tone(CORAL, -30),
        [x, z, l, w],
        y - 0.4,
        y + 0.9 + odd(i),
        [0.6 * l, 0.6 * w],
    );
    for (k, side) in sides([x, z, 0.8 * l, 0.8 * w]).into_iter().enumerate() {
        if !(i + k).is_multiple_of(3) {
            crumbly(
                s,
                tone(CORAL, -16),
                side,
                0.8,
                [y, 2.4 + 4. * odd(i + k)],
                i * 4 + k,
            );
        }
    }
}

/// A little white mosque with its tower. Somebody mended these.
fn mosque(s: &mut Site, p: Vec2, y: f32, h: f32) {
    let c: Colour = [240, 236, 224];
    s.block(c, [p.x, p.y, 24., 18.], y - 0.6, y + 5.);
    s.merlons(
        c,
        [p + Vec2::new(-11.6, 8.7), p + Vec2::new(11.6, 8.7)],
        y + 5.,
        2.4,
        [1.2, 0.5, 0.8],
    );
    s.dome_on(c, [p.x, p.y - 4.], y + 5., 3., 2.6);
    for k in 0..5 {
        let u = -8. + 4. * k as f32;
        s.patch(
            DARK,
            Vec3::new(p.x + u, y, p.y + 9.04),
            Vec2::Y,
            [-1., 1.],
            [0., 3.2],
        );
    }
    let t = p + Vec2::new(-15., 6.);
    s.post(
        c,
        t,
        &[
            (1.7, y - 0.6),
            (1.5, y + 0.66 * h),
            (2.1, y + 0.7 * h),
            (1.1, y + 0.7 * h + 0.4),
            (1., y + 0.88 * h),
            (0., y + h),
        ],
        8,
    );
}

/// Kerma. It's called a deffufa, and that's just a word for a big lump of mud. It's the biggest one and it's the oldest.
pub(super) fn kerma(s: &mut Site) {
    let busy = s.phase == Some("busy");
    let half = [132., 122.];
    let high = |p: Vec2| LOW + 0.9 + 0.3 * slow(p, 0.05);
    ground(s, half, [92, 86], high, |p, _, _| {
        if busy {
            mix([196, 158, 116], [176, 138, 98], 0.5 + 0.8 * slow(p, 0.06))
        } else {
            mix([202, 172, 138], [186, 154, 120], 0.5 + 0.8 * slow(p, 0.06))
        }
    });
    let y = LOW + 0.9;
    let mud: Colour = [168, 122, 86];
    // It goes up in lumps. It was solid all the way through, except for the stairs.
    let n = if busy { 1 } else { 5 };
    for i in 0..n {
        let w = 52. / n as f32;
        let z = -26. + w * (i as f32 + 0.5);
        let h = if busy {
            18.
        } else {
            [13.5, 16.2, 18., 15.4, 11.8][i]
        };
        for (k, (a, b)) in [(0., 0.36), (0.36, 0.7), (0.7, 1.)].into_iter().enumerate() {
            let l = 26.
                - 3.4 * k as f32
                - if busy {
                    0.
                } else {
                    2.4 * odd(i + 3 * k) * k as f32
                };
            s.taper(
                tone(mud, (i + k) as i32 % 3 * 5 - 5),
                [0., z, l, if busy { w - 2. * k as f32 } else { w }],
                if k == 0 { y - 0.6 } else { y + a * h },
                y + b * h,
                [l - 2.6, if busy { w - 2. * k as f32 - 1.4 } else { w }],
            );
        }
    }
    s.taper(
        tone(mud, -6),
        [16.5, 8., 12., 17.],
        y - 0.6,
        y + 7.4,
        [9., 14.],
    );
    for k in 0..s.steps(14, 7, 0) {
        let t = k as f32 / s.steps(14, 7, 1) as f32;
        s.block(
            tone(mud, 12),
            [-14.4, -18. + 24. * t, 2.6, 24. / s.steps(14, 7, 1) as f32],
            y - 0.4,
            y + 0.6 + 9. * t,
        );
    }
    if busy {
        kerma_town(s, y, high);
    } else {
        kerma_dig(s, y);
    }
}

/// Everybody who lived round it. The king had the really big hut.
fn kerma_town(s: &mut Site, y: f32, high: impl Fn(Vec2) -> f32) {
    s.post(
        [186, 146, 102],
        Vec2::new(-52., 12.),
        &[(8., y - 0.5), (7.6, y + 4.6)],
        20,
    );
    s.post(
        THATCH,
        Vec2::new(-52., 12.),
        &[(9.6, y + 4.2), (5., y + 8.6), (0., y + 12.)],
        20,
    );
    for i in 0..44 {
        let p =
            Vec2::from_angle(2.4 * i as f32) * (34. + 62. * (i as f32 / 44.)) * Vec2::new(1., 0.94);
        if p.distance(Vec2::new(-52., 12.)) < 15. || p.x.abs() < 24. && p.y.abs() < 36. {
            continue;
        }
        if i % 3 == 0 {
            hut(s, p, y - 0.1, 2.9);
        } else {
            mudhouse(s, tone(MUD, 6), [p.x, p.y, 8., 5.6], y, 3.);
        }
    }
    for i in 0..26 {
        // That's how you keep people out. You put the sticks in so the pointy end's theirs.
        let a = TAU * i as f32 / 26.;
        if i % 13 > 1 {
            let at = |a: f32| Vec2::from_angle(a) * Vec2::new(112., 103.);
            s.walling(
                tone(MUD, -8),
                [at(a), at(a + TAU / 26.)],
                2.,
                [y - 0.5, y + 3.6],
            );
        }
    }
    for i in 0..30 {
        let p = Vec2::new(-28. + 18. * odd(i), -30. + 64. * odd(i + 60));
        folk(s, &[(p.x, p.y)], y);
    }
    for i in 0..8 {
        let p = Vec2::new(28. + 14. * odd(i), 46. + 12. * odd(i + 5));
        cow(s, p, TAU * odd(i), high(p), i);
    }
}

/// What's left of them. It's only the bottoms of the walls, and you've got to imagine the tops.
fn kerma_dig(s: &mut Site, y: f32) {
    for i in 0..22 {
        let p = Vec2::from_angle(2.4 * i as f32) * (38. + 46. * (i as f32 / 22.));
        if p.x.abs() < 26. && p.y.abs() < 36. {
            continue;
        }
        if i % 4 == 0 {
            s.ring(tone(MUD, 8), p, [3.4, 4.], y - 0.4, y + 0.66);
        } else {
            for side in sides([p.x, p.y, 9., 6.4]) {
                s.walling(tone(MUD, 8), side, 0.7, [y - 0.4, y + 0.66]);
            }
        }
    }
    s.ring(
        tone(MUD, 14),
        Vec2::new(-52., 12.),
        [7., 8.],
        y - 0.4,
        y + 0.7,
    );
    folk(
        s,
        &[(-18., 6.), (-19., 8.), (-18.4, 10.), (-50., 24.), (8., 40.)],
        y,
    );
    for i in 0..9 {
        let p = Vec2::new(
            -108. + 24. * i as f32,
            if i % 2 == 0 { -102. } else { -96. },
        );
        if p.length() < 128. {
            palm(s, p, y, 9. + 3. * odd(i));
        }
    }
}

/// Old Dongola. It's got a church, and then it's got a palace, and then the palace is a mosque, and then it's sand.
pub(super) fn dongola(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [122., 110.];
    let hill = |p: Vec2| ease(52., 16., (p - Vec2::new(-34., -14.)).length());
    let high = |p: Vec2| {
        LOW + 1.
            + 5. * hill(p)
            + if phase == "now" {
                0.8 * slow(p, 0.06)
            } else {
                0.2 * slow(p, 0.06)
            }
    };
    ground(s, half, [92, 84], high, |p, _, _| sand(p));
    let y = LOW + 6.;
    throne(s, Vec2::new(-34., -14.), y, phase);
    church(s, Vec2::new(44., 20.), LOW + 1., phase == "kings");
    if phase != "kings" {
        // Those are for holy people. They look like somebody's put a cup down on them.
        for i in 0..7 {
            let p = Vec2::new(
                14. + 13. * (i % 4) as f32 + 4. * odd(i),
                -74. + 15. * (i / 4) as f32,
            );
            let v = high(p);
            let c = tone([196, 152, 108], (i % 3) as i32 * 6 - 6);
            s.block(c, [p.x, p.y, 6.4, 6.4], v - 0.7, v + 2.6);
            s.post(
                c,
                p,
                &[
                    (3.1, v + 2.4),
                    (2.9, v + 4.),
                    (2., v + 5.8),
                    (0.9, v + 7.),
                    (0., v + 7.4),
                ],
                s.steps(14, 10, 6),
            );
            s.patch(
                DARK,
                Vec3::new(p.x, v, p.y + 3.24),
                Vec2::Y,
                [-0.5, 0.5],
                [0., 1.7],
            );
        }
    }
    let n = if phase == "now" { 8 } else { 34 };
    for i in 0..n {
        let p = Vec2::new(-8. + 50. * odd(i), 34. + 34. * odd(i + 70));
        folk(s, &[(p.x, p.y)], high(p));
    }
    if phase != "now" {
        for i in 0..20 {
            let p = Vec2::new(
                -92. + 19. * (i % 10) as f32,
                74. + 16. * (i / 10) as f32 + 4. * odd(i),
            );
            if p.length() < 112. {
                mudhouse(s, tone(MUD, 8), [p.x, p.y, 9., 7.], high(p), 3.4);
            }
        }
    }
}

/// The king's hall. You had to go up the stairs to see him, so by the time you got there you were too puffed out to argue.
fn throne(s: &mut Site, at: Vec2, y: f32, phase: &str) {
    let c: Colour = [206, 166, 122];
    let old = phase == "now";
    s.taper(c, [at.x, at.y, 28., 18.], y - 2., y + 6.2, [26.6, 16.8]);
    if old {
        for (i, side) in sides([at.x, at.y, 26., 16.2]).into_iter().enumerate() {
            crumbly(s, tone(c, 6), side, 1.1, [y + 6.2, 4.6], 3 + i * 7);
        }
        s.block(tone(c, 6), [at.x - 8., at.y - 3., 9., 9.], y + 6., y + 11.);
    } else {
        s.block(tone(c, 8), [at.x, at.y, 26., 16.2], y + 6., y + 11.);
        s.block(tone(c, -4), [at.x, at.y, 24.8, 15.], y + 11., y + 11.3);
    }
    for k in 0..5 {
        let u = at.x - 10. + 5. * k as f32;
        if !old || (1..3).contains(&k) {
            s.light(
                DARK,
                Vec3::new(u, y + 7.2, at.y + if old { 1.56 } else { 8.16 }),
                Vec2::Y,
                [1.6, 2.8],
                false,
            );
        }
    }
    s.patch(
        DARK,
        Vec3::new(at.x + 7., y, at.y + 9.06),
        Vec2::Y,
        [-0.8, 0.8],
        [0., 2.3],
    );
    for k in 0..s.steps(12, 6, 3) {
        let n = s.steps(12, 6, 3) as f32;
        let t = k as f32 / n;
        s.block(
            tone(c, -10),
            [at.x + 15.6, at.y - 7. + 14. * t + 7. / n, 3., 14. / n],
            y - 1.6,
            y + 0.6 + 5.6 * t,
        );
    }
    if phase == "mosque" {
        s.post(
            tone(c, 12),
            at + Vec2::new(-11., 5.),
            &[(1.3, y + 11.), (1., y + 12.), (0., y + 12.6)],
            8,
        );
    } else {
        // A bit that sticks up on the corner, so it's the same height whoever's in.
        s.block(
            tone(c, 12),
            [at.x - 11., at.y - 5., 2., 2.],
            y + 10.,
            y + 12.6,
        );
    }
}

/// The church with the stone legs. The roof's gone but the legs haven't noticed.
fn church(s: &mut Site, at: Vec2, y: f32, whole: bool) {
    let grey: Colour = [152, 146, 146];
    let red: Colour = [176, 106, 78];
    for (i, side) in sides([at.x, at.y, 29., 24.]).into_iter().enumerate() {
        if whole {
            s.walling(WHITE, side, 1.1, [y - 0.6, y + 7.]);
        } else {
            crumbly(s, red, side, 1.1, [y, 1.6], 40 + i * 9);
        }
    }
    if whole {
        s.ridged([172, 112, 82], [at.x, at.y, 30., 11.], y + 9.4, 3.);
        s.block(WHITE, [at.x, at.y, 28.6, 9.6], y + 6., y + 9.5);
        s.block(tone(red, 10), [at.x, at.y, 28.8, 23.6], y + 6.9, y + 7.3);
        s.patch(
            DARK,
            Vec3::new(at.x + 6., y, at.y + 12.6),
            Vec2::Y,
            [-1., 1.],
            [0., 3.],
        );
        return;
    }
    for i in 0..16 {
        let p = at + Vec2::new(-10.5 + 3. * (i % 8) as f32, if i < 8 { -4.4 } else { 4.4 });
        let h = if i % 5 == 3 { 1.4 } else { 4.9 };
        s.post(
            tone(grey, (i % 3) * 5),
            p,
            &[(0.44, y - 0.5), (0.38, y + h)],
            8,
        );
        if h > 2. {
            s.block(tone(grey, 10), [p.x, p.y, 1.1, 1.1], y + h, y + h + 0.6);
        }
    }
}

/// Ouara. It's the king's, and it's got a wall all the way round, and then one year there wasn't any water. So they all went. Even him.
pub(super) fn ouara(s: &mut Site) {
    let court = s.phase == Some("court");
    let half = [184., 176.];
    let high = |p: Vec2| {
        LOW + 1. + 0.4 * slow(p, 0.04) + 16. * ease(-148., -172., p.y + 10. * (0.05 * p.x).sin())
    };
    ground(s, half, [110, 104], high, |p, _, steep| {
        let soil = mix([206, 142, 92], [184, 122, 78], 0.5 + 0.8 * slow(p, 0.05));
        mix(soil, [112, 86, 70], ease(0.3, 0.7, steep))
    });
    let y = LOW + 1.;
    for i in 0..40 {
        let at = |k: usize| Vec2::from_angle(TAU * (k as f32 + 10.5) / 40.) * 140.;
        if i == 39 {
            continue;
        }
        if court {
            s.walling(
                tone(BRICK, (i % 2) as i32 * 5),
                [at(i), at(i + 1)],
                1.6,
                [y - 0.8, y + 4.8],
            );
        } else if i % 9 != 4 {
            crumbly(s, BRICK, [at(i), at(i + 1)], 1.6, [y, 4.4], i * 5);
        }
    }
    ouara_palace(s, y, court);
    for i in 0..if court { 26 } else { 0 } {
        let p = Vec2::from_angle(2.4 * i as f32) * (62. + 50. * odd(i));
        if p.y < 40. || p.x.abs() > 24. {
            hut(s, p, high(p) - 0.1, 2.9);
        }
    }
    for i in 0..if court { 40 } else { 5 } {
        let p = Vec2::new(-16. + 32. * odd(i), 44. + 34. * odd(i + 80));
        folk(s, &[(p.x, p.y)], high(p));
    }
    for i in 0..s.steps(24, 24, 12) {
        let p =
            Vec2::from_angle(0.4 + 2.4 * i as f32) * Vec2::new(166., 150.) * (0.95 + 0.05 * odd(i));
        if p.y > -120. && (p.y < 100. || p.x.abs() > 60.) {
            thorn(s, p, high(p), 4. + 2. * odd(i));
        }
    }
}

/// The house, the looking-out tower, the talking hall, and the mosque outside.
fn ouara_palace(s: &mut Site, y: f32, court: bool) {
    let blocks = [
        ([-18., -22., 30., 18.], 8.4),
        ([24., -26., 24., 13.], 8.),
        ([-40., 12., 18., 24.], 4.6),
        ([40., 10., 20., 20.], 4.6),
        ([34., 158., 27., 25.], 5.),
    ];
    for (i, (rect, h)) in blocks.into_iter().enumerate() {
        if court {
            let [x, z, l, w] = rect;
            s.block(tone(BRICK, i as i32 * 4 - 8), rect, y - 0.8, y + h);
            s.block(
                [196, 156, 112],
                [x, z, l - 1.6, w - 1.6],
                y + h,
                y + h + 0.4,
            );
            for k in 0..(l / 5.) as usize {
                let u = x - 0.5 * l + 2.5 + 5. * k as f32;
                s.patch(
                    DARK,
                    Vec3::new(u, y, z + 0.5 * w + 0.04),
                    Vec2::Y,
                    [-0.6, 0.6],
                    [0.2, 2.5],
                );
            }
        } else {
            for (k, side) in sides(rect).into_iter().enumerate() {
                crumbly(
                    s,
                    tone(BRICK, i as i32 * 4 - 8),
                    side,
                    1.1,
                    [y, h],
                    i * 31 + k * 7,
                );
            }
        }
    }
    s.taper(
        tone(BRICK, 6),
        [2., -4., 7., 7.],
        y - 0.8,
        y + 14.,
        [5.4, 5.4],
    );
    if court {
        for i in 0..4 {
            let p = Vec2::new(21. + 9. * (i / 2) as f32, 149. + 18. * (i % 2) as f32);
            s.block(
                tone(BRICK, 8),
                [p.x - 7. + 9. * (i / 2) as f32, p.y, 1.4, 1.4],
                y + 4.,
                y + 7.4,
            );
        }
    }
}
