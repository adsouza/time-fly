//! Su Nuraxi at Barumini, the greatest tower-castle of old Sardinia, with its village of round
//! huts. `+x` runs east and `+z` south.
use super::*;

const BASALT: Colour = [112, 104, 98];
const OLD_BASALT: Colour = [128, 120, 108];
const THATCH: Colour = [164, 136, 88];
/// The middle of the four towers' block, from the model's.
const FORT: Vec2 = Vec2::new(-15., -1.);
/// The four towers round the first one.
const CORNERS: [(f32, f32); 4] = [(-10.4, -1.2), (0.8, -10.6), (10.6, 1.6), (-1.2, 10.8)];
/// The outer wall's towers.
const RING: [(f32, f32); 7] = [
    (-20., -6.),
    (-13., -19.),
    (3., -22.),
    (18., -13.),
    (21., 4.),
    (12., 18.),
    (-9., 19.),
];

pub(super) fn nuraghe(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| match s.phase {
        Some("tower") => {
            keep(s, BASALT, 18.6, true);
        }
        Some("fort") => {
            keep(s, BASALT, 19.4, true);
            bastion(s, 1.);
            huts(s, 14, true);
        }
        Some("village") => {
            keep(s, BASALT, 14.2, false);
            bastion(s, 0.72);
            outworks(s, 6.);
            huts(s, 52, true);
        }
        Some("ruin") => {
            keep(s, OLD_BASALT, 14., false);
            bastion(s, 0.5);
            outworks(s, 3.);
            huts(s, 52, false);
        }
        Some("hill") => {
            let line = [(27., 0.), (21., 5.), (13., 10.6), (5., 13.4), (0., 13.8)];
            s.placed(FORT, 0., |s| s.mound(GRASS, &line, 4.));
            let n = s.steps(40, 20, 8);
            s.strewn(OLD_BASALT, [0., 0., 76., 60.], 0., n, 1.2);
        }
        _ => {
            keep(s, OLD_BASALT, 14., false);
            bastion(s, 0.46);
            outworks(s, 2.4);
            huts(s, 52, false);
        }
    });
}

/// A round tower of great blocks leaning inward, laid in courses.
fn drum(s: &mut Site, c: Colour, p: Vec2, [foot, head]: [f32; 2], h: f32) {
    let n = s.steps(7, 4, 2);
    let mut line = Vec::new();
    for i in 0..n {
        let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let r = foot + (head - foot) * a;
        line.push((r, h * a));
        line.push((r - 0.12, h * b));
    }
    s.turn(c, p.into(), &line);
    let top = head + (foot - head) / n as f32 - 0.12;
    s.turn(c, p.into(), &[(top, h - 0.01), (0., h + 0.02)]);
}

/// A platform on stone brackets round the head of a tower.
fn crown(s: &mut Site, c: Colour, p: Vec2, r: f32, y: f32) {
    let n = s.steps(20, 12, 6);
    for i in 0..n {
        let out = radial(i, n);
        s.placed(p + out * (r + 0.1), out.to_angle(), |s| {
            s.block(c, [0., 0., 1.1, 0.4], y - 1.1, y);
        });
    }
    s.ring(c, p, [r - 0.4, r + 0.8], y, y + 1.2);
}

/// The first tower, 10 m across at its foot, with its door on the south. Its lowest room is open.
fn keep(s: &mut Site, c: Colour, h: f32, whole: bool) {
    let p = FORT;
    let inner = 2.4;
    let high = 7.7;
    let gap = 0.16;
    // The foot is a ring with a doorway; above the room it is solid.
    let n = s.steps(28, 18, 10);
    for k in 0..4 {
        let (lo, hi) = (2.1 * k as f32, 2.1 * (k + 1) as f32);
        let r = 5. - 0.9 * lo / h;
        let ends = if k == 0 {
            [0.5 * PI + gap, 2.5 * PI - gap]
        } else {
            [0., TAU]
        };
        let hollow = inner * (1. - (lo / high).powi(2)).max(0.09).sqrt();
        s.bow(c, p, [0.5 * (r + hollow), r - hollow], ends, n, [lo, hi]);
    }
    s.block(EARTH, [p.x, p.y, 4., 4.], 0., 0.6);
    let r = 5. - 0.9 * 8.4 / h;
    s.placed(p, 0., |s| {
        let line = [(r, 8.4), (4.1, h), (0., h + 0.05)];
        s.turn(c, [0., 0.], &line);
    });
    if whole {
        crown(s, c, p, 4.1, h - 1.2);
    }
    for y in [10.6, 14.4] {
        if y + 2. < h {
            let line = [(-0.35, 0.), (0.35, 0.), (0.25, 1.4), (-0.25, 1.4)].map(Vec2::from);
            let at = p + Vec2::Y * (5. - 0.9 * y / h - 0.05);
            s.relief(DARK, point(at, y), Vec2::Y, &line, 0.1);
        }
    }
}

