//! The Janelão cave, which means the big window. You go in at `-x`, it's a hundred metres high, and there's
//! a hole in the roof with a small wood under it, minding its own business.
use super::*;

const LIMESTONE: Colour = [198, 180, 150];
const DAMP: Colour = [168, 142, 114];
const DRY: Colour = [150, 142, 92];
const RIVER: Colour = [128, 128, 92];
/// Half the length of the gallery, half its width and how high it is.
const HALF: f32 = 80.;
const WIDE: f32 = 26.;
const HIGH: f32 = 96.;

pub(super) fn gallery(s: &mut Site) {
    let phase = s.phase.unwrap_or("stairs");
    s.block(
        [176, 150, 112],
        [0., 0., 2. * HALF + 30., 2. * WIDE + 8.],
        0.,
        LOW,
    );
    roof(s);
    mouths(s);
    river(s);
    teeth(s);
    wood(s);
    paintings(s);
    if phase == "painters" {
        folk(
            s,
            &[
                (-70., 19.),
                (-68., 18.4),
                (-72., 17.),
                (-62., 16.),
                (-66., 14.),
            ],
            LOW,
        );
        s.post(
            [226, 120, 54],
            Vec2::new(-65., 16.),
            &[(0.7, LOW), (0., 2.2)],
            5,
        );
    }
    if phase == "stairs" {
        for w in [(-88., 13.), (-56., 14.), (-30., 17.), (8., 15.), (40., 16.)].windows(2) {
            let [a, b] = [w[0], w[1]].map(|(x, z)| Vec2::new(x, z));
            s.strip([176, 146, 108], [a, b], [LOW - 0.1, LOW + 0.5], 1.8);
            for q in [-0.85, 0.85] {
                let off = Vec3::new(0., LOW + 1.5, q);
                s.rod(OAK, point(a, 0.) + off, point(b, 0.) + off, 0.06);
            }
        }
        folk(
            s,
            &[(-54., 14.), (-30., 17.), (-28., 16.8), (8., 15.)],
            LOW + 0.5,
        );
    }
}

/// Ribs of rock, end to end, each one a bit out of line with the last. Two of them have no top.
fn roof(s: &mut Site) {
    let n = s.steps(10, 8, 6);
    let m = s.steps(12, 10, 8);
    let step = 2. * HALF / n as f32;
    for i in 0..n {
        let x = -HALF + step * (i as f32 + 0.5);
        let open = (x - 20.).abs() < 20.;
        for k in 0..=m {
            let a = PI * k as f32 / m as f32;
            if open && (a - 0.5 * PI).abs() < 0.62 {
                continue;
            }
            let fat = 9. + 2.4 * odd(i * 17 + k);
            let out = 1. + 0.06 * (odd(i * 13 + k + 50) - 0.5);
            // Steeper than half a circle, since it's a crack that got ideas.
            let z = (WIDE + 0.8 * fat) * a.cos().signum() * a.cos().abs().powf(0.7) * out;
            let y = (HIGH + 0.6 * fat) * a.sin().powf(0.8) * out;
            let c = tone(
                if k % 3 == 1 { DAMP } else { LIMESTONE },
                8 * ((i + k) as i32 % 3) - 8,
            );
            let half = Vec3::X * (0.5 * step + 0.6);
            let at = Vec3::new(x, y.max(2.), z);
            s.beam(c, at - half, at + half, fat);
            // The dry wood on the hill outside.
            let t = odd(i * 7 + k + 90);
            if a.sin() > 0.55 {
                let top = at + Vec3::new(4. * t, 0.86 * fat, 0.4 * fat * a.cos());
                s.boulder(
                    tone(DRY, 12 * (k as i32 % 3) - 10),
                    Vec2::new(top.x, top.z),
                    top.y,
                    4. + 3. * t,
                );
            }
        }
        // Behind the ribs it's just hill.
        for side in [-1., 1.] {
            s.taper(
                tone(DRY, 10 * (i as i32 % 2)),
                [x, side * (WIDE + 26.), step + 0.4, 34.],
                0.,
                62. + 12. * odd(i + 40),
                [step, 12.],
            );
        }
    }
}

