//! The Mausoleum at Halicarnassus, one of the ancient wonders: Mausolus's tomb, its fall and its
//! robbed foundations. Local `+x` points out of its front, which faced the gate in the east.
use super::*;
use crate::geometry::Builder;
use crate::sculpt::{egg, limb, melt, quick_surface};

const BLUE_STONE: Colour = [168, 174, 178];
const COURT: Colour = [206, 198, 180];
const BEDROCK: Colour = [150, 142, 124];

/// The base's three tiers: length, width and top.
const TIERS: [([f32; 2], f32); 3] = [
    ([37.6, 31.6], 8.2),
    ([35., 29.], 14.6),
    ([32.6, 26.6], 20.2),
];
/// The top of the steps under the base.
const STEPS_M: f32 = 1.7;
/// Eleven columns by nine, 36 in all as Pliny counts them.
pub(super) const RING: Temple = Temple {
    floor: [31.9, 25.9],
    columns: [11, 9],
    radius: 0.55,
    height: 10.4,
    order: Order::Ionic,
    steps: (1, TIERS[2].1),
    walls: ([-11.2, 11.2], 8.2, 1.2),
    porches: [0., 0.],
    entablature: 2.2,
    rise: 0.,
    tile: MARBLE_TILE,
};
const ROOF_STEPS: usize = 24;
const ROOF_M: f32 = 6.9;
/// The top of the pyramid, length by width.
const CROWN: [f32; 2] = [8., 6.6];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A horse 3.3 m high that steps out along `+x`, one forefoot raised.
fn horse(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let barrel = limb(p, v(-0.85, 1.75, 0.), v(0.75, 1.82, 0.), [0.56, 0.54]);
    let neck = limb(p, v(0.85, 2.0, 0.), v(1.5, 2.95, 0.), [0.44, 0.24]);
    let head = limb(p, v(1.5, 3.0, 0.), v(2.0, 2.45, 0.), [0.25, 0.14]);
    let mane = limb(p, v(0.7, 2.45, 0.), v(1.35, 3.2, 0.), [0.13, 0.1]);
    let thigh = limb(side, v(-1., 1.65, 0.3), v(-1.1, 0.95, 0.3), [0.36, 0.17]);
    let hock = limb(side, v(-1.1, 0.95, 0.3), v(-1.02, 0.08, 0.3), [0.15, 0.12]);
    let shoulder = limb(side, v(0.85, 1.6, 0.27), v(0.95, 0.95, 0.27), [0.28, 0.15]);
    let fore = if p.z < 0. {
        limb(p, v(0.95, 0.95, -0.27), v(0.9, 0.08, -0.27), [0.14, 0.12])
    } else {
        let knee = v(1.35, 1.2, 0.27);
        limb(p, v(0.95, 1.4, 0.27), knee, [0.2, 0.15]).min(limb(
            p,
            knee,
            v(1.15, 0.55, 0.27),
            [0.14, 0.12],
        ))
    };
    let tail = limb(p, v(-1.35, 1.95, 0.), v(-1.65, 0.85, 0.), [0.14, 0.17]);
    let body = melt(melt(barrel, neck, 0.25), melt(head, mane, 0.05), 0.08);
    let legs = thigh.min(hock).min(shoulder).min(fore);
    melt(body, legs, 0.12).min(tail)
}

/// A lion 1.8 m high standing guard, looking along `+x`.
fn lion(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let body = limb(p, v(-0.65, 1.02, 0.), v(0.5, 1.08, 0.), [0.31, 0.36]);
    let mane = egg(p, v(0.74, 1.32, 0.), v(0.36, 0.46, 0.4));
    let muzzle = limb(p, v(0.95, 1.4, 0.), v(1.2, 1.28, 0.), [0.24, 0.17]);
    let hind = limb(side, v(-0.72, 0.95, 0.2), v(-0.8, 0.1, 0.22), [0.25, 0.14]);
    let fore = limb(side, v(0.6, 0.95, 0.2), v(0.68, 0.1, 0.22), [0.2, 0.14]);
    melt(melt(body, mane, 0.1), muzzle.min(hind).min(fore), 0.08)
}

