//! Generic onshore and offshore oil & gas rig models (`timefly_core::landmarks::oil_rigs`).

use timefly_core::landmarks::params::modern::{OilRig, OilRigStyle};
use timefly_landmarks_kit::oil_rigs as kit;

use super::Seat;
use super::models::{Lod, Model};
use crate::prelude::*;

/// Builds the full model (static base + beam for `Lod::Far`, or static base alone when
/// `split_pumpjack_beam` is true so the shell can animate the walking beam independently).
pub fn oil_rig(p: &OilRig, seat: &Seat, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    let base_y = if p.style.offshore() {
        0.0
    } else {
        seat.ground
            .as_ref()
            .map_or(0.0, |g| g.at(0.0, 0.0) + super::EMBED_M as f32)
    };
    let at = Vec2::ZERO;
    match p.style {
        OilRigStyle::WoodenDerrick => {
            kit::wooden_derrick(&mut m, at, base_y, 20.0, true, lod);
        }
        OilRigStyle::Pumpjack => {
            kit::pumpjack_base(&mut m, at, base_y, p.size >= 2, lod);
            if lod == Lod::Far {
                let phase = (p.seed % 628) as f32 * 0.01;
                kit::pumpjack_beam_static(&mut m, at, base_y, 0.25 * phase.sin(), lod);
            }
        }
        OilRigStyle::LandRig => {
            kit::land_rig(&mut m, at, base_y, p.size, p.flare, lod);
        }
        OilRigStyle::OffshorePier => {
            kit::offshore_pier(&mut m, at, 5.0, 74.0, 3, lod);
        }
        OilRigStyle::OffshoreJacket => {
            kit::offshore_jacket(&mut m, at, p.size, p.flare, p.seed, lod);
        }
        OilRigStyle::OffshoreGravityBase => {
            kit::offshore_gbs(&mut m, at, p.size, p.flare, p.seed, lod);
        }
        OilRigStyle::OffshoreFloating => {
            kit::offshore_floating(&mut m, at, p.size, p.flare, p.seed, lod);
        }
    }
    m.batch_flat_parts();
    m.has_parts().then_some(m)
}

/// Returns the walking-beam pivot and animated beam mesh for `Pumpjack` rigs at `Lod::Full`/`Mid`.
pub fn pumpjack_motion_part(p: &OilRig, seat: &Seat, lod: Lod) -> Option<(Vec3, Model)> {
    if p.style != OilRigStyle::Pumpjack || lod == Lod::Far {
        return None;
    }
    let base_y = seat
        .ground
        .as_ref()
        .map_or(0.0, |g| g.at(0.0, 0.0) + super::EMBED_M as f32);
    let mut beam = kit::pumpjack_beam(lod);
    beam.batch_flat_parts();
    Some((Vec3::new(0.0, base_y + kit::PUMPJACK_PIVOT_Y, 0.0), beam))
}

#[cfg(test)]
#[path = "oil_rigs_tests.rs"]
mod tests;
