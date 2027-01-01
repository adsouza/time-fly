//! Stands the troughs ([`timefly_core::settlement::troughs`]) of a settlement tile: water and feed
//! in each stockyard, and, before cars, a horse trough outside some of the buildings along the
//! streets, with a couple of horses at it where there is room for them.
//!
//! A street trough stands at the kerb where the building's front leaves room to walk behind it,
//! and otherwise against the wall, beside the door rather than before it. Both are street detail
//! ([`Piece::Trough`]), so they draw near the camera alone.

use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

use bevy_math::{DVec2, Vec3};
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::grid::RegionGrid;
use timefly_core::settlement::architecture::Design;
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::farms::{Livestock, herded};
use timefly_core::settlement::layout::{FORM_MOUND, FORM_PALISADE, FORM_SPHERE};
use timefly_core::settlement::troughs::{
    Holds, STREET_SIZE, Size, horses_carry, make_at, pen_troughs, places,
};
use timefly_core::settlement::{Layout, OrientedRect, Site, SiteCarry};
use timefly_core::terrain::drawn_ground_m;

use crate::street_kit::hash_at;
use crate::survey_types::Piece;
use crate::survey_types::StreetFrontages;
use crate::survey_types::Survey;
use crate::tile_types::{
    BUILDING_EMBED_M, Band, PlacedBuilding, PlatformFace, SettlementSource, city_landmark,
};

/// Street troughs stand at most one to a square this wide (m), in this share of the squares with
/// buildings to stand outside.
const CELL_M: f64 = 125.0;
const CELL_SHARE: f64 = 0.6;
/// How far in from its square's sides a trough is aimed, as a share of the square's width, so that
/// neighbouring squares' troughs stand well apart.
const CELL_MARGIN: f64 = 0.2;
/// How far (m) from there the front it stands before may be.
const AIM_REACH_M: f64 = 40.0;
/// How many of a square's fronts are tried before it goes without.
const TRIES: usize = 12;
/// The gap (m) between a trough and the wall behind it, or the carriageway before it.
const GAP_M: f64 = 0.15;
/// The least room (m) left to walk between a wall and a trough at the kerb.
const WALK_M: f64 = 1.0;
/// How far (m) a building's front may stand back from the street, and the least room for a trough
/// against its wall.
const FRONT_M: std::ops::RangeInclusive<f64> = 0.7..=7.0;
/// How far (m) a house may stand from its street block's edge and still front the street there.
const BLOCK_EDGE_M: f64 = 1.2;
/// The narrowest path (m) of a village that horses go along.
const LANE_M: f64 = 2.5;
/// How far (m) in front of its middle a trough needs clear for people alone, and for horses.
const REACH_M: f64 = 1.5;
pub(crate) const HORSE_REACH_M: f64 = 2.9;
/// How far (m) the ground may rise or fall along a trough, and out to its horses' feet.
const LEVEL_M: f32 = 0.25;
/// How far (m) a trough's middle keeps from a lamp, a pole or a stop.
const POST_M: f64 = 0.6;
/// The rise (m) of a surveyed street's drawn carriageway over the ground
/// ([`crate::street_detail::Ground::road`]).
const ROAD_RISE: f32 = 0.23;

/// The animal kept in a stockyard, or none where none were herded yet.
pub fn pen_animal(grid: &RegionGrid, b: &PlacedBuilding) -> Option<Livestock> {
    if Design::from_form(b.building.form) != Some(Design::Stockyard) {
        return None;
    }
    let (lat, lon) = lat_lon(
        &grid.spec.frame().basis(),
        b.building.footprint.centre.into(),
    );
    let kinds = herded(lat, lon, grid.spec.snapshot);
    (!kinds.is_empty()).then(|| kinds[b.seed as usize % kinds.len()])
}

/// The height (m) that things in the pen `b` stand at where the drawn ground lies at `ground`: on
/// a raised site its platform's top, and otherwise the ground, which a foundation's top fills up
/// where the hill falls away under it.
pub fn pen_floor_m(b: &PlacedBuilding, ground: f32) -> f32 {
    match (b.platform_base_m, b.platform) {
        (_, PlatformFace::Foundation) => ground.max(b.ground_m),
        (Some(_), _) => b.ground_m + BUILDING_EMBED_M,
        (None, _) => ground,
    }
}

fn lat_lon(basis: &FrameBasis, p: DVec2) -> (f64, f64) {
    geo_to_latlon(render_to_geo(basis.local_to_dir(p.x, p.y)))
}

const DEGREE_M: f64 = 111_195.0;

/// The square a present-day `lat`, `lon` (degrees) lies in, and its place (m) on Earth.
fn square(lat: f64, lon: f64) -> ((i64, i64), DVec2) {
    let north = lat * DEGREE_M;
    let row = (north / CELL_M).floor() as i64;
    let east = lon * row_degree_m(row);
    let column = (east / CELL_M).floor() as i64;
    ((row, column), DVec2::new(east, north))
}

/// How wide (m) a degree of longitude is along the middle of a `row` of squares.
fn row_degree_m(row: i64) -> f64 {
    DEGREE_M * ((row as f64 + 0.5) * CELL_M / DEGREE_M).to_radians().cos()
}

/// A roll of the dice for a square, the same wherever the region round it has its middle.
fn roll((row, column): (i64, i64), salt: u32) -> f64 {
    hash_at(DVec2::new(row as f64, column as f64), salt)
}

