//! The tomb of Isa Khan Tarkhan the younger on Makli Hill: a square hall under a dome, with two
//! storeys of open galleries round it, in a court walled with carved stone. `+x` runs east.
use super::*;

const COURT: [f32; 2] = [50., 50.];
const WALL: f32 = 4.;
const FLOOR: f32 = 1.3;
/// The tomb's galleries, out to their posts, and the hall inside.
const OUTER: [f32; 2] = [21.4, 18.4];
const HALL: [f32; 2] = [12.4, 11.4];
const STOREY: f32 = 3.7;
const WEATHERED: Colour = [196, 160, 110];

pub(super) fn tomb(s: &mut Site) {
    let fresh = s.phase == Some("fresh");
    let c = if fresh { HONEY } else { WEATHERED };
    court(s, c);
    s.block(c, [0., 0., OUTER[0] + 5., OUTER[1] + 5.], 0., FLOOR);
    s.climb(
        c,
        Vec3::new(0.5 * OUTER[0] + 5., 0., 0.),
        Vec3::new(0.5 * OUTER[0] + 2.5, FLOOR, 0.),
        3.,
        0.,
    );
    galleries(s, c);
    let doors = [[1.5, 2.6]; 4];
    let body = [0., 0., HALL[0], HALL[1]];
    let roof = FLOOR + 2. * STOREY;
    s.room(c, body, 1.4, [FLOOR, roof], doors);
    // The hall rises clear of the galleries' roof.
    s.block(c, body, roof, roof + 3.);
    s.block(
        c,
        [0., 0., HALL[0] + 0.6, HALL[1] + 0.6],
        roof + 3.,
        roof + 3.4,
    );
    let n = s.steps(28, 16, 10);
    let lo = roof + 3.4;
    s.post(c, Vec2::ZERO, &[(5.2, lo), (5.2, lo + 1.)], n);
    let cap = if fresh { LIME } else { WEATHERED };
    s.dome_on(cap, [0., 0.], lo + 1., 5., 4.6);
    let top = lo + 5.5;
    s.post(
        cap,
        Vec2::ZERO,
        &[(0.5, top), (0.3, top + 0.7), (0., top + 1.3)],
        8,
    );
    if s.near() {
        s.block(LIME, [0., 0., 2.6, 1.2], FLOOR, FLOOR + 1.);
        for side in [-1., 1.] {
            let front = Vec3::new(0., roof + 0.6, side * (0.5 * HALL[1] + 0.02));
            s.lights(SHADE, front, Vec2::Y * side, [5., 2.2], [1.2, 1.7]);
            let front = Vec3::new(side * (0.5 * HALL[0] + 0.02), roof + 0.6, 0.);
            s.lights(SHADE, front, Vec2::X * side, [4., 2.4], [1.2, 1.7]);
        }
    }
    graves(s, c);
}

/// Posts two storeys high with brackets, slabs and a row of small domes over all.
fn galleries(s: &mut Site, c: Colour) {
    let hole = [[0., 0., HALL[0] - 0.4, HALL[1] - 0.4]];
    for k in 0..2 {
        let (lo, hi) = (FLOOR + STOREY * k as f32, FLOOR + STOREY * (k + 1) as f32);
        let (n, m) = (9, 8);
        for i in 0..n {
            for j in 0..m {
                let u = OUTER[0] * (i as f32 / (n - 1) as f32 - 0.5) * 0.97;
                let v = OUTER[1] * (j as f32 / (m - 1) as f32 - 0.5) * 0.97;
                if u.abs() < 0.5 * HALL[0] + 0.4 && v.abs() < 0.5 * HALL[1] + 0.4 {
                    continue;
                }
                let rim = i == 0 || j == 0 || i + 1 == n || j + 1 == m;
                if !rim && !s.near() {
                    continue;
                }
                s.block(c, [u, v, 0.42, 0.42], lo, hi - 0.35);
                if s.full() && rim {
                    s.block(c, [u, v, 0.9, 0.9], hi - 0.7, hi - 0.35);
                }
            }
        }
        let wide = if k == 0 { 0.4 } else { 1.2 };
        let slab = [0., 0., OUTER[0] + wide, OUTER[1] + wide];
        s.slab_round(c, slab, &hole, hi - 0.35, hi);
        if k == 0 && s.near() {
            // A low rail of pierced stone round the upper gallery.
            for side in [-1., 1.] {
                s.block(c, [0., side * 0.5 * OUTER[1], OUTER[0], 0.16], hi, hi + 0.8);
                s.block(c, [side * 0.5 * OUTER[0], 0., 0.16, OUTER[1]], hi, hi + 0.8);
            }
        }
    }
    let top = FLOOR + 2. * STOREY;
    for i in 0..s.steps(8, 8, 4) {
        let u = OUTER[0] * (i as f32 / (s.steps(8, 8, 4) - 1) as f32 - 0.5) * 0.86;
        for side in [-1., 1.] {
            let p = Vec2::new(u, side * 0.43 * OUTER[1]);
            s.cupola(c, p, top, 1.1, 0.8);
            let q = Vec2::new(side * 0.43 * OUTER[0], 0.8 * u);
            if q.y.abs() < 6. {
                s.cupola(c, q, top, 1.1, 0.8);
            }
        }
    }
}

/// The court's wall with its blind arches, and two tall porches facing over it.
fn court(s: &mut Site, c: Colour) {
    let [l, w] = COURT;
    s.block(c, [0., 0., l - 2., w - 2.], 0., 0.62);
    let doors = [[4., WALL - 0.1], [4., WALL - 0.1], [0., 0.], [0., 0.]];
    s.room(c, [0., 0., l, w], 1.1, [0., WALL], doors);
    for side in [-1., 1.] {
        let p = Vec2::new(side * (0.5 * l - 2.2), 0.);
        s.gateway(c, p, [0., 8.6], [9.4, 4.2], &[[0., 3., 4.6]]);
        s.block(c, [side * (0.5 * l - 0.6), 0., 1., 5.2], 8.6, 10.4);
        for end in [-1., 1.] {
            s.block(c, [p.x, end * 6.8, 5., 4.4], 0., 5.6);
        }
        if !s.near() {
            continue;
        }
        for (out, at, n) in [
            (
                Vec2::Y * side,
                Vec3::new(0., 0.9, side * (0.5 * w + 0.01)),
                20.,
            ),
            (
                Vec2::NEG_Y * side,
                Vec3::new(0., 0.9, side * (0.5 * w - 1.12)),
                20.,
            ),
        ] {
            s.lights(SHADE, at, out, [n, 2.3], [1., 2.]);
        }
    }
}

/// Raised stone graves in the court.
fn graves(s: &mut Site, c: Colour) {
    for i in 0..s.steps(14, 10, 4) {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = [-17. + 5.2 * (i / 2) as f32, side * (18. + 2. * spread(i))];
        s.block(c, [p[0], p[1], 1.6, 2.8], 0.6, 1.2);
        s.block(LIME, [p[0], p[1], 0.8, 2.], 1.2, 1.8);
    }
}
