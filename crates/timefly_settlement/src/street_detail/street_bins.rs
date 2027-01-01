//! Litter and recycling bins at street corners
//! ([`timefly_core::settlement::city::street_bins`] has each place's designs).
//!
//! [`put_out`] stands them once the lamps, signals, signs, awnings and racks have their places,
//! a few steps from the corner along one of its kerbs, out of the way of the curb ramps. The
//! LinkNYC kiosks ([`super::link_kiosks`]) and the mailboxes ([`super::mailboxes`]) go up just
//! before them, out of the same things' way.
//!
//! In a bin's own frame its opening is on the +x side, toward the walls.

use std::collections::HashMap;
use std::f32::consts::{SQRT_2, TAU};

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::cell_map::CellMap;
use timefly_core::settlement::SiteTile;
use timefly_core::settlement::city::link_kiosks::link_kiosks;
use timefly_core::settlement::city::mailboxes::{MAILBOXES_FROM_CE, mailboxes};
use timefly_core::settlement::city::street_bins::{
    BINS_FROM_CE, Bin, BinPaint, StreetBins, street_bins,
};
use timefly_geom::{Builder, taper};

use super::bicycles::tube;
use super::bike_racks::by_railway;
use super::generic::hash_at;
use super::mailboxes::Squares;
use super::{CYCLE_TRACK_M, Ground, Piece, turn, yaw};
use crate::street_signs::Stand;
use crate::street_signs::corners::{Corner, Crossing};
use crate::street_signs::seat::{BlockEdge, by_square, corner_houses, stands};
use crate::survey::{Chunk, Survey};
use crate::tile_types::{PlacedBuilding, SettlementSource};
use crate::troughs::HORSE_REACH_M;

/// How far (m) from the corner of the kerbs a bin may stand, tried in turn: past the signs and
/// the curb ramps there.
const ALONG_M: [f64; 5] = [3.6, 4.4, 5.2, 6.0, 6.8];
/// How far (m) in from the kerb its middle is, and the pavement it needs from the kerb on.
const IN_M: f64 = 0.55;
const PAVEMENT_M: f64 = 1.5;
/// How far (m) a bin's middle keeps from anything else that stands there.
const CLEAR_M: f64 = 0.55;
/// How far apart (m) a litter bin and the one for recycling beside it stand, and two corners'.
pub(super) const PAIR_M: f64 = 0.75;
const APART_M: f64 = 10.0;

const SALT_CORNER: u32 = 0xB145_0001;
const SALT_SIDE: u32 = 0xB145_0002;
const SALT_PAIR: u32 = 0xB145_0003;

/// A bin with its foot at `at`, its opening toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StreetBin {
    pub at: Vec3,
    pub facing: f32,
    pub bin: Bin,
    pub paint: BinPaint,
    pub recycling: bool,
}

fn flat(p: Vec3) -> DVec2 {
    DVec2::new(f64::from(p.x), f64::from(p.z))
}

/// Something in the way: all within `reach` m of the line between two points.
#[derive(Copy, Clone)]
struct Obstacle([DVec2; 2], f64);

impl Obstacle {
    fn of(piece: &Piece) -> Option<Self> {
        let round = |at: Vec3, reach: f64| Some(Self([flat(at); 2], reach));
        match piece {
            Piece::Signal { at, .. }
            | Piece::StreetLamp { at, .. }
            | Piece::UtilityPole { at, .. } => round(*at, 0.2),
            Piece::BusStop { at, .. } => round(*at, 2.6),
            Piece::StreetSign(sign) => match sign.stand {
                Stand::Post => round(sign.at, 0.2),
                Stand::Board => round(sign.at, 1.0),
                Stand::Wall => None,
            },
            Piece::Canopy(c) => {
                let out = turn(c.facing) * Vec3::X * c.depth;
                Some(Self([flat(c.at), flat(c.at + out)], f64::from(c.half_m())))
            }
            Piece::BikeRack { ends, kind } => Some(Self(ends.map(flat), kind.lay.depth_m() * 0.5)),
            Piece::Mailbox(mailbox) => round(mailbox.at, 0.3),
            Piece::Hydrant(hydrant) => round(hydrant.at, 0.3),
            Piece::LinkKiosk(kiosk) => {
                let (ends, reach) = kiosk.line();
                Some(Self(ends.map(flat), f64::from(reach)))
            }
            Piece::Trough {
                at,
                yaw,
                size,
                horses,
                ..
            } => {
                let side = if horses.is_empty() {
                    0.0
                } else {
                    HORSE_REACH_M as f32
                };
                let horses = *at + turn(*yaw) * Vec3::Z * side;
                Some(Self(
                    [flat(*at), flat(horses)],
                    f64::from(size.length) * 0.5,
                ))
            }
            Piece::CurbRamp { lip, .. } => Some(Self(lip.map(flat), 0.7)),
            _ => None,
        }
    }

