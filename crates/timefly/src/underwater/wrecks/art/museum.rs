//! The works of the Museo Subacuático de Arte off Cancún, in metres over the sand: the crowd of
//! the Silent Evolution, cast from some ninety people, and single pieces among those best known.

use std::collections::HashSet;
use std::f32::consts::PI;

use bevy::prelude::*;
use timefly_landmarks::sculpt::{carve, egg, limb, melt};

use super::super::hulk::{about, chance};
use super::figure::{Arms, Body, Dress, Hair, Look, along, block, pleat, v, within};

/// How many people were cast for the crowd here.
pub const CASTS: usize = 24;

/// The `k`th of the people of the crowd. Their eyes are shut and their faces a little raised.
pub fn cast(k: usize) -> Body {
    use Arms::*;
    let luck = |j: usize| chance(k * 31 + j);
    let arms = [Down, Clasped, Heart, Down, Folded, Behind, Belly, Down][k % 8];
    let woman = k % 2 == 1;
    let hair = match (woman, k / 2 % 4) {
        (true, 0 | 2) => Hair::Long,
        (true, 1) => Hair::Knot,
        (false, 3) => Hair::Bald,
        _ => Hair::Cropped,
    };
    let dress = match (woman, k / 2 % 3) {
        (true, 0) => Dress::Skirt(0.12 + 0.35 * luck(1)),
        (true, 1) => Dress::Skirt(0.42),
        (false, 1) => Dress::Jacket,
        _ => Dress::Shirt,
    };
    let look = Look {
        hair,
        beard: !woman && luck(2) < 0.4,
    };
    let mut body = Body::standing(arms, look, dress);
    if !k.is_multiple_of(3) {
        body = body.at_ease();
    }
    body.stout = 0.95 + 0.25 * luck(3) * luck(4);
    // One in the crowd is with child.
    body.belly = match (arms, woman) {
        (Belly, true) => 0.12,
        (Belly, false) => 0.09,
        _ => 0.0,
    };
    body.face = Quat::from_rotation_y(about(k * 31 + 5, 0.35))
        * Quat::from_rotation_z(0.05 + 0.16 * luck(6))
        * Quat::from_rotation_x(about(k * 31 + 7, 0.08));
    body
}

/// The Silent Evolution as it stands.
pub struct Crowd {
    /// Whose cast each one is, and its place, turn and size.
    pub people: Vec<(usize, Transform)>,
    /// The middles and turns of the slabs under them, each [`SLAB_M`] high.
    pub slabs: Vec<(Vec3, f32)>,
}

/// They stand close, in clusters with lanes of sand between them, and look outward.
pub fn crowd() -> Crowd {
    const APART_M: f32 = 0.93;
    // The clusters: middle, half length, half breadth and turn.
    const CLUSTERS: [[f32; 5]; 6] = [
        [-9.0, 0.0, 5.2, 3.6, 0.2],
        [-17.5, -4.6, 4.6, 3.1, -0.9],
        [-16.6, 5.6, 5.0, 2.9, 0.75],
        [-5.2, -8.8, 5.6, 2.7, 0.12],
        [-4.0, 8.9, 5.4, 2.7, -0.18],
        [1.6, 0.2, 2.9, 4.5, 0.0],
    ];
    let middle = Vec2::new(-9.0, 0.0);
    let (mut people, mut slabs) = (Vec::new(), Vec::new());
    for (c, [x, z, long, wide, turn]) in CLUSTERS.into_iter().enumerate() {
        let rows = (long / (APART_M * 0.87)) as i32 + 1;
        let files = (wide / APART_M) as i32 + 1;
        let place = |p: Vec2| Vec2::new(x, z) + Vec2::from_angle(turn).rotate(p);
        let mut under = HashSet::new();
        for i in -rows..=rows {
            for j in -files..=files {
                let k = 7919 * c + (i + 50) as usize * 101 + (j + 50) as usize;
                let shift = if i.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                let at = Vec2::new(i as f32 * 0.87, j as f32 + shift) * APART_M;
                let at = at + Vec2::new(about(k, 0.15), about(k + 1, 0.15));
                if (at / Vec2::new(long, wide)).length() > 1.0 {
                    continue;
                }
                if under.insert((at / SLAB_WIDE_M).round().as_ivec2()) {
                    let slab = place((at / SLAB_WIDE_M).round() * SLAB_WIDE_M);
                    slabs.push((v(slab.x, 0.0, slab.y), -turn));
                }
                let at = place(at);
                let out = at - middle;
                let way = out.y.atan2(out.x) + about(k + 2, 0.9);
                let who = (chance(k + 3) * CASTS as f32) as usize % CASTS;
                // One in seven is a child.
                let tall = if chance(k + 4) < 0.14 {
                    0.62 + 0.2 * chance(k + 5)
                } else {
                    0.93 + 0.15 * chance(k + 5)
                };
                people.push((
                    who,
                    Transform::from_translation(v(at.x, SLAB_M, at.y))
                        .with_rotation(Quat::from_rotation_y(-way))
                        .with_scale(Vec3::splat(tall)),
                ));
            }
        }
    }
    Crowd { people, slabs }
}