/// Four towers joined by a wall round a small court with a well.
fn bastion(s: &mut Site, share: f32) {
    let c = if share > 0.7 { BASALT } else { OLD_BASALT };
    let whole = share >= 1.;
    let spots = CORNERS.map(|p| FORT + Vec2::from(p));
    for (i, p) in spots.into_iter().enumerate() {
        let h = if whole {
            17.
        } else {
            17. * share * (0.86 + 0.28 * spread(i))
        };
        drum(s, c, p, [5.2, 5.2 - 1.2 * h / 17.], h);
        if whole {
            crown(s, c, p, 4., h - 1.2);
        }
        let q = spots[(i + 1) % 4];
        let wall = 0.8 * h;
        let (a, b) = (p.lerp(q, 0.2), p.lerp(q, 0.8));
        // The way in was a door 7 m up, on the north-east.
        segment(&mut s.m, c, a, b, 0., wall, 3.4);
        if i == 1 && wall > 9. {
            let mid = (a + b) * 0.5;
            let mut out = (b - a).perp().normalize();
            if out.dot(mid - FORT) < 0. {
                out = -out;
            }
            let line = [(-0.6, 0.), (0.6, 0.), (0.45, 1.9), (-0.45, 1.9)].map(Vec2::from);
            s.relief(DARK, point(mid + out * 1.7, 7.), out, &line, 0.06);
        }
    }
    let well = FORT + Vec2::new(5., 5.6);
    s.ring(c, well, [0.7, 1.1], 0., 0.9);
}

/// The outer wall with its seven towers.
fn outworks(s: &mut Site, h: f32) {
    let c = if h > 4. { BASALT } else { OLD_BASALT };
    for (i, &p) in RING.iter().enumerate() {
        let (p, q) = (
            FORT + Vec2::from(p),
            FORT + Vec2::from(RING[(i + 1) % RING.len()]),
        );
        let top = h * (0.8 + 0.5 * spread(i));
        drum(s, c, p, [3.8, 3.5], top);
        if i == 3 {
            // A gap for the gate.
            segment(&mut s.m, c, p, p.lerp(q, 0.36), 0., 0.8 * top, 2.2);
            segment(&mut s.m, c, p.lerp(q, 0.62), q, 0., 0.8 * top, 2.2);
        } else {
            segment(&mut s.m, c, p, q, 0., 0.8 * top, 2.2);
        }
    }
}

/// Round huts crowded on the east of the castle: walls of stone and, in their day, roofs of poles
/// and branches.
fn huts(s: &mut Site, n: usize, roofed: bool) {
    let mut placed: Vec<(Vec2, f32)> = Vec::new();
    let mut i = 0;
    while placed.len() < n && i < 4000 {
        i += 1;
        let p = Vec2::new(
            -10. + 52. * spread(i * 7 + 3),
            62. * (spread(i * 11 + 5) - 0.5),
        );
        let r = 2.1 + 1.5 * spread(i * 13);
        let clear = p.distance(FORT) > 28.
            && p.x < 38. - r
            && p.y.abs() < 32. - r
            && placed.iter().all(|&(q, t)| p.distance(q) > r + t + 0.7);
        if clear {
            placed.push((p, r));
        }
    }
    for (k, (p, r)) in placed.into_iter().enumerate() {
        let door = TAU * spread(k * 3 + 1);
        let m = s.steps(12, 8, 5);
        let c = if roofed { BASALT } else { OLD_BASALT };
        let wall = if roofed { 2.2 } else { 0.7 + 1.1 * spread(k) };
        s.bow(
            c,
            p,
            [r - 0.3, 0.6],
            [door + 0.24, door + TAU - 0.24],
            m,
            [0., wall],
        );
        if roofed {
            s.with_finish(Finish::Timber, |s| {
                s.post(
                    THATCH,
                    p,
                    &[(r + 0.4, wall - 0.1), (0.15, wall + 1.1 * r)],
                    m,
                );
            });
        } else {
            s.block(OLD_BASALT, [p.x, p.y, 0.7, 0.7], 0., 0.62);
        }
    }
}