    fn clear_of(&self, p: DVec2) -> bool {
        let [a, b] = self.0;
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (a + d * t).distance(p) >= self.1 + CLEAR_M
    }
}

/// A raised strip of pavement or cycle track: its corners round it, at its top.
#[derive(Copy, Clone)]
struct Strip {
    corners: [Vec3; 4],
    pavement: bool,
}

impl Strip {
    fn of(piece: &Piece) -> Option<Self> {
        let Piece::Slab {
            edge,
            rise,
            outer,
            colour,
            ..
        } = piece
        else {
            return None;
        };
        let [a, b] = edge.map(|p| p + Vec3::Y * *rise);
        Some(Self {
            corners: [a, b, outer[1], outer[0]],
            pavement: crate::paving::is_walk(*colour),
        })
    }

    /// Its top's height at `p`, if `p` is on it.
    fn top_at(&self, p: DVec2) -> Option<f32> {
        let [a, b, c, d] = self.corners;
        [[a, b, c], [a, c, d]].into_iter().find_map(|[a, b, c]| {
            let (u, v, w) = (flat(b) - flat(a), flat(c) - flat(a), p - flat(a));
            let area = u.perp_dot(v);
            if area.abs() < 1e-6 {
                return None;
            }
            let (s, t) = (w.perp_dot(v) / area, u.perp_dot(w) / area);
            (s >= 0.0 && t >= 0.0 && s + t <= 1.0)
                .then_some(a.y + (b.y - a.y) * s as f32 + (c.y - a.y) * t as f32)
        })
    }
}

/// What a tile's streets already hold, by squares of [`Around::SQUARE_M`].
#[derive(Default)]
pub(super) struct Around {
    obstacles: CellMap<(i32, i32), Vec<Obstacle>>,
    strips: CellMap<(i32, i32), Vec<Strip>>,
}

impl Around {
    const SQUARE_M: f64 = 16.0;

    fn square(p: DVec2) -> (i32, i32) {
        let c = (p / Self::SQUARE_M).floor();
        (c.x as i32, c.y as i32)
    }

    /// The squares within `reach` m of `points`' bounds.
    fn squares(points: &[DVec2], reach: f64) -> impl Iterator<Item = (i32, i32)> + use<> {
        let low = points
            .iter()
            .copied()
            .reduce(DVec2::min)
            .unwrap_or_default();
        let high = points
            .iter()
            .copied()
            .reduce(DVec2::max)
            .unwrap_or_default();
        let ((x0, z0), (x1, z1)) = (Self::square(low - reach), Self::square(high + reach));
        (x0..=x1).flat_map(move |x| (z0..=z1).map(move |z| (x, z)))
    }

    pub(super) fn of<'a>(chunks: impl Iterator<Item = &'a Chunk>) -> Self {
        let mut around = Self::default();
        for piece in chunks.flat_map(|c| &c.street) {
            around.add(piece);
        }
        around
    }

    fn add(&mut self, piece: &Piece) {
        if let Some(o) = Obstacle::of(piece) {
            for square in Self::squares(&o.0, o.1 + CLEAR_M) {
                self.obstacles.entry(square).or_default().push(o);
            }
        } else if let Some(s) = Strip::of(piece) {
            for square in Self::squares(&s.corners.map(flat), 0.0) {
                self.strips.entry(square).or_default().push(s);
            }
        }
    }

    pub(super) fn free(&self, p: DVec2) -> bool {
        let near = self.obstacles.get(&Self::square(p));
        near.is_none_or(|near| near.iter().all(|o| o.clear_of(p)))
    }

    /// The tops of the raised strips under `p`, and which of them are pavements.
    fn strips(&self, p: DVec2) -> impl Iterator<Item = (f32, bool)> {
        let near = self.strips.get(&Self::square(p)).into_iter().flatten();
        near.filter_map(move |s| s.top_at(p).map(|top| (top, s.pavement)))
    }

    /// Whether a cycle track runs under `p`.
    pub(super) fn on_track(&self, p: DVec2) -> bool {
        self.strips(p).any(|(_, pavement)| !pavement)
    }

    /// The top of the pavement under `p`.
    pub(super) fn pavement(&self, p: DVec2) -> Option<f32> {
        self.strips(p).map(|(top, _)| top).reduce(f32::max)
    }
}

