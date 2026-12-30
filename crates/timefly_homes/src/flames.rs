//! The flames of the fires indoors: tongues that the game moves, as those of a camp's fire do
//! ([`crate::people::campfire`]), or that stand still where a room is only seen through a pane.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;

use crate::patch::{Patch, Stand, Surface, Tint, mix, turned};
use crate::people::campfire::{FOLLOWS, LEAPS, flicker, phase, tongue};
use crate::stock::FLAME;
use crate::style::Dice;

/// How the light of a fire flickers, for the room round it: a sum of waves, each as how many turns
/// it makes in a second, where in its turn it is at first, and how far from the mean it goes.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glow {
    pub waves: [[f32; 3]; LEAPS.len()],
    /// The light's colour, whose red is 1.
    pub colour: Tint,
}

/// The light of the fire whose tallest flame is `flame`.
pub fn glow(flame: &Flame) -> Glow {
    Glow {
        waves: LEAPS.map(|[every, far]| [1.0 / every, phase(flame.kind), FOLLOWS * far]),
        colour: FLAME,
    }
}

/// Which way each kind of tongue leans, in its own breadths.
const LEANS: [Vec2; 4] = [
    Vec2::new(0.1, 0.0),
    Vec2::new(-0.8, 0.3),
    Vec2::new(0.7, 0.4),
    Vec2::new(0.2, -0.9),
];

/// A tongue of flame over the logs.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Flame {
    pub foot: Vec3,
    /// Half its breadth and its height (m).
    pub size: Vec2,
    /// Which of [`tongues`] it is, less a multiple of how many those are; no two of a fire's
    /// flicker alike.
    pub kind: usize,
}

/// The tongues that flames are drawn as, each half a unit's double broad and a unit high.
pub fn tongues() -> [Mesh; LEANS.len()] {
    LEANS.map(|lean| tongue([1.0, 1.0], lean))
}

/// How far each flame stands from the middle of its fire, in the fire's own size, and its height.
const LAID: [([f32; 2], f32); 5] = [
    ([0.0, 0.0], 0.46),
    ([-0.42, -0.1], 0.32),
    ([0.4, 0.2], 0.28),
    ([0.12, -0.4], 0.24),
    ([-0.12, 0.45], 0.2),
];

impl Flame {
    /// Those of a fire `r` across whose logs lie at `at`.
    pub(crate) fn laid(at: Vec3, r: f32, dice: &mut Dice) -> impl Iterator<Item = Flame> {
        let first = dice.pick(&[0, 1, 2, 3]) * LAID.len();
        let sizes = LAID.map(|_| dice.between(0.88, 1.12));
        LAID.into_iter()
            .zip(sizes)
            .enumerate()
            .map(move |(k, (([x, z], h), size))| Flame {
                foot: at + Vec3::new(x * r, 0.06, z * r),
                size: Vec2::new(0.3 * r, h * (0.6 + r)) * size,
                kind: first + k,
            })
    }

    /// It in the room whose furniture stands at `stand`.
    pub(crate) fn placed(&self, stand: &Stand) -> Flame {
        Flame {
            foot: stand.place(self.foot),
            ..*self
        }
    }

    /// The tongue it is drawn as.
    pub fn tongue(&self) -> usize {
        self.kind % LEANS.len()
    }

    /// How many times its tongue's size it is `t` seconds in.
    pub fn scale(&self, t: f32) -> Vec3 {
        Vec3::new(self.size.x, self.size.y, self.size.x) * flicker(self.kind, t)
    }

    /// It as patches that don't move.
    pub(crate) fn still(&self) -> Vec<Patch> {
        let hot: Tint = mix([2.6, 0.55, 0.08], [3.2, 1.5, 0.35], 1.0 - self.size.y);
        let (wide, high) = (self.size.x, self.size.y);
        let profile = [[wide * 0.6, 0.0], [wide, high * 0.3], [0.0, high]];
        let mut out = Vec::new();
        turned(Surface::Plain, hot, self.foot, &profile, 5, &mut out);
        for p in &mut out {
            p.glows = true;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fire_burns_over_its_logs_and_never_goes_out() {
        let (at, r) = (Vec3::new(1.0, 0.5, -2.0), 0.2);
        let fire: Vec<Flame> = Flame::laid(at, r, &mut Dice::new(7)).collect();
        assert_eq!(fire.len(), LAID.len());
        for f in &fire {
            let off = f.foot - at;
            assert!(Vec2::new(off.x, off.z).length() < 0.5 * r && off.y > 0.0);
            for k in 0..200 {
                let s = f.scale(k as f32 * 0.13);
                assert!(s.y > 0.5 * f.size.y && s.y < 1.5 * f.size.y, "{s}");
                assert!(s.x > 0.0 && s.x == s.z);
            }
            assert!(f.still().iter().all(|p| p.glows));
        }
        let mut kinds: Vec<usize> = fire.iter().map(|f| f.kind).collect();
        kinds.dedup();
        assert_eq!(kinds.len(), LAID.len(), "each flickers its own way");
        assert!((fire[0].scale(0.0) - fire[0].scale(0.3)).length() > 1e-3);
    }

    #[test]
    fn a_fires_light_rises_and_falls_with_its_tallest_flame() {
        let fire = Flame::laid(Vec3::ZERO, 0.2, &mut Dice::new(3)).collect::<Vec<_>>();
        let tallest = fire.iter().max_by(|a, b| a.size.y.total_cmp(&b.size.y));
        assert_eq!(tallest, fire.first());
        let glow = glow(&fire[0]);
        let light = |t: f32| {
            let of = |[turns, first, far]: [f32; 3]| {
                far * (std::f32::consts::TAU * (t * turns + first)).sin()
            };
            glow.waves.map(of).iter().sum::<f32>()
        };
        for t in (0..500).map(|k| k as f32 * 0.037) {
            let leap = fire[0].scale(t).y / fire[0].size.y - 1.0;
            assert!((light(t) - 0.5 * leap).abs() < 1e-3, "{t}: {leap}");
        }
        // No strong flashes, of which more than three a second are unpleasant.
        assert!(glow.waves.iter().all(|w| w[0] < 3.0 || w[2] <= 0.05));
    }

    #[test]
    fn a_tongue_is_two_broad_and_one_high() {
        for mesh in tongues() {
            let bevy_mesh::VertexAttributeValues::Float32x3(at) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
            else {
                panic!("positions");
            };
            let top = at.iter().map(|p| p[1]).fold(0.0, f32::max);
            assert!((top - 1.0).abs() < 1e-4, "{top}");
            assert!(at.iter().all(|p| p[1] >= 0.0 && p[0].abs() < 2.0));
        }
    }
}
