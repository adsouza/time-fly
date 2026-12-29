//! The Astor Court of 1981: the garden of a Ming scholar, after one in Suzhou, built inside the
//! museum by craftsmen from there. A round gate, a covered walk, a half pavilion, rocks from Lake
//! Tai, a small pond, and a hall of three bays at the far end.
use super::*;
use crate::geometry::Builder;
use crate::parts::wire;

/// The garden: `[x0, x1, z0, z1]`, and the stone round it.
const YARD: [f32; 4] = [113., 132.4, 56.3, 70.];
const WING: [f32; 4] = [109.5, 141., 54., 72.];
const GROUND: f32 = UPPER;
const WALLS: f32 = CORNER;
/// The round gate's middle and radius.
const GATE: Vec2 = Vec2::new(66.9, UPPER + 1.7);
const GATE_R: f32 = 1.55;
/// The scholar's hall: its front, its inside and its ceiling.
const FRONT: f32 = 130.;
const ROOM: [f32; 4] = [130.3, 139.6, 58.3, 68.7];
const CEILING: f32 = 17.2;

const WHITE: Colour = [186, 184, 174];
const TILE: Colour = [84, 88, 92];
/// The edges of the tile.
const EDGE: Colour = [80, 84, 88];
const BRICK: Colour = [116, 120, 120];
const TIMBER: Colour = [78, 50, 38];
const ROCK: Colour = [142, 144, 138];
const LEAF: Colour = [82, 114, 62];

pub(super) fn draw(s: &mut Site) {
    skylight(s);
    if !s.near() {
        return;
    }
    shell(s);
    moon_gate(s);
    walk(s);
    pavilion(s);
    study(s);
    rocks(s);
    planting(s);
    let [x0, x1, z0, z1] = YARD;
    let room = [
        v(x0 - 0.1, GROUND - 0.1, z0 - 0.1),
        v(x1 + 0.1, 25., z1 + 0.1),
    ];
    for x in [116.5, 122.5, 128.] {
        for z in [59.5, 66.] {
            daylight(s, 0.5, v(x, 20.4, z), 11.5, room);
        }
    }
    let passage = [v(109.4, GROUND - 0.1, 65.), v(112.5, 16.4, 68.8)];
    lamp(s, 0.45, v(111., 15.6, 66.9), 4., passage);
    let [x0, x1, z0, z1] = ROOM;
    let room = [
        v(x0 - 0.1, GROUND, z0 - 0.1),
        v(x1 + 0.1, CEILING + 0.1, z1 + 0.1),
    ];
    for z in [60.4, 66.6] {
        lamp(s, 0.52, v(135., 16.2, z), 7.5, room);
    }
}

fn skylight(s: &mut Site) {
    let [x0, x1, z0, z1] = YARD;
    let [w0, w1, d0, d1] = WING;
    let top = CORNER + 2.4;
    if !s.near() {
        let at = [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0];
        s.with_finish(Finish::Glass, |s| {
            s.taper([86, 108, 122], at, CORNER, top, [8., 1.]);
        });
        return;
    }
    // The roof round it, then a hipped net of steel.
    for at in [
        [w0, x0, d0, d1],
        [x1, w1, d0, d1],
        [x0, x1, d0, z0],
        [x0, x1, z1, d1],
    ] {
        let [a, b, c, d] = at;
        solid_box(&mut s.m, LIMESTONE, v(a, WALLS - 0.3, c), v(b, WALLS, d));
    }
    let (mid, ridge) = ((z0 + z1) / 2., [x0 + 5.7, x1 - 5.7]);
    let p = |x: f32, y: f32, z: f32| v(x, y, z);
    for z in [z0, z1] {
        net(s, [14, 5], 0.04, |u, t| {
            let foot = p(x0 + (x1 - x0) * u, WALLS, z);
            foot.lerp(p(ridge[0] + (ridge[1] - ridge[0]) * u, top, mid), t)
        });
    }
    for (x, r) in [(x0, ridge[0]), (x1, ridge[1])] {
        net(s, [10, 5], 0.04, |u, t| {
            p(x, WALLS, z0 + (z1 - z0) * u).lerp(p(r, top, mid), t)
        });
    }
    s.m.collide(
        p((x0 + x1) / 2., WALLS + 0.3, mid),
        v(x1 - x0, 0.5, z1 - z0),
    );
}