/// What bins, mailboxes and dumpsters are put out by.
pub(super) struct Site<'a, G: Ground> {
    pub(super) ground: &'a G,
    pub(super) around: &'a Around,
    pub(super) clear: &'a dyn Fn(DVec2) -> bool,
}

impl<G: Ground> Site<'_, G> {
    /// The foot of a bin or a mailbox `along` m from `corner` on the kerb of its street `i`, and
    /// the way its opening faces, if it may stand there.
    pub(super) fn foot(&self, corner: &Corner, i: usize, along: f64) -> Option<(Vec3, DVec2)> {
        let dir = corner.ways[i].dir;
        let inward = (corner.out - dir * corner.out.dot(dir)).try_normalize()?;
        let mut kerb = corner.kerb + dir * along;
        if self.around.on_track(kerb + inward * IN_M) {
            kerb += inward * CYCLE_TRACK_M;
        }
        let p = kerb + inward * IN_M;
        let top = match self.around.pavement(p) {
            // Its sidewalk is mapped as a path of its own.
            None => self.ground.ground(p),
            Some(top) => {
                self.around.pavement(kerb + inward * PAVEMENT_M)?;
                top
            }
        };
        let stands = !self.around.on_track(p) && self.around.free(p) && (self.clear)(p);
        stands.then_some((Vec3::new(p.x as f32, top, p.y as f32), inward))
    }

    /// The foot of what stands at `p` by a wall, if it may stand there: where no pavement runs.
    pub(super) fn by_wall(&self, p: DVec2) -> Option<Vec3> {
        let bare = self.around.strips(p).next().is_none();
        let stands = bare && self.around.free(p) && (self.clear)(p);
        stands.then(|| Vec3::new(p.x as f32, self.ground.ground(p), p.y as f32))
    }

    /// The bins of a corner: one for litter and, where `pair`, one for recycling beside it.
    fn at_corner(&self, corner: &Corner, bins: &StreetBins, pair: bool) -> Option<Vec<StreetBin>> {
        let first = usize::from(hash_at(corner.kerb, SALT_SIDE) < 0.5);
        let bin = |(at, facing): (Vec3, DVec2), paint, recycling| StreetBin {
            at,
            facing: yaw(facing),
            bin: bins.bin,
            paint,
            recycling,
        };
        let spots = [first, 1 - first]
            .into_iter()
            .flat_map(|i| ALONG_M.map(|along| (i, along)));
        let litter = |(i, along)| Some(bin(self.foot(corner, i, along)?, bins.paint, false));
        let both = |(i, along)| {
            let paint = bins.recycling.filter(|_| pair)?;
            let beside = self.foot(corner, i, along + PAIR_M)?;
            Some(vec![litter((i, along))?, bin(beside, paint, true)])
        };
        let mut alone = spots.clone();
        spots
            .into_iter()
            .find_map(both)
            .or_else(|| alone.find_map(litter).map(|bin| vec![bin]))
    }
}

/// Puts bins at the corners of `crossings`, `look` telling a place's.
fn place(
    site: &Site<impl Ground>,
    crossings: &[Crossing],
    look: &mut dyn FnMut(DVec2) -> Option<StreetBins>,
) -> Vec<StreetBin> {
    let mut placed: Vec<StreetBin> = Vec::new();
    let mut taken: CellMap<(i32, i32), Vec<DVec2>> = CellMap::default();
    for crossing in crossings {
        let Some(bins) = look(crossing.at) else {
            continue;
        };
        for corner in &crossing.corners {
            if hash_at(corner.kerb, SALT_CORNER) >= bins.corners {
                continue;
            }
            let pair = hash_at(corner.kerb, SALT_PAIR) < bins.paired;
            let Some(put) = site.at_corner(corner, &bins, pair) else {
                continue;
            };
            let p = flat(put[0].at);
            let near = Around::squares(&[p], APART_M).filter_map(|s| taken.get(&s));
            if near.flatten().any(|q| q.distance(p) < APART_M) {
                continue;
            }
            taken.entry(Around::square(p)).or_default().push(p);
            placed.extend(put);
        }
    }
    placed
}

