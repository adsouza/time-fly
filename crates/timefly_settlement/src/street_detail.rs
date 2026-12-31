//! Street detail at close range ([`timefly_core::settlement::city::street_detail`]) on the
//! present-day streets of the street packs: sidewalks with their kerbs, cycle lanes and tracks,
//! marked crossings, traffic signals and bus stops.
//!
//! The roads' network ([`crate::roads::Network`]) lays the pieces into its tile's survey chunks
//! ([`Piece`]) as it draws each street: a street's sidewalks and cycle lanes along each of its
//! strips, cut back at a junction to the kerb of the street across ([`Arm`]), and the mapped
//! furniture of the tile ([`furnish`]), each piece on the street or junction nearest to where the
//! map puts it. The shell builds the pieces' meshes ([`model`]) only near the camera.
//!
//! Nothing here is drawn for private cars alone (Tony, 2026-12-18): no parking lanes, parked
//! cars or car parks.

use std::collections::HashMap;
use std::f64::consts::PI;

use crate::climbers::{self, WallClimber};
use crate::frontages::StreetFrontages;
use crate::paving;
use crate::prelude::*;
use crate::street_signs::canopies::{self, Canopy};
use crate::street_signs::{HighwaySign, StreetSign, faces};
use crate::street_trees::{self, StreetTree};
use bevy_math::DVec2;
use timefly_core::settlement::OrientedRect;
use timefly_core::settlement::city::cycle_colours::LaneColour;
use timefly_core::settlement::city::paving::Walk;
use timefly_core::settlement::city::sign_language::SignLanguage;
pub(crate) use timefly_core::settlement::city::street_detail::Mounting;
use timefly_core::settlement::city::street_detail::{
    CYCLE_LANE_M, CYCLE_TRACK_M, Cycle, KERB_M, Kind, LampStyle, Markings, Placed, Sides, Sidewalk,
    Style, sidewalk_m,
};
use timefly_core::settlement::city::survey::MappedBlocks;
use timefly_core::settlement::troughs::{Holds, Make, Size};
use timefly_geom::Builder;
use timefly_geom::Hole;
use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};

pub(crate) mod bicycles;
pub mod bike_racks;
pub mod dumpsters;
mod generic;
pub mod hydrants;
pub mod link_kiosks;
pub mod mailboxes;
pub(crate) mod shop_props;
mod shopfronts;
pub mod signals;
pub mod street_bins;
mod transformers;
mod trough_model;
pub mod wire_birds;
pub(crate) use generic::hash_at;
pub use generic::{CrossingSpot, GenericSpec, collect_crossings, furnish_block, furnish_generic};
pub use shop_props::{on_counter_m, patio_spots};
pub use shopfronts::{
    ALCOVE_DARK, ShopWall, dark_of, front_opening, place_shopfronts, shopfront_signs_meshes,
};
pub use transformers::{transformer_logos, transformers};

/// A street's pieces are built within this distance (m) of the camera and dropped past
/// [`KEEP_M`]; they fade out over [`FADE_M`] before it.
pub const SPAWN_M: f64 = 520.0;
pub const KEEP_M: f64 = 600.0;
/// The fade is measured from the middle of a chunk's pieces, up to 283 m from any of them.
pub const FADE_M: std::ops::Range<f32> = 450.0..560.0;
/// The most chunks' pieces built in one frame (the nearest first).
pub const BUILT_PER_FRAME: usize = 2;

/// How far (m) a mapped piece may lie from the street or junction it belongs to.
const SIGNAL_REACH_M: f64 = 12.0;
const JUNCTION_REACH_M: f64 = 4.0;
const CROSSING_REACH_M: f64 = 6.0;
const STOP_REACH_M: f64 = 30.0;
/// A signalled junction's approach without a mapped crossing over it within this distance (m)
/// of its corner gets a plain marked crossing: people cross there on the signals.
const SIGNAL_CROSSING_M: f64 = 20.0;
/// A crossing's depth along the street (m) and a zebra's bars (m wide, m apart).
const CROSSING_DEPTH_M: f64 = 3.0;
const ZEBRA_BAR_M: f64 = 0.5;
const ZEBRA_GAP_M: f64 = 0.6;
const LINE_M: f64 = 0.3;
/// Paint's rise over the carriageway (m), enough to keep it off the road's strip.
pub(crate) const PAINT_RISE: f32 = 0.04;
/// The rise (m) of paint that can lie over a coloured cycle lane: the lane's line and symbols, and
/// crossings.
pub(crate) const MARK_RISE: f32 = PAINT_RISE + 0.02;
/// How far (m) a cycle lane's bicycle symbols lie apart.
const SYMBOL_EVERY_M: f64 = 40.0;

/// How far a pavement's back runs out for each metre it drops to the ground beyond, and the
/// least and most it runs (m).
const BACK_RUN: f32 = 3.0;
const BACK_RUN_M: std::ops::Range<f32> = 0.3..3.0;
/// A pavement this near (m) a canal's water ends in a wall: a slope hid the canal's bank, and met
/// its uneven ground in a ragged line (Suzhou in 1929, 2026-12-24).
const QUAY_REACH_M: f64 = 12.0;
/// How far (m) that wall goes on into the ground, which dips between the pavement's ends.
const QUAY_FOOT_M: f32 = 0.5;
/// How far (m) from a canal's water a made-up block's pavement stops: at the back of the canal's
/// own stone edge.
pub const CANAL_CLEAR_M: f64 = timefly_core::landmarks::marks::QUAY_EDGE_M;

const SIDEWALK: [u8; 3] = paving::CONCRETE;
const KERB: [u8; 3] = [150, 148, 143];
const TRACK: [u8; 3] = [92, 92, 90];
const RED_TRACK: [u8; 3] = [146, 74, 62];
const GREEN_TRACK: [u8; 3] = [64, 146, 84];
const BLUE_TRACK: [u8; 3] = [52, 118, 168];
/// The cycle tracks and lanes, asphalt whatever its colour.
pub const CYCLE_PAVING: [[u8; 3]; 4] = [TRACK, RED_TRACK, GREEN_TRACK, BLUE_TRACK];

/// The paint of cycle lanes of a `colour`.
pub(crate) fn lane_paint(colour: LaneColour) -> [u8; 3] {
    match colour {
        LaneColour::Red => RED_TRACK,
        LaneColour::Green => GREEN_TRACK,
        LaneColour::Blue => BLUE_TRACK,
    }
}

pub(crate) const PAINT: [u8; 3] = [228, 226, 218];
const POLE: [u8; 3] = [72, 76, 78];
const RED: [u8; 3] = [210, 40, 30];
const SHELTER_FRAME: [u8; 3] = [70, 74, 78];
const GLASS: [u8; 3] = [150, 176, 182];
const SIGN: [u8; 3] = [210, 214, 216];
const SIGN_FACE: [u8; 3] = [40, 90, 160];
const BENCH: [u8; 3] = [96, 74, 54];
/// A flagstick's height (m): the rules of golf ask at least 2.13.
const FLAG_M: f32 = 2.2;

/// One street detail piece, region-local.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Piece {
    /// A raised strip beside the carriageway (a sidewalk or a cycle track): its kerb's foot
    /// along the carriageway's edge `edge`, its top `rise` (m) above it there, its far side
    /// `outer` (top), its face dropping to the ground there by `back` (m): as a slope, or as a
    /// stone wall where it is a `quay`.
    Slab {
        edge: [Vec3; 2],
        rise: f32,
        outer: [Vec3; 2],
        back: f32,
        quay: bool,
        colour: [u8; 3],
    },
    /// Paint on the carriageway, its corners round the quad.
    Paint { corners: [Vec3; 4], colour: [u8; 3] },
    /// A traffic signal's pole: on the ground at `at`, its arm reaching `reach` m toward `arm`
    /// (radians, local yaw: 0 is +x, counter-clockwise seen from above toward −z), its heads
    /// facing `faces` (yaw each), in `style`.
    Signal {
        at: Vec3,
        arm: f32,
        reach: f32,
        faces: Vec<f32>,
        pedestrian: Vec<f32>,
        style: Style,
    },
    /// A bus stop facing the street at `facing` (yaw), its back to the buildings: a shelter
    /// (and a bench in it), or a pole and sign.
    BusStop {
        at: Vec3,
        facing: f32,
        shelter: bool,
        bench: bool,
    },
    /// A street lamp on the kerb side at `at`, facing the carriageway (`facing` yaw), its arm
    /// reaching `reach` m (`0.0` for post-top lanterns).
    StreetLamp {
        at: Vec3,
        facing: f32,
        reach: f32,
        style: LampStyle,
    },
    /// A telephone/utility pole standing at `at`, its crossarms aligned along `crossarm` (yaw).
    UtilityPole {
        at: Vec3,
        crossarm: f32,
        height: f32,
        concrete: bool,
    },
    /// An overhead sagged wire span from `a` to `b` with mid-span drop `sag` (m).
    Wire { a: Vec3, b: Vec3, sag: f32 },
    /// A cast-iron sewer manhole cover (`grate: false`) or kerb-side storm drain grate.
    SewerLid { at: Vec3, yaw: f32, grate: bool },
    /// A pedestrian curb ramp at a crossing or junction corner: `edge` at carriageway level,
    /// `lip` along the kerb line, `back` behind it on the sidewalk, optionally with tactile paving.
    CurbRamp {
        edge: [Vec3; 2],
        lip: [Vec3; 2],
        back: [Vec3; 2],
        tactile: bool,
    },
    /// A traffic-calming curb bumpout extending from kerb line `base` (at sidewalk top) out to
    /// carriageway edge `edge` with kerb height `rise` (m), optionally carrying a planter.
    Bumpout {
        edge: [Vec3; 2],
        base: [Vec3; 2],
        rise: f32,
        planter: bool,
    },
    /// A commercial ground-floor storefront with fascia signboard, display window, optional
    /// awning, region/era-aware pharmacy emblem, 3D exterior visual gag props, and optional
    /// sidewalk patio seating.
    Shopfront {
        at: Vec3,
        facing: f32,
        width: f32,
        height: f32,
        shop_id: u16,
        lang: Option<SignLanguage>,
        era: ShopEra,
        emblem: PharmacyEmblem,
        wire_to: Option<Vec3>,
        patio: bool,
    },
    /// A bicycle rack and the bicycles in it, its ends on the pavement at `ends`
    /// ([`bike_racks`]). The shell draws it from its kind's shared mesh, not in [`model`].
    BikeRack {
        ends: [Vec3; 2],
        kind: bike_racks::RackKind,
    },
    /// A litter or recycling bin at a corner ([`street_bins`]).
    StreetBin(street_bins::StreetBin),
    /// A mailbox at the kerb ([`mailboxes`]).
    Mailbox(mailboxes::Mailbox),
    /// A fire hydrant by the kerb ([`hydrants`]).
    Hydrant(hydrants::Hydrant),
    /// An open dumpster behind a building ([`dumpsters`]).
    Dumpster(dumpsters::Dumpster),
    /// A LinkNYC kiosk ([`link_kiosks`]).
    LinkKiosk(link_kiosks::LinkKiosk),
    /// Street names at a corner ([`crate::street_signs`]).
    StreetSign(StreetSign),
    /// A sign on a beam over a highway.
    HighwaySign(HighwaySign),
    /// An awning over a tall building's door.
    Canopy(Canopy),
    /// A tree in a railed bed, its railing drawn here and the tree with the region's plants
    /// ([`crate::street_trees`]).
    StreetTree(StreetTree),
    /// A rose or a bougainvillea up a house's wall ([`crate::climbers`]).
    Climber(WallClimber),
    /// A golf green's flag, standing in its hole at `at` ([`crate::golf`]).
    Flag { at: Vec3 },
    /// One bay of a paddock's fence ([`crate::paddocks`]): a post standing on the ground at
    /// `ends[0]` and the wires on to the next bay's, at `ends[1]`.
    Fence { ends: [Vec3; 2] },
    /// A trough ([`crate::troughs`]) standing on the ground at `at`, its long side turned by `yaw`,
    /// with the animals on its local `+z` side: each of `horses` stands there on its own ground,
    /// facing the trough, its head down in it.
    Trough {
        at: Vec3,
        yaw: f32,
        size: Size,
        make: Make,
        holds: Holds,
        horses: Vec<Vec3>,
    },
}

