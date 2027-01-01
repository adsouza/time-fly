//! Open dumpsters behind the bigger buildings of North America's towns, and where the raccoons in
//! them sit ([`timefly_core::settlement::city::dumpsters`] has the places and years).
//!
//! One stands in a square of the town, or none: by the wall nearest a spot that is fixed on Earth
//! ([`Squares`]), as the mailboxes do, so that it is there again when the player comes back. The
//! wall faces no street, and the yard before it is clear, as the truck needs it.
//!
//! In a dumpster's own frame its front is on the +x side, away from the wall. The lid on its left
//! is thrown open against the wall and the one on its right is shut.
//!
//! Its size is a small front-loading dumpster's of two cubic yards or so: 1.83 m wide, 1.3 m deep
//! and 1.4 m high at the back.

use std::collections::{BTreeMap, HashMap};

use bevy_math::{DVec2, EulerRot, Quat, Vec3};
use timefly_core::settlement::city::dumpsters::{DUMPSTERS_FROM_CE, DumpsterPaint, dumpsters};
use timefly_geom::{Builder, oval};

use super::mailboxes::Squares;
use super::street_bins::{Around, Site};
use super::{Ground, Piece, turn, yaw};
use crate::courts::PlacedCourts;
use crate::street_signs::seat::{BlockEdge, by_square, pavement_m, stands};
use crate::street_signs::walls::{Wall, each_outline};
use crate::survey::Survey;
use crate::tile_types::{PlacedBuilding, SettlementSource};

/// A dumpster stands at most one to a square of this side (m).
const SQUARE_M: f64 = 190.0;
/// The least ground (m²) that a building with a dumpster covers: not a family's house.
const BUILDING_M2: f64 = 170.0;
/// The least length (m) of the wall it stands by.
const WALL_M: f64 = 4.0;
/// How far (m) its back is from the wall, how far it keeps from the wall's ends, and the clear yard
/// before it.
const OFF_WALL_M: f64 = 0.25;
const FROM_END_M: f64 = 0.4;
const YARD_M: f64 = 2.8;
/// How far (m) in front of its wall no street may run, but for an alley of at most
/// [`ALLEY_HALF_M`] to a side.
const STREET_M: f64 = 13.0;
const ALLEY_HALF_M: f64 = 2.5;
/// The steepest its ground may be: from its lowest corner to its highest (m).
const LEVEL_M: f32 = 0.3;
/// How far (m) from a court.
const COURT_M: f64 = 1.5;
/// How many walls of a square are tried.
const TRIES: usize = 80;

const SALT_HAS: u32 = 0xD0_0001;
const SALT_PAINT: u32 = 0xD0_0002;
const SALT_OWN: u32 = 0xD0_0003;

/// Its size: deep (x), high at the front and at the back, and wide (z) (m).
const DEEP_M: f32 = 1.3;
const FRONT_M: f32 = 1.14;
const BACK_M: f32 = 1.4;
const WIDE_M: f32 = 1.83;
/// How high (m) the rubbish lies.
const FILLED_M: f32 = 0.92;

/// A dumpster with its middle at `at` on the ground, its front toward `facing` (yaw).
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dumpster {
    pub at: Vec3,
    pub facing: f32,
    pub paint: DumpsterPaint,
    /// A number (0 to 1) of its own: whether raccoons are in it, and how many.
    pub own: f32,
}

/// What a raccoon does in a dumpster.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Doing {
    /// Stands on the rubbish with its forepaws on the front's rim, looking out.
    Peeking,
    /// Rummages: down in the rubbish and up again.
    Rummaging,
    /// Stands on the closed lid.
    OnLid,
}

/// A raccoon in or on a dumpster: where its feet are, the way it faces (yaw), and how far (rad)
/// what it stands on slopes down before it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RaccoonSpot {
    pub doing: Doing,
    pub at: Vec3,
    pub yaw: f32,
    pub slope: f32,
    /// A number (0 to 1) of its own.
    pub own: f32,
}

impl Dumpster {
    /// How far (m) its middle is from the wall behind it.
    const MIDDLE_M: f64 = OFF_WALL_M + DEEP_M as f64 * 0.5;

