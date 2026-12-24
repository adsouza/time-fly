//! The royal court of Tiébélé: houses of mud in the shape of an eight, square and round, inside one
//! wall. The women paint them in black, white and red, and polish them with a pebble.
//!
//! `+x` is east, `+z` south.
use super::tiebele_houses::HOUSES;
use super::*;

const GROUND: Colour = [186, 132, 94];
const RED: Colour = [152, 80, 56];

pub(super) fn court(s: &mut Site) {
    let early = s.phase == Some("early");
    s.with_finish(Finish::Plaster, |s| {
        for (i, h) in HOUSES.iter().enumerate() {
            let v = h.map(f32::from);
            let p = Vec2::new(v[0], v[1]) * 0.1;
            if early && p.length() > 38. {
                continue;
            }
            s.placed(p, v[4].to_radians(), |s| {
                yard(s, [0.1 * v[2], 0.1 * v[3]], i)
            });
        }
        // The map's outlines leave gaps where the lanes and the small yards are.
        for i in 0..100 {
            let p = Vec2::new(-49. + 10.8 * (i % 10) as f32, -49. + 10.8 * (i / 10) as f32);
            let p = p + Vec2::new(4. * (spread(i * 7) - 0.5), 4. * (spread(i * 3) - 0.5));
            let shut = HOUSES.iter().any(|h| {
                let q = Vec2::new(f32::from(h[0]), f32::from(h[1])) * 0.1;
                q.distance(p) < 5.6 + 0.05 * f32::from(h[2].max(h[3]))
            });
            if shut || p.length() > if early { 36. } else { 50. } || spread(i * 11) < 0.12 {
                continue;
            }
            let size = [6.4 + 2.6 * spread(i * 5), 4.6 + 2.8 * spread(i * 13)];
            s.placed(p, 0.8 * (spread(i) - 0.5), |s| yard(s, size, i));
        }
        wall(s, if early { 41. } else { 55. });
        // The red fig tree, and the flat stones under it where the elders sit.
        let tree = Vec2::new(if early { -46. } else { -57. }, 14.);
        s.tree(tree, 0., 10.);
        for k in 0..5 {
            let q = tree + radial(k, 5) * 1.7;
            s.block([132, 122, 112], [q.x, q.y, 1.2, 0.9], 0., LOW - 0.1);
        }
    });
}

/// One family's place: big outlines hold several rooms.
fn yard(s: &mut Site, [l, w]: [f32; 2], seed: usize) {
    if l.min(w) < 4.2 {
        round(s, Vec2::ZERO, 0.5 * l.min(w).max(2.8), seed);
        return;
    }
    if l.max(w) < 8. {
        square(s, [0., 0., l - 0.6, w - 0.6], seed);
        return;
    }
    let long = if l > w { Vec2::X } else { Vec2::Y };
    let (far, near) = (l.max(w), l.min(w));
    let r = (0.23 * near).clamp(1.7, 2.5);
    eight(s, -long * 0.27 * far - long.perp() * 0.12 * near, r, seed);
    let size = 0.36 * far;
    let q = long * 0.28 * far;
    square(s, [q.x, q.y, size.min(l), size.min(w - 0.4)], seed + 3);
    if near > 7. {
        round(s, long.perp() * 0.36 * near, 1.5, seed + 5);
    }
}

/// The old women's house: two rooms joined like an eight, the door low enough to make you bow.
fn eight(s: &mut Site, p: Vec2, r: f32, seed: usize) {
    let n = s.steps(16, 10, 6);
    let h = 2.5;
    for (q, r) in [(p - Vec2::X * 0.8 * r, r), (p + Vec2::X * 0.8 * r, 0.9 * r)] {
        s.post(
            GROUND,
            q,
            &[(1.04 * r, 0.), (0.95 * r, h), (0.95 * r, h + 0.3)],
            n,
        );
        bands(s, q, r, h, seed);
    }
    let front = p + Vec2::new(0.8 * r, 0.97 * r);
    s.panel(NIGHT, front, Vec2::Y, [0.7, 1.], LOW - 0.3);
}

