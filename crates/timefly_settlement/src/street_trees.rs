//! The trees along a tile's streets and the railings round them
//! ([`timefly_core::settlement::city::street_trees`] says which streets have them).
//!
//! The tile notes a [`Row`] for each side of each street a tree could stand on while its streets
//! are drawn and its blocks paved; the quays of its canals are rows too. Once its houses, lamps, signs and awnings are up, [`plant`]
//! walks every row, evenly spaced from one corner to the next, and moves a tree a step or two
//! along where something is in its way. The trees themselves are drawn with the region's other
//! plants; [`railing`] models what stands round each.

use std::collections::HashMap;

use bevy_math::{DVec2, DVec3, Quat, Vec3};
use timefly_core::cell_map::CellMap;
use timefly_core::deep_time::YearCe;
use timefly_core::landmarks::canals;
use timefly_core::landmarks::marks::QUAY_EDGE_M;
use timefly_core::lookup::examined;
use timefly_core::region::biome::BiomeClass;
use timefly_core::settlement::SiteTile;
use timefly_core::settlement::city::street_detail::{CYCLE_TRACK_M, Cycle, KERB_M};
use timefly_core::settlement::city::street_trees::{
    COMMON_FROM_CE, Guard, StreetTreeKind, StreetTrees,
};
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::sites::{biome_at, drawn_water};
use timefly_core::works::Work;
use timefly_geom::Builder;

use crate::courts::PlacedCourts;
use crate::street_detail::Piece;
use crate::street_detail::shop_props::{PATIO_OUT_M, patio_ends};
use crate::street_kit::{Ground, Kerbs, Street, turn, v3, yaw};
use crate::street_signs::dice;
use crate::street_signs::seat::{BlockEdge, by_square, stands};
use crate::street_signs::walls::each_outline;
use crate::survey::Survey;
use crate::tile_types::{PlacedBuilding, SettlementSource};

/// The narrowest pavement (m) with room for a tree's bed and a person beside it: a side
/// street's ([`timefly_core::settlement::city::street_detail::sidewalk_m`]).
const LEAST_WALK_M: f64 = 2.15;
/// How far (m) from the kerb a trunk stands, its bed just inside the kerb.
const FROM_KERB_M: f64 = 0.75;
/// The least distance (m) between trees along a wide street and along a side street.
const SPACING_M: [f64; 2] = [11.0, 13.0];
/// The free length (m) before a street's corner, where people cross and drivers look.
const CORNER_M: f64 = 8.0;
/// The same for a block's corner, which its rounding pavement already sets back.
const BLOCK_CORNER_M: f64 = 6.0;
/// The steps (m) a tree is moved along its row to find room.
const STEPS_M: [f64; 7] = [0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0];
/// A street is wide from this half width (m): one that carries more than its own houses' traffic.
const WIDE_HALF_M: f64 = 3.25;
/// The least distance (m) between any two trees.
const APART_M: f64 = 7.0;
/// A crown's half width as a share of the tree's height, and how far (m) it may reach over a
/// house's front.
const CROWN: f64 = 0.3;
const OVER_FRONT_M: f64 = 0.6;
/// The heights (m) street trees grow to, and the most under overhead wires.
const HEIGHT_M: [f64; 2] = [5.0, 10.0];
const UNDER_WIRES_M: f64 = 6.8;
/// How far (m) a trunk keeps from a ball court: half its bed and its railing.
const BY_COURT_M: f64 = 1.0;
/// How far (m) a trunk keeps from the middle of a horse at a trough: half its length and the bed's.
const BY_HORSE_M: f64 = 2.2;
/// How far (m) a trunk keeps from the bicycles in a rack: half its bed's length and room to pass.
const BY_RACK_M: f64 = 1.0;
/// How far (m) a trunk keeps from a work's ground, such as a subway stair's: half its bed's length.
const BY_WORK_M: f64 = 0.9;
/// How far (m) from its wall the way out of a tall building's door is kept free.
const TO_KERB_M: f64 = 8.0;
/// How far (m) a trunk keeps from a restaurant's patio, out from the wall and along it: half its
/// bed each way and a little room.
const BY_PATIO_M: [f64; 2] = [0.8, 1.0];
/// The side (m) of the squares things in a tree's way are filed under.
const CELL_M: f64 = 8.0;
/// A railing's style is one neighbourhood's, this wide (m).
const NEIGHBOURHOOD_M: f64 = 400.0;

const SALT_PLANTED: u64 = 0x7EE5_0001;
const SALT_KIND: u64 = 0x7EE5_0002;
const SALT_GUARD: u64 = 0x7EE5_0003;
const SALT_TREE: u64 = 0x7EE5_0004;

/// `dice` in 0..1.
fn unit_dice(p: DVec2, salt: u64) -> f64 {
    (dice(p, salt) >> 11) as f64 / (1u64 << 53) as f64
}

/// A street tree, standing at `at` (the pavement's top) in a railed bed along the street
/// (`facing`, yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreetTree {
    pub at: Vec3,
    pub facing: f32,
    pub kind: StreetTreeKind,
    pub height: f32,
    pub seed: u32,
    pub guard: Guard,
    /// The biome round it.
    pub biome: BiomeClass,
}

/// What a row's trees stand on.
#[derive(Copy, Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Footing {
    /// The raised sidewalk of a mapped street, or of a generated block.
    Sidewalk,
    BlockSidewalk,
    /// The ground beside the carriageway.
    Ground,
    /// The ground by a canal's stone edge.
    Quay,
}

/// A stretch of kerb: from `a` to `b`, `out` pointing off the carriageway (unit), with `walk_m`
/// of pavement.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Kerb {
    a: DVec2,
    b: DVec2,
    out: DVec2,
    walk_m: f64,
}

/// One side of a street from corner to corner, where trees could stand.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Row {
    kerbs: Vec<Kerb>,
    footing: Footing,
    wide: bool,
    corner_m: f64,
    /// Tells its street from others, the same for both sides of a straight one.
    line: DVec2,
}