    /// The raccoons there.
    pub fn raccoons(&self) -> Vec<RaccoonSpot> {
        // Its later digits: whichever way the first ones fell.
        let digits = |k: f32| (self.own * k).fract();
        let count = timefly_core::settlement::city::dumpsters::raccoons(self.own.into());
        let spots = [
            (
                Doing::Peeking,
                Vec3::new(DEEP_M * 0.5 - 0.17, FILLED_M - 0.1, -0.6),
                0.0,
            ),
            (Doing::OnLid, on_lid(0.02, 0.5), 0.5),
            (
                Doing::Rummaging,
                Vec3::new(-0.12, FILLED_M - 0.04, -0.27),
                -0.9,
            ),
        ];
        let first = usize::from(digits(37.0) < 0.45);
        let turned = turn(self.facing);
        (0..count)
            .map(|i| {
                // The one on the lid comes first as often as the one at the rim.
                let (doing, at, aside) = spots[if i < 2 { (first + i) % 2 } else { i }];
                let own = digits(91.0 + 13.0 * i as f32);
                let aside = aside + 0.5 * (own - 0.5);
                let slope = match doing {
                    Doing::OnLid => lid_slope() * aside.cos(),
                    _ => 0.0,
                };
                RaccoonSpot {
                    doing,
                    at: self.at + turned * at,
                    yaw: self.facing + aside,
                    slope,
                    own,
                }
            })
            .collect()
    }
}

/// How steeply (rad) the lid slopes down to the front.
fn lid_slope() -> f32 {
    ((BACK_M - FRONT_M) / DEEP_M).atan()
}

/// The rim's height `x` m in front of the middle.
fn rim(x: f32) -> f32 {
    let t = 0.5 - x / DEEP_M;
    FRONT_M + (BACK_M - FRONT_M) * t
}

const LID_M: f32 = 0.05;

/// A point on top of the closed lid.
fn on_lid(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, rim(x) + LID_M, z)
}

/// The ground (m²) within `ring`.
fn covers_m2(ring: &[DVec2]) -> f64 {
    let n = ring.len();
    let twice: f64 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
    twice.abs() * 0.5
}

impl<G: Ground> Site<'_, G> {
    /// A dumpster by `wall` as near `aim` as it can stand, if it can.
    fn dumpster(&self, wall: &Wall, aim: DVec2, open: &dyn Fn(DVec2) -> bool) -> Option<Vec3> {
        let axis = (wall.b - wall.a).try_normalize()?;
        let half = f64::from(WIDE_M) * 0.5;
        let long = wall.a.distance(wall.b);
        let room = half + FROM_END_M;
        let along = (aim - wall.a).dot(axis).clamp(room, long - room);
        let on = |out: f64, aside: f64| wall.a + axis * (along + aside) + wall.out * out;
        let deep = f64::from(DEEP_M);
        let mut tops = [0.0; 6];
        for (k, top) in tops.iter_mut().enumerate() {
            let out = OFF_WALL_M + [0.33, deep][k / 3];
            *top = self.by_wall(on(out, half * (k % 3) as f64 - half))?.y;
        }
        let yard = [0.5, 0.75, 1.0].map(|share| OFF_WALL_M + deep + YARD_M * share);
        let clear = |out: f64| [-half, 0.0, half].into_iter().all(|z| open(on(out, z)));
        if !yard.into_iter().all(clear) {
            return None;
        }
        let low = tops.iter().copied().fold(f32::MAX, f32::min);
        let high = tops.iter().copied().fold(f32::MIN, f32::max);
        let middle = on(Dumpster::MIDDLE_M, 0.0);
        // One on the ground outside, not on a terrace above or below the house.
        let level = high - low <= LEVEL_M && (high - wall.base_y).abs() < 1.2;
        level.then(|| Vec3::new(middle.x as f32, high, middle.y as f32))
    }
}