impl Piece {
    /// A point of the piece, which places it in a chunk.
    pub fn anchor(&self) -> Vec3 {
        match self {
            Piece::Slab { edge, .. }
            | Piece::CurbRamp { edge, .. }
            | Piece::Bumpout { edge, .. } => (edge[0] + edge[1]) * 0.5,
            Piece::Paint { corners, .. } => (corners[0] + corners[2]) * 0.5,
            Piece::Wire { a, b, .. } => (*a + *b) * 0.5,
            Piece::BikeRack { ends, .. } | Piece::Fence { ends } => (ends[0] + ends[1]) * 0.5,
            Piece::Signal { at, .. }
            | Piece::BusStop { at, .. }
            | Piece::StreetLamp { at, .. }
            | Piece::UtilityPole { at, .. }
            | Piece::SewerLid { at, .. }
            | Piece::Shopfront { at, .. }
            | Piece::Trough { at, .. }
            | Piece::Flag { at }
            | Piece::StreetBin(street_bins::StreetBin { at, .. })
            | Piece::Mailbox(mailboxes::Mailbox { at, .. })
            | Piece::Hydrant(hydrants::Hydrant { at, .. })
            | Piece::Dumpster(dumpsters::Dumpster { at, .. })
            | Piece::LinkKiosk(link_kiosks::LinkKiosk { at, .. })
            | Piece::StreetSign(StreetSign { at, .. })
            | Piece::HighwaySign(HighwaySign { at, .. })
            | Piece::Canopy(Canopy { at, .. })
            | Piece::StreetTree(StreetTree { at, .. })
            | Piece::Climber(WallClimber { at, .. }) => *at,
        }
    }
}

/// One street at a junction (or the street a node lies on): its direction away from the node,
/// its half width (m), whether traffic on it reaches the node (one-way away from it: no), and its
/// sidewalk's width on its left and right as seen leaving the node.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Arm {
    pub dir: DVec2,
    pub half: f64,
    pub inbound: bool,
}

/// A street's sides as drawn: each side's sidewalk width (m, 0 for none) and cycle lane, from
/// the way's left, then its right (as `Sides` reads them).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Kerbs {
    pub sidewalk_m: [f64; 2],
    /// Whether the map doesn't tell that a side's sidewalk is there, at the kerb: a divided
    /// street's middle has none.
    pub guessed: [bool; 2],
    /// Whether people walk along it: on its own sidewalks or on ones mapped as paths beside it.
    pub walked: bool,
    pub cycle: [Cycle; 2],
    /// Whether a cycleway beside it is mapped as a path of its own.
    pub cycle_path: bool,
    /// The colour its cycle lanes and tracks are surfaced in, where they are ([`Style::lanes`]),
    /// and the one that carries them across a side street, where there is one.
    pub surface: Option<[u8; 3]>,
    pub crossing: Option<[u8; 3]>,
    /// The paint of its sidewalks ([`paving::walk_paint`]).
    pub paving: [u8; 3],
}

/// The kerbs of a street `width` m wide tagged `sides` (by side: is it a city street
/// (`urban`)?), where traffic keeps left (`left_hand`).
pub fn kerbs(width: f64, sides: Sides, urban: bool, style: Style) -> Kerbs {
    let side = |left: bool| match sides.sidewalk(left) {
        Sidewalk::Yes => sidewalk_m(width, true).unwrap_or(0.0),
        Sidewalk::Unknown if urban => sidewalk_m(width, false).unwrap_or(0.0),
        _ => 0.0,
    };
    let cycle = |left: bool| match sides.cycle(left, style.left_hand()) {
        // A shared bus lane and a separately mapped cycleway draw nothing here.
        Cycle::BusLane | Cycle::Separate => Cycle::None,
        c => c,
    };
    Kerbs {
        sidewalk_m: [side(true), side(false)],
        guessed: [true, false].map(|left| sides.sidewalk(left) != Sidewalk::Yes),
        walked: [true, false]
            .into_iter()
            .any(|left| side(left) > 0.0 || sides.sidewalk(left) == Sidewalk::Separate),
        cycle: [cycle(true), cycle(false)],
        cycle_path: [true, false]
            .into_iter()
            .any(|left| sides.cycle(left, style.left_hand()) == Cycle::Separate),
        surface: style.lanes().map(lane_paint),
        crossing: style.lane_crossings().map(lane_paint),
        paving: SIDEWALK,
    }
}

impl Kerbs {
    /// These kerbs of a street `width` m wide tagged `sides`, their pavements laid with `walk`. In
    /// a pattern, a pavement mapped as a path of its own is drawn here as well, for it is laid from
    /// the kerb to the path, which has the same pattern.
    pub fn laid(mut self, walk: Walk, width: f64, sides: Sides) -> Self {
        self.paving = paving::walk_paint(walk);
        if walk != Walk::Concrete {
            for (k, left) in [true, false].into_iter().enumerate() {
                if sides.sidewalk(left) == Sidewalk::Separate {
                    self.sidewalk_m[k] = sidewalk_m(width, true).unwrap_or(0.0);
                }
            }
        }
        self
    }

    /// These kerbs on the left (0) or right (1) side alone.
    pub fn side(&self, k: usize) -> Self {
        let mut one = *self;
        one.sidewalk_m[1 - k] = 0.0;
        one.cycle[1 - k] = Cycle::None;
        one
    }

    /// How far (m) out from the carriageway's edge the wider side reaches.
    pub fn width_m(&self) -> f64 {
        let track = |c| {
            if c == Cycle::Track {
                CYCLE_TRACK_M
            } else {
                0.0
            }
        };
        (0..2)
            .map(|k| self.sidewalk_m[k] + track(self.cycle[k]))
            .fold(0.0, f64::max)
    }

    pub fn any(&self) -> bool {
        self.sidewalk_m.iter().any(|&w| w > 0.0) || self.cycle.iter().any(|&c| c != Cycle::None)
    }
}

/// How far (m) from the node a street `arm` cuts its kerbs back: to the kerb line of the widest
/// other street, met at its angle (at most three of its half widths). A street carrying straight
/// on (within 15°) doesn't cut it.
pub fn trim_m(arm: &Arm, others: &[Arm]) -> f64 {
    others
        .iter()
        .filter(|o| o.dir.perp_dot(arm.dir).abs() >= 0.26)
        .map(|o| {
            let sin = o.dir.perp_dot(arm.dir).abs().max(0.33);
            o.half / sin
        })
        .fold(0.0, f64::max)
}

/// The ground under `p` and the carriageway's top there, which the pieces sit on.
pub trait Ground {
    fn ground(&self, p: DVec2) -> f32;
    /// The carriageway's top at `p` (the drawn road's rise over the ground).
    fn road(&self, p: DVec2) -> f32 {
        self.ground(p) + 0.23
    }
    /// [`Self::road`] and [`Self::ground`] at `p`, from one terrain sample where they share it.
    fn road_and_ground(&self, p: DVec2) -> (f32, f32) {
        (self.road(p), self.ground(p))
    }
    /// Whether a canal's water lies within `reach_m` of `p`.
    fn canal_within(&self, _p: DVec2, _reach_m: f64) -> bool {
        false
    }
    /// Whether an outdoor escalator stands at `p`.
    fn escalator_at(&self, _p: DVec2) -> bool {
        false
    }
}

pub(crate) fn v3(p: DVec2, y: f32) -> Vec3 {
    Vec3::new(p.x as f32, y, p.y as f32)
}

/// Lays the kerbs of one strip `u`–`v` of a street running along `axis` (unit), `half` m to its
/// carriageway's edge, its left and right normals at `u` and `v` (`normals[k]` points to the
/// way's right).
pub fn lay_strip(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (u, v): (DVec2, DVec2),
    normals: [DVec2; 2],
    half: f64,
    kerbs: &Kerbs,
    (symbol_from, symbol_to): (f64, f64),
) {
    for (k, sign) in [(0, -1.0), (1, 1.0)] {
        let nu = normals[0] * sign;
        let nv = normals[1] * sign;
        let edge = [u + nu * half, v + nv * half];
        let road = edge.map(|p| ground.road(p));
        let mut out = 0.0;
        match kerbs.cycle[k] {
            Cycle::Lane => {
                // A line 1.5 m in from the kerb, the lane between it and the kerb; coloured
                // where lanes are surfaced (red, green).
                let inner = [
                    u + nu * (half - CYCLE_LANE_M),
                    v + nv * (half - CYCLE_LANE_M),
                ];
                if let Some(colour) = kerbs.surface {
                    pieces.push(paint_quad(
                        ground,
                        [inner[0], inner[1], edge[1], edge[0]],
                        colour,
                    ));
                }
                let line = [
                    inner[0] + nu * LINE_M * 0.5,
                    inner[1] + nv * LINE_M * 0.5,
                    inner[1] - nv * LINE_M * 0.5,
                    inner[0] - nu * LINE_M * 0.5,
                ];
                pieces.push(paint_at(ground, line, PAINT, MARK_RISE));
                symbols(
                    pieces,
                    ground,
                    (u, v),
                    nu,
                    (half - CYCLE_LANE_M * 0.5, MARK_RISE),
                    (symbol_from, symbol_to),
                );
            }
            Cycle::SharedLane => {
                symbols(
                    pieces,
                    ground,
                    (u, v),
                    nu,
                    (half - 1.2, MARK_RISE),
                    (symbol_from, symbol_to),
                );
            }
            Cycle::Track => {
                let outer = [edge[0] + nu * CYCLE_TRACK_M, edge[1] + nv * CYCLE_TRACK_M];
                let top = [0, 1].map(|i| (road[i] + 0.08).max(ground.road(outer[i]) + 0.02));
                pieces.push(Piece::Slab {
                    edge: [v3(edge[0], road[0]), v3(edge[1], road[1])],
                    rise: 0.08,
                    outer: [v3(outer[0], top[0]), v3(outer[1], top[1])],
                    back: 0.0,
                    quay: false,
                    colour: kerbs.surface.unwrap_or(TRACK),
                });
                out = CYCLE_TRACK_M;
            }
            _ => {}
        }
        let w = kerbs.sidewalk_m[k];
        if w <= 0.0 {
            continue;
        }
        let inner = [edge[0] + nu * out, edge[1] + nv * out];
        // The carriageway's edge is the sidewalk's foot unless a track runs between them.
        let base = if out > 0.0 {
            [0, 1].map(|i| ground.road(inner[i]) + 0.08)
        } else {
            road
        };
        let rise = KERB_M as f32 - if out > 0.0 { 0.08 } else { 0.0 };
        let outer = [inner[0] + nu * w, inner[1] + nv * w];
        let beyond = outer.map(|p| ground.road_and_ground(p));
        let top = [0, 1].map(|i| (base[i] + rise).max(beyond[i].0 + 0.05));
        let back = [0, 1]
            .map(|i| top[i] - beyond[i].1)
            .into_iter()
            .fold(0.0, f32::max);
        pieces.push(Piece::Slab {
            edge: [v3(inner[0], base[0]), v3(inner[1], base[1])],
            rise,
            outer: [v3(outer[0], top[0]), v3(outer[1], top[1])],
            back,
            quay: on_quay(ground, outer),
            colour: kerbs.paving,
        });
    }
}

