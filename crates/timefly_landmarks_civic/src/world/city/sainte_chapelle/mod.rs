//! The Sainte-Chapelle, which Louis IX built between 1242 and 1248 for the Crown of Thorns: one
//! chapel on top of another. The household's, below, is low and painted. The king's, above, has
//! hardly any walls: fifteen windows of stained glass as high as a house stand between thin
//! piers, held up by buttresses outside. Hollow at `Lod::Full` and `Lod::Mid`, with a door on
//! each floor of its two-storeyed porch; [`inside`] paints and furnishes it.
//!
//! In the model's frame the west front looks along `+z` and the apse lies at `-z`. Measures from
//! the record: 36 m by 17 m outside and 42.5 m to the ridge, with a spire of 33 m on it; the
//! upper chapel 10.7 m wide and 20.6 m high, its windows 15.5 m high along the sides and 13.7 m
//! round the apse; the lower one 6.6 m high; the west rose 9 m across.

use super::*;
use crate::carved::Arches;
use crate::castles;
use crate::doors::OAK;
use crate::interiors::{FLOOR_Y, FOOTING_M, deck, wall};
use crate::models::{Collider, Side};
use crate::ornament::Panel;
use crate::stained::{PALE_GLASS, PARIS, Stained, rise};

mod inside;

/// The upper chapel's floor.
const UP: f32 = 8.0;
/// Half its width between the walls, and the walls' outer faces.
const HALF: f32 = 5.35;
const FACE: f32 = 6.15;
/// The west wall, inner face to outer face, and the front of the porch before it.
const WEST: [f32; 2] = [14.4, 15.4];
const PORCH: f32 = 18.6;
/// The middle of the apse's seven sides, and the four bays between it and the west wall.
const APSE: f32 = -11.1;
const BAYS: usize = 4;
const BAY: f32 = (WEST[0] - APSE) / BAYS as f32;
const SIDES: usize = 7;
/// Where the upper vault springs and how far it rises from there.
const SPRING: f32 = 21.0;
const RISE: f32 = 7.6;
/// The walls' tops and the roof's ridge.
const EAVES: f32 = 30.0;
const RIDGE: f32 = 42.5;
/// The windows along the sides and round the apse: sill, width and height.
const LONG_WINDOW: [f32; 3] = [11.0, 4.5, 15.5];
const APSE_WINDOW: [f32; 3] = [12.6, 1.95, 13.7];
/// The west rose: its middle and radius.
const ROSE: [f32; 2] = [20.2, 4.5];
/// The two doors, one over the other: half their width and their heads.
const DOOR: f32 = 1.5;
const HEADS: [f32; 2] = [5.4, 13.4];

const LEAD: Colour = [86, 93, 101];
const SHADE: Colour = [196, 184, 158];
/// The windows' stone from inside, against the light.
const TRACERY: Colour = [74, 62, 58];

/// A corner of the apse's seven sides at `r` from its middle: 0 meets the wall on `+x`.
fn corner(k: usize, r: f32) -> Vec2 {
    let way = Vec2::from_angle(-PI * k as f32 / SIDES as f32);
    Vec2::new(0., APSE) + way * r
}

/// The middle of a bay, from the west.
fn bay(i: usize) -> f32 {
    WEST[0] - BAY * (i as f32 + 0.5)
}

/// The chapel's outline, `r` from its axis.
fn outline(r: f32, west: f32) -> Vec<Vec2> {
    let apse = (0..=SIDES).map(|k| corner(k, r));
    [Vec2::new(-r, west), Vec2::new(r, west)]
        .into_iter()
        .chain(apse)
        .collect()
}

/// Every upright of the wall that has a window: the middle of its foot, the way out of it, and
/// whether it is one of the apse's.
fn windows(r: f32) -> Vec<(Vec2, Vec2, bool)> {
    let sides = (0..BAYS)
        .flat_map(|i| [-1.0f32, 1.].map(|s| (Vec2::new(s * r, bay(i)), Vec2::new(s, 0.), false)));
    let apse = (0..SIDES).map(|k| {
        let mid = 0.5 * (corner(k, r) + corner(k + 1, r));
        (mid, (mid - Vec2::new(0., APSE)).normalize(), true)
    });
    sides.chain(apse).collect()
}