impl Row {
    fn length_m(&self) -> f64 {
        self.kerbs.iter().map(|k| k.a.distance(k.b)).sum()
    }

    /// The kerb `s` m along the row, and the stretch it is on.
    fn at(&self, mut s: f64) -> Option<(DVec2, &Kerb)> {
        for k in &self.kerbs {
            let len = k.a.distance(k.b);
            if s <= len && len > 0.0 {
                return Some((k.a.lerp(k.b, s / len), k));
            }
            s -= len;
        }
        None
    }

    /// The points along its kerb, `step` m apart with both corners free, each with the way off the
    /// carriageway there (unit).
    pub(crate) fn kerb_points(&self, step: f64) -> impl Iterator<Item = (DVec2, DVec2)> {
        let free = self.length_m() - 2.0 * self.corner_m;
        let count = if free < 0.0 {
            0
        } else {
            (free / step) as usize + 1
        };
        (0..count).filter_map(move |k| {
            let (kerb, stretch) = self.at(self.corner_m + step * k as f64)?;
            Some((kerb, stretch.out))
        })
    }

    pub(crate) fn footing(&self) -> Footing {
        self.footing
    }

    /// Where it begins.
    pub(crate) fn start(&self) -> Option<DVec2> {
        self.kerbs.first().map(|k| k.a)
    }

    /// The places (m along it) of its trees, evenly apart with both corners free.
    fn places(&self) -> impl Iterator<Item = f64> + use<> {
        let free = self.length_m() - 2.0 * self.corner_m;
        let gaps = (free / SPACING_M[usize::from(!self.wide)]).floor();
        let (count, first, step) = if free < 0.0 {
            (0, 0.0, 0.0)
        } else if gaps < 1.0 {
            (1, free * 0.5, 0.0)
        } else {
            (gaps as usize + 1, 0.0, free / gaps)
        };
        let start = self.corner_m + first;
        (0..count).map(move |k| start + step * k as f64)
    }
}

/// A point that is the same for all of a straight street, wherever `a` and `b` lie along it: its
/// bearing and its offset, both rounded, within its square of [`LINE_CELL_M`].
fn line_key(a: DVec2, b: DVec2) -> DVec2 {
    const LINE_CELL_M: f64 = 900.0;
    const BEARINGS: f64 = 15.0;
    const OFFSET_M: f64 = 34.0;
    let middle = (a + b) * 0.5;
    let cell = (middle / LINE_CELL_M).floor();
    let bearing = (b - a).to_angle().rem_euclid(std::f64::consts::PI);
    let turn = (bearing / std::f64::consts::PI * BEARINGS).round() % BEARINGS;
    let across = DVec2::from_angle(turn / BEARINGS * std::f64::consts::PI).perp();
    let offset = ((middle - (cell + 0.5) * LINE_CELL_M).dot(across) / OFFSET_M).round();
    cell * 1000.0 + DVec2::new(turn * 40.0, offset)
}

/// The rows along mapped `streets`: their raised sidewalks, or the ground beside a carriageway
/// whose sidewalks are mapped as paths of their own.
pub(crate) fn rows_of_streets(streets: &[Street]) -> Vec<Row> {
    let mut rows = Vec::new();
    for chain in chains(streets) {
        let (Some(first), Some(last)) = (chain.first(), chain.last()) else {
            continue;
        };
        let line = line_key(first.a, last.b);
        for (side, sign) in [(0, -1.0), (1, 1.0)] {
            let mut open: Option<Row> = None;
            for s in &chain {
                let kerb = side_kerb(s, side, sign);
                if let (Some(row), Some((kerb, footing))) = (&mut open, &kerb)
                    && row.footing == *footing
                {
                    row.kerbs.push(*kerb);
                    continue;
                }
                rows.extend(open.take());
                open = kerb.map(|(kerb, footing)| Row {
                    kerbs: vec![kerb],
                    footing,
                    wide: s.half >= WIDE_HALF_M,
                    corner_m: CORNER_M,
                    line,
                });
            }
            rows.extend(open);
        }
    }
    rows
}

/// The kerb of `s` on one side (0 its left, 1 its right), where a tree has room.
fn side_kerb(s: &Street, side: usize, sign: f64) -> Option<(Kerb, Footing)> {
    let out = (s.b - s.a).try_normalize()?.perp() * sign;
    let track = match s.kerbs.cycle[side] {
        Cycle::Track => CYCLE_TRACK_M,
        _ => 0.0,
    };
    let (walk_m, footing) = if s.kerbs.sidewalk_m[side] >= LEAST_WALK_M {
        (s.kerbs.sidewalk_m[side], Footing::Sidewalk)
    } else if s.kerbs.walked && s.kerbs.sidewalk_m == [0.0; 2] {
        (f64::INFINITY, Footing::Ground)
    } else {
        return None;
    };
    let [a, b] = [s.a, s.b].map(|p| p + out * (s.half + track));
    let kerb = Kerb { a, b, out, walk_m };
    Some((kerb, footing))
}

/// The rows along streets of the years before kerbs: each its two ends and half width (m).
pub(crate) fn rows_of_roads(roads: impl Iterator<Item = (DVec2, DVec2, f64)>) -> Vec<Row> {
    let streets: Vec<_> = roads
        .map(|(a, b, half)| Street {
            a,
            b,
            half,
            kerbs: Kerbs {
                sidewalk_m: [0.0; 2],
                walked: true,
                cycle: [Cycle::None; 2],
                cycle_path: false,
                surface: None,
                crossing: None,
                paving: crate::paving::CONCRETE,
                guessed: [false; 2],
            },
            one_way: false,
        })
        .collect();
    rows_of_streets(&streets)
}

