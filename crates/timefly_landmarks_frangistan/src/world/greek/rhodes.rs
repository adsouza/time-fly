//! The Colossus of Rhodes, one of the ancient wonders: Helios in bronze on the mole at the harbour's
//! mouth, and the pieces he broke into. No ancient picture of him is sure. Pliny and Philo give his
//! height (70 cubits), his plates of bronze over iron bars and stones, and the white marble under
//! his feet; a Rhodian relief shows Helios with a hand over his eyes, and Rhodian coins his curls
//! and rays.
//!
//! He is carved facing `+x`, his right hand toward `+z`, and stands turned to look over the harbour's
//! mouth ([`LOOK`]). Of the scene itself `-x` runs along the mole, toward the town.
use super::*;
use crate::geometry::Builder;
use crate::parts::lathe_caps;
use crate::sculpt::{carve, egg, limb, melt, quick_surface};
use std::f32::consts::FRAC_PI_2;

const BRIGHT: Colour = [198, 144, 76];
const GOLDEN: Colour = [222, 176, 78];
const PATINA: Colour = [104, 146, 124];
const PATINA_DEEP: Colour = [74, 108, 94];
const IRON: Colour = [74, 56, 46];
const QUAY: Colour = [198, 184, 154];
const FILL: Colour = [156, 146, 126];

/// The top of the paving, and of the pedestal.
const COURT_M: f32 = 0.62;
const FEET_M: f32 = 15.5;
/// How far he is turned from the scene's `+x` toward its `+z`.
const LOOK: f32 = -1.9;
/// Where he broke: his knees, above his soles.
const KNEES_M: f32 = 9.4;
/// The head: its height, and where its chin is.
const HEAD_M: f32 = 4.2;
const CHIN: Vec3 = Vec3::new(0.15, 28.7, 0.);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A pleat's section: broad round ridges and narrow deep valleys, 0 to 1.
fn pleat(t: f32) -> f32 {
    ((0.5 * t).sin().powi(2) + 0.015).powf(0.33)
}

/// The trunk and the neck, bare to the hips.
fn trunk(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let chest = egg(p, v(0., 24.3, -0.05), v(1.9, 3.5, 3.05));
    let breast = egg(side, v(0.92, 25.3, 1.35), v(1.02, 1.35, 1.75));
    let belly = egg(p, v(0.25, 20.8, 0.1), v(1.6, 3.2, 2.2));
    let hips = egg(p, v(0., 18., 0.2), v(1.8, 2., 2.6));
    let shoulders = limb(p, v(-0.1, 26.9, -3.1), v(-0.1, 26.9, 3.1), [1.25, 1.25]);
    let slope = limb(side, v(-0.35, 28.5, 0.5), v(-0.2, 27.4, 2.8), [0.8, 0.7]);
    let neck = limb(p, v(-0.25, 27.3, 0.), v(0.1, 30., 0.), [1.25, 1.1]);
    let solid = melt(melt(chest, belly, 0.7), melt(hips, shoulders, 0.6), 0.6);
    let solid = melt(melt(solid, breast, 0.55), melt(slope, neck, 0.4), 0.5);
    // The line down the belly, the ribs' arch and the furrows of its muscles.
    let line = limb(p, v(2.12, 24.7, 0.), v(2., 19.4, 0.), [0.16, 0.12]);
    let arch = limb(side, v(2.1, 23.2, 0.2), v(1.3, 21.6, 1.9), [0.16, 0.14]);
    let furrow = [22.2, 20.9]
        .map(|y| limb(side, v(2.1, y, 0.1), v(1.9, y, 1.05), [0.1, 0.08]))
        .into_iter()
        .fold(f32::MAX, f32::min);
    carve(solid, line.min(arch).min(furrow), 0.22)
}

