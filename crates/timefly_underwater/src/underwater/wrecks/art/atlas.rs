//! Jason deCaires Taylor's Ocean Atlas, in metres from the bed under her: a girl folded down on
//! herself, on her right knee, who bears the sea on her back and one raised palm, her head laid on
//! her left knee.

use bevy::prelude::*;
use timefly_landmarks::sculpt::{carve, egg, limb, melt};

use super::figure::{Hair, Look, head, pleat, v, within};

const HEAD_M: f32 = 1.72;
/// Where her chin is.
const CHIN: Vec3 = Vec3::new(1.0, 3.86, -0.82);

/// Lying on its side: the crown ahead, the face to her left and up.
fn face() -> Quat {
    let crown = v(1.0, 0.18, 0.18).normalize();
    let ahead = v(0.1, 0.42, -0.9).reject_from_normalized(crown).normalize();
    Quat::from_mat3(&Mat3::from_cols(ahead, crown, ahead.cross(crown)))
}

pub fn bust(p: Vec3) -> f32 {
    let look = Look {
        hair: Hair::Cropped,
        beard: false,
    };
    let q = face().inverse() * (p - CHIN);
    let head = head(q / HEAD_M, look) * HEAD_M;
    let neck = limb(
        p,
        v(0.2, 4.12, 0.0),
        CHIN + face() * v(-0.25, 0.45, 0.0),
        [0.5, 0.42],
    );
    melt(head, neck, 0.2)
}

/// The middle of [`bust`]'s box and half its side.
pub fn bust_box() -> (Vec3, f32) {
    (CHIN + face() * v(-0.05, 0.5 * HEAD_M, 0.0), 1.12)
}

/// Fingers and thumb of a hand from `wrist` along `way`, its palm toward `palm`.
fn hand(p: Vec3, wrist: Vec3, way: Vec3, palm: Vec3, thumb: f32) -> f32 {
    let palm = palm.reject_from_normalized(way).normalize();
    let across = way.cross(palm);
    let mut hand = limb(p, wrist, wrist + way * 0.4, [0.2, 0.22]);
    for k in 0..4 {
        let s = k as f32 / 1.5 - 1.0;
        let root = wrist + way * 0.62 + across * s * 0.24;
        let long = 0.58 - 0.1 * (s + 0.2).abs();
        let mid = root + (way + across * s * 0.18 + palm * 0.1) * long * 0.5;
        let tip = mid + (way + across * s * 0.12 + palm * 0.35).normalize() * long * 0.5;
        let bone = limb(p, wrist + way * 0.2, root, [0.17, 0.13]);
        let finger = melt(
            limb(p, root, mid, [0.115, 0.1]),
            limb(p, mid, tip, [0.1, 0.075]),
            0.03,
        );
        hand = melt(hand, melt(bone, finger, 0.07), 0.07);
    }
    let root = wrist + way * 0.2 + across * thumb * 0.2;
    let tip = root + (way * 0.65 + across * thumb * 0.75 + palm * 0.25).normalize() * 0.55;
    melt(hand, limb(p, root, tip, [0.14, 0.09]), 0.09)
}

const KNEE: Vec3 = Vec3::new(1.2, 3.3, -0.75);

/// The heights where the blocks she was cast in meet.
pub const SEAMS_M: [f32; 2] = [1.72, 3.18];