/// The white walls with their copings of tile, and the paving of grey brick.
fn shell(s: &mut Site) {
    let [x0, x1, z0, z1] = YARD;
    let [w0, w1, d0, d1] = WING;
    let y = [GROUND, WALLS - 0.3];
    let m = &mut s.m;
    wall(m, WHITE, true, [x0 - 0.6, x1], [d0, z0], y, &[]);
    wall(m, WHITE, true, [x0 - 0.6, x1], [z1, d1], y, &[]);
    // The passage from the galleries, between solid walls.
    for z in [[d0, 65.1], [68.7, d1]] {
        solid_box(m, WHITE, v(w0, GROUND, z[0]), v(x0 - 0.6, y[1], z[1]));
    }
    solid_box(m, WHITE, v(w0, 16.3, 65.1), v(x0 - 0.6, y[1], 68.7));
    deco_box(
        m,
        BRICK,
        v(w0, GROUND - 0.02, 65.1),
        v(x0, GROUND + 0.02, 68.7),
    );
    // Round the scholar's hall.
    let [a0, a1, b0, b1] = ROOM;
    solid_box(m, WHITE, v(a1, GROUND, d0), v(w1, y[1], d1));
    solid_box(m, WHITE, v(a0, GROUND, z0), v(a1, y[1], b0));
    solid_box(m, WHITE, v(a0, GROUND, b1), v(a1, y[1], z1));
    for z in [[d0, z0], [z1, d1]] {
        solid_box(m, WHITE, v(x1, GROUND, z[0]), v(a1, y[1], z[1]));
    }
    solid_box(m, WHITE, v(x1, CEILING + 0.3, b0), v(a1, y[1], b1));
    solid_box(m, TIMBER, v(a0, CEILING, b0), v(a1, CEILING + 0.3, b1));
    deco_box(m, BRICK, v(x0, GROUND - 0.02, z0), v(a0, GROUND + 0.02, z1));
    deco_box(m, [96, 98, 98], v(a0, GROUND, b0), v(a1, GROUND + 0.03, b1));
    if s.full() {
        let joint = s.m.part([92, 95, 95]);
        let y = GROUND + 0.024;
        let mut line = |a: [f32; 2], b: [f32; 2]| {
            let quad = [
                v(a[0], y, a[1]),
                v(b[0], y, a[1]),
                v(b[0], y, b[1]),
                v(a[0], y, b[1]),
            ];
            face(joint, &quad, Vec3::Y);
        };
        for k in 1..34 {
            let x = x0 + 0.5 * k as f32;
            line([x - 0.012, z0], [x + 0.012, z1]);
        }
        for k in 1..27 {
            let z = z0 + 0.5 * k as f32;
            line([x0, z - 0.012], [FRONT, z + 0.012]);
        }
    }
    // Copings of tile along the long wall and over the gate.
    coping(s, Wall::new([121.5, z0], [0., 1.], s.lod), 17., 17.4);
    coping(s, Wall::new([x0, 63.1], [1., 0.], s.lod), 13.4, 17.4);
}

/// A little roof of tile along a wall.
fn coping(s: &mut Site, side: Wall, len: f32, y: f32) {
    let out = point(side.out, 0.);
    let half = len / 2.;
    let quad = [
        side.point(-half, y, 0.55),
        side.point(half, y, 0.55),
        side.point(half, y + 0.42, 0.),
        side.point(-half, y + 0.42, 0.),
    ];
    s.with_finish(Finish::RoofTile, |s| {
        face(s.m.part(TILE), &quad, out + Vec3::Y);
    });
    side.rib(s.m.part(EDGE), [-half, half], [y - 0.08, y], 0.55);
    if s.full() {
        for u in bays(len, (len / 0.45) as usize) {
            let (a, b) = (side.point(u, y + 0.02, 0.57), side.point(u, y + 0.45, 0.));
            wire(s.m.part([70, 74, 78]), a, b, 0.045);
        }
    }
}

