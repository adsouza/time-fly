//! Daniel Chester French's Lincoln, 5.8 m from the base to the crown of his head: seated in a
//! chair whose arms are bundles of rods, a flag over its back, one hand clenched and the other
//! open, one foot drawn back. Carved ([`crate::sculpt`]) in metres from the top of his pedestal,
//! `+z` the way he looks and `+x` to the viewer's right.

use std::sync::OnceLock;

use super::*;
use crate::presidents::{President, carved, portrait};
use crate::sculpt::{Carving, egg, limb, melt, surface};

const WHITE: Colour = [246, 243, 234];
const SOFT: Colour = [234, 230, 219];
const HOLLOW: Colour = [226, 221, 209];

/// The pedestal's height, and the middle of its top.
const PEDESTAL_M: f32 = 3.05;
/// The head: its chin, its height, and how far it bows (degrees).
const CHIN: Vec3 = Vec3::new(0.0, 4.6, -0.6);
const HEAD_M: f32 = 1.16;
const BOW_DEG: f32 = 7.0;

/// Cloth drawn into soft ridges and sharp valleys, `deep` metres between them.
fn folds(t: f32, deep: f32) -> f32 {
    deep * (1.0 - (0.5 * t).sin().abs())
}

/// The figure without his head.
fn body(p: Vec3) -> f32 {
    let side = v(p.x.abs(), p.y, p.z);
    let left = p.x > 0.0;
    let hips = egg(p, v(0.0, 2.0, -0.8), v(0.92, 0.55, 0.75));
    let trunk = egg(p, v(0.0, 3.0, -0.98), v(0.86, 1.4, 0.56));
    let chest = egg(p, v(0.0, 3.55, -0.85), v(0.86, 0.72, 0.5));
    let shoulder = limb(side, v(0.2, 4.22, -0.95), v(1.0, 3.98, -0.9), [0.3, 0.32]);
    let mut d = melt(melt(hips, trunk, 0.2), melt(chest, shoulder, 0.2), 0.2);
    // The waistcoat's creases across him, under the coat.
    d += folds(11.0 * p.y + 5.0 * side.x, 0.025);
    // The coat, thrown open, and its skirts over his thighs.
    let (from, to) = (v(0.27, 4.3, -0.5), v(0.5, 2.55, -0.18));
    let lapel = limb(side, from, to, [0.12, 0.17]);
    let flank = limb(side, v(0.72, 3.6, -0.7), v(0.82, 2.3, -0.45), [0.3, 0.36]);
    let skirt = limb(side, v(0.86, 2.3, -0.4), v(1.08, 1.95, 0.75), [0.36, 0.26]);
    let coat = melt(flank, skirt, 0.15) + folds(9.0 * side.x + 4.0 * p.y, 0.04);
    d = melt(d, coat.min(lapel), 0.05);
    d = legs(d, side, if left { 0.0 } else { 0.32 });
    d = arms(d, side, left);
    let neck = limb(p, v(0.0, 4.1, -0.85), v(0.0, 4.85, -0.68), [0.38, 0.31]);
    let collar = limb(side, v(0.0, 4.47, -0.42), v(0.32, 4.6, -0.7), [0.09, 0.08]);
    d = melt(d, neck.min(collar), 0.05);
    let tie = egg(side, v(0.15, 4.4, -0.31), v(0.17, 0.09, 0.07));
    let knot = egg(p, v(0.0, 4.4, -0.28), v(0.07, 0.08, 0.08));
    melt(d, tie.min(knot), 0.02)
}

/// His legs and boots, one foot `forward` of the other.
fn legs(d: f32, p: Vec3, forward: f32) -> f32 {
    let knee = v(0.7, 2.18, 1.12);
    let foot = v(0.74, 0.4, 0.98 + forward);
    let thigh = limb(p, v(0.48, 2.05, -0.5), knee, [0.42, 0.33]);
    let shin = limb(p, knee, foot + v(0.0, 0.05, -0.05), [0.31, 0.25]);
    let calf = egg(p, knee.lerp(foot, 0.35) - Vec3::Z * 0.1, v(0.28, 0.6, 0.32));
    let ankle = foot + v(0.0, -0.2, 0.0);
    let boot = limb(p, ankle, ankle + v(0.05, -0.05, 0.55), [0.21, 0.17]);
    let toe = egg(p, ankle + v(0.06, -0.08, 0.72), v(0.19, 0.15, 0.3));
    // The trousers' creases: along the thigh, and pulled down from the knee.
    let crease = folds(10.0 * p.x + 5.0 * p.y, 0.035) + folds(7.0 * p.y + 9.0 * p.z, 0.03);
    let cloth = melt(thigh, melt(shin, calf, 0.1), 0.08) + crease;
    let d = melt(d, cloth, 0.06);
    melt(d, melt(boot, toe, 0.06), 0.03).max(-p.y)
}