/// A `roll` as the seed of a choice.
fn seed(roll: f64) -> u32 {
    (roll * f64::from(u32::MAX)) as u32
}

/// Where a square's trough is wanted, and its roll of the dice for how it looks.
#[derive(Clone, Copy, Debug)]
struct Aim {
    at: DVec2,
    roll: f64,
}

/// A square's [`Aim`], and the walls near it, by how far (m) they stand from there.
type Square = (Aim, Vec<(f64, Wall)>);

/// A square, and which of the tile's sites has its buildings there. Each site stands its own: a
/// tile has whole sites, whichever tiles their buildings lie in, so what stands in a square that
/// several share would otherwise go by where the tiles' edges fall.
type Cell = ((i64, i64), usize);

/// A direction (region-local) `yaw` turns `+x` to, and the one it turns `+z` to.
fn axes(yaw: f64) -> (DVec2, DVec2) {
    let (s, c) = yaw.sin_cos();
    (DVec2::new(c, -s), DVec2::new(s, c))
}

/// A tile as placed, which its troughs stand in.
pub(crate) struct Placed<'a> {
    pub source: &'a SettlementSource,
    pub basis: &'a FrameBasis,
    pub survey: &'a Survey,
    pub buildings: &'a [PlacedBuilding],
    /// Where each site's buildings begin among `buildings`, in order.
    pub starts: &'a [usize],
    pub sites: &'a [(Site, Layout)],
}

/// One stretch of a building's wall: its ends and the way out from it.
#[derive(Clone, Copy, Debug)]
struct Wall {
    ends: [DVec2; 2],
    out: DVec2,
    /// It has steps down to the pavement, so a trough goes at the kerb or nowhere.
    steps: bool,
}

/// What a wall fronts: how far (m) off the carriageway begins, where that is known (else the wall
/// stands on the street itself), and how far its surface is drawn over the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Front {
    clear: Option<f64>,
    rise: f32,
}

/// The ways of a tile that a building can front.
struct Ways<'a> {
    surveyed: &'a StreetFrontages,
    /// Villages' lanes and towns' streets, and the edges of the street blocks.
    lanes: StreetFrontages,
    blocks: StreetFrontages,
}

/// What a trough has to keep off besides what [`open_spot`] looks at.
struct Taken {
    /// The placed buildings, the street's posts, and the troughs stood so far.
    standing: SurveyGround,
    /// The pavements, with their rise over the ground.
    pavements: SurveyGround<f32>,
}

/// The ground under those of `street` that are troughs.
pub(crate) fn stood<'a>(street: impl Iterator<Item = &'a Piece>) -> SurveyGround {
    let mut ground = SurveyGround::default();
    for piece in street {
        if let Piece::Trough { at, yaw, size, .. } = piece {
            let rect = OrientedRect {
                centre: [at.x.into(), at.z.into()],
                half: [f64::from(size.length) / 2.0, f64::from(size.width) / 2.0],
                yaw: f64::from(*yaw),
            };
            reserve(&mut ground, &rect);
        }
    }
    ground
}

/// Whether one of the `troughs` stands against the wall before the shop `front`. Shops are dealt
/// out afresh round each region's middle, so they make way for the troughs, which are not.
pub(crate) fn hides(troughs: &SurveyGround, front: &Piece) -> bool {
    let Piece::Shopfront {
        at, facing, width, ..
    } = front
    else {
        return false;
    };
    troughs.overlaps(&OrientedRect {
        centre: [at.x.into(), at.z.into()],
        half: [WALK_M - 0.1, f64::from(*width) / 2.0],
        yaw: f64::from(*facing),
    })
}

/// The troughs of a tile.
pub(crate) fn pieces(tile: &Placed, open: &impl Fn(&OrientedRect, f32) -> bool) -> Vec<Piece> {
    let mut out = tile.in_pens();
    out.extend(tile.on_streets(open));
    out
}

