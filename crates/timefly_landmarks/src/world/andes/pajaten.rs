//! Gran Pajatén: round stone buildings on terraces in the cloud forest, with people, condors and
//! zigzags set into their walls in thin slates. `+x` runs east.
use super::*;

const SLATE: Colour = [128, 124, 112];
const PALE: Colour = [186, 178, 156];
const LEDGE: Colour = [158, 152, 136];
const SANDSTONE: Colour = [180, 92, 66];
const WET: Colour = [94, 112, 74];

/// The terraces from the lowest to the highest: middle, size and top.
const STEPS: [([f32; 4], f32); 4] = [
    ([0., 0., 108., 84.], 2.2),
    ([3., 2., 88., 66.], 4.4),
    ([6., 5., 64., 48.], 6.4),
    ([8., 9., 36., 28.], 8.2),
];
/// The main buildings: where each stands, its radius and the terrace under it.
const HOMES: [([f32; 2], f32, usize); 14] = [
    ([4., 8.], 7.2, 3),
    ([19., 11.], 5.4, 3),
    ([-16., -5.], 6.4, 2),
    ([-17., 14.], 5., 2),
    ([30., -8.], 5.2, 2),
    ([8., -12.], 5., 2),
    ([-34., -14.], 5.6, 1),
    ([-33., 8.], 4.8, 1),
    ([-30., 25.], 4.2, 1),
    ([40., 22.], 4., 1),
    ([-46., 28.], 3.4, 0),
    ([-47., -30.], 4., 0),
    ([20., -36.], 3.8, 0),
    ([46., -33.], 3.6, 0),
];

pub(super) fn terraces(s: &mut Site) {
    let whole = s.phase == Some("lived");
    let lost = s.phase == Some("lost");
    let stone = if lost { WET } else { SLATE };
    let mut lo = 0.;
    for (i, (at, top)) in STEPS.into_iter().enumerate() {
        let c = if lost || i % 2 == 0 { stone } else { LEDGE };
        let turf = if lost { MOSS } else { GRASS };
        s.taper(c, at, lo, top - 0.12, [at[2] - 0.7, at[3] - 0.7]);
        s.block(
            turf,
            [at[0], at[1], at[2] - 0.8, at[3] - 0.8],
            top - 0.14,
            top,
        );
        lo = top - 0.02;
    }
    // One stair climbs from the north through every terrace.
    for (i, (at, top)) in STEPS.into_iter().enumerate() {
        let low = if i == 0 { 0. } else { STEPS[i - 1].1 };
        let edge = at[1] - 0.5 * at[3];
        let a = Vec3::new(6., low, edge - 3.);
        s.climb(LEDGE, a, Vec3::new(6., top, edge + 0.4), 3.4, low);
    }
    for (i, ([x, z], r, step)) in HOMES.into_iter().enumerate() {
        let p = Vec2::new(x, z);
        let lo = STEPS[step].1;
        home(s, p, r, lo, i, stone);
        if whole {
            let top = lo + if r > 4.5 { 4.4 } else { 3. };
            s.cone(p, r + 0.9, [top - 0.1, 1.15 * r]);
        }
    }
    let trees = match s.phase {
        Some("lost") => 130,
        Some("lived") => 20,
        _ => 34,
    };
    s.forest([0., 0., 112., 88.], trees, [5., 13.], |p| {
        let clear = HOMES.iter().all(|h| p.distance(h.0.into()) > h.1 + 2.);
        let step = STEPS.iter().rposition(|(at, _)| {
            let d = (p - Vec2::new(at[0], at[1])).abs();
            d.x < 0.5 * at[2] - 1. && d.y < 0.5 * at[3] - 1.
        });
        let open = clear && (lost || step.is_none_or(|k| k == 0));
        open.then(|| step.map_or(0., |k| STEPS[k].1))
    });
}