/// Someone 3 m high in a cloak to the feet, facing `+x`: the man bareheaded with long hair, the
/// woman veiled.
fn ruler(p: Vec3, veiled: bool) -> f32 {
    let folds = 0.05 * (9. * p.z + 4. * p.x + 2. * p.y).sin();
    let robe = limb(p, v(0., 0.4, 0.), v(0., 1.9, 0.), [0.52, 0.42]) + folds;
    let side = v(p.x, p.y, p.z.abs());
    let shoulders = limb(p, v(0., 2.25, -0.36), v(0., 2.25, 0.36), [0.24, 0.24]);
    let arm = limb(side, v(0., 2.2, 0.55), v(0.12, 1.6, 0.6), [0.17, 0.14]);
    let hand = limb(side, v(0.12, 1.6, 0.6), v(0.62, 1.65, 0.34), [0.13, 0.1]);
    let head = egg(p, v(0.05, 2.78, 0.), v(0.2, 0.25, 0.18));
    let fall = if veiled { 0.9 } else { 0.35 };
    let hair = limb(
        p,
        v(-0.05, 2.76, 0.),
        v(-0.12, 2.76 - fall, 0.),
        [0.23, 0.24],
    );
    let body = melt(melt(robe, shoulders, 0.25), arm.min(hand), 0.08);
    melt(body, head.min(hair), 0.05).max(-p.y)
}

/// A carving, made once and set down wherever it is wanted.
struct Cast(Builder);

impl Cast {
    /// The solid `shape` within `reach` of the origin and up to `high`, in cells `cell` metres wide.
    fn of(shape: impl Fn(Vec3) -> f32, reach: f32, high: f32, cell: f32) -> Self {
        let made = quick_surface(shape, v(-reach, -0.4, -1.2), v(reach, high, 1.2), cell);
        let mut b = Builder::default();
        b.add(&made.points, &made.triangles);
        Cast(b)
    }

    /// Set it down at `at`, turned by `turn`.
    fn set(&self, s: &mut Site, at: Vec3, turn: Quat) {
        let part = s.m.smooth_part(MARBLE);
        part.append_with(&self.0, |p| at + turn * p);
    }
}

/// The way that a carving looks out along `out`.
fn facing(out: Vec2) -> Quat {
    Quat::from_rotation_y(-out.to_angle())
}

/// The middle, the way out and the length of each side of a `[length, width]` box.
fn sides([l, w]: [f32; 2]) -> [(Vec2, Vec2, f32); 4] {
    [
        (Vec2::X, 0.5 * l, w),
        (Vec2::Y, 0.5 * w, l),
        (Vec2::NEG_X, 0.5 * l, w),
        (Vec2::NEG_Y, 0.5 * w, l),
    ]
    .map(|(out, off, long)| (out * off, out, long))
}

/// `n` places along each side of a box, `off` out from it.
fn along(size: [f32; 2], off: f32, gap: f32) -> Vec<(Vec2, Vec2)> {
    let mut places = Vec::new();
    for (mid, out, long) in sides(size) {
        let n = (long / gap) as usize;
        for i in 0..n {
            let u = ((i as f32 + 0.5) / n as f32 - 0.5) * long;
            places.push((mid + out * off + out.perp() * u, out));
        }
    }
    places
}

/// A band of fighting figures carved round a box.
fn frieze(s: &mut Site, size: [f32; 2], [lo, hi]: [f32; 2]) {
    let [l, w] = size;
    s.block(PAINT_BLUE, [0., 0., l + 0.1, w + 0.1], lo, hi);
    let tall = hi - lo;
    if !s.near() {
        return;
    }
    let gap = if s.full() { 0.95 } else { 2.4 };
    for (i, (p, out)) in along(size, 0.09, gap).into_iter().enumerate() {
        let across = point(out.perp(), 0.);
        let foot = point(p, lo);
        let lean = across * (spread(i) - 0.5) * 0.7 * tall;
        let top = foot + lean + Vec3::Y * 0.8 * tall;
        s.rod(MARBLE, foot, top, 0.12 * tall);
        // A leg thrown out, or a raised arm.
        let reach = if i % 2 == 0 { -0.5 } else { 0.5 };
        let hand = foot + lean + across * reach * tall + Vec3::Y * 0.9 * tall;
        s.rod(MARBLE, foot + Vec3::Y * 0.55 * tall, hand, 0.06 * tall);
    }
}

