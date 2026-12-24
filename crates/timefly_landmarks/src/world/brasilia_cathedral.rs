//! The Cathedral of Brasília (Niemeyer, 1970): sixteen ribs of concrete that lean in, almost
//! touch and open again like a crown, with nothing but glass between them. Its round nave lies
//! 3 m under the plaza, so the way in goes down a ramp into a low black tunnel, under the pool
//! that rings the glass, and comes out into the light: Marianne Peretti's waves of blue, green
//! and brown (1990; plain panes before), and three angels hung on steel cables.
//!
//! In the nave's own frame: `+z` out through the tunnel to the plaza, `+x` to the bell tower,
//! `y` up from the pit the ground is cut to.

use super::super::doors::Door;
use super::super::interiors::{Shell, deck, drum, guard, solid_box, wall};
use super::super::models::Collider;
use super::super::ornament::{Facets, Panel};
use super::super::parts::{lathe, prism_colliders_in_rows};
use super::super::sculpt::{Carving, egg, limb, melt, surface};
use super::*;
use std::sync::OnceLock;
use timefly_geom::Builder;

const CONCRETE: Colour = [232, 231, 226];
const MARBLE: Colour = [240, 239, 235];
const VEINED: Colour = [214, 214, 210];
const PAVING: Colour = [196, 190, 178];
const LAWN: Colour = [112, 134, 76];
const GRANITE: Colour = [46, 46, 50];
const PEW: Colour = [120, 78, 48];
const CLOTH: Colour = [246, 244, 236];
const BRONZE: Colour = [92, 84, 66];
const ALUMINIUM: Colour = [184, 186, 186];
const POOL: Colour = [70, 128, 142];
/// The panes from outside, and within: before 1990, and Peretti's.
const PANES: Colour = [146, 178, 194];
const PLAIN: [Colour; 2] = [[206, 222, 228], [192, 212, 222]];
const STAINED: [Colour; 5] = [
    [232, 240, 238],
    [134, 192, 226],
    [44, 104, 188],
    [58, 150, 112],
    [134, 98, 66],
];

/// The nave's middle in the site's frame: the plaza before it makes the site longer that way.
const NAVE: Vec2 = Vec2::new(0., -10.);
const FLOOR: f32 = 0.65;
/// The plaza's top, a little over the ground about it.
const PLAZA: f32 = 3.75;
/// The nave's wall and the pool over its rim: the pool's edges and its bed, the nave's low
/// ceiling there.
const WALL: f32 = 34.5;
const RING: [f32; 2] = [25.5, 37.5];
const LOW: f32 = 3.;
/// Half the tunnel, half its doorway and the doorway's head.
const TUNNEL: f32 = 2.2;
const DOOR: [f32; 2] = [1.7, 2.9];
/// Where the ramp starts down from the plaza, and where it is down.
const RAMP: [f32; 2] = [57., 40.];
const RIBS: usize = 16;
/// Over the plaza: the roof's slab, the ribs' tips and the cross's.
const ROOF: f32 = 30.;
const TIPS: f32 = 36.5;
const CROSS: f32 = 41.5;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How far out a rib stands, `h` over the plaza: a hyperbola about the axis, narrowest at 25 m.
fn rib(h: f32) -> f32 {
    8.2 * (1. + ((h - 25.) / 7.98).powi(2)).sqrt()
}

/// The glass, `u` round it and `w` up it, `off` metres out from its face.
fn glass(u: f32, w: f32, off: f32) -> Vec3 {
    let h = ROOF * w;
    let d = Vec2::from_angle(u * TAU) * (rib(h) - 0.7 + off);
    v(d.x, PLAZA + h, d.y)
}

/// The waves of the stained glass at `u` round it and `h` up it, climbing and parting as they go:
/// each whole number starts [`BANDS`] again.
fn wave(u: f32, h: f32) -> f32 {
    let a = u * TAU;
    (0.17 * h + 1.5 * (3. * a + 0.12 * h).sin() + 0.9 * (5. * a - 0.21 * h).sin()) / PI
}

/// Where in a wave each colour of [`STAINED`] begins, up to the next one.
const BANDS: [(f32, usize); 7] = [
    (0., 0),
    (0.3, 1),
    (0.46, 2),
    (0.68, 0),
    (0.76, 3),
    (0.94, 4),
    (1., 0),
];

