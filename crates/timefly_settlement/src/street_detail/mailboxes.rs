//! Postal mailboxes along the kerbs ([`timefly_core::settlement::city::mailboxes`] has each
//! place's designs).
//!
//! One stands in a square of the city, or none: at the corner nearest a spot that is fixed on
//! Earth ([`Squares`]), so that it is there again when the player comes back to the city from
//! elsewhere. It stands farther along the kerb than the corner's bins, which go out after it
//! ([`super::street_bins::put_out`]).
//!
//! In a town whose lanes have no kerbs (Tokyo's of 1929) it stands against a corner house
//! instead.
//!
//! In a mailbox's own frame its slot is on the +x side: from a kerb toward the walls, from a wall
//! toward the lane.

use std::collections::{BTreeMap, HashMap};
use std::f32::consts::{PI, TAU};

use bevy_math::{DVec2, Quat, Vec3};
use timefly_core::geo::{geo_to_latlon, geo_to_render, latlon_to_geo, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::settlement::city::mailboxes::{MailPaint, MailboxDesign, Mailboxes};
use timefly_geom::Builder;

use super::generic::hash_at;
use super::street_bins::{PAIR_M, Site};
use super::{Ground, Piece, turn, yaw};
use crate::street_signs::corners::Crossing;
use crate::street_signs::walls::WallEnd;

/// A mailbox stands at most one to a square of this side (m).
const SQUARE_M: f64 = 220.0;
/// How far in from its square's sides one is aimed, as a share of the side, so that those of
/// neighbouring squares stand well apart.
const MARGIN: f64 = 0.2;
/// How far (m) from the corner of the kerbs one may stand, tried in turn: past the bins there.
const ALONG_M: [f64; 6] = [8.6, 9.6, 10.6, 11.8, 13.0, 14.5];

/// How far (m) a mailbox at a wall stands from the end of the wall, and out from it.
const WALL_ALONG_M: f64 = 1.2;
const WALL_OFF_M: f64 = 0.45;

/// How near (m) its aim a spot past the edge of its tile must lie: another tile, whose ground it
/// is on, has the first claim to the square.
const OVERHANG_M: f64 = 45.0;

const SALT_EAST: u32 = 0x4D41_0001;
const SALT_NORTH: u32 = 0x4D41_0002;
const SALT_HAS: u32 = 0x4D41_0003;
const SALT_SIDE: u32 = 0x4D41_0004;

const DEGREE_M: f64 = 111_195.0;

/// A mailbox with its foot at `at`, its slot toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mailbox {
    pub at: Vec3,
    pub facing: f32,
    pub design: MailboxDesign,
    pub paint: MailPaint,
}

/// A square's row, north from the equator, and its place in the row, east from Greenwich.
pub(super) type Square = (i64, i64);

/// The squares of the Earth that each have a mailbox, or something else of which a square has
/// one, as a region lies over them.
pub(super) struct Squares<'a> {
    basis: &'a FrameBasis,
    side_m: f64,
}

impl<'a> Squares<'a> {
    /// Those `side_m` m to a side.
    pub(super) fn new(basis: &'a FrameBasis, side_m: f64) -> Self {
        Self { basis, side_m }
    }

    /// The mailboxes'.
    pub(super) fn of_mailboxes(basis: &'a FrameBasis) -> Self {
        Self::new(basis, SQUARE_M)
    }

    /// How wide (m) a degree of longitude is along the middle of a row.
    fn row_degree_m(&self, row: i64) -> f64 {
        let middle = (row as f64 + 0.5) * self.side_m / DEGREE_M;
        DEGREE_M * middle.to_radians().cos().max(0.01)
    }

    /// The square `p` lies in.
    pub(super) fn of(&self, p: DVec2) -> Square {
        let (lat, lon) = geo_to_latlon(render_to_geo(self.basis.local_to_dir(p.x, p.y)));
        let row = (lat * DEGREE_M / self.side_m).floor() as i64;
        (
            row,
            (lon * self.row_degree_m(row) / self.side_m).floor() as i64,
        )
    }

    /// A roll of the dice (0 to 1) for a square, the same in every region.
    pub(super) fn roll((row, column): Square, salt: u32) -> f64 {
        hash_at(DVec2::new(row as f64, column as f64), salt)
    }

