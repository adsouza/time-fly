//! The penitentiary at Port Arthur: a mill first, then a very big bedroom with bars, and now just the walls.
//! `+z` is the bay.
use super::*;

const BRICKS: Colour = [186, 122, 92];
const SANDSTONE: Colour = [206, 184, 146];
const SHINGLE: Colour = [122, 114, 106];
const L: f32 = 50.;
const W: f32 = 13.;
const TOP: f32 = 14.6;

pub(super) fn prison(s: &mut Site) {
    let phase = s.phase.unwrap_or("walls");
    s.block([178, 168, 148], [0., 0., 96., 30.], 0., LOW);
    let gutted = phase == "burnt" || phase == "walls";
    if gutted {
        shell(s, phase == "burnt");
    } else {
        s.block(BRICKS, [0., 0., L, W], 0., TOP);
        s.hipped(SHINGLE, [0., 0., L + 1.4, W + 1.4], [TOP - 0.1, TOP + 4.6]);
        for z in [-1., 1.] {
            windows(s, z, false);
        }
        for x in [-1., 1.] {
            for k in 0..4 {
                for q in [-3.6, 0., 3.6] {
                    pane(
                        s,
                        DARK,
                        Vec3::new(x * 0.5 * L, 1.8 + 3.4 * k as f32, q),
                        Vec2::X * x,
                        [1.1, 1.8],
                    );
                }
            }
        }
    }
    s.block(SANDSTONE, [0., 0., L + 0.5, W + 0.5], 0., 1.);
    match phase {
        "mill" => {
            wing(s, 32.4, 7.6);
            wheel(s, Vec2::new(-28.2, 0.));
            // The bit where people are the river.
            wing(s, -38.4, 8.4);
            for i in 0..5 {
                s.boulder(
                    [224, 212, 178],
                    Vec2::new(-20. + 1.6 * i as f32, 9.6),
                    LOW - 0.2,
                    0.7,
                );
            }
            folk(
                s,
                &[(-18., 11.), (-14., 10.4), (6., 10.), (30., 12.), (31., 11.)],
                LOW,
            );
        }
        "beds" => {
            wing(s, 32.4, 7.6);
            wing(s, -32.4, 9.6);
            s.block(SANDSTONE, [32.4, 0., 5., 5.], 7., 15.);
            for v in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                s.medal(LIME, point(Vec2::new(32.4, 0.) + 2.52 * v, 13.), v, 1.2);
                let a = point(Vec2::new(32.4, 0.) + 2.62 * v, 13.);
                s.rod(DARK, a, a + Vec3::Y * 0.9, 0.06);
                s.rod(DARK, a, a + point(0.6 * v.perp(), 0.1), 0.06);
            }
            s.taper(SHINGLE, [32.4, 0., 5.8, 5.8], 14.9, 18.6, [0.3, 0.3]);
            for k in 0..3 {
                for i in 0..s.steps(8, 5, 0) {
                    s.figure(
                        [214, 186, 84],
                        Vec2::new(-20. + 2. * i as f32, 9.6 + 1.6 * k as f32),
                        LOW,
                        1.7,
                    );
                }
            }
            folk(s, &[(-24., 11.), (0., 12.)], LOW);
        }
        "burnt" => {
            for i in 0..16 {
                let p = Vec2::new(-22. + 44. * odd(i), -4.6 + 9.2 * odd(i + 8));
                s.boulder([70, 64, 62], p, 0.5, 0.7 + 0.7 * odd(i + 1));
            }
        }
        _ => {
            s.block(TURF, [0., 17., 96., 4.], 0., LOW + 0.05);
            // Steel sticks, so that it stays exactly as fallen down as it is.
            for i in 0..7 {
                let x = -22. + 7.33 * i as f32;
                s.beam(
                    [104, 108, 110],
                    Vec3::new(x, 0.6, 0.),
                    Vec3::new(x, 12.6, 0.),
                    0.3,
                );
                for z in [-6., 6.] {
                    s.beam(
                        [104, 108, 110],
                        Vec3::new(x, 9., 0.),
                        Vec3::new(x, 11.6, z),
                        0.2,
                    );
                }
            }
            folk(
                s,
                &[(-12., 10.), (-11., 11.), (8., 12.), (24., 10.), (25., 9.6)],
                LOW,
            );
        }
    }
    for x in [-44., 44.] {
        s.tree(Vec2::new(x, -19.), 0., 12.);
    }
}