/// How high the cement they stand on is over the sand, and how wide a slab is.
pub const SLAB_M: f32 = 0.12;
pub const SLAB_WIDE_M: f32 = 2.0;

fn man(hair: Hair, beard: bool) -> Look {
    Look { hair, beard }
}

/// All of a body.
fn whole(body: Body) -> impl Fn(Vec3) -> f32 {
    let [lo, hi] = body.bounds();
    let (centre, radius) = (0.5 * (lo + hi), 0.5 * lo.distance(hi));
    move |p| within(p, centre, radius, || body.trunk(p).min(body.bust(p)))
}

/// The Bankers: a man in a suit who kneels with his head in the sand, his case beside him.
pub fn banker() -> impl Fn(Vec3) -> f32 {
    let body = Body {
        hips: v(-0.18, 0.5, 0.0),
        chest: v(0.2, 0.22, 0.0),
        knees: [v(-0.02, 0.1, -0.15), v(-0.02, 0.1, 0.15)],
        ankles: [v(-0.45, 0.08, -0.13), v(-0.45, 0.08, 0.13)],
        toes: [v(-0.6, 0.03, -0.13), v(-0.6, 0.03, 0.13)],
        elbows: [v(0.06, 0.12, -0.34), v(0.06, 0.12, 0.34)],
        wrists: [v(0.3, 0.04, -0.27), v(0.3, 0.04, 0.27)],
        hands: [v(1.0, -0.15, 0.3), v(1.0, -0.15, -0.3)],
        face: Quat::from_rotation_z(-2.7),
        ..Body::standing(Arms::Down, man(Hair::Cropped, false), Dress::Jacket)
    };
    let body = whole(body);
    move |p| {
        let case = block(p, v(-0.15, 0.17, 0.62), v(0.22, 0.17, 0.05), 0.015);
        let grip = limb(
            p,
            v(-0.22, 0.36, 0.62),
            v(-0.08, 0.36, 0.62),
            [0.014, 0.014],
        );
        body(p).min(case).min(grip)
    }
}

/// Anthropocene: a Beetle of cement, on whose windscreen a child lies curled up ([`child`]).
pub fn beetle(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    // The bonnet and the tail fall in long curves from the round roof.
    let low = egg(p, v(-0.05, 0.52, 0.0), v(2.02, 0.5, 0.62));
    let roof = egg(p, v(-0.32, 0.72, 0.0), v(1.32, 0.8, 0.62));
    let nose = egg(p, v(1.05, 0.62, 0.0), v(0.92, 0.36, 0.5));
    let mut car = melt(melt(low, roof, 0.22), nose, 0.15);
    for x in [1.28, -1.25] {
        let guard = egg(side, v(x, 0.42, 0.63), v(0.52, 0.36, 0.17));
        car = melt(car, guard, 0.05);
        let wheel =
            (Vec2::new(side.x - x, side.y - 0.3).length() - 0.31).max((side.z - 0.66).abs() - 0.09);
        car = car.min(wheel);
    }
    let board = block(side, v(0.0, 0.27, 0.68), v(0.85, 0.035, 0.12), 0.03);
    car = melt(car, board, 0.04);
    // The windows are sunk panes, for no diver to get caught in.
    let glass = |x: f32, y: f32, half: Vec2| {
        let d = (Vec2::new(p.x - x, p.y - y).abs() - half + 0.06).max(Vec2::ZERO);
        d.length() - 0.06
    };
    let doors =
        glass(0.1, 1.17, Vec2::new(0.33, 0.17)).min(glass(-0.72, 1.17, Vec2::new(0.3, 0.16)));
    let doors = doors.max(0.36 - side.z);
    let screen = (side.z - 0.42).max((p.y - 1.2).abs() - 0.17).max(0.3 - p.x);
    let rear = (side.z - 0.3).max((p.y - 1.18).abs() - 0.12).max(p.x + 1.0);
    let panes = doors.min(screen).min(rear);
    car += 0.06 * (-panes / 0.02).clamp(0.0, 1.0);
    // The lines of the doors, the bonnet's lid, lamps and bumpers.
    let door = (glass(0.08, 0.82, Vec2::new(0.45, 0.55)).abs() - 0.008).max(0.3 - side.z);
    let lid = (Vec2::new((p.x - 1.0) / 1.0, side.z / 0.42).length() - 0.9).abs() * 0.4 - 0.006;
    let lid = lid.max(0.72 - p.y).max(0.55 - p.x);
    car += 0.014 * (1.0 - door.min(lid) / 0.012).clamp(0.0, 1.0);
    let lamp = egg(side, v(1.66, 0.56, 0.6), v(0.1, 0.13, 0.12));
    car = melt(car, lamp, 0.02);
    for (x, s) in [(2.02, 1.0), (-2.1, -1.0)] {
        let end = v(x - s * 0.16, 0.38, 0.74);
        let bar = limb(side, v(x, 0.38, 0.0), end, [0.045, 0.045]);
        let post = limb(
            side,
            v(x + s * 0.02, 0.28, 0.4),
            v(x + s * 0.02, 0.5, 0.4),
            [0.03, 0.03],
        );
        car = car.min(bar).min(post);
    }
    car
}