/// The part of the triangle `t`, whose corners stand at `at` in the waves, between `lo` and `hi`.
fn between(t: [Vec3; 3], at: [f32; 3], [lo, hi]: [f32; 2]) -> Vec<Vec3> {
    let mut ring: Vec<(Vec3, f32)> = t.into_iter().zip(at).collect();
    for (edge, sign) in [(lo, 1f32), (hi, -1.)] {
        let mut kept = Vec::new();
        for (i, &(p, a)) in ring.iter().enumerate() {
            let (q, b) = ring[(i + 1) % ring.len()];
            let (da, db) = (sign * (a - edge), sign * (b - edge));
            if da >= 0. {
                kept.push((p, a));
            }
            if (da > 0. && db < 0.) || (da < 0. && db > 0.) {
                kept.push((p.lerp(q, da / (da - db)), edge));
            }
        }
        ring = kept;
        if ring.is_empty() {
            break;
        }
    }
    ring.into_iter().map(|(p, _)| p).collect()
}

/// Peretti's glass: each triangle of the shell cut where one colour gives way to the next.
fn waves(cells: [usize; 2]) -> [Facets; 5] {
    let [n, rows] = cells;
    let mut panes: [Facets; 5] = Default::default();
    let node = |[i, j]: [usize; 2]| {
        let (u, w) = (i as f32 / n as f32, j as f32 / rows as f32);
        (glass(u, w, 0.), wave(u, ROOF * w))
    };
    for i in 0..n {
        for j in 0..rows {
            let q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(node);
            for corners in [[0, 1, 2], [0, 2, 3]] {
                let t = corners.map(|k| q[k].0);
                let at = corners.map(|k| q[k].1);
                let [first, last] = [
                    at.into_iter().fold(f32::INFINITY, f32::min).floor(),
                    at.into_iter().fold(f32::NEG_INFINITY, f32::max).floor(),
                ];
                for k in first as i32..=last as i32 {
                    for pair in BANDS.windows(2) {
                        let span = [pair[0].0, pair[1].0].map(|b| b + k as f32);
                        let part = between(t, at, span);
                        if part.len() > 2 {
                            let kind = pair[0].1;
                            panes[kind].push(STAINED[kind], part, inward(t[0]));
                        }
                    }
                }
            }
        }
    }
    panes
}

/// The way from `p` on the glass into the nave.
fn inward(p: Vec3) -> Vec3 {
    v(-p.x, 4., -p.z)
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    (id == "brasilia-cathedral").then(|| cathedral(s))
}

fn cathedral(s: &mut Site) {
    let stained = s.phase == Some("stained-glass");
    let mut site = Site {
        founded: false,
        m: Model::default(),
        lod: s.lod,
        phase: s.phase,
    };
    plaza(&mut site);
    crown(&mut site);
    if s.near() {
        nave(&mut site.m, s.lod);
        panes(&mut site.m, s.lod, stained);
        angels(&mut site.m, s.lod);
        lamps(&mut site.m);
    } else {
        for h in [[0., 6.], [6., 14.], [14., ROOF]] {
            let r = rib(h[0]) - 0.7;
            let y = 0.5 * (h[0] + h[1]) + PLAZA;
            site.m
                .collide(v(0., y, 0.), v(1.5 * r, h[1] - h[0], 1.5 * r));
        }
    }
    outside(&mut site, stained);
    s.m.extend_placed(site.m, NAVE, 0.);
}

/// Points along the circle of radius `r` from one angle to another.
fn arc(r: f32, [a, b]: [f32; 2], n: usize) -> impl Iterator<Item = Vec2> {
    (0..=n).map(move |i| Vec2::from_angle(a + (b - a) * i as f32 / n as f32) * r)
}

