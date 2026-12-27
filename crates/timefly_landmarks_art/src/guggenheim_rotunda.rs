//! The Guggenheim's rotunda made hollow (issue 821) at `Lod::Full` and `Lod::Mid`: Wright's
//! continuous ramp climbs five turns round the open, skylit atrium inside the inverted ziggurat
//! of its outer wall, entered from Fifth Avenue under the bridge.
//!
//! Model space as [`super::guggenheim`]: the rotunda stands at [`super::guggenheim::ROTUNDA`],
//! Fifth Avenue along `-z`.

use std::f32::consts::{FRAC_PI_2, TAU};

use crate::prelude::*;

use super::castles::Colour;
use super::doors::{BRONZE, Door};
use super::interiors::FLOOR_Y;
use super::models::{Collider, Model};
use super::parts::{face, prism, prism_colliders, shell_seg};

/// The outer wall's profile, `(radius, height)`: as the exterior's lathe.
pub(super) const WALL: [(f32, f32); 5] = [
    (12.4, 0.),
    (13.2, 5.),
    (14.5, 12.),
    (15.9, 19.),
    (17.2, 26.),
];
/// The wall's thickness and the ramp's, its rise per turn and its first floor (m).
pub(super) const WALL_M: f32 = 0.8;
const SLAB_M: f32 = 0.6;
const RISE_M: f32 = 4.25;
pub(super) const TURNS: f32 = 5.0;
/// The entrance from Fifth Avenue: its bearing from the rotunda's centre, half width and top.
const DOOR_AT: f32 = -FRAC_PI_2;
const DOOR_HALF: f32 = 0.42;
const DOOR_TOP_M: f32 = 3.3;
/// Where the ramp starts, just past the door as it climbs (the ramp turns clockwise seen from
/// above, as the exterior's helix).
pub(super) const RAMP_START: f32 = DOOR_AT - DOOR_HALF - 0.12;

/// The ramp's and the parapets' off-white concrete, the rotunda's plaster and its terrazzo.
const CONCRETE: Colour = [236, 232, 220];
const PLASTER: Colour = [244, 241, 233];
const TERRAZZO: Colour = [198, 192, 180];
/// The recessed bands of the ribbon windows as seen from the ramp, and their foot over it and
/// height (m): under the next turn, clear of the pictures below ([`super::guggenheim_pictures`]).
const RIBBON: Colour = [92, 110, 118];
const RIBBON_M: [f32; 2] = [2.95, 0.5];

/// The outer wall's outer radius at height `y`.
pub(super) fn outer(y: f32) -> f32 {
    let y = y.clamp(WALL[0].1, WALL[4].1);
    WALL.windows(2)
        .find(|w| y <= w[1].1)
        .map(|w| w[0].0 + (w[1].0 - w[0].0) * (y - w[0].1) / (w[1].1 - w[0].1))
        .unwrap_or(WALL[4].0)
}

/// The ramp's inner edge (the atrium's radius) at height `y`.
fn atrium(y: f32) -> f32 {
    outer(y) - WALL_M - (3.2 + 0.04 * y)
}

/// The hollow rotunda: wall, floor, ramp and parapet, the ribbon windows inside.
pub(super) fn build(m: &mut Model, c: Vec2, shade: Colour, n: usize) {
    wall(m, c, shade, n);
    // The terrazzo floor under the atrium and the ramp's first turn.
    let disc: Vec<Vec2> = (0..n)
        .map(|k| c + Vec2::from_angle(TAU * k as f32 / n as f32) * (WALL[0].0 - WALL_M + 0.05))
        .collect();
    prism(m.part(TERRAZZO), &disc, 0.0, FLOOR_Y, false);
    prism_colliders(m, &disc, 0.0, FLOOR_Y);
    ramp(m, c, n);
    door_and_lamps(m, c, n);
}

