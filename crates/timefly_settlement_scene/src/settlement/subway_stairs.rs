//! The streets' openings over the subway stairs ([`timefly_core::transport::subway`]): a hole in
//! every road and sidewalk mesh over each, and nothing standing in the way of people going down.
//! The ground under them is opened by `crate::railways`, and the stairs are `crate::subway`'s.

use std::borrow::Cow;

use bevy::math::{DVec2, Vec2, Vec3};
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::subway::{Opening, openings};
use timefly_geom::Hole;
use timefly_settlement::street_detail::Piece;
use timefly_settlement::survey::CHUNK_M;

use crate::terrain::TerrainScene;

/// The stairs in and beside one chunk of the streets.
#[derive(Default)]
pub(super) struct Stairs {
    openings: Vec<Opening>,
    holes: Vec<Hole>,
}

impl Stairs {
    /// Those of the chunk whose corner is `corner`, for meshes built about `origin`.
    pub fn of_chunk(scene: Option<&TerrainScene>, corner: DVec2, origin: DVec2) -> Self {
        /// What a chunk's own pieces may reach past it (m).
        const PAST_M: f64 = 60.0;
        /// How far under and over the ground (m) the street is opened: its paving, not a viaduct
        /// over it.
        const UNDER_M: f32 = 1.5;
        const OVER_M: f32 = 2.0;
        let Some(scene) = scene else {
            return Self::default();
        };
        let spec = &scene.grid.spec;
        let reach = CHUNK_M * std::f64::consts::FRAC_1_SQRT_2 + PAST_M;
        let middle = corner + CHUNK_M / 2.0;
        let openings = openings(&spec.frame().basis(), spec.snapshot.year(), middle, reach);
        let hole = |o: &Opening| {
            let ground = drawn_ground_m(&scene.grid, &scene.settings, o.top.x, o.top.y, 0);
            let ([a, b], half) = o.cut();
            let side = o.along.perp() * half;
            Hole {
                corners: [a - side, b - side, b + side, a + side]
                    .map(|p| -> Vec2 { (p - origin).as_vec2() }),
                low: ground - UNDER_M,
                high: ground + OVER_M,
            }
        };
        Self {
            holes: openings.iter().map(hole).collect(),
            openings,
        }
    }

    pub fn holes(&self) -> &[Hole] {
        &self.holes
    }

