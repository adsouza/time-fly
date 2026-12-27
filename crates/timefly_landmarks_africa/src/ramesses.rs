//! The statues of Ramesses II at Abu Simbel, carved ([`crate::sculpt`]) in metres from the foot of
//! their plinths, their backs on `z = 0` and facing `+z`: the colossi enthroned before the Great
//! Temple, 20 m tall, and the king as Osiris against the pillars of its hall, 10 m.

use std::sync::OnceLock;

use crate::prelude::*;

use super::models::{Lod, Model};
use super::sculpt::{Carving, carve, egg, limb, melt, surface};

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A box from `lo` to `hi`, its edges rounded over `soft`.
fn slab(p: Vec3, lo: Vec3, hi: Vec3, soft: f32) -> f32 {
    let d = (p - 0.5 * (lo + hi)).abs() - 0.5 * (hi - lo) + soft;
    d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - soft
}

/// The point seen in its nearer half: `|x|`, for what a figure has on both sides.
fn both(p: Vec3) -> Vec3 {
    v(p.x.abs(), p.y, p.z)
}

/// The king's head in his nemes, about his chin, as wide as 2.3 at scale 1: the face with its
/// beard, and the striped cloth falling to the breast.
fn head(p: Vec3) -> f32 {
    let q = both(p);
    let face = egg(p, v(0.0, 1.2, 0.5), v(1.1, 1.5, 1.2));
    let brow = limb(q, v(0.0, 1.72, 1.52), v(0.7, 1.72, 1.3), [0.14, 0.12]);
    let sockets = egg(q, v(0.45, 1.42, 1.72), v(0.34, 0.16, 0.3));
    let nose = limb(p, v(0.0, 1.55, 1.6), v(0.0, 1.0, 1.85), [0.1, 0.2]);
    let lips = egg(p, v(0.0, 0.6, 1.5), v(0.42, 0.14, 0.24));
    let beard = limb(p, v(0.0, -0.05, 1.35), v(0.0, -1.5, 1.55), [0.3, 0.42]);
    let face = carve(melt(face, brow, 0.2), sockets, 0.1);
    let face = melt(melt(face, nose, 0.12), lips, 0.12).min(beard);
    let ears = egg(q, v(1.2, 1.25, 0.55), v(0.2, 0.45, 0.35));
    let cloth = melt(
        carve(
            egg(p, v(0.0, 1.75, 0.0), v(1.7, 1.45, 1.45)),
            egg(p, v(0.0, 0.9, 1.8), v(1.15, 1.45, 1.2)),
            0.1,
        ),
        limb(q, v(1.55, 0.9, -0.1), v(1.75, -0.6, 0.0), [0.55, 0.5]),
        0.7,
    );
    let lappets = limb(q, v(1.5, 0.3, 0.3), v(1.05, -2.0, 1.0), [0.55, 0.4]);
    let cobra = limb(p, v(0.0, 2.1, 1.35), v(0.0, 2.95, 1.6), [0.2, 0.26]);
    face.min(ears).min(melt(cloth, lappets, 0.4)).min(cobra)
}

/// The double crown of the two lands over that head, or the white one alone.
fn crown(p: Vec3, double: bool) -> f32 {
    let white = melt(
        limb(p, v(0.0, 2.6, 0.0), v(0.0, 4.6, -0.2), [1.25, 0.62]),
        egg(p, v(0.0, 5.0, -0.2), v(0.5, 0.55, 0.5)),
        0.3,
    );
    if !double {
        return white;
    }
    let red = limb(p, v(0.0, 2.6, 0.0), v(0.0, 3.6, -0.1), [1.35, 1.45]).max(p.y - 3.7);
    let back = slab(p, v(-0.7, 3.0, -1.5), v(0.7, 5.2, -0.9), 0.2);
    white.min(red).min(back)
}