/// The upper chapel's windows, seen from `side` on a wall `r` from the axis.
fn glaze(s: &mut Site, side: Side, r: f32) {
    let look = if side == Side::Inside { -1. } else { 1. };
    let lod = match (side, s.lod) {
        // From without they are dark, and need less.
        (Side::Outside, Lod::Full) => Lod::Mid,
        (_, lod) => lod,
    };
    let tracery = if side == Side::Inside { TRACERY } else { PALE };
    let mut glass = Stained::new(side, lod, tracery, PARIS);
    for (p, out, apse) in windows(r) {
        let [sill, wide, high] = if apse { APSE_WINDOW } else { LONG_WINDOW };
        let at = Panel::wall(point(p + out * look * 0.02, sill), point(out * look, 0.));
        glass.window(&at, [wide, high], if apse { 2 } else { 4 });
    }
    glass.of(PALE_GLASS);
    if s.near() {
        for (p, out, apse) in windows(r) {
            let wide = if apse { 1.5 } else { 3.0 };
            let at = Panel::wall(point(p + out * look * 0.02, 3.2), point(out * look, 0.));
            glass.window(&at, [wide, 3.4], 2);
        }
    }
    // The rose of the 1240s had straight spokes. The one that took its place in the 1490s
    // flickers like a fire, as its pictures of the end of the world do.
    let sweep = if s.phase == Some("flamboyant") {
        0.75
    } else {
        0.
    };
    let [y, radius] = ROSE;
    let z = if side == Side::Inside {
        WEST[0] - 0.02
    } else {
        WEST[1] + 0.02
    };
    let middle = Panel::wall(Vec3::new(0., y, z), Vec3::Z * look);
    glass.of(PARIS).rose(&middle, radius, 12, sweep);
    glass.draw(&mut s.m);
}

pub(super) fn sainte_chapelle(s: &mut Site) {
    if s.near() {
        shell(s);
        porch(s);
        inside::furnish(s);
        glaze(s, Side::Inside, HALF);
    } else {
        s.polygon(PALE, &outline(FACE, WEST[1]), 0., EAVES);
        s.block(PALE, [0., 17., 10.8, 3.2], 0., 14.8);
    }
    glaze(s, Side::Outside, FACE);
    buttresses(s);
    front(s);
    roof(s);
    spire(s);
}

/// The walls and the two floors.
fn shell(s: &mut Site) {
    let m = &mut s.m;
    let y = [-FOOTING_M, EAVES];
    for side in [-1.0f32, 1.] {
        let across = if side > 0. {
            [HALF, FACE]
        } else {
            [-FACE, -HALF]
        };
        wall(m, PALE, false, [APSE, WEST[1]], across, y, &[]);
    }
    let doorway = |head: f32| [[-DOOR, DOOR, head]];
    for (y, head) in [([-FOOTING_M, UP], HEADS[0]), ([UP, EAVES], HEADS[1])] {
        wall(m, PALE, true, [-HALF, HALF], WEST, y, &doorway(head));
        let foot = if y[0] < 0. { FLOOR_Y } else { UP };
        m.hang_doors(OAK, true, &doorway(head), [WEST[1] - 0.4, -1.], foot);
    }
    for k in 0..SIDES {
        let ring = [
            corner(k, HALF),
            corner(k, FACE),
            corner(k + 1, FACE),
            corner(k + 1, HALF),
        ];
        crate::parts::prism(m.part(PALE), &ring, y[0], y[1], true);
        let mid = ring.iter().sum::<Vec2>() / 4.;
        let out = mid - Vec2::new(0., APSE);
        m.colliders.push(Collider {
            shell: None,
            yaw: -out.to_angle(),
            centre: point(mid, 0.5 * (y[0] + y[1])),
            half: Vec3::new(0.4, 0.5 * (y[1] - y[0]), 0.5 * ring[1].distance(ring[2])),
        });
    }
    deck(m, SHADE, &outline(HALF, PORCH), [-FOOTING_M, FLOOR_Y]);
    let whole = outline(HALF, WEST[0]);
    deck(m, inside::HEAVEN, &whole, [UP - 0.8, UP - 0.7]);
    deck(m, SHADE, &whole, [UP - 0.7, UP]);
}