/// The rows along generated blocks' sides, whose pavements are raised from
/// [`COMMON_FROM_CE`] on.
pub(crate) fn rows_of_blocks(edges: &[BlockEdge], year: YearCe) -> Vec<Row> {
    let footing = if year >= COMMON_FROM_CE {
        Footing::BlockSidewalk
    } else {
        Footing::Ground
    };
    edges
        .iter()
        .filter(|&&(.., walk_m)| walk_m >= LEAST_WALK_M)
        .map(|&(a, b, out, walk_m)| {
            let [a, b] = [a, b].map(|p| p + out * walk_m);
            Row {
                kerbs: vec![Kerb {
                    a,
                    b,
                    out: -out,
                    walk_m,
                }],
                footing,
                wide: walk_m >= 3.0 || year < COMMON_FROM_CE,
                corner_m: BLOCK_CORNER_M,
                // Its street's middle, some 5 m out, is the same for the block across it.
                line: line_key(a + out * 5.0, b + out * 5.0),
            }
        })
        .collect()
}

/// The rows along both sides of a city's painted canals ([`canals::Look::painted`]) in `tile`.
fn rows_of_canals<'a>(
    pieces: impl Iterator<Item = &'a canals::Piece>,
    tile: &SiteTile,
) -> Vec<Row> {
    let lo = DVec2::from(tile.min_m);
    let hi = lo + tile.size_m;
    let near =
        |a: DVec2, b: DVec2, r: f64| a.min(b).cmple(hi + r).all() && a.max(b).cmpge(lo - r).all();
    let mut rows = Vec::new();
    for piece in pieces.filter(|p| p.look.painted && p.look.state == canals::State::Water) {
        for sign in [-1.0, 1.0] {
            let mut kerbs = Vec::new();
            for (i, w) in piece.points.windows(2).enumerate() {
                let half = piece.segment_half_widths(i).map(|h| h + QUAY_EDGE_M);
                let kerb = (w[1] - w[0]).try_normalize().map(|along| {
                    let out = along.perp() * sign;
                    let [a, b] = [w[0] + out * half[0], w[1] + out * half[1]];
                    let walk_m = f64::INFINITY;
                    Kerb { a, b, out, walk_m }
                });
                match kerb.filter(|k| near(k.a, k.b, FROM_KERB_M)) {
                    Some(kerb) => kerbs.push(kerb),
                    None => rows.extend(quay_row(&mut kerbs)),
                }
            }
            rows.extend(quay_row(&mut kerbs));
        }
    }
    rows
}

/// The row along the quay `kerbs`, which it takes.
fn quay_row(kerbs: &mut Vec<Kerb>) -> Option<Row> {
    let line = line_key(kerbs.first()?.a, kerbs.last()?.b);
    Some(Row {
        kerbs: std::mem::take(kerbs),
        footing: Footing::Quay,
        wide: true,
        corner_m: 0.0,
        line,
    })
}

/// `streets` joined end to end between junctions, each turned to run with the one before it.
fn chains(streets: &[Street]) -> Vec<Vec<Street>> {
    let node = |p: DVec2| (p * 1000.0).round().as_i64vec2();
    let mut ends: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, s) in streets.iter().enumerate() {
        ends.entry(node(s.a)).or_default().push(i);
        ends.entry(node(s.b)).or_default().push(i);
    }
    let next = |i: usize, p: DVec2| match ends[&node(p)][..] {
        [j, k] if j != k => Some(if j == i { k } else { j }),
        _ => None,
    };
    let mut done = vec![false; streets.len()];
    let mut out = Vec::new();
    for start in 0..streets.len() {
        if done[start] {
            continue;
        }
        // Back to the chain's first street, or once round a ring.
        let (mut i, mut p) = (start, streets[start].a);
        while let Some(j) = next(i, p).filter(|&j| j != start) {
            p = far_end(&streets[j], p);
            i = j;
        }
        let mut chain = Vec::new();
        loop {
            done[i] = true;
            let s = from_end(&streets[i], p);
            p = s.b;
            chain.push(s);
            match next(i, p) {
                Some(j) if !done[j] => i = j,
                _ => break,
            }
        }
        out.push(chain);
    }
    out
}

/// Whether `p` is (to the millimetre) where `s` starts.
fn starts_at(s: &Street, p: DVec2) -> bool {
    s.a.distance_squared(p) <= s.b.distance_squared(p)
}

fn far_end(s: &Street, p: DVec2) -> DVec2 {
    if starts_at(s, p) { s.b } else { s.a }
}

/// `s` turned to start at `p`.
fn from_end(s: &Street, p: DVec2) -> Street {
    if starts_at(s, p) {
        return *s;
    }
    let mut kerbs = s.kerbs;
    kerbs.sidewalk_m.reverse();
    kerbs.cycle.reverse();
    Street {
        a: s.b,
        b: s.a,
        kerbs,
        ..*s
    }
}

/// Something a tree keeps off.
#[derive(Copy, Clone, Debug)]
enum Obstacle {
    /// Anything within `reach` m of `at`.
    Round { at: DVec2, reach: f64 },
    /// The ground before a wall at `at`, out to `deep` m from it and `half` m to each side.
    Way {
        at: DVec2,
        out: DVec2,
        half: f64,
        deep: f64,
    },
}

impl Obstacle {
    fn blocks(&self, p: DVec2) -> bool {
        match *self {
            Self::Round { at, reach } => at.distance_squared(p) < reach * reach,
            Self::Way {
                at,
                out,
                half,
                deep,
            } => {
                let d = p - at;
                (-1.0..deep).contains(&d.dot(out)) && d.perp_dot(out).abs() < half
            }
        }
    }
}

/// What stands on the tile's streets, by square, and its houses' walls.
#[derive(Default)]
struct Taken {
    obstacles: CellMap<(i32, i32), Vec<Obstacle>>,
    walls: CellMap<(i32, i32), Vec<[DVec2; 2]>>,
    wires: CellMap<(i32, i32), ()>,
    /// The tile's ball courts: a tree on their edge would grow through the fence.
    courts: Vec<OrientedRect>,
}

fn cell(p: DVec2) -> (i32, i32) {
    let c = (p / CELL_M).floor().as_ivec2();
    (c.x, c.y)
}

fn cells_round(p: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let (x, z) = cell(p);
    (x - 1..=x + 1).flat_map(move |x| (z - 1..=z + 1).map(move |z| (x, z)))
}