/// Paint on the carriageway over `corners`.
fn paint_quad(ground: &impl Ground, corners: [DVec2; 4], colour: [u8; 3]) -> Piece {
    paint_at(ground, corners, colour, PAINT_RISE)
}

/// [`paint_quad`] `rise` m over the carriageway.
pub(crate) fn paint_at(
    ground: &impl Ground,
    corners: [DVec2; 4],
    colour: [u8; 3],
    rise: f32,
) -> Piece {
    Piece::Paint {
        corners: corners.map(|p| v3(p, ground.road(p) + rise)),
        colour,
    }
}

/// A cycle lane's bicycle symbols `off` m out from the centreline and `rise` m over the
/// carriageway, every [`SYMBOL_EVERY_M`] along the street, those whose distance along it (from its start: the
/// strip runs from `from` to `to`) falls in this strip.
pub(crate) fn symbols(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (u, v): (DVec2, DVec2),
    n: DVec2,
    (off, rise): (f64, f32),
    (from, to): (f64, f64),
) {
    let Some(axis) = (v - u).try_normalize() else {
        return;
    };
    let mut d = (from / SYMBOL_EVERY_M).ceil() * SYMBOL_EVERY_M + SYMBOL_EVERY_M * 0.5;
    if d - SYMBOL_EVERY_M >= from {
        d -= SYMBOL_EVERY_M;
    }
    while d < to {
        let centre = u + axis * (d - from) + n * off;
        // Two wheels and a frame between them, a stripe of paint each.
        for (along, len) in [(-0.45, 0.5), (0.45, 0.5), (0.0, 0.5)] {
            let c = centre + axis * along;
            let a = axis * (len * 0.5);
            let w = n * if along == 0.0 { 0.06 } else { 0.25 };
            pieces.push(paint_at(
                ground,
                [c - a - w, c + a - w, c + a + w, c - a + w],
                PAINT,
                rise,
            ));
        }
        d += SYMBOL_EVERY_M;
    }
}

/// A marked crossing over a street at `at`, the street running along `axis` (unit), `half` m to
/// each kerb.
pub fn crossing(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    at: DVec2,
    axis: DVec2,
    half: f64,
    markings: Markings,
) {
    let across = axis.perp();
    match markings {
        Markings::Zebra => {
            // Bars along the street, laid across it.
            let step = ZEBRA_BAR_M + ZEBRA_GAP_M;
            let bars = ((2.0 * half - ZEBRA_GAP_M) / step).floor().max(1.0);
            let first = -(bars - 1.0) * step * 0.5;
            for i in 0..bars as usize {
                let c = at + across * (first + i as f64 * step);
                let a = axis * (CROSSING_DEPTH_M * 0.5);
                let w = across * (ZEBRA_BAR_M * 0.5);
                pieces.push(paint_at(
                    ground,
                    [c - a - w, c + a - w, c + a + w, c - a + w],
                    PAINT,
                    MARK_RISE,
                ));
            }
        }
        Markings::Lines => {
            for side in [-1.0, 1.0] {
                let c = at + axis * (side * CROSSING_DEPTH_M * 0.5);
                let a = across * half;
                let w = axis * (LINE_M * 0.5);
                pieces.push(paint_at(
                    ground,
                    [c - a - w, c + a - w, c + a + w, c - a + w],
                    PAINT,
                    MARK_RISE,
                ));
            }
        }
    }
}

/// The yaw (local, [`Piece::Signal`]) of a horizontal direction `d`.
pub(crate) fn yaw(d: DVec2) -> f32 {
    (-d.y).atan2(d.x) as f32
}

/// The street a point lies on: its centreline from `a` to `b`, half width, and the street's kerbs.
#[derive(Copy, Clone, Debug)]
pub struct Street {
    pub a: DVec2,
    pub b: DVec2,
    pub half: f64,
    pub kerbs: Kerbs,
    pub one_way: bool,
}

