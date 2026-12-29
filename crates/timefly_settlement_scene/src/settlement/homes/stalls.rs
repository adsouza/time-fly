//! The shops without glass that stand on the walls of the settlements' own buildings: which
//! building each is on, and what its room is made from ([`timefly_homes::market`]).

use std::collections::BTreeMap;

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::settlement::city::shopfronts::shop;
use timefly_homes::cut::Side;
use timefly_homes::facade::pcg;
use timefly_homes::market::Front;
use timefly_homes::shop::Trade;
use timefly_settlement::reach::SITE_REACH_M;
use timefly_settlement::street_detail::{Piece, on_counter_m};
use timefly_settlement::tiles::PlacedBuilding;

use super::{Key, OPEN_M, Slot, Stand, away};
use crate::settlement::darks::{ShopKey, shop_key};
use crate::settlement::tiles::SettlementTiles;

/// How far (m) from a building's wall the middle of a front on it may be.
const OFF_M: f64 = 0.25;

/// An open shopfront on the street, in the region.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stall {
    pub key: ShopKey,
    pub at: Vec3,
    facing: f32,
    width: f32,
    height: f32,
    trade: Trade,
    laid_m: f32,
}

impl Stall {
    pub(super) fn of(piece: &Piece) -> Option<Self> {
        let Piece::Shopfront {
            at,
            facing,
            width,
            height,
            shop_id,
            era,
            ..
        } = *piece
        else {
            return None;
        };
        era.is_open().then(|| Self {
            key: shop_key(at, shop_id),
            at,
            facing,
            width,
            height,
            trade: Trade::of(shop(shop_id).prop).unwrap_or(Trade::Grocer),
            laid_m: on_counter_m(shop(shop_id).prop),
        })
    }

    /// It as a front on the `side` of a building at `stand`.
    fn front(&self, stand: &Stand, side: Side) -> Front {
        let [x, y, z] = self.key.0.map(|v| v as u32);
        Front {
            at: stand.own(self.at.as_dvec3()),
            side,
            width: self.width,
            height: self.height,
            trade: self.trade,
            laid_m: self.laid_m,
            seed: pcg(pcg(pcg(x) ^ y) ^ z),
        }
    }

    /// The side of a building at `stand` that it faces as.
    fn side(&self, stand: &Stand) -> Option<Side> {
        let out = Quat::from_rotation_y(self.facing) * Vec3::X;
        let out = stand.turn().inverse().as_quat() * out;
        Side::ALL.into_iter().find(|s| s.normal().dot(out) > 0.998)
    }

    /// Whether it is on a wall of the mapped building of this outer `ring`.
    fn on_ring(&self, ring: &[DVec2]) -> bool {
        let p = self.at.as_dvec3().xz();
        (0..ring.len()).any(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let along = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, along)) < OFF_M
        })
    }

    /// It on the wall of a building at `stand` of half the size `half`, if it is on one.
    pub(super) fn on(&self, stand: &Stand, half: Vec2) -> Option<Front> {
        let front = self.front(stand, self.side(stand)?);
        let side = front.side;
        let (place, far) = side.place(front.at);
        let size = Vec3::new(half.x, 0.0, half.y);
        let wall = side.normal().abs().dot(size);
        let along = size.x + size.z - wall;
        let on = f64::from((far - wall).abs()) < OFF_M
            && place.x.abs() + self.width / 2.0 < along + 0.05;
        on.then_some(front)
    }
}

/// The axes of a mapped building about `mid` at `foot_m` that most of its `stalls` stand along,
/// and those that do. One that a neighbour in the `way` stands behind is left out.
pub(super) fn along(
    stalls: &[Stall],
    (mid, foot_m): (DVec2, f32),
    way: impl Fn(DVec3) -> bool,
) -> Option<(Stand, Vec<(ShopKey, Front)>)> {
    /// Where (m) behind a front and over the pavement a neighbour would be in the way.
    const BEHIND: Vec3 = Vec3::new(-1.6, 1.3, 0.0);
    let clear = |s: &&Stall| {
        let into = Quat::from_rotation_y(s.facing) * BEHIND;
        !way(s.at.as_dvec3() + into.as_dvec3())
    };
    let clear: Vec<&Stall> = stalls.iter().filter(clear).collect();
    let row = |first: &&Stall| {
        let stand = Stand {
            foot: DVec3::new(mid.x, f64::from(foot_m), mid.y),
            yaw: f64::from(first.facing),
        };
        let fronts = clear.iter().filter_map(|s| {
            let side = s.side(&stand)?;
            Some((s.key, s.front(&stand, side)))
        });
        (stand, fronts.collect::<Vec<_>>())
    };
    clear.iter().map(row).max_by_key(|(_, row)| row.len())
}

/// The buildings within reach of the fly that have open shops, and how far (m) each is.
pub(super) fn near(tiles: &SettlementTiles, fly: DVec3) -> BTreeMap<Key, (f64, Vec<Stall>)> {
    let stalls: Vec<Stall> = tiles
        .street_near(fly.xz(), 2.0 * OPEN_M)
        .filter_map(Stall::of)
        .filter(|s| s.at.as_dvec3().distance(fly) < 2.0 * OPEN_M)
        .collect();
    let mut found = BTreeMap::new();
    if stalls.is_empty() {
        return found;
    }
    let reach = OPEN_M + SITE_REACH_M;
    let shown = (tiles.shown.iter()).filter(|(key, _)| key.distance_m(fly.xz()) < reach);
    for (key, tile) in shown {
        for (k, b) in tile.layout.buildings.iter().enumerate() {
            let own = of(b, &stalls, fly);
            if !own.is_empty() {
                found.insert((*key, Slot::Built(k)), (away(b, fly), own));
            }
        }
        for (cell, k, solid, away) in super::mapped::round(tile, fly) {
            let Some(ring) = solid.rings().first().filter(|_| solid.has_street_front()) else {
                continue;
            };
            let on = |s: &&Stall| s.on_ring(ring);
            let own: Vec<Stall> = stalls.iter().filter(on).copied().collect();
            if !own.is_empty() {
                found.insert((*key, Slot::Mapped(cell, k)), (away, own));
            }
        }
    }
    found
}

/// Those of `stalls` on the walls of `b`, if it is near enough to open.
fn of(b: &PlacedBuilding, stalls: &[Stall], fly: DVec3) -> Vec<Stall> {
    if away(b, fly) > OPEN_M {
        return Vec::new();
    }
    let half = Vec2::from(b.building.footprint.half.map(|h| h as f32));
    let stand = Stand::of(b);
    let on = |s: &&Stall| s.on(&stand, half).is_some();
    stalls.iter().filter(on).copied().collect()
}
