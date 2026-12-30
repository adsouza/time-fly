//! The crossings whose corners carry street signs, and the signs on them.

use bevy_math::{DVec2, Vec3};
use timefly_core::cell_map::CellMap;
use timefly_core::settlement::city::street_detail::Cycle;
use timefly_core::settlement::city::street_signs::{Mount, StreetSigns, yonder_cell};

use super::names::Names;
use super::walls::{WallEnd, WallEnds};
use super::{Plate, Stand, StreetSign, dice};
use crate::street_detail::{Arm, Ground, Junction, Kerbs, Piece, Street, corners, yaw};

/// Half the width (m) of the narrowest street with a name: service lanes have none.
const NARROWEST_M: f64 = 2.5;
/// Half the width (m) of a street whose crossings have signs at two corners.
const WIDE_M: f64 = 5.0;
/// How far (m) a corner house stands from the kerbs' corner at most.
pub const HOUSE_REACH_M: f64 = 13.0;
/// Crossings nearer than this (m) to another share its signs: the ends of a divided street, or
/// a generated district's edge along a mapped one.
const APART_M: f64 = 14.0;
/// One crossing in this many also points somewhere else.
const YONDER_EVERY: u64 = 7;

const SALT_CORNER: u64 = 0x5167_0001;
const SALT_YONDER: u64 = 0x5167_0002;

/// A street leaving a crossing: its direction, half its width (m) and its name's cell.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Way {
    pub dir: DVec2,
    pub half: f64,
    pub cell: u8,
}

/// The corner between two streets of a crossing: where their kerbs meet, and the way from the
/// middle of the crossing to it.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Corner {
    pub kerb: DVec2,
    pub out: DVec2,
    pub ways: [Way; 2],
}

impl Corner {
    /// The way from the corner to the middle of its street `i`.
    fn toward(&self, i: usize) -> DVec2 {
        let dir = self.ways[i].dir;
        (dir * self.out.dot(dir) - self.out).normalize_or(-self.out)
    }
}

/// A crossing of named streets.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Crossing {
    pub at: DVec2,
    pub corners: Vec<Corner>,
}

/// The crossings of the mapped `streets` at the `junctions` that lie `inside` the tile.
pub fn of_network(
    streets: &[Street],
    junctions: &[Junction],
    inside: &dyn Fn(DVec2) -> bool,
    turn: usize,
) -> Vec<Crossing> {
    let names = Names::of_network(streets, turn);
    let way = |at: DVec2, arm: &Arm| {
        let (i, cell) = names.leaving(at, arm.dir)?;
        let s = &streets[i];
        let named = s.half >= NARROWEST_M && s.kerbs.walked;
        named.then_some(Way {
            dir: arm.dir,
            half: arm.half,
            cell,
        })
    };
    junctions
        .iter()
        .filter(|j| j.arms.len() >= 3 && inside(j.at))
        .map(|j| Crossing {
            at: j.at,
            corners: corners(j)
                .into_iter()
                .filter_map(|(kerb, out, i, k)| {
                    let ways = [way(j.at, &j.arms[i])?, way(j.at, &j.arms[k])?];
                    (ways[0].cell != ways[1].cell).then_some(Corner { kerb, out, ways })
                })
                .collect(),
        })
        .filter(|c| !c.corners.is_empty())
        .collect()
}

/// A generated street block: its corners, the width (m) of the pavement along each side from one
/// corner to the next.
pub type Block = ([DVec2; 4], [f32; 4]);