/// The legs: his weight on the right one, the left knee bent.
fn legs(p: Vec3) -> f32 {
    let (hip, knee, ankle) = (v(0., 17.2, 1.6), v(0.25, 9.3, 1.4), v(-0.15, 1.5, 1.2));
    let calf = egg(p, v(-0.45, 6.6, 1.35), v(0.95, 2.2, 1.));
    let cap = egg(p, knee + v(0.75, 0.1, 0.), v(0.5, 0.75, 0.65));
    let foot = limb(p, v(-0.5, 0.6, 1.2), v(2.3, 0.4, 1.5), [0.66, 0.42]);
    let right = melt(
        limb(p, hip, knee, [1.75, 1.08]),
        limb(p, knee, ankle, [1.08, 0.6]),
        0.3,
    );
    let right = melt(melt(right, calf.min(cap), 0.4), foot, 0.4);
    let (hip, knee, ankle) = (v(0., 17., -1.4), v(1.6, 9.3, -2.), v(-0.9, 1.7, -2.3));
    let calf = egg(p, v(-0.1, 6.4, -2.15), v(0.95, 2.1, 1.));
    let cap = egg(p, knee + v(0.75, 0.1, 0.), v(0.5, 0.75, 0.65));
    let foot = limb(p, v(-1.3, 0.75, -2.3), v(1.3, 0.4, -2.9), [0.6, 0.42]);
    let left = melt(
        limb(p, hip, knee, [1.7, 1.04]),
        limb(p, knee, ankle, [1.04, 0.58]),
        0.3,
    );
    let left = melt(melt(left, calf.min(cap), 0.4), foot, 0.4);
    right.min(left)
}

/// His cloak, wound round the hips and hung over the left forearm to the ground, where it bears him
/// up as a third leg.
fn cloak(p: Vec3) -> f32 {
    // Over the bent left knee the cloth stands further forward.
    let lean = 0.13 * (18. - p.y).max(0.);
    let turn = p.z.atan2(p.x - 0.2);
    let sling = p.y - 0.3 * p.z;
    let round = egg(
        v(p.x - 0.1 - 0.4 * lean, 0., p.z),
        Vec3::ZERO,
        v(2.75 + 0.4 * lean, 1., 3.2),
    );
    let hang = 0.5 * pleat(turn * 9. + 0.5 * (0.6 * p.y).sin());
    let slung = 0.45 * pleat(2.3 * sling + 0.8 * turn.sin());
    let low = ((16.2 - sling) / 2.5).clamp(0., 1.);
    let hem = 11.6 + 0.38 * p.z;
    let wound = (round - slung * (1. - low) - hang * low + 0.15)
        .max(sling - 19.2)
        .max(hem - p.y);
    let (x, z) = (p.x - 0.1, p.z + 5.2);
    let fall = limb(p, v(0.3, 19.8, -5.3), v(-0.1, 0.2, -5.2), [1.0, 1.55]);
    let fall = fall - 0.55 * pleat(z.atan2(x) * 7. + 0.12 * p.y) + 0.3;
    let swag = limb(p, v(-1.2, 17.8, -2.4), v(-0.3, 19.7, -5.), [0.8, 0.9]);
    let swag = swag - 0.25 * pleat(3. * (p.y - 0.8 * p.z));
    melt(wound, melt(fall, swag, 0.4), 0.3)
}

fn left_arm(p: Vec3) -> f32 {
    let elbow = v(-0.8, 20.9, -5.3);
    let upper = limb(p, v(-0.1, 26.7, -3.9), elbow, [1.2, 0.88]);
    let fore = limb(p, elbow, v(2.6, 20.6, -5.4), [0.9, 0.56]);
    let hand = egg(p, v(3.6, 20.6, -5.3), v(1., 0.45, 0.55));
    melt(melt(upper, fore, 0.3), hand, 0.3)
}

/// The right arm, raised to keep the sun off his eyes.
fn right_arm(p: Vec3) -> f32 {
    let (elbow, wrist) = (v(1.6, 29., 8.6), v(2.9, 31.8, 4.9));
    let upper = limb(p, v(-0.1, 26.8, 3.8), elbow, [1.25, 0.85]);
    let fore = limb(p, elbow, wrist, [0.92, 0.52]);
    let mut hand = egg(p, v(2.95, 32.1, 3.7), v(0.75, 0.34, 1.));
    for k in 0..4 {
        let x = 2.4 + 0.36 * k as f32;
        let long = [1.65, 1.35, 1.3, 1.5][k];
        hand = melt(
            hand,
            limb(p, v(x, 32.15, 3.2), v(x, 32.1, long), [0.2, 0.15]),
            0.08,
        );
    }
    let thumb = limb(p, v(2.3, 31.9, 4.1), v(1.9, 31.7, 3.), [0.24, 0.18]);
    melt(melt(upper, fore, 0.35), hand.min(thumb), 0.25)
}

