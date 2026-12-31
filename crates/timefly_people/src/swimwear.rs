//! What people wear to swim, and the bare skin around it.
use bevy_math::prelude::*;

use super::figure::{Bone, Clothes, LEG_M, bone, leg_bone};
use super::paint::{Layers, Rgb, Surface, mix};
use super::shape::{Torso, ball, cord};

/// How a swimsuit is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cut {
    /// From the chest to the hips, on two straps.
    OnePiece,
    /// The same down over the top of the legs, as before the 1960s.
    Skirted,
    Bikini,
    Briefs,
    /// Short trunks up to the navel, as men wore into the 1960s.
    HighTrunks,
    Trunks,
    /// Down to the knee.
    BoardShorts,
}

/// A swimsuit in its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Swimsuit {
    pub cut: Cut,
    pub cloth: Rgb,
    /// Its straps' and waistband's.
    pub trim: Rgb,
    /// The bands across a one-piece, if it has any.
    pub stripes: Option<Rgb>,
}

/// How much stouter (m) than the body a suit is.
const CLOTH_M: f32 = 0.005;

impl Swimsuit {
    pub fn new(cut: Cut, cloth: Rgb) -> Self {
        Swimsuit {
            cut,
            cloth,
            trim: mix(cloth, [16, 16, 24], 0.3),
            stripes: None,
        }
    }

    /// The parts of the trunk's height that it covers, from the hips (0) up.
    pub fn covers(&self) -> &'static [[f32; 2]] {
        match self.cut {
            Cut::OnePiece | Cut::Skirted => &[[0.0, 0.8]],
            Cut::Bikini => &[[0.0, 0.13], [0.52, 0.76]],
            Cut::Briefs => &[[0.0, 0.13]],
            Cut::HighTrunks => &[[0.0, 0.3]],
            Cut::Trunks | Cut::BoardShorts => &[[0.0, 0.15]],
        }
    }

    /// How much of a leg it covers.
    pub fn legs(&self) -> f32 {
        match self.cut {
            Cut::OnePiece | Cut::Bikini | Cut::Briefs => 0.05,
            Cut::Skirted | Cut::HighTrunks => 0.16,
            Cut::Trunks => 0.28,
            Cut::BoardShorts => 0.42,
        }
    }

    fn has_straps(&self) -> bool {
        matches!(self.cut, Cut::OnePiece | Cut::Skirted | Cut::Bikini)
    }

    /// As much of it as arms and legs need to know.
    fn clothes(&self) -> Clothes {
        Clothes {
            sleeves: 0.0,
            legs: self.legs(),
            ..Clothes::new(self.cloth, self.cloth, self.cloth)
        }
    }

    /// The trunk of someone who wears it.
    pub fn trunk(&self, l: &mut Layers, torso: &Torso, skin: Rgb) {
        let mut bare_from = 0.0;
        for &[low, high] in self.covers() {
            // The skin goes on a little way under the cloth.
            if low > 0.0 {
                torso.draw(bare(l, skin), [bare_from, low + 0.015], 0.0);
            }
            bare_from = high - 0.015;
            self.cloth(l, torso, [low, high]);
        }
        torso.draw(bare(l, skin), [bare_from, 1.0], 0.0);
        let &[_, waist] = &self.covers()[0];
        if self.has_straps() {
            self.straps(l, torso);
        } else {
            torso.draw(
                l.of(self.trim),
                [waist - 0.035, waist + 0.005],
                CLOTH_M + 0.004,
            );
        }
    }

    /// The cloth between two shares of the trunk's height, in its bands if it has any.
    fn cloth(&self, l: &mut Layers, torso: &Torso, [low, high]: [f32; 2]) {
        let Some(second) = self.stripes else {
            return torso.draw(l.of(self.cloth), [low, high], CLOTH_M);
        };
        let bands = ((high - low) / 0.1).ceil();
        for k in 0..bands as usize {
            let at = |k: usize| low + (high - low) * k as f32 / bands;
            let colour = [self.cloth, second][k % 2];
            torso.draw(l.of(colour), [at(k), at(k + 1)], CLOTH_M);
        }
    }

    /// Two straps over the shoulders, from the top ahead to the top behind.
    fn straps(&self, l: &mut Layers, torso: &Torso) {
        let top = self.covers().last().map_or(1.0, |part| part[1]) - 0.02;
        let thick = 0.05 * torso.neck.distance(torso.hips).min(0.26);
        for side in [-1.0, 1.0] {
            // How far round from the front, or from the back, it goes up.
            let round = |back: bool| if back { 0.5 - 0.1 * side } else { 0.1 * side };
            let up = [top, 0.86, 0.91, 0.95];
            let ahead = up.map(|share| torso.on(share, round(false)));
            let behind = up.map(|share| torso.on(share, round(true)));
            let path: Vec<(Vec3, f32)> = ahead
                .into_iter()
                .chain(behind.into_iter().rev())
                .map(|at| (at, thick))
                .collect();
            cord(l.of(self.trim), &path, 6);
        }
    }

    /// Half a bare arm, as [`bone`] is.
    pub fn arm(&self, l: &mut Layers, which: Bone, size: f32, skin: Rgb) {
        bone(l, which, size, (&self.clothes(), skin));
    }

    /// Half a leg in it, as [`leg_bone`] is.
    pub fn leg(&self, l: &mut Layers, which: Bone, size: f32, skin: Rgb) {
        leg_bone(l, which, size, (&self.clothes(), skin));
    }
}

fn bare(l: &mut Layers, skin: Rgb) -> &mut timefly_geom::Builder {
    l.on(Surface::Skin, skin)
}

/// How far (m) the sole of a bare foot is under the ankle.
pub const SOLE_M: f32 = 0.066;
/// How high (m) someone's hips are who stands with straight legs.
pub const HIPS_M: f32 = LEG_M + SOLE_M - 0.01;

/// A bare foot about the ankle, its toes along `+x`, its sole down.
pub fn bare_foot(l: &mut Layers, size: f32, skin: Rgb) {
    let l = bare(l, skin);
    let mut part = |at: [f32; 3], radii: [f32; 3], grid| {
        ball(l, Vec3::from(at) * size, Vec3::from(radii) * size, grid);
    };
    part([-0.004, -0.018, 0.0], [0.05, 0.048, 0.046], [5, 8]);
    part([0.062, -0.036, 0.0], [0.098, 0.03, 0.047], [6, 10]);
    for (k, r) in [0.019, 0.015, 0.014, 0.013].into_iter().enumerate() {
        let z = -0.028 + 0.0195 * k as f32;
        part(
            [0.15 - 0.007 * k as f32, -0.043, z],
            [1.3 * r, r, r],
            [4, 6],
        );
    }
}