/// The round gate in the garden's first wall.
fn moon_gate(s: &mut Site) {
    let (x0, x1) = (YARD[0] - 0.6, YARD[0]);
    let n = s.steps(28, 16, 0);
    let (lo, hi) = (v2(YARD[2], GROUND), v2(YARD[3], WALLS - 0.3));
    // Out from the gate's middle to the wall's edge, and the same on the circle.
    let ring =
        |k: usize| GATE + Vec2::from_angle(TAU * k as f32 / n as f32 + PI / n as f32) * GATE_R;
    let edge = |k: usize| {
        let d = (ring(k) - GATE).normalize();
        let reach = |d: f32, c: f32, lo: f32, hi: f32| {
            if d > 1e-4 {
                (hi - c) / d
            } else if d < -1e-4 {
                (lo - c) / d
            } else {
                f32::MAX
            }
        };
        let t = reach(d.x, GATE.x, lo.x, hi.x).min(reach(d.y, GATE.y, lo.y, hi.y));
        GATE + d * t
    };
    let at = |x: f32, p: Vec2| v(x, p.y, p.x);
    for (x, out) in [(x0, Vec3::NEG_X), (x1, Vec3::X)] {
        for k in 0..n {
            let (a, b) = (edge(k), edge(k + 1));
            let quad = [ring(k), ring(k + 1), b, a].map(|p| at(x, p));
            face(s.m.part(WHITE), &quad, out);
            // The corner of the wall between two of its sides.
            if (a.x - b.x).abs() > 1e-3 && (a.y - b.y).abs() > 1e-3 {
                let pick = |a: f32, b: f32, lo: f32, hi: f32| {
                    if (a - lo).abs().min((b - lo).abs()) < 1e-3 {
                        lo
                    } else {
                        hi
                    }
                };
                let c = v2(pick(a.x, b.x, lo.x, hi.x), pick(a.y, b.y, lo.y, hi.y));
                face(s.m.part(WHITE), &[a, b, c].map(|p| at(x, p)), out);
            }
        }
    }
    for k in 0..n {
        let quad = [
            at(x0, ring(k)),
            at(x1, ring(k)),
            at(x1, ring(k + 1)),
            at(x0, ring(k + 1)),
        ];
        let hub = at((x0 + x1) / 2., GATE);
        face(s.m.part(BRICK), &quad, hub - (quad[0] + quad[2]) / 2.);
        // Its frame of dark brick.
        for (x, out) in [(x0 - 0.03, Vec3::NEG_X), (x1 + 0.03, Vec3::X)] {
            let wide = |p: Vec2| GATE + (p - GATE) * 1.1;
            let quad = [ring(k), ring(k + 1), wide(ring(k + 1)), wide(ring(k))].map(|p| at(x, p));
            face(s.m.part(BRICK), &quad, out);
        }
    }
    let mut stop = |z: [f32; 2], y: [f32; 2]| {
        let c = v((x0 + x1) / 2., (y[0] + y[1]) / 2., (z[0] + z[1]) / 2.);
        s.m.collide(c, v(x1 - x0, y[1] - y[0], z[1] - z[0]));
    };
    let (c, r) = (GATE, GATE_R);
    stop([lo.x, c.x - r], [lo.y, hi.y]);
    stop([c.x + r, hi.x], [lo.y, hi.y]);
    for k in 0..8 {
        let edge = |k: usize| -r + 2. * r * k as f32 / 8.;
        let (a, b) = (edge(k), edge(k + 1));
        let high = (r * r - a.abs().max(b.abs()).powi(2)).max(0.).sqrt();
        stop([c.x + a, c.x + b], [c.y + high, hi.y]);
        if c.y - high > lo.y {
            stop([c.x + a, c.x + b], [lo.y, c.y - high]);
        }
    }
}