impl Placed<'_> {
    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0)
    }

    fn in_pens(&self) -> Vec<Piece> {
        let mut out = Vec::new();
        for b in self.buildings {
            let Some(kind) = pen_animal(&self.source.grid, b) else {
                continue;
            };
            let f = b.building.footprint;
            let (along, across) = axes(f.yaw);
            let (lat, lon) = lat_lon(self.basis, f.centre.into());
            // Neighbours made theirs alike.
            let seed = seed(roll(square(lat, lon).0, 0x720a));
            for t in pen_troughs(kind, f.half) {
                let p = DVec2::from(f.centre) + along * t.at[0] + across * t.at[1];
                out.push(Piece::Trough {
                    at: v3(p, pen_floor_m(b, self.ground(p))),
                    yaw: (f.yaw + t.yaw) as f32,
                    size: t.size,
                    make: make_at(lat, lon, self.source.grid.spec.snapshot, t.holds, seed),
                    holds: t.holds,
                    horses: Vec::new(),
                });
            }
        }
        out
    }

    fn on_streets(&self, open: &impl Fn(&OrientedRect, f32) -> bool) -> Vec<Piece> {
        let cells = self.walls_by_cell();
        if cells.is_empty() {
            return Vec::new();
        }
        let ways = self.ways();
        let mut taken = self.taken();
        let mut out = Vec::new();
        for (aim, mut walls) in cells.into_values().flatten() {
            walls.sort_by(|a, b| a.0.total_cmp(&b.0));
            let stood = walls
                .iter()
                .filter_map(|(_, w)| Some((w, ways.front(w)?)))
                .take(TRIES)
                .find_map(|(w, front)| self.stand(aim, w, front, &taken, open));
            if let Some((piece, rect)) = stood {
                reserve(&mut taken.standing, &rect);
                reserve(&mut taken.standing, &before(&rect, HORSE_REACH_M));
                out.push(piece);
            }
        }
        out
    }

    /// The walls a trough might stand outside, by square, where the square has one. The nearest
    /// to a spot fixed on Earth is best, so a trough is found again where it was when the region
    /// is laid out round another middle, and its walls a little to one side.
    fn walls_by_cell(&self) -> BTreeMap<Cell, Option<Square>> {
        let mut cells: BTreeMap<Cell, Option<Square>> = BTreeMap::new();
        let mapped = self.mapped_walls().map(|w| (0, w));
        for (site, wall) in self.placed_walls().chain(mapped) {
            let mid = (wall.ends[0] + wall.ends[1]) / 2.0;
            let (lat, lon) = lat_lon(self.basis, mid);
            let (cell, _) = square(lat, lon);
            let square = cells.entry((cell, site)).or_insert_with(|| {
                let aim = self.aim(cell)?;
                Some((aim, Vec::new()))
            });
            if let Some((aim, walls)) = square {
                let far = mid.distance(aim.at);
                if far <= AIM_REACH_M {
                    walls.push((far, wall));
                }
            }
        }
        cells
    }

    /// Where the trough of `cell` goes, if it has one.
    fn aim(&self, cell: (i64, i64)) -> Option<Aim> {
        let within = |salt| CELL_MARGIN + (1.0 - 2.0 * CELL_MARGIN) * roll(cell, salt);
        let lat = (cell.0 as f64 + within(0x7208)) * CELL_M / DEGREE_M;
        let lon = (cell.1 as f64 + within(0x7209)) * CELL_M / row_degree_m(cell.0);
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        let at = self.basis.dir_to_local(dir).map(DVec2::from)?;
        let served = roll(cell, 0x7206) < CELL_SHARE
            && horses_carry(lat, lon, self.source.grid.spec.snapshot);
        served.then(|| Aim {
            at,
            roll: roll(cell, 0x7207),
        })
    }

    /// The walls of the placed buildings, each with its site's number from 1, or 0 for a mapped
    /// building's.
    fn placed_walls(&self) -> impl Iterator<Item = (usize, Wall)> + '_ {
        let hosts = self.buildings.iter().enumerate().filter(|(_, b)| hosts(b));
        hosts.flat_map(|(i, b)| {
            let f = b.building.footprint;
            let c = f.corners().map(DVec2::from);
            let steps = Design::from_form(b.building.form).is_some_and(Design::is_rowhouse);
            let site = self.starts.partition_point(|&start| start <= i);
            (0..4).filter_map(move |k| {
                let wall = Wall::new([c[k], c[(k + 1) % 4]], f.centre.into(), steps)?;
                Some((site, wall))
            })
        })
    }

    fn mapped_walls(&self) -> impl Iterator<Item = Wall> + '_ {
        let solids = self.survey.chunks.values().flat_map(|c| &c.buildings);
        solids
            .filter_map(|s| s.streetfront_outline())
            .flat_map(|(ring, _, _)| {
                let n = ring.len();
                let area: f64 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
                (0..n).filter_map(move |i| {
                    let (a, b) = (ring[i], ring[(i + 1) % n]);
                    // A point on the wall's inner side, whichever way the ring runs.
                    let inner = (a + b) / 2.0 + (b - a).perp() * area.signum();
                    Wall::new([a, b], inner, false)
                })
            })
    }

    fn ways(&self) -> Ways<'_> {
        let mut lanes = StreetFrontages::default();
        let mut blocks = StreetFrontages::default();
        for (site, laid) in self.sites {
            let Some(carry) = SiteCarry::new(self.basis, site) else {
                continue;
            };
            let point = |p| carry.point(self.basis, p).map(DVec2::from);
            for path in laid.paths.iter().filter(|p| p.width_m >= LANE_M) {
                for pair in path.points.windows(2) {
                    if let [Some(a), Some(b)] = [point(pair[0]), point(pair[1])] {
                        lanes.insert(0, a, b, path.width_m / 2.0);
                    }
                }
            }
            for mass in &laid.masses {
                let c = mass.footprint.corners().map(point);
                for k in 0..4 {
                    if let [Some(a), Some(b)] = [c[k], c[(k + 1) % 4]] {
                        blocks.insert(0, a, b, 0.0);
                    }
                }
            }
        }
        Ways {
            surveyed: &self.survey.streets,
            lanes,
            blocks,
        }
    }

    fn taken(&self) -> Taken {
        let mut taken = Taken {
            standing: SurveyGround::default(),
            pavements: SurveyGround::default(),
        };
        for b in self.buildings.iter().filter(|b| b.band != Band::CityBlock) {
            reserve(&mut taken.standing, &b.building.footprint);
        }
        for piece in self.survey.chunks.values().flat_map(|c| &c.street) {
            self.keep_off(piece, &mut taken);
        }
        taken
    }

    /// Notes what a trough makes of a street's other `piece`.
    fn keep_off(&self, piece: &Piece, taken: &mut Taken) {
        let flat = |v: Vec3| DVec2::new(f64::from(v.x), f64::from(v.z));
        match piece {
            Piece::Slab {
                edge, rise, outer, ..
            } => {
                let [a, b] = edge.map(flat);
                let [c, d] = outer.map(flat);
                let over = [(edge[0], a), (edge[1], b)].map(|(v, p)| v.y + rise - self.ground(p));
                let rise = (over[0] + over[1]) / 2.0;
                taken.pavements.insert_with([a, b, d], rise);
                taken.pavements.insert_with([a, d, c], rise);
            }
            Piece::StreetLamp { at, .. }
            | Piece::UtilityPole { at, .. }
            | Piece::Signal { at, .. }
            | Piece::BusStop { at, .. } => {
                let post = OrientedRect {
                    centre: flat(*at).into(),
                    half: [POST_M; 2],
                    yaw: 0.0,
                };
                reserve(&mut taken.standing, &post);
            }
            _ => {}
        }
    }

    /// Stands a trough outside `wall`, with the ground it takes: at the kerb if there is room,
    /// else against the wall, to one side of the wall's middle, that nearer the `aim` first.
    fn stand(
        &self,
        aim: Aim,
        wall: &Wall,
        front: Front,
        taken: &Taken,
        open: &impl Fn(&OrientedRect, f32) -> bool,
    ) -> Option<(Piece, OrientedRect)> {
        let [a, b] = wall.ends;
        let along = (b - a).normalize();
        let quarter = a.distance(b) / 4.0;
        let length = f64::from(STREET_SIZE.length).min(quarter * 2.0 - 0.4);
        let half_width = f64::from(STREET_SIZE.width) / 2.0;
        let kerb = front.clear.map(|clear| clear - GAP_M - half_width);
        let kerb = kerb.filter(|d| d - half_width >= WALK_M);
        let side = quarter.copysign((aim.at - (a + b) / 2.0).dot(along));
        // Its long side runs along the wall, its own +z out to the street.
        let yaw = wall.out.x.atan2(wall.out.y);
        let by_wall = (!wall.steps).then_some(GAP_M + half_width);
        for out in [kerb, by_wall].into_iter().flatten() {
            for side in [side, -side] {
                let at = (a + b) / 2.0 + along * side + wall.out * out;
                let rect = OrientedRect {
                    centre: at.into(),
                    half: [length / 2.0, half_width],
                    yaw,
                };
                if let Some(piece) = self.trough(aim.roll, &rect, front, taken, open) {
                    return Some((piece, rect));
                }
            }
        }
        None
    }

    /// The trough on the ground `rect`, its street on its `+z` side, if nothing is in the way of
    /// it or of those who use it.
    fn trough(
        &self,
        roll: f64,
        rect: &OrientedRect,
        front: Front,
        taken: &Taken,
        open: &impl Fn(&OrientedRect, f32) -> bool,
    ) -> Option<Piece> {
        let (along, out) = axes(rect.yaw);
        let at = DVec2::from(rect.centre);
        let free = |reach: f64| {
            let before = before(rect, reach);
            !taken.standing.overlaps(&before) && !self.survey.blocks.overlaps_outline(&before)
        };
        // A wall on a river or a canal has nobody coming to water a horse.
        let wet = timefly_core::settlement::sites::water_crosses(
            &self.source.grid,
            &before(rect, HORSE_REACH_M),
        ) || self.source.canal_within(at + out * HORSE_REACH_M, 0.5);
        let ends = [-1.0, 1.0].map(|s| self.ground(at + along * s * rect.half[0]));
        if (ends[0] - ends[1]).abs() > LEVEL_M
            || taken.standing.overlaps(rect)
            || wet
            || !free(REACH_M)
            || !open(rect, STREET_SIZE.height)
        {
            return None;
        }
        let y = (ends[0] + ends[1]) / 2.0 + taken.rise(at);
        let count = if roll * 7e3 % 1.0 < 0.7 { 2 } else { 1 };
        let horses = places(Livestock::Horse, rect.half[0] * 2.0, count)
            .into_iter()
            .map(|[u, v]| {
                let p = at + along * u + out * v;
                v3(p, self.ground(p) + self.hoof_rise(p, v, rect, front, taken))
            })
            .filter(|_| free(HORSE_REACH_M))
            .filter(|p| (p.y - y).abs() <= LEVEL_M + ROAD_RISE)
            .collect();
        let (lat, lon) = lat_lon(self.basis, at);
        let age = self.source.grid.spec.snapshot;
        Some(Piece::Trough {
            at: v3(at, y),
            yaw: rect.yaw as f32,
            size: Size {
                length: rect.half[0] as f32 * 2.0,
                ..STREET_SIZE
            },
            make: make_at(lat, lon, age, Holds::Water, seed(roll)),
            holds: Holds::Water,
            horses,
        })
    }

    /// How far (m) what a horse at `p`, `v` m out from the trough on `rect`, stands on is drawn
    /// over the ground: a pavement, or past the kerb the carriageway.
    fn hoof_rise(&self, p: DVec2, v: f64, rect: &OrientedRect, front: Front, taken: &Taken) -> f32 {
        let pavement = taken.rise(p);
        let to_kerb = rect.half[1] + GAP_M;
        if pavement > 0.0 || v < to_kerb {
            pavement
        } else {
            front.rise
        }
    }
}