/// Puts the dumpsters out behind the tile's `buildings` where the aims of their squares are
/// `inside` it, once its streets are furnished.
pub(crate) fn put_out(
    survey: &mut Survey,
    blocks: &[BlockEdge],
    (buildings, courts): (&[PlacedBuilding], &[PlacedCourts]),
    inside: &dyn Fn(DVec2) -> bool,
    source: &SettlementSource,
    ground: &impl Ground,
) {
    let year = source.grid.spec.snapshot.date();
    if year < DUMPSTERS_FROM_CE {
        return;
    }
    let basis = source.grid.spec.frame().basis();
    let squares = Squares::new(&basis, SQUARE_M);
    let mut look = by_square(&basis, |at| dumpsters(at, year));
    let mut walls: BTreeMap<_, (DVec2, Vec<Wall>)> = BTreeMap::new();
    let mut without = std::collections::BTreeSet::new();
    each_outline(&survey.chunks, buildings, |outline| {
        if covers_m2(outline.ring) < BUILDING_M2 {
            return;
        }
        for wall in outline.walls() {
            if wall.a.distance(wall.b) < WALL_M {
                continue;
            }
            let square = squares.of((wall.a + wall.b) * 0.5);
            if without.contains(&square) {
                continue;
            }
            if let Some((_, found)) = walls.get_mut(&square) {
                found.push(wall);
                continue;
            }
            let aim = squares.aim(square).filter(|aim| {
                let share = look(*aim).unwrap_or(0.0);
                inside(*aim) && Squares::roll(square, SALT_HAS) < share
            });
            match aim {
                Some(aim) => {
                    walls.insert(square, (aim, vec![wall]));
                }
                None => {
                    without.insert(square);
                }
            }
        }
    });
    if walls.is_empty() {
        return;
    }
    let around = Around::of(survey.chunks.values());
    let open = |p: DVec2| {
        let on_court = |c: &PlacedCourts| c.rect.contains(p.x, p.y, COURT_M);
        stands(survey, ground, p) && !courts.iter().any(on_court)
    };
    let rails = source.rails.as_deref();
    let clear = |p| open(p) && !super::bike_racks::by_railway(survey, rails, p, 1.0);
    let site = Site {
        ground,
        around: &around,
        clear: &clear,
    };
    let mut put = Vec::new();
    for (square, (aim, mut walls)) in walls {
        let off = |w: &Wall| ((w.a + w.b) * 0.5).distance_squared(aim);
        walls.sort_by(|a, b| off(a).total_cmp(&off(b)));
        let behind = walls.iter().filter(|w| faces_a_yard(survey, blocks, w));
        let stood = behind
            .take(TRIES)
            .find_map(|wall| Some((wall, site.dumpster(wall, aim, &open)?)));
        put.extend(stood.map(|(wall, at)| {
            Piece::Dumpster(Dumpster {
                at,
                facing: yaw(wall.out),
                paint: DumpsterPaint::of(Squares::roll(square, SALT_PAINT)),
                own: Squares::roll(square, SALT_OWN) as f32,
            })
        }));
    }
    for piece in put {
        survey.lay_street_piece(piece);
    }
}

/// Whether no street runs before `wall`.
fn faces_a_yard(survey: &Survey, blocks: &[BlockEdge], wall: &Wall) -> bool {
    let middle = (wall.a + wall.b) * 0.5;
    let street_at = |out: f64| {
        let p = middle + wall.out * out;
        let on = |(a, b, half): (DVec2, DVec2, f64)| {
            let d = b - a;
            let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            half > ALLEY_HALF_M && (a + d * t).distance(p) < half + 1.5
        };
        survey.streets.beside(p, 1.5).any(on)
    };
    let steps = (STREET_M / 3.0) as usize;
    pavement_m(wall, &survey.streets, blocks).is_none()
        && !(1..=steps).any(|k| street_at(3.0 * k as f64))
}

const DARK: [u8; 3] = [30, 31, 32];
const LID: [u8; 3] = [48, 50, 53];
const RUST: [u8; 3] = [118, 72, 46];
const LABEL: [u8; 3] = [226, 224, 210];
const BLACK_BAG: [u8; 3] = [38, 38, 44];
const WHITE_BAG: [u8; 3] = [208, 210, 206];
const CARD: [u8; 3] = [166, 128, 88];
const PAPER: [u8; 3] = [228, 224, 214];
const CAN: [u8; 3] = [178, 44, 40];
const PEEL: [u8; 3] = [206, 172, 62];

/// A dumpster in every paint: all the colours they come in.
pub fn one_of_each() -> Vec<Piece> {
    let dumpster = |paint| {
        Piece::Dumpster(Dumpster {
            at: Vec3::ZERO,
            facing: 0.0,
            paint,
            own: 0.0,
        })
    };
    DumpsterPaint::ALL.map(dumpster).to_vec()
}