/// The covered walk down the long wall, with windows of lattice behind it, no two alike.
fn walk(s: &mut Site) {
    let z1 = YARD[3];
    let back = Wall::new([121.5, z1], [0., -1.], s.lod);
    for (k, u) in bays(15., 5).enumerate() {
        lattice(s, back, [u, GROUND + 1.9], [0.85, 0.6], k);
    }
    // It steps out in the middle, round a corner with bamboo in it.
    let runs = [
        ([113., 121.], 67.4),
        ([121., 127.], 66.2),
        ([127., FRONT], 67.4),
    ];
    for ([a, b], z) in runs {
        let eaves = Wall::new([(a + b) / 2., z], [0., -1.], s.lod);
        let len = b - a;
        let p = |x: f32, y: f32, z: f32| v(x, y, z);
        let (low, high) = (GROUND + 2.9, GROUND + 4.2);
        s.with_finish(Finish::RoofTile, |s| {
            let quad = [
                p(a, low, z - 0.5),
                p(b, low, z - 0.5),
                p(b, high, z1),
                p(a, high, z1),
            ];
            face(s.m.part(TILE), &quad, v(0., 1., -0.4));
        });
        let under = [
            p(a, low - 0.06, z - 0.5),
            p(b, low - 0.06, z - 0.5),
            p(b, high - 0.06, z1),
            p(a, high - 0.06, z1),
        ];
        face(s.m.part(TIMBER), &under, Vec3::NEG_Y);
        for x in [a, b] {
            let end = [
                p(x, low - 0.06, z - 0.5),
                p(x, low, z - 0.5),
                p(x, high, z1),
                p(x, high - 0.06, z1),
            ];
            for out in [Vec3::X, Vec3::NEG_X] {
                face(s.m.part(EDGE), &end, out);
            }
        }
        for k in 0..4 {
            let t = (k as f32 + 0.5) / 4.;
            let at = p(
                (a + b) / 2.,
                low + (high - low) * t + 0.1,
                z - 0.5 + (z1 - z + 0.5) * t,
            );
            s.m.collide(at, v(len, 0.36, (z1 - z + 0.5) / 4.));
        }
        if s.full() {
            for u in bays(len, (len / 0.4) as usize) {
                let x = (a + b) / 2. + u;
                wire(
                    s.m.part([70, 74, 78]),
                    p(x, low + 0.03, z - 0.52),
                    p(x, high + 0.03, z1),
                    0.05,
                );
            }
        }
        eaves.bar(
            s.m.part(TIMBER),
            [-len / 2., len / 2.],
            [low - 0.3, low - 0.08],
            [-0.1, 0.1],
        );
        let n = (len / 2.6).round() as usize;
        for k in 0..=n {
            let x = a + 0.1 + (len - 0.2) * k as f32 / n as f32;
            // Nothing stands before the round gate.
            if x < 115. {
                continue;
            }
            solid_box(
                &mut s.m,
                TIMBER,
                p(x - 0.09, GROUND, z - 0.09),
                p(x + 0.09, low, z + 0.09),
            );
        }
        for u in bays(len, n) {
            let x = (a + b) / 2. + u;
            let (half, open) = (len / n as f32 / 2., x < 115.5 || x > 127.);
            if open {
                continue;
            }
            rail(s, Wall::new([x, z], [0., -1.], s.lod), half);
        }
    }
}

/// A low rail of timber with a lattice under a seat.
fn rail(s: &mut Site, side: Wall, half: f32) {
    let y = GROUND;
    side.bar(
        s.m.part(TIMBER),
        [-half, half],
        [y + 0.5, y + 0.58],
        [-0.2, 0.2],
    );
    side.bar(
        s.m.part(TIMBER),
        [-half, half],
        [y + 0.06, y + 0.12],
        [-0.04, 0.04],
    );
    if s.full() {
        for u in bays(2. * half, 9) {
            side.bar(
                s.m.part(TIMBER),
                [u - 0.02, u + 0.02],
                [y + 0.12, y + 0.5],
                [-0.02, 0.02],
            );
        }
    }
    let c = side.point(0., y + 0.29, 0.);
    s.m.collide(c, v(2. * half, 0.58, 0.4));
}

/// A window of grey lattice in one of five patterns, with leaves behind it.
fn lattice(s: &mut Site, side: Wall, [u, y]: [f32; 2], [w, h]: [f32; 2], kind: usize) {
    side.rib(
        s.m.part(BRICK),
        [u - w - 0.1, u + w + 0.1],
        [y - h - 0.1, y + h + 0.1],
        0.03,
    );
    side.rib(
        s.m.part([150, 164, 134]),
        [u - w, u + w],
        [y - h, y + h],
        0.04,
    );
    if !s.full() {
        return;
    }
    let p = |a: f32, b: f32| side.point(u + a * w, y + b * h, 0.06);
    let mut line = |a: [f32; 2], b: [f32; 2]| {
        wire(s.m.part(BRICK), p(a[0], a[1]), p(b[0], b[1]), 0.022);
    };
    for k in 1..6 {
        let t = -1. + k as f32 / 3.;
        match kind {
            0 => {
                line([t, -1.], [t, 1.]);
                line([-1., t], [1., t]);
            }
            1 => {
                line([t, -1.], [-1., t]);
                line([t, 1.], [1., t]);
                line([-1., -t], [t, 1.]);
                line([t, -1.], [1., -t]);
            }
            2 => {
                let r = k as f32 / 6.;
                for (a, b) in [
                    ([-r, -r], [r, -r]),
                    ([r, -r], [r, r]),
                    ([r, r], [-r, r]),
                    ([-r, r], [-r, -r]),
                ] {
                    line(a, b);
                }
            }
            3 => {
                line([t, -1.], [-t * 0.6, 1.]);
                line([-1., t], [1., -t * 0.5]);
            }
            _ => {
                let a = PI * k as f32 / 6.;
                line([-a.cos(), -a.sin()], [a.cos(), a.sin()]);
                line([t, -1.], [t, -0.6]);
                line([t, 0.6], [t, 1.]);
            }
        }
    }
}