impl Taken {
    /// The rise (m) of the pavement at `p` over the ground, 0 where there is none.
    fn rise(&self, p: DVec2) -> f32 {
        let pavement = self.pavements.height_near(p.x, p.y, 0.05);
        pavement.unwrap_or(0.0).max(0.0)
    }
}

impl Wall {
    /// The wall between `ends` of the building round `inner`, if a trough fits beside its door.
    fn new(ends: [DVec2; 2], inner: DVec2, steps: bool) -> Option<Self> {
        let [a, b] = ends;
        if a.distance(b) < 3.4 {
            return None;
        }
        let out = (b - a).normalize().perp();
        let out = if out.dot(a - inner) < 0.0 { -out } else { out };
        Some(Self { ends, out, steps })
    }
}

impl Ways<'_> {
    /// What `wall` fronts: the nearest way along it, or its street block's edge.
    fn front(&self, wall: &Wall) -> Option<Front> {
        let nearest = |ways: &StreetFrontages, rise| {
            let clear = clearances(ways, wall, 12.0).filter(|c| FRONT_M.contains(c));
            let clear = clear.min_by(f64::total_cmp)?;
            Some(Front {
                clear: Some(clear),
                rise,
            })
        };
        nearest(self.surveyed, ROAD_RISE)
            .or_else(|| nearest(&self.lanes, 0.02))
            .or_else(|| {
                clearances(&self.blocks, wall, 2.0)
                    .any(|c| c.abs() <= BLOCK_EDGE_M)
                    .then_some(Front {
                        clear: None,
                        rise: 0.02,
                    })
            })
    }
}