/// The LinkNYC kiosks that the city has in the tile `rect`, each by a kerb near its place.
fn put_up_kiosks(
    survey: &Survey,
    around: &mut Around,
    clear: &dyn Fn(DVec2) -> bool,
    rect: SiteTile,
    (source, ground): (&SettlementSource, &impl Ground),
) -> Vec<Piece> {
    let basis = source.grid.spec.frame().basis();
    let sites = link_kiosks(&basis, source.grid.spec.snapshot.year())
        .filter(|(p, _)| rect.contains(p.x, p.y));
    let mut put = Vec::new();
    for (p, make) in sites {
        let site = Site {
            ground,
            around,
            clear,
        };
        let room = super::link_kiosks::room_m(make);
        let off_stairs = |q, along| !source.works.overlaps_stair(q, along, room);
        let streets = survey.streets.beside(p, super::link_kiosks::STREETS_M);
        let Some(kiosk) = super::link_kiosks::place(&site, (p, make), streets, &off_stairs) else {
            continue;
        };
        let kiosk = Piece::LinkKiosk(kiosk);
        around.add(&kiosk);
        put.push(kiosk);
    }
    put
}

/// Puts up the kiosks, then the mailboxes and then the bins at the `crossings` of the tile `rect`, whose streets
/// are otherwise furnished; mailboxes stand at the corner houses of its `blocks` without
/// pavements too, among its `buildings`.
pub(crate) fn put_out(
    survey: &mut Survey,
    crossings: &[Crossing],
    blocks: &[BlockEdge],
    buildings: &[PlacedBuilding],
    rect: SiteTile,
    source: &SettlementSource,
    ground: &impl Ground,
) {
    let year = source.grid.spec.snapshot.date();
    if year < MAILBOXES_FROM_CE.min(BINS_FROM_CE) || crossings.is_empty() && blocks.is_empty() {
        return;
    }
    let basis = source.grid.spec.frame().basis();
    let mut around = Around::of(survey.chunks.values());
    let clear =
        |p| stands(survey, ground, p) && !by_railway(survey, source.rails.as_deref(), p, 0.3);
    let mut put = put_up_kiosks(survey, &mut around, &clear, rect, (source, ground));
    let site = Site {
        ground,
        around: &around,
        clear: &clear,
    };
    let boxes = super::mailboxes::place(
        &site,
        crossings,
        &corner_houses(survey, buildings, blocks),
        &Squares::of_mailboxes(&basis),
        &|p| rect.contains(p.x, p.y),
        &mut by_square(&basis, |at| mailboxes(at, year)),
    )
    .into_iter()
    .map(Piece::Mailbox);
    for mailbox in boxes {
        around.add(&mailbox);
        put.push(mailbox);
    }
    let site = Site {
        ground,
        around: &around,
        clear: &clear,
    };
    let mut look = by_square(&basis, |at| street_bins(at, year));
    put.extend(
        place(&site, crossings, &mut look)
            .into_iter()
            .map(Piece::StreetBin),
    );
    for piece in put {
        survey.lay_street_piece(piece);
    }
}

const INSIDE: [u8; 3] = [26, 26, 27];
const STEEL: [u8; 3] = [146, 150, 152];
const LINER: [u8; 3] = [196, 202, 200];
const LABEL: [u8; 3] = [236, 238, 234];
const PAPER: [u8; 3] = [228, 224, 214];
const CARD: [u8; 3] = [166, 128, 88];
const CUP: [u8; 3] = [178, 44, 40];

/// A bin of every design in every paint: all the colours they come in.
pub fn one_of_each() -> Vec<Piece> {
    let kinds = Bin::ALL
        .into_iter()
        .flat_map(|bin| BinPaint::ALL.map(|paint| (bin, paint)));
    kinds
        .map(|(bin, paint)| {
            Piece::StreetBin(StreetBin {
                at: Vec3::ZERO,
                facing: 0.0,
                bin,
                paint,
                recycling: true,
            })
        })
        .collect()
}

type Out = HashMap<[u8; 3], Builder>;

/// A round wall `sides` flat, from radius `low` at `y[0]` to `high` at `y[1]`, seen from outside.
fn shell(b: &mut Builder, y: [f32; 2], [low, high]: [f32; 2]) {
    b.sheet(1, 12, |s, t| {
        let r = low + (high - low) * t;
        let a = TAU * s;
        Vec3::new(r * a.cos(), y[0] + (y[1] - y[0]) * t, -r * a.sin())
    });
}