/// The crossings at the corners of a district's generated `blocks`: each block has one of its
/// four.
pub fn of_blocks(blocks: &[Block], turn: usize) -> Vec<Crossing> {
    /// The corner toward which every block has its sign.
    const TOWARD: DVec2 = DVec2::new(0.92, 0.38);
    let sides: Vec<[(DVec2, Street); 4]> = blocks.iter().map(block_sides).collect();
    let streets: Vec<Street> = sides.iter().flatten().map(|&(_, s)| s).collect();
    let cells = Names::of_blocks(&streets, turn);
    let mut found = Vec::new();
    for (b, ((pts, walks), sides)) in blocks.iter().zip(&sides).enumerate() {
        let corner = |k: usize| {
            let before = (k + 3) % 4;
            let [(out, s), (other_out, t)] = [sides[k], sides[before]];
            let walk = |i: usize| f64::from(walks[i]);
            let kerb = pts[k] + out * walk(k) + other_out * walk(before);
            let way = |i: usize, to: usize, s: &Street| {
                Some(Way {
                    dir: (pts[to] - pts[k]).try_normalize()?,
                    half: s.half,
                    cell: cells[b * 4 + i],
                })
            };
            let away = -(out + other_out).try_normalize()?;
            let ways = [way(k, (k + 1) % 4, &s)?, way(before, before, &t)?];
            let paved = walks[k] > 0.0 && walks[before] > 0.0;
            (paved && ways[0].cell != ways[1].cell).then_some(Crossing {
                at: kerb + out * s.half + other_out * t.half,
                corners: vec![Corner {
                    kerb,
                    out: away,
                    ways,
                }],
            })
        };
        found.extend((0..4).filter_map(corner).max_by(|a, b| {
            let along = |c: &Crossing| c.corners[0].out.dot(TOWARD);
            along(a).total_cmp(&along(b))
        }));
    }
    found
}

/// The way out of each side of a block, and the street along it.
fn block_sides(&(pts, walks): &Block) -> [(DVec2, Street); 4] {
    let centre = pts.iter().sum::<DVec2>() * 0.25;
    std::array::from_fn(|k| {
        let (a, b) = (pts[k], pts[(k + 1) % 4]);
        let mut out = (b - a).normalize_or(DVec2::X).perp();
        if out.dot((a + b) * 0.5 - centre) < 0.0 {
            out = -out;
        }
        let walk = f64::from(walks[k]);
        let half = (walk * 1.5).clamp(2.5, 5.5);
        let middle = out * (walk + half);
        let street = Street {
            a: a + middle,
            b: b + middle,
            half,
            kerbs: Kerbs {
                sidewalk_m: [walk; 2],
                walked: true,
                cycle: [Cycle::None; 2],
                cycle_path: false,
                surface: None,
                crossing: None,
                paving: crate::paving::CONCRETE,
                guessed: [false; 2],
            },
            one_way: false,
        };
        (out, street)
    })
}

/// Puts up the signs of `crossings`, `style` telling how a place's look and `clear` whether a
/// post may stand at a spot.
pub fn place(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    crossings: &[Crossing],
    walls: &WallEnds,
    clear: &dyn Fn(DVec2) -> bool,
    style: &mut dyn FnMut(DVec2) -> Option<StreetSigns>,
) {
    for crossing in apart(crossings) {
        let Some(looks) = style(crossing.at) else {
            continue;
        };
        let site = Site {
            ground,
            clear,
            looks,
        };
        site.sign(pieces, crossing, walls);
    }
}

/// The `crossings` with the most corners, none within [`APART_M`] of another, in an order that
/// doesn't hang on theirs.
fn apart(crossings: &[Crossing]) -> Vec<&Crossing> {
    let mut order: Vec<&Crossing> = crossings.iter().collect();
    order.sort_by(|a, b| {
        let most = b.corners.len().cmp(&a.corners.len());
        most.then(a.at.x.total_cmp(&b.at.x))
            .then(a.at.y.total_cmp(&b.at.y))
    });
    let mut taken: CellMap<(i32, i32), Vec<DVec2>> = CellMap::default();
    order.retain(|crossing| {
        let c = (crossing.at / APART_M).floor().as_ivec2();
        let round = (-1..=1).flat_map(|x| (-1..=1).map(move |z| (c.x + x, c.y + z)));
        let near = round.filter_map(|k| taken.get(&k)).flatten();
        let free = near.copied().all(|p| p.distance(crossing.at) >= APART_M);
        if free {
            taken.entry((c.x, c.y)).or_default().push(crossing.at);
        }
        free
    });
    order
}