/// The half pavilion against the long wall, its corners flung up.
fn pavilion(s: &mut Site) {
    let (x, z) = (119.5, YARD[2]);
    let (half, deep) = (2.1, 2.6);
    let y = GROUND;
    solid_box(
        &mut s.m,
        BRICK,
        v(x - half - 0.3, y, z),
        v(x + half + 0.3, y + 0.3, z + deep + 0.3),
    );
    for a in [x - half, x + half] {
        solid_box(
            &mut s.m,
            TIMBER,
            v(a - 0.1, y, z + deep - 0.1),
            v(a + 0.1, y + 3.5, z + deep + 0.1),
        );
        deco_box(
            &mut s.m,
            TIMBER,
            v(a - 0.08, y + 3.1, z),
            v(a + 0.08, y + 3.4, z + deep),
        );
        let side = Wall::new([a, z + deep / 2.], [1., 0.], s.lod);
        side.bar(
            s.m.part(TIMBER),
            [-deep / 2., deep / 2.],
            [y + 0.75, y + 0.83],
            [-0.18, 0.18],
        );
        if s.full() {
            for u in bays(deep, 8) {
                side.bar(
                    s.m.part(TIMBER),
                    [u - 0.02, u + 0.02],
                    [y + 0.3, y + 0.75],
                    [-0.02, 0.02],
                );
            }
        }
        s.m.collide(v(a, y + 0.5, z + deep / 2.), v(0.36, 0.7, deep));
    }
    let front = Wall::new([x, z + deep], [0., 1.], s.lod);
    front.bar(
        s.m.part(TIMBER),
        [-half, half],
        [y + 3.1, y + 3.4],
        [-0.1, 0.1],
    );
    if s.full() {
        for u in bays(2. * half, 14) {
            front.bar(
                s.m.part(TIMBER),
                [u - 0.02, u + 0.02],
                [y + 2.75, y + 3.1],
                [-0.02, 0.02],
            );
        }
        front.bar(
            s.m.part(TIMBER),
            [-half, half],
            [y + 2.72, y + 2.77],
            [-0.04, 0.04],
        );
    }
    let c = v2(x, z + 0.3);
    s.swept_roof(TILE, c, v2(half + 0.8, deep + 0.6), 0., [y + 3.4, 2.3]);
    deco_box(
        &mut s.m,
        TIMBER,
        v(x - half - 0.7, y + 3.36, z),
        v(x + half + 0.7, y + 3.42, z + deep + 0.8),
    );
    s.m.collide(v(x, y + 3.9, z + 1.5), v(5., 1., 3.2));
    let back = Wall::new([x, z], [0., 1.], s.lod);
    lattice(s, back, [0., y + 1.9], [1.2, 0.8], 4);
}