/// The child asleep on the windscreen, its knees drawn up.
pub fn child() -> impl Fn(Vec3) -> f32 {
    // As it would lie on its right side on flat ground, along `z`, its head toward `+z`...
    let lying = Body {
        hips: v(-0.02, 0.13, -0.2),
        hips_right: Vec3::NEG_Y,
        chest: v(-0.06, 0.13, 0.19),
        right: Vec3::NEG_Y,
        knees: [v(0.27, 0.2, 0.0), v(0.29, 0.08, 0.03)],
        ankles: [v(0.13, 0.15, -0.3), v(0.15, 0.06, -0.29)],
        toes: [v(0.21, 0.13, -0.42), v(0.23, 0.05, -0.41)],
        elbows: [v(0.12, 0.2, 0.08), v(0.12, 0.07, 0.14)],
        wrists: [v(0.24, 0.13, 0.22), v(0.24, 0.06, 0.3)],
        hands: [v(-0.1, -0.1, 1.0), v(-0.3, 0.0, 1.0)],
        face: Quat::from_rotation_x(0.5 * PI) * Quat::from_rotation_z(-0.3),
        head_m: 0.2,
        stout: 0.8,
        ..Body::standing(Arms::Down, man(Hair::Cropped, false), Dress::Shirt)
    };
    let lying = whole(lying);
    // ...and on the slope of the glass.
    let slope = Quat::from_rotation_z(-0.72);
    move |p| lying(slope.inverse() * (p - v(0.76, 1.17, 0.0)))
}

/// The Archive of Lost Dreams: a man with a folder before his shelves of bottles, his dog beside
/// him.
pub fn collector() -> impl Fn(Vec3) -> f32 {
    let body = Body {
        elbows: [v(0.0, 1.1, -0.26), v(0.0, 1.1, 0.26)],
        wrists: [v(0.24, 1.08, -0.12), v(0.24, 1.1, 0.12)],
        hands: [v(0.5, 0.1, 0.8), v(0.7, 0.2, -0.4)],
        face: Quat::from_rotation_z(-0.35),
        ..Body::standing(Arms::Down, man(Hair::Bald, true), Dress::Jacket).at_ease()
    };
    let body = whole(body);
    move |p| {
        let folder = block(p, v(0.33, 1.12, 0.0), v(0.13, 0.02, 0.17), 0.01);
        let dog = dog(p - v(0.1, 0.0, 0.75));
        body(p)
            .min(folder)
            .min(dog)
            .min(shelves(p - v(0.95, 0.0, 0.0)))
    }
}