/// The two ends of the gallery, where the hill's been broken off and you can see how thick it is.
fn mouths(s: &mut Site) {
    let n = s.steps(17, 12, 8);
    for end in [-1., 1.] {
        let on = |i: usize, r: f32| {
            let a = PI * i as f32 / n as f32;
            Vec2::new(
                (WIDE + 7. + r) * a.cos().signum() * a.cos().abs().powf(0.7),
                (HIGH + 5. + r) * a.sin().max(0.).powf(0.8),
            )
        };
        let seed = if end > 0. { 900 } else { 960 };
        let inner = |i: usize| on(i, -8. - 3.5 * odd(i + seed));
        let outer = |i: usize| on(i, 8. + 3. * odd(i + seed + 30));
        for i in 0..n {
            let deep = 4. + 4. * odd(i + seed + 60);
            s.crest(
                tone(
                    if i % 4 == 1 { DAMP } else { LIMESTONE },
                    9 * (i as i32 % 3) - 9,
                ),
                Vec3::new(end * (HALF + 1.5), 0., 0.),
                Vec2::new(end, 0.),
                &[outer(i), outer(i + 1), inner(i + 1), inner(i)],
                deep,
            );
        }
    }
}

/// The Peruaçu, which did all this, and now it's only this big.
fn river(s: &mut Site) {
    let on = |i: usize| {
        let x = -95. + 19. * i as f32;
        let mid = -7. + 6. * (0.9 * i as f32).sin();
        [Vec2::new(x, mid - 3.4), Vec2::new(x, mid + 3.4)]
    };
    for i in 0..10 {
        let [a, b] = [on(i), on(i + 1)];
        s.polygon(RIVER, &[a[0], b[0], b[1], a[1]], 0.3, LOW + 0.09);
    }
}

/// The Dancer's Leg, which hangs down 28 m and has nearly touched nothing for a very long time, and some
/// small ones that are still practising.
fn teeth(s: &mut Site) {
    let n = s.steps(10, 8, 5);
    s.post(
        [222, 206, 176],
        Vec2::new(-34., 3.),
        &[
            (0., 61.),
            (0.7, 63.),
            (0.9, 70.),
            (1.9, 76.),
            (1.5, 80.),
            (2.6, 86.),
            (3.4, 90.),
            (3.4, 100.),
        ],
        n,
    );
    for i in 0..s.steps(22, 14, 6) {
        let x = -72. + 142. * odd(i + 300);
        if (x - 20.).abs() < 24. || (x + 34.).abs() < 6. {
            continue;
        }
        let z = -14. + 28. * odd(i + 400);
        let l = 4. + 9. * odd(i + 500);
        s.post(
            tone([214, 196, 164], 8 * (i as i32 % 3) - 8),
            Vec2::new(x, z),
            &[(0., 88. - l), (0.16 * l, 90.), (0.2 * l, 98.)],
            n,
        );
    }
    for i in 0..s.steps(12, 8, 4) {
        let p = Vec2::new(-60. + 130. * odd(i + 600), 6. + 15. * odd(i + 700));
        if (p.y - 15.).abs() < 3. {
            continue;
        }
        let h = 3. + 6. * odd(i + 800);
        s.post(
            [206, 184, 150],
            p,
            &[(0.3 * h, 0.4), (0.18 * h, 0.5 * h), (0., h)],
            n,
        );
    }
}

/// The wood under the hole. It gets the sun from about eleven until about one.
fn wood(s: &mut Site) {
    for i in 0..s.steps(20, 14, 8) {
        let p = Vec2::new(4. + 34. * odd(i + 60), -20. + 32. * odd(i + 70));
        if (p.y + 7.).abs() < 9. && i % 3 > 0 {
            continue;
        }
        s.tree(p, 0.3, 11. + 8. * odd(i + 80));
    }
    for i in 0..s.steps(16, 9, 0) {
        let p = Vec2::new(2. + 38. * odd(i + 160), -22. + 34. * odd(i + 170));
        s.boulder(TURF, p, LOW, 0.8 + 0.8 * odd(i + 180));
    }
}

/// Stripes, dots and a sun, in red and yellow and black, by the door. Nobody's sure who for.
fn paintings(s: &mut Site) {
    if !s.near() {
        return;
    }
    s.block(LIMESTONE, [-67., 22.6, 20., 3.], 0., 9.);
    let inks: [Colour; 3] = [[168, 62, 44], [214, 160, 62], [62, 48, 44]];
    for i in 0..9 {
        let x = -75. + 2. * i as f32;
        let y = 1.8 + 3.4 * odd(i + 210);
        for q in 0..3 {
            pane(
                s,
                inks[(i + q) % 3],
                Vec3::new(x + 0.42 * q as f32, y, 21.08 - 0.004 * q as f32),
                Vec2::NEG_Y,
                [0.24, 1.2 + 0.7 * odd(i * 3 + q)],
            );
        }
    }
    s.medal(inks[1], Vec3::new(-60.4, 6.4, 21.04), Vec2::NEG_Y, 1.1);
    s.medal(inks[0], Vec3::new(-60.4, 6.4, 21.), Vec2::NEG_Y, 0.6);
}
