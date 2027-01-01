//! Zamość Town Hall: three floors with a crown of stone lace, a tower 52 m high, and stairs like a lady's fan,
//! which came last. `+x` runs along the front and `+z` is south, over the square.
use super::super::moravia::standing;
use super::*;

const WALL: Colour = [224, 160, 124];
const TRIM: Colour = [246, 238, 220];
const LEAD: Colour = [98, 126, 112];
const L: f32 = 32.;
const W: f32 = 22.;

pub(super) fn hall(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [0., 8., L + 12., W + 38.], 0., LOW);
    s.with_finish(Finish::Plaster, |s| {
        if phase == "first" {
            block(s, 11., &[[1.4, 2.6], [6., 3.2]]);
            s.ridged(TILES, [0., 0., L + 1., W + 1.], 11., 6.);
        } else {
            block(s, 15.6, &[[1.4, 2.6], [6., 3.2], [11., 2.8]]);
            attic(s, 15.6);
        }
        tower(s, phase);
        if phase == "now" {
            fan(s);
        }
    });
}

fn block(s: &mut Site, top: f32, rows: &[[f32; 2]]) {
    s.block(WALL, [0., 0., L, W], 0., top);
    for y in [5., 10., top - 0.6] {
        s.block(TRIM, [0., 0., L + 0.7, W + 0.7], y, y + 0.5);
    }
    for v in SIDES {
        let [far, long, n] = if v.x == 0. { [W, L, 7.] } else { [L, W, 4.] };
        for u in bays(long, n as usize) {
            let p = v * (0.5 * far + 0.06) + v.perp() * u;
            for [y, h] in rows {
                if v == Vec2::Y && *y < 5. {
                    s.light(TRIM, point(p, LOW), v, [3.7, 4.2], false);
                    s.light(DARK, point(p + v * 0.06, LOW), v, [3., 3.8], false);
                    continue;
                }
                s.square_pane(TRIM, point(p, *y - 0.2), v, [2.4, h + 0.7]);
                s.square_pane(PANE, point(p + v * 0.06, *y), v, [1.6, *h]);
            }
            let q = p + v.perp() * 0.5 * long / n;
            for (lo, hi) in [(5.5, 10.), (10.5, top - 0.6)] {
                if hi > lo + 1. {
                    s.square_pane(TRIM, point(q, lo), v, [0.7, hi - lo]);
                }
            }
        }
    }
}

/// A false wall round the roof, with niches below and curls and points on top. It hides the roof, and it was
/// meant to stop a fire.
fn attic(s: &mut Site, lo: f32) {
    s.taper(TILES, [0., 0., L - 1., W - 1.], lo, lo + 2.4, [L - 14., 1.]);
    let c = [0.5 * (L - 0.7), 0.5 * (W - 0.7)];
    let ring =
        [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[x, z]| Vec2::new(x * c[0], z * c[1]));
    ringed(s, WALL, &ring, [lo, lo + 3.6], 0.7, false);
    ringed(s, TRIM, &ring, [lo + 3.6, lo + 4.], 1., false);
    for v in SIDES {
        let [far, long] = if v.x == 0. { [W, L] } else { [L, W] };
        let n = (long / 2.6).round() as usize;
        for (i, u) in bays(long - 0.6, n).enumerate() {
            let p = v * (0.5 * far + 0.04) + v.perp() * u;
            s.light(TRIM, point(p, lo + 0.7), v, [1.5, 2.4], false);
            let q = p - v * 0.4;
            if i % 2 == 0 {
                s.steep(TRIM, q, [0.45, lo + 4., lo + 6.6], 4);
            } else {
                let curl = [[0.9, 0.], [0.8, 0.9], [0., 1.7], [-0.8, 0.9], [-0.9, 0.]];
                standing(s, TRIM, point(q, lo + 3.9), v, &curl.map(Vec2::from), 0.3);
            }
        }
    }
}