/// The paving before the pool with the ramp's trench in it, the lawn behind, and the pool.
fn plaza(s: &mut Site) {
    let n = s.steps(12, 8, 4);
    let side = TUNNEL + 0.4;
    let edge = RING[1];
    // Where the paving's back edge and the trench's sides meet the pool.
    let (back, trench) = ((12f32 / edge).asin(), (side / edge).acos());
    let mut outline = vec![
        Vec2::new(-60., 62.),
        Vec2::new(60., 62.),
        Vec2::new(60., 12.),
    ];
    outline.extend(arc(edge, [back, trench], n));
    outline.extend([Vec2::new(side, RAMP[0]), Vec2::new(-side, RAMP[0])]);
    outline.extend(arc(edge, [PI - trench, PI - back], n));
    outline.push(Vec2::new(-60., 12.));
    prism(s.m.part(PAVING), &outline, -0.5, PLAZA, false);
    prism_colliders_in_rows(&mut s.m, &outline, -0.5, PLAZA, 25);
    for x in [-1.0f32, 1.] {
        let mut lawn = vec![
            Vec2::new(x * 39.5, 12.),
            Vec2::new(x * 39.5, -39.5),
            Vec2::new(0., -39.5),
        ];
        let [a, b] = [-0.5 * PI, back].map(|t| if x > 0. { t } else { PI - t });
        lawn.extend(arc(edge, [a, b], 2 * n));
        prism(s.m.part(LAWN), &lawn, -0.5, PLAZA - 0.05, false);
        prism_colliders_in_rows(&mut s.m, &lawn, -0.5, PLAZA - 0.05, 20);
    }
    s.ring(POOL, Vec2::ZERO, [RING[0] + 0.4, edge - 0.4], LOW, 3.5);
    for r in [[RING[0], RING[0] + 0.4], [edge - 0.4, edge + 0.1]] {
        s.ring(MARBLE, Vec2::ZERO, r, LOW, PLAZA);
    }
    // The ramp, in the black stone of the tunnel it leads to.
    let [top, foot] = RAMP;
    let at = |x: f32, z: f32, y: f32| v(x * side, y, z);
    let slope = [
        at(-1., top, PLAZA),
        at(1., top, PLAZA),
        at(1., foot, FLOOR),
        at(-1., foot, FLOOR),
    ];
    face(s.m.part(GRANITE), &slope, Vec3::Y);
    for i in 0..17 {
        let z = foot + (top - foot) * (i as f32 + 0.5) / 17.;
        let y = FLOOR + (PLAZA - FLOOR) * i as f32 / 17.;
        s.m.collide(v(0., 0.5 * y - 0.25, z), v(2. * side, y + 0.5, 1.));
    }
    solid_box(
        &mut s.m,
        GRANITE,
        v(-side, -0.5, WALL),
        v(side, FLOOR - 0.01, foot),
    );
}

/// The ribs, the slab they hold and the cross on it.
fn crown(s: &mut Site) {
    let n = s.steps(20, 14, 7);
    for i in 0..RIBS {
        let a = (i as f32 + 0.5) * TAU / RIBS as f32;
        let d = Vec2::from_angle(a);
        // Slender at the foot, stout where they come together, thin again at the tip.
        let ring = |k: usize| {
            let t = k as f32 / n as f32;
            let h = TIPS * t;
            let stout = (PI * t.powf(0.8)).sin().max(0.);
            let deep = 0.22 + 0.75 * stout;
            let wide = 0.2 + 0.32 * stout;
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(out, side)| {
                point(
                    d * (rib(h) + out * deep) + d.perp() * side * wide,
                    PLAZA - 0.4 + h * (1. + 0.4 / TIPS),
                )
            })
        };
        let b = s.m.part(CONCRETE);
        for k in 0..n {
            let (lo, hi) = (ring(k), ring(k + 1));
            let mid = (lo.iter().sum::<Vec3>() + hi.iter().sum::<Vec3>()) / 8.;
            for c in 0..4 {
                let e = (c + 1) % 4;
                let quad = [lo[c], lo[e], hi[e], hi[c]];
                face(b, &quad, 0.25 * quad.iter().sum::<Vec3>() - mid);
            }
        }
        face(b, &ring(n), Vec3::Y);
        for k in 0..n {
            let (lo, hi) = (ring(k), ring(k + 1));
            let r = |p: Vec3| p.xz().dot(d);
            let [near, far] = [r(lo[0]).min(r(hi[0])), r(lo[1]).max(r(hi[1]))];
            let mid = d * 0.5 * (near + far);
            s.m.colliders.push(Collider {
                shell: None,
                yaw: -a,
                centre: point(mid, 0.5 * (lo[0].y + hi[0].y)),
                half: v(0.5 * (far - near), 0.5 * (hi[0].y - lo[0].y), 0.5),
            });
        }
    }
    let slab: Vec<Vec2> = (0..32).map(|i| radial(i, 32) * 9.4).collect();
    deck(&mut s.m, MARBLE, &slab, [PLAZA + ROOF, PLAZA + ROOF + 0.7]);
    let y = PLAZA + ROOF;
    let top = PLAZA + CROSS;
    solid_box(&mut s.m, ALUMINIUM, v(-0.2, y, -0.2), v(0.2, top, 0.2));
    solid_box(
        &mut s.m,
        ALUMINIUM,
        v(-1.9, top - 3.6, -0.2),
        v(1.9, top - 3.2, 0.2),
    );
    let far: Vec<(f32, f32)> = (0..=6)
        .map(|j| {
            let p = glass(0., j as f32 / 6., 0.);
            (p.x, p.y)
        })
        .collect();
    if !s.near() {
        lathe(s.m.glass_part(PANES), Vec2::ZERO, &far, RIBS, 0.);
    }
}