fn round(s: &mut Site, p: Vec2, r: f32, seed: usize) {
    hut(s, [GROUND, STRAW], p, 0., [r, 2.4, 1.3 * r]);
    bands(s, p, r, 2.2, seed);
    s.panel(
        NIGHT,
        p + Vec2::Y * 0.98 * r,
        Vec2::Y,
        [0.7, 1.4],
        LOW - 0.3,
    );
}

/// Belts of black and white triangles round a wall, over a red foot.
fn bands(s: &mut Site, p: Vec2, r: f32, h: f32, seed: usize) {
    if !s.near() {
        return;
    }
    let n = s.steps(16, 10, 6);
    s.post(RED, p, &[(1.07 * r, 0.), (1.05 * r, LOW)], n);
    let c = if seed.is_multiple_of(2) { SOOT } else { KAOLIN };
    s.post(c, p, &[(1.04 * r, 0.44 * h), (1.03 * r, 0.5 * h)], n);
    if !s.full() {
        return;
    }
    let m = (TAU * r / 0.9) as usize;
    for i in 0..m {
        let way = radial(i, m);
        let c = if i % 2 == 0 { KAOLIN } else { SOOT };
        let high = 0.24 * h;
        let line = [[-0.4, 0.], [0.4, 0.], [0., high]].map(Vec2::from);
        s.relief(c, point(p + way * 0.985 * r, 0.56 * h), way, &line, 0.06);
    }
}

/// A young couple's square house: flat roof, a stair of notched wood, and patterns all round.
fn square(s: &mut Site, [x, z, l, w]: [f32; 4], seed: usize) {
    let h = 2.8;
    s.block(GROUND, [x, z, l, w], 0., h);
    if !s.near() {
        return;
    }
    s.room(GROUND, [x, z, l, w], 0.25, [h, h + 0.35], [[0.; 2]; 4]);
    s.block(RED, [x, z, l + 0.1, w + 0.1], 0., LOW);
    for (i, out) in WAYS.into_iter().enumerate() {
        let (far, long) = if i % 2 == 0 { (l, w) } else { (w, l) };
        let at = Vec2::new(x, z) + out * 0.5 * far;
        diamonds(s, at, out, long, seed + i);
        if i == 1 {
            s.panel(NIGHT, at + out * 0.03, out, [0.8, 1.6], LOW - 0.3);
        }
    }
    let q = Vec2::new(x - 0.3 * l, z + 0.5 * w);
    s.rod(PALM, point(q + Vec2::Y * 1.1, 0.), point(q, h + 0.5), 0.13);
}

/// Two rows of diamonds or of triangles on a wall.
fn diamonds(s: &mut Site, at: Vec2, out: Vec2, long: f32, seed: usize) {
    let step = if s.full() { 0.95 } else { 1.9 };
    let n = (long / step) as usize;
    for i in 0..n {
        let u = step * (i as f32 - 0.5 * (n - 1) as f32);
        for (k, y) in [1.35, 2.2].into_iter().enumerate() {
            let c = if (i + k + seed).is_multiple_of(2) {
                KAOLIN
            } else {
                SOOT
            };
            let (a, b) = (0.46 * step, 0.38);
            let line = if (seed + k).is_multiple_of(2) {
                vec![
                    Vec2::new(-a, 0.),
                    Vec2::new(0., -b),
                    Vec2::new(a, 0.),
                    Vec2::new(0., b),
                ]
            } else {
                vec![Vec2::new(-a, -b), Vec2::new(a, -b), Vec2::new(0., b)]
            };
            s.relief(c, point(at + out.perp() * u, y), out, &line, 0.05);
        }
    }
}

/// The wall round everything, not quite a circle, with one way in by the fig tree.
fn wall(s: &mut Site, r: f32) {
    let n = 40;
    let on = |i: usize| {
        let t = TAU * i as f32 / n as f32;
        Vec2::from_angle(t) * r * (1. + 0.05 * (3. * t).sin())
    };
    for i in 0..n {
        if i != 18 {
            mudwall(s, GROUND, [on(i), on(i + 1)], 0.4, [0., 1.9]);
        }
    }
}