/// The face, from the chin's foot (the origin) to the crown (1 up).
fn face_of(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let skull = egg(p, v(-0.09, 0.62, 0.), v(0.44, 0.38, 0.335));
    let jaw = egg(p, v(0.07, 0.29, 0.), v(0.27, 0.27, 0.24));
    let chin = egg(p, v(0.265, 0.085, 0.), v(0.085, 0.08, 0.1));
    let cheek = egg(side, v(0.2, 0.37, 0.14), v(0.11, 0.12, 0.1));
    let face = melt(melt(skull, jaw, 0.14), melt(chin, cheek, 0.05), 0.1);
    let socket = egg(side, v(0.41, 0.505, 0.14), v(0.13, 0.07, 0.1));
    let ball = egg(side, v(0.262, 0.497, 0.14), v(0.085, 0.055, 0.075));
    let brow = limb(
        side,
        v(0.32, 0.585, 0.05),
        v(0.24, 0.59, 0.215),
        [0.04, 0.03],
    );
    let nose = limb(p, v(0.325, 0.57, 0.), v(0.41, 0.35, 0.), [0.036, 0.052]);
    let wing = egg(side, v(0.36, 0.33, 0.05), v(0.055, 0.04, 0.04));
    let face = melt(
        carve(face, socket, 0.04).min(ball),
        melt(brow, melt(nose, wing, 0.02), 0.03),
        0.025,
    );
    let lips = egg(p, v(0.31, 0.2, 0.), v(0.052, 0.062, 0.1));
    let line = limb(side, v(0.37, 0.202, 0.), v(0.3, 0.198, 0.1), [0.013, 0.013]);
    carve(melt(face, lips, 0.04), line, 0.012)
}

/// The hair: heavy curls round the face and down the neck.
fn hair(p: Vec3) -> f32 {
    let side = v(p.x, p.y, p.z.abs());
    let cap = egg(p, v(-0.12, 0.64, 0.), v(0.5, 0.44, 0.41));
    let nape = egg(p, v(-0.25, 0.22, 0.), v(0.3, 0.34, 0.36));
    let curl = (19. * p.x + 2. * (9. * p.y).sin()).sin()
        * (17. * p.y + 1.5 * (11. * p.z).sin()).sin()
        * (18. * side.z + 1.).cos();
    let bare = egg(p, v(0.42, 0.34, 0.), v(0.36, 0.42, 0.26));
    carve(melt(cap, nape, 0.12) - 0.05 * curl - 0.01, bare, 0.05)
}

/// A carving, laid by `lay` in one colour. `cell` is its cells' width.
fn cast(
    s: &mut Site,
    c: Colour,
    shape: impl Fn(Vec3) -> f32,
    [lo, hi]: [Vec3; 2],
    cell: f32,
    lay: impl Fn(Vec3) -> Vec3,
) {
    let made = quick_surface(shape, lo, hi, cell);
    let mut b = Builder::default();
    b.add(&made.points, &made.triangles);
    s.m.smooth_part(c).append_with(&b, lay);
}