fn flat(p: Vec3) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.z))
}

impl Taken {
    fn file(&mut self, obstacle: Obstacle) {
        let (Obstacle::Round { at, .. } | Obstacle::Way { at, .. }) = obstacle;
        self.obstacles.entry(cell(at)).or_default().push(obstacle);
    }

    fn piece(&mut self, piece: &Piece) {
        let (at, reach) = match piece {
            Piece::Signal { at, .. } => (*at, 2.0),
            Piece::BusStop { at, .. } => (*at, 4.0),
            Piece::StreetLamp { at, .. } => (*at, 2.2),
            Piece::UtilityPole { at, .. } => (*at, 1.8),
            Piece::StreetSign(sign) => (sign.at, 1.8),
            Piece::HighwaySign(sign) => (sign.at, 6.0),
            Piece::CurbRamp { back, .. } => ((back[0] + back[1]) * 0.5, 2.2),
            Piece::Bumpout { base, .. } => ((base[0] + base[1]) * 0.5, 4.0),
            Piece::Trough {
                at, size, horses, ..
            } => {
                for horse in horses {
                    self.file(Obstacle::Round {
                        at: flat(*horse),
                        reach: BY_HORSE_M,
                    });
                }
                (*at, f64::from(size.length) * 0.5 + 1.2)
            }
            Piece::Canopy(door) => {
                let out = turn(door.facing) * Vec3::X;
                self.file(Obstacle::Way {
                    at: flat(door.at),
                    out: DVec2::new(f64::from(out.x), f64::from(out.z)),
                    half: f64::from(door.half_m()) + 1.2,
                    deep: TO_KERB_M,
                });
                return;
            }
            Piece::BikeRack { ends, kind } => {
                let [a, b] = ends.map(flat);
                let reach = kind.lay.depth_m() * 0.5 + BY_RACK_M;
                let steps = (a.distance(b) / reach).ceil().max(1.0);
                for k in 0..=steps as usize {
                    let at = a.lerp(b, k as f64 / steps);
                    self.file(Obstacle::Round { at, reach });
                }
                return;
            }
            Piece::StreetBin(bin) => (bin.at, 1.4),
            Piece::Mailbox(mailbox) => (mailbox.at, 1.6),
            Piece::Hydrant(hydrant) => (hydrant.at, 1.8),
            Piece::Dumpster(dumpster) => (dumpster.at, 2.6),
            Piece::LinkKiosk(kiosk) => (kiosk.at, 2.2),
            Piece::Wire { a, b, .. } => {
                let (a, b) = (flat(*a), flat(*b));
                let steps = (a.distance(b) / (CELL_M * 0.5)).ceil().max(1.0);
                for k in 0..=steps as usize {
                    self.wires.insert(cell(a.lerp(b, k as f64 / steps)), ());
                }
                return;
            }
            Piece::Shopfront {
                at,
                facing,
                width,
                patio: true,
                ..
            } => {
                let turned = turn(*facing);
                let [lo, hi] = patio_ends(*width);
                self.file(Obstacle::Way {
                    at: flat(*at + turned * Vec3::Z * ((lo + hi) * 0.5)),
                    out: flat(turned * Vec3::X),
                    half: f64::from(hi - lo) * 0.5 + BY_PATIO_M[1],
                    deep: f64::from(PATIO_OUT_M) + BY_PATIO_M[0],
                });
                return;
            }
            Piece::Slab { .. }
            | Piece::Paint { .. }
            | Piece::SewerLid { .. }
            | Piece::Shopfront { .. }
            | Piece::StreetTree(_)
            | Piece::Climber(_)
            | Piece::Flag { .. }
            | Piece::Fence { .. } => return,
        };
        self.file(Obstacle::Round {
            at: flat(at),
            reach,
        });
    }

    fn wall(&mut self, a: DVec2, b: DVec2) {
        let steps = (a.distance(b) / (CELL_M * 0.5)).ceil().max(1.0);
        let mut last = None;
        for k in 0..=steps as usize {
            let c = cell(a.lerp(b, k as f64 / steps));
            if last != Some(c) {
                self.walls.entry(c).or_default().push([a, b]);
                last = Some(c);
            }
        }
    }

    fn free(&self, p: DVec2) -> bool {
        let near = cells_round(p)
            .filter_map(|c| self.obstacles.get(&c))
            .flatten();
        let on_court = |court: &OrientedRect| court.contains(p.x, p.y, BY_COURT_M);
        !examined("things by a street tree", near).any(|o| o.blocks(p))
            && !examined("courts by a street tree", &self.courts).any(on_court)
    }

    /// The distance (m) to the nearest wall, at most [`CELL_M`].
    fn wall_m(&self, p: DVec2) -> f64 {
        let near = cells_round(p).filter_map(|c| self.walls.get(&c)).flatten();
        examined("walls by a street tree", near)
            .map(|&[a, b]| {
                let d = b - a;
                let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                (a + d * t).distance(p)
            })
            .fold(CELL_M, f64::min)
    }

    fn under_wires(&self, p: DVec2) -> bool {
        cells_round(p).any(|c| self.wires.contains_key(&c))
    }
}

/// The height (m) of a tree with its trunk `wall_m` from the nearest wall; `None` where even a
/// young one has no room.
fn height_m(wall_m: f64, under_wires: bool, dice: f64) -> Option<f64> {
    let fits = (wall_m + OVER_FRONT_M) / CROWN;
    if fits < HEIGHT_M[0] {
        return None;
    }
    let most = if under_wires {
        UNDER_WIRES_M
    } else {
        HEIGHT_M[1]
    };
    Some((fits.min(most) * (0.82 + 0.18 * dice)).max(HEIGHT_M[0]))
}