/// The scholar's hall: a front of lattice doors, all open in the middle, and his table inside.
fn study(s: &mut Site) {
    let y = GROUND;
    let [a0, a1, b0, b1] = ROOM;
    let mid = (b0 + b1) / 2.;
    // The terrace to watch the moon from.
    solid_box(&mut s.m, BRICK, v(127.7, y, 59.6), v(FRONT, y + 0.22, 66.4));
    let front = Wall::new([FRONT, mid], [-1., 0.], s.lod);
    let half = (b1 - b0) / 2.;
    for u in [-half + 0.12, -1.75, 1.75, half - 0.12] {
        let c = front.point(u, 0., -0.1);
        solid_box(
            &mut s.m,
            TIMBER,
            c + v(-0.13, y, -0.13),
            c + v(0.13, CEILING, 0.13),
        );
    }
    let bar = |s: &mut Site, u: [f32; 2], y: [f32; 2], d: f32| {
        front.bar(s.m.part(TIMBER), u, y, [-0.1 - d, -0.1 + d]);
    };
    bar(s, [-half, half], [CEILING - 0.45, CEILING], 0.1);
    bar(s, [-half, half], [CEILING - 1.25, CEILING - 1.15], 0.05);
    for u in bays(2. * half, s.steps(36, 12, 0)) {
        bar(
            s,
            [u - 0.02, u + 0.02],
            [CEILING - 1.15, CEILING - 0.45],
            0.03,
        );
    }
    for (from, to) in [(-half, -1.75), (1.75, half)] {
        front.bar(s.m.part(TIMBER), [from, to], [y, y + 1.1], [-0.14, -0.06]);
        for u in bays(to - from, s.steps(16, 6, 0)) {
            let u = (from + to) / 2. + u;
            bar(s, [u - 0.02, u + 0.02], [y + 1.1, CEILING - 1.15], 0.02);
        }
        for h in [1.6, 2.1, 2.6, 3.1] {
            bar(s, [from, to], [y + h, y + h + 0.03], 0.02);
        }
        let c = front.point((from + to) / 2., (y + CEILING) / 2., -0.1);
        s.m.collide(c, v(0.2, CEILING - y, to - from));
    }
    s.m.collide(v(FRONT + 0.1, CEILING - 0.6, mid), v(0.2, 1.3, 2. * half));
    // Its roof hangs out over the terrace.
    let p = |x: f32, y: f32, z: f32| v(x, y, z);
    let (low, high) = (CEILING - 0.1, CEILING + 2.1);
    let roof = |x: f32, z: f32| {
        let t = (x - (FRONT - 1.3)) / (YARD[1] - FRONT + 1.3);
        let end = ((z - mid).abs() / (half + 1.)).powi(6) * 0.5 * (1. - t);
        p(x, low + (high - low) * (0.6 * t + 0.4 * t * t) + end, z)
    };
    let (rows, cols) = (s.steps(5, 3, 0), s.steps(16, 8, 0));
    let (z0, z1) = (mid - half - 0.8, mid + half + 0.8);
    let mut slopes = Vec::new();
    for i in 0..rows {
        for j in 0..cols {
            let x = |i: usize| FRONT - 1.3 + (YARD[1] - FRONT + 1.3) * i as f32 / rows as f32;
            let z = |j: usize| z0 + (z1 - z0) * j as f32 / cols as f32;
            let quad = [
                roof(x(i), z(j)),
                roof(x(i + 1), z(j)),
                roof(x(i + 1), z(j + 1)),
                roof(x(i), z(j + 1)),
            ];
            slopes.extend([[0, 1, 2], [0, 2, 3]].map(|tri| tri.map(|k: usize| quad[k])));
        }
    }
    for tri in &slopes {
        let under = tri.map(|p| p - Vec3::Y * 0.05);
        face(s.m.part(TIMBER), &under, v(0.4, -1., 0.));
    }
    s.with_finish(Finish::RoofTile, |s| {
        for tri in &slopes {
            face(s.m.part(TILE), tri, v(-0.4, 1., 0.));
        }
    });
    s.m.collide(
        p(FRONT + 0.6, CEILING + 1., mid),
        v(3.4, 1.4, 2. * half + 1.),
    );
    // Beams, a long table, two chairs, a scroll and a lantern.
    for u in bays(a1 - a0, 5) {
        let x = (a0 + a1) / 2. + u;
        deco_box(
            &mut s.m,
            TIMBER,
            p(x - 0.1, CEILING - 0.35, b0),
            p(x + 0.1, CEILING, b1),
        );
    }
    let x = 137.4;
    solid_box(
        &mut s.m,
        TIMBER,
        p(x - 0.4, y + 0.85, mid - 1.5),
        p(x + 0.4, y + 0.93, mid + 1.5),
    );
    for (dx, dz) in [(-0.35, -1.3), (0.35, -1.3), (-0.35, 1.3), (0.35, 1.3)] {
        wire(
            s.m.part(TIMBER),
            p(x + dx, y, mid + dz),
            p(x + dx, y + 0.85, mid + dz),
            0.045,
        );
    }
    asia::jar(s, p(x, y + 0.93, mid - 1.), 0.45, [120, 148, 132]);
    for z in [mid - 2.6, mid + 2.6] {
        solid_box(
            &mut s.m,
            TIMBER,
            p(x - 0.3, y + 0.42, z - 0.3),
            p(x + 0.3, y + 0.5, z + 0.3),
        );
        deco_box(
            &mut s.m,
            TIMBER,
            p(x + 0.24, y + 0.5, z - 0.3),
            p(x + 0.3, y + 1.15, z + 0.3),
        );
        for (dx, dz) in [(-0.26, -0.26), (0.26, -0.26), (-0.26, 0.26), (0.26, 0.26)] {
            wire(
                s.m.part(TIMBER),
                p(x + dx, y, z + dz),
                p(x + dx, y + 0.45, z + dz),
                0.035,
            );
        }
    }
    let end = Wall::new([a1, mid], [-1., 0.], s.lod);
    end.rib(
        s.m.part([176, 164, 136]),
        [-0.7, 0.7],
        [y + 1.5, y + 3.9],
        0.04,
    );
    if s.full() {
        // Mountains in ink.
        let out = Vec3::NEG_X;
        for (k, (u, h, high)) in [(-0.3, 2.3, 1.1), (0.25, 2.1, 0.8), (0.05, 1.8, 0.6)]
            .into_iter()
            .enumerate()
        {
            let q = |a: f32, b: f32| end.point(u + a, y + h + b, 0.05 + 0.004 * k as f32);
            let grey = 118 - 20 * k as u8;
            let hill = [
                q(-0.3, 0.),
                q(0.35, 0.),
                q(0.12, high * 0.7),
                q(0.02, high),
                q(-0.14, high * 0.75),
            ];
            face(s.m.part([grey, grey, grey - 6]), &hill, out);
        }
    }
}