/// How far (m) out from the middle of `wall` each of the `ways` running along it within `reach`
/// begins (negative behind it).
fn clearances(ways: &StreetFrontages, wall: &Wall, reach: f64) -> impl Iterator<Item = f64> {
    let [a, b] = wall.ends;
    let (mid, axis, out) = ((a + b) / 2.0, (b - a).normalize(), wall.out);
    ways.beside(mid, reach).filter_map(move |(p, q, half)| {
        let way = (q - p).try_normalize()?;
        let along = (mid - p).dot(way);
        let beside = (-1.0..=p.distance(q) + 1.0).contains(&along);
        (beside && way.dot(axis).abs() > 0.9).then(|| (p + way * along - mid).dot(out) - half)
    })
}

/// Whether troughs stood outside `b`: a house, a shop or an inn, on the ground.
pub(crate) fn hosts(b: &PlacedBuilding) -> bool {
    use Design::*;
    let form = b.building.form;
    let raised = b.platform_base_m.is_some() && b.platform != PlatformFace::Foundation;
    !matches!(b.band, Band::CityBlock | Band::Detached)
        && b.building.height_m >= 3.0
        && !raised
        && !city_landmark(&b.building)
        && !matches!(form, FORM_MOUND | FORM_PALISADE | FORM_SPHERE)
        && Design::from_form(form).is_none_or(|d| {
            matches!(
                d,
                Minka
                    | ChineseHouse
                    | ShopHouse
                    | Hanok
                    | Gatehouse
                    | Mughal
                    | Iwan
                    | Banco
                    | SahelHouse
                    | TimberFrame
                    | TerraceHouse
                    | ParapetHouse
                    | GableHouse
                    | JettyHouse
                    | MansardHouse
                    | TileHouse
                    | Brownstone
                    | MarbleRowhouse
                    | BayHouse
                    | BayPair
            )
        })
}

/// The ground from the middle of a trough on `rect` out to `reach` m before it.
fn before(rect: &OrientedRect, reach: f64) -> OrientedRect {
    let (_, out) = axes(rect.yaw);
    OrientedRect {
        centre: (DVec2::from(rect.centre) + out * reach / 2.0).into(),
        half: [rect.half[0], reach / 2.0],
        yaw: rect.yaw,
    }
}

fn reserve(ground: &mut SurveyGround, rect: &OrientedRect) {
    let [a, b, c, d] = rect.corners().map(DVec2::from);
    ground.insert([a, b, c]);
    ground.insert([a, c, d]);
}

fn v3(p: DVec2, y: f32) -> Vec3 {
    Vec3::new(p.x as f32, y, p.y as f32)
}