/// His arms along the chair's: the clenched left hand and the open right.
fn arms(d: f32, p: Vec3, left: bool) -> f32 {
    let (elbow, wrist) = (v(1.6, 3.02, -0.4), v(1.76, 2.97, 0.98));
    let upper = limb(p, v(1.05, 3.92, -0.9), elbow, [0.34, 0.29]);
    let fore = limb(p, elbow, wrist, [0.29, 0.21]);
    let crease = folds(9.0 * p.y - 8.0 * p.z, 0.035);
    let d = melt(d, melt(upper, fore, 0.06) + crease, 0.06);
    let cuff = limb(p, wrist, wrist + v(0.0, 0.0, 0.1), [0.23, 0.23]);
    let d = d.min(cuff);
    let hand = if left {
        let fist = egg(p, v(1.76, 2.96, 1.34), v(0.21, 0.19, 0.24));
        (0..4).fold(fist, |d, i| {
            let x = 1.61 + 0.1 * i as f32;
            let finger = limb(p, v(x, 3.05, 1.5), v(x, 2.87, 1.55), [0.085, 0.08]);
            melt(d, finger, 0.03)
        })
    } else {
        let palm = egg(p, v(1.76, 2.92, 1.3), v(0.22, 0.12, 0.28));
        let thumb = limb(p, v(1.57, 2.93, 1.25), v(1.47, 2.83, 1.55), [0.07, 0.05]);
        (0..4).fold(melt(palm, thumb, 0.03), |d, i| {
            let x = 1.61 + 0.1 * i as f32;
            let (a, b) = (v(x, 2.95, 1.45), v(x, 2.86, 1.68));
            let finger = limb(p, a, b, [0.085, 0.08]);
            let tip = limb(p, b, v(x, 2.58, 1.74), [0.08, 0.07]);
            melt(d, finger.min(tip), 0.03)
        })
    };
    melt(d, hand, 0.03)
}

/// The figure's skin at `lod`.
fn figure(lod: Lod) -> &'static Carving {
    static KEPT: [OnceLock<Carving>; 2] = [const { OnceLock::new() }; 2];
    let (slot, cell) = if lod == Lod::Full {
        (0, 0.08)
    } else {
        (1, 0.16)
    };
    KEPT[slot].get_or_init(|| surface(body, v(-2.3, -0.1, -1.9), v(2.3, 5.0, 2.7), cell))
}

/// `made` drawn in white marble, its hollows shaded, where `lay` puts it.
fn draw(
    m: &mut Model,
    made: &Carving,
    shape: &dyn Fn(Vec3) -> f32,
    reach: f32,
    lay: &dyn Fn(Vec3) -> Vec3,
) {
    let tones = [HOLLOW, SOFT, WHITE];
    for (colour, tris) in tones.into_iter().zip(made.by_openness(shape, reach)) {
        if tris.is_empty() {
            continue;
        }
        let b = m.smooth_part(colour);
        for t in tris {
            let n = (t[1] - t[0]).cross(t[2] - t[0]);
            let out = lay(t[0] + n) - lay(t[0]);
            super::super::parts::face(b, &t.map(lay), out);
        }
    }
}

/// The statue on its pedestal, whose foot stands at `foot`.
pub(super) fn statue(m: &mut Model, foot: Vec3, lod: Lod) {
    let slab = |m: &mut Model, colour: Colour, half: Vec2, y: [f32; 2]| {
        let (lo, hi) = (v(-half.x, y[0], -half.y), v(half.x, y[1], half.y));
        solid_box(m, colour, foot + lo, foot + hi);
    };
    slab(m, PINK, Vec2::new(3.6, 3.9), [0.0, 0.45]);
    slab(m, PINK, Vec2::new(2.6, 2.75), [0.45, PEDESTAL_M - 0.35]);
    slab(
        m,
        PINK,
        Vec2::new(2.75, 2.9),
        [PEDESTAL_M - 0.35, PEDESTAL_M],
    );
    let top = foot + Vec3::Y * PEDESTAL_M;
    chair(m, top, lod);
    // French set the block for the feet into the pedestal's own top.
    let seat = top + Vec3::Y * 0.12;
    draw(m, figure(lod), &body, 0.16, &|p| seat + p);
    let bow = Quat::from_rotation_x(BOW_DEG.to_radians());
    let lincoln = |p: Vec3| portrait(President::Lincoln, p);
    let head = carved(President::Lincoln, lod, true);
    draw(m, head, &lincoln, 0.06, &|p| seat + CHIN + bow * p * HEAD_M);
    m.collide(seat + v(0.0, 3.0, -0.8), v(2.6, 5.6, 1.6));
    m.collide(seat + v(0.0, 1.3, 0.8), v(2.4, 2.6, 2.4));
}

/// The great chair: its block, its back under the flag, and the rods bound at the front of
/// its arms.
fn chair(m: &mut Model, at: Vec3, lod: Lod) {
    let mut put = |lo: Vec3, hi: Vec3| solid_box(m, WHITE, at + lo, at + hi);
    put(v(-2.4, 0.0, -2.3), v(2.4, 0.14, 2.5));
    put(v(-1.4, 0.14, -2.0), v(1.4, 1.55, 0.75));
    put(v(-1.75, 1.5, -2.1), v(1.75, 3.95, -1.5));
    for s in [-1.0_f32, 1.0] {
        let (a, b) = (s * 1.35, s * 2.2);
        put(v(a.min(b), 0.14, -2.0), v(a.max(b), 2.6, 1.25));
        put(
            v(a.min(b) - 0.08, 2.52, -2.0),
            v(a.max(b) + 0.08, 2.76, 1.45),
        );
    }
    if lod != Lod::Full {
        return;
    }
    for s in [-1.0_f32, 1.0] {
        for k in 0..7 {
            let c = at.xz() + Vec2::new(s * (1.42 + 0.118 * k as f32), 1.31);
            let rod = [(0.066, at.y + 0.14), (0.066, at.y + 2.5)];
            lathe(m.part(WHITE), c, &rod, 8, 0.0);
        }
        for y in [0.55, 1.35, 2.15] {
            let (a, b) = (s * 1.33, s * 2.22);
            deco_box(
                m,
                SOFT,
                at + v(a.min(b), y, 1.2),
                at + v(a.max(b), y + 0.13, 1.41),
            );
        }
        // The flag's folds down the back of the chair.
        for k in 0..5 {
            let x = s * (0.25 + 0.33 * k as f32);
            let (from, to) = (at + v(x, 3.98, -1.8), at + v(x + 0.05 * s, 1.0, -2.12));
            taper(m.part(SOFT), from, to, 0.17, 0.12);
        }
    }
}
