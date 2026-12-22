//! The Elevador de Santa Justa: Raoul Mesnard's neo-Gothic iron lift tower, 45 m high, with a
//! footbridge from its head to the Largo do Carmo.
//!
//! Local `+x` points uphill along the footbridge, west by south.
use super::*;

const IRON: Colour = [136, 134, 118];
const SHADOW: Colour = [92, 92, 84];
const WOOD: Colour = [126, 78, 44];
const GLASS_PANE: Colour = [96, 118, 122];
const PAVING: Colour = [188, 180, 166];

/// The lift tower's half plan, its storeys' height, and the footbridge's deck.
const HALF: Vec2 = Vec2::new(3.8, 2.9);
const STOREY: f32 = 5.2;
const BRIDGE: f32 = 32.2;

pub(super) fn santa_justa(s: &mut Site) {
    s.block(PAVING, [0., 0., 17., 10.], 0., 0.6);
    shaft(s);
    for z in [-1.7, 1.7] {
        spiral(s, Vec2::new(5.4, z));
    }
    head(s);
    footbridge(s);
}

fn walls(lod: Lod) -> [(Wall, f32); 4] {
    Wall::sides([0., 0., 2. * HALF.x, 2. * HALF.y], lod)
}

fn shaft(s: &mut Site) {
    let lod = s.lod;
    for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
        // Each corner is a pair of iron columns.
        for (du, dv) in [(0., 0.), (-0.95 * u, 0.)] {
            let c = [u * HALF.x + du, v * HALF.y + dv];
            s.block(IRON, [c[0], c[1], 0.5, 0.5], 0., BRIDGE);
        }
    }
    // The two cabins' shafts, one cabin up and one down.
    for (x, y) in [(-1.6, 1.), (1.6, 22.)] {
        s.block(WOOD, [x, 0., 2.6, 4.2], y, y + 3.4);
        s.block(SHADOW, [x, 0., 0.3, 4.6], 0.6, BRIDGE);
        if s.near() {
            for (wall, len) in Wall::sides([x, 0., 2.6, 4.2], lod) {
                s.window_rows(
                    [GLASS_PANE, IRON],
                    wall,
                    len,
                    &[(y + 1.3, y + 2.9, Head::Round)],
                    [1.2, 0.8],
                );
            }
        }
    }
    for k in 1..=6 {
        let y = STOREY * k as f32 + 1.;
        let rect = [0., 0., 2. * HALF.x + 0.5, 2. * HALF.y + 0.5];
        s.block(IRON, rect, y - 0.25, y + 0.2);
        for (wall, len) in walls(lod) {
            storey(s, wall, len, [y - STOREY + 0.2, y - 0.25], k);
        }
    }
    s.m.collide(
        Vec3::new(0., 16., 0.),
        Vec3::new(2. * HALF.x, 32., 2. * HALF.y),
    );
}

/// One storey's tracery: tall pointed arches, a different number on each floor, over a pierced
/// panel.
fn storey(s: &mut Site, wall: Wall, len: f32, [lo, hi]: [f32; 2], k: usize) {
    if !s.near() {
        return;
    }
    let n = if len > 6. { 3 + k % 2 } else { 2 + k % 2 };
    let bay = (len - 0.6) / n as f32;
    let part = s.m.part(IRON);
    for u in bays(len - 0.6, n) {
        let o = Opening::new(u, 0.8 * bay, lo, hi - 0.5, Head::Pointed);
        wall.arch(part, o, [bay, hi], [-0.12, 0.05]);
        for side in [-0.5, 0.5] {
            wall.bar(
                part,
                [u + side * bay - 0.07, u + side * bay + 0.07],
                [lo, hi],
                [-0.1, 0.08],
            );
        }
        if wall.lod == Lod::Full {
            // Quatrefoil panel at the foot, drawn as a lattice of crossed bars.
            wall.bar(
                part,
                [u - bay / 2., u + bay / 2.],
                [lo + 1., lo + 1.12],
                [-0.05, 0.05],
            );
            for (a, b) in [(-0.5, 0.5), (0.5, -0.5)] {
                let p = wall.point(u + a * bay, lo, 0.);
                let q = wall.point(u + b * bay, lo + 1., 0.);
                wire(part, p, q, 0.05);
            }
        }
    }
}

/// A spiral stair climbing the tower's uphill side.
fn spiral(s: &mut Site, c: Vec2) {
    s.block(IRON, [c.x, c.y, 0.24, 0.24], 0., BRIDGE + 6.);
    let n = s.steps(150, 40, 0);
    let climb = BRIDGE + 6.;
    let at = |t: f32| c + Vec2::from_angle(TAU * 11. * t) * 1.35;
    for i in 0..n {
        let [t, u] = [i, i + 1].map(|i| i as f32 / n as f32);
        let [y0, y1] = [t * climb, u * climb];
        let part = s.m.part(IRON);
        let tread = [point(c, y0), point(at(t), y0), point(at(u), y0)];
        face(part, &tread, Vec3::Y);
        face(part, &tread, Vec3::NEG_Y);
        wire(part, point(at(t), y0 + 1.), point(at(u), y1 + 1.), 0.06);
    }
}