type Out = HashMap<[u8; 3], Builder>;

/// A flat piece `thick` m through along z about `z`, its outline (x, y) counter-clockwise.
fn plate(b: &mut Builder, outline: [[f32; 2]; 4], z: f32, thick: f32) {
    let side = |z: f32| outline.map(|[x, y]| Vec3::new(x, y, z));
    let (near, far) = (side(z + thick * 0.5), side(z - thick * 0.5));
    let points: Vec<Vec3> = near.into_iter().chain(far).collect();
    let mut faces = vec![[0, 1, 2], [0, 2, 3], [4, 6, 5], [4, 7, 6]];
    for i in 0..4 {
        let j = (i + 1) % 4;
        faces.extend([[i, i + 4, j + 4], [i, j + 4, j]]);
    }
    b.add(&points, &faces);
}

fn cuboid(out: &mut Out, colour: [u8; 3], at: [f32; 3], size: [f32; 3]) {
    let b = out.entry(colour).or_default();
    b.cuboid(at.into(), size.into(), Quat::IDENTITY);
}

/// Adds `dumpster` at `at` to `out`.
pub(super) fn dumpster_model(out: &mut Out, dumpster: &Dumpster, at: Vec3) {
    let mut own = Out::new();
    tub(&mut own, dumpster.paint.colour());
    lids(&mut own);
    rubbish(&mut own);
    let turned = turn(dumpster.facing);
    for (colour, part) in own {
        let into = out.entry(colour).or_default();
        into.append_with(&part, |p| at + turned * p);
    }
}

/// The steel: four walls and a floor on feet, ribs, and the pockets the truck's forks go into.
fn tub(out: &mut Out, paint: [u8; 3]) {
    const WALL_M: f32 = 0.04;
    const FOOT_M: f32 = 0.14;
    let (x, z) = (DEEP_M * 0.5, WIDE_M * 0.5);
    let up = |top: f32| (FOOT_M + top) * 0.5;
    let front = [WALL_M, FRONT_M - FOOT_M, WIDE_M];
    cuboid(out, paint, [x - WALL_M * 0.5, up(FRONT_M), 0.0], front);
    let back = [WALL_M, BACK_M - FOOT_M, WIDE_M];
    cuboid(out, paint, [-x + WALL_M * 0.5, up(BACK_M), 0.0], back);
    for side in [-1.0, 1.0] {
        let outline = [[-x, FOOT_M], [x, FOOT_M], [x, FRONT_M], [-x, BACK_M]];
        let b = out.entry(paint).or_default();
        plate(b, outline, side * (z - WALL_M * 0.5), WALL_M);
        // The rim, and a pocket with its dark mouth at the front.
        let rim = [
            [-x, BACK_M - 0.07],
            [x, FRONT_M - 0.07],
            [x, FRONT_M],
            [-x, BACK_M],
        ];
        plate(b, rim, side * (z + 0.02), 0.05);
        let pocket = side * (z + 0.075);
        cuboid(out, paint, [0.02, 0.78, pocket], [1.02, 0.2, 0.15]);
        cuboid(out, DARK, [0.529, 0.78, pocket], [0.01, 0.14, 0.1]);
        cuboid(out, DARK, [-0.489, 0.78, pocket], [0.01, 0.14, 0.1]);
        for along in [-0.5, 0.5] {
            let foot = [along * DEEP_M * 0.8, FOOT_M * 0.5 - 0.12, side * (z - 0.12)];
            cuboid(out, DARK, foot, [0.1, FOOT_M + 0.24, 0.1]);
        }
        // Rust along the foot.
        let rust = [0.4 * side, 0.2, side * (z + 0.002)];
        cuboid(out, RUST, rust, [0.34, 0.11, 0.008]);
    }
    for at in [-0.62, 0.0, 0.62] {
        cuboid(out, paint, [x + 0.02, 0.6, at], [0.05, 0.9, 0.07]);
    }
    cuboid(
        out,
        paint,
        [x + 0.02, FRONT_M - 0.04, 0.0],
        [0.05, 0.08, WIDE_M + 0.09],
    );
    cuboid(
        out,
        paint,
        [0.0, FOOT_M + 0.02, 0.0],
        [DEEP_M, 0.04, WIDE_M],
    );
    cuboid(out, RUST, [x + 0.002, 0.21, 0.3], [0.008, 0.13, 0.5]);
    cuboid(out, LABEL, [x + 0.003, 0.76, -0.31], [0.008, 0.2, 0.34]);
    for (line, long) in [(0.05, 0.26), (0.0, 0.2), (-0.05, 0.24)] {
        cuboid(
            out,
            DARK,
            [x + 0.006, 0.76 + line, -0.31],
            [0.008, 0.02, long],
        );
    }
}