/// A dog that sits and looks up.
fn dog(p: Vec3) -> f32 {
    if p.length() > 1.6 {
        return p.length() - 0.9;
    }
    let side = v(p.x, p.y, p.z.abs());
    let body = limb(p, v(-0.12, 0.17, 0.0), v(0.08, 0.45, 0.0), [0.14, 0.105]);
    let fore = limb(
        side,
        v(0.12, 0.38, 0.06),
        v(0.17, 0.04, 0.07),
        [0.045, 0.03],
    );
    let hind = limb(
        side,
        v(-0.12, 0.13, 0.1),
        v(0.05, 0.04, 0.12),
        [0.07, 0.035],
    );
    let head = egg(p, v(0.15, 0.62, 0.0), v(0.105, 0.09, 0.08));
    let muzzle = limb(p, v(0.2, 0.62, 0.0), v(0.32, 0.63, 0.0), [0.05, 0.035]);
    let ear = egg(side, v(0.1, 0.64, 0.085), v(0.04, 0.075, 0.02));
    let tail = limb(p, v(-0.25, 0.07, 0.0), v(-0.48, 0.06, 0.12), [0.03, 0.02]);
    let front = melt(melt(head, muzzle, 0.05), ear, 0.02);
    let body = melt(melt(body, front, 0.08), fore, 0.04);
    melt(body, hind, 0.05).min(tail)
}

/// Four boards of bottles, open toward `-x`.
fn shelves(p: Vec3) -> f32 {
    let (half, high) = (0.95, 1.7);
    let ends = block(
        v(p.x, p.y, p.z.abs()),
        v(0.1, 0.5 * high, half),
        v(0.15, 0.5 * high, 0.03),
        0.01,
    );
    let back = block(p, v(0.27, 0.5 * high, 0.0), v(0.03, 0.5 * high, half), 0.01);
    let mut all = ends.min(back);
    for k in 0..5 {
        let y = 0.03 + 0.41 * k as f32;
        all = all.min(block(p, v(0.1, y, 0.0), v(0.17, 0.025, half), 0.01));
    }
    // A bottle every 15 cm of each board.
    let row = ((p.y - 0.05) / 0.41).floor().clamp(0.0, 3.0);
    let file = (p.z / 0.15).round().clamp(-5.0, 5.0);
    let foot = v(0.08, 0.055 + 0.41 * row, 0.15 * file);
    let glass = limb(
        p,
        foot + Vec3::Y * 0.05,
        foot + Vec3::Y * 0.17,
        [0.05, 0.05],
    );
    let neck = limb(
        p,
        foot + Vec3::Y * 0.17,
        foot + Vec3::Y * 0.29,
        [0.024, 0.02],
    );
    all.min(melt(glass, neck, 0.04))
}

/// La Jardinera de la Esperanza: a girl who lies on garden steps among her pots, chin in hand.
pub fn gardener() -> impl Fn(Vec3) -> f32 {
    // She lies along the second step, propped on her elbow.
    let girl = Body {
        hips: v(0.02, 0.58, -0.12),
        hips_right: v(0.0, 1.0, 0.1).normalize(),
        chest: v(0.05, 0.8, 0.3),
        right: v(0.1, 0.72, -0.7).normalize(),
        knees: [v(-0.2, 0.5, -0.48), v(-0.17, 0.62, -0.45)],
        ankles: [v(-0.1, 0.48, -0.9), v(-0.08, 0.56, -0.88)],
        toes: [v(-0.12, 0.46, -1.08), v(-0.1, 0.54, -1.06)],
        elbows: [v(-0.1, 0.5, 0.52), v(-0.2, 0.74, 0.1)],
        wrists: [v(-0.12, 0.73, 0.6), v(-0.33, 0.55, 0.12)],
        hands: [v(0.2, 1.0, -0.05), v(-0.6, -0.4, 0.3)],
        face: Quat::from_rotation_y(PI) * Quat::from_rotation_x(-0.3) * Quat::from_rotation_z(-0.1),
        head_m: 0.21,
        stout: 0.78,
        ..Body::standing(Arms::Down, man(Hair::Long, false), Dress::Shirt)
    };
    let girl = whole(girl);
    move |p| {
        let step = |k: f32| {
            let half = v(0.95 - 0.28 * k, 0.11, 1.25);
            block(p, v(0.28 * k, 0.11 + 0.22 * k, 0.0), half, 0.02)
        };
        let mut all = step(0.0).min(step(1.0)).min(step(2.0)).min(girl(p));
        for at in POTS {
            let middle = at + Vec3::Y * 0.12;
            all = all.min(within(p, middle, 0.2, || pot(p - at)));
        }
        all
    }
}