    /// Where a square's is wanted.
    pub(super) fn aim(&self, square: Square) -> Option<DVec2> {
        let within = |salt| MARGIN + (1.0 - 2.0 * MARGIN) * Self::roll(square, salt);
        let north = (square.0 as f64 + within(SALT_NORTH)) * self.side_m;
        let east = (square.1 as f64 + within(SALT_EAST)) * self.side_m;
        let geo = latlon_to_geo(north / DEGREE_M, east / self.row_degree_m(square.0));
        self.basis.dir_to_local(geo_to_render(geo)).map(DVec2::from)
    }
}

/// Where the mailbox of a square may stand.
#[derive(Copy, Clone)]
enum Spot<'a> {
    /// By the kerbs of a corner of a crossing.
    Kerb(&'a Crossing, usize),
    /// Against a corner house on a lane without a pavement.
    Wall(&'a WallEnd),
}

impl Spot<'_> {
    fn at(&self) -> DVec2 {
        match self {
            Self::Kerb(crossing, k) => crossing.corners[*k].kerb,
            Self::Wall(end) => end.at,
        }
    }
}

impl<G: Ground> Site<'_, G> {
    /// The mailboxes at `spot`: the usual one and, where the country has it and there is room,
    /// the one for other mail beside it. `first`: the street of a corner's two that is tried
    /// first.
    fn mailboxes_by(&self, spot: Spot, first: usize, look: &Mailboxes) -> Option<Vec<Mailbox>> {
        match spot {
            Spot::Kerb(crossing, k) => self.mailboxes_at((crossing, k), first, look),
            Spot::Wall(end) => {
                let foot = end.at + end.wall.out * WALL_OFF_M;
                let stood = |along, paint| {
                    Some(Mailbox {
                        at: self.by_wall(foot + end.along * along)?,
                        facing: yaw(end.wall.out),
                        design: look.design,
                        paint,
                    })
                };
                let mut put = vec![stood(WALL_ALONG_M, look.paint)?];
                put.extend(look.second.and_then(|p| stood(WALL_ALONG_M + PAIR_M, p)));
                Some(put)
            }
        }
    }

    /// The mailboxes at the corner `k` of `crossing`: the usual one and, where the country has
    /// it and there is room, the one for other mail beside it. `first`: the street of the two
    /// that is tried first.
    fn mailboxes_at(
        &self,
        (crossing, k): (&Crossing, usize),
        first: usize,
        look: &Mailboxes,
    ) -> Option<Vec<Mailbox>> {
        let corner = &crossing.corners[k];
        let stood = |i, along, paint| {
            let (at, facing) = self.foot(corner, i, along)?;
            Some(Mailbox {
                at,
                facing: yaw(facing),
                design: look.design,
                paint,
            })
        };
        let mut spots = [first, 1 - first]
            .into_iter()
            .flat_map(|i| ALONG_M.map(|along| (i, along)));
        spots.find_map(|(i, along)| {
            let mut put = vec![stood(i, along, look.paint)?];
            put.extend(look.second.and_then(|p| stood(i, along + PAIR_M, p)));
            Some(put)
        })
    }
}

/// The mailboxes at the `crossings` of a tile, and at its corner `houses` on lanes without
/// pavements, `look` telling a place's: for the squares aimed at where it is `inside` the tile,
/// and for those aimed past its edge where one of its own districts reaches over that. (Four tiles
/// meet at a region's middle, where the player comes down: a district there is one tile's, and
/// only that one knows its corners.)
pub(super) fn place(
    site: &Site<impl Ground>,
    crossings: &[Crossing],
    houses: &[WallEnd],
    squares: &Squares,
    inside: &dyn Fn(DVec2) -> bool,
    look: &mut dyn FnMut(DVec2) -> Option<Mailboxes>,
) -> Vec<Mailbox> {
    let mut spots: BTreeMap<Square, Vec<Spot>> = BTreeMap::new();
    for crossing in crossings {
        let here = (0..crossing.corners.len()).map(|k| Spot::Kerb(crossing, k));
        let square = squares.of(crossing.at);
        spots.entry(square).or_default().extend(here);
    }
    for house in houses {
        let here = spots.entry(squares.of(house.at)).or_default();
        here.push(Spot::Wall(house));
    }
    let mut placed = Vec::new();
    for (square, mut spots) in spots {
        let Some(aim) = squares.aim(square) else {
            continue;
        };
        if !inside(aim) {
            spots.retain(|s| !inside(s.at()) && s.at().distance(aim) < OVERHANG_M);
        }
        let Some(look) = look(aim).filter(|l| Squares::roll(square, SALT_HAS) < l.share) else {
            continue;
        };
        let first = usize::from(Squares::roll(square, SALT_SIDE) < 0.5);
        let off = |spot: &Spot| spot.at().distance_squared(aim);
        spots.sort_by(|a, b| off(a).total_cmp(&off(b)));
        let put = spots
            .into_iter()
            .find_map(|spot| site.mailboxes_by(spot, first, &look));
        placed.extend(put.into_iter().flatten());
    }
    placed
}