impl Street {
    fn axis(&self) -> DVec2 {
        (self.b - self.a).normalize_or_zero()
    }
    /// The nearest point on the centreline to `p`, and the distance to it.
    fn nearest(&self, p: DVec2) -> (DVec2, f64) {
        let d = self.b - self.a;
        let t = ((p - self.a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let q = self.a + d * t;
        (q, q.distance(p))
    }
}

/// A junction (or a street node): its place and its streets.
#[derive(Clone, Debug)]
pub struct Junction {
    pub at: DVec2,
    pub arms: Vec<Arm>,
}

/// The kerb corners round `junction`: between each street and the next counter-clockwise, the
/// point where their kerb lines meet, and the yaw pointing out into the corner.
pub(crate) fn corners(junction: &Junction) -> Vec<(DVec2, DVec2, usize, usize)> {
    let mut order: Vec<usize> = (0..junction.arms.len()).collect();
    let angle = |a: &Arm| a.dir.y.atan2(a.dir.x);
    order.sort_by(|&i, &j| angle(&junction.arms[i]).total_cmp(&angle(&junction.arms[j])));
    let mut out = Vec::new();
    for k in 0..order.len() {
        let (i, j) = (order[k], order[(k + 1) % order.len()]);
        let (a, b) = (&junction.arms[i], &junction.arms[j]);
        let mut turn = b.dir.y.atan2(b.dir.x) - a.dir.y.atan2(a.dir.x);
        if turn <= 0.0 {
            turn += 2.0 * PI;
        }
        if !(0.45..PI * 0.95).contains(&turn) {
            // Skip straight-through sides (a T's top) and acute slivers that fling poles far out.
            continue;
        }
        let bis = (a.dir + b.dir).normalize_or(a.dir.perp());
        let sin = (turn * 0.5).sin().max(0.2);
        // The kerbs' meeting point, `half / sin(θ/2)` out along the bisector for equal halves.
        let reach = a.half.max(b.half) / sin;
        out.push((junction.at + bis * reach, bis, i, j));
    }
    out
}

/// A signal pole being planned at a junction corner: its place, its arm's yaw and reach, its
/// heads' yaws and its pedestrian heads' yaws.
type Pole = (DVec2, f32, f32, Vec<f32>, Vec<f32>);

/// Lays a signalled `junction`'s poles and, on each approach without a mapped crossing, a plain
/// marked crossing (`crossings`: the mapped crossings' points).
pub fn signal_junction(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    junction: &Junction,
    style: Style,
    crossings: &[DVec2],
    markings: Option<Markings>,
) {
    let corners = corners(junction);
    if corners.is_empty() {
        return;
    }
    // The kerb side of a direction of travel: its right (+perp) where traffic keeps right.
    let keep = if style.left_hand() { -1.0 } else { 1.0 };
    let mut poles: Vec<Pole> = corners
        .iter()
        .map(|&(c, bis, i, j)| {
            let at = c + bis * 0.9;
            // Pedestrian heads face across the two streets meeting at the corner.
            let ped = [i, j]
                .iter()
                .map(|&k| {
                    let d = junction.arms[k].dir;
                    // Across the street, from this corner toward the next.
                    let s = if (c - junction.at).perp_dot(d) > 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    yaw(d.perp() * s)
                })
                .collect();
            (at, 0.0, 0.0, Vec::new(), ped)
        })
        .collect();
    let mut extra_arms: Vec<Pole> = Vec::new();
    for arm in junction.arms.iter().filter(|a| a.inbound) {
        // Traffic arriving on `arm` moves along `-dir`; its kerb side is to its right where it
        // keeps right. Its heads face it, along `dir`.
        let travel = -arm.dir;
        let kerb = travel.perp() * keep;
        let face = yaw(arm.dir);
        let score = |p: DVec2, far: bool| {
            let rel = p - junction.at;
            let along = rel.dot(travel);
            let side = rel.dot(kerb);
            (side > 0.0 && (along > 0.0) == far).then_some(along.abs() + side * 0.1)
        };
        let pick = |poles: &[Pole], far: bool| {
            poles
                .iter()
                .enumerate()
                .filter_map(|(k, p)| score(p.0, far).map(|s| (k, s)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(k, _)| k)
        };
        match style.mounting() {
            Mounting::MastArms | Mounting::Horizontal => {
                // The far kerb-side corner's arm reaches over the lanes toward the centre.
                if let Some(k) = pick(&poles, true).or(pick(&poles, false)) {
                    let over = -kerb;
                    let arm_yaw = yaw(over);
                    let reach = (arm.half as f32 * 0.9 + 1.0).min(12.0);
                    let p = &mut poles[k];
                    if p.2 == 0.0 {
                        p.1 = arm_yaw;
                        p.2 = reach;
                        p.3.push(face);
                    } else if (p.1 - arm_yaw).cos() > 0.94 {
                        p.3.push(face);
                    } else {
                        // Do not overwrite another inbound street's mast arm; give this arm its
                        // own head/arm orientation anchored on the same corner post.
                        extra_arms.push((p.0, arm_yaw, reach, vec![face], Vec::new()));
                    }
                }
            }
            Mounting::Posts => {
                for far in [false, true] {
                    if let Some(k) = pick(&poles, far) {
                        poles[k].3.push(face);
                    }
                }
            }
        }
        // A plain crossing over the approach unless one is mapped near its corner.
        let others: Vec<Arm> = junction
            .arms
            .iter()
            .filter(|o| *o != arm)
            .copied()
            .collect();
        let back = trim_m(arm, &others) + CROSSING_DEPTH_M * 0.5 + 1.0;
        let at = junction.at + arm.dir * back;
        let on_arm = |c: &DVec2| {
            let rel = *c - junction.at;
            rel.dot(arm.dir) > 0.0
                && rel.perp_dot(arm.dir).abs() <= arm.half + 2.0
                && c.distance(at) < SIGNAL_CROSSING_M
        };
        if let Some(markings) = markings
            && !crossings.iter().any(on_arm)
        {
            crossing(pieces, ground, at, arm.dir, arm.half, markings);
        }
    }
    poles.extend(extra_arms);
    for (at, arm, reach, faces, pedestrian) in poles {
        if faces.is_empty() && pedestrian.is_empty() {
            continue;
        }
        pieces.push(Piece::Signal {
            at: v3(at, ground.ground(at)),
            arm,
            reach,
            faces,
            pedestrian,
            style,
        });
    }
}

/// Lays signals that stand along a street rather than at a junction (a pedestrian crossing's,
/// or one facing one way before a junction): a pole at each kerb, facing along the street.
pub fn signal_street(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    street: &Street,
    at: DVec2,
    facing: Option<bool>,
    pedestrian: bool,
    style: Style,
) {
    let axis = street.axis();
    let n = axis.perp();
    let sides: &[f64] = if street.one_way { &[1.0] } else { &[-1.0, 1.0] };
    let keep = if style.left_hand() { -1.0 } else { 1.0 };
    for &s in sides {
        // On a two-way street each kerb's mast arm carries a single head facing that kerb's
        // approaching traffic, avoiding blank opposite-facing boxes side by side on one arm.
        let face = match facing {
            Some(true) => yaw(-axis),
            Some(false) => yaw(axis),
            None if s * keep > 0.0 => yaw(-axis),
            None => yaw(axis),
        };
        let p = at + n * s * (street.half + 0.6);
        pieces.push(Piece::Signal {
            at: v3(p, ground.ground(p)),
            arm: yaw(-n * s),
            reach: if style.mounting() == Mounting::Posts {
                0.0
            } else {
                (street.half as f32 * 0.8).min(8.0)
            },
            faces: vec![face],
            pedestrian: if pedestrian {
                vec![yaw(-n * s)]
            } else {
                Vec::new()
            },
            style,
        });
    }
}

/// Lays a bus stop mapped at `at` beside `street`: on the kerb of the side it lies on (on the
/// carriageway: the side traffic keeps to), facing the street.
pub fn bus_stop(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    street: &Street,
    at: DVec2,
    shelter: bool,
    bench: bool,
    style: Style,
) {
    let (q, _) = street.nearest(at);
    let axis = street.axis();
    let n = axis.perp();
    let mut side = (at - q).dot(n).signum();
    if (at - q).length() < street.half {
        side = if style.left_hand() { -1.0 } else { 1.0 };
    }
    // Its sidewalk's width on that side (the way's right is +perp).
    let walk = street.kerbs.sidewalk_m[usize::from(side > 0.0)].max(2.0);
    let out = street.half
        + if shelter {
            (walk * 0.6).clamp(1.2, 2.4)
        } else {
            0.5
        };
    let p = q + n * side * out;
    pieces.push(Piece::BusStop {
        at: v3(p, ground.ground(p)),
        facing: yaw(-n * side),
        shelter,
        bench,
    });
}

/// Places the mapped `furniture` on the nearest street or junction (`streets`, `junctions`), in
/// pieces of the owning tile (`owns`): signals at a junction or along a street, marked crossings,
/// bus stops. Furniture too far from any street is left out. A signalled junction's approach
/// with no mapped crossing gets one painted as `markings` says for the signals' style.
pub fn furnish(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    furniture: &[Placed],
    (streets, junctions): (&[Street], &[Junction]),
    markings: &dyn Fn(Style) -> Option<Markings>,
) {
    let nearest_street = |p: DVec2, reach: f64| {
        streets
            .iter()
            .map(|s| (s, s.nearest(p).1))
            .filter(|(_, d)| *d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(s, _)| s)
    };
    let crossings: Vec<DVec2> = furniture
        .iter()
        .filter(|f| matches!(f.kind, Kind::Crossing { .. }))
        .map(|f| DVec2::from(f.at))
        .collect();
    let signal_nodes: Vec<DVec2> = furniture
        .iter()
        .filter(|f| matches!(f.kind, Kind::Signal { .. }))
        .map(|f| DVec2::from(f.at))
        .collect();
    let major_junctions: Vec<DVec2> = junctions
        .iter()
        .filter(|j| j.arms.len() >= 3)
        .map(|j| j.at)
        .collect();
    let mut signalled = Vec::new();
    let mut street_signals = Vec::new();
    let start_pieces = pieces.len();
    for f in furniture {
        let p = DVec2::from(f.at);
        match f.kind {
            Kind::Crossing { markings, signals } => {
                if let Some(s) = nearest_street(p, CROSSING_REACH_M) {
                    let (q, _) = s.nearest(p);
                    crossing(pieces, ground, q, s.axis(), s.half, markings);
                    let near_junction_signal = signal_nodes.iter().any(|&sn| sn.distance(q) < 28.0)
                        || major_junctions.iter().any(|&j| j.distance(q) < 28.0);
                    let near_street_signal = street_signals
                        .iter()
                        .any(|&ss: &DVec2| ss.distance(q) < 18.0);
                    if signals && !near_junction_signal && !near_street_signal {
                        street_signals.push(q);
                        signal_street(pieces, ground, s, q, None, true, f.style);
                    }
                }
            }
            Kind::Signal { facing, pedestrian } => {
                let junction = junctions
                    .iter()
                    .filter(|j| j.arms.len() >= 3)
                    .map(|j| (j, j.at.distance(p)))
                    .filter(|(_, d)| *d <= JUNCTION_REACH_M)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((j, _)) = junction {
                    // Several signal nodes round one junction (including a dual carriageway's)
                    // share a single signal set.
                    if !signalled.iter().any(|&q: &DVec2| q.distance(j.at) < 18.0) {
                        signalled.push(j.at);
                        signal_junction(pieces, ground, j, f.style, &crossings, markings(f.style));
                    }
                } else if let Some(s) = nearest_street(p, SIGNAL_REACH_M) {
                    let (q, _) = s.nearest(p);
                    if !street_signals
                        .iter()
                        .any(|&ss: &DVec2| ss.distance(q) < 18.0)
                        && !signalled.iter().any(|&j: &DVec2| j.distance(q) < 22.0)
                    {
                        street_signals.push(q);
                        let facing = if s.one_way {
                            facing.or(Some(true))
                        } else {
                            facing
                        };
                        signal_street(pieces, ground, s, q, facing, pedestrian, f.style);
                    }
                }
            }
            Kind::BusStop { shelter, bench } => {
                if let Some(s) = nearest_street(p, STOP_REACH_M) {
                    bus_stop(pieces, ground, s, p, shelter, bench, f.style);
                }
            }
        }
    }
    // Reject any signal pole whose foot falls directly inside another street's carriageway.
    let mut i = start_pieces;
    while i < pieces.len() {
        let on_road = match &pieces[i] {
            Piece::Signal { at, .. } => {
                let p = DVec2::new(f64::from(at.x), f64::from(at.z));
                streets.iter().any(|s| s.nearest(p).1 < s.half + 0.15)
            }
            _ => false,
        };
        if on_road {
            pieces.swap_remove(i);
        } else {
            i += 1;
        }
    }
}

/// The widest ground (m) between a sidewalk as laid and the houses beside it that is paved too:
/// over it, the houses have front yards. The survey's carriageways are narrower than the real
/// ones, so this is wider than a sidewalk is.
const WALK_TO_WALLS_M: f64 = 6.0;
/// How far (m) such a sidewalk goes on under its houses' lots, whose front steps stand before
/// the walls.
const UNDER_STEPS_M: f64 = 2.2;
/// How high (m) it ends over a road's top there: as low as leaves most of the steps showing,
/// and still over a sidewalk mapped as a footpath of its own.
const WALL_FOOT_M: f32 = 0.03;

/// Widens the sidewalks in `pieces` to the nearest of the mapped `houses` beyond each, where no
/// other street runs between and the houses don't stand back behind yards: the streets of
/// rowhouses with their front steps on the sidewalk (Baltimore's,
/// [`Design::MarbleRowhouse`](timefly_core::settlement::architecture::Design::MarbleRowhouse)).
/// The streets are drawn before the houses are placed, so this follows both.
pub fn sidewalks_to_walls(
    pieces: &mut [Piece],
    ground: &impl Ground,
    houses: &MappedBlocks,
    streets: &StreetFrontages,
) {
    let flat = |p: Vec3| DVec2::new(f64::from(p.x), f64::from(p.z));
    for piece in pieces {
        let Piece::Slab {
            edge,
            outer,
            back,
            colour,
            ..
        } = piece
        else {
            continue;
        };
        if !paving::is_walk(*colour) {
            continue;
        }
        let (kerb, far) = (edge.map(flat), outer.map(flat));
        let outward = |i: usize| (far[i] - kerb[i]).try_normalize();
        let (Some(axis), Some(n0), Some(n1)) =
            ((far[1] - far[0]).try_normalize(), outward(0), outward(1))
        else {
            continue;
        };
        let mid = (far[0] + far[1]) * 0.5;
        let mut out = axis.perp();
        if out.dot(n0) < 0.0 {
            out = -out;
        }
        let built = |depth: f64| {
            houses.overlaps_outline(&OrientedRect {
                centre: (mid + out * (depth * 0.5)).to_array(),
                half: [far[0].distance(far[1]) * 0.5, depth * 0.5],
                yaw: (-axis.y).atan2(axis.x),
            })
        };
        if !built(WALK_TO_WALLS_M) {
            continue;
        }
        let (mut open, mut wall) = (0.0, WALK_TO_WALLS_M);
        while wall - open > 0.1 {
            let depth = (open + wall) * 0.5;
            if built(depth) {
                wall = depth;
            } else {
                open = depth;
            }
        }
        let crossed = streets.beside(mid, WALK_TO_WALLS_M).any(|(a, b, half)| {
            (0..=4).any(|k| {
                let p = mid + out * (open * f64::from(k) / 4.0);
                let along = ((p - a).dot(b - a) / a.distance_squared(b)).clamp(0.0, 1.0);
                p.distance(a.lerp(b, along)) < half
            })
        });
        if crossed {
            continue;
        }
        let ends = [(far[0], n0), (far[1], n1)].map(|(p, n)| p + n * (open + UNDER_STEPS_M));
        let beyond = ends.map(|p| ground.road_and_ground(p));
        *outer = [0, 1].map(|i| v3(ends[i], beyond[i].0 + WALL_FOOT_M));
        *back = beyond
            .iter()
            .map(|(road, under)| road + WALL_FOOT_M - under)
            .fold(0.0, f32::max);
    }
}

/// The longest piece (m) a generated block's pavement is laid in, so it follows the ground.
const BLOCK_PIECE_M: f64 = 30.0;

/// Lays the kerbed pavements round a generated city block whose `corners` (region-local, in
/// [`timefly_core::settlement::layout::OrientedRect::corners`] order) stand at the backs of
/// its pavements, `sidewalk_m[k]` m wide outside side `k` (0: none): each side's pavement from
/// its kerb on the street's paint out to the block, running on over the corners so they meet,
/// of the paint `colour`. It stops where a canal and its stone edge lie.
pub fn block_sidewalks(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    corners: [DVec2; 4],
    sidewalk_m: [f32; 4],
    colour: [u8; 3],
) {
    let centre = corners.iter().copied().sum::<DVec2>() / 4.0;
    let widest = f64::from(sidewalk_m.into_iter().fold(0.0, f32::max));
    let reach = centre.distance(corners[0]) + 2.0 * widest + CANAL_CLEAR_M;
    let canal = ground.canal_within(centre, reach);
    for k in 0..4 {
        let w = f64::from(sidewalk_m[k]);
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let Some(axis) = (b - a).try_normalize() else {
            continue;
        };
        if w <= 0.0 {
            continue;
        }
        let mut n = axis.perp();
        if n.dot((a + b) * 0.5 - centre) < 0.0 {
            n = -n;
        }
        let (a, b) = (a - axis * w, b + axis * w);
        if !canal {
            lay_block_side(pieces, ground, (a, b), n * w, colour);
            continue;
        }
        for run in dry_runs(ground, (a, b), n * w) {
            lay_block_side(pieces, ground, run, n * w, colour);
        }
    }
}

/// How finely (m) a pavement near a canal is tried for its water, and the shortest left of one.
const CANAL_STEP_M: f64 = 1.0;
const SHORTEST_RUN_M: f64 = 2.0;

/// Whether a pavement whose far side runs along `outer` ends in a canal's quay wall.
fn on_quay(ground: &impl Ground, outer: [DVec2; 2]) -> bool {
    let middle = (outer[0] + outer[1]) * 0.5;
    [outer[0], middle, outer[1]]
        .iter()
        .any(|&p| ground.canal_within(p, QUAY_REACH_M))
}

/// The stretches of `a` to `b` that are clear of a canal, as the line `across` from them is.
fn dry_runs(ground: &impl Ground, (a, b): (DVec2, DVec2), across: DVec2) -> Vec<(DVec2, DVec2)> {
    let steps = (a.distance(b) / CANAL_STEP_M).ceil().max(1.0) as usize;
    let at = |i: usize| a.lerp(b, i as f64 / steps as f64);
    let clear = |p: DVec2| !ground.canal_within(p, CANAL_CLEAR_M);
    let dry = |i: usize| i <= steps && clear(at(i)) && clear(at(i) + across);
    let mut runs = Vec::new();
    let mut from = None;
    for i in 0..=steps + 1 {
        match (dry(i), from) {
            (true, None) => from = Some(i),
            (false, Some(start)) => {
                let run = (at(start), at(i - 1));
                if run.0.distance(run.1) >= SHORTEST_RUN_M {
                    runs.push(run);
                }
                from = None;
            }
            _ => {}
        }
    }
    runs
}

/// Lays a pavement whose back runs from `a` to `b` and whose kerb stands `to_kerb` from it.
fn lay_block_side(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    (a, b): (DVec2, DVec2),
    to_kerb: DVec2,
    colour: [u8; 3],
) {
    let steps = (a.distance(b) / BLOCK_PIECE_M).ceil().max(1.0) as usize;
    // One ground sample a point along the side, at the pavement's back by the block: the
    // pavement is a few metres across, its kerb's foot on the street's paint level with it.
    let points: Vec<_> = (0..=steps)
        .map(|i| {
            let back = a.lerp(b, i as f64 / steps as f64);
            let (road, under) = ground.road_and_ground(back);
            let top = road + KERB_M as f32;
            (back + to_kerb, road, back, top, top - under)
        })
        .collect();
    for pair in points.windows(2) {
        let [(k0, b0, o0, t0, d0), (k1, b1, o1, t1, d1)] = [pair[0], pair[1]];
        pieces.push(Piece::Slab {
            edge: [v3(k0, b0), v3(k1, b1)],
            rise: KERB_M as f32,
            outer: [v3(o0, t0), v3(o1, t1)],
            back: d0.max(d1).max(0.0),
            quay: on_quay(ground, [o0, o1]),
            colour,
        });
    }
}

/// A slab's top, and the slope that its back runs down to the ground beyond in, each from its side
/// nearer the carriageway.
fn slab_tops(piece: &Piece) -> [Option<[Vec3; 4]>; 2] {
    let Piece::Slab {
        edge,
        rise,
        outer: [o0, o1],
        back,
        quay,
        ..
    } = piece
    else {
        return [None; 2];
    };
    let [t0, t1] = edge.map(|p| p + Vec3::Y * *rise);
    // Its back slopes down to the ground beyond rather than standing as a wall
    // (Governors Island, 2026-12-18: the drop read as low walls in the grass).
    let slope = (!quay && *back > 0.02).then(|| {
        let away = Vec3::new(o0.x - edge[0].x, 0.0, o0.z - edge[0].z).normalize_or_zero();
        let run = away * (*back * BACK_RUN).clamp(BACK_RUN_M.start, BACK_RUN_M.end);
        let down = Vec3::Y * *back;
        [*o0, *o1, *o1 + run - down, *o0 + run - down]
    });
    [Some([t0, t1, *o1, *o0]), slope]
}

/// The pavements of `pieces` that are laid in a pattern ([`paving::Look`]), relative to `origin`
/// and without the `holes` in them, one [`paving::Laid`] per colour. [`model`] has the same slabs
/// plain.
pub fn laid(pieces: &[Piece], origin: DVec2, holes: &[Hole]) -> HashMap<[u8; 3], paving::Laid> {
    let mut out: HashMap<[u8; 3], paving::Laid> = HashMap::new();
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    for piece in pieces {
        if let Piece::Slab { colour, .. } = piece
            && paving::Look::of(*colour).is_some()
        {
            let strips = out.entry(*colour).or_default();
            for top in slab_tops(piece).into_iter().flatten() {
                strips.strip(top.map(|p| p - o), origin, holes);
            }
        }
    }
    out
}

/// The meshes of `pieces`, relative to `origin` (region-local, metres), one per colour. The
/// signals' lamps, which change, are apart ([`signals::lamps`]).
pub fn model(pieces: &[Piece], origin: DVec2) -> HashMap<[u8; 3], Builder> {
    let mut out: HashMap<[u8; 3], Builder> = HashMap::new();
    let o = Vec3::new(origin.x as f32, 0.0, origin.y as f32);
    for piece in pieces {
        match piece {
            Piece::Slab {
                edge,
                rise,
                outer,
                back,
                quay,
                colour,
            } => {
                for top in slab_tops(piece).into_iter().flatten() {
                    quad_up(out.entry(*colour).or_default(), top.map(|p| p - o));
                }
                // The kerb's face, from the carriageway up to the top.
                let foot = edge.map(|p| p - o);
                wall(out.entry(KERB).or_default(), foot, *rise);
                if *quay && *back > 0.02 {
                    let depth = back + QUAY_FOOT_M;
                    let foot = outer.map(|p| p - o - Vec3::Y * depth);
                    wall(out.entry(KERB).or_default(), foot, depth);
                }
            }
            Piece::Paint { corners, colour } => {
                quad_up(out.entry(*colour).or_default(), corners.map(|p| p - o));
            }
            Piece::Signal {
                at,
                arm,
                reach,
                faces,
                pedestrian,
                style,
            } => {
                signals::poles(&mut out, *at - o, *arm, *reach, faces, pedestrian, *style);
            }
            Piece::BusStop {
                at,
                facing,
                shelter,
                bench,
            } => {
                stop_model(&mut out, *at - o, *facing, *shelter, *bench);
            }
            Piece::StreetLamp {
                at,
                facing,
                reach,
                style,
            } => {
                generic::lamp_model(&mut out, *at - o, *facing, *reach, *style);
            }
            Piece::UtilityPole {
                at,
                crossarm,
                height,
                concrete,
            } => {
                generic::utility_pole_model(&mut out, *at - o, *crossarm, *height, *concrete);
            }
            Piece::Wire { a, b, sag } => {
                generic::wire_model(&mut out, *a - o, *b - o, *sag);
            }
            Piece::SewerLid { at, yaw, grate } => {
                generic::sewer_lid_model(&mut out, *at - o, *yaw, *grate);
            }
            Piece::CurbRamp {
                edge,
                lip,
                back,
                tactile,
            } => {
                generic::curb_ramp_model(
                    &mut out,
                    edge.map(|p| p - o),
                    lip.map(|p| p - o),
                    back.map(|p| p - o),
                    *tactile,
                );
            }
            Piece::Bumpout {
                edge,
                base,
                rise,
                planter,
            } => {
                generic::bumpout_model(
                    &mut out,
                    edge.map(|p| p - o),
                    base.map(|p| p - o),
                    *rise,
                    *planter,
                );
            }
            Piece::Shopfront {
                at,
                facing,
                width,
                height,
                shop_id,
                lang,
                era,
                emblem,
                wire_to,
                patio,
            } => {
                shopfronts::shopfront_model(
                    &mut out,
                    *at - o,
                    *facing,
                    *width,
                    *height,
                    *shop_id,
                    *lang,
                    *era,
                    *emblem,
                    wire_to.map(|w| w - o),
                    *patio,
                );
            }
            Piece::StreetSign(sign) => faces::street_model(&mut out, sign, o),
            Piece::HighwaySign(sign) => faces::highway_model(&mut out, sign, o),
            Piece::Canopy(canopy) => canopies::canopy_model(&mut out, canopy, o),
            Piece::StreetTree(tree) => street_trees::railing(&mut out, tree, o),
            Piece::Climber(climber) => climbers::climber_model(&mut out, climber, o),
            Piece::Flag { at } => flag_model(&mut out, *at - o),
            Piece::Fence { ends } => generic::fence_model(&mut out, ends.map(|p| p - o)),
            Piece::StreetBin(bin) => street_bins::bin_model(&mut out, bin, bin.at - o),
            Piece::Mailbox(mailbox) => mailboxes::mailbox_model(&mut out, mailbox, mailbox.at - o),
            Piece::Hydrant(hydrant) => hydrants::hydrant_model(&mut out, hydrant, hydrant.at - o),
            Piece::Dumpster(d) => dumpsters::dumpster_model(&mut out, d, d.at - o),
            Piece::LinkKiosk(kiosk) => link_kiosks::kiosk_model(&mut out, kiosk, kiosk.at - o),
            Piece::BikeRack { .. } => {}
            Piece::Trough {
                at,
                yaw,
                size,
                make,
                holds,
                horses: _,
            } => trough_model::lay(&mut out, (*at - o, *yaw), *size, *make, *holds),
        }
    }
    out
}

/// A quad wound to face up: counter-clockwise seen from above, so `(c - a) × (d - a)` points up
/// (the builder's outward side, [`Builder::cuboid`]). Wound the other way, the sidewalks' tops
/// and the road paint faced down and were culled: only the kerbs' faces and the sidewalks'
/// backs stood, as pairs of low walls along the streets (Governors Island bug shot, 2026-12-18).
pub(crate) fn quad_up(b: &mut Builder, [a, c, d, e]: [Vec3; 4]) {
    let up = (c - a).cross(d - a).y > 0.0;
    let q = if up { [a, c, d, e] } else { [a, e, d, c] };
    b.add(&q, &[[0, 1, 2], [0, 2, 3]]);
}

/// A vertical face along `foot`, `height` m tall, seen from both sides.
fn wall(b: &mut Builder, [p, q]: [Vec3; 2], height: f32) {
    let up = Vec3::Y * height;
    let pts = [p, q, q + up, p + up];
    b.add(&pts, &[[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]]);
}

pub(crate) fn turn(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw)
}

/// A direction (local) of `yaw`.
fn heading(yaw: f32) -> Vec3 {
    turn(yaw) * Vec3::X
}

/// A green's flagstick: a white pole with a red pennant, flying east as the prevailing westerlies
/// have it.
fn flag_model(out: &mut HashMap<[u8; 3], Builder>, at: Vec3) {
    out.entry(PAINT)
        .or_default()
        .prism(at - Vec3::Y * 0.1, at + Vec3::Y * FLAG_M, 0.025);
    let hoist = at + Vec3::Y * FLAG_M;
    let points = [
        hoist,
        hoist - Vec3::Y * 0.4,
        hoist + Vec3::new(0.6, -0.2, 0.08),
    ];
    out.entry(RED)
        .or_default()
        .add(&points, &[[0, 1, 2], [0, 2, 1]]);
}

fn stop_model(
    out: &mut HashMap<[u8; 3], Builder>,
    at: Vec3,
    facing: f32,
    shelter: bool,
    bench: bool,
) {
    let rot = turn(facing);
    let local = |x: f32, y: f32, z: f32| at + rot * Vec3::new(x, y, z);
    // The stop's sign on its pole, at the kerb end.
    let pole = local(0.0, 0.0, -2.4);
    let pole = if shelter { pole } else { at };
    out.entry(SHELTER_FRAME)
        .or_default()
        .prism(pole - Vec3::Y * 0.3, pole + Vec3::Y * 2.7, 0.04);
    out.entry(SIGN)
        .or_default()
        .cuboid(pole + Vec3::Y * 2.45, Vec3::new(0.04, 0.45, 0.45), rot);
    out.entry(SIGN_FACE).or_default().cuboid(
        pole + Vec3::Y * 2.45 + rot * Vec3::X * 0.025,
        Vec3::new(0.01, 0.35, 0.35),
        rot,
    );
    if !shelter {
        return;
    }
    // A glass box open toward the street: roof, back and two ends, posts at the corners.
    let (len, depth, height) = (3.6f32, 1.4f32, 2.4f32);
    let frame = out.entry(SHELTER_FRAME).or_default();
    for (x, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let p = local(x * depth * 0.5, 0.0, z * len * 0.5);
        frame.prism(p - Vec3::Y * 0.3, p + Vec3::Y * height, 0.04);
    }
    frame.cuboid(
        local(0.0, height + 0.05, 0.0),
        Vec3::new(depth + 0.3, 0.1, len + 0.3),
        rot,
    );
    let glass = out.entry(GLASS).or_default();
    glass.cuboid(
        local(-depth * 0.5, height * 0.5 + 0.1, 0.0),
        Vec3::new(0.02, height - 0.2, len - 0.1),
        rot,
    );
    for z in [-1.0, 1.0] {
        glass.cuboid(
            local(0.0, height * 0.5 + 0.1, z * len * 0.5),
            Vec3::new(depth * 0.7, height - 0.2, 0.02),
            rot,
        );
    }
    if bench {
        let seat = out.entry(BENCH).or_default();
        seat.cuboid(
            local(-depth * 0.5 + 0.3, 0.45, 0.0),
            Vec3::new(0.4, 0.05, len * 0.7),
            rot,
        );
    }
}

/// The street's normal (to its right, scaled to keep its width) at one end of a strip running
/// along `axis`: mitred with the one other street at a plain bend (`other`: its far end), square
/// otherwise. `start`: the end is the strip's start, where `other` leads in.
pub fn mitre(axis: DVec2, at: DVec2, other: Option<DVec2>, start: bool) -> DVec2 {
    let n = axis.perp();
    let Some(q) = other else {
        return n;
    };
    let Some(d) = (if start { at - q } else { q - at }).try_normalize() else {
        return n;
    };
    if d.dot(axis) < 0.2 {
        return n;
    }
    let mid = (axis + d).normalize_or(axis).perp();
    mid / mid.dot(n).max(0.5)
}

#[cfg(test)]
mod tests {
    use super::signals::{HEAD, MAST_POLE, NA_HEAD};
    use super::*;
    use timefly_core::deep_time::YearCe;

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _p: DVec2) -> f32 {
            0.0
        }
    }