fn windows(s: &mut Site, side: f32, open: bool) {
    let n = 14;
    for i in 0..n {
        let x = L * ((i as f32 + 0.5) / n as f32 - 0.5);
        for k in 0..4 {
            let at = Vec3::new(x, 1.9 + 3.3 * k as f32, side * 0.5 * W);
            let out = Vec2::new(0., side);
            pane(s, SANDSTONE, at - Vec3::Y * 0.2, out, [1.5, 2.1]);
            pane(s, DARK, at + point(0.06 * out, 0.), out, [1., 1.7]);
            if s.near() && !open {
                for q in [-0.25, 0.25] {
                    pane(
                        s,
                        SANDSTONE,
                        at + Vec3::new(q, 0., 0.1 * side),
                        out,
                        [0.07, 1.7],
                    );
                }
            }
        }
    }
}

/// Four walls with the sky inside. Real holes for windows, so that you can fly in one and out of another.
fn shell(s: &mut Site, burnt: bool) {
    let n = 14;
    let step = L / n as f32;
    let c = if burnt {
        tone(BRICKS, -46)
    } else {
        tone(BRICKS, 6)
    };
    for side in [-1., 1.] {
        let z = side * (0.5 * W - 0.4);
        for i in 0..=n {
            let x = -0.5 * L + step * i as f32;
            let top = TOP - if side < 0. { 1.6 } else { 0.8 } * odd(i + 3 * (side > 0.) as usize);
            s.block(
                c,
                [x.clamp(-0.5 * L + 0.6, 0.5 * L - 0.6), z, step - 1.1, 0.8],
                0.,
                top,
            );
        }
        for i in 0..n {
            let x = L * ((i as f32 + 0.5) / n as f32 - 0.5);
            for k in 0..5 {
                let lo = if k == 0 { 0. } else { 0.4 + 3.3 * k as f32 };
                let hi = (1.9 + 3.3 * k as f32).min(TOP - 1.2);
                if k == 4 && (i + (side > 0.) as usize).is_multiple_of(3) {
                    continue;
                }
                s.block(c, [x, z, 1.2, 0.78], lo, hi.max(lo + 0.3));
            }
        }
    }
    for x in [-1., 1.] {
        s.block(c, [x * (0.5 * L - 0.4), 0., 0.8, W - 0.8], 0., TOP - 1.);
        for k in 0..4 {
            for q in [-3.6, 0., 3.6] {
                pane(
                    s,
                    DARK,
                    Vec3::new(x * 0.5 * L, 1.8 + 3.3 * k as f32, q),
                    Vec2::X * x,
                    [1.1, 1.8],
                );
            }
        }
    }
    // The little cells were on the bottom two floors, and there's a bit of them left.
    for i in 0..19 {
        let x = -22.4 + 2.49 * i as f32;
        s.block(tone(c, 14), [x, 0., 0.3, 5.6], 0.6, 2. + 1.6 * odd(i));
    }
    s.block(tone(c, 14), [0., 0., 45., 0.4], 0.6, 2.6);
}

fn wing(s: &mut Site, x: f32, h: f32) {
    s.block(SANDSTONE, [x, 0., 14., 11.], 0., h);
    s.hipped(SHINGLE, [x, 0., 15., 12.], [h - 0.1, h + 3.4]);
    for side in [-1., 1.] {
        for k in 0..(h / 3.6) as usize {
            for q in [-4.6, 0., 4.6] {
                pane(
                    s,
                    DARK,
                    Vec3::new(x + q, 1.6 + 3.4 * k as f32, side * 5.5),
                    Vec2::new(0., side),
                    [1.1, 1.8],
                );
            }
        }
    }
}

/// Thirty-five feet of water wheel. There wasn't nearly enough water.
fn wheel(s: &mut Site, p: Vec2) {
    let hub = Vec3::new(p.x, 5.9, p.y);
    let n = s.steps(20, 14, 9);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| {
            let t = TAU * k as f32 / n as f32;
            5.3 * Vec3::new(0., t.sin(), t.cos())
        });
        for x in [-1., 1.] {
            s.beam(OAK, hub + a + Vec3::X * x, hub + b + Vec3::X * x, 0.34);
            if i % 2 == 0 {
                s.beam(OAK, hub + Vec3::X * x, hub + a + Vec3::X * x, 0.2);
            }
        }
        s.beam(OAK, hub + a - Vec3::X, hub + a + Vec3::X, 0.4);
    }
    s.beam(DARK, hub - Vec3::X * 3., hub + Vec3::X * 3.4, 0.5);
    s.block(SANDSTONE, [p.x - 2.6, p.y, 1.2, 3.], 0., 6.4);
}