/// The round nave under the plaza: its wall, its floor, the tunnel and what stands in it.
fn nave(m: &mut Model, lod: Lod) {
    let marble = Shell {
        outer: VEINED,
        inner: MARBLE,
        edge: GRANITE,
    };
    let half = PI / 48.;
    drum(
        m,
        marble,
        Vec2::ZERO,
        48,
        0.5 * PI - half,
        [WALL, RING[1]],
        [-0.5, LOW],
        &[[0., LOW]],
    );
    let ground: Vec<Vec2> = (0..48).map(|i| radial(i, 48) * (WALL + 0.2)).collect();
    prism(m.part(MARBLE), &ground, -0.5, FLOOR, false);
    prism_colliders(m, &ground, -0.5, FLOOR);
    // The nave's edge has the pool's bed for its ceiling.
    let bed = Panel::ceiling(v(0., LOW - 0.02, 0.), Vec3::Z);
    for i in 0..48 {
        let [a, b] = [i, i + 1].map(|k| radial(k, 48));
        let [near, far] = [RING[0], WALL + 0.1];
        bed.paint(m, MARBLE, 0., &[a * near, a * far, b * far, b * near]);
    }
    let pave = Panel::floor(v(0., FLOOR, 0.), Vec3::Z);
    for i in 0..RIBS {
        let d = radial(2 * i + 1, 2 * RIBS);
        let e = d.perp() * 0.12;
        pave.paint(
            m,
            VEINED,
            0.02,
            &[d * 24. - e, d * 34. - e, d * 34. + e, d * 24. + e],
        );
    }
    // The tunnel's black sides, and its doors to the plaza.
    let end = RING[1] - 0.2;
    for x in [-1.0f32, 1.] {
        let p = Panel::wall(v(x * (TUNNEL - 0.02), 0., 0.), v(-x, 0., 0.));
        let (a, b) = (p.right.z * (WALL + 0.1), p.right.z * end);
        p.fill(
            m,
            GRANITE,
            0.,
            Vec2::new(a.min(b), FLOOR),
            Vec2::new(a.max(b), LOW),
        );
    }
    let lid = Panel::ceiling(v(0., LOW - 0.03, 0.), Vec3::Z);
    let half = Vec2::new(TUNNEL, 0.);
    lid.fill(
        m,
        GRANITE,
        0.,
        -half + Vec2::Y * (WALL + 0.1),
        half + Vec2::Y * end,
    );
    let doorway = [-DOOR[0], DOOR[0], DOOR[1]];
    wall(
        m,
        GRANITE,
        true,
        [-TUNNEL - 0.4, TUNNEL + 0.4],
        [end - 0.3, end + 0.3],
        [FLOOR, PLAZA],
        &[doorway],
    );
    m.hang_door(Door {
        at: Vec2::new(0., end),
        inward: Vec2::NEG_Y,
        half_m: DOOR[0],
        y: [FLOOR, DOOR[1]],
        colour: ALUMINIUM,
    });
    // Chapels round the wall: a niche in shadow with a cross in it.
    for i in 1..RIBS {
        let d = radial(i + 4, RIBS);
        let out = point(-d, 0.);
        let p = Panel::wall(point(d * (WALL - 0.03), 0.), out);
        p.fill(m, VEINED, 0., Vec2::new(-2.4, FLOOR), Vec2::new(2.4, 2.7));
        for [w, lo, hi] in [[0.06, 1.5, 2.4], [0.28, 2.02, 2.14]] {
            p.fill(m, BRONZE, 0.03, Vec2::new(-w, lo), Vec2::new(w, hi));
        }
    }
    sanctuary(m, lod);
    // Benches in two blocks, all looking at the altar.
    for i in 0..15 {
        let z = -2. + 1.6 * i as f32;
        let reach = (23f32 * 23. - z * z).sqrt().min(17.);
        for x in [-1.0f32, 1.] {
            let [a, b] = [x * 1.5, x * reach];
            let (a, b) = (a.min(b), a.max(b));
            solid_box(m, PEW, v(a, FLOOR, z), v(b, FLOOR + 0.45, z + 0.45));
            solid_box(m, PEW, v(a, FLOOR, z + 0.45), v(b, FLOOR + 0.9, z + 0.55));
        }
    }
}