/// The porch: an open vestibule before each door, one over the other.
fn porch(s: &mut Site) {
    let arches = Arches {
        wall: PALE,
        under: SHADE,
        point: 0.6,
        segs: s.steps(10, 6, 2),
    };
    let depth = [WEST[1], PORCH];
    let front = [PORCH - 0.9, PORCH];
    for [lo, spring, hi] in [[-FOOTING_M, 4.2, UP - 0.8], [UP, 11.4, 14.]] {
        let middle = [-1.7, 1.7, spring];
        let side = [[-4.4, -2.5, spring], middle, [2.5, 4.4, spring]];
        arches.wall(&mut s.m, true, [-5.2, 5.2], front, [lo, hi], &side);
        let flank = [[WEST[1] + 0.3, front[0] - 0.2, spring]];
        for side in [[-5.2, -4.5], [4.5, 5.2]] {
            let along = [depth[0], front[0]];
            arches.wall(&mut s.m, false, along, side, [lo, hi], &flank);
        }
    }
    let ring = [
        Vec2::new(-5.3, depth[0]),
        Vec2::new(5.3, depth[0]),
        Vec2::new(5.3, depth[1]),
        Vec2::new(-5.3, depth[1]),
    ];
    for y in [[UP - 0.8, UP], [14., 14.7]] {
        deck(&mut s.m, PALE, &ring, y);
    }
    // The balustrade before the rose.
    s.strip(
        PALE,
        [Vec2::new(-5.3, PORCH - 0.1), Vec2::new(5.3, PORCH - 0.1)],
        [15.5, 15.7],
        0.2,
    );
    let n = s.steps(22, 11, 0);
    for i in 0..=n {
        let x = -5.2 + 10.4 * i as f32 / n as f32;
        s.rod(
            PALE,
            Vec3::new(x, 14.7, PORCH - 0.1),
            Vec3::new(x, 15.5, PORCH - 0.1),
            0.07,
        );
    }
}

/// The deep buttresses between the windows, each with a pinnacle on top, and the stone gables
/// over the glass.
fn buttresses(s: &mut Site) {
    let tiers = [(2.25, 0., 18.), (1.75, 18., 26.), (1.3, 26., EAVES + 0.6)];
    for i in 0..=BAYS {
        let z = WEST[0] - BAY * i as f32;
        for side in [-1.0f32, 1.] {
            for (deep, lo, hi) in tiers {
                s.block(PALE, [side * (FACE + 0.5 * deep), z, deep, 1.15], lo, hi);
            }
            pinnacle(s, Vec2::new(side * (FACE + 0.65), z));
        }
    }
    for k in 1..SIDES {
        let out = (corner(k, 1.) - corner(k, 0.)).normalize();
        for (deep, lo, hi) in tiers {
            let ends = [corner(k, FACE - 0.1), corner(k, FACE) + out * deep * 0.68];
            s.strip(PALE, ends, [lo, hi], 0.85);
        }
        pinnacle(s, corner(k, FACE + 0.45));
    }
    if !s.near() {
        return;
    }
    for (p, out, apse) in windows(FACE) {
        let [sill, wide, high] = if apse { APSE_WINDOW } else { LONG_WINDOW };
        let across = out.perp() * 0.5 * (wide + 0.4);
        let foot = sill + high - 0.8 * rise(wide);
        let (p, tip) = (p + out * 0.12, sill + high + 0.45 * wide);
        for side in [-1.0f32, 1.] {
            s.rod(PALE, point(p + across * side, foot), point(p, tip), 0.13);
        }
        s.rod(PALE, point(p, tip - 0.2), point(p, tip + 1.1), 0.11);
    }
    // The cornice and its balustrade.
    for y in [EAVES - 0.35, EAVES + 1.] {
        let ring = outline(FACE + 0.12, WEST[1]);
        for w in ring[1..].windows(2) {
            s.rod(PALE, point(w[0], y), point(w[1], y), 0.16);
        }
        s.rod(PALE, point(ring[SIDES + 2], y), point(ring[0], y), 0.16);
    }
}

fn pinnacle(s: &mut Site, p: Vec2) {
    let lo = EAVES + 0.6;
    if s.near() {
        s.post(PALE, p, &[(0.62, lo), (0.62, lo + 2.2)], 4);
        s.steep(PALE, p, [0.7, lo + 2.2, lo + 6.4], 4);
    } else {
        s.post(PALE, p, &[(0.7, lo), (0., lo + 6.)], 4);
    }
}

