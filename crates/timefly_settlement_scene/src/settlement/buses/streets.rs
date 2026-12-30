//! The streets that what drives about the fly drives on: those of a [`Town`]'s table, or, for the
//! carts and cars of anywhere else, those the settlement tiles shown lay out
//! ([`timefly_core::transport::buses::laid`]); and the road drawn on them.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Weak;

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::drawn_ground_m;
use timefly_core::transport::buses::carts::Garb;
use timefly_core::transport::buses::drive::Roads;
use timefly_core::transport::buses::kinds::Mix;
use timefly_core::transport::buses::laid::Way;
use timefly_core::transport::buses::{Network, Town};
use timefly_geom::people::Skins;
use timefly_settlement::buses::lands::local_at;
use timefly_settlement::buses::{Locals, seats};
use timefly_settlement::roads::surface::Surface;
use timefly_settlement::survey::CHUNK_M;

use crate::settlement::tiles::{SettlementTileKey, SettlementTiles};
use crate::terrain::TerrainScene;

/// How far (m) the fly goes before it is asked anew which town it is over.
const LOOK_AGAIN_M: f64 = 500.0;
/// The streets of the tiles are put together within this distance (m) of the fly, anew once it has
/// gone so far (m).
const GATHER_M: f64 = 1_600.0;
const GATHER_AGAIN_M: f64 = 300.0;
/// This near the edge (m) of what is put together, a street that ends goes on beyond.
const EDGE_M: f64 = 150.0;
/// The most survey chunks whose road surface is kept.
const MOST_CHUNKS: usize = 64;
/// And how many are looked up afresh in one frame.
const CHUNKS_PER_FRAME: u32 = 2;
/// A strip of road is filed under the chunk that holds its middle: it reaches this far (m) into
/// the next.
const STRIP_REACH_M: f64 = 24.0;
/// A junction has traffic lights where a signal is drawn within this distance (m) of its middle.
const SIGNAL_REACH_M: f64 = 20.0;

type ChunkId = (Entity, IVec2);

/// Whose streets are driven.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Whose {
    Town(Town),
    /// Those the tiles lay out, on the left of them or the right.
    Tiles {
        keeps_left: bool,
    },
}

/// What drives about a place in a year.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Traffic {
    whose: Whose,
    pub mix: Mix,
    pub most: usize,
    pub locals: Locals,
}

impl Traffic {
    /// What drives about `at` (m) in the region of `grid`: the buses or ambulances of a town, or
    /// else the cars without drivers or the carts of the place, where the year had any.
    fn at(at: DVec2, grid: &RegionGrid) -> Option<Traffic> {
        let year = grid.spec.snapshot.year();
        let geo = render_to_geo(grid.spec.frame().local_to_dir(at.x, at.y));
        let (lat, lon) = geo_to_latlon(geo);
        let town = Town::at(lat, lon).map(|town| (town, town.buses(year)));
        let (whose, mix, most) = match town.filter(|(_, mix)| !mix.is_empty()) {
            Some((town, mix)) => (Whose::Town(town), mix, town.most()),
            None => {
                let local = local_at(geo, year)?;
                let keeps_left = local.keeps_left;
                (Whose::Tiles { keeps_left }, local.mix, local.most)
            }
        };
        let drawn = mix.iter().any(|(kind, _)| kind.is_drawn());
        let ridden = mix.iter().any(|(kind, _)| !seats(*kind).is_empty());
        // The search for the nearest town is long.
        let locals = if drawn || ridden {
            Locals::at(geo, year)
        } else {
            Locals {
                garb: Garb::Cap,
                year,
                skins: Skins::EVERYONE,
            }
        };
        Some(Traffic {
            whose,
            mix,
            most,
            locals,
        })
    }
}

/// What drives where the fly was last asked about: the search for the nearest town is long.
pub(in crate::settlement) struct Asked {
    grid: Weak<RegionGrid>,
    at: DVec2,
    found: Option<Traffic>,
}