/// The yaw of an animal facing a trough turned by `yaw`, from its `+z` side.
pub fn facing(yaw: f32) -> f32 {
    yaw + FRAC_PI_2 as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_in;
    use crate::tiles::{SettlementTileKey, TileLayout, place_settlement_tile};
    use std::sync::Arc;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::Building;
    use timefly_core::settlement::layout::{FORM_HOUSE, FormId, MATERIAL_REED};
    use timefly_core::settlement::troughs::Make;
    use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};

    /// In the Cotswolds, half way up a row of squares.
    const COTSWOLDS: (f64, f64) = (51.8296, -1.8);

    fn rect(at: [f64; 2], half: [f64; 2], yaw: f64) -> OrientedRect {
        OrientedRect {
            centre: at,
            half,
            yaw,
        }
    }

    fn building(form: FormId, footprint: OrientedRect, height_m: f32) -> PlacedBuilding {
        PlacedBuilding {
            building: Building {
                footprint,
                height_m,
                form,
                material: MATERIAL_REED,
            },
            ground_m: 30.0 - BUILDING_EMBED_M,
            seed: 7,
            kit: timefly_core::settlement::KitId(0),
            mesh: 0,
            platform_base_m: None,
            platform: PlatformFace::default(),
            temperate: true,
            band: Band::Any,
            block_offset: [0.0; 3],
            chimney: None,
        }
    }

    /// The troughs among `buildings` and `streets` on flat ground 30 m up, in a square 250 m wide.
    fn among(year: i32, buildings: &[PlacedBuilding], survey: &Survey) -> Vec<Piece> {
        let source = flat_source_in(COTSWOLDS.0, COTSWOLDS.1, 30.0, CalendarYear(year));
        let basis = source.grid.spec.frame().basis();
        pieces(
            &Placed {
                source: &source,
                basis: &basis,
                survey,
                buildings,
                starts: &[],
                sites: &[],
            },
            &|r, h| crate::tiles::open_spot(&source, survey, r, h),
        )
    }

    /// A row of houses 8 m wide and deep along a street `clear` m from their fronts, on its north
    /// side, and what stands among them in 1776.
    fn row(clear: f64, opposite: Option<f64>) -> (Vec<PlacedBuilding>, Vec<Piece>) {
        let mut survey = Survey::default();
        let (a, b) = (DVec2::new(-600.0, 0.0), DVec2::new(600.0, 0.0));
        Arc::make_mut(&mut survey.streets).insert(1, a, b, 3.0);
        let mut buildings = Vec::new();
        for i in -60..=60 {
            let x = f64::from(i) * 9.0;
            let mut side = |z: f64| {
                buildings.push(building(FORM_HOUSE, rect([x, z], [4.0, 4.0], 0.0), 6.0));
            };
            side(-(3.0 + clear + 4.0));
            if let Some(gap) = opposite {
                side(gap + 4.0 - 3.0 - clear);
            }
        }
        let troughs = among(1776, &buildings, &survey);
        (buildings, troughs)
    }

    fn parts(piece: &Piece) -> (OrientedRect, &[Vec3], Vec3) {
        let Piece::Trough {
            at,
            yaw,
            size,
            horses,
            ..
        } = piece
        else {
            panic!("{piece:?} is no trough");
        };
        let half = [f64::from(size.length) / 2.0, f64::from(size.width) / 2.0];
        let r = rect([at.x.into(), at.z.into()], half, f64::from(*yaw));
        (r, horses, *at)
    }

    #[test]
    fn a_street_trough_stands_at_the_kerb_where_there_is_room_to_walk_behind_it() {
        let (_, troughs) = row(4.0, None);
        assert!((2..=8).contains(&troughs.len()), "{}", troughs.len());
        for piece in &troughs {
            let (r, horses, at) = parts(piece);
            assert!((r.centre[1] + 3.0 + GAP_M + 0.3).abs() < 1e-3, "{r:?}");
            assert_eq!(at.y, 30.0);
            assert!((1..=2).contains(&horses.len()));
            for h in horses {
                // In the street, on its surface.
                assert!(h.z > -3.0 && (h.y - 30.0 - ROAD_RISE).abs() < 1e-3, "{h}");
            }
        }
        assert!(troughs.iter().any(|p| parts(p).1.len() == 2));
    }

    #[test]
    fn a_street_trough_stands_by_the_wall_where_the_pavement_is_narrow() {
        let (_, troughs) = row(1.4, None);
        assert!(troughs.len() >= 2);
        for piece in &troughs {
            let z = parts(piece).0.centre[1];
            assert!((z - (-4.4 + GAP_M + 0.3)).abs() < 1e-3, "{z}");
        }
        // A step down from the door leaves no room for one there.
        let steps = building(
            Design::Brownstone.form(),
            rect([0.0, -8.4], [4.0, 4.0], 0.0),
            9.0,
        );
        let wall = Wall::new([DVec2::ZERO, DVec2::X * 8.0], DVec2::Y, true).unwrap();
        assert!(hosts(&steps) && wall.steps && wall.out == -DVec2::Y);
    }

    #[test]
    fn an_alley_has_no_room_for_horses_and_a_blocked_one_no_trough() {
        let (_, troughs) = row(1.4, Some(2.8));
        assert!(!troughs.is_empty() && troughs.iter().all(|p| parts(p).1.is_empty()));
        assert!(row(1.4, Some(1.2)).1.is_empty());
    }

    #[test]
    fn troughs_stand_on_the_pavement_clear_of_poles_and_shops_make_way() {
        let mut taken = Taken {
            standing: SurveyGround::default(),
            pavements: SurveyGround::default(),
        };
        let source = flat_source_in(COTSWOLDS.0, COTSWOLDS.1, 30.0, CalendarYear(1857));
        let basis = source.grid.spec.frame().basis();
        let survey = Survey::default();
        let tile = Placed {
            source: &source,
            basis: &basis,
            survey: &survey,
            buildings: &[],
            starts: &[],
            sites: &[],
        };
        let kerb = |x: f32| [Vec3::new(x, 30.02, 0.0), Vec3::new(x + 20.0, 30.02, 0.0)];
        tile.keep_off(
            &Piece::Slab {
                edge: kerb(0.0),
                rise: 0.15,
                outer: kerb(0.0).map(|p| p + Vec3::new(0.0, 0.15, -3.0)),
                back: 0.17,
                quay: false,
                colour: [0; 3],
            },
            &mut taken,
        );
        assert!((taken.rise(DVec2::new(10.0, -1.0)) - 0.17).abs() < 1e-3);
        assert_eq!(taken.rise(DVec2::new(10.0, 1.0)), 0.0);
        tile.keep_off(
            &Piece::UtilityPole {
                at: Vec3::new(5.0, 30.0, -0.5),
                crossarm: 0.0,
                height: 8.0,
                concrete: false,
            },
            &mut taken,
        );
        let wall = Wall::new(
            [DVec2::new(0.0, -3.0), DVec2::new(20.0, -3.0)],
            DVec2::new(10.0, -8.0),
            false,
        )
        .unwrap();
        let front = Front {
            clear: Some(3.0),
            rise: 0.02,
        };
        // The pole takes the spot at 5 m along, so it stands at 15.
        let stood = |taken: &Taken| {
            let aim = Aim {
                at: DVec2::ZERO,
                roll: 0.0001,
            };
            let (piece, _) = tile.stand(aim, &wall, front, taken, &|r, h| {
                crate::tiles::open_spot(tile.source, tile.survey, r, h)
            })?;
            let (r, horses, at) = parts(&piece);
            assert!((at.y - 30.17).abs() < 1e-3, "on the pavement: {at}");
            assert!(horses.iter().all(|h| (h.y - 30.02).abs() < 1e-3));
            Some(r.centre)
        };
        assert_eq!(stood(&taken).unwrap().map(f64::round), [15.0, 0.0]);
        // With the kerb taken it moves back to the wall, and past that goes without.
        reserve(&mut taken.standing, &rect([15.0, 0.0], [1.0, 1.0], 0.0));
        assert_eq!(stood(&taken).unwrap().map(f64::round), [15.0, -3.0]);
        // A shop's window behind it goes, and one behind a trough at the kerb stays.
        let shop = Piece::Shopfront {
            at: Vec3::new(14.0, 30.0, -3.0),
            facing: -FRAC_PI_2 as f32,
            width: 5.0,
            height: 3.0,
            shop_id: 0,
            lang: None,
            era: ShopEra::Historic,
            emblem: PharmacyEmblem::GreenCross,
            wire_to: None,
            patio: false,
        };
        let hidden = |z: f32| {
            let trough = Piece::Trough {
                at: Vec3::new(15.0, 30.0, z),
                yaw: 0.0,
                size: STREET_SIZE,
                make: Make::Log,
                holds: Holds::Water,
                horses: Vec::new(),
            };
            hides(&super::stood([trough, shop.clone()].iter()), &shop)
        };
        assert!(hidden(-2.55) && !hidden(-1.65));
    }

    #[test]
    fn every_stockyard_has_water_and_feed_at_every_date() {
        let pen = building(
            Design::Stockyard.form(),
            rect([40.0, -20.0], [9.0, 7.0], 0.6),
            1.6,
        );
        for year in [-2000, 1200, 1857, 1991] {
            let troughs = among(year, &[pen], &Survey::default());
            assert_eq!(troughs.len(), 2, "{year}");
            for piece in &troughs {
                let (r, horses, at) = parts(piece);
                assert!(horses.is_empty() && at.y == 30.0);
                for [x, z] in r.corners() {
                    assert!(pen.building.footprint.contains(x, z, 0.0));
                }
            }
        }
        // None where nothing was herded yet.
        assert!(among(-8000, &[pen], &Survey::default()).is_empty());
        assert_eq!(pen_floor_m(&pen, 31.0), 31.0);
        let platform = PlacedBuilding {
            platform_base_m: Some(28.0),
            ..pen
        };
        assert_eq!(pen_floor_m(&platform, 31.0), 30.0);
        let founded = PlacedBuilding {
            platform: PlatformFace::Foundation,
            ..platform
        };
        assert_eq!(pen_floor_m(&founded, 31.0), 31.0);
        assert_eq!(pen_floor_m(&founded, 20.0), founded.ground_m);
    }

    /// The troughs of a tile laid out from scratch on flat ground.
    fn laid(lat: f64, lon: f64, year: i32, [ix, iz]: [i64; 2]) -> (TileLayout, Vec<Piece>) {
        let source = flat_source_in(lat, lon, 30.0, CalendarYear(year));
        let tile = place_settlement_tile(&source, SettlementTileKey { ix, iz });
        let pieces = (tile.survey.chunks.values())
            .flat_map(|c| &c.street)
            .filter(|p| matches!(p, Piece::Trough { .. }))
            .cloned()
            .collect();
        (tile, pieces)
    }

    #[test]
    fn towns_have_horses_drinking_outside_some_houses_before_cars() {
        for (lat, lon, year, least) in [(41.9, 12.49, 117, 100), (39.9, 116.4, 1776, 100)] {
            let (tile, troughs) = laid(lat, lon, year, [0, 0]);
            assert!(troughs.len() >= least, "{lat}: {}", troughs.len());
            let mut houses = SurveyGround::default();
            for b in tile.buildings.iter().filter(|b| b.band != Band::CityBlock) {
                reserve(&mut houses, &b.building.footprint);
            }
            for piece in &troughs {
                let (r, horses, _) = parts(piece);
                assert!(!houses.overlaps(&r), "{r:?} in a house");
                assert!(houses.near(r.centre[0], r.centre[1], 7.5), "{r:?} by none");
                for h in horses {
                    assert!(!houses.near(h.x.into(), h.z.into(), 0.2), "{h}");
                }
                let Piece::Trough { make, .. } = piece else {
                    unreachable!()
                };
                assert!(!matches!(make, Make::Clay | Make::Concrete | Make::Steel));
            }
            let pairs = troughs.iter().filter(|p| parts(p).1.len() == 2).count();
            assert!(pairs * 2 > troughs.len(), "{pairs} of {}", troughs.len());
        }
    }

    #[test]
    fn a_trough_is_found_again_from_another_middle() {
        let (houses, _) = row(4.0, None);
        let mut survey = Survey::default();
        let (a, b) = (DVec2::new(-600.0, 0.0), DVec2::new(600.0, 0.0));
        Arc::make_mut(&mut survey.streets).insert(1, a, b, 3.0);
        let here = among(1776, &houses, &survey);
        // The same street in a region whose middle lies 300 m further east.
        let source = flat_source_in(COTSWOLDS.0, COTSWOLDS.1, 30.0, CalendarYear(1776));
        let basis = source.grid.spec.frame().basis();
        let (lat, lon) = lat_lon(&basis, DVec2::new(300.0, 0.0));
        let source = flat_source_in(lat, lon, 30.0, CalendarYear(1776));
        let moved: Vec<_> = (houses.iter())
            .map(|b| {
                let mut b = *b;
                // And its houses laid a few decimetres off.
                b.building.footprint.centre[0] -= 300.0 - 0.3;
                b
            })
            .collect();
        let mut survey = Survey::default();
        let shift = DVec2::X * 300.0;
        Arc::make_mut(&mut survey.streets).insert(1, a - shift, b - shift, 3.0);
        let there = pieces(
            &Placed {
                source: &source,
                basis: &source.grid.spec.frame().basis(),
                survey: &survey,
                buildings: &moved,
                starts: &[],
                sites: &[],
            },
            &|r, h| crate::tiles::open_spot(&source, &survey, r, h),
        );
        assert!(here.len() >= 2 && here.len() == there.len());
        for piece in &here {
            let (r, horses, _) = parts(piece);
            let again = there.iter().any(|p| {
                let (q, others, _) = parts(p);
                (q.centre[0] + 300.0 - r.centre[0]).abs() < 0.5
                    && others.len() == horses.len()
                    && make(p) == make(piece)
            });
            assert!(again, "{r:?} is gone");
        }
    }

    fn make(piece: &Piece) -> Make {
        let Piece::Trough { make, .. } = piece else {
            panic!("{piece:?} is no trough");
        };
        *make
    }

    /// Flying to a street trough lays the region out round it, where four tiles meet, and it has
    /// to be there still: of eleven aimed at in London, New York and two villages, ten had gone
    /// (renders, 2026-12-28).
    #[test]
    fn a_towns_troughs_are_all_there_from_the_middle_of_one() {
        let year = 117;
        let on_earth = |(lat, lon): (f64, f64), [ix, iz]: [i64; 2]| -> Vec<(DVec2, usize, Make)> {
            let source = flat_source_in(lat, lon, 30.0, CalendarYear(year));
            let basis = source.grid.spec.frame().basis();
            let (_, troughs) = laid(lat, lon, year, [ix, iz]);
            (troughs.iter())
                .map(|p| {
                    let (r, horses, _) = parts(p);
                    let (lat, lon) = lat_lon(&basis, r.centre.into());
                    (DVec2::new(lat, lon), horses.len(), make(p))
                })
                .collect()
        };
        let apart_m = |a: DVec2, b: DVec2| {
            let d = a - b;
            DVec2::new(d.x, d.y * a.x.to_radians().cos()).length() * DEGREE_M
        };
        let first = on_earth((41.9, 12.49), [0, 0]);
        let (middle, ..) = *(first.iter())
            .min_by(|a, b| {
                let from = |p: DVec2| apart_m(p, DVec2::new(41.892, 12.50));
                from(a.0).total_cmp(&from(b.0))
            })
            .unwrap();
        let again: Vec<_> = [[0, 0], [0, -1], [-1, 0], [-1, -1]]
            .into_iter()
            .flat_map(|key| on_earth((middle.x, middle.y), key))
            .collect();
        let near: Vec<_> = (first.iter())
            .filter(|p| apart_m(p.0, middle) < 600.0)
            .collect();
        assert!(near.len() >= 10, "{}", near.len());
        for (at, horses, make) in near {
            let same = again
                .iter()
                .any(|(p, h, m)| apart_m(*p, *at) < 1.0 && h == horses && m == make);
            assert!(same, "the trough {:.0} m off is gone", apart_m(*at, middle));
        }
    }

    #[test]
    fn no_horse_troughs_stand_in_venice_or_once_cars_came() {
        assert!(laid(45.437, 12.335, 1776, [0, 0]).1.is_empty());
        let (houses, _) = row(4.0, None);
        let mut survey = Survey::default();
        let (a, b) = (DVec2::new(-600.0, 0.0), DVec2::new(600.0, 0.0));
        Arc::make_mut(&mut survey.streets).insert(1, a, b, 3.0);
        assert!(!among(1899, &houses, &survey).is_empty());
        assert!(among(1900, &houses, &survey).is_empty());
    }
}