/// The west front over the porch: a stair turret at each corner and the gable between them.
fn front(s: &mut Site) {
    for x in [-7.1f32, 7.1] {
        let p = Vec2::new(x, WEST[1]);
        s.post(PALE, p, &[(1.55, 0.), (1.5, 33.)], 8);
        s.post(SHADE, p, &[(1.7, 33.), (1.7, 33.5)], 8);
        s.post(PALE, p, &[(1.2, 33.5), (1.15, 36.)], 8);
        s.steep(PALE, p, [1.3, 36., 43.], 8);
    }
    let ends = [WEST[1] - 0.6, WEST[1]];
    let gable = [
        Vec2::new(-FACE, EAVES),
        Vec2::new(FACE, EAVES),
        Vec2::new(0., RIDGE + 1.2),
    ];
    let part = s.m.part(PALE);
    for (z, out) in [(ends[0], Vec3::NEG_Z), (ends[1], Vec3::Z)] {
        face(part, &gable.map(|p| p.extend(z)), out);
    }
    for (a, b) in [(gable[1], gable[2]), (gable[2], gable[0])] {
        let out = (b - a).perp().extend(0.) * -1.;
        let quad = [
            a.extend(ends[0]),
            b.extend(ends[0]),
            b.extend(ends[1]),
            a.extend(ends[1]),
        ];
        face(part, &quad, out);
    }
    if s.near() {
        let mut eye = Stained::new(Side::Outside, Lod::Mid, PALE, PARIS);
        let at = Panel::wall(Vec3::new(0., 34., WEST[1] + 0.02), Vec3::Z);
        eye.rose(&at, 1.5, 6, 0.);
        eye.draw(&mut s.m);
    }
}

/// The steep lead roof, hipped round the apse.
fn roof(s: &mut Site) {
    let r = FACE + 0.1;
    let west = WEST[1] - 0.6;
    let (top, tail) = (Vec3::new(0., RIDGE, west), Vec3::new(0., RIDGE, APSE));
    let part = s.m.part(LEAD);
    for x in [-r, r] {
        let foot = |z: f32| Vec3::new(x, EAVES, z);
        face(
            part,
            &[foot(west), foot(APSE), tail, top],
            Vec3::new(x, r, 0.),
        );
    }
    for k in 0..SIDES {
        let [a, b] = [corner(k, r), corner(k + 1, r)].map(|p| point(p, EAVES));
        let out = 0.5 * (a + b) - Vec3::new(0., EAVES, APSE);
        face(part, &[a, b, tail], out + Vec3::Y);
    }
    let base: Vec<Vec3> = outline(r, west).iter().map(|&p| point(p, EAVES)).collect();
    face(part, &base, Vec3::NEG_Y);
    const STEPS: usize = 8;
    for i in 0..STEPS {
        let t = (i as f32 + 0.5) / STEPS as f32;
        let half = r * (1. - t);
        let (from, to) = (APSE - 0.8 * half, west);
        let high = (RIDGE - EAVES) / STEPS as f32;
        s.m.collide(
            Vec3::new(0., EAVES + (i as f32 + 0.5) * high, 0.5 * (from + to)),
            Vec3::new(2. * half, high, to - from),
        );
    }
    if s.near() {
        let lift = Vec3::Y * 0.25;
        s.rod(GOLD, top + lift, tail + lift, 0.09);
        // The angel that turned with the hours, on the apse.
        s.figure(LEAD, Vec2::new(0., APSE), RIDGE, 3.);
    }
}

/// The flèche: two open lanterns and a needle, of cedar under lead.
fn spire(s: &mut Site) {
    let p = Vec2::new(0., 2.2);
    s.post(LEAD, p, &[(1.9, 38.), (1.8, 45.)], 8);
    if s.near() {
        for (r, lo, hi) in [(1.45, 45., 49.5), (1.1, 50., 54.)] {
            for k in 0..8 {
                let q = p + Vec2::from_angle(TAU * (k as f32 + 0.5) / 8.) * r;
                s.rod(LEAD, point(q, lo), point(q, hi), 0.16);
                s.post(LEAD, q, &[(0.24, hi), (0., hi + 2.2)], 4);
            }
            s.post(GOLD, p, &[(r + 0.25, hi), (r + 0.25, hi + 0.4)], 8);
            s.post(LEAD, p, &[(0.4 * r, lo), (0.4 * r, hi)], 8);
        }
    } else {
        s.post(LEAD, p, &[(1.4, 45.), (1.2, 54.4)], 8);
    }
    s.steep(LEAD, p, [1.05, 54.4, 73.6], 8);
    castles::round(
        &mut s.m,
        GOLD,
        p,
        &[(0., 73.), (0.3, 73.4), (0.06, 73.8), (0.06, 75.)],
        6,
    );
}

#[cfg(test)]
#[path = "../sainte_chapelle_tests.rs"]
mod tests;