/// Rocks from Lake Tai, tall and worn through by water, and the pond at the foot of one group.
fn rocks(s: &mut Site) {
    let y = GROUND;
    for (k, (x, z, h)) in [
        (124.6, 57.6, 3.2),
        (125.7, 57.2, 2.2),
        (123.6, 57.1, 1.5),
        (126.6, 57.9, 1.1),
        (114.2, 57.4, 2.4),
        (115.4, 57.0, 1.7),
        (128.6, 57.4, 1.9),
        (123.4, 65.2, 0.9),
    ]
    .into_iter()
    .enumerate()
    {
        rock(s, v(x, y, z), h, k);
    }
    // The pond, edged with low stones.
    let c = v2(114.9, 59.4);
    let edge = |k: usize, r: f32| {
        let a = TAU * k as f32 / 12.;
        c + v2(a.cos() * 1.35, a.sin() * 1.6) * (r + 0.1 * (2.6 * k as f32).sin())
    };
    s.with_finish(Finish::Pond, |s| {
        let pool: Vec<Vec3> = (0..12).map(|k| point(edge(k, 1.), y + 0.1)).collect();
        face(s.m.part([52, 74, 70]), &pool, Vec3::Y);
    });
    for k in 0..12 {
        rock(
            s,
            point(edge(k, 1.02), y),
            0.3 + 0.08 * (k % 3) as f32,
            k + 20,
        );
    }
    if s.full() {
        for k in 0..7 {
            let a = 2.4 * k as f32;
            let at = point(c + Vec2::from_angle(a) * (0.35 + 0.09 * k as f32), y + 0.12);
            let st = Stand::new(at, a + 1.6, 1.);
            let fish = [
                (v(-0.2, 0., 0.), 0.07, 0.004),
                (v(-0.12, 0., 0.), 0.015, 0.01),
                (v(0.02, 0., 0.), 0.05, 0.02),
                (v(0.14, 0., 0.), 0.012, 0.01),
            ];
            let paint = [[206, 104, 52], [196, 186, 172], [190, 70, 44]][k % 3];
            tube(s.m.part(paint), &st, &fish, 6);
        }
    }
}

fn rock(s: &mut Site, at: Vec3, h: f32, seed: usize) {
    let k = seed as f32;
    let (rows, n) = (s.steps(if h > 1. { 7 } else { 3 }, 3, 0), s.steps(9, 6, 0));
    let wide = 0.34 * h.powf(0.7);
    let lump = |i: usize, j: usize| {
        let t = i as f32 / rows as f32;
        let a = TAU * (j % n) as f32 / n as f32;
        let bend = v(
            0.2 * (3.1 * t + k).sin(),
            0.,
            0.2 * (2.7 * t + 1.7 * k).cos(),
        ) * h
            * 0.4
            * t;
        let girth = wide * (1. + 0.38 * (5.3 * t + 2. * k).sin()) * (1. - 0.75 * t.powi(4));
        let r = girth * (1. + 0.3 * (3. * a + 4. * t + k).sin() + 0.16 * (5. * a - 7. * t).cos());
        at + bend + v(r * a.cos(), h * t, r * a.sin())
    };
    let b: &mut Builder = s.m.part(ROCK);
    for i in 0..rows {
        let hub = (0..n).map(|j| lump(i, j) + lump(i + 1, j)).sum::<Vec3>() / (2 * n) as f32;
        for j in 0..n {
            let quad = [
                lump(i, j),
                lump(i, j + 1),
                lump(i + 1, j + 1),
                lump(i + 1, j),
            ];
            for tri in [[0, 1, 2], [0, 2, 3]] {
                let tri = tri.map(|k: usize| quad[k]);
                face(b, &tri, (tri[0] + tri[1] + tri[2]) / 3. - hub);
            }
        }
    }
    let top: Vec<Vec3> = (0..n).map(|j| lump(rows, j)).collect();
    let hub = top.iter().sum::<Vec3>() / n as f32;
    for j in 0..n {
        face(
            b,
            &[top[j], top[(j + 1) % n], hub + Vec3::Y * 0.03],
            Vec3::Y,
        );
    }
    // The hollows that make such a stone worth the carriage.
    if s.full() && h > 1.2 {
        for i in 1..rows - 1 {
            let j = (i * 4 + seed) % n;
            let mid = (lump(i, j) + lump(i, j + 1) + lump(i + 1, j) + lump(i + 1, j + 1)) / 4.;
            let out = (mid - at).with_y(0.).normalize_or(Vec3::X);
            let side = out.cross(Vec3::Y);
            let hole: Vec<Vec3> = (0..7)
                .map(|k| Vec2::from_angle(TAU * k as f32 / 7.))
                .map(|a| {
                    mid + out * 0.04 + side * a.x * 0.1 * h.sqrt() + Vec3::Y * a.y * 0.14 * h.sqrt()
                })
                .collect();
            face(s.m.part([64, 66, 64]), &hole, out);
        }
    }
    if h > 0.6 {
        s.m.collide(at + Vec3::Y * h / 2., v(1.6 * wide, h, 1.6 * wide));
    }
}

