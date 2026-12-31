//! Kuk, in a high wet valley: somebody had to be first to dig a ditch, and it was here. `x` runs along it.
use super::*;

const SOIL: Colour = [82, 66, 54];
const WET: Colour = [92, 116, 112];
const GRASS: Colour = [128, 152, 84];

pub(super) fn garden(s: &mut Site) {
    let phase = s.phase.unwrap_or("kawelka");
    match phase {
        "pits" => {
            // Holes, posts, and something planted by each one, to see what it does.
            floor(s, GRASS, &[]);
            for i in 0..s.steps(46, 30, 14) {
                let p = Vec2::new(-40. + 80. * odd(i), -26. + 52. * odd(i + 60));
                s.block(SOIL, [p.x, p.y, 2. + odd(i), 1.6], LOW - 0.2, LOW + 0.05);
                if i % 3 == 0 {
                    s.rod(
                        OAK,
                        point(p + Vec2::X * 1.3, 0.3),
                        point(p + Vec2::X * 1.4, 2.2),
                        0.07,
                    );
                }
                taro(s, p, LOW, 0.7 + 0.4 * odd(i));
            }
            folk(s, &[(-10., 4.), (-8., 5.), (16., -9.), (24., 12.)], LOW);
        }
        "mounds" => {
            floor(s, GRASS, &[]);
            for i in 0..9 {
                for k in 0..6 {
                    let p = Vec2::new(
                        -36. + 9. * i as f32 + 2. * (k % 2) as f32,
                        -23. + 9. * k as f32,
                    );
                    s.post(
                        SOIL,
                        p,
                        &[(2.6, 0.5), (1.9, 1.), (0., 1.35)],
                        s.steps(10, 7, 5),
                    );
                    if (i + k) % 3 == 0 {
                        banana(s, p, 1.2, 3.8 + odd(i + k));
                    } else {
                        taro(s, p, 1.2, 0.9);
                    }
                }
            }
            folk(
                s,
                &[(-14., 8.), (-13., 10.), (5., -8.), (22., 3.), (31., -14.)],
                LOW,
            );
        }
        _ => {
            let old = phase == "ditches";
            floor(s, tone(SOIL, 26), &[-30., -15., 0., 15., 30.]);
            for i in 0..6 {
                for k in 0..4 {
                    let [x, z] = [-37.5 + 15. * i as f32, -21. + 14. * k as f32];
                    s.block(SOIL, [x, z, 11., 10.6], LOW, LOW + 0.42);
                    for q in 0..s.steps(12, 8, 4) {
                        let p = Vec2::new(
                            x - 4. + 2.7 * (q % 4) as f32,
                            z - 3.4 + 3.4 * (q / 4) as f32,
                        );
                        match (i + 2 * k) % 4 {
                            0 => banana(s, p, LOW + 0.3, 3.6 + odd(q + i)),
                            1 => cane(s, p, LOW + 0.3),
                            _ => taro(s, p, LOW + 0.4, 0.9),
                        }
                    }
                }
            }
            if old {
                folk(
                    s,
                    &[(-7., 0.4), (-6., -1.), (9., 14.2), (22., -14.), (-23., 14.)],
                    LOW,
                );
            } else {
                for (x, z) in [(-30., -36.), (-14., -37.), (22., -36.)] {
                    hut(s, [x, z, 9., 6.], 0., 2.);
                }
                folk(
                    s,
                    &[
                        (-7., 0.4),
                        (-6., -1.),
                        (9., 14.2),
                        (-13., -32.),
                        (-15., -31.),
                        (22., -31.),
                    ],
                    LOW,
                );
            }
        }
    }
    for i in 0..12 {
        s.tree(
            Vec2::new(-48. + 8.8 * i as f32, 35. + 4. * odd(i)),
            0.,
            8. + 4. * odd(i + 2),
        );
    }
}

/// The wet ground, with ditches cut across it at each `x` and one long one down the middle.
fn floor(s: &mut Site, c: Colour, cuts: &[f32]) {
    if cuts.is_empty() {
        s.block(c, [0., 0., 94., 62.], 0., LOW);
        return;
    }
    s.block(WET, [0., 0., 94., 62.], 0., 0.63);
    let mut from = -47.;
    for x in cuts.iter().copied().chain([48.]) {
        let to = x - 1.;
        for z in [-15.7, 15.7] {
            s.block(c, [0.5 * (from + to), z, to - from, 29.], 0., LOW + 0.3);
        }
        from = x + 1.;
    }
}

/// Taro: big leaves like ears, listening for rain.
fn taro(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let c = [86, 138, 76];
    let n = s.steps(5, 3, 3);
    for i in 0..n {
        let v = Vec2::from_angle(TAU * i as f32 / n as f32 + p.x);
        let part = s.m.part(c);
        let [a, b] = [
            point(p + 0.2 * v, lo + h),
            point(p + (0.3 + h) * v, lo + 0.72 * h),
        ];
        let w = 0.36 * h * point(v.perp(), 0.);
        let mid = 0.5 * (a + b);
        face(part, &[a, mid - w, b, mid + w], Vec3::Y);
        face(part, &[a, mid + w, b, mid - w], Vec3::NEG_Y);
        s.rod(tone(c, 20), point(p, lo - 0.1), a, 0.04);
    }
}

fn banana(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    s.post([150, 158, 104], p, &[(0.2, lo), (0.13, lo + 0.7 * h)], 6);
    let n = s.steps(7, 5, 4);
    let top = point(p, lo + 0.68 * h);
    for i in 0..n {
        let v = Vec2::from_angle(TAU * i as f32 / n as f32 + p.y);
        let [b, c] = [
            top + point(0.9 * v, 0.34 * h),
            top + point(1.9 * v, 0.12 * h),
        ];
        let w = 0.32 * point(v.perp(), 0.);
        let part = s.m.part([122, 164, 78]);
        face(part, &[top, b - w, c, b + w], Vec3::Y);
        face(part, &[top, b + w, c, b - w], Vec3::NEG_Y);
    }
}

fn cane(s: &mut Site, p: Vec2, lo: f32) {
    for i in 0..s.steps(6, 4, 2) {
        let q = p + 0.6 * Vec2::new(odd(i) - 0.5, odd(i + 9) - 0.5);
        s.rod(
            [168, 176, 96],
            point(q, lo),
            point(q + 0.3 * Vec2::from_angle(i as f32), lo + 2.6),
            0.06,
        );
    }
}