/// The king enthroned, his hands on his knees.
fn enthroned(p: Vec3) -> f32 {
    let q = both(p);
    let throne = slab(p, v(-3.4, 0.0, 0.0), v(3.4, 7.0, 4.8), 0.15);
    let rest = slab(p, v(-3.0, 6.5, 0.0), v(3.0, 10.0, 0.9), 0.3);
    let plinth = slab(p, v(-3.45, 0.0, 0.0), v(3.45, 0.6, 9.6), 0.1);
    let chest = melt(
        egg(p, v(0.0, 11.7, 2.1), v(2.35, 2.1, 1.5)),
        egg(p, v(0.0, 8.9, 2.2), v(1.9, 2.0, 1.5)),
        1.0,
    );
    let shoulders = limb(p, v(-2.2, 12.9, 1.9), v(2.2, 12.9, 1.9), [0.9, 0.9]);
    let arms = melt(
        limb(q, v(2.7, 12.6, 1.9), v(2.85, 9.4, 2.3), [0.85, 0.65]),
        limb(q, v(2.85, 9.4, 2.3), v(1.75, 8.45, 5.9), [0.65, 0.5]),
        0.3,
    );
    let hands = egg(q, v(1.6, 8.35, 6.6), v(0.62, 0.32, 1.0));
    let thighs = limb(q, v(1.45, 7.2, 2.4), v(1.4, 7.0, 6.7), [1.35, 1.15]);
    let kilt = slab(p, v(-2.5, 6.2, 2.0), v(2.5, 7.9, 6.3), 0.5);
    let shins = limb(q, v(1.4, 6.8, 6.8), v(1.4, 1.3, 6.8), [1.15, 0.78]);
    let feet = egg(q, v(1.4, 0.9, 7.9), v(0.85, 0.7, 1.7));
    // The small figure of a queen between his shins.
    let queen = limb(p, v(0.0, 0.6, 6.4), v(0.0, 4.6, 6.4), [0.55, 0.4]);
    let body = melt(melt(chest, shoulders, 0.8), arms, 0.25);
    let legs = melt(melt(thighs, kilt, 0.5), melt(shins, feet, 0.5), 0.5);
    let king = body.min(legs).min(hands).min(queen);
    let neck = limb(p, v(0.0, 13.0, 2.0), v(0.0, 14.4, 2.1), [1.1, 0.95]);
    let top = p - v(0.0, 14.2, 2.0);
    king.min(throne.min(rest).min(plinth))
        .min(melt(neck, head(top), 0.2))
        .min(crown(top, true))
}

/// What the ancient earthquake left of the second colossus: the throne and the legs.
fn broken(p: Vec3) -> f32 {
    let jagged = 0.7 * (1.3 * p.x).sin() + 0.4 * (2.1 * p.z + p.x).sin();
    enthroned(p).max(p.y - 8.9 - jagged)
}

/// What fell of it: the head and the shoulders.
fn fallen(p: Vec3) -> f32 {
    let jagged = 0.5 * (1.7 * p.x).sin() + 0.4 * (2.3 * p.z).sin();
    enthroned(p).max(11.3 + jagged - p.y)
}

/// The king as Osiris, his arms crossed over the crook and the flail.
fn osiris(p: Vec3, double: bool) -> f32 {
    let q = both(p);
    let plinth = slab(p, v(-0.95, 0.0, 0.0), v(0.95, 0.5, 1.65), 0.05);
    let back = slab(p, v(-0.75, 0.0, -0.1), v(0.75, 7.2, 0.3), 0.05);
    let legs = limb(q, v(0.36, 0.7, 0.75), v(0.42, 4.0, 0.6), [0.32, 0.5]);
    let feet = egg(q, v(0.36, 0.66, 1.1), v(0.3, 0.24, 0.55));
    let kilt = melt(
        egg(p, v(0.0, 4.2, 0.6), v(0.98, 1.2, 0.66)),
        slab(p, v(-0.35, 3.0, 0.7), v(0.35, 4.7, 1.25), 0.15),
        0.2,
    );
    let torso = melt(
        egg(p, v(0.0, 6.1, 0.55), v(1.0, 1.05, 0.6)),
        egg(p, v(0.0, 5.0, 0.55), v(0.75, 0.9, 0.55)),
        0.4,
    );
    let shoulders = limb(p, v(-0.95, 6.7, 0.5), v(0.95, 6.7, 0.5), [0.36, 0.36]);
    let upper = limb(q, v(1.12, 6.6, 0.5), v(1.08, 5.45, 0.75), [0.34, 0.28]);
    let crossed = |side: f32| {
        let (elbow, fist) = (v(1.05 * side, 5.45, 0.8), v(-0.45 * side, 6.25, 1.25));
        limb(p, elbow, fist, [0.27, 0.24])
    };
    let sceptres = limb(q, v(0.5, 6.0, 1.4), v(0.85, 7.2, 0.95), [0.1, 0.1]);
    let arms = upper.min(crossed(1.0)).min(crossed(-1.0));
    let body = melt(melt(torso, shoulders, 0.3), kilt, 0.15);
    // The head at 0.42 of the colossi's.
    let k = 0.42;
    let top = (p - v(0.0, 7.25, 0.45)) / k;
    let neck = limb(p, v(0.0, 6.8, 0.5), v(0.0, 7.4, 0.5), [0.42, 0.36]);
    melt(legs, feet, 0.15)
        .min(melt(body, arms, 0.08))
        .min(sceptres)
        .min(plinth.min(back))
        .min(neck)
        .min(k * head(top))
        .min(k * crown(top, double))
}