/// What the signs of one crossing are put up by.
struct Site<'a, G: Ground> {
    ground: &'a G,
    clear: &'a dyn Fn(DVec2) -> bool,
    looks: StreetSigns,
}

impl<G: Ground> Site<'_, G> {
    fn sign(&self, pieces: &mut Vec<Piece>, crossing: &Crossing, walls: &WallEnds) {
        let before = pieces.len();
        if matches!(self.looks.mount, Mount::Wall | Mount::WallOrBoard) {
            for corner in &crossing.corners {
                pieces.extend((0..2).filter_map(|i| self.on_wall(corner, i, walls)));
            }
        }
        let first = dice(crossing.at, SALT_CORNER) as usize;
        let mut order = crossing.corners.clone();
        order.rotate_left(first % crossing.corners.len());
        let yonder = dice(crossing.at, SALT_YONDER);
        let points = yonder.is_multiple_of(YONDER_EVERY);
        if pieces.len() > before {
            // Its names hang on the walls: a direction needs its own post.
            if points {
                let post = |c: &Corner| self.on_post(c, false, Some(yonder));
                pieces.extend(order.iter().find_map(post));
            }
            return;
        }
        if matches!(self.looks.mount, Mount::WallOrBoard | Mount::Board) {
            if let Some(boards) = order.iter().find_map(|c| self.on_boards(c)) {
                pieces.extend(boards);
            }
            return;
        }
        let post = |c: &Corner| self.on_post(c, true, points.then_some(yonder));
        let Some(k) = order.iter().position(|c| post(c).is_some()) else {
            return;
        };
        pieces.extend(post(&order[k]));
        let wide = order[k].ways.iter().all(|w| w.half >= WIDE_M);
        if wide && order.len() == 4 {
            pieces.extend(self.on_post(&order[(k + 2) % 4], true, None));
        }
    }

    fn piece(&self, at: Vec3, stand: Stand, plates: Vec<Plate>) -> Piece {
        Piece::StreetSign(StreetSign {
            at,
            stand,
            plates,
            voice: self.looks.voice,
        })
    }

    fn plate(&self, way: &Way, facing: DVec2, up: f32) -> Plate {
        Plate {
            facing: yaw(facing),
            up,
            cell: way.cell,
            paint: self.looks.paint[usize::from(way.dir.x.abs() > way.dir.y.abs())],
            finger: false,
        }
    }

    fn foot(&self, p: DVec2) -> Option<Vec3> {
        (self.clear)(p).then(|| Vec3::new(p.x as f32, self.ground.ground(p), p.y as f32))
    }

    /// A post with the names of both streets, or only the direction to somewhere else.
    fn on_post(&self, corner: &Corner, names: bool, yonder: Option<u64>) -> Option<Piece> {
        let [a, b] = &corner.ways;
        // A step along the wider street from where a traffic signal's post stands.
        let along = if a.half >= b.half { a.dir } else { b.dir };
        let at = self.foot(corner.kerb + corner.out + along * 1.4)?;
        let mut plates = Vec::new();
        if names {
            plates.push(self.plate(a, a.dir.perp(), 3.32));
            plates.push(self.plate(b, b.dir.perp(), 2.88));
        }
        plates.extend(yonder.map(|k| {
            let way = &corner.ways[(k >> 8) as usize % 2];
            Plate {
                cell: yonder_cell((k >> 16) as usize),
                finger: true,
                // Its right end points down the street.
                ..self.plate(way, way.dir.perp(), 2.42)
            }
        }));
        Some(self.piece(at, Stand::Post, plates))
    }

    /// A low board along each street.
    fn on_boards(&self, corner: &Corner) -> Option<[Piece; 2]> {
        let board = |i: usize| {
            let way = &corner.ways[i];
            let at = self.foot(corner.kerb + corner.out * 1.1 + way.dir * 1.9)?;
            let plates = vec![self.plate(way, corner.toward(i), 0.78)];
            Some(self.piece(at, Stand::Board, plates))
        };
        Some([board(0)?, board(1)?])
    }

    /// The name of the corner's street `i` on the wall of the house there.
    fn on_wall(&self, corner: &Corner, i: usize, walls: &WallEnds) -> Option<Piece> {
        let (way, toward) = (&corner.ways[i], corner.toward(i));
        let away = |e: &WallEnd| e.at.distance(corner.kerb);
        let end = walls
            .round(corner.kerb)
            .filter(|e| e.along.dot(way.dir) > 0.88 && e.wall.out.dot(toward) > 0.88)
            .filter(|e| e.wall.a.distance(e.wall.b) >= 2.1 && e.wall.height >= 3.2)
            .filter(|e| (e.at - corner.kerb).dot(corner.out) > -0.3)
            .min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let p = end.at + end.along * 1.05 + end.wall.out * 0.06;
        let foot = end.wall.base_y.max(self.ground.ground(p));
        // Over the shops' own signs, or under the eaves of a low house.
        let up = if end.wall.height >= 5.4 {
            4.15
        } else {
            (end.wall.height - 0.5).min(2.8)
        };
        let at = Vec3::new(p.x as f32, foot, p.y as f32);
        Some(self.piece(at, Stand::Wall, vec![self.plate(way, end.wall.out, up)]))
    }
}