/// A cloaked figure `h` high.
fn statue(s: &mut Site, p: Vec2, lo: f32, h: f32) {
    let shape = [
        (0.17, 0.),
        (0.12, 0.45),
        (0.17, 0.78),
        (0.055, 0.85),
        (0.075, 0.93),
        (0., 1.),
    ];
    let n = s.steps(7, 5, 4);
    s.post(MARBLE, p, &shape.map(|(r, y)| (r * h, lo + y * h)), n);
}

fn whole(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(COURT, [0., 0., 60., 54.], 0., 0.62);
        for (out, hi) in [(2.4, 0.98), (1.6, 1.34), (0.8, STEPS_M)] {
            let [l, w] = TIERS[0].0;
            s.block(BLUE_STONE, [0., 0., l + 2. * out, w + 2. * out], 0., hi);
        }
    });
    let mut lo = STEPS_M;
    for (i, (size, hi)) in TIERS.into_iter().enumerate() {
        let [l, w] = size;
        let c = [BLUE_STONE, ASHLAR, MARBLE][i];
        s.with_finish(Finish::Stone, |s| s.block(c, [0., 0., l, w], lo, hi - 0.4));
        s.block(MARBLE, [0., 0., l + 0.5, w + 0.5], hi - 0.4, hi);
        lo = hi;
    }
    // Centaurs fight round the lowest tier, and Amazons under the columns.
    frieze(s, TIERS[0].0, [6.6, 7.7]);
    frieze(s, TIERS[2].0, [18.6, 19.7]);
    // Statues in the round stand on every ledge: battles, the hunt, and the king's kin.
    if s.near() {
        for (k, (size, lo, high)) in [
            (TIERS[0].0, STEPS_M, 1.9),
            (TIERS[1].0, TIERS[0].1, 2.5),
            (TIERS[2].0, TIERS[1].1, 2.7),
        ]
        .into_iter()
        .enumerate()
        {
            let gap = [2.1, 2.8, 3.2][k] * if s.full() { 1. } else { 1.7 };
            for (p, _) in along(size, 0.62, gap) {
                statue(s, p, lo, high);
            }
        }
    }
    let floor = RING.floor_m();
    let ring = RING.ring();
    for (i, &p) in ring.iter().enumerate() {
        s.order_column(MARBLE, RING.order, p, floor, [RING.radius, RING.height], 1.);
        if s.near() {
            let mid = (p + ring[(i + 1) % ring.len()]) * 0.5;
            statue(s, mid, floor, 3.);
        }
    }
    let ([back, front], half, _) = RING.walls;
    let eaves = RING.eaves_m();
    s.with_finish(Finish::Stone, |s| {
        s.block(
            ASHLAR,
            [0., 0., front - back, 2. * half],
            floor,
            RING.head_m(),
        );
    });
    let [l, w] = RING.floor;
    s.block(
        MARBLE,
        [0., 0., l - 0.2, w - 0.2],
        RING.head_m(),
        eaves - 0.4,
    );
    s.block(MARBLE, [0., 0., l + 0.7, w + 0.7], eaves - 0.4, eaves);
    roof(s, eaves);
}