/// Plants the tile's streets along the rows the survey has noted, or before raised pavements
/// along its generated `blocks` too, among what already stands there and off its `courts`.
pub(crate) fn plant(
    survey: &mut Survey,
    (buildings, courts): (&[PlacedBuilding], &[PlacedCourts]),
    blocks: &[BlockEdge],
    source: &SettlementSource,
    tile: &SiteTile,
) {
    let age = source.grid.spec.snapshot;
    let year = age.date();
    let mut rows = std::mem::take(&mut survey.tree_rows);
    if !timefly_core::settlement::city::street_trees::any_in(year) {
        return;
    }
    if year < COMMON_FROM_CE {
        rows.extend(rows_of_blocks(blocks, year));
    }
    rows.extend(rows_of_canals(
        source.works.works().iter().filter_map(|w| match w {
            Work::Canal(piece) => Some(piece),
            _ => None,
        }),
        tile,
    ));
    let basis = source.grid.spec.frame().basis();
    let mut planting = by_square(&basis, |at| {
        let (x, z) = basis.dir_to_local(timefly_core::geo::geo_to_render(at))?;
        let biome = biome_at(&source.grid, age, x, z, 0)?;
        let how = timefly_core::settlement::city::street_trees::street_trees(at, year, biome)?;
        Some((how, biome))
    });
    let planted: Vec<(Row, StreetTrees, BiomeClass)> = rows
        .into_iter()
        .filter_map(|row| {
            let (how, biome) = planting(row.kerbs.first()?.a)?;
            let share = how.share[usize::from(!row.wide)];
            let planted = match row.footing {
                Footing::Quay => how.quays,
                _ => unit_dice(row.line, SALT_PLANTED) < share,
            };
            planted.then_some((row, how, biome))
        })
        .collect();
    if planted.is_empty() {
        return;
    }
    let mut taken = Taken {
        courts: courts.iter().map(|c| c.rect).collect(),
        ..Taken::default()
    };
    for piece in survey.chunks.values().flat_map(|c| &c.street) {
        taken.piece(piece);
    }
    each_outline(&survey.chunks, buildings, |outline| {
        for wall in outline.walls() {
            taken.wall(wall.a, wall.b);
        }
    });
    let mut trees = Vec::new();
    for (row, how, biome) in &planted {
        let dice_of_kind = unit_dice(row.line, SALT_KIND);
        let kind = match row.footing {
            Footing::Quay => how.quay_kind(dice_of_kind),
            _ => how.kind(dice_of_kind),
        };
        for s in row.places() {
            let spot = STEPS_M.iter().find_map(|step| {
                let (kerb, k) = row.at(s + step)?;
                let p = kerb + k.out * FROM_KERB_M;
                let (at, height) = room(survey, source, &taken, (row.footing, tile), (p, k))?;
                Some((p, k, at, height))
            });
            let Some((p, k, at, height)) = spot else {
                continue;
            };
            taken.file(Obstacle::Round {
                at: p,
                reach: APART_M,
            });
            trees.push(StreetTree {
                at,
                facing: yaw(k.b - k.a),
                kind,
                height,
                seed: dice(p, SALT_TREE) as u32,
                guard: Guard::of(year, unit_dice((p / NEIGHBOURHOOD_M).floor(), SALT_GUARD)),
                biome: *biome,
            });
        }
    }
    for tree in trees {
        survey.lay_street_piece(Piece::StreetTree(tree));
    }
}

/// Where the foot of a tree at `p` by the kerb `k` stands and the height (m) it grows to; `None`
/// where something is in its way.
fn room(
    survey: &Survey,
    source: &SettlementSource,
    taken: &Taken,
    (footing, tile): (Footing, &SiteTile),
    (p, k): (DVec2, &Kerb),
) -> Option<(Vec3, f32)> {
    // Half the least distance off the tile's edge: the next tile's trees keep theirs too.
    let lo = DVec2::from(tile.min_m) + APART_M * 0.5;
    let hi = DVec2::from(tile.min_m) + tile.size_m - APART_M * 0.5;
    let inside = p.cmpge(lo).all() && p.cmplt(hi).all();
    if !inside || !taken.free(p) || !dry_and_clear(survey, source, footing, p) {
        return None;
    }
    let wall_m = taken.wall_m(p).min(k.walk_m - FROM_KERB_M);
    let height = height_m(wall_m, taken.under_wires(p), unit_dice(p, SALT_TREE))? as f32;
    let y = footing_y(source, footing, p);
    let foot = DVec3::new(p.x, f64::from(y), p.y);
    let by_rails = source.rails.as_ref();
    by_rails
        .is_none_or(|r| r.allows(foot, height))
        .then(|| (v3(p, y), height))
}

/// Whether a tree or a hydrant may stand at `p`: on dry ground off the roads, houses, paths and works, with
/// the sky over it. A canal's quay is ground like any other street's.
pub(crate) fn dry_and_clear(
    survey: &Survey,
    source: &SettlementSource,
    footing: Footing,
    p: DVec2,
) -> bool {
    let ground = crate::roads::grades::SourceGround(source);
    // A quay street climbing to its bridges leaves the strip by the water free.
    let off_deck_m = match footing {
        Footing::Quay => 1.0,
        _ => 3.0,
    };
    stands(survey, &ground, p)
        && (!matches!(footing, Footing::Ground | Footing::Quay)
            || !survey.paths.near(p.x, p.y, 0.7))
        && survey
            .viaduct_levels
            .height_near(p.x, p.y, off_deck_m)
            .is_none()
        && drawn_water(&source.grid, p.x, p.y).is_none()
        && !source.works.reserved_ashore(p.x, p.y, BY_WORK_M)
}

/// The height (m) what stands at `p` stands at: the top of the sidewalk as it is drawn, or the
/// ground.
pub(crate) fn footing_y(source: &SettlementSource, footing: Footing, p: DVec2) -> f32 {
    let street = crate::roads::grades::SourceGround(source);
    match footing {
        Footing::Sidewalk => street.road(p) + KERB_M as f32,
        Footing::BlockSidewalk => crate::tile_types::PaintedGround(source).road(p) + KERB_M as f32,
        Footing::Ground | Footing::Quay => street.ground(p),
    }
}