/// The door, on the chord across its opening in the round wall, and the atrium's lamps.
fn door_and_lamps(m: &mut Model, c: Vec2, n: usize) {
    let step = TAU / n as f32;
    // The wall leaves out whole facets: those whose middle lies in the doorway.
    let side = (0..n)
        .take_while(|&k| (k as f32 + 0.5) * step < DOOR_HALF)
        .count() as f32
        * step;
    let plane = (WALL[0].0 - 0.5 * WALL_M) * side.cos();
    let out = Vec2::from_angle(DOOR_AT);
    let door = Door {
        at: c + out * plane,
        inward: -out,
        half_m: plane * side.tan(),
        y: [FLOOR_Y, DOOR_TOP_M],
        colour: BRONZE,
    };
    m.hang_door(door);
    m.light_doorway(&door);
    let foot = Vec3::new(c.x, 0.0, c.y);
    let r = outer(WALL[4].1) - WALL_M;
    let reach = Vec3::new(r, 0.0, r);
    let room = [foot - reach, foot + reach.with_y(WALL[4].1)];
    // Of short reach, so that the white ramps keep their shading.
    for y in [6.0, 14.0, 22.0] {
        m.light(foot + Vec3::Y * y, 7.5, room);
    }
}

fn wall(m: &mut Model, c: Vec2, shade: Colour, n: usize) {
    let step = TAU / n as f32;
    // The door's band is split at the door's top so its opening can stand clear.
    let mut bands: Vec<[(f32, f32); 2]> = Vec::new();
    for w in WALL.windows(2) {
        if w[0].1 < DOOR_TOP_M && DOOR_TOP_M < w[1].1 {
            let mid = (outer(DOOR_TOP_M), DOOR_TOP_M);
            bands.push([w[0], mid]);
            bands.push([mid, w[1]]);
        } else {
            bands.push([w[0], w[1]]);
        }
    }
    for k in 0..n {
        let (a, b) = (k as f32 * step, (k + 1) as f32 * step);
        let mid = (a + b) * 0.5;
        let open = (mid - DOOR_AT + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        let in_door = open.abs() < DOOR_HALF;
        let next_open = |t: f32| {
            ((t - DOOR_AT + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI).abs()
                < DOOR_HALF
        };
        for (j, [(r0, y0), (r1, y1)]) in bands.iter().copied().enumerate() {
            let y0 = if j == 0 { -1.0 } else { y0 };
            if in_door && y1 <= DOOR_TOP_M + 1e-3 {
                continue;
            }
            let door_edge = in_door && (y0 - DOOR_TOP_M).abs() < 1e-3;
            let cap_a = !in_door && next_open(a - step * 0.5) && y0 < DOOR_TOP_M;
            let cap_b = !in_door && next_open(b + step * 0.5) && y0 < DOOR_TOP_M;
            shell_seg(
                m,
                c,
                [a, b],
                (r0 - WALL_M, r0, y0),
                (r1 - WALL_M, r1, y1),
                shade,
                PLASTER,
                shade,
                cap_a,
                cap_b,
                j == 0 || door_edge,
                j + 1 == bands.len(),
            );
        }
    }
    // Boxes round the wall, a band at a time, clear of the door.
    let boxes = 24;
    let bs = TAU / boxes as f32;
    for k in 0..boxes {
        let mid = (k as f32 + 0.5) * bs;
        let off = (mid - DOOR_AT + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
        for [(r0, y0), (r1, y1)] in bands.iter().copied() {
            let y0 = y0.max(0.0);
            if off.abs() < DOOR_HALF + bs * 0.5 && y1 <= DOOR_TOP_M + 1e-3 {
                continue;
            }
            let r = (r0 + r1) * 0.5 - WALL_M * 0.5;
            m.colliders.push(Collider {
                shell: None,
                yaw: -mid,
                centre: Vec3::new(c.x + r * mid.cos(), (y0 + y1) * 0.5, c.y + r * mid.sin()),
                half: Vec3::new(WALL_M * 0.5 + 0.2, (y1 - y0) * 0.5, r * bs * 0.5 + 0.1),
            });
        }
    }
    // The ribbon windows show as dark bands round the inside between the ramp's turns.
    let b = m.part(RIBBON);
    for t in 0..TURNS as usize {
        for k in 0..n {
            let (a, bb) = (k as f32 * step, (k + 1) as f32 * step);
            let y = |ang: f32| ramp_top(turn_at(ang, t as f32)) + RIBBON_M[0];
            let p = |ang: f32, dy: f32| {
                let yy = y(ang) + dy;
                let r = outer(yy) - WALL_M - 0.03;
                Vec3::new(c.x + r * ang.cos(), yy, c.y + r * ang.sin())
            };
            let (ya, yb) = (y(a), y(bb));
            if ya.max(yb) + RIBBON_M[1] > WALL[4].1 || (ya - yb).abs() > 1.0 {
                continue;
            }
            let inward = -Vec3::new(((a + bb) * 0.5).cos(), 0.0, ((a + bb) * 0.5).sin());
            face(
                b,
                &[p(a, 0.0), p(bb, 0.0), p(bb, RIBBON_M[1]), p(a, RIBBON_M[1])],
                inward,
            );
        }
    }
}

/// The ramp's turn count at bearing `ang` on its `t`-th turn.
fn turn_at(ang: f32, t: f32) -> f32 {
    t + (RAMP_START - ang).rem_euclid(TAU) / TAU
}

/// The ramp's walking surface after `turn` turns.
pub(super) fn ramp_top(turn: f32) -> f32 {
    FLOOR_Y + RISE_M * turn
}

fn ramp(m: &mut Model, c: Vec2, n: usize) {
    let total = (TURNS * n as f32) as usize;
    let point = |turn: f32, r_of: &dyn Fn(f32) -> f32, dy: f32| {
        let ang = RAMP_START - TAU * turn;
        let y = ramp_top(turn);
        let r = r_of(y);
        Vec3::new(c.x + r * ang.cos(), y + dy, c.y + r * ang.sin())
    };
    let inner = |y: f32| atrium(y);
    let outer_edge = |y: f32| outer(y) - WALL_M;
    let par_in = |y: f32| atrium(y) - 0.3;
    for i in 0..total {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        // The slab: walking surface on top, its underside a slope below.
        let cell = [
            point(t0, &inner, 0.0),
            point(t1, &inner, 0.0),
            point(t1, &outer_edge, 0.0),
            point(t0, &outer_edge, 0.0),
            point(t0, &inner, -SLAB_M),
            point(t1, &inner, -SLAB_M),
            point(t1, &outer_edge, -SLAB_M),
            point(t0, &outer_edge, -SLAB_M),
        ];
        hexa(m.part(CONCRETE), &cell, i == 0, i + 1 == total);
        // The parapet along the atrium: a low solid band, the ramp's signature from the floor.
        let wall = [
            point(t0, &par_in, -SLAB_M),
            point(t1, &par_in, -SLAB_M),
            point(t1, &inner, -SLAB_M),
            point(t0, &inner, -SLAB_M),
            point(t0, &par_in, 1.05),
            point(t1, &par_in, 1.05),
            point(t1, &inner, 1.05),
            point(t0, &inner, 1.05),
        ];
        let w = [
            wall[4], wall[5], wall[6], wall[7], wall[0], wall[1], wall[2], wall[3],
        ];
        hexa(m.part(CONCRETE), &w, i == 0, i + 1 == total);
    }
    // Oriented boxes along the ramp and its parapet, a few per turn.
    let per_turn = 24;
    let count = (TURNS * per_turn as f32) as usize;
    for i in 0..count {
        let t = (i as f32 + 0.5) / per_turn as f32;
        let ang = RAMP_START - TAU * t;
        let y = ramp_top(t);
        let (ri, ro) = (atrium(y), outer(y) - WALL_M);
        let arc = ri * TAU / per_turn as f32;
        let slope = RISE_M / per_turn as f32;
        let at = |r: f32, yy: f32| Vec3::new(c.x + r * ang.cos(), yy, c.y + r * ang.sin());
        m.colliders.push(Collider {
            shell: None,
            yaw: -ang,
            centre: at((ri + ro) * 0.5, y - SLAB_M * 0.5),
            // Wide enough to meet the next at the wall, where they fan out.
            half: Vec3::new(
                (ro - ri) * 0.5,
                (SLAB_M + slope) * 0.5,
                ro * TAU / per_turn as f32 * 0.5 + 0.1,
            ),
        });
        m.colliders.push(Collider {
            shell: None,
            yaw: -ang,
            centre: at(ri - 0.15, y + 0.5),
            half: Vec3::new(0.15, 0.55 + slope * 0.5, arc * 0.6),
        });
    }
}

/// A closed solid of eight corners (the first four its top, running round, the last four the
/// bottom below them), its ends capped where asked.
fn hexa(b: &mut crate::geometry::Builder, p: &[Vec3; 8], start: bool, end: bool) {
    let mid = p.iter().copied().sum::<Vec3>() / 8.0;
    let mut put = |q: [usize; 4]| {
        let pts = q.map(|k| p[k]);
        let out = pts.iter().copied().sum::<Vec3>() / 4.0 - mid;
        face(b, &pts, out);
    };
    put([0, 1, 2, 3]);
    put([4, 5, 6, 7]);
    put([0, 1, 5, 4]);
    put([3, 2, 6, 7]);
    if start {
        put([0, 3, 7, 4]);
    }
    if end {
        put([1, 2, 6, 5]);
    }
}

/// Points round `outline` (a rectangle's corners) pushed out of the rotunda's circle of radius
/// `r` about `c`, so a wing beside it wraps the rotunda instead of standing inside it.
pub(super) fn outside_circle(lo: Vec2, hi: Vec2, c: Vec2, r: f32) -> Vec<Vec2> {
    let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
    let mut out: Vec<Vec2> = Vec::new();
    for k in 0..4 {
        let (p, q) = (corners[k], corners[(k + 1) % 4]);
        let steps = ((q - p).length() / 0.75).ceil().max(1.0) as usize;
        for s in 0..steps {
            let mut v = p.lerp(q, s as f32 / steps as f32);
            let d = v - c;
            if d.length() < r {
                v = c + d.normalize_or(Vec2::X) * r;
            }
            if out.last().is_none_or(|l| l.distance(v) > 0.05) {
                out.push(v);
            }
        }
    }
    out
}

/// `poly` less the disc of radius `r` about `c`, where the disc bites into it across one
/// stretch of its boundary: the bitten stretch follows the circle instead. `poly` comes back
/// unchanged if its boundary doesn't cross the circle exactly twice.
pub(super) fn bite(poly: &[Vec2], c: Vec2, r: f32) -> Vec<Vec2> {
    let n = poly.len();
    // Each crossing: (edge, point, entering).
    let mut cross: Vec<(usize, Vec2, bool)> = Vec::new();
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let d = q - p;
        let f = p - c;
        let (a, b, cc) = (d.dot(d), 2.0 * f.dot(d), f.dot(f) - r * r);
        let disc = b * b - 4.0 * a * cc;
        if a < 1e-9 || disc <= 0.0 {
            continue;
        }
        let sq = disc.sqrt();
        let mut ts = [(-b - sq) / (2.0 * a), (-b + sq) / (2.0 * a)];
        ts.sort_by(f32::total_cmp);
        for t in ts {
            if (0.0..1.0).contains(&t) {
                // Entering when the edge heads into the circle there.
                let at = p + d * t;
                cross.push((i, at, d.dot(at - c) < 0.0));
            }
        }
    }
    if cross.len() != 2 || cross[0].2 == cross[1].2 {
        return poly.to_vec();
    }
    let (enter, exit) = if cross[0].2 {
        (cross[0], cross[1])
    } else {
        (cross[1], cross[0])
    };
    let inside_poly = |p: Vec2| {
        let mut odd = false;
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) {
                odd = !odd;
            }
        }
        odd
    };
    let mut out = vec![exit.1];
    // Walk the boundary from the exit to the entry.
    let mut i = (exit.0 + 1) % n;
    loop {
        if poly[i].distance(c) >= r {
            out.push(poly[i]);
        }
        if i == enter.0 {
            break;
        }
        i = (i + 1) % n;
    }
    out.push(enter.1);
    // Then round the circle from the entry back to the exit, the way that stays in `poly`.
    let (a0, a1) = ((enter.1 - c).to_angle(), (exit.1 - c).to_angle());
    let ccw = (a1 - a0).rem_euclid(TAU);
    let span = if inside_poly(c + Vec2::from_angle(a0 + ccw * 0.5) * r) {
        ccw
    } else {
        ccw - TAU
    };
    let steps = ((span.abs() * r) / 1.0).ceil().max(2.0) as usize;
    for s in 1..steps {
        out.push(c + Vec2::from_angle(a0 + span * s as f32 / steps as f32) * r);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits, volume};
    use crate::models::Lod;

    fn museum(lod: Lod) -> Model {
        super::super::guggenheim::manhattan(lod, 41.15, true)
    }

    #[test]
    fn the_fly_enters_from_fifth_avenue_and_rises_through_the_atrium() {
        let c = super::super::guggenheim::ROTUNDA;
        for lod in [Lod::Full, Lod::Mid] {
            let m = museum(lod);
            assert!(volume(&m) > 0.0);
            let at = |x: f32, y: f32, z: f32| Vec3::new(c.x + x, y, c.y + z);
            for (a, b) in [
                // In under the bridge and through the door to the atrium's middle.
                (at(0.0, 2.0, -19.0), at(0.0, 2.0, 0.0)),
                // Straight up to the skylight.
                (at(0.0, 1.5, 0.0), at(0.0, 26.0, 0.0)),
                // Across the atrium at a gallery's height.
                (at(-7.0, 15.0, 0.0), at(7.0, 15.0, 0.0)),
            ] {
                assert!(
                    blocked(&m, a, b).is_none(),
                    "{lod:?} {a} -> {b}: {:?}",
                    blocked(&m, a, b)
                );
            }
            // Up the whole ramp, above its walking surface, out to the pictures: nothing of the
            // lobby or the annex, which wrap the rotunda, pokes in.
            for k in 1..(TURNS * 48.0) as usize {
                let t = k as f32 / 48.0;
                let ang = RAMP_START - TAU * t;
                let y = ramp_top(t);
                let r = (atrium(y) + outer(y) - WALL_M) * 0.5;
                let p = at(r * ang.cos(), y + 1.6, r * ang.sin());
                assert!(!hits(&m.colliders, p, 0.1), "{lod:?} ramp blocked at {p}");
                let r = outer(y) - WALL_M - 1.0;
                let p = at(r * ang.cos(), y + 1.6, r * ang.sin());
                assert!(!hits(&m.colliders, p, 0.1), "{lod:?} picture hidden at {p}");
                let under = at(r * ang.cos(), y - 0.3, r * ang.sin());
                assert!(
                    hits(&m.colliders, under, 0.1),
                    "{lod:?} ramp open under {under}"
                );
            }
            // The wall holds beside the door and under the skylight.
            assert!(hits(&m.colliders, at(0.0, 2.0, 12.0), 0.1));
            assert!(hits(&m.colliders, at(-(outer(10.0) - 0.4), 10.0, 0.0), 0.1));
            assert!(hits(&m.colliders, at(0.0, 27.0, 0.0), 0.1));
        }
        // From afar the rotunda is one solid.
        assert!(hits(
            &museum(Lod::Far).colliders,
            Vec3::new(c.x, 15.0, c.y),
            0.1
        ));
    }
}