/// Where the gardener's pots stand; coral grows from them.
pub const POTS: [Vec3; 7] = [
    v3(-0.75, 0.22, 0.85),
    v3(-0.72, 0.22, 0.35),
    v3(-0.7, 0.22, -0.6),
    v3(0.45, 0.66, 0.95),
    v3(0.5, 0.66, 0.45),
    v3(0.47, 0.66, -0.25),
    v3(0.44, 0.66, -0.9),
];

const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub const POT_M: f32 = 0.24;

fn pot(p: Vec3) -> f32 {
    let r = p.xz().length();
    let wall = (r - along(
        [(0.0, 0.085), (0.17, 0.125), (0.18, 0.15), (0.24, 0.15)],
        p.y,
    )) * 0.9;
    let hollow = (r - 0.1).max(0.19 - p.y);
    carve(wall.max(-p.y).max(p.y - POT_M), hollow, 0.01)
}

/// The Listener: a man made of ears.
pub fn listener() -> impl Fn(Vec3) -> f32 {
    let body = Body {
        stout: 1.12,
        ..Body::standing(Arms::Down, man(Hair::Bald, false), Dress::Shirt)
    };
    let body = whole(body);
    // An ear about each point of a lattice that lies near his skin: a rim round a hollow.
    const APART_M: f32 = 0.085;
    move |p| {
        let skin = body(p);
        if skin.abs() > 0.08 {
            return skin - 0.02 * skin.signum();
        }
        let ear = [0.0, 0.5].map(|half| {
            let q = (p / APART_M - half).round() + half;
            (q * APART_M).distance_squared(p)
        });
        let half = if ear[0] < ear[1] { 0.0 } else { 0.5 };
        let centre = ((p / APART_M - half).round() + half) * APART_M;
        let beside = (ear[0].min(ear[1]) - body(centre).powi(2)).max(0.0).sqrt();
        let rim = 0.018 * (1.0 - (beside - 0.024).abs() / 0.013).clamp(0.0, 1.0);
        skin - rim
    }
}

/// Inertia: a man slumped on his couch before the television, his supper on his lap.
pub fn inertia() -> impl Fn(Vec3) -> f32 {
    let sitter = Body {
        hips: v(-0.08, 0.63, 0.0),
        chest: v(-0.24, 1.02, 0.0),
        knees: [v(0.42, 0.62, -0.17), v(0.42, 0.62, 0.17)],
        ankles: [v(0.62, 0.12, -0.2), v(0.62, 0.12, 0.2)],
        toes: [v(0.82, 0.05, -0.24), v(0.82, 0.05, 0.24)],
        elbows: [v(-0.12, 0.76, -0.32), v(-0.12, 0.76, 0.32)],
        wrists: [v(0.16, 0.75, -0.2), v(0.16, 0.72, 0.28)],
        hands: [v(1.0, -0.1, 0.5), v(1.0, -0.2, -0.2)],
        face: Quat::from_rotation_z(-0.12),
        stout: 1.3,
        belly: 0.16,
        ..Body::standing(Arms::Down, man(Hair::Cropped, false), Dress::Shorts)
    };
    let sitter = whole(sitter);
    move |p| {
        let seat = block(p, v(0.0, 0.24, 0.0), v(0.48, 0.2, 0.95), 0.07);
        let back = block(p, v(-0.42, 0.5, 0.0), v(0.17, 0.42, 1.02), 0.09);
        let side = v(p.x, p.y, p.z.abs());
        let arm = block(side, v(-0.05, 0.38, 0.98), v(0.5, 0.3, 0.13), 0.09);
        let cushion = block(side, v(0.03, 0.46, 0.45), v(0.42, 0.08, 0.42), 0.05);
        let couch = melt(seat, back, 0.04).min(arm).min(cushion);
        let plate = egg(p, v(0.27, 0.76, 0.0), v(0.13, 0.025, 0.13));
        let burger = egg(p, v(0.27, 0.8, 0.0), v(0.06, 0.045, 0.06));
        let set = block(p, v(1.95, 0.72, 0.0), v(0.24, 0.27, 0.36), 0.04);
        let screen = block(p, v(1.7, 0.74, -0.03), v(0.05, 0.19, 0.25), 0.05);
        let stand = block(p, v(1.95, 0.22, 0.0), v(0.26, 0.23, 0.42), 0.02);
        let aerial = limb(p, v(1.95, 0.98, 0.0), v(1.98, 1.34, 0.2), [0.024, 0.018]);
        let aerial = aerial.min(limb(
            p,
            v(1.95, 0.98, 0.0),
            v(1.98, 1.34, -0.2),
            [0.024, 0.018],
        ));
        couch
            .min(sitter(p))
            .min(plate.min(burger))
            .min(carve(set, screen, 0.02).min(stand).min(aerial))
    }
}