#[cfg(test)]
mod tests {
    use super::super::walls::Outline;
    use super::*;
    use timefly_core::settlement::city::street_signs::{StreetPaint, StreetVoice};

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    fn looks(mount: Mount) -> StreetSigns {
        StreetSigns {
            voice: StreetVoice::WorldEnglish,
            mount,
            paint: [StreetPaint::Green, StreetPaint::Blue],
        }
    }

    /// Two streets crossing at the origin, 10 m wide with 3 m of pavement.
    fn crossing() -> Crossing {
        let arms: Vec<Arm> = [DVec2::X, DVec2::Y, -DVec2::X, -DVec2::Y]
            .map(|dir| Arm {
                dir,
                half: 5.0,
                inbound: true,
            })
            .to_vec();
        let kerbs = Kerbs {
            sidewalk_m: [3.0; 2],
            walked: true,
            cycle: [Cycle::None; 2],
            cycle_path: false,
            surface: None,
            crossing: None,
            paving: crate::paving::CONCRETE,
            guessed: [false; 2],
        };
        let streets: Vec<Street> = arms
            .iter()
            .map(|arm| Street {
                a: DVec2::ZERO,
                b: arm.dir * 80.0,
                half: 5.0,
                kerbs,
                one_way: false,
            })
            .collect();
        let junction = Junction {
            at: DVec2::ZERO,
            arms,
        };
        let mut found = of_network(&streets, &[junction], &|_| true, 0);
        assert_eq!(found.len(), 1);
        found.remove(0)
    }