impl Asked {
    /// What drives about `at`, asked anew only once that is somewhere else.
    pub(super) fn about(
        held: &mut Option<Asked>,
        at: DVec2,
        scene: &TerrainScene,
    ) -> Option<Traffic> {
        let same = |a: &&mut Asked| {
            std::ptr::eq(a.grid.as_ptr(), std::sync::Arc::as_ptr(&scene.grid))
                && a.at.distance(at) < LOOK_AGAIN_M
        };
        if let Some(asked) = held.as_mut().filter(same) {
            return asked.found;
        }
        let found = Traffic::at(at, &scene.grid);
        *held = Some(Asked {
            grid: std::sync::Arc::downgrade(&scene.grid),
            at,
            found,
        });
        found
    }
}

/// The streets driven, and the surface of the road on them.
pub(super) struct Streets {
    whose: Whose,
    laid: Laid,
    surfaces: HashMap<ChunkId, Surface>,
    /// Whether the traffic lights are those of today's map, or only those drawn.
    mapped_lights: bool,
}

/// The streets put together from the tiles about a place.
#[derive(Default)]
struct Laid {
    net: Network,
    painted: Painted,
    /// Where the fly was, and which tiles were shown.
    from: Option<(DVec2, u64)>,
}

/// The streets that are only painted on the ground, by the squares they lie in.
#[derive(Default)]
struct Painted {
    cells: HashMap<IVec2, Vec<Way>>,
}

impl Painted {
    const CELL_M: f64 = 32.0;

    fn of(ways: &[Way]) -> Painted {
        let mut cells: HashMap<IVec2, Vec<Way>> = HashMap::new();
        for way in ways.iter().filter(|w| w.painted) {
            let ([a, b], out) = (way.ends, f64::from(way.half_m));
            let cell = |p: DVec2| (p / Self::CELL_M).floor().as_ivec2();
            let (low, high) = (cell(a.min(b) - out), cell(a.max(b) + out));
            for x in low.x..=high.x {
                for z in low.y..=high.y {
                    cells.entry(IVec2::new(x, z)).or_default().push(*way);
                }
            }
        }
        Painted { cells }
    }

    /// Whether one lies under `at`, going the way of `along` if that is given.
    fn under(&self, at: DVec2, along: Option<DVec2>) -> bool {
        const ALONG: f64 = 0.9;
        let cell = (at / Self::CELL_M).floor().as_ivec2();
        let ways = self.cells.get(&cell).into_iter().flatten();
        ways.into_iter().any(|way| {
            let [a, b] = way.ends;
            let (ahead, length) = (b - a).normalize_and_length();
            let on = a + ahead * (at - a).dot(ahead).clamp(0.0, length);
            on.distance(at) <= f64::from(way.half_m)
                && along.is_none_or(|w| w.dot(ahead).abs() > ALONG)
        })
    }
}

impl Streets {
    pub fn new(traffic: &Traffic, mapped_lights: bool) -> Streets {
        Streets {
            whose: traffic.whose,
            laid: Laid::default(),
            surfaces: HashMap::new(),
            mapped_lights,
        }
    }

    /// Puts the tiles' streets about `eye` together anew if the fly or the tiles have changed.
    /// Returns whether it did.
    pub fn gather(&mut self, eye: DVec2, tiles: &SettlementTiles, basis: &FrameBasis) -> bool {
        let Whose::Tiles { keeps_left } = self.whose else {
            return false;
        };
        let now = tiles.shown_revision;
        let stays =
            |(at, revision): (DVec2, u64)| revision == now && at.distance(eye) < GATHER_AGAIN_M;
        if self.laid.from.is_some_and(stays) {
            return false;
        }
        let near = |w: &&Way| w.ends.iter().any(|p| p.distance(eye) < GATHER_M);
        let mut ways: Vec<Way> = Vec::new();
        for (key, _) in timefly_settlement::tiles::needed_settlement_tiles(eye, GATHER_M) {
            let tile = tiles.shown.get(&key);
            let all = tile.into_iter().flat_map(|t| t.layout.survey.ways.iter());
            ways.extend(all.filter(near));
        }
        let known = (eye, GATHER_M - EDGE_M);
        self.laid = Laid {
            net: Network::laid(&ways, basis, known, keeps_left),
            painted: Painted::of(&ways),
            from: Some((eye, now)),
        };
        true
    }