fn tower(s: &mut Site, phase: &str) {
    let p = Vec2::new(0., 0.5 * W - 2.4);
    let square = if phase == "first" { 21. } else { 27. };
    s.block(WALL, [p.x, p.y, 7.4, 7.4], 0., square);
    for y in [16., 21.6, square - 0.5] {
        if y < square {
            s.block(TRIM, [p.x, p.y, 8.1, 8.1], y, y + 0.5);
        }
    }
    s.louvres(p, 3.76, [1., 1.8, 17.2, 3.4], false);
    if phase == "first" {
        s.steep(TILES, p, [5.4, square, 29.], 4);
        return;
    }
    s.louvres(p, 3.76, [1., 1.8, 22.6, 3.4], false);
    s.post(WALL, p, &[(3.6, square), (3.5, 38.)], 8);
    s.post(TRIM, p, &[(4.6, 32.), (4.6, 32.4)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        s.light(PANE, point(p + v * 3.36, 28.4), v, [1.2, 2.6], false);
        s.light(PANE, point(p + v * 3.32, 33.4), v, [1.2, 2.8], false);
        let [a, b] = [i, i + 1].map(|k| p + Vec2::from_angle(TAU * k as f32 / 8.) * 4.4);
        s.beam(DARK, point(a, 33.4), point(b, 33.4), 0.12);
        if i % 2 == 0 && phase == "now" {
            s.medal(TRIM, point(p + v * 3.34, 36.9), v, 0.95);
            s.medal(DARK, point(p + v * 3.4, 36.9), v, 0.75);
        }
    }
    let cap = [
        (4., 38.),
        (3.9, 39.4),
        (3., 41.),
        (1.5, 42.),
        (1.3, 45.),
        (1.8, 45.4),
        (1., 46.8),
        (0.1, 51.6),
    ];
    s.post(LEAD, p, &cap, 8);
    s.post(GOLD, p, &[(0.08, 51.2), (0.4, 51.7), (0.08, 52.2)], 6);
}

/// The stairs of 1767 to 1770: two arms on a quarter of a circle each, over five arches.
fn fan(s: &mut Site) {
    let z0 = 0.5 * W;
    let high = 5.3;
    s.block(TRIM, [0., z0 + 5.6, 8., 11.4], 0., high);
    let n = s.steps(14, 9, 6);
    for side in [-1., 1.] {
        // Each arm turns out from the terrace's end and comes down toward the wall.
        let centre = Vec2::new(side * 4., z0 + 1.4);
        for i in 0..n {
            let a = |k: usize| FRAC_PI_2 * k as f32 / n as f32;
            let at = |r: f32, k: usize| centre + Vec2::new(side * r * a(k).sin(), r * a(k).cos());
            let quad = [at(5.6, i), at(10., i), at(10., i + 1), at(5.6, i + 1)];
            let y = LOW + (high - LOW) * (1. - (i as f32 + 0.5) / n as f32);
            let quad = if side > 0. {
                quad
            } else {
                [quad[3], quad[2], quad[1], quad[0]]
            };
            s.polygon(TRIM, &quad, 0., y);
            for r in [5.8, 9.8] {
                s.beam(
                    WALL,
                    point(at(r, i), y + 1.2),
                    point(at(r, i + 1), y + 0.9),
                    0.24,
                );
                s.post(TRIM, at(r, i), &[(0.13, y), (0.13, y + 1.2)], 5);
            }
        }
    }
    let front = z0 + 11.36;
    for (x, w, h) in [(-2.7, 1.8, 3.4), (0., 2.6, 4.2), (2.7, 1.8, 3.4)] {
        s.light(DARK, Vec3::new(x, LOW, front), Vec2::Y, [w, h], false);
    }
    for x in bays(8., 7) {
        s.post(
            TRIM,
            Vec2::new(x, front - 0.4),
            &[(0.13, high), (0.2, high + 0.5), (0.13, high + 1.)],
            6,
        );
    }
    s.beam(
        TRIM,
        Vec3::new(-4., high + 1.1, front - 0.4),
        Vec3::new(4., high + 1.1, front - 0.4),
        0.26,
    );
    s.light(
        OAK,
        Vec3::new(0., high, z0 + 1.4),
        Vec2::Y,
        [2.2, 3.6],
        false,
    );
}