const DARK: [u8; 3] = [22, 22, 24];
const IRON: [u8; 3] = [58, 60, 62];
const PLATE: [u8; 3] = [238, 238, 232];
const LETTERS: [u8; 3] = [92, 96, 104];

/// A mailbox of every design in every paint: all the colours they come in.
pub fn one_of_each() -> Vec<Piece> {
    let kinds = MailboxDesign::ALL
        .into_iter()
        .flat_map(|design| MailPaint::ALL.map(|paint| (design, paint)));
    kinds
        .map(|(design, paint)| {
            Piece::Mailbox(Mailbox {
                at: Vec3::ZERO,
                facing: 0.0,
                design,
                paint,
            })
        })
        .collect()
}

type Out = HashMap<[u8; 3], Builder>;

/// How many flat sides a round pillar has.
const SIDES: usize = 16;

/// A round solid on the y axis through `rings` (radius, height) from the foot up, closed on top.
fn turned(b: &mut Builder, rings: &[(f32, f32)]) {
    lathe(b, SIDES, rings, |p| p);
}

/// A round solid `sides` flat on the y axis through `rings` (radius, height) from the foot up,
/// closed on top, each point `put` where it belongs.
pub(super) fn lathe(
    b: &mut Builder,
    sides: usize,
    rings: &[(f32, f32)],
    put: impl Fn(Vec3) -> Vec3,
) {
    for pair in rings.windows(2) {
        b.sheet(1, sides, |s, t| {
            let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
            let r = r0 + (r1 - r0) * t;
            let a = TAU * s;
            put(Vec3::new(r * a.cos(), y0 + (y1 - y0) * t, -r * a.sin()))
        });
    }
    let &(r, y) = rings.last().expect("a solid has rings");
    let mut points = vec![put(Vec3::Y * y)];
    points.extend((0..sides).map(|i| {
        let a = TAU * i as f32 / sides as f32;
        put(Vec3::new(r * a.cos(), y, -r * a.sin()))
    }));
    let faces: Vec<[usize; 3]> = (0..sides)
        .map(|i| [0, i + 1, (i + 1) % sides + 1])
        .collect();
    b.add(&points, &faces);
}

fn cuboid(out: &mut Out, colour: [u8; 3], at: [f32; 3], size: [f32; 3]) {
    let b = out.entry(colour).or_default();
    b.cuboid(at.into(), size.into(), Quat::IDENTITY);
}

/// The slot, `wide` m, on the face `x` m out at height `y`, and the plate with the collection
/// times under it.
fn face(out: &mut Out, x: f32, y: f32, wide: f32) {
    cuboid(out, DARK, [x, y, 0.0], [0.03, 0.035, wide]);
    let plate = y - 0.24;
    cuboid(out, PLATE, [x, plate, 0.0], [0.02, 0.18, 0.15]);
    for line in [0.05, 0.015, -0.02, -0.055] {
        let at = [x + 0.004, plate + line, 0.0];
        cuboid(out, LETTERS, at, [0.02, 0.012, 0.11]);
    }
}

/// Adds `mailbox` at `at` to `out`.
pub(super) fn mailbox_model(out: &mut Out, mailbox: &Mailbox, at: Vec3) {
    let mut own = Out::new();
    let paint = mailbox.paint.colour();
    match mailbox.design {
        MailboxDesign::Pillar => pillar(&mut own, paint),
        MailboxDesign::Post => post(&mut own, paint),
        MailboxDesign::Barrel => barrel(&mut own, paint),
        MailboxDesign::Domed => domed(&mut own, paint),
        MailboxDesign::Hooded => hooded(&mut own, paint),
        MailboxDesign::Square => square(&mut own, paint),
    }
    let turn = turn(mailbox.facing);
    for (colour, part) in own {
        let into = out.entry(colour).or_default();
        into.append_with(&part, |p| at + turn * p);
    }
}