    fn arm(dx: f64, dz: f64, half: f64) -> Arm {
        Arm {
            dir: DVec2::new(dx, dz).normalize(),
            half,
            inbound: true,
        }
    }

    /// A pavement laid in a pattern draws its top and its back in it, and the same slabs plain.
    #[test]
    fn an_old_pavement_lies_in_its_pattern() {
        let brick = paving::walk_paint(Walk::RedHerringbone);
        let slab = |colour, back| Piece::Slab {
            edge: [Vec3::ZERO, Vec3::X * 8.0],
            rise: 0.15,
            outer: [Vec3::new(0.0, 0.15, 2.0), Vec3::new(8.0, 0.15, 2.0)],
            back,
            quay: false,
            colour,
        };
        let pieces = [slab(brick, 0.0), slab(brick, 0.5), slab(SIDEWALK, 0.5)];
        let laid = laid(&pieces, DVec2::ZERO, &[]);
        assert_eq!(laid.keys().collect::<Vec<_>>(), [&brick]);
        let corners = laid[&brick].mesh().count_vertices();
        assert_eq!(corners, 3 * 2 * 3);
        let plain = model(&pieces, DVec2::ZERO);
        assert_eq!(plain[&brick].mesh().count_vertices(), corners);
        assert_eq!(plain[&SIDEWALK].mesh().count_vertices(), 12);
    }