/// A round building: a drum with pictures in slate, a ledge, and a second drum set back on it.
fn home(s: &mut Site, p: Vec2, r: f32, lo: f32, i: usize, stone: Colour) {
    let tall = r > 4.5;
    let (mid, top) = (lo + 1.9, lo + if tall { 4. } else { 2.6 });
    let n = s.steps(22, 12, 7);
    s.post(stone, p, &[(r, lo), (r, mid)], n);
    s.post(LEDGE, p, &[(r + 0.4, mid), (r + 0.4, mid + 0.22)], n);
    // The door looks north, where the stair comes up.
    let way = -0.5 * PI + 0.5 * (spread(i) - 0.5);
    s.round_wall(stone, p, [r - 0.35, 0.7], [mid + 0.2, top], way, 1.2);
    let foot = p + Vec2::from_angle(way) * (r + 2.2);
    let head = p + Vec2::from_angle(way) * (r + 0.2);
    let steps = 4;
    for k in 0..steps {
        let t = (k as f32 + 0.5) / steps as f32;
        let q = foot.lerp(head, t);
        s.block(LEDGE, [q.x, q.y, 1.5, 1.1], lo - 0.1, lo + 2. * (t + 0.1));
    }
    if s.phase == Some("lost") || !s.near() {
        return;
    }
    if tall {
        pictures(s, p, r, [lo, mid], way, i);
    } else {
        zigzag(s, p, r, [lo + 0.7, 0.6], way);
    }
}

/// Points on the face of a drum: `u` metres round from its door and `y` up.
fn on_drum(p: Vec2, r: f32, way: f32, u: f32, y: f32) -> Vec3 {
    point(p + Vec2::from_angle(way + u / r) * (r + 0.05), y)
}

fn zigzag(s: &mut Site, p: Vec2, r: f32, [lo, h]: [f32; 2], way: f32) {
    let long = (TAU * r - 2.6).max(1.);
    let n = (long / 0.8) as usize;
    for i in 0..n {
        let u = |k: usize| 1.3 + long * k as f32 / n as f32;
        let y = |k: usize| lo + if k.is_multiple_of(2) { 0. } else { h };
        let [a, b] = [i, i + 1].map(|k| on_drum(p, r, way, u(k), y(k)));
        s.rod(PALE, a, b, 0.07);
    }
}

/// Squatting people with stone heads and spread condors by turns round a drum, over a zigzag.
fn pictures(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2], way: f32, k: usize) {
    zigzag(s, p, r, [lo + 0.12, 0.28], way);
    let long = TAU * r - 3.6;
    let n = (long / 2.4) as usize;
    let at = |u: f32, y: f32| on_drum(p, r, way, u, y);
    let y = lo + 0.62;
    let h = hi - y;
    for i in 0..n {
        let u = 1.8 + long * (i as f32 + 0.5) / n as f32;
        let mut line = |pts: &[[f32; 2]]| {
            for w in pts.windows(2) {
                let [a, b] = [w[0], w[1]].map(|q| at(u + q[0], y + q[1] * h));
                s.rod(PALE, a, b, 0.06);
            }
        };
        if (i + k).is_multiple_of(2) {
            line(&[
                [-0.55, 0.05],
                [-0.45, 0.4],
                [0., 0.32],
                [0.45, 0.4],
                [0.55, 0.05],
            ]);
            line(&[[0., 0.32], [0., 0.66]]);
            line(&[[-0.55, 0.9], [-0.42, 0.6], [0.42, 0.6], [0.55, 0.9]]);
            let q = at(u, 0.);
            let head = (q.xz() - p).normalize() * 0.1 + q.xz();
            s.post(
                SANDSTONE,
                head,
                &[
                    (0.13, y + 0.7 * h),
                    (0.2, y + 0.84 * h),
                    (0.1, y + 0.98 * h),
                ],
                6,
            );
        } else {
            line(&[
                [-0.85, 0.3],
                [-0.6, 0.72],
                [0., 0.56],
                [0.6, 0.72],
                [0.85, 0.3],
            ]);
            line(&[[-0.5, 0.3], [-0.4, 0.62]]);
            line(&[[0.5, 0.3], [0.4, 0.62]]);
            line(&[[-0.22, 0.04], [0., 0.56], [0.22, 0.04]]);
            line(&[[0., 0.56], [0., 0.9], [0.18, 0.84]]);
        }
    }
}