fn pillar(out: &mut Out, paint: [u8; 3]) {
    let foot = out.entry(DARK).or_default();
    turned(foot, &[(0.27, -0.1), (0.27, 0.20), (0.24, 0.24)]);
    let b = out.entry(paint).or_default();
    turned(
        b,
        &[
            (0.235, 0.22),
            (0.235, 1.36),
            // The cap: a moulding, an overhanging rim and a shallow dome.
            (0.255, 1.39),
            (0.255, 1.43),
            (0.30, 1.47),
            (0.30, 1.54),
            (0.24, 1.60),
            (0.13, 1.635),
        ],
    );
    // The door's edges and its hinge side.
    for z in [-0.15, 0.15] {
        cuboid(out, paint, [0.185, 0.72, z], [0.03, 0.88, 0.02]);
    }
    face(out, 0.232, 1.24, 0.25);
}

/// The lid of the box on a post, its ridge from front to back.
fn pitched_lid(b: &mut Builder) {
    let (low, high, x0, x1, z) = (1.51, 1.63, 0.05, 0.31, 0.18);
    let points = [
        Vec3::new(x0, low, -z),
        Vec3::new(x1, low, -z),
        Vec3::new(x1, low, z),
        Vec3::new(x0, low, z),
        Vec3::new(x0, high, 0.0),
        Vec3::new(x1, high, 0.0),
    ];
    let faces = [
        [0, 1, 2],
        [0, 2, 3],
        [0, 4, 5],
        [0, 5, 1],
        [3, 2, 5],
        [3, 5, 4],
        [1, 5, 2],
        [0, 3, 4],
    ];
    b.add(&points, &faces);
}

fn post(out: &mut Out, paint: [u8; 3]) {
    let b = out.entry(IRON).or_default();
    turned(
        b,
        &[(0.11, -0.1), (0.11, 0.10), (0.05, 0.22), (0.045, 1.72)],
    );
    turned(b, &[(0.03, 1.72), (0.07, 1.78), (0.07, 1.83), (0.02, 1.89)]);
    for y in [1.12, 1.44] {
        cuboid(out, IRON, [0.03, y, 0.0], [0.17, 0.04, 0.14]);
    }
    cuboid(out, paint, [0.17, 1.27, 0.0], [0.20, 0.48, 0.30]);
    pitched_lid(out.entry(paint).or_default());
    face(out, 0.272, 1.44, 0.20);
}

/// Half a barrel lying along z, its flat side at height `y`: `r` m round and `half` m to each end.
fn arch(b: &mut Builder, y: f32, r: f32, half: f32) {
    const STEPS: usize = 10;
    let rim = |i: usize| {
        let a = PI * i as f32 / STEPS as f32;
        Vec3::new(r * a.cos(), y + r * a.sin(), 0.0)
    };
    b.sheet(1, STEPS, |s, t| {
        rim((s * STEPS as f32).round() as usize) + Vec3::Z * half * (2.0 * t - 1.0)
    });
    for side in [half, -half] {
        let mut points = vec![Vec3::new(0.0, y, side)];
        points.extend((0..=STEPS).map(|i| rim(i) + Vec3::Z * side));
        let faces: Vec<[usize; 3]> = (1..=STEPS)
            .map(|i| {
                if side > 0.0 {
                    [0, i, i + 1]
                } else {
                    [0, i + 1, i]
                }
            })
            .collect();
        b.add(&points, &faces);
    }
}