    #[test]
    fn a_sidewalk_stops_at_the_kerb_of_the_street_across() {
        let main = arm(1.0, 0.0, 4.0);
        let side = arm(0.0, 1.0, 3.0);
        assert!((trim_m(&side, &[main]) - 4.0).abs() < 1e-9);
        assert!((trim_m(&main, &[side, arm(0.0, -1.0, 3.0)]) - 3.0).abs() < 1e-9);
        // A street straight through doesn't cut its own kerbs.
        assert_eq!(trim_m(&main, &[arm(-1.0, 0.0, 4.0)]), 0.0);
    }

    #[test]
    fn a_city_street_gets_sidewalks_unless_tagged_otherwise() {
        let k = kerbs(6.0, Sides::default(), true, Style::default());
        assert_eq!((k.sidewalk_m, k.guessed), ([2.2, 2.2], [true; 2]));
        let tagged = kerbs(6.0, Sides(1), true, Style::default());
        assert_eq!(tagged.guessed, [false, true]);
        assert!(!kerbs(6.0, Sides::default(), false, Style::default()).any());
        // sidewalk:left=no, right mapped separately.
        let k = kerbs(8.0, Sides(2 | 3 << 2), true, Style::default());
        assert_eq!(k.sidewalk_m, [0.0, 0.0]);
        assert!(k.walked, "on the path mapped beside it");
        // One mapped as a path of its own is drawn from the kerb where it has a pattern.
        let sides = Sides(3 | 2 << 2);
        let k = kerbs(8.0, sides, true, Style::default());
        assert_eq!(k.laid(Walk::Concrete, 8.0, sides), k);
        let laid = k.laid(Walk::RedHerringbone, 8.0, sides);
        assert_eq!((k.sidewalk_m, laid.sidewalk_m), ([0.0; 2], [3.0, 0.0]));
        assert_eq!(laid.paving, paving::walk_paint(Walk::RedHerringbone));
        let none = kerbs(8.0, Sides(2 | 2 << 2), true, Style::default());
        assert!(!none.walked);
    }