/// A disc of `radius` at height `y`, seen from above.
fn disc(b: &mut Builder, y: f32, radius: f32) {
    let rim = |i: usize| {
        let a = TAU * i as f32 / 12.0;
        Vec3::new(radius * a.cos(), y, -radius * a.sin())
    };
    let mut points = vec![Vec3::Y * y];
    points.extend((0..12).map(rim));
    let faces: Vec<[usize; 3]> = (0..12).map(|i| [0, i + 1, (i + 1) % 12 + 1]).collect();
    b.add(&points, &faces);
}

/// A hoop of steel `radius` m wide at height `y`.
fn hoop(b: &mut Builder, y: f32, radius: f32, thick: f32) {
    let ring: Vec<Vec3> = (0..=12)
        .map(|i| {
            let a = TAU * i as f32 / 12.0;
            Vec3::new(radius * a.cos(), y, radius * a.sin())
        })
        .collect();
    tube(b, &ring, thick * SQRT_2);
}

/// Paper, card and a cup on top of an open bin filled to `y`.
fn rubbish(out: &mut Out, y: f32) {
    for (colour, at, size, spin) in [
        (PAPER, [0.08, 0.02, 0.06], [0.16, 0.07, 0.12], 0.6),
        (CARD, [-0.09, 0.03, 0.05], [0.18, 0.10, 0.10], 2.1),
        (CUP, [0.02, 0.05, -0.10], [0.08, 0.14, 0.08], 1.1),
        (PAPER, [-0.05, 0.01, -0.12], [0.14, 0.05, 0.12], 0.2),
    ] {
        let tilt = Quat::from_euler(bevy_math::EulerRot::YXZ, spin, spin * 0.4, 0.3);
        let at = Vec3::from(at) + Vec3::Y * y;
        out.entry(colour).or_default().cuboid(at, size.into(), tilt);
    }
}

/// Adds `bin` at `at` to `out`.
pub(super) fn bin_model(out: &mut Out, bin: &StreetBin, at: Vec3) {
    let mut own = Out::new();
    let paint = bin.paint.colour();
    match bin.bin {
        Bin::Slatted => slatted(&mut own, paint, 0.0),
        Bin::Wire => wire(&mut own, paint),
        Bin::Lidded => lidded(&mut own, paint),
        Bin::Drum => drum(&mut own, paint),
        Bin::Hooded => hooded(&mut own, paint),
        Bin::Bag => bag(&mut own, paint),
    }
    if bin.recycling {
        let (x, y) = match bin.bin {
            Bin::Hooded => (0.19, 0.58),
            Bin::Bag => (0.27, 0.98),
            _ => (0.30, 0.55),
        };
        let label = Vec3::new(0.03, 0.16, 0.16);
        let plate = own.entry(LABEL).or_default();
        plate.cuboid(Vec3::new(x, y, 0.0), label, Quat::IDENTITY);
    }
    let turn = turn(bin.facing);
    for (colour, part) in own {
        let into = out.entry(colour).or_default();
        into.append_with(&part, |p| at + turn * p);
    }
}

/// Upright slats round a dark bucket, `foot` m off the ground.
fn slatted(out: &mut Out, paint: [u8; 3], foot: f32) {
    let inside = out.entry(INSIDE).or_default();
    shell(inside, [foot + 0.03, foot + 0.80], [0.21, 0.26]);
    disc(inside, foot + 0.70, 0.25);
    let b = out.entry(paint).or_default();
    for i in 0..14 {
        let way = Quat::from_rotation_y(TAU * i as f32 / 14.0);
        let slat = [
            Vec3::new(0.225, foot, 0.0),
            Vec3::new(0.255, foot + 0.55, 0.0),
            Vec3::new(0.31, foot + 0.86, 0.0),
        ];
        tube(b, &slat.map(|p| way * p), 0.022);
    }
    hoop(b, foot + 0.10, 0.245, 0.012);
    hoop(b, foot + 0.62, 0.275, 0.012);
}