fn barrel(out: &mut Out, paint: [u8; 3]) {
    for x in [-0.20, 0.20] {
        for z in [-0.23, 0.23] {
            cuboid(out, paint, [x, 0.10, z], [0.05, 0.40, 0.05]);
        }
    }
    cuboid(out, paint, [0.0, 0.64, 0.0], [0.50, 0.76, 0.54]);
    let (y, r) = (1.02, 0.25);
    arch(out.entry(paint).or_default(), y, r, 0.27);
    // The pull-down door in the curve, its handle, and the label across the front.
    let tilt = Quat::from_rotation_z(0.62);
    let out_by = |d: f32| Vec3::Y * y + tilt * (Vec3::X * (r + d));
    let door = out.entry(DARK).or_default();
    door.cuboid(out_by(0.0), Vec3::new(0.02, 0.17, 0.44), tilt);
    let panel = out.entry(paint).or_default();
    panel.cuboid(out_by(0.012), Vec3::new(0.02, 0.145, 0.41), tilt);
    let handle = out.entry(IRON).or_default();
    handle.cuboid(out_by(0.04), Vec3::new(0.05, 0.02, 0.24), tilt);
    cuboid(out, PLATE, [0.247, 0.84, 0.0], [0.02, 0.10, 0.36]);
    cuboid(out, LETTERS, [0.252, 0.84, 0.0], [0.02, 0.035, 0.30]);
    cuboid(out, PLATE, [0.247, 0.62, 0.0], [0.02, 0.18, 0.15]);
}

fn domed(out: &mut Out, paint: [u8; 3]) {
    let b = out.entry(paint).or_default();
    turned(
        b,
        &[
            (0.29, -0.1),
            (0.29, 0.14),
            (0.21, 0.20),
            (0.20, 1.10),
            (0.225, 1.13),
            (0.225, 1.17),
            // The hat's brim and dome.
            (0.265, 1.19),
            (0.265, 1.22),
            (0.23, 1.28),
            (0.15, 1.33),
            (0.05, 1.355),
        ],
    );
    face(out, 0.198, 1.02, 0.18);
}

fn hooded(out: &mut Out, paint: [u8; 3]) {
    cuboid(out, IRON, [-0.10, 0.45, 0.0], [0.07, 1.10, 0.07]);
    cuboid(out, paint, [0.0, 1.13, 0.0], [0.30, 0.62, 0.44]);
    // The hood slopes to the front and hangs over the slot.
    let hood = out.entry(paint).or_default();
    let slope = Quat::from_rotation_z(-0.30);
    hood.cuboid(
        Vec3::new(0.02, 1.475, 0.0),
        Vec3::new(0.42, 0.04, 0.48),
        slope,
    );
    for z in [-0.21, 0.21] {
        cuboid(out, paint, [-0.05, 1.45, z], [0.20, 0.08, 0.02]);
    }
    cuboid(out, paint, [-0.14, 1.47, 0.0], [0.02, 0.10, 0.44]);
    face(out, 0.147, 1.33, 0.32);
}

fn square(out: &mut Out, paint: [u8; 3]) {
    cuboid(out, IRON, [0.0, -0.02, 0.0], [0.40, 0.16, 0.36]);
    cuboid(out, IRON, [0.0, 0.22, 0.0], [0.26, 0.40, 0.24]);
    cuboid(out, paint, [0.0, 0.84, 0.0], [0.46, 0.86, 0.48]);
    let lid = out.entry(paint).or_default();
    lid.cuboid(
        Vec3::new(0.0, 1.29, 0.0),
        Vec3::new(0.52, 0.07, 0.52),
        Quat::from_rotation_z(-0.06),
    );
    // A pale band under the lid with the slot in it.
    cuboid(out, PLATE, [0.226, 1.12, 0.0], [0.02, 0.14, 0.40]);
    face(out, 0.232, 1.13, 0.32);
}

#[cfg(test)]
mod tests {
    use super::super::street_bins::tests::{arms_at, crossing_at, on_site};
    use super::super::{Cycle, KERB_M};
    use super::*;
    use crate::street_signs::walls::Wall;
    use timefly_core::region::frame::RegionFrame;

    const LOOK: Mailboxes = Mailboxes {
        design: MailboxDesign::Pillar,
        paint: MailPaint::Red,
        second: None,
        share: 1.0,
    };

    fn basis(lat: f64, lon: f64) -> FrameBasis {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
        .basis()
    }

    /// The crossings of a grid of streets 90 m apart, `n` each way round `middle`.
    fn town(middle: DVec2, n: i32) -> Vec<DVec2> {
        (-n..=n)
            .flat_map(|x| (-n..=n).map(move |z| DVec2::new(f64::from(x), f64::from(z)) * 90.0))
            .map(|p| middle + p)
            .collect()
    }