/// All of her but the head.
pub fn body(p: Vec3) -> f32 {
    let hips = v(-1.55, 1.45, 0.0);
    // The back, a bow from the hips to the nape.
    let spine = [
        (hips, v(-1.62, 2.35, 0.0), [1.0, 0.86]),
        (v(-1.62, 2.35, 0.0), v(-1.15, 3.35, 0.0), [0.86, 0.95]),
        (v(-1.15, 3.35, 0.0), v(-0.2, 3.92, 0.0), [0.95, 0.88]),
    ];
    let mut trunk = f32::INFINITY;
    for (a, b, r) in spine {
        // Broader across than deep.
        let flat = |q: Vec3| v(q.x, q.y, q.z * 0.82);
        trunk = melt(trunk, limb(flat(p), flat(a), flat(b), r), 0.35);
    }
    let shoulders = limb(p, v(-0.05, 4.05, -1.05), v(-0.05, 4.02, 1.05), [0.62, 0.62]);
    trunk = melt(trunk, shoulders, 0.4);
    // The furrow of her spine, between the shoulder blades.
    if trunk < 0.4 {
        let furrow = [
            limb(p, v(0.2, 4.95, 0.0), v(-1.1, 4.52, 0.0), [0.1, 0.12]),
            limb(p, v(-1.1, 4.52, 0.0), v(-2.17, 3.55, 0.0), [0.12, 0.13]),
            limb(p, v(-2.17, 3.55, 0.0), v(-2.58, 2.3, 0.0), [0.13, 0.1]),
        ];
        trunk = carve(
            trunk,
            furrow.into_iter().fold(f32::INFINITY, f32::min) + 0.03,
            0.3,
        );
        let side = v(p.x, p.y, p.z.abs());
        let blade = egg(side, v(-0.75, 4.12, 0.72), v(0.62, 0.5, 0.42));
        trunk = melt(trunk, blade, 0.2);
    }
    // Her left leg, its knee raised under her cheek.
    let ankle = v(0.75, 0.55, -0.9);
    let left = melt(
        limb(p, v(-1.5, 1.5, -0.6), KNEE, [0.82, 0.52]),
        melt(
            limb(p, KNEE, ankle, [0.5, 0.3]),
            limb(
                p,
                KNEE.lerp(ankle, 0.3) + v(-0.18, 0.0, 0.0),
                KNEE.lerp(ankle, 0.55),
                [0.5, 0.36],
            ),
            0.2,
        ),
        0.15,
    );
    let foot = within(p, v(1.3, 0.3, -0.95), 1.25, || {
        let mut foot = melt(
            limb(p, v(0.6, 0.28, -0.88), v(1.75, 0.24, -1.0), [0.3, 0.24]),
            limb(p, ankle, v(1.35, 0.35, -0.96), [0.3, 0.26]),
            0.15,
        );
        for k in 0..5 {
            let z = -0.76 - 0.13 * k as f32;
            let r = if k == 0 { 0.13 } else { 0.095 };
            let far = 2.25 - 0.07 * k as f32;
            let toe = limb(p, v(1.7, 0.18, z), v(far, 0.12, z - 0.02), [r, r]);
            foot = melt(foot, toe, 0.04);
        }
        foot
    });
    // Her right leg, folded on the bed.
    let knee = v(1.45, 0.6, 1.3);
    let heel = v(-1.2, 0.42, 0.75);
    let right = melt(
        limb(p, v(-1.5, 1.25, 0.6), knee, [0.82, 0.52]),
        melt(
            limb(p, knee, heel, [0.46, 0.3]),
            limb(p, heel, v(-2.35, 0.24, 0.6), [0.3, 0.19]),
            0.15,
        ),
        0.15,
    );
    let legs = melt(left, foot, 0.15).min(right);
    let mut all = melt(trunk, legs, 0.18);
    // A cloth round her hips and thighs.
    if all < 0.3 {
        let hem_left = (p - v(0.45, 2.7, -0.7)).dot(v(0.8, 0.55, 0.0));
        let hem_right = (p - v(0.55, 0.8, 1.05)).dot(v(0.95, -0.1, 0.25));
        let hem = if p.z < 0.0 { hem_left } else { hem_right };
        let waist = (p - v(-1.9, 2.05, 0.0)).dot(v(-0.35, 0.93, 0.0));
        let folds = 0.05 * pleat(5.0 * (p.x + 0.7 * p.y) + 2.0 * p.z.abs());
        all = all.min((all - 0.09 - folds).max(hem).max(waist));
    }
    // Her left hand is spread on the thigh, the elbow out and back.
    let elbow = v(-1.2, 3.72, -2.35);
    let wrist = v(-0.2, 2.72, -1.55);
    let arm = melt(
        limb(p, v(-0.05, 4.0, -1.15), elbow, [0.52, 0.36]),
        limb(p, elbow, wrist, [0.36, 0.23]),
        0.12,
    );
    let way = v(0.86, 0.02, 0.5).normalize();
    let resting = within(p, wrist + way * 0.55, 0.85, || {
        hand(p, wrist, way, v(0.0, -1.0, 0.0), 1.0)
    });
    all = melt(all, melt(arm, resting, 0.12), 0.06);
    // The right palm is held up to the surface.
    let elbow = v(1.0, 2.65, 1.85);
    let wrist = v(1.75, 4.0, 1.6);
    let arm = melt(
        limb(p, v(-0.05, 4.0, 1.15), elbow, [0.52, 0.36]),
        limb(p, elbow, wrist, [0.35, 0.22]),
        0.12,
    );
    let way = v(0.9, 0.3, 0.12).normalize();
    let raised = within(p, wrist + way * 0.55, 0.85, || {
        hand(p, wrist, way, v(-0.2, 1.0, 0.0), -1.0)
    });
    all = melt(all, melt(arm, raised, 0.12), 0.1);
    let seam = SEAMS_M.map(|y| (p.y - y).abs());
    let seam = seam[0].min(seam[1]);
    all + 0.03 * (1.0 - seam / 0.05).max(0.0)
}

pub const BODY: [Vec3; 2] = [Vec3::new(-2.95, -0.1, -3.0), Vec3::new(3.4, 5.15, 2.6)];