    /// `pieces` without those that stand in the way of a stair.
    pub fn clear<'a>(&self, pieces: &'a [Piece]) -> Cow<'a, [Piece]> {
        if self.openings.is_empty() {
            return pieces.into();
        }
        let clear = |p: &&Piece| !self.blocked_by(p);
        pieces.iter().filter(clear).cloned().collect()
    }

    /// Whether `piece` stands in the way of a stair. What lies flat on the street is cut instead.
    fn blocked_by(&self, piece: &Piece) -> bool {
        let flat = |p: Vec3| DVec2::new(p.x.into(), p.z.into());
        let near = |p: DVec2, margin: f64| self.openings.iter().any(|o| o.in_the_way(p, margin));
        match piece {
            // It is long: a point every half metre or so.
            Piece::BikeRack { ends, kind } => {
                let [a, b] = ends.map(flat);
                let steps = (a.distance(b) / 0.5).ceil().max(1.0) as usize;
                let on = |i: usize| a.lerp(b, i as f64 / steps as f64);
                (0..=steps).any(|i| near(on(i), kind.lay.depth_m() * 0.5))
            }
            Piece::Signal { .. }
            | Piece::BusStop { .. }
            | Piece::StreetLamp { .. }
            | Piece::UtilityPole { .. }
            | Piece::SewerLid { .. }
            | Piece::StreetBin(_)
            | Piece::StreetSign(_) => near(flat(piece.anchor()), 0.2),
            Piece::Mailbox(_) => near(flat(piece.anchor()), 0.3),
            // Every kind is named, so that a new one has to be thought about here. These are cut
            // open, hang overhead, belong to a house, or are laid clear of the stairs.
            Piece::Slab { .. }
            | Piece::Paint { .. }
            | Piece::CurbRamp { .. }
            | Piece::Bumpout { .. }
            | Piece::Wire { .. }
            | Piece::Shopfront { .. }
            | Piece::HighwaySign(_)
            | Piece::Canopy(_)
            | Piece::StreetTree(_)
            | Piece::Flag { .. }
            | Piece::Fence { .. }
            | Piece::Trough { .. } => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::bike_racks::{Cycling, Lay, Rack};
    use timefly_core::settlement::city::mailboxes::{MailPaint, MailboxDesign};
    use timefly_core::settlement::city::street_bins::{Bin, BinPaint};
    use timefly_core::settlement::city::street_detail::Style;
    use timefly_settlement::street_detail::bike_racks::RackKind;
    use timefly_settlement::street_detail::mailboxes::Mailbox;
    use timefly_settlement::street_detail::signals;
    use timefly_settlement::street_detail::street_bins::StreetBin;

    #[test]
    fn what_stands_in_a_stairs_way_is_left_out() {
        let stair = Opening {
            top: DVec2::ZERO,
            along: DVec2::X,
        };
        let lid = |x: f32| Piece::SewerLid {
            at: Vec3::new(x, 0.0, 0.0),
            yaw: 0.0,
            grate: false,
        };
        let flag = Piece::Flag { at: Vec3::ZERO };
        let pieces = [lid(2.0), lid(-1.0), lid(-9.0), flag];
        assert_eq!(Stairs::default().clear(&pieces).len(), 4);
        let stairs = Stairs {
            openings: vec![stair],
            holes: vec![],
        };
        assert_eq!(stairs.clear(&pieces)[..], pieces[2..]);
    }

    /// A rack is left out though its middle is clear of the stair, and a bin or a mailbox like any post.
    #[test]
    fn racks_bins_and_mailboxes_keep_off_the_stairs() {
        let stairs = Stairs {
            openings: vec![Opening {
                top: DVec2::ZERO,
                along: DVec2::X,
            }],
            holes: vec![],
        };
        let rack = |x: f32| Piece::BikeRack {
            ends: [Vec3::new(x - 3.0, 0.0, 0.0), Vec3::new(x + 3.0, 0.0, 0.0)],
            kind: RackKind {
                rack: Rack::Staples,
                lay: Lay::Along,
                cycling: Cycling::Much,
                year: 2026,
                variant: 0,
            },
        };
        let long = -5.0;
        assert!(!stairs.openings[0].in_the_way(DVec2::new(long.into(), 0.0), 0.5));
        assert!(stairs.blocked_by(&rack(long)));
        assert!(!stairs.blocked_by(&rack(-12.0)));
        let bin = |x: f32| {
            Piece::StreetBin(StreetBin {
                at: Vec3::new(x, 0.0, 0.0),
                facing: 0.0,
                bin: Bin::Wire,
                paint: BinPaint::Green,
                recycling: false,
            })
        };
        assert!(stairs.blocked_by(&bin(1.0)) && !stairs.blocked_by(&bin(-9.0)));
        let mailbox = |x: f32| {
            Piece::Mailbox(Mailbox {
                at: Vec3::new(x, 0.0, 0.0),
                facing: 0.0,
                design: MailboxDesign::Barrel,
                paint: MailPaint::Blue,
            })
        };
        assert!(stairs.blocked_by(&mailbox(1.0)) && !stairs.blocked_by(&mailbox(-9.0)));
    }

    /// A signal in a stair's way goes with its lamps, which are drawn apart from its pole.
    #[test]
    fn no_signals_lamps_hang_over_a_stair() {
        let signal = |x: f32| Piece::Signal {
            at: Vec3::new(x, 0.0, 0.0),
            arm: 0.0,
            reach: 0.0,
            faces: vec![0.0],
            pedestrian: vec![],
            style: Style(2),
        };
        let stairs = Stairs {
            openings: vec![Opening {
                top: DVec2::ZERO,
                along: DVec2::X,
            }],
            holes: vec![],
        };
        let lamps = |pieces: &[Piece]| signals::lamps(pieces, DVec2::ZERO, |_, _| None).len();
        assert!(lamps(&[signal(1.0)]) > 0);
        assert_eq!(lamps(&stairs.clear(&[signal(1.0)])), 0);
        assert!(lamps(&stairs.clear(&[signal(-9.0)])) > 0);
    }
}