/// Wires that cross round a pale bag, full to the brim.
fn wire(out: &mut Out, paint: [u8; 3]) {
    let liner = out.entry(LINER).or_default();
    shell(liner, [0.05, 0.82], [0.21, 0.27]);
    disc(liner, 0.74, 0.27);
    let b = out.entry(paint).or_default();
    let radius = |t: f32| 0.235 + 0.075 * t;
    for i in 0..24 {
        let lean = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = |t: f32| {
            let a = TAU * (i / 2) as f32 / 12.0 + lean * t * 0.55;
            Vec3::new(radius(t) * a.cos(), 0.02 + 0.84 * t, radius(t) * a.sin())
        };
        tube(b, &[at(0.0), at(0.5), at(1.0)], 0.007);
    }
    for t in [0.0, 0.33, 0.66, 1.0] {
        hoop(b, 0.02 + 0.84 * t, radius(t), 0.010);
    }
    rubbish(out, 0.78);
}

/// Slats on a foot under a lid that slopes to its opening.
fn lidded(out: &mut Out, paint: [u8; 3]) {
    slatted(out, paint, 0.14);
    let foot = out.entry(STEEL).or_default();
    taper(foot, Vec3::ZERO, Vec3::Y * 0.14, 0.24, 0.20);
    let lid = out.entry(paint).or_default();
    let tilt = Quat::from_rotation_z(-0.28);
    let middle = Vec3::Y * 1.05;
    let rim: Vec<Vec3> = (0..=12)
        .map(|i| {
            let a = TAU * i as f32 / 12.0;
            middle + tilt * Vec3::new(0.31 * a.cos(), 0.0, 0.31 * a.sin())
        })
        .collect();
    tube(lid, &rim, 0.045);
    // A half cover at the back; the front half is the opening.
    let back = Vec3::new(-0.15, 0.0, 0.0);
    lid.cuboid(middle + tilt * back, Vec3::new(0.30, 0.03, 0.54), tilt);
}

fn drum(out: &mut Out, paint: [u8; 3]) {
    let b = out.entry(paint).or_default();
    shell(b, [0.0, 0.95], [0.29, 0.30]);
    hoop(b, 0.93, 0.30, 0.022);
    hoop(b, 0.12, 0.295, 0.014);
    // The wall's thickness, then the dark below it.
    let wall = out.entry(STEEL).or_default();
    hoop(wall, 0.95, 0.27, 0.014);
    disc(out.entry(INSIDE).or_default(), 0.90, 0.29);
    rubbish(out, 0.88);
}

fn hooded(out: &mut Out, paint: [u8; 3]) {
    let post = out.entry(STEEL).or_default();
    post.prism(
        Vec3::new(-0.21, -0.1, 0.0),
        Vec3::new(-0.21, 1.15, 0.0),
        0.032,
    );
    let b = out.entry(paint).or_default();
    b.cuboid(
        Vec3::new(0.0, 0.58, 0.0),
        Vec3::new(0.34, 0.60, 0.42),
        Quat::IDENTITY,
    );
    // A curved hood on its back, open at the front.
    b.cuboid(
        Vec3::new(-0.13, 0.99, 0.0),
        Vec3::new(0.08, 0.24, 0.42),
        Quat::IDENTITY,
    );
    for z in [-0.2, 0.2] {
        b.cuboid(
            Vec3::new(0.0, 0.98, z),
            Vec3::new(0.30, 0.22, 0.02),
            Quat::IDENTITY,
        );
    }
    b.cuboid(
        Vec3::new(0.0, 1.11, 0.0),
        Vec3::new(0.38, 0.03, 0.44),
        Quat::from_rotation_z(-0.12),
    );
    let inside = out.entry(INSIDE).or_default();
    inside.cuboid(
        Vec3::new(-0.01, 0.97, 0.0),
        Vec3::new(0.26, 0.20, 0.36),
        Quat::IDENTITY,
    );
}