    fn put(
        basis: &FrameBasis,
        town: &[DVec2],
        inside: &dyn Fn(DVec2) -> bool,
        look: Mailboxes,
    ) -> Vec<Mailbox> {
        let street = town.iter().flat_map(|&at| arms_at(at, 3.0, Cycle::None));
        let crossings: Vec<Crossing> = town.iter().map(|&at| crossing_at(at)).collect();
        on_site(street.collect(), &|_| true, |site| {
            place(
                site,
                &crossings,
                &[],
                &Squares::of_mailboxes(basis),
                inside,
                &mut |_| Some(look),
            )
        })
    }

    fn flat(p: Vec3) -> DVec2 {
        DVec2::new(f64::from(p.x), f64::from(p.z))
    }

    #[test]
    fn a_square_of_the_city_has_one_at_a_kerb_past_the_bins() {
        let basis = basis(51.5, -0.1);
        let town = town(DVec2::ZERO, 6);
        let boxes = put(&basis, &town, &|_| true, LOOK);
        // Some 1,080 m a side: 24 squares and those its edges cut.
        assert!((20..=40).contains(&boxes.len()), "{}", boxes.len());
        for m in &boxes {
            let p = flat(m.at);
            let near = town.iter().map(|&c| (p - c).abs());
            let off = near
                .min_by(|a, b| a.length().total_cmp(&b.length()))
                .unwrap();
            let (across, along) = (off.min_element(), off.max_element());
            assert!((across - 5.55).abs() < 1e-3, "{across}");
            assert!((13.0..20.0).contains(&along), "{along}");
            assert!((m.at.y - 0.02 - KERB_M as f32).abs() < 1e-4, "on top");
            let others = boxes.iter().filter(|o| *o != m);
            assert!(others.map(|o| o.at.distance(m.at)).all(|d| d > 20.0));
        }
        let some = Mailboxes { share: 0.4, ..LOOK };
        let fewer = put(&basis, &town, &|_| true, some).len();
        assert!((1..boxes.len()).contains(&fewer), "{fewer}");
    }

    #[test]
    fn they_stand_in_the_same_places_in_a_region_dived_into_elsewhere() {
        let (here, there) = (basis(51.5, -0.1), basis(51.52, -0.13));
        let streets = town(DVec2::ZERO, 4);
        let boxes = put(&here, &streets, &|_| true, LOOK);
        // The same crossings, in the other region's frame.
        let carry = |from: &FrameBasis, to: &FrameBasis, p: DVec2| {
            DVec2::from(to.dir_to_local(from.local_to_dir(p.x, p.y)).unwrap())
        };
        let moved: Vec<DVec2> = streets.iter().map(|&p| carry(&here, &there, p)).collect();
        let again = put(&there, &moved, &|_| true, LOOK);
        assert_eq!(boxes.len(), again.len());
        for m in &again {
            let back = carry(&there, &here, flat(m.at));
            let near = boxes.iter().map(|b| flat(b.at).distance(back));
            assert!(near.fold(f64::MAX, f64::min) < 0.5);
        }
    }

    #[test]
    fn a_square_on_a_tiles_edge_is_one_tiles_alone() {
        let basis = basis(40.7, -74.0);
        let town = town(DVec2::ZERO, 5);
        let whole = put(&basis, &town, &|_| true, LOOK).len();
        let (west, east): (Vec<DVec2>, Vec<DVec2>) = town.iter().partition(|p| p.x < 10.0);
        let halves = put(&basis, &west, &|p| p.x < 10.0, LOOK).len()
            + put(&basis, &east, &|p| p.x >= 10.0, LOOK).len();
        assert!(
            halves <= whole && halves + 4 >= whole,
            "{halves} of {whole}"
        );
    }

    #[test]
    fn a_district_that_reaches_past_its_tile_has_them_there_too() {
        let basis = basis(40.7, -74.0);
        // Streets 90 m apart: no aim is over 64 m from a crossing.
        let town = town(DVec2::ZERO, 5);
        let whole = put(&basis, &town, &|_| true, LOOK);
        let past: Vec<Mailbox> = put(&basis, &town, &|p| p.x < 10.0, LOOK)
            .into_iter()
            .filter(|m| m.at.x >= 10.0)
            .collect();
        let there = whole.iter().filter(|m| m.at.x >= 10.0).count();
        assert!(past.len() * 3 > there * 2, "{} of {there}", past.len());
        assert!(past.iter().all(|m| whole.contains(m)));
    }