    /// The streets themselves, and the road drawn on them.
    pub fn driven<'a>(
        &'a mut self,
        tiles: &'a SettlementTiles,
        scene: &'a TerrainScene,
    ) -> (&'a Network, DrawnRoads<'a>) {
        if self.surfaces.len() > MOST_CHUNKS {
            self.surfaces.clear();
        }
        let net = match self.whose {
            Whose::Town(town) => town.streets(),
            Whose::Tiles { .. } => &self.laid.net,
        };
        let roads = DrawnRoads {
            tiles,
            scene,
            painted: &self.laid.painted,
            mapped_lights: self.mapped_lights,
            surfaces: RefCell::new(&mut self.surfaces),
            left: Cell::new(CHUNKS_PER_FRAME),
        };
        (net, roads)
    }
}

/// The road surface of the tiles shown, worked out chunk by chunk as it is asked for.
pub(super) struct DrawnRoads<'a> {
    tiles: &'a SettlementTiles,
    scene: &'a TerrainScene,
    painted: &'a Painted,
    mapped_lights: bool,
    surfaces: RefCell<&'a mut HashMap<ChunkId, Surface>>,
    left: Cell<u32>,
}

impl DrawnRoads<'_> {
    /// Hands the surface of the chunk `cell`, if its tile is shown, to `look`.
    fn chunk<T>(&self, cell: IVec2, look: impl FnOnce(&Surface) -> Option<T>) -> Option<T> {
        let key = SettlementTileKey::containing((cell.as_dvec2() + 0.5) * CHUNK_M);
        let tile = self.tiles.shown.get(&key)?;
        let id = (tile.entity, cell);
        let mut surfaces = self.surfaces.borrow_mut();
        let surface = match surfaces.entry(id) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => {
                self.left.set(self.left.get().checked_sub(1)?);
                let chunk = tile.layout.survey.chunks.get(&(cell.x, cell.y));
                free.insert(chunk.map(Surface::new).unwrap_or_default())
            }
        };
        look(surface)
    }

    /// Hands the surfaces about `at` to `look`, one by one, until it finds something: a strip is
    /// drawn with the chunk its middle lies in.
    fn about<T>(&self, at: DVec2, look: impl Fn(&Surface) -> Option<T>) -> Option<T> {
        let cell = |p: DVec2| (p / CHUNK_M).floor().as_ivec2();
        let here = cell(at);
        self.chunk(here, &look).or_else(|| {
            let (low, high) = (cell(at - STRIP_REACH_M), cell(at + STRIP_REACH_M));
            [
                low,
                high,
                IVec2::new(low.x, high.y),
                IVec2::new(high.x, low.y),
            ]
            .into_iter()
            .filter(|c| *c != here)
            .find_map(|c| self.chunk(c, &look))
        })
    }
}

impl Roads for DrawnRoads<'_> {
    fn height_m(&self, at: DVec2, way: DVec2, from: Option<f64>) -> Option<f64> {
        let drawn = self.about(at, |s| s.height_m(at, way, from));
        drawn.or_else(|| {
            let TerrainScene { grid, settings, .. } = self.scene;
            let ground = || f64::from(drawn_ground_m(grid, settings, at.x, at.y, 0));
            self.painted.under(at, None).then(ground)
        })
    }

    fn runs(&self, at: DVec2, way: DVec2) -> bool {
        self.about(at, |s| s.runs(at, way).then_some(())).is_some()
            || self.painted.under(at, Some(way))
    }

    fn lit(&self, at: DVec2) -> Option<bool> {
        if self.mapped_lights {
            return None;
        }
        let near = |s: &Surface| s.signal_near(at, SIGNAL_REACH_M).then_some(());
        let [low, high] =
            [-SIGNAL_REACH_M, SIGNAL_REACH_M].map(|m| ((at + m) / CHUNK_M).floor().as_ivec2());
        let lit = (low.x..=high.x)
            .flat_map(|x| (low.y..=high.y).map(move |z| IVec2::new(x, z)))
            .any(|cell| self.chunk(cell, near).is_some());
        Some(lit)
    }
}