/// Pliny's pyramid of 24 steps, lions round its foot and the four-horse chariot on its top.
fn roof(s: &mut Site, eaves: f32) {
    let foot = Vec2::from(RING.floor) - 1.6;
    let rise = ROOF_M / ROOF_STEPS as f32;
    s.with_finish(Finish::Stone, |s| {
        for i in 0..ROOF_STEPS {
            let size = foot.lerp(CROWN.into(), i as f32 / (ROOF_STEPS - 1) as f32);
            let lo = eaves + rise * i as f32;
            s.block(MARBLE_TILE, [0., 0., size.x, size.y], lo, lo + rise);
        }
    });
    let top = eaves + ROOF_M;
    if s.near() {
        let cast = Cast::of(lion, 1.6, 2., if s.full() { 0.19 } else { 0.4 });
        for (p, out) in along(RING.floor, -0.75, 4.2) {
            // They pace along the eaves toward the middle of each side.
            let way = out.perp() * if p.dot(out.perp()) > 0. { -1. } else { 1. };
            cast.set(s, point(p, eaves - 0.08), facing(way));
            s.m.collide(point(p, eaves + 0.9), v(1.2, 1.8, 1.2));
        }
    }
    s.block(
        MARBLE,
        [0., 0., CROWN[0] - 0.6, CROWN[1] - 0.6],
        top,
        top + 0.9,
    );
    chariot(s, top + 0.9);
}

fn chariot(s: &mut Site, lo: f32) {
    let team = Cast::of(horse, 2.4, 3.6, [0.15, 0.34, 0.6][s.steps(0, 1, 2)]);
    for i in 0..4 {
        let z = 1.35 * (i as f32 - 1.5);
        team.set(s, v(1.2, lo, z), Quat::IDENTITY);
        s.m.collide(v(1.4, lo + 1.7, z), v(3.6, 3.4, 1.));
    }
    // The car, open behind, on two spoked wheels.
    s.block(MARBLE, [-2., 0., 1.7, 2.1], lo + 0.75, lo + 1.05);
    s.block(MARBLE, [-1.2, 0., 0.14, 2.1], lo + 1.05, lo + 2.2);
    for z in [-1., 1.] {
        s.block(MARBLE, [-1.9, z, 1.4, 0.12], lo + 1.05, lo + 1.75);
        let hub = v(-2., lo + 0.92, 1.25 * z);
        let n = s.steps(16, 10, 6);
        for i in 0..n {
            let rim = |i: usize| {
                let a = radial(i, n) * 0.85;
                hub + v(a.x, a.y, 0.)
            };
            s.rod(MARBLE, rim(i), rim(i + 1), 0.07);
            if i % 2 == 0 {
                s.rod(MARBLE, hub, rim(i), 0.05);
            }
        }
    }
    s.rod(MARBLE, v(-1.2, lo + 0.9, 0.), v(1.6, lo + 1.7, 0.), 0.08);
    let cell = [0.13, 0.3, 0.5][s.steps(0, 1, 2)];
    for (z, veiled) in [(-0.48, false), (0.5, true)] {
        let one = Cast::of(|p| ruler(p, veiled), 0.9, 3.2, cell);
        one.set(s, v(-2., lo + 1.05, z), Quat::IDENTITY);
        s.m.collide(v(-2., lo + 2.5, z), v(1., 3., 1.));
    }
}