/// One of the king's statues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Statue {
    /// A colossus on its throne, whole or broken at the waist.
    Enthroned,
    Broken,
    /// The broken one's head and shoulders.
    Fallen,
    /// Against a pillar, in the white crown or the double one.
    White,
    Double,
}

impl Statue {
    fn seated(self) -> bool {
        !matches!(self, Statue::White | Statue::Double)
    }

    /// Its two carvings, of the body in cells `cell` metres wide and of the head in finer ones.
    fn carved(self, cell: f32) -> [Carving; 2] {
        let throne = [v(-4.0, -0.3, -0.4), v(4.0, 20.6, 10.4)];
        let pillar = [v(-1.8, -0.2, -0.3), v(1.8, 10.2, 2.2)];
        let fine = if self.seated() { 0.5 } else { 0.38 };
        // The neck, which each carving closes just past.
        let cut = |shape: &dyn Fn(Vec3) -> f32, [lo, hi]: [Vec3; 2], neck: f32| {
            [
                surface(
                    |p| shape(p).max(p.y - neck - cell),
                    lo,
                    hi.with_y(neck + 2.0 * cell),
                    cell,
                ),
                surface(
                    |p| shape(p).max(neck - p.y),
                    lo.with_y(neck - cell),
                    hi,
                    fine * cell,
                ),
            ]
        };
        match self {
            Statue::Enthroned => cut(&enthroned, throne, 13.4),
            Statue::Broken => cut(&broken, throne, 7.0),
            Statue::Fallen => cut(&fallen, throne, 13.4),
            Statue::White => cut(&|p| osiris(p, false), pillar, 6.8),
            Statue::Double => cut(&|p| osiris(p, true), pillar, 6.8),
        }
    }

    fn kept(self, lod: Lod) -> &'static [Carving; 2] {
        static KEPT: [[OnceLock<[Carving; 2]>; 5]; 2] =
            [const { [const { OnceLock::new() }; 5] }; 2];
        let cell = match (lod, self.seated()) {
            (Lod::Full, true) => 0.48,
            (Lod::Full, false) => 0.26,
            (_, true) => 0.9,
            (_, false) => 0.45,
        };
        KEPT[usize::from(lod != Lod::Full)][self as usize].get_or_init(|| self.carved(cell))
    }

    /// Put it, `scale` times its size, with the foot of its back at `at`, its head toward `up`
    /// and its face toward `front`.
    pub(super) fn place(
        self,
        m: &mut Model,
        colour: [u8; 3],
        at: Vec3,
        [up, front]: [Vec3; 2],
        scale: f32,
        lod: Lod,
    ) {
        let side = up.cross(front);
        let place = |p: Vec3| at + (side * p.x + up * p.y + front * p.z) * scale;
        for c in self.kept(lod) {
            let points: Vec<Vec3> = c.points.iter().copied().map(place).collect();
            m.smooth_part(colour).add(&points, &c.triangles);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::volume;

    #[test]
    fn the_kings_statues_are_closed_and_of_their_heights() {
        for (statue, tall) in [
            (Statue::Enthroned, 19.75),
            (Statue::White, 9.6),
            (Statue::Double, 9.6),
            (Statue::Broken, 9.6),
            (Statue::Fallen, 19.75),
        ] {
            let mut m = Model::default();
            let up = [Vec3::Y, Vec3::Z];
            statue.place(&mut m, [9, 9, 9], Vec3::ZERO, up, 1.0, Lod::Mid);
            assert!(volume(&m) > 5.0, "{statue:?}");
            let top = m.triangles().flatten().map(|p| p.y).fold(0.0, f32::max);
            assert!((top - tall).abs() < 0.6, "{statue:?} {top}");
        }
    }
}