/// A tapered drum on an ellipse: half its foot's length and width, and how much its head shrinks.
fn oval(m: &mut Model, colour: Colour, c: Vec2, half: Vec2, head: f32, y: [f32; 2], n: usize) {
    let mut b = Builder::default();
    lathe(&mut b, Vec2::ZERO, &[(1., y[0]), (head, y[1])], n, 0.);
    m.round_part(colour)
        .append_with(&b, |p| v(c.x + p.x * half.x, p.y, c.y + p.z * half.y));
    let k = 0.8 * (1. + head);
    m.collide(
        point(c, 0.5 * (y[0] + y[1])),
        v(k * half.x, y[1] - y[0], k * half.y),
    );
}

/// The altar and the bishop's chair on their step, the crucifix behind them, the pulpit to the
/// right and the choir's higher cone to the left.
fn sanctuary(m: &mut Model, lod: Lod) {
    let n = if lod == Lod::Full { 32 } else { 16 };
    let c = Vec2::new(0., -13.);
    for (k, r) in [[9., 6.], [8.4, 5.4], [7.8, 4.8]].into_iter().enumerate() {
        let y = FLOOR + 0.18 * k as f32;
        oval(m, MARBLE, c, Vec2::from(r), 1., [y - 0.1, y + 0.18], n);
    }
    let y = FLOOR + 0.54;
    solid_box(m, VEINED, v(-1.3, y, -11.9), v(1.3, y + 0.85, -11.1));
    solid_box(m, CLOTH, v(-1.8, y + 0.85, -12.1), v(1.8, y + 1., -10.9));
    solid_box(m, CLOTH, v(-0.6, y, -15.6), v(0.6, y + 0.5, -14.8));
    solid_box(m, CLOTH, v(-0.6, y, -15.8), v(0.6, y + 1.9, -15.6));
    solid_box(m, PEW, v(-0.14, y, -17.3), v(0.14, y + 5.6, -17.));
    solid_box(m, PEW, v(-1.4, y + 3.9, -17.3), v(1.4, y + 4.2, -17.));
    let y = [FLOOR - 0.1, 2.4];
    oval(
        m,
        MARBLE,
        Vec2::new(13.5, -9.),
        Vec2::new(2.2, 1.6),
        0.7,
        y,
        n,
    );
    let (at, half) = (Vec2::new(-16., -10.), Vec2::new(5.2, 3.8));
    oval(m, MARBLE, at, half, 0.72, [FLOOR - 0.1, 3.9], n);
    oval(m, VEINED, at, half * 0.76, 1., [3.8, 4.7], n);
}