    #[test]
    fn one_for_other_mail_stands_beside_the_usual_one() {
        let basis = basis(25.04, 121.56);
        let look = Mailboxes {
            second: Some(MailPaint::Green),
            ..LOOK
        };
        let boxes = put(&basis, &town(DVec2::ZERO, 2), &|_| true, look);
        assert!(!boxes.is_empty());
        for pair in boxes.chunks(2) {
            assert_eq!(
                [pair[0].paint, pair[1].paint],
                [MailPaint::Red, MailPaint::Green]
            );
            assert!((pair[0].at.distance(pair[1].at) - PAIR_M as f32).abs() < 1e-3);
            assert_eq!(pair[0].facing, pair[1].facing);
        }
    }

    #[test]
    fn where_lanes_have_no_kerbs_it_stands_against_a_corner_house() {
        let basis = basis(35.67, 139.76);
        // Houses along lanes that run west to east.
        let house = |a: DVec2| WallEnd {
            at: a,
            along: DVec2::X,
            wall: Wall {
                a,
                b: a + DVec2::X * 8.0,
                out: DVec2::Y,
                base_y: 0.0,
                height: 6.0,
            },
        };
        let houses: Vec<WallEnd> = town(DVec2::ZERO, 3).into_iter().map(house).collect();
        let look = Mailboxes {
            design: MailboxDesign::Domed,
            ..LOOK
        };
        let on = |pieces, clear: &dyn Fn(DVec2) -> bool| {
            on_site(pieces, clear, |site| {
                place(
                    site,
                    &[],
                    &houses,
                    &Squares::of_mailboxes(&basis),
                    &|_| true,
                    &mut |_| Some(look),
                )
            })
        };
        let boxes = on(Vec::new(), &|_| true);
        assert!((4..=16).contains(&boxes.len()), "{}", boxes.len());
        for m in &boxes {
            let p = flat(m.at);
            let from_end = houses.iter().map(|h| p - h.at);
            let near = from_end.min_by(|a, b| a.length().total_cmp(&b.length()));
            let near = near.unwrap();
            assert!((near.x - WALL_ALONG_M).abs() < 1e-3, "{near}");
            assert!((near.y - WALL_OFF_M).abs() < 1e-3, "{near}");
            let faces = turn(m.facing) * Vec3::X;
            assert!(faces.distance(Vec3::Z) < 1e-5, "toward the lane: {faces}");
        }
        assert!(on(Vec::new(), &|_| false).is_empty());
    }

    #[test]
    fn every_mailbox_stands_within_its_foot_and_shows_its_paint() {
        for piece in one_of_each() {
            let Piece::Mailbox(m) = piece else {
                panic!("a mailbox");
            };
            let mut out = Out::new();
            mailbox_model(&mut out, &m, Vec3::ZERO);
            assert!(!out[&m.paint.colour()].is_empty(), "{m:?}");
            let points = || out.values().flat_map(|b| b.positions());
            for p in points() {
                assert!(p.x.abs() < 0.36 && p.z.abs() < 0.36, "{m:?} {p}");
                assert!(p.y > -0.11, "{m:?} {p}");
            }
            let top = points().map(|p| p.y).fold(0.0, f32::max);
            assert!((1.2..2.0).contains(&top), "{m:?} is {top} m high");
            let faces: usize = out.values().map(|b| b.faces().count()).sum();
            assert!(faces < 700, "{:?}: {faces}", m.design);
        }
    }

    #[test]
    fn a_models_own_shapes_face_outward() {
        type Shape = (fn(&mut Builder), Vec3);
        let shapes: [Shape; 3] = [
            (
                |b| turned(b, &[(0.2, 0.0), (0.2, 1.0), (0.1, 1.1)]),
                Vec3::Y * 0.5,
            ),
            (|b| arch(b, 1.0, 0.25, 0.3), Vec3::Y * 1.1),
            (pitched_lid, Vec3::new(0.18, 1.54, 0.0)),
        ];
        for (build, middle) in shapes {
            let mut b = Builder::default();
            build(&mut b);
            for [p, q, r] in b.faces() {
                let out = (p + q + r) / 3.0 - middle;
                assert!((q - p).cross(r - p).dot(out) > 0.0, "{p} {q} {r}");
            }
        }
    }
}