/// The head with its curls and twelve rays, laid by `lay`.
fn head(s: &mut Site, [skin, gold]: [Colour; 2], lay: impl Fn(Vec3) -> Vec3) {
    let cell = [0.15, 0.36, 0.8][s.steps(0, 1, 2)];
    let own = |p: Vec3| (p - CHIN) / HEAD_M;
    let lo = CHIN + v(-3.2, -1.5, -2.6);
    let hi = CHIN + v(2.6, 5.2, 2.6);
    cast(s, skin, |p| HEAD_M * face_of(own(p)), [lo, hi], cell, &lay);
    cast(s, gold, |p| HEAD_M * hair(own(p)), [lo, hi], cell, &lay);
    if !s.near() {
        return;
    }
    // The rays stand out all round the crown of the head, upright behind the brow.
    let hub = CHIN + v(-0.3, 0.64 * HEAD_M, 0.);
    for i in 0..9 {
        let a = FRAC_PI_2 * (i as f32 - 4.) / 4. * 1.12;
        let way = v(0.12, a.cos(), a.sin());
        let across = v(0., -a.sin(), a.cos());
        let (foot, tip) = (hub + way * 1.55, hub + way * 3.7);
        let ring = [
            foot + across * 0.26,
            foot + Vec3::X * 0.16,
            foot - across * 0.26,
            foot - Vec3::X * 0.16,
        ]
        .map(&lay);
        let tip = lay(tip);
        let mid = (ring[0] + ring[2]) * 0.5;
        let part = s.m.part(gold);
        for k in 0..4 {
            let (a, b) = (ring[k], ring[(k + 1) % 4]);
            face(part, &[a, b, tip], (a + b) * 0.5 - mid);
        }
    }
}

/// Boxes for the fly along a limb from `a` to `b`, `r` thick.
fn bar(s: &mut Site, a: Vec3, b: Vec3, r: f32) {
    let n = ((b - a).length() / (1.6 * r)).ceil().max(1.) as usize;
    for i in 0..n {
        let at = a.lerp(b, (i as f32 + 0.5) / n as f32);
        s.m.collide(at, Vec3::splat(1.8 * r));
    }
}

/// A paved round on the head of the mole, which the narrow land draws.
fn court(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.turn(QUAY, [0., 0.], &[(16., 0.), (16., COURT_M), (0., COURT_M)]);
    });
}

/// The white marble under his feet.
fn pedestal(s: &mut Site, c: Colour) {
    s.with_finish(Finish::Stone, |s| {
        for (r, hi) in [(12.4, 0.5), (11.7, 1.), (11., 1.5)] {
            s.turn(
                ASHLAR,
                [0., 0.],
                &[(r, COURT_M), (r, COURT_M + hi), (0., COURT_M + hi)],
            );
        }
        let (lo, hi) = (COURT_M + 1.5, FEET_M);
        s.turn(
            c,
            [0., 0.],
            &[
                (10.4, lo),
                (10.4, lo + 0.7),
                (9.7, lo + 1.2),
                (9.4, hi - 1.6),
                (9.8, hi - 1.3),
                (10.3, hi - 0.9),
                (10.3, hi - 0.2),
                (9.7, hi),
                (0., hi),
            ],
        );
    });
}

/// Where a point of the carving is once he stands on his pedestal.
fn up(p: Vec3) -> Vec3 {
    Quat::from_rotation_y(-LOOK) * p + Vec3::Y * FEET_M
}

fn standing(s: &mut Site) {
    court(s);
    pedestal(s, MARBLE);
    let k = s.steps(0, 1, 2);
    let body = |p: Vec3| melt(melt(trunk(p), legs(p), 0.6), left_arm(p), 0.5);
    let whole = |p: Vec3| melt(body(p), right_arm(p), 0.5);
    let cell = [0.36, 0.8, 1.5][k];
    let reach = [v(-3.6, -1.2, -7.6), v(5.4, 33.4, 10.2)];
    cast(s, BRIGHT, whole, reach, cell, up);
    cast(
        s,
        GOLDEN,
        cloak,
        [v(-4., -1.2, -8.), v(4.4, 22.4, 4.4)],
        cell,
        up,
    );
    head(s, [BRIGHT, GOLDEN], up);
    // What the fly bumps into.
    let knee = [v(0.25, 9.3, 1.4), v(1.6, 9.3, -2.)];
    for (a, b, r) in [
        (v(0., 0.5, 1.3), knee[0], 1.),
        (knee[0], v(0., 16.4, 1.5), 1.5),
        (v(-0.5, 0.5, -2.4), knee[1], 1.),
        (knee[1], v(0., 16.4, -1.4), 1.5),
        (v(0., 17.5, 0.), v(0., 26.5, 0.), 2.4),
        (v(0., 0.5, -5.1), v(0.2, 19.7, -5.3), 1.5),
        (v(0., 26.8, -3.9), v(-0.8, 20.9, -5.3), 1.1),
        (v(-0.8, 20.9, -5.3), v(3.6, 20.6, -5.3), 0.8),
        (v(0., 26.8, 3.8), v(1.6, 29., 8.6), 1.),
        (v(1.6, 29., 8.6), v(2.9, 32., 2.), 0.7),
        (v(0., 29.8, 0.), v(0., 31.6, 0.), 2.),
    ] {
        bar(s, up(a), up(b), r);
    }
}