/// The lid that is shut and the one thrown back against the wall, each ribbed.
fn lids(out: &mut Out) {
    const DEEP: f32 = DEEP_M + 0.06;
    let half = WIDE_M * 0.5 - 0.02;
    let shut = Quat::from_rotation_z(-lid_slope());
    let hinge = Vec3::new(-DEEP_M * 0.5, BACK_M + LID_M * 0.5, 0.0);
    // It leans on the wall.
    let open = Quat::from_rotation_z(1.7);
    let b = out.entry(LID).or_default();
    for (lies, z) in [(shut, 0.25 * WIDE_M), (open, -0.25 * WIDE_M)] {
        let on = |x: f32, y: f32, dz: f32| hinge + Vec3::Z * (z + dz) + lies * Vec3::new(x, y, 0.0);
        b.cuboid(on(DEEP * 0.5, 0.0, 0.0), Vec3::new(DEEP, 0.03, half), lies);
        for dz in [-0.28, 0.0, 0.28] {
            let rib = Vec3::new(DEEP * 0.92, 0.02, 0.07);
            b.cuboid(on(DEEP * 0.5, 0.015, dz), rib, lies);
        }
    }
    b.cuboid(hinge, Vec3::new(0.05, 0.05, WIDE_M), Quat::IDENTITY);
}