/// Bamboo by the walk, a banana plant by the pavilion, and a small pine.
fn planting(s: &mut Site) {
    let y = GROUND;
    let stalks = s.steps(16, 8, 0);
    for k in 0..stalks {
        let x = 121.6 + 5. * ((k * 7 % stalks) as f32 / stalks as f32);
        let z = 65.4 + 0.5 * (1.9 * k as f32).sin();
        let high = 3.6 + 1.6 * ((k * 5 % 7) as f32 / 7.);
        let foot = v(x, y, z);
        let tip = foot
            + v(
                0.35 * (k as f32).sin(),
                high,
                -0.4 - 0.25 * (2.2 * k as f32).cos(),
            );
        wire(s.m.part([112, 132, 74]), foot, tip, 0.022);
        for j in 0..s.steps(9, 3, 0) {
            let t = 0.4 + 0.6 * j as f32 / 9.;
            let a = 2.4 * (j + k) as f32;
            leaf(s, foot.lerp(tip, t), a, [0.42, 0.05], -0.35);
        }
    }
    for (x, z, high) in [(116.6, 57.1, 2.1), (122.4, 57.2, 2.6)] {
        for j in 0..8 {
            let a = 0.2 + 0.36 * j as f32;
            let foot = v(x, y + 0.5 * high, z);
            leaf(s, foot, a, [0.62 * high, 0.24], 0.55 - 0.2 * (j % 3) as f32);
        }
        wire(
            s.m.part([106, 124, 70]),
            v(x, y, z),
            v(x, y + 0.55 * high, z),
            0.08,
        );
    }
    // The pine, on a leaning trunk.
    let foot = v(128.9, y, 58.6);
    let joints = [
        foot,
        foot + v(-0.3, 0.9, 0.2),
        foot + v(-0.1, 1.8, 0.5),
        foot + v(-0.6, 2.5, 0.8),
    ];
    for pair in joints.windows(2) {
        wire(s.m.part([92, 72, 56]), pair[0], pair[1], 0.06);
    }
    for (k, at) in [joints[1], joints[2], joints[3]].into_iter().enumerate() {
        let c = at + v(0.2 * (k as f32 - 1.), 0.15, 0.1);
        let r = 0.75 - 0.1 * k as f32;
        s.roundel(
            [66, 92, 58],
            [c.x, c.z],
            &[
                (0.5 * r, c.y),
                (r, c.y + 0.1),
                (0.5 * r, c.y + 0.3),
                (0.05, c.y + 0.36),
            ],
        );
    }
}

/// A leaf from `at` out along `a`, `[long, wide]`, rising then hanging.
fn leaf(s: &mut Site, at: Vec3, a: f32, [long, wide]: [f32; 2], lift: f32) {
    let out = point(Vec2::from_angle(a), 0.);
    let side = out.cross(Vec3::Y) * wide;
    let mid = at + out * 0.5 * long + Vec3::Y * long * lift;
    let tip = at + out * long + Vec3::Y * long * (lift - 0.25);
    let b = s.m.part(LEAF);
    for (tri, up) in [
        ([at, mid - side, mid + side], 1.),
        ([mid - side, tip, mid + side], 1.),
        ([at, mid - side, mid + side], -1.),
        ([mid - side, tip, mid + side], -1.),
    ] {
        face(b, &tri, Vec3::Y * up);
    }
}