const IRON: [u8; 3] = [42, 46, 44];
const TIMBER: [u8; 3] = [124, 98, 70];
const SOIL: [u8; 3] = [88, 70, 52];
/// Half the bed's size (m) along the street and across it.
const BED_M: Vec3 = Vec3::new(0.85, 0.0, 0.65);
/// How far (m) the bed's soil shows over the pavement, and how far posts reach into the ground,
/// which can fall away under them.
const SOIL_M: f32 = 0.05;
const FOOT_M: f32 = 0.15;

/// The soil round a street tree's trunk and the low railing round that, relative to `o`.
pub(crate) fn railing(out: &mut HashMap<[u8; 3], Builder>, tree: &StreetTree, o: Vec3) {
    let at = tree.at - o;
    let turned = turn(tree.facing);
    out.entry(SOIL).or_default().cuboid(
        at + Vec3::Y * (SOIL_M - FOOT_M) * 0.5,
        Vec3::new(BED_M.x * 2.0 - 0.06, SOIL_M + FOOT_M, BED_M.z * 2.0 - 0.06),
        turned,
    );
    let colour = match tree.guard {
        Guard::Timber => TIMBER,
        _ => IRON,
    };
    let b = out.entry(colour).or_default();
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, z)| at + turned * Vec3::new(BED_M.x * x, 0.0, BED_M.z * z));
    for k in 0..4 {
        let side = [corners[k], corners[(k + 1) % 4]];
        match tree.guard {
            Guard::Timber => timber(b, side, turned),
            Guard::Hoops => hoops(b, side),
            Guard::Pickets => pickets(b, side, turned),
            Guard::Rails => rails(b, side, turned),
        }
    }
}

/// A thin three-sided bar from `p` to `q`, open at its ends.
fn bar(b: &mut Builder, p: Vec3, q: Vec3, radius: f32) {
    let axis = (q - p).normalize_or(Vec3::Y);
    let u = axis.any_orthonormal_vector();
    let v = axis.cross(u);
    let ring = [0.0f32, 1.0, 2.0].map(|k| {
        let (s, c) = (k * std::f32::consts::TAU / 3.0).sin_cos();
        (u * c + v * s) * radius
    });
    let [r0, r1, r2] = ring;
    b.add(
        &[p + r0, p + r1, p + r2, q + r0, q + r1, q + r2],
        &[
            [0, 1, 4],
            [0, 4, 3],
            [1, 2, 5],
            [1, 5, 4],
            [2, 0, 3],
            [2, 3, 5],
        ],
    );
}

/// A post at `p`, `height` m tall and `thick` m wide.
fn post(b: &mut Builder, p: Vec3, height: f32, thick: f32, turned: Quat) {
    let size = Vec3::new(thick, height + FOOT_M, thick);
    b.cuboid(p + Vec3::Y * (height - FOOT_M) * 0.5, size, turned);
}

fn timber(b: &mut Builder, [p, q]: [Vec3; 2], turned: Quat) {
    post(b, p, 0.62, 0.09, turned);
    let along = Quat::from_rotation_arc(Vec3::X, (q - p).normalize_or(Vec3::X));
    for y in [0.24, 0.5] {
        let size = Vec3::new(p.distance(q), 0.09, 0.03);
        b.cuboid((p + q) * 0.5 + Vec3::Y * y, size, along);
    }
}

/// Bent iron hoops side by side, each overlapping the next.
fn hoops(b: &mut Builder, [p, q]: [Vec3; 2]) {
    const HEIGHT_M: f32 = 0.45;
    let count = (p.distance(q) / 0.6).round().max(1.0);
    let step = (q - p) / count;
    for k in 0..count as usize {
        let (l, r) = (p + step * k as f32, p + step * (k as f32 + 1.0));
        let bend = [
            l - Vec3::Y * FOOT_M,
            l + Vec3::Y * HEIGHT_M * 0.68,
            l.lerp(r, 0.25) + Vec3::Y * HEIGHT_M,
            l.lerp(r, 0.75) + Vec3::Y * HEIGHT_M,
            r + Vec3::Y * HEIGHT_M * 0.68,
            r - Vec3::Y * FOOT_M,
        ];
        for pair in bend.windows(2) {
            bar(b, pair[0], pair[1], 0.022);
        }
    }
}

fn pickets(b: &mut Builder, [p, q]: [Vec3; 2], turned: Quat) {
    post(b, p, 0.56, 0.035, turned);
    for y in [0.12, 0.45] {
        bar(b, p + Vec3::Y * y, q + Vec3::Y * y, 0.02);
    }
    let count = (p.distance(q) / 0.17).round().max(2.0);
    for k in 1..count as usize {
        let at = p.lerp(q, k as f32 / count);
        bar(b, at + Vec3::Y * 0.02, at + Vec3::Y * 0.54, 0.013);
    }
}