/// After the earthquakes: the base broken open under a heap of its own columns, roof and lions.
fn fallen(s: &mut Site) {
    let [l, w] = TIERS[0].0;
    s.with_finish(Finish::Stone, |s| {
        s.block(RUBBLE, [0., 0., l + 3.2, w + 3.2], 0., 1.3);
        for (size, lo, mean) in [(TIERS[0].0, 1.3, 5.6), (TIERS[1].0, 6., 4.2)] {
            for (mid, out, long) in sides(size) {
                let at = mid - out * 1.6;
                let span = out.perp().abs() * long + out.abs() * 3.2;
                s.broken(WORN, [at.x, at.y, span.x, span.y], lo, mean);
            }
        }
        s.taper(RUBBLE, [0., 0., l - 4., w - 4.], 1.3, 9.6, [20., 14.]);
    });
    for (i, p) in [v(-7., 9., -3.), v(4., 9.2, 3.), v(9., 7.6, -5.)]
        .into_iter()
        .enumerate()
    {
        let c = [WORN, MARBLE][i % 2];
        s.order_column(
            c,
            RING.order,
            p.xz(),
            p.y,
            [0.55, 10.4],
            0.24 + 0.1 * i as f32,
        );
    }
    // Drums and slabs of the roof lie where they rolled.
    for i in 0..s.steps(9, 6, 3) {
        let way = radial(2 * i + 1, 18);
        let p = way * Vec2::new(0.5 * l + 2.6, 0.5 * w + 2.6);
        s.fallen(WORN, p, way, 0.55, 0.55, 5 + i % 3);
    }
    let blocks = s.steps(60, 30, 12);
    for (z, x) in [(-20.5, 0.), (20.5, 0.)] {
        s.strewn(WORN, [x, z, 50., 7.], 0.3, blocks / 2, 1.2);
    }
    if s.near() {
        let cell = if s.full() { 0.19 } else { 0.4 };
        let cast = Cast::of(lion, 1.6, 2., cell);
        for (x, z, turn) in [(21.8, 3., 0.4), (-22., -6., 2.6), (6., -20.5, 4.4)] {
            // They lie on their sides.
            let lying = Quat::from_rotation_y(turn) * Quat::from_rotation_x(FRAC_PI_2);
            cast.set(s, v(x, 0.75, z), lying);
            s.m.collide(v(x, 0.8, z), v(2., 1., 2.));
        }
        let team = Cast::of(horse, 2.4, 3.6, 1.05 * cell);
        let lying = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-FRAC_PI_2);
        team.set(s, v(-9., 0.8, -20.5), lying);
        s.m.collide(v(-9., 1., -20.5), v(3., 1.4, 3.));
    }
}

/// The rock-cut bed of the foundation, laid bare inside its banks.
fn bed(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(BEDROCK, [0., 0., 38.4, 33.], 0., 0.62);
        // The steps down to the tomb's door, and the green stone that shut it.
        s.block(DARK, [-15., 1., 5., 5.], 0., 0.7);
        s.block(BLUE_STONE, [-11.8, 1., 1., 2.6], 0., 2.);
        // A few courses that the knights left.
        s.broken(ASHLAR, [6., -13.6, 16., 1.4], 0.62, 0.5);
        s.broken(ASHLAR, [13.6, 2., 1.4, 12.], 0.62, 0.6);
    });
    for (mid, out, long) in sides([40.4, 35.]) {
        let span = out.perp().abs() * (long + 2.) + out.abs() * 2.;
        let cap = span - out.abs() * 1.3;
        s.taper(EARTH, [mid.x, mid.y, span.x, span.y], 0., 2., cap.into());
    }
}

pub(super) fn mausoleum(s: &mut Site) {
    match s.phase {
        Some("ruin") => fallen(s),
        Some("dug") => {
            bed(s);
            s.strewn(WORN, [4., 4., 24., 18.], 0.5, 14, 0.9);
        }
        Some("museum") => {
            bed(s);
            for i in 0..8 {
                // Column drums set out in two rows on the rock.
                let p = Vec2::new(-4. + 3.2 * (i / 2) as f32, 6. + 3. * (i % 2) as f32);
                s.roundel(WORN, p.into(), &[(0.56, 0.62), (0.54, 1.7), (0., 1.7)]);
            }
            s.strewn(MARBLE, [-2., -5., 20., 9.], 0.5, 12, 0.9);
            // The gallery with the reliefs, along the north side of the garden.
            s.block(COURT, [0., -23.2, 34., 6.], 0., 0.62);
            for i in 0..8 {
                let x = -15.8 + 4.51 * i as f32;
                s.block(TIMBER, [x, -20.6, 0.3, 0.3], 0.62, 3.4);
            }
            s.block(ASHLAR, [0., -25.9, 34., 0.5], 0.62, 3.6);
            s.with_finish(Finish::RoofTile, |s| {
                s.taper(CLAY_TILE, [0., -23.2, 35., 6.8], 3.4, 4.9, [34., 0.3]);
            });
            for (x, z) in [
                (-24., 20.),
                (24., -16.),
                (24., 14.),
                (-24., -10.),
                (6., 22.),
            ] {
                s.tree(Vec2::new(x, z), 0., 6.);
            }
        }
        _ => whole(s),
    }
}