    #[test]
    fn a_strip_lays_two_raised_sidewalks_outside_the_carriageway() {
        let mut pieces = Vec::new();
        let k = kerbs(6.0, Sides::default(), true, Style::default());
        let n = DVec2::new(0.0, 1.0);
        lay_strip(
            &mut pieces,
            &Flat,
            (DVec2::ZERO, DVec2::new(10.0, 0.0)),
            [n, n],
            3.0,
            &k,
            (0.0, 10.0),
        );
        let slabs: Vec<_> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Slab {
                    edge, rise, outer, ..
                } => Some((edge[0], *rise, outer[0])),
                _ => None,
            })
            .collect();
        assert_eq!(slabs.len(), 2);
        for (edge, rise, outer) in slabs {
            assert!((edge.z.abs() - 3.0).abs() < 1e-5);
            assert!((outer.z.abs() - 5.2).abs() < 1e-5);
            assert!((rise - 0.15).abs() < 1e-6);
            assert!((outer.y - 0.38).abs() < 1e-5, "{}", outer.y);
        }
    }

    /// A strip's sidewalk tops and paint face up (the material culls back faces), whichever
    /// way the strip runs.
    #[test]
    fn sidewalks_and_paint_face_up() {
        use bevy_mesh::{Mesh, VertexAttributeValues};
        let mut k = kerbs(8.0, Sides::default(), true, Style::default());
        k.cycle = [Cycle::Lane, Cycle::Lane];
        for (from, to) in [
            (DVec2::ZERO, DVec2::new(10.0, 0.0)),
            (DVec2::new(10.0, 0.0), DVec2::ZERO),
            (DVec2::ZERO, DVec2::new(3.0, -9.0)),
        ] {
            let mut pieces = Vec::new();
            let n = (to - from).normalize().perp();
            lay_strip(&mut pieces, &Flat, (from, to), [n, n], 4.0, &k, (0.0, 10.0));
            let meshes = model(&pieces, DVec2::ZERO);
            for colour in [SIDEWALK, PAINT] {
                let mesh = meshes[&colour].mesh();
                let Some(VertexAttributeValues::Float32x3(normals)) =
                    mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!("no normals");
                };
                assert!(normals.iter().any(|v| v[1] > 0.99), "{colour:?}");
                assert!(normals.iter().all(|v| v[1] > -0.5), "{colour:?}");
            }
        }
    }

    /// A four-way junction where traffic keeps right: posts stand at its four corners, each
    /// approach's heads on its near and far kerb-side corners; mast arms put one head per
    /// approach on its far kerb-side corner's arm; a plain crossing is painted on each approach.
    #[test]
    fn a_signalled_crossroads_has_four_corner_poles() {
        let j = Junction {
            at: DVec2::ZERO,
            arms: vec![
                arm(1.0, 0.0, 4.0),
                arm(0.0, 1.0, 3.0),
                arm(-1.0, 0.0, 4.0),
                arm(0.0, -1.0, 3.0),
            ],
        };
        for (style, heads) in [(Style(0), 8), (Style(2), 4)] {
            let mut pieces = Vec::new();
            signal_junction(&mut pieces, &Flat, &j, style, &[], Some(Markings::Lines));
            let poles: Vec<_> = pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::Signal { at, faces, .. } => Some((*at, faces.len())),
                    _ => None,
                })
                .collect();
            assert_eq!(poles.len(), 4);
            assert_eq!(poles.iter().map(|p| p.1).sum::<usize>(), heads);
            for (at, _) in &poles {
                assert!(
                    at.x.abs() > 3.0 && at.z.abs() > 4.0 || at.x.abs() > 4.0 && at.z.abs() > 3.0
                );
            }
            let paint = pieces
                .iter()
                .filter(|p| matches!(p, Piece::Paint { .. }))
                .count();
            assert_eq!(paint, 8, "two lines on each approach");
        }
    }

    /// On a street of marble steps the sidewalk runs on to the houses' walls, falling a little,
    /// under the steps. A side with no houses, or with an alley or yards before them, keeps its
    /// own.
    #[test]
    fn a_sidewalk_runs_to_the_walls_under_marble_steps() {
        let k = kerbs(8.0, Sides::default(), true, Style(2));
        let seg = (DVec2::ZERO, DVec2::new(8.0, 0.0));
        let n = DVec2::X.perp();
        let mut laid = Vec::new();
        lay_strip(&mut laid, &Flat, seg, [n, n], 4.0, &k, (0.0, 8.0));
        let widened = |gap: f64, alley: bool| {
            let front = 4.0 + k.sidewalk_m[1] + gap;
            let mut houses = MappedBlocks::default();
            houses.insert_outline(&[
                DVec2::new(1.0, front),
                DVec2::new(6.0, front),
                DVec2::new(6.0, front + 14.0),
                DVec2::new(1.0, front + 14.0),
            ]);
            let mut streets = StreetFrontages::default();
            let along = |z: f64| [DVec2::new(-50.0, z), DVec2::new(50.0, z)];
            let [a, b] = along(0.0);
            streets.insert(1, a, b, 4.0);
            if alley {
                let [a, b] = along(front - 2.0);
                streets.insert(2, a, b, 1.0);
            }
            let mut pieces = laid.clone();
            sidewalks_to_walls(&mut pieces, &Flat, &houses, &streets);
            pieces
        };
        let near = widened(4.5, false);
        assert_eq!(near[0], laid[0]);
        let Piece::Slab { edge, outer, .. } = &near[1] else {
            panic!("a sidewalk: {:?}", near[1])
        };
        let reach = 4.0 + k.sidewalk_m[1] + 4.5 + UNDER_STEPS_M;
        for (kerb, end) in edge.iter().zip(outer) {
            assert!((f64::from(end.z) - reach).abs() < 0.12, "{end}");
            assert!(end.y > kerb.y && end.y < kerb.y + KERB_M as f32, "{end}");
        }
        assert_eq!(widened(WALK_TO_WALLS_M + 1.0, false), laid);
        assert_eq!(widened(4.5, true), laid);
    }

    #[test]
    fn a_bus_stop_stands_on_the_kerb_of_its_side() {
        let street = Street {
            a: DVec2::new(-50.0, 0.0),
            b: DVec2::new(50.0, 0.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: false,
        };
        let mut pieces = Vec::new();
        bus_stop(
            &mut pieces,
            &Flat,
            &street,
            DVec2::new(3.0, -9.0),
            true,
            true,
            Style::default(),
        );
        let Piece::BusStop { at, facing, .. } = pieces[0] else {
            panic!()
        };
        assert!(at.z < -5.0 && at.z > -7.0, "{at}");
        // It faces the street (+z from the north side).
        assert!(
            (heading(facing).z - 1.0).abs() < 1e-5,
            "{}",
            heading(facing)
        );
    }

    /// Flat ground with a canal 5 m wide from north to south at x = 20.
    struct Canal;

    impl Ground for Canal {
        fn ground(&self, _: DVec2) -> f32 {
            10.0
        }
        fn canal_within(&self, p: DVec2, reach_m: f64) -> bool {
            (p.x - 20.0).abs() < 2.5 + reach_m
        }
    }

    /// The pavements along the streets that cross a canal stop at its edges, and the others run on.
    #[test]
    fn a_blocks_pavements_stop_at_a_canal() {
        let corners = [
            DVec2::new(0.0, 0.0),
            DVec2::new(40.0, 0.0),
            DVec2::new(40.0, 20.0),
            DVec2::new(0.0, 20.0),
        ];
        let ends = |pieces: Vec<Piece>| {
            let ends = pieces.iter().map(|p| match p {
                Piece::Slab { edge, .. } => edge.map(|e| e.x),
                _ => panic!("{p:?}"),
            });
            ends.collect::<Vec<_>>()
        };
        let (mut whole, mut cut) = (Vec::new(), Vec::new());
        block_sidewalks(&mut whole, &Flat, corners, [2.0; 4], SIDEWALK);
        block_sidewalks(&mut cut, &Canal, corners, [2.0; 4], SIDEWALK);
        let (whole, cut) = (ends(whole), ends(cut));
        let wet = |ends: &[[f32; 2]]| {
            let over = |e: &&[f32; 2]| e[0].min(e[1]) < 23.9 && e[0].max(e[1]) > 16.1;
            ends.iter().filter(over).count()
        };
        assert!(wet(&whole) >= 2, "{whole:?}");
        assert_eq!(wet(&cut), 0, "{cut:?}");
        // Each crossing street's pavement reaches within a step of the canal's edge on both banks,
        // and both sides that run beside the canal keep theirs.
        let at = |x: f32| {
            let ends_there = |e: &&[f32; 2]| e.iter().any(|end| (end - x).abs() <= 0.55);
            cut.iter().filter(ends_there).count()
        };
        assert_eq!((at(15.5), at(24.5)), (2, 2), "{cut:?}");
        let beside = |x: f32| cut.iter().filter(|e| **e == [x; 2]).count();
        assert!(beside(-2.0) > 0 && beside(42.0) > 0, "{cut:?}");
    }

    /// Beside a canal a street's pavement ends in a wall, which leaves the bank bare; elsewhere it
    /// slopes down to the ground.
    #[test]
    fn a_pavement_beside_a_canal_ends_in_a_wall() {
        let k = kerbs(8.0, Sides::default(), true, Style::default());
        let furthest = |x: f64| {
            let mut pieces = Vec::new();
            let along = (DVec2::new(x, 0.0), DVec2::new(x, 10.0));
            let n = -DVec2::X;
            lay_strip(&mut pieces, &Canal, along, [n, n], 4.0, &k, (0.0, 10.0));
            let tops = pieces.iter().filter_map(|p| match p {
                Piece::Slab { outer, .. } => Some(outer[0].x.max(outer[1].x)),
                _ => None,
            });
            let top = tops.fold(f32::MIN, f32::max);
            let points = model(&pieces, DVec2::ZERO);
            let points = points.values().flat_map(|b| b.faces()).flatten();
            points.fold(f32::MIN, |a, p| a.max(p.x)) - top
        };
        assert!(furthest(8.0).abs() < 1e-4, "{}", furthest(8.0));
        assert!(furthest(-60.0) > 0.2, "{}", furthest(-60.0));
    }

    /// A generated block's pavements stand outside it, as wide as each side says, the kerb's
    /// foot on the street's paint and the top a kerb above it; a side of 0 lays none.
    #[test]
    fn a_blocks_pavements_ring_it_from_outside() {
        let corners = [
            DVec2::new(0.0, 0.0),
            DVec2::new(40.0, 0.0),
            DVec2::new(40.0, 20.0),
            DVec2::new(0.0, 20.0),
        ];
        let mut pieces = Vec::new();
        block_sidewalks(&mut pieces, &Flat, corners, [2.0, 1.0, 2.0, 0.0], SIDEWALK);
        let slabs: Vec<_> = pieces
            .iter()
            .map(|p| match p {
                Piece::Slab {
                    edge, outer, rise, ..
                } => (*edge, *outer, *rise),
                _ => panic!("{p:?}"),
            })
            .collect();
        // 44 m north and south in 30 m pieces (2 each), 22 m east (1).
        assert_eq!(slabs.len(), 5);
        for (edge, outer, rise) in &slabs {
            assert!((*rise - KERB_M as f32).abs() < 1e-6);
            for (e, o) in edge.iter().zip(outer) {
                // The kerb lies off the block, the back on its side.
                let inside = |p: &Vec3| (0.0..=40.0).contains(&p.x) && (0.0..=20.0).contains(&p.z);
                assert!(!inside(e) || e.x == 40.0 || e.z == 0.0, "{e:?}");
                assert!(o.y > e.y);
            }
        }
        let north: Vec<_> = slabs
            .iter()
            .filter(|s| s.0.iter().all(|p| p.z < -0.5))
            .collect();
        assert_eq!(north.len(), 2);
        assert!(north.iter().all(|s| (s.0[0].z + 2.0).abs() < 1e-5));
        assert!(
            slabs
                .iter()
                .all(|s| s.0[0].x > -0.5 || s.0[0].z < -0.5 || s.0[0].z > 20.5)
        );
    }

    /// North America's, Australia's and New Zealand's lanes are painted green, the Netherlands'
    /// and Belgium's red, the rest
    /// left the road's colour (Tony, 2026-12-22: "the green bike lane stripes I was expecting").
    #[test]
    fn each_country_surfaces_its_cycle_lanes_in_its_own_colour() {
        // Bits as the street packs carry them: left-hand, mounting (1 mast arms), red lanes.
        for (bits, surface) in [
            (0b0010, Some(GREEN_TRACK)),
            (0b1000, Some(RED_TRACK)),
            (0b0000, None),
            (0b0001, None),
            (0b0100, None),
        ] {
            let k = kerbs(8.0, Sides(1 << 4 | 1 << 7), true, Style(bits));
            assert_eq!(k.cycle, [Cycle::Lane, Cycle::Lane], "{bits:#b}");
            assert_eq!(k.surface, surface, "{bits:#b}");
            let mut pieces = Vec::new();
            let n = DVec2::new(0.0, 1.0);
            let seg = (DVec2::ZERO, DVec2::new(60.0, 0.0));
            lay_strip(&mut pieces, &Flat, seg, [n, n], 4.0, &k, (0.0, 60.0));
            let lanes = pieces
                .iter()
                .filter(|p| matches!(p, Piece::Paint { colour, .. } if Some(*colour) == surface))
                .count();
            assert_eq!(lanes, if surface.is_some() { 2 } else { 0 }, "{bits:#b}");
        }
        // Cities' countries mark theirs: Melbourne's and Toronto's green, London's not; a
        // street pack's plain style takes Sydney's green.
        use timefly_core::settlement::city::street_detail::country_style;
        assert!(country_style("Toronto", "Canada", YearCe(2026.0)).green_lanes());
        assert!(country_style("Melbourne", "Australia", YearCe(2026.0)).green_lanes());
        assert!(country_style("Auckland", "New Zealand", YearCe(2026.0)).green_lanes());
        assert!(!country_style("London", "United Kingdom", YearCe(2026.0)).green_lanes());
        let sydney =
            Style(0b0001).with_lanes_of(country_style("Sydney", "Australia", YearCe(2026.0)));
        assert!(sydney.left_hand() && sydney.green_lanes());
        assert!(!Style(0b1001).with_lanes_of(sydney).green_lanes());
    }

    /// A crossing's paint lies over a coloured cycle lane, not level with it, where the two fight.
    #[test]
    fn crossings_lie_over_the_coloured_cycle_lanes() {
        let lowest = |pieces: &[Piece], of: [u8; 3]| {
            let heights: Vec<f32> = pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::Paint { corners, colour } if *colour == of => Some(corners[0].y),
                    _ => None,
                })
                .collect();
            assert!(!heights.is_empty());
            heights.into_iter().fold(f32::INFINITY, f32::min)
        };
        let n = DVec2::new(0.0, 1.0);
        let seg = (DVec2::ZERO, DVec2::new(60.0, 0.0));
        let k = kerbs(8.0, Sides(1 << 4 | 1 << 7), true, Style(0b0010));
        let mut lanes = Vec::new();
        lay_strip(&mut lanes, &Flat, seg, [n, n], 4.0, &k, (0.0, 60.0));
        for markings in [Markings::Zebra, Markings::Lines] {
            let mut bars = Vec::new();
            let at = DVec2::new(30.0, 0.0);
            crossing(&mut bars, &Flat, at, DVec2::X, 4.0, markings);
            assert!(
                lowest(&bars, PAINT) > lowest(&lanes, GREEN_TRACK) + 0.01,
                "{markings:?}"
            );
        }
    }

    #[test]
    fn lay_strip_covers_cycle_lanes_tracks_shared_lanes_and_missing_sidewalks() {
        let n = DVec2::new(0.0, 1.0);
        let seg = (DVec2::ZERO, DVec2::new(60.0, 0.0));

        // Red cycle lane (left, no sidewalk) and shared lane (right, no sidewalk).
        let mut pieces = Vec::new();
        let k = Kerbs {
            sidewalk_m: [0.0, 0.0],
            walked: true,
            cycle: [Cycle::Lane, Cycle::SharedLane],
            cycle_path: false,
            surface: Some(RED_TRACK),
            crossing: None,
            paving: crate::paving::CONCRETE,
            guessed: [false; 2],
        };
        lay_strip(&mut pieces, &Flat, seg, [n, n], 4.0, &k, (0.0, 60.0));
        assert!(
            pieces
                .iter()
                .any(|p| matches!(p, Piece::Paint { colour, .. } if *colour == RED_TRACK))
        );
        // Lane line + symbols on both sides.
        let paint_count = pieces
            .iter()
            .filter(|p| matches!(p, Piece::Paint { colour, .. } if *colour == PAINT))
            .count();
        assert!(paint_count >= 7, "{paint_count}");
        assert!(!pieces.iter().any(|p| matches!(p, Piece::Slab { .. })));

        // Non-red cycle lane leaves out red surfacing.
        let mut plain = Vec::new();
        let plain_k = Kerbs {
            sidewalk_m: [0.0, 0.0],
            walked: true,
            cycle: [Cycle::Lane, Cycle::None],
            cycle_path: false,
            surface: None,
            crossing: None,
            paving: crate::paving::CONCRETE,
            guessed: [false; 2],
        };
        lay_strip(&mut plain, &Flat, seg, [n, n], 4.0, &plain_k, (0.0, 60.0));
        assert!(
            !plain
                .iter()
                .any(|p| matches!(p, Piece::Paint { colour, .. } if *colour == RED_TRACK))
        );
        assert!(
            plain
                .iter()
                .any(|p| matches!(p, Piece::Paint { colour, .. } if *colour == PAINT))
        );

        // Raised cycle tracks (dark and red) with sidewalks stepping up behind them.
        for (surface, track_colour) in [
            (None, TRACK),
            (Some(RED_TRACK), RED_TRACK),
            (Some(GREEN_TRACK), GREEN_TRACK),
        ] {
            let mut pieces = Vec::new();
            let k = Kerbs {
                sidewalk_m: [2.0, 0.0],
                walked: true,
                cycle: [Cycle::Track, Cycle::Track],
                cycle_path: false,
                surface,
                crossing: None,
                paving: SIDEWALK,
                guessed: [false; 2],
            };
            lay_strip(&mut pieces, &Flat, seg, [n, n], 4.0, &k, (0.0, 60.0));
            let tracks: Vec<_> = pieces
                .iter()
                .filter(|p| matches!(p, Piece::Slab { colour, .. } if *colour == track_colour))
                .collect();
            assert_eq!(tracks.len(), 2);
            let walks: Vec<_> = pieces
                .iter()
                .filter_map(|p| match p {
                    Piece::Slab {
                        colour, rise, edge, ..
                    } if paving::is_walk(*colour) => Some((*rise, edge[0].z.abs())),
                    _ => None,
                })
                .collect();
            assert_eq!(walks.len(), 1);
            // Sidewalk sits outside the cycle track and steps up by KERB_M - 0.08.
            assert!((walks[0].0 - (KERB_M as f32 - 0.08)).abs() < 1e-6);
            assert!((walks[0].1 - (4.0 + CYCLE_TRACK_M as f32)).abs() < 1e-5);
        }
    }

    #[test]
    fn signal_street_places_poles_for_every_facing_and_mounting() {
        let street = Street {
            a: DVec2::new(-50.0, 0.0),
            b: DVec2::new(50.0, 0.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: false,
        };
        for (facing, expected_faces, style, pedestrian, want_arm) in [
            (Some(true), 1, Style(0), false, false),
            (Some(false), 1, Style(2), true, true),
            (None, 1, Style(4), true, true),
        ] {
            let mut pieces = Vec::new();
            signal_street(
                &mut pieces,
                &Flat,
                &street,
                DVec2::ZERO,
                facing,
                pedestrian,
                style,
            );
            assert_eq!(pieces.len(), 2);
            for p in &pieces {
                let Piece::Signal {
                    at,
                    reach,
                    faces,
                    pedestrian: ped,
                    ..
                } = p
                else {
                    panic!("{p:?}");
                };
                assert!((at.z.abs() - 4.6).abs() < 1e-5, "{at}");
                assert_eq!(faces.len(), expected_faces);
                assert_eq!(*reach > 0.0, want_arm);
                assert_eq!(!ped.is_empty(), pedestrian);
            }
        }
    }

    #[test]
    fn model_builds_signals_bus_stops_and_flat_slabs() {
        // Signals: Posts (reach 0), MastArms (arm + NA_HEAD), Horizontal (arm + horizontal head).
        let post = Piece::Signal {
            at: Vec3::ZERO,
            arm: 0.0,
            reach: 0.0,
            faces: vec![0.0],
            pedestrian: vec![1.5],
            style: Style(0),
        };
        let post_m = model(&[post], DVec2::ZERO);
        for c in [POLE, HEAD] {
            assert!(!post_m[&c].is_empty(), "{c:?}");
        }
        assert!(!post_m.contains_key(&MAST_POLE));
        assert!(!post_m.contains_key(&NA_HEAD));

        let mast = Piece::Signal {
            at: Vec3::new(10.0, 0.0, 0.0),
            arm: 0.5,
            reach: 4.5,
            faces: vec![0.0, 1.5],
            pedestrian: Vec::new(),
            style: Style(2),
        };
        let mast_m = model(&[mast], DVec2::ZERO);
        for c in [MAST_POLE, NA_HEAD] {
            assert!(!mast_m[&c].is_empty(), "{c:?}");
        }

        let horiz = Piece::Signal {
            at: Vec3::new(20.0, 0.0, 0.0),
            arm: 1.0,
            reach: 4.0,
            faces: vec![0.0],
            pedestrian: vec![0.5],
            style: Style(4),
        };
        let horiz_m = model(&[horiz], DVec2::ZERO);
        for c in [POLE, HEAD] {
            assert!(!horiz_m[&c].is_empty(), "{c:?}");
        }

        // Bus stops: pole-only, shelter without bench, shelter with bench.
        let pole_stop = model(
            &[Piece::BusStop {
                at: Vec3::ZERO,
                facing: 0.0,
                shelter: false,
                bench: false,
            }],
            DVec2::ZERO,
        );
        for c in [SHELTER_FRAME, SIGN, SIGN_FACE] {
            assert!(!pole_stop[&c].is_empty(), "{c:?}");
        }
        assert!(!pole_stop.contains_key(&GLASS));
        assert!(!pole_stop.contains_key(&BENCH));

        let shelter_only = model(
            &[Piece::BusStop {
                at: Vec3::ZERO,
                facing: 0.0,
                shelter: true,
                bench: false,
            }],
            DVec2::ZERO,
        );
        assert!(!shelter_only[&GLASS].is_empty());
        assert!(!shelter_only.contains_key(&BENCH));

        let shelter_bench = model(
            &[Piece::BusStop {
                at: Vec3::ZERO,
                facing: 0.0,
                shelter: true,
                bench: true,
            }],
            DVec2::ZERO,
        );
        assert!(!shelter_bench[&GLASS].is_empty());
        assert!(!shelter_bench[&BENCH].is_empty());

        // Slab with no back drop (`back <= 0.02`, e.g. a cycle track) builds top + kerb only.
        let track = model(
            &[Piece::Slab {
                edge: [Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0)],
                rise: 0.08,
                outer: [Vec3::new(0.0, 0.08, 1.5), Vec3::new(10.0, 0.08, 1.5)],
                back: 0.0,
                quay: false,
                colour: TRACK,
            }],
            DVec2::ZERO,
        );
        assert!(!track[&TRACK].is_empty());
        assert!(!track[&KERB].is_empty());
    }

    #[test]
    fn crossing_signals_deduplicate_near_junction_and_reject_carriageway_poles() {
        let ew = Street {
            a: DVec2::new(-60.0, 0.0),
            b: DVec2::new(60.0, 0.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: false,
        };
        let ns = Street {
            a: DVec2::new(0.0, -60.0),
            b: DVec2::new(0.0, 60.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: false,
        };
        let junction = Junction {
            at: DVec2::ZERO,
            arms: vec![
                Arm {
                    dir: DVec2::X,
                    half: 4.0,
                    inbound: true,
                },
                Arm {
                    dir: -DVec2::X,
                    half: 4.0,
                    inbound: true,
                },
                Arm {
                    dir: DVec2::Y,
                    half: 4.0,
                    inbound: true,
                },
                Arm {
                    dir: -DVec2::Y,
                    half: 4.0,
                    inbound: true,
                },
            ],
        };
        let furniture = vec![
            Placed {
                at: [10.0, 0.0],
                kind: Kind::Crossing {
                    markings: Markings::Zebra,
                    signals: true,
                },
                style: Style(2),
            },
            Placed {
                at: [0.0, 0.0],
                kind: Kind::Signal {
                    facing: None,
                    pedestrian: true,
                },
                style: Style(2),
            },
        ];
        let mut pieces = Vec::new();
        furnish(
            &mut pieces,
            &Flat,
            &furniture,
            (&[ew, ns], &[junction]),
            &|_| Some(Markings::Zebra),
        );
        let poles: Vec<_> = pieces
            .iter()
            .filter_map(|p| match p {
                Piece::Signal { at, .. } => Some(DVec2::new(f64::from(at.x), f64::from(at.z))),
                _ => None,
            })
            .collect();
        // Only the junction's corner poles should exist, never a duplicate crossing pole near (10, 0)
        // and never a pole standing inside either carriageway.
        assert!(!poles.is_empty());
        assert!(
            poles
                .iter()
                .all(|p| p.distance(DVec2::new(10.0, 0.0)) > 2.5)
        );
        assert!(poles.iter().all(|p| p.x.abs() >= 4.15 && p.y.abs() >= 4.15));

        // One-way street mid-block signal emits a single kerb pole.
        let one_way = Street {
            a: DVec2::new(-50.0, 0.0),
            b: DVec2::new(50.0, 0.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: true,
        };
        let mut ow_pieces = Vec::new();
        signal_street(
            &mut ow_pieces,
            &Flat,
            &one_way,
            DVec2::ZERO,
            Some(true),
            false,
            Style(2),
        );
        assert_eq!(ow_pieces.len(), 1);
    }

    #[test]
    fn signal_street_without_facing_aims_at_approaching_traffic_and_na_head_has_dark_back() {
        let two_way = Street {
            a: DVec2::new(-50.0, 0.0),
            b: DVec2::new(50.0, 0.0),
            half: 4.0,
            kerbs: kerbs(8.0, Sides::default(), true, Style::default()),
            one_way: false,
        };
        let mut rh = Vec::new();
        signal_street(&mut rh, &Flat, &two_way, DVec2::ZERO, None, false, Style(2));
        assert_eq!(rh.len(), 2);
        for piece in &rh {
            if let Piece::Signal { at, faces, .. } = piece {
                // On right-hand drive along +X, south kerb (+Z) serves eastbound traffic so faces -X.
                let expected_x = if at.z > 0.0 { -1.0 } else { 1.0 };
                assert_eq!(faces.len(), 1);
                assert!(
                    (faces[0].cos() - expected_x).abs() < 1e-4,
                    "{at:?} {faces:?}"
                );
            }
        }
        let mut lh = Vec::new();
        signal_street(&mut lh, &Flat, &two_way, DVec2::ZERO, None, false, Style(1));
        assert_eq!(lh.len(), 2);
        for piece in &lh {
            if let Piece::Signal { at, faces, .. } = piece {
                // On left-hand drive along +X, north kerb (-Z) serves eastbound traffic so faces -X.
                let expected_x = if at.z < 0.0 { -1.0 } else { 1.0 };
                assert_eq!(faces.len(), 1);
                assert!(
                    (faces[0].cos() - expected_x).abs() < 1e-4,
                    "{at:?} {faces:?}"
                );
            }
        }

        let mut out = HashMap::new();
        signals::poles(&mut out, Vec3::ZERO, 0.0, 0.0, &[0.0], &[], Style(2));
        assert!(out.contains_key(&NA_HEAD));
        assert!(out.contains_key(&HEAD));
        let front_x = out[&NA_HEAD].positions().iter().map(|p| p[0]).sum::<f32>()
            / out[&NA_HEAD].positions().len() as f32;
        let back_x = out[&HEAD].positions().iter().map(|p| p[0]).sum::<f32>()
            / out[&HEAD].positions().len() as f32;
        assert!(
            front_x > back_x,
            "front {front_x} must sit ahead of dark rear {back_x}"
        );
    }
}