fn rails(b: &mut Builder, [p, q]: [Vec3; 2], turned: Quat) {
    post(b, p, 0.5, 0.05, turned);
    b.cuboid(p + Vec3::Y * 0.53, Vec3::splat(0.08), turned);
    for y in [0.2, 0.42] {
        bar(b, p + Vec3::Y * y, q + Vec3::Y * y, 0.026);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_in;
    use timefly_core::deep_time::CalendarYear;

    fn street(a: [f64; 2], b: [f64; 2], sidewalk_m: [f64; 2]) -> Street {
        Street {
            a: a.into(),
            b: b.into(),
            half: 5.0,
            kerbs: Kerbs {
                sidewalk_m,
                walked: true,
                cycle: [Cycle::None; 2],
                cycle_path: false,
                surface: None,
                crossing: None,
                paving: crate::paving::CONCRETE,
                guessed: [false; 2],
            },
            one_way: false,
        }
    }

    /// The trees of a tile with `rows` in central Paris in `year`, among `pieces`.
    fn planted(year: i32, rows: Vec<Row>, pieces: Vec<Piece>) -> Vec<StreetTree> {
        let mut source = flat_source_in(48.86, 2.35, 30.0, CalendarYear(year));
        // The streets are made up, and the city's real stairs to the Métro would lie across them.
        source.works = Default::default();
        let mut survey = Survey::default();
        survey.detail = crate::reach::TileDetail::Street;
        survey.tree_rows = rows;
        for piece in pieces {
            survey.lay_street_piece(piece);
        }
        let tile = SiteTile {
            min_m: [-2000.0; 2],
            size_m: 4000.0,
        };
        plant(&mut survey, (&[], &[]), &[], &source, &tile);
        assert!(survey.tree_rows.is_empty());
        let pieces = survey.chunks.values().flat_map(|c| &c.street);
        pieces
            .filter_map(|p| match p {
                Piece::StreetTree(tree) => Some(*tree),
                _ => None,
            })
            .collect()
    }

    /// Streets 100 m apart, each in three pieces with a slight bend.
    fn town() -> Vec<Street> {
        (0..12)
            .flat_map(|k| {
                let z = f64::from(k) * 100.0 - 600.0;
                let bends = [[0.0, z], [37.0, z], [81.0, z + 3.0], [140.0, z + 3.0]];
                (0..3).map(move |i| street(bends[i], bends[i + 1], [4.0, 4.0]))
            })
            .collect()
    }

    #[test]
    fn trees_stand_evenly_apart_on_both_pavements_and_off_the_corners() {
        let trees = planted(2026, rows_of_streets(&town()), Vec::new());
        assert!(trees.len() > 100, "{}", trees.len());
        for (i, t) in trees.iter().enumerate() {
            let p = flat(t.at);
            let nearest = trees
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, o)| flat(o.at).distance(p))
                .fold(f64::MAX, f64::min);
            assert!((9.0..16.0).contains(&nearest), "{nearest} m at {p}");
            assert!((7.9..=132.1).contains(&p.x), "{p} at a corner");
            assert!((5.0..=10.0).contains(&t.height));
            assert_ne!(t.guard, Guard::Timber);
        }
        // The two sides of a street go together.
        let side = |up: bool| {
            let z = |t: &&StreetTree| (f64::from(t.at.z) + 600.0).rem_euclid(100.0) < 50.0;
            trees.iter().filter(|t| z(t) == up).count()
        };
        assert_eq!(side(true), side(false));
    }

    #[test]
    fn trees_make_way_for_lamps_and_doors() {
        let free = planted(2026, rows_of_streets(&town()), Vec::new());
        let lamps: Vec<Vec3> = free.iter().step_by(3).map(|t| t.at).collect();
        let pieces = lamps.iter().map(|&at| Piece::StreetLamp {
            at,
            facing: 0.0,
            reach: 1.2,
            style: timefly_core::settlement::city::street_detail::lamp_style_in(YearCe(2026.0))
                .unwrap(),
        });
        let trees = planted(2026, rows_of_streets(&town()), pieces.collect());
        assert!(trees.len() * 10 > free.len() * 9, "{} trees", trees.len());
        let clear = |t: &StreetTree| lamps.iter().all(|l| l.distance(t.at) >= 2.19);
        assert!(trees.iter().all(clear));
        let door = Obstacle::Way {
            at: DVec2::ZERO,
            out: DVec2::Y,
            half: 3.0,
            deep: TO_KERB_M,
        };
        assert!(door.blocks(DVec2::new(2.0, 4.0)));
        assert!(!door.blocks(DVec2::new(4.0, 4.0)) && !door.blocks(DVec2::new(0.0, -4.0)));
    }

    #[test]
    fn trees_keep_off_a_ball_court_and_its_fence() {
        let taken = Taken {
            courts: vec![OrientedRect {
                centre: [0.0, 0.0],
                half: [9.0, 18.0],
                yaw: 0.0,
            }],
            ..Taken::default()
        };
        for (x, z, free) in [
            (0.0, 0.0, false),
            (9.8, 10.0, false),
            (10.2, 10.0, true),
            (0.0, 19.2, true),
        ] {
            assert_eq!(taken.free(DVec2::new(x, z)), free, "{x} {z}");
        }
    }

    #[test]
    fn trees_make_way_for_a_trough_and_its_horses() {
        use timefly_core::settlement::troughs::{Holds, Make, STREET_SIZE};
        let mut taken = Taken::default();
        taken.piece(&Piece::Trough {
            at: Vec3::ZERO,
            yaw: 0.0,
            size: STREET_SIZE,
            make: Make::Stone,
            holds: Holds::Water,
            horses: vec![Vec3::Z * 1.5],
        });
        for (x, z, free) in [
            (0.0, -2.0, false),
            (0.0, 3.6, false),
            (0.0, 3.8, true),
            (-2.5, 0.0, true),
        ] {
            assert_eq!(taken.free(DVec2::new(x, z)), free, "{x} {z}");
        }
    }

    #[test]
    fn trees_make_way_for_a_bicycle_rack_from_end_to_end() {
        use crate::street_detail::bike_racks::RackKind;
        use timefly_core::settlement::city::bike_racks::{Cycling, Lay, Rack};
        let kind = RackKind {
            rack: Rack::Staples,
            lay: Lay::Across,
            cycling: Cycling::Much,
            year: 2026,
            variant: 0,
        };
        let mut taken = Taken::default();
        taken.piece(&Piece::BikeRack {
            ends: [Vec3::X * -6.0, Vec3::X * 6.0],
            kind,
        });
        for x in -60..=60 {
            let x = f64::from(x) * 0.1;
            assert!(!taken.free(DVec2::new(x, 1.5)), "{x}");
            assert!(taken.free(DVec2::new(x, 2.0)), "{x}");
        }
        assert!(!taken.free(DVec2::new(7.5, 0.0)));
        assert!(taken.free(DVec2::new(8.0, 0.0)));
    }

    /// A patio takes some of a sidewalk (2.8 m wide at least) but leaves a wide one its trees.
    #[test]
    fn trees_make_way_for_a_restaurants_patio() {
        use timefly_wording::shopfronts::{PharmacyEmblem, ShopEra};
        let taken = |patio| {
            let mut taken = Taken::default();
            taken.piece(&Piece::Shopfront {
                at: Vec3::ZERO,
                facing: 0.0,
                width: 5.0,
                height: 3.5,
                shop_id: 0,
                lang: None,
                era: ShopEra::Modern,
                emblem: PharmacyEmblem::GreenCross,
                wire_to: None,
                patio,
            });
            taken
        };
        for (sidewalk_m, along, free) in [
            (2.8, 0.0, false),
            (3.3, 0.0, false),
            (3.5, 0.0, true),
            (2.8, -3.2, false),
            (2.8, -3.4, true),
            // Before the door, on the other side of it.
            (2.8, 2.4, true),
        ] {
            let p = DVec2::new(sidewalk_m - FROM_KERB_M, along);
            assert_eq!(taken(true).free(p), free, "{sidewalk_m} {along}");
            assert!(taken(false).free(p));
        }
    }

    #[test]
    fn older_streets_are_planted_in_timber_and_only_where_they_were() {
        let roads = || {
            let line = |s: Street| (s.a, s.b, s.half);
            rows_of_roads(town().into_iter().map(line))
        };
        let old = planted(1776, roads(), Vec::new());
        assert!(!old.is_empty());
        assert!(old.iter().all(|t| t.guard == Guard::Timber));
        assert!(old.iter().all(|t| t.kind == StreetTreeKind::Broadleaf));
        assert!(planted(1526, roads(), Vec::new()).is_empty());
    }

    #[test]
    fn a_street_is_one_row_a_side_between_junctions() {
        let mut streets = town();
        // Turned about, the middle piece is still part of its street.
        let s = streets[1];
        (streets[1].a, streets[1].b) = (s.b, s.a);
        let rows = rows_of_streets(&streets[..3]);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.kerbs.len() == 3 && r.wide));
        for r in &rows {
            assert!(r.kerbs.iter().all(|k| k.out.dot(r.kerbs[0].out) > 0.9));
        }
        assert_eq!(rows[0].line, rows[1].line);
        // A crossing street ends them, and a narrow pavement has no row.
        streets.truncate(3);
        streets.push(street([37.0, -600.0], [37.0, -500.0], [1.5, 0.0]));
        assert_eq!(rows_of_streets(&streets).len(), 4);
        // A ring is one row a side too.
        let ring = [[0.0, 0.0], [50.0, 0.0], [50.0, 50.0], [0.0, 50.0]];
        let ring: Vec<_> = (0..4)
            .map(|i| street(ring[i], ring[(i + 1) % 4], [3.0, 3.0]))
            .collect();
        assert_eq!(rows_of_streets(&ring).len(), 2);
    }

    #[test]
    fn a_canal_has_a_row_down_each_quay() {
        let piece = canals::Piece {
            reach: String::new(),
            look: canals::Look {
                state: canals::State::Water,
                width_m: 25.0,
                depth_m: 3.0,
                level_m: None,
                embanked: false,
                painted: true,
                fields_m: 0.0,
                caption: String::new(),
            },
            points: [-900.0, 0.0, 100.0, 900.0]
                .map(|x| DVec2::new(x, 5.0))
                .into(),
            half_widths: Vec::new(),
        };
        let tile = SiteTile {
            min_m: [-50.0; 2],
            size_m: 100.0,
        };
        let rows = rows_of_canals([&piece].into_iter(), &tile);
        assert_eq!(rows.len(), 2);
        for (row, z) in rows.iter().zip([-9.0, 19.0]) {
            // The two stretches that reach the tile.
            assert_eq!(row.kerbs.len(), 2);
            assert!(
                row.kerbs
                    .iter()
                    .all(|k| k.a.y == z && k.out.y == (z - 5.0).signum())
            );
        }
        let mut dry = piece.clone();
        dry.look.state = canals::State::Dry;
        let mut ship_canal = piece;
        ship_canal.look.painted = false;
        assert!(rows_of_canals([&dry, &ship_canal].into_iter(), &tile).is_empty());
    }

    #[test]
    fn a_tree_grows_to_the_room_it_has() {
        assert_eq!(height_m(0.5, false, 0.5), None);
        let close = height_m(1.5, false, 0.5).unwrap();
        let open = height_m(8.0, false, 0.5).unwrap();
        assert!(close < open && open <= HEIGHT_M[1]);
        assert!(height_m(8.0, true, 1.0).unwrap() <= UNDER_WIRES_M);
        let mut taken = Taken::default();
        taken.wall(DVec2::new(-20.0, 3.0), DVec2::new(20.0, 3.0));
        assert_eq!(taken.wall_m(DVec2::ZERO), 3.0);
        assert_eq!(taken.wall_m(DVec2::new(0.0, -30.0)), CELL_M);
    }

    #[test]
    fn a_railing_is_low_light_and_round_the_whole_bed() {
        for guard in Guard::ALL {
            let tree = StreetTree {
                at: Vec3::new(10.0, 2.0, 5.0),
                facing: 0.4,
                kind: StreetTreeKind::Broadleaf,
                height: 9.0,
                seed: 1,
                guard,
                biome: BiomeClass::TemperateBroadleaf,
            };
            let mut out = HashMap::new();
            railing(&mut out, &tree, Vec3::ZERO);
            let faces: usize = out.values().map(|b| b.faces().count()).sum();
            assert!(faces <= 320, "{guard:?}: {faces}");
            let colour = if guard == Guard::Timber { TIMBER } else { IRON };
            let local: Vec<Vec3> = out[&colour]
                .faces()
                .flatten()
                .map(|p| turn(-tree.facing) * (p - tree.at))
                .collect();
            let max = local.iter().copied().fold(Vec3::MIN, Vec3::max);
            let min = local.iter().copied().fold(Vec3::MAX, Vec3::min);
            assert!((0.4..0.7).contains(&max.y), "{guard:?}: {max}");
            assert!(min.x < -0.83 && max.x > 0.83 && min.z < -0.63 && max.z > 0.63);
            assert!(local.iter().all(|p| p.x.abs() > 0.75 || p.z.abs() > 0.55));
        }
    }
}