/// The machine storey and the lookout over it, wider than the shaft and railed.
fn head(s: &mut Site) {
    let lod = s.lod;
    let deck = [0., 0., 15., 8.5];
    s.taper(
        IRON,
        [0., 0., 2. * HALF.x + 0.6, 2. * HALF.y + 0.6],
        BRIDGE - 2.2,
        BRIDGE - 0.3,
        [14.6, 8.2],
    );
    s.block(IRON, deck, BRIDGE - 0.3, BRIDGE);
    let room = [0., 0., 8., 6.];
    s.block(SHADOW, room, BRIDGE, 38.2);
    for (wall, len) in Wall::sides(room, lod) {
        s.window_rows(
            [GLASS_PANE, IRON],
            wall,
            len,
            &[(33.2, 37., Head::Pointed)],
            [1.6, 1.1],
        );
    }
    s.block(IRON, [0., 0., 14., 8.], 38.2, 38.6);
    railing(s, deck, BRIDGE);
    railing(s, [0., 0., 14., 8.], 38.6);
    // An open crown of slender arches with a pavilion over the stairs.
    for (wall, len) in Wall::sides([0., 0., 7.4, 5.4], lod) {
        let n = if len > 6. { 4 } else { 3 };
        let bay = len / n as f32;
        for u in bays(len, n) {
            let o = Opening::new(u, 0.8 * bay, 38.6, 42.4, Head::Pointed);
            wall.arch(s.m.part(IRON), o, [bay, 43.2], [-0.12, 0.05]);
            let c = wall.point(u - bay / 2., 0., 0.).xz();
            column(s.m.part(IRON), c, 0.12, [38.6, 42.], lod);
        }
    }
    s.block(IRON, [0., 0., 8.2, 6.2], 43.2, 43.6);
    s.m.collide(Vec3::new(0., 41., 0.), Vec3::new(7.6, 5., 5.6));
    railing(s, [0., 0., 8.2, 6.2], 43.6);
    s.rod(IRON, Vec3::new(0., 43.6, 0.), Vec3::new(0., 45.6, 0.), 0.08);
}

fn railing(s: &mut Site, rect: [f32; 4], y: f32) {
    if !s.near() {
        return;
    }
    for (wall, len) in Wall::sides(rect, s.lod) {
        let half = 0.5 * len;
        let part = s.m.part(IRON);
        wall.bar(part, [-half, half], [y + 1., y + 1.1], [-0.1, 0.]);
        for u in bays(
            len,
            if wall.lod == Lod::Full {
                (len / 0.6) as usize
            } else {
                4
            },
        ) {
            wall.bar(part, [u - 0.03, u + 0.03], [y, y + 1.], [-0.08, -0.02]);
        }
    }
}

/// The 25 m footbridge: a deck between two lattice girders on one tall iron pier,
/// its far end on the terrace of the ruined Carmo convent.
fn footbridge(s: &mut Site) {
    let (x0, x1) = (7.4, 32.);
    s.block(
        IRON,
        [0.5 * (x0 + x1), 0., x1 - x0, 3.2],
        BRIDGE - 0.3,
        BRIDGE,
    );
    let n = s.steps(14, 7, 0);
    let step = (x1 - x0) / n.max(1) as f32;
    for z in [-1.6, 1.6] {
        for y in [BRIDGE - 2., BRIDGE + 1.2] {
            s.rod(IRON, Vec3::new(x0, y, z), Vec3::new(x1, y, z), 0.12);
        }
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|i| x0 + step * i as f32);
            for [ya, yb] in [[-2., 1.2], [1.2, -2.]] {
                wire(
                    s.m.part(IRON),
                    Vec3::new(a, BRIDGE + ya, z),
                    Vec3::new(b, BRIDGE + yb, z),
                    0.07,
                );
            }
        }
        for x in [21., 23.] {
            s.beam(
                IRON,
                Vec3::new(x + (x - 22.), 0., z * 1.5),
                Vec3::new(x, BRIDGE - 2., z),
                0.2,
            );
        }
    }
    // The Carmo terrace's retaining wall, which takes the bridge's uphill end.
    s.block(PAVING, [32.4, 0., 2.8, 5.6], 0., BRIDGE - 0.4);
    s.block(PAVING, [32.4, 0., 3.2, 6.], BRIDGE - 0.4, BRIDGE);
}