fn bag(out: &mut Out, paint: [u8; 3]) {
    let b = out.entry(paint).or_default();
    b.prism(
        Vec3::new(-0.30, -0.1, 0.0),
        Vec3::new(-0.30, 1.08, 0.0),
        0.035,
    );
    hoop(b, 0.92, 0.25, 0.018);
    // Its lid, held open against the post.
    b.cuboid(
        Vec3::new(-0.24, 1.08, 0.0),
        Vec3::new(0.03, 0.34, 0.44),
        Quat::from_rotation_z(0.15),
    );
    let liner = out.entry(LINER).or_default();
    shell(liner, [0.55, 0.91], [0.25, 0.235]);
    shell(liner, [0.16, 0.55], [0.17, 0.25]);
    disc(liner, 0.74, 0.24);
    rubbish(out, 0.72);
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::{Cycle, KERB_M, Kerbs, lay_strip};
    use super::*;
    use crate::street_signs::corners::Way;

    pub struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
        fn road(&self, _: DVec2) -> f32 {
            0.02
        }
    }

    const BINS: StreetBins = StreetBins {
        bin: Bin::Wire,
        paint: BinPaint::DarkGreen,
        recycling: Some(BinPaint::Blue),
        corners: 1.0,
        paired: 1.0,
    };

    fn crossing() -> Crossing {
        crossing_at(DVec2::ZERO)
    }

    /// The crossing at `at` of two streets 10 m wide.
    pub fn crossing_at(at: DVec2) -> Crossing {
        let corner = |x: f64, z: f64| Corner {
            kerb: at + DVec2::new(x, z) * 5.0,
            out: DVec2::new(x, z).normalize(),
            ways: [DVec2::X * x, DVec2::Y * z].map(|dir| Way {
                dir,
                half: 5.0,
                cell: 0,
            }),
        };
        Crossing {
            at,
            corners: [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .map(|(x, z)| corner(x, z))
                .to_vec(),
        }
    }

    fn arms(walk: f64, cycle: Cycle) -> Vec<Piece> {
        arms_at(DVec2::ZERO, walk, cycle)
    }

    /// The sidewalks of the four arms of the crossing at `at` from 5 m on, `walk` m wide, beyond
    /// `cycle` lanes.
    pub fn arms_at(at: DVec2, walk: f64, cycle: Cycle) -> Vec<Piece> {
        let kerbs = Kerbs {
            sidewalk_m: [walk; 2],
            walked: true,
            cycle: [cycle; 2],
            cycle_path: false,
            surface: None,
            crossing: None,
            paving: crate::paving::CONCRETE,
            guessed: [false; 2],
        };
        let mut pieces = Vec::new();
        for dir in [DVec2::X, DVec2::Y, -DVec2::X, -DVec2::Y] {
            let line = (at + dir * 5.0, at + dir * 60.0);
            let normals = [dir.perp(); 2];
            lay_strip(&mut pieces, &Flat, line, normals, 5.0, &kerbs, (0.0, 60.0));
        }
        pieces
    }

    /// Calls `run` with the site of streets that hold `street`.
    pub fn on_site<T>(
        street: Vec<Piece>,
        clear: &dyn Fn(DVec2) -> bool,
        run: impl FnOnce(&Site<Flat>) -> T,
    ) -> T {
        let chunk = Chunk {
            street,
            ..Default::default()
        };
        let around = Around::of([&chunk].into_iter());
        run(&Site {
            ground: &Flat,
            around: &around,
            clear,
        })
    }

    fn put(street: Vec<Piece>, bins: StreetBins, clear: &dyn Fn(DVec2) -> bool) -> Vec<StreetBin> {
        on_site(street, clear, |site| {
            place(site, &[crossing()], &mut |_| Some(bins))
        })
    }

    /// How far a bin is from the nearer street's middle, and along it from the other's.
    fn off(bin: &StreetBin) -> (f32, f32) {
        let (x, z) = (bin.at.x.abs(), bin.at.z.abs());
        (x.min(z), x.max(z))
    }

    #[test]
    fn each_corner_has_a_pair_on_the_sidewalk_facing_the_walls() {
        let bins = put(arms(3.0, Cycle::None), BINS, &|_| true);
        assert_eq!(bins.len(), 8);
        for pair in bins.chunks(2) {
            assert_eq!([pair[0].recycling, pair[1].recycling], [false, true]);
            assert_ne!(pair[0].paint, pair[1].paint);
            assert!((pair[0].at.distance(pair[1].at) - PAIR_M as f32).abs() < 1e-3);
            for bin in pair {
                let (across, along) = off(bin);
                assert!((across - 5.55).abs() < 1e-3, "{across}");
                assert!((8.0..13.0).contains(&along), "{along}");
                assert!((bin.at.y - 0.02 - KERB_M as f32).abs() < 1e-4, "on top");
                let ahead = bin.at + turn(bin.facing) * Vec3::X;
                assert!(ahead.x.abs().min(ahead.z.abs()) > across, "faces the road");
            }
        }
    }

    #[test]
    fn bins_need_room_to_walk_past_and_keep_off_cycle_tracks() {
        assert!(put(arms(1.3, Cycle::None), BINS, &|_| true).is_empty());
        let beside = put(arms(3.0, Cycle::Track), BINS, &|_| true);
        assert_eq!(beside.len(), 8);
        for bin in &beside {
            assert!((off(bin).0 - 5.55 - CYCLE_TRACK_M as f32).abs() < 1e-3);
        }
        // Where the sidewalk is mapped as a path, they stand on the ground.
        assert!(
            put(Vec::new(), BINS, &|_| true)
                .iter()
                .all(|b| b.at.y == 0.0)
        );
        assert!(put(Vec::new(), BINS, &|_| false).is_empty());
        let none = StreetBins {
            corners: 0.0,
            ..BINS
        };
        assert!(put(arms(3.0, Cycle::None), none, &|_| true).is_empty());
    }

    #[test]
    fn a_bin_moves_on_from_a_post_and_one_alone_fits_where_two_do_not() {
        let mut street = arms(3.0, Cycle::None);
        let lamp = |x: f64, z: f64| Piece::UtilityPole {
            at: Vec3::new(x as f32, 0.0, z as f32),
            crossarm: 0.0,
            height: 9.0,
            concrete: false,
        };
        // At one corner, posts along both kerbs: room for one bin between the first two.
        for along in [8.6, 10.2, 11.0, 11.8] {
            street.extend([lamp(along, 5.55), lamp(5.55, along)]);
        }
        let bins = put(street, BINS, &|_| true);
        let here: Vec<_> = bins
            .iter()
            .filter(|b| b.at.x > 0.0 && b.at.z > 0.0)
            .collect();
        assert_eq!((bins.len(), here.len()), (7, 1));
        let along = off(here[0]).1;
        assert!([8.6f32, 10.2].iter().all(|p| (p - along).abs() >= 0.75));
    }

    #[test]
    fn a_bin_keeps_off_a_mailbox() {
        let mut street = arms(3.0, Cycle::None);
        street.extend([8.6f32, 9.4, 10.2, 11.0].map(|along| {
            Piece::Mailbox(super::super::mailboxes::Mailbox {
                at: Vec3::new(along, 0.17, 5.55),
                facing: 0.0,
                design: timefly_core::settlement::city::mailboxes::MailboxDesign::Pillar,
                paint: timefly_core::settlement::city::mailboxes::MailPaint::Red,
            })
        }));
        let mailboxes: Vec<_> = street.iter().filter_map(Obstacle::of).collect();
        assert_eq!(mailboxes.len(), 4);
        for bin in put(street, BINS, &|_| true) {
            assert!(mailboxes.iter().all(|m| m.clear_of(flat(bin.at))));
        }
    }

    #[test]
    fn a_troughs_horses_have_room_too() {
        use timefly_core::settlement::troughs::{Holds, Make, STREET_SIZE};
        let trough = |horses| Piece::Trough {
            at: Vec3::ZERO,
            yaw: 0.0,
            size: STREET_SIZE,
            make: Make::Stone,
            holds: Holds::Water,
            horses,
        };
        let clear = |horses, p| Obstacle::of(&trough(horses)).unwrap().clear_of(p);
        let behind_it = DVec2::new(0.0, 2.8);
        assert!(clear(Vec::new(), behind_it));
        assert!(!clear(vec![Vec3::Z], behind_it));
        assert!(clear(vec![Vec3::Z], -behind_it));
        assert!(!clear(Vec::new(), DVec2::new(1.1, 0.0)));
    }

    #[test]
    fn every_bin_stands_within_its_foot_and_faces_outward() {
        for piece in one_of_each() {
            let Piece::StreetBin(bin) = piece else {
                panic!("a bin");
            };
            let mut out = Out::new();
            bin_model(&mut out, &bin, Vec3::ZERO);
            let mut faces = 0;
            for part in out.values() {
                faces += part.faces().count();
                for p in part.positions() {
                    let across = p.x.hypot(p.z);
                    assert!(across < 0.45 && p.y > -0.11 && p.y < 1.3, "{bin:?} {p}");
                }
            }
            assert!(faces < 1200, "{:?}: {faces}", bin.bin);
        }
        let mut b = Builder::default();
        shell(&mut b, [0.0, 1.0], [0.2, 0.3]);
        for [p, q, r] in b.faces() {
            let out = (p + q + r) * Vec3::new(1.0, 0.0, 1.0);
            assert!((q - p).cross(r - p).dot(out) > 0.0);
        }
        let mut b = Builder::default();
        disc(&mut b, 1.0, 0.3);
        assert!(b.faces().all(|[p, q, r]| (q - p).cross(r - p).y > 0.0));
    }
}