/// The panes between the ribs, seen from the nave and from the plaza.
fn panes(m: &mut Model, lod: Lod, stained: bool) {
    if stained {
        let cells = if lod == Lod::Full { [96, 24] } else { [64, 12] };
        for f in waves(cells) {
            f.glaze(m);
        }
    } else {
        let mut plain: [Facets; 2] = Default::default();
        for i in 0..64 {
            for j in 0..12 {
                let at = |i: usize, j: usize| glass(i as f32 / 64., j as f32 / 12., 0.);
                let q = vec![at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let (kind, way) = ((i + j) % 2, inward(q[0]));
                plain[kind].push(PLAIN[kind], q, way);
            }
        }
        for f in plain {
            f.glaze(m);
        }
    }
    let mut without = Facets::default();
    let [n, rows] = [64, if lod == Lod::Full { 15 } else { 10 }];
    for i in 0..n {
        for j in 0..rows {
            let at = |i: usize, j: usize| glass(i as f32 / n as f32, j as f32 / rows as f32, 0.12);
            let q = vec![at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            let out = -inward(q[0]);
            without.push(PANES, q, out);
        }
    }
    without.glaze(m);
    guard(m, Vec2::ZERO, [32, 20], 0.4, &|u, w| glass(u, w, 0.));
    // White bars across the panes, on both their faces.
    let bars = if lod == Lod::Full { 11 } else { 0 };
    for (off, sign) in [(-0.05, 1.), (0.17, -1.)] {
        let b = m.part(CONCRETE);
        for j in 1..bars {
            let w = j as f32 / 11.;
            for i in 0..64 {
                let p = |i: usize, w: f32| glass(i as f32 / 64., w, off);
                let (lo, hi) = (w - 0.0022, w + 0.0022);
                let q = [p(i, lo), p(i + 1, lo), p(i + 1, hi), p(i, hi)];
                face(b, &q, sign * inward(q[0]));
            }
        }
    }
}

/// An angel in flight along `+x`, about 3 m from its feet to its hands.
fn angel(p: Vec3) -> f32 {
    let mirrored = v(p.x, p.y, p.z.abs());
    let robe = limb(p, v(-1.7, -0.25, 0.), v(0.45, 0.2, 0.), [0.34, 0.24])
        + 0.03 * (9. * p.z.atan2(p.y)).sin();
    let head = egg(p, v(0.95, 0.52, 0.), v(0.19, 0.22, 0.17));
    let neck = limb(p, v(0.45, 0.25, 0.), v(0.9, 0.45, 0.), [0.18, 0.1]);
    let arm = limb(
        mirrored,
        v(0.5, 0.22, 0.2),
        v(1.35, 0.1, 0.34),
        [0.11, 0.08],
    );
    // A blade swept up and back from the shoulder, on edge to the air.
    let along = v(-0.72, 0.52, 0.46).normalize();
    let flat = along.cross(Vec3::X).normalize();
    let q = mirrored - v(0.3, 0.32, 0.12);
    let q = v(q.dot(along), q.dot(flat.cross(along)), q.dot(flat));
    let wing = egg(q, v(0.85, 0.1, 0.), v(1.05, 0.34, 0.1));
    let body = melt(melt(robe, neck, 0.15), melt(head, arm, 0.05), 0.08);
    melt(body, wing, 0.08)
}

/// An evangelist in a long robe with a scroll in his hand, 3 m tall, looking along `+x`.
fn evangelist(p: Vec3) -> f32 {
    let fold = 0.035 * (8. * p.z.atan2(p.x)).sin() * (2.2 - p.y).clamp(0., 1.);
    let robe = limb(p, v(0., 0.1, 0.), v(0., 2., 0.), [0.46, 0.27]) + fold;
    let shoulders = egg(p, v(0., 2.12, 0.), v(0.24, 0.24, 0.44));
    let head = egg(p, v(0.05, 2.72, 0.), v(0.18, 0.26, 0.17));
    let beard = egg(p, v(0.16, 2.5, 0.), v(0.11, 0.2, 0.11));
    let side = v(p.x, p.y, p.z.abs());
    let upper = limb(side, v(0., 2.12, 0.38), v(0.12, 1.55, 0.5), [0.13, 0.12]);
    let fore = limb(side, v(0.12, 1.55, 0.5), v(0.5, 1.62, 0.2), [0.12, 0.07]);
    let scroll = limb(p, v(0.52, 1.35, 0.16), v(0.52, 1.95, 0.16), [0.08, 0.08]);
    let body = melt(melt(robe, shoulders, 0.15), melt(head, beard, 0.06), 0.08);
    melt(body, melt(melt(upper, fore, 0.05), scroll, 0.03), 0.08)
}

/// The figures' skins: the angel's, then the evangelist's.
fn figures(lod: Lod) -> &'static [Carving; 2] {
    static KEPT: [OnceLock<[Carving; 2]>; 2] = [const { OnceLock::new() }; 2];
    let (slot, cell) = if lod == Lod::Full {
        (0, 0.09)
    } else {
        (1, 0.2)
    };
    KEPT[slot].get_or_init(|| {
        [
            surface(angel, v(-2.3, -0.9, -1.6), v(1.7, 2., 1.6), cell),
            surface(evangelist, v(-0.8, -0.4, -0.9), v(0.9, 3.2, 0.9), cell),
        ]
    })
}

fn place(m: &mut Model, colour: Colour, carving: &Carving, put: impl Fn(Vec3) -> Vec3) {
    let mut b = Builder::default();
    b.add(&carving.points, &carving.triangles);
    m.smooth_part(colour).append_with(&b, put);
}

/// The three angels (4.25, 3.4 and 2.22 m long), one over another on their cables.
fn angels(m: &mut Model, lod: Lod) {
    for (long, turn, y, off) in [
        (4.25f32, 1.9f32, 10.5, 1.2),
        (3.4, -0.4, 16., -1.),
        (2.22, 3.6, 21., 0.6),
    ] {
        let s = long / 3.5;
        let c = v(off, PLAZA + y, 0.4 * off);
        let spin = Quat::from_rotation_y(turn) * Quat::from_rotation_z(0.2);
        place(m, ALUMINIUM, &figures(lod)[0], |p| c + spin * (p * s));
        for x in [-1.2, 0.3] {
            let hook = c + spin * (v(x, 0.2, 0.) * s);
            let up = v(hook.x, PLAZA + ROOF, hook.z);
            wire(m.part(GRANITE), hook, up, 0.02);
        }
        m.collide(c + v(0., 0.3 * s, 0.), Vec3::splat(1.8 * s));
    }
}

/// The evangelists along the way in; since the seventies, the baptistery's egg to the left of
/// the ramp and the bell tower to its right.
fn outside(s: &mut Site, belfry: bool) {
    // Three on the one side, John by himself on the other.
    for [x, z] in [[-7., 44.], [-7., 50.], [-7., 56.], [7., 50.]] {
        let turn = if x < 0. { 0f32 } else { PI };
        let c = v(x, PLAZA + 0.5, z);
        s.block(CONCRETE, [x, z, 1.5, 1.5], PLAZA - 0.1, PLAZA + 0.5);
        if s.near() {
            let spin = Quat::from_rotation_y(turn);
            place(&mut s.m, BRONZE, &figures(s.lod)[1], |p| c + spin * p);
            s.m.collide(c + v(0., 1.5, 0.), v(1., 3., 1.));
        } else {
            s.block(BRONZE, [x, z, 0.8, 0.8], PLAZA + 0.5, PLAZA + 3.4);
        }
    }
    if !belfry {
        return;
    }
    let n = s.steps(28, 16, 8);
    let egg: Vec<(f32, f32)> = (0..=8)
        .map(|j| {
            let a = 0.5 * PI * j as f32 / 8.;
            (a.cos(), PLAZA - 0.05 + 4.2 * a.sin())
        })
        .collect();
    let mut b = Builder::default();
    lathe(&mut b, Vec2::ZERO, &egg, n, 0.);
    let c = Vec2::new(-28., 43.);
    s.m.round_part(MARBLE)
        .append_with(&b, |p| v(c.x + 7.2 * p.x, p.y, c.y + 5.4 * p.z));
    for [k, lo, hi] in [[1.7f32, 0., 1.4], [1.45, 1.4, 2.8], [0.9, 2.8, 4.1]] {
        s.m.collide(
            point(c, PLAZA + 0.5 * (lo + hi)),
            v(7.2 * k, hi - lo, 5.4 * k),
        );
    }
    // Five fins narrowing as they rise, a bell between each two.
    let [x, z] = [48., 24.];
    for i in 0..5 {
        let at = x + 2.3 * (i as f32 - 2.);
        s.taper(
            CONCRETE,
            [at, z, 0.5, 4.],
            PLAZA - 0.1,
            PLAZA + 13.,
            [0.4, 1.],
        );
        s.block(CONCRETE, [at, z, 0.4, 1.], PLAZA + 13., PLAZA + 19.6);
    }
    s.block(CONCRETE, [x, z, 9.6, 1.], PLAZA + 19.4, PLAZA + 20.);
    for i in 0..4 {
        let r = 0.95 - 0.1 * i as f32;
        let at = x + 2.3 * (i as f32 - 1.5);
        let y = PLAZA + 17.;
        s.turn(
            BRONZE,
            [at, z],
            &[
                (r, y - r),
                (0.72 * r, y - 0.2 * r),
                (0.5 * r, y + 0.8 * r),
                (0.1, y + r),
            ],
        );
        s.rod(BRONZE, v(at, y + r, z), v(at, PLAZA + 19.4, z), 0.08);
    }
}

/// Light from under the pool's rim on the nave's floor and wall, and two lamps in the crown.
/// The tunnel stays dim.
fn lamps(m: &mut Model) {
    let low = [v(-WALL, FLOOR - 0.1, -WALL), v(WALL, LOW + 0.3, WALL)];
    for i in 0..6 {
        let d = radial(2 * i + 1, 12) * 24.;
        m.light(v(d.x, LOW, d.y), 7., low);
    }
    let floor = [v(-17.5, FLOOR - 0.1, -17.5), v(17.5, 12., 17.5)];
    m.light(v(0., 10., -2.), 9., floor);
    let crown = [v(-25., PLAZA + 0.3, -25.), v(25., PLAZA + ROOF + 0.1, 25.)];
    m.light(v(0., 9., 0.), 14., crown);
    m.light(v(0., 24., 0.), 10., crown);
    let tunnel = [
        v(-TUNNEL, FLOOR - 0.1, WALL),
        v(TUNNEL, LOW + 0.1, RING[1] - 0.4),
    ];
    m.light(v(0., 2.4, 35.8), 1.5, tunnel);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn drawn(phase: &str, lod: Lod) -> Model {
        let mut s = Site {
            founded: false,
            m: Model::default(),
            lod,
            phase: Some(phase),
        };
        cathedral(&mut s);
        s.m
    }

    /// From the nave's own frame.
    fn at(x: f32, y: f32, z: f32) -> Vec3 {
        v(x + NAVE.x, y, z + NAVE.y)
    }

    #[test]
    fn the_way_in_goes_down_the_ramp_and_through_the_tunnel() {
        let m = drawn("stained-glass", Lod::Full);
        assert_eq!(blocked(&m, at(0., 5., 60.), at(0., 2.4, 41.)), None);
        assert_eq!(blocked(&m, at(0., 2.4, 41.), at(0., 2.4, 10.)), None);
        assert_eq!(blocked(&m, at(0., 2.4, 10.), at(4., 30., 4.)), None);
        assert!(blocked(&m, at(4., 2.4, 33.), at(4., 2.4, 41.)).is_some());
        assert_eq!(m.doors.len(), 1);
    }

    #[test]
    fn the_glass_closes_the_nave_between_every_two_ribs() {
        let m = drawn("stained-glass", Lod::Full);
        for i in 0..64 {
            let d = radial(i, 64);
            for y in [5., 9., 14., 20., 27., 32.] {
                let out = at(d.x * 32., y, d.y * 32.);
                assert!(blocked(&m, at(0., y, 0.), out).is_some(), "{i}, {y}");
                let r = rib(y - PLAZA) - 3.5;
                let near = at(d.x * r, y, d.y * r);
                let angel = r < 5.;
                assert!(angel || !hits(&m.colliders, near, 0.1), "{i}, {y}");
            }
        }
        assert!(blocked(&m, at(5., 30., 0.), at(5., 36., 0.)).is_some());
    }

    #[test]
    fn perettis_glass_and_the_bells_come_later() {
        let has = |m: &Model, c: Colour| m.looks().iter().any(|(l, _)| l.colour == c);
        let (plain, stained) = (
            drawn("consecrated", Lod::Full),
            drawn("stained-glass", Lod::Full),
        );
        for c in STAINED {
            assert!(has(&stained, c) && !has(&plain, c), "{c:?}");
        }
        assert!(has(&plain, PLAIN[0]) && !has(&stained, PLAIN[0]));
        assert!(stained.colliders.len() > plain.colliders.len());
    }
}