/// Reclamation: an angel at prayer, to whose shoulders sea fans are tied for wings.
pub fn angel() -> Body {
    Body {
        elbows: [v(0.05, 1.12, -0.24), v(0.05, 1.12, 0.24)],
        wrists: [v(0.22, 1.25, -0.035), v(0.22, 1.25, 0.035)],
        hands: [v(0.25, 1.0, 0.05), v(0.25, 1.0, -0.05)],
        face: Quat::from_rotation_z(-0.3),
        ..Body::standing(Arms::Down, man(Hair::Long, false), Dress::Skirt(0.05))
    }
}

/// Man on Fire: he stands calmly, holes all over him for the fire coral that grows like flames.
pub fn burning() -> Body {
    Body {
        elbows: [v(-0.03, 1.1, -0.33), v(-0.03, 1.1, 0.33)],
        wrists: [v(0.06, 0.88, -0.42), v(0.06, 0.88, 0.42)],
        ..Body::standing(Arms::Down, man(Hair::Bald, false), Dress::Shirt)
    }
}

/// Urban Reef: a house for fish, with a gable, empty windows and a door.
pub fn house(p: Vec3) -> f32 {
    let half = v(0.75, 0.55, 0.55);
    let walls = block(p, v(0.0, half.y, 0.0), half, 0.02);
    let slope = v(0.0, 0.8, 0.6);
    let side = v(p.x, p.y, p.z.abs());
    let gable = (side - v(0.0, 1.6, 0.0))
        .dot(slope)
        .max(p.x.abs() - 0.82)
        .max(1.02 - p.y);
    let gable = gable.max(p.z.abs() - 0.64);
    let stack = block(p, v(-0.4, 1.45, 0.22), v(0.09, 0.3, 0.09), 0.01);
    let mut all = walls.min(gable).min(stack);
    let tiles = 0.012 * pleat(30.0 * p.x);
    all += if p.y > 1.03 { tiles } else { 0.0 };
    let x = v(p.x.abs(), p.y, p.z);
    let windows = block(x, v(0.42, 0.68, 0.0), v(0.14, 0.17, 0.9), 0.01);
    let door = block(p, v(0.0, 0.33, 0.6), v(0.13, 0.33, 0.25), 0.01);
    let ends = block(p, v(0.0, 0.68, 0.0), v(1.2, 0.16, 0.14), 0.01);
    carve(all, windows.min(door).min(ends), 0.01)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crowd_stands_on_its_slabs_and_no_one_in_another() {
        let crowd = crowd();
        assert!(crowd.people.len() > 350, "{} people", crowd.people.len());
        let casts: HashSet<usize> = crowd.people.iter().map(|(who, _)| *who).collect();
        assert_eq!(casts.len(), CASTS);
        for (k, (_, one)) in crowd.people.iter().enumerate() {
            let at = one.translation;
            for (_, other) in &crowd.people[..k] {
                let apart_m = at.distance(other.translation);
                assert!(apart_m > 0.5, "two stand {apart_m} m apart at {at}");
            }
            let held = crowd.slabs.iter().any(|(slab, yaw)| {
                let off = Quat::from_rotation_y(-yaw) * (at - *slab);
                off.x.abs().max(off.z.abs()) < 0.5 * SLAB_WIDE_M + 0.01
            });
            assert!(held, "no slab under {at}");
        }
    }

    #[test]
    fn a_cast_is_as_tall_as_a_person_and_stands_on_its_feet() {
        for k in 0..CASTS {
            let body = cast(k);
            let all = |y: f32| {
                let around = (-30..=30).flat_map(|i| (-30..=30).map(move |j| (i, j)));
                around
                    .map(|(i, j)| v(i as f32 * 0.02, y, j as f32 * 0.02))
                    .map(|p| body.trunk(p).min(body.bust(p)))
                    .fold(f32::INFINITY, f32::min)
            };
            assert!(all(0.03) < 0.0, "cast {k} hangs over the slab");
            assert!(all(1.66) < 0.0, "cast {k} is short");
            assert!(all(1.85) > 0.0, "cast {k} is a giant");
        }
    }
}