/// Bags and boxes up to [`FILLED_M`], and a few things on top of them.
fn rubbish(out: &mut Out) {
    let heap = [DEEP_M - 0.1, 0.1, WIDE_M - 0.1];
    cuboid(out, DARK, [0.0, FILLED_M - 0.22, 0.0], heap);
    for (colour, [x, y, z], [rx, ry, rz]) in [
        (BLACK_BAG, [-0.36, 0.0, -0.64], [0.23, 0.2, 0.21]),
        (BLACK_BAG, [0.30, -0.06, -0.58], [0.3, 0.18, 0.27]),
        (WHITE_BAG, [-0.36, 0.02, -0.2], [0.22, 0.17, 0.2]),
        (BLACK_BAG, [0.02, -0.08, -0.25], [0.26, 0.18, 0.24]),
        (BLACK_BAG, [0.36, -0.03, -0.1], [0.22, 0.18, 0.2]),
        (WHITE_BAG, [0.1, -0.07, 0.3], [0.3, 0.18, 0.3]),
    ] {
        let b = out.entry(colour).or_default();
        oval(
            b,
            Vec3::new(x, FILLED_M - 0.12 + y, z),
            Vec3::new(rx, ry, rz),
        );
        // The knot it is tied with.
        let knot = Vec3::new(x + 0.03, FILLED_M - 0.12 + y + ry, z);
        b.cuboid(
            knot,
            Vec3::new(0.05, 0.08, 0.04),
            Quat::from_rotation_y(x * 9.0),
        );
    }
    for (colour, at, size, [spin, tilt]) in [
        (CARD, [-0.36, 0.18, -0.44], [0.3, 0.28, 0.24], [0.4, 0.3]),
        (CARD, [0.36, 0.1, -0.3], [0.28, 0.05, 0.24], [0.8, -0.3]),
        (PAPER, [0.12, 0.08, -0.62], [0.2, 0.03, 0.15], [1.9, 0.2]),
        (CAN, [0.42, 0.13, -0.78], [0.07, 0.12, 0.07], [0.3, 1.2]),
        (PEEL, [-0.1, 0.11, -0.44], [0.16, 0.03, 0.05], [2.3, 0.3]),
    ] {
        let lies = Quat::from_euler(EulerRot::YXZ, spin, tilt * 0.5, tilt);
        let at = Vec3::from(at) + Vec3::Y * (FILLED_M - 0.04);
        out.entry(colour).or_default().cuboid(at, size.into(), lies);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dumpster(own: f32) -> Dumpster {
        Dumpster {
            at: Vec3::new(4.0, 2.0, -7.0),
            facing: 0.7,
            paint: DumpsterPaint::Green,
            own,
        }
    }

    #[test]
    fn the_model_is_a_dumpsters_size_and_stands_on_the_ground() {
        let mut out = Out::new();
        let one = Dumpster {
            facing: 0.0,
            ..dumpster(0.0)
        };
        dumpster_model(&mut out, &one, Vec3::ZERO);
        let points = |colour| out[&colour].positions();
        let steel = points(one.paint.colour());
        let long = |of: fn(&Vec3) -> f32| {
            let all = steel.iter().map(of);
            all.clone().fold(f32::MIN, f32::max) - all.fold(f32::MAX, f32::min)
        };
        assert!((1.3..1.5).contains(&long(|p| p.x)));
        assert!((1.8..2.2).contains(&long(|p| p.z)));
        let every = || out.values().flat_map(Builder::positions);
        let top = every().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!((2.4..2.9).contains(&top), "the open lid stands up: {top}");
        // Nothing but steel shows on the outside.
        for colour in [CARD, PAPER, CAN, PEEL, BLACK_BAG, WHITE_BAG] {
            let in_it =
                |p: &Vec3| p.x.abs() < DEEP_M * 0.5 - 0.04 && p.z.abs() < WIDE_M * 0.5 - 0.04;
            assert!(points(colour).iter().all(in_it), "{colour:?} sticks out");
        }
        let back = every().map(|p| p.x).fold(f32::MAX, f32::min);
        let wall = -Dumpster::MIDDLE_M as f32;
        assert!(back > wall, "{back} is in the wall at {wall}");
    }

    #[test]
    fn its_raccoons_sit_inside_it_or_on_its_lid() {
        let mut seen = std::collections::HashSet::new();
        for k in 0..200 {
            let one = dumpster(k as f32 / 200.0);
            let spots = one.raccoons();
            for (i, spot) in spots.iter().enumerate() {
                seen.insert(spot.doing);
                let at = turn(one.facing).inverse() * (spot.at - one.at);
                assert!(at.x.abs() < DEEP_M * 0.5 && at.z.abs() < WIDE_M * 0.5);
                match spot.doing {
                    Doing::OnLid => assert!(at.y > rim(at.x) && at.z > 0.0),
                    _ => assert!(at.y < FRONT_M && at.z < 0.0),
                }
                for other in &spots[..i] {
                    assert_ne!(other.doing, spot.doing);
                    assert!(other.at.distance(spot.at) > 0.3);
                }
            }
        }
        assert_eq!(seen.len(), 3);
    }

    /// Flat ground without canals.
    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
        fn road(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    fn wall(long: f64) -> Wall {
        Wall {
            a: DVec2::ZERO,
            b: DVec2::new(long, 0.0),
            out: DVec2::Y,
            base_y: 0.0,
            height: 9.0,
        }
    }

    #[test]
    fn it_stands_by_the_wall_near_its_aim_with_room_for_the_truck() {
        let around = Around::default();
        let clear = |p: DVec2| p.y > 0.3;
        let site = Site {
            ground: &Flat,
            around: &around,
            clear: &clear,
        };
        let aim = DVec2::new(6.0, 30.0);
        let at = site.dumpster(&wall(20.0), aim, &clear).unwrap();
        assert!(
            (at.x - 6.0).abs() < 1e-3 && (at.z - 0.9).abs() < 1e-3,
            "{at}"
        );
        // Not where a shed stands in its yard.
        let shut = |p: DVec2| p.y < 3.0;
        assert!(site.dumpster(&wall(20.0), aim, &shut).is_none());
        // An aim past the wall's end leaves it at the end.
        let past = DVec2::new(40.0, 0.0);
        let at = site.dumpster(&wall(20.0), past, &clear).unwrap();
        assert!((18.0..19.0).contains(&at.x), "{at}");
    }

    #[test]
    fn a_house_covers_less_ground_than_a_shop() {
        let ring = |x, y| [[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]].map(DVec2::from);
        assert!(covers_m2(&ring(12.0, 9.0)) < BUILDING_M2);
        let mut shop = ring(20.0, 15.0);
        shop.reverse();
        assert_eq!(covers_m2(&shop), 300.0);
    }
}