    fn signs(mount: Mount, ends: &WallEnds, clear: &dyn Fn(DVec2) -> bool) -> Vec<StreetSign> {
        let mut pieces = Vec::new();
        let crossings = [crossing()];
        place(&mut pieces, &Flat, &crossings, ends, clear, &mut |_| {
            Some(looks(mount))
        });
        pieces
            .into_iter()
            .map(|p| match p {
                Piece::StreetSign(s) => s,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn no_walls() -> WallEnds {
        WallEnds::near(std::iter::empty(), HOUSE_REACH_M)
    }

    #[test]
    fn a_crossing_has_four_corners_of_two_differently_named_streets() {
        let c = crossing();
        assert_eq!(c.corners.len(), 4);
        for corner in &c.corners {
            assert!(corner.kerb.distance(corner.out * 5.0 * 2f64.sqrt()) < 1e-6);
            assert_ne!(corner.ways[0].cell, corner.ways[1].cell);
            for i in 0..2 {
                let toward = corner.toward(i);
                assert!(toward.dot(corner.ways[i].dir).abs() < 1e-9);
                assert!(toward.dot(corner.kerb) < 0.0, "back to the street's middle");
            }
        }
    }

    #[test]
    fn posts_carry_both_names_off_the_road() {
        let found = signs(Mount::Post, &no_walls(), &|_| true);
        assert_eq!(found.len(), 2, "two corners of a wide crossing");
        for sign in &found {
            assert_eq!(sign.stand, Stand::Post);
            assert!(
                sign.at.x.abs() > 5.0 && sign.at.z.abs() > 5.0,
                "{:?}",
                sign.at
            );
            let names: Vec<_> = sign.plates.iter().filter(|p| !p.finger).collect();
            assert_eq!(names.len(), 2);
            assert_ne!(names[0].paint, names[1].paint, "one runs north, one east");
        }
        let east = |p: DVec2| p.x > 0.0;
        assert!(
            signs(Mount::Post, &no_walls(), &east)
                .iter()
                .all(|s| s.at.x > 0.0)
        );
        assert!(signs(Mount::Post, &no_walls(), &|_| false).is_empty());
    }

    #[test]
    fn names_hang_on_the_corner_houses_that_stand_there() {
        // A house on the corner to the south-east (x and z both grow).
        let ring = [[8.0, 8.0], [30.0, 8.0], [30.0, 30.0], [8.0, 30.0]].map(DVec2::from);
        let c = crossing();
        let mut ends = WallEnds::near(c.corners.iter().map(|c| c.kerb), HOUSE_REACH_M);
        ends.add(&Outline {
            ring: &ring,
            base_y: 0.0,
            height: 12.0,
        });
        let found = signs(Mount::Wall, &ends, &|_| true);
        let on_wall: Vec<_> = found.iter().filter(|s| s.stand == Stand::Wall).collect();
        assert_eq!(on_wall.len(), 2);
        for sign in on_wall {
            let p = sign.at;
            // One on each face, just out of the wall, by the corner.
            assert!(p.x.min(p.z) < 8.0 && p.x.min(p.z) > 7.8, "{p:?}");
            assert!(p.x.max(p.z) > 8.0 && p.x.max(p.z) < 10.0, "{p:?}");
        }
        // No house, no wall: a post, or a pair of boards where the country has them.
        let posts = signs(Mount::Wall, &no_walls(), &|_| true);
        assert!(!posts.is_empty() && posts.iter().all(|s| s.stand == Stand::Post));
        let boards = signs(Mount::WallOrBoard, &no_walls(), &|_| true);
        assert_eq!(boards.len(), 2);
        assert!(boards.iter().all(|s| s.stand == Stand::Board));
    }

    #[test]
    fn crossings_close_together_share_one_sign_whatever_their_order() {
        let at = |x: f64, corners: usize| {
            let mut c = crossing();
            c.at.x = x;
            c.corners.truncate(corners);
            c
        };
        let mut row = vec![at(-10.0, 2), at(0.0, 4), at(15.0, 1), at(20.0, 2)];
        let kept = |row: &[Crossing]| -> Vec<f64> { apart(row).iter().map(|c| c.at.x).collect() };
        assert_eq!(kept(&row), [0.0, 20.0]);
        row.reverse();
        assert_eq!(kept(&row), [0.0, 20.0]);
    }

    #[test]
    fn each_block_signs_one_corner() {
        let block = |x: f64, y: f64| {
            let c = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]];
            (c.map(|p| DVec2::from(p) + DVec2::new(x, y)), [2.0f32; 4])
        };
        // Streets 6 m wide between the pavements: blocks 70 m and 50 m apart.
        let blocks = [
            block(0.0, 0.0),
            block(70.0, 0.0),
            block(0.0, 50.0),
            block(70.0, 50.0),
        ];
        let found = of_blocks(&blocks, 0);
        assert_eq!(found.len(), 4);
        let names = |c: &Crossing| c.corners[0].ways.map(|w| w.cell);
        // The blocks side by side share the street along them, not the one between them.
        let shared =
            |a: &Crossing, b: &Crossing| names(a).iter().filter(|c| names(b).contains(c)).count();
        assert_eq!(shared(&found[0], &found[1]), 1);
        assert_eq!(shared(&found[0], &found[3]), 0);
        let mut unpaved = blocks[0];
        unpaved.1 = [0.0; 4];
        assert!(of_blocks(&[unpaved], 0).is_empty());
    }
}