/// The empty end of a broken limb, dark inside, looking along `out`, with bars sticking out of it.
fn broken_end(s: &mut Site, at: Vec3, out: Vec3, r: f32, seed: usize) {
    let across = out.any_orthonormal_vector();
    let up = out.cross(across);
    let n = s.steps(14, 8, 5);
    let rim: Vec<Vec3> = (0..n)
        .map(|i| {
            let a = radial(i, n) * r;
            at + across * a.x + up * a.y + out * 0.06
        })
        .collect();
    face(s.m.part(IRON), &rim, out);
    if s.near() {
        for i in 0..3 {
            let a = radial(i * 3 + seed, 9) * 0.6 * r;
            let foot = at + across * a.x + up * a.y;
            let long = 0.7 + 1.5 * spread(seed + i);
            s.rod(IRON, foot, foot + out * long + across * 0.3 * a.y, 0.09);
        }
    }
}

/// Broken off at the knees and lying on his back along the mole, as Strabo and Pliny saw him.
fn fallen(s: &mut Site) {
    court(s);
    pedestal(s, WORN);
    let k = s.steps(0, 1, 2);
    let cell = [0.36, 0.8, 1.5][k];
    // The shins still stand on the marble, with a stump of the cloak.
    let jag = |p: Vec3| 0.5 * (1.7 * p.x + 1.3 * p.z).sin() + 0.3 * (4. * p.z).sin();
    let shins = |p: Vec3| legs(p).max(p.y - (KNEES_M - 1.2) - jag(p));
    let stump = |p: Vec3| cloak(p).max(p.y - 5.4 - 1.4 * jag(p));
    let low = [v(-4., -1.2, -8.), v(4.4, 10.5, 4.)];
    cast(s, PATINA, shins, low, cell, up);
    cast(s, PATINA_DEEP, stump, low, cell, up);
    for (i, (p, r)) in [
        (v(0.25, KNEES_M - 1.9, 1.4), 0.8),
        (v(1.3, KNEES_M - 1.9, -2.), 0.8),
        (v(-0.1, 4., -5.1), 1.1),
    ]
    .into_iter()
    .enumerate()
    {
        s.rod(IRON, up(p), up(p + v(0.2, 2.6, 0.1)), 0.14);
        broken_end(s, up(p + Vec3::Y * 0.7), Vec3::Y, r, i);
        bar(s, up(v(p.x, 0.5, p.z)), up(p), 1.1);
    }
    // The body: his back on the stones, his face to the sky, his head away from the pedestal.
    let lie = |p: Vec3| v(-16.5 - (p.y - KNEES_M), 1.9 + p.x, p.z);
    let trunk_left = |p: Vec3| {
        let body = melt(melt(trunk(p), legs(p), 0.6), left_arm(p), 0.5);
        body.max(KNEES_M + 0.6 + jag(p) - p.y)
            .max(p.y - 28.6 - 0.4 * jag(p))
    };
    let above = [v(-3.6, KNEES_M - 1.5, -7.6), v(5.4, 30.4, 6.)];
    cast(s, PATINA, trunk_left, above, cell, lie);
    let wrap = |p: Vec3| cloak(p).max(12. + jag(p) - p.y);
    cast(
        s,
        PATINA_DEEP,
        wrap,
        [v(-4., 10., -8.), v(4.4, 22.4, 4.4)],
        cell,
        lie,
    );
    for (i, (p, r)) in [(v(0.5, 10.5, 1.45), 1.05), (v(1.4, 10.5, -1.9), 1.)]
        .into_iter()
        .enumerate()
    {
        broken_end(s, lie(p), Vec3::X, r, i + 4);
    }
    bar(s, lie(v(0., 11., 1.5)), lie(v(0., 17., 1.5)), 1.4);
    bar(s, lie(v(0.8, 11., -1.8)), lie(v(0., 17., -1.5)), 1.4);
    bar(s, lie(v(0., 17., 0.)), lie(v(0., 27., 0.)), 2.6);
    bar(s, lie(v(-0.4, 26., -4.4)), lie(v(-0.8, 21., -5.3)), 1.1);
    // The head has rolled a little way on, turned on its cheek.
    let nod = Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.5);
    let heart = CHIN + v(-0.1, 0.5 * HEAD_M, 0.);
    let rolled = |p: Vec3| {
        let q = lie(p) - lie(heart);
        v(-41.5, 2., 1.4) + nod * q
    };
    head(s, [PATINA, PATINA_DEEP], rolled);
    s.m.collide(v(-41.5, 2., 1.4), Vec3::splat(3.6));
    // The raised arm broke away at the shoulder and lies beside him, its fingers in the air.
    let arm = |p: Vec3| {
        let q = p - v(1.6, 29., 8.6);
        v(-24.5, 0.9, 12.5) + v(-0.75 * q.z - 0.55 * q.y, q.x, 0.75 * q.y - 0.55 * q.z)
    };
    let limb_left = |p: Vec3| right_arm(p).max(4.4 + 0.4 * jag(p) - p.z.max(p.y - 25.2));
    let reach = [v(-2.4, 24.6, 0.6), v(5., 33.6, 10.2)];
    cast(s, PATINA, limb_left, reach, cell, arm);
    bar(s, arm(v(0.4, 27.4, 5.)), arm(v(1.6, 29., 8.6)), 1.);
    bar(s, arm(v(1.6, 29., 8.6)), arm(v(2.9, 32., 2.4)), 0.8);
    // The stones that weighed him down have spilled out of the breaks, with plates and bars.
    for i in 0..s.steps(64, 34, 12) {
        let a = radial(i * 7, 23);
        let r = 1.2 + 3.6 * spread(i * 5 + 3);
        let p = Vec2::new(-15.6, -0.2) + a * r * Vec2::new(0.8, 1.6);
        s.boulder(FILL, p, 0., 0.35 + 0.5 * spread(i));
    }
    for i in 0..s.steps(9, 6, 3) {
        let p = Vec2::new(
            -14. - 24. * spread(i * 3),
            14. * (spread(i * 7 + 1) - 0.5) - 1.,
        );
        let at = point(p + Vec2::Y * 8. * p.y.signum(), 0.3);
        let way = point(radial(i * 5, 13), 0.12) * (1. + 1.6 * spread(i));
        s.beam(IRON, at - way, at + way, 0.12);
        let plate = at + way.any_orthonormal_vector() * 0.3;
        s.taper(PATINA, [plate.x, plate.z, 1.9, 1.4], 0., 0.62, [1.3, 0.9]);
    }
}

/// The empty mole after the bronze was sold.
fn bare(s: &mut Site) {
    court(s);
    s.with_finish(Finish::Stone, |s| {
        let hi = COURT_M + 1.5;
        s.turn(
            ASHLAR,
            [0., 0.],
            &[(11.7, COURT_M), (11.7, COURT_M + 0.9), (0., COURT_M + 0.9)],
        );
        s.ring(WORN, Vec2::ZERO, [8., 10.4], COURT_M + 0.9, hi + 0.6);
        lathe_caps(
            s.m.part(RUBBLE),
            Vec2::ZERO,
            &[(8., COURT_M), (8., hi)],
            24,
            0.,
        );
        s.strewn(WORN, [-4., 0., 26., 24.], COURT_M, 16, 1.1);
    });
}

pub(super) fn colossus(s: &mut Site) {
    match s.phase {
        Some("fallen") => fallen(s),
        Some("sold") => bare(s),
        _ => standing(s),
    }
}
