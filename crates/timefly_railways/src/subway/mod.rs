//! A subway station as built: its rooms under the street and the stairs down to them
//! ([`Plan`]), what the fly bumps into there, and the models ([`interior`], [`street`]).
//!
//! The table ([`timefly_core::transport::subway`]) gives each station's plan. Its rooms are
//! rectangles that overlap where one opens into the next ([`Space`]), so a room's wall stands
//! wherever no other room on its level lies behind it ([`Plan::walls`]), and a stair cuts its own
//! shape out of every ceiling it comes through.
//!
//! A plan is built in metres from the station's anchor: `x` and `z` as the region's, and heights
//! from its datum ([`Station::datum`]).

mod boarding;
mod city_hall;
mod clocks;
mod entrances;
mod interior;
mod joined;
mod letters;
mod paint;
mod paris;
mod posters;
pub mod raised;
mod seoul;
mod street;
pub mod trains;
mod vault;
mod waiters;

use bevy_math::{DVec2, DVec3, Vec2, Vec3, Vec3Swizzles};
use timefly_core::deep_time::CalendarYear;
use timefly_core::flight::obstacles::{Obstacle, SlabBottom};
use timefly_core::flight::underground::Room;
use timefly_core::transport::arrivals::has_clocks;
use timefly_core::transport::subway::{
    BED_M, Chamber, City, Design, LANDING_M, OPEN_M, PASSAGE_HALF_M, SLOPE, STAIR_HALF_M,
    STAIR_WALL_M, Site, Station,
};
use timefly_geom::Hole;

pub use boarding::{
    BenchSlot, CommuterRig, RiggedWaiter, bench_front, pole_hold_pose, sit_stand_pose, turn_of,
    walk_pose,
};
pub use clocks::{PlatformClocks, Row};
pub use entrances::Entrance;
pub use interior::{Interior, interior};
pub use paint::{floor_texture, herringbone_texture, tile_texture};
use street::SIDEWALK_M;
pub use street::{Street, street};
pub use waiters::{PlatformPeople, alighting_rig};

/// Half a stair's width with its walls (m).
const BODY_HALF_M: f32 = (STAIR_HALF_M + STAIR_WALL_M) as f32;
/// The steepest a street stair gets where the ground is higher than the table expects.
const STEEPEST: f64 = 0.85;
/// The least headroom (m) where a stair goes in under the street or a floor.
const HEADROOM_M: f32 = 2.5;
/// How much rock or concrete lies over a stair where it goes in: under the street, and under a
/// ticket hall's floor.
const LINTEL_M: f32 = 0.35;
const FLOOR_SLAB_M: f32 = 0.9;
/// How far (m) the tracks run on into the dark past a hall.
const TUNNEL_M: f64 = 12.0;
/// How far (m) one room reaches into the next, so that the wall between them opens.
const OVERLAP_M: f64 = 0.3;
/// The thickness (m) of the boxes and plates the fly meets for a wall or a ceiling.
const WALL_M: f32 = 0.3;
/// How high (m) over the street the railings stop the fly.
const RAILING_M: f32 = 1.1;
/// How far apart (m) the signs with the station's name hang over a platform.
const SIGNS_EVERY_M: f32 = 27.4;
/// How high (m) over the street a fly over a stair counts as in it.
const OVER_STREET_M: f64 = 1.6;

/// What a room is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Use {
    /// Part of the platform hall of this index.
    Hall(usize),
    TicketHall,
    /// A room beside the halls, with a shape and an inside of its own.
    Chamber,
    Passage,
    Tunnel,
}

/// A room: a convex four-sided plan with a level floor.
#[derive(Clone, Debug)]
struct Space {
    /// Its corners in order round it, and which of the sides from each to the next have no wall.
    corners: [Vec2; 4],
    open: [bool; 4],
    floor: f32,
    height: f32,
    kind: Use,
}

/// A flight of stairs with walls either side.
#[derive(Clone, Debug)]
struct Run {
    /// The middle of its top step, the way it goes down, its length in plan and its fall.
    top: Vec3,
    along: Vec2,
    length: f32,
    drop: f32,
    /// Half its clear width.
    half: f32,
    /// The length open above, from its top.
    open: f32,
    /// The height of the space it arrives in.
    arrival: f32,
    /// From the sidewalk; whether people may only leave by it.
    street: Option<bool>,
    /// Between two rooms' walls, under a vault that follows it down, not through a floor.
    vaulted: bool,
    /// It has a roof over the street.
    roofed: bool,
}

impl Run {
    /// The point `u` along it and `v` to its left (looking down it, seen from above), at the
    /// height `y`.
    fn at(&self, u: f32, v: f32, y: f32) -> Vec3 {
        let p = self.top.xz() + self.along * u + self.along.perp() * v;
        Vec3::new(p.x, y, p.y)
    }

    /// Its floor's height `u` along it.
    fn floor(&self, u: f32) -> f32 {
        self.top.y - self.drop * (u / self.length).clamp(0.0, 1.0)
    }

    fn foot(&self) -> f32 {
        self.top.y - self.drop
    }

    /// The height of the ceiling over it, from where it goes in to its foot.
    fn soffit(&self, u: f32) -> f32 {
        let high = self.top.y - self.lintel();
        let low = self.foot() + self.arrival;
        high + (low - high) * ((u - self.open) / (self.length - self.open)).clamp(0.0, 1.0)
    }

    fn lintel(&self) -> f32 {
        if self.street.is_some() {
            LINTEL_M
        } else {
            FLOOR_SLAB_M
        }
    }

    /// The plan from `a` to `b` along it, `half` to either side.
    fn plan(&self, a: f32, b: f32, half: f32) -> [Vec2; 4] {
        [(a, -half), (b, -half), (b, half), (a, half)].map(|(u, v)| self.at(u, v, 0.0).xz())
    }

    /// The plan of the whole of it with its walls.
    fn body(&self) -> [Vec2; 4] {
        let half = self.half + STAIR_WALL_M as f32;
        self.plan(-(STAIR_WALL_M as f32), self.length, half)
    }
}

/// A stretch of wall, seen from the side its room is on.
#[derive(Clone, Copy, Debug)]
struct Wall {
    from: Vec2,
    to: Vec2,
    floor: f32,
    top: f32,
    /// Into the room.
    inward: Vec2,
    kind: Use,
}

/// A station's rooms and stairs, laid out on the ground of a region.
pub struct Plan {
    /// The station's datum over its anchor, in region metres.
    pub origin: DVec3,
    /// How it is built, and in which year it stands.
    design: Design,
    city: City,
    era: Era,
    /// The rooms beside the halls: the middle of each, its first side's direction and half its
    /// sides. And the piers in them.
    chambers: Vec<(Vec2, Vec2, Vec2)>,
    piers: Vec<joined::Pier>,
    spaces: Vec<Space>,
    runs: Vec<Run>,
    walls: Vec<Wall>,
    /// The ceilings, in convex pieces, each with its height and the room's use.
    ceilings: Vec<(Vec<Vec2>, f32, Use)>,
    /// The ticket halls' floors, left open where stairs go down through them.
    floors: Vec<(Vec<Vec2>, f32, Use)>,
    halls: Vec<BuiltHall>,
}

/// A platform hall in the plan's metres.
struct BuiltHall {
    floor: f32,
    height: f32,
    /// Its walls', platforms' and tracks' lines along it, and each one's offset.
    walls: [Vec<Vec2>; 2],
    platforms: Vec<[Vec<Vec2>; 2]>,
    tracks: Vec<Vec<Vec2>>,
    /// Which walls stand on a platform (the others on a track bed).
    on_platform: [bool; 2],
    /// What carries its roof is not the usual rows of columns.
    own_columns: bool,
    /// Its ceiling is a vault from wall to wall ([`vault`]), `height` high in the middle.
    vaulted: bool,
    /// The routes that stop at it, where they are not all of the station's.
    routes: Vec<String>,
}

fn v2(p: DVec2) -> Vec2 {
    p.as_vec2()
}

fn mean(corners: &[Vec2]) -> Vec2 {
    corners.iter().sum::<Vec2>() / corners.len() as f32
}

fn area(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    let twice: f32 = (0..n).map(|i| poly[i].perp_dot(poly[(i + 1) % n])).sum();
    twice / 2.0
}

/// `corners` in counter-clockwise order.
fn wound(mut corners: [Vec2; 4]) -> [Vec2; 4] {
    if area(&corners) < 0.0 {
        corners.reverse();
    }
    corners
}

/// What is left of the convex `poly` outside the convex `hole`, in convex pieces.
fn cut_out(poly: Vec<Vec2>, hole: &[Vec2; 4]) -> Vec<Vec<Vec2>> {
    let hole = Hole {
        corners: *hole,
        low: -1.0,
        high: 1.0,
    };
    let face: Vec<Vec3> = poly.iter().map(|p| p.extend(0.0).xzy()).collect();
    match hole.cut(&face) {
        Some(pieces) => pieces
            .into_iter()
            .map(|piece| piece.into_iter().map(Vec3::xz).collect())
            .collect(),
        None => vec![poly],
    }
}

/// The shares of the segment from `a` to `b` inside the convex `quad`.
fn inside(a: Vec2, b: Vec2, quad: &[Vec2; 4]) -> Option<(f32, f32)> {
    let quad = wound(*quad);
    let (mut from, mut to) = (0.0f32, 1.0f32);
    for i in 0..4 {
        let (p, q) = (quad[i], quad[(i + 1) % 4]);
        let dir = (q - p).normalize_or_zero();
        // A wall along the edge of another room is not inside it.
        let (sa, sb) = (dir.perp_dot(a - p) - 0.01, dir.perp_dot(b - p) - 0.01);
        if sa < 0.0 && sb < 0.0 {
            return None;
        }
        if sa < 0.0 {
            from = from.max(sa / (sa - sb));
        } else if sb < 0.0 {
            to = to.min(sa / (sa - sb));
        }
    }
    (to - from > 1e-4).then_some((from, to))
}

impl Plan {
    /// Lays out `station` at `site` as it is in `era`, on `ground(x, z)`, the region's drawn
    /// ground (m).
    pub fn new(station: &Station, site: &Site, era: Era, ground: impl Fn(DVec2) -> f64) -> Self {
        let datum = station.datum(site, &ground);
        let place = |p: [f64; 2]| v2(site.along(p));
        let turn = |d: [f64; 2]| v2(site.along(d));
        let mut plan = Self {
            origin: DVec3::new(site.anchor.x, datum, site.anchor.y),
            design: station.design,
            city: station.division.city(),
            era,
            chambers: joined::placed(&station.chambers, place),
            piers: Vec::new(),
            spaces: Vec::new(),
            runs: Vec::new(),
            walls: Vec::new(),
            ceilings: Vec::new(),
            floors: Vec::new(),
            halls: Vec::new(),
        };
        for (i, hall) in station.halls.iter().enumerate() {
            plan.add_hall(i, hall, station.height_m(i), &place);
        }
        let arrival = -station.floor as f32;
        let height = station.arrival_height_m() as f32;
        let first = &station.halls[0];
        for &[a, b] in &station.rooms {
            let part = first.part(a, b);
            let [left, right] = part.walls.map(|t| part.line(t));
            let n = left.len();
            for i in 1..n {
                plan.spaces.push(Space {
                    corners: wound(
                        [left[i - 1], left[i], right[i], right[i - 1]].map(|p| place(p.to_array())),
                    ),
                    open: [false; 4],
                    floor: arrival,
                    height,
                    kind: Use::TicketHall,
                });
                // The rooms of a bent hall open into each other.
                if n > 2 {
                    plan.open_ends(
                        i > 1,
                        i + 1 < n,
                        [left[i - 1], right[i - 1]],
                        [left[i], right[i]],
                        &place,
                    );
                }
            }
        }
        for room in &station.chambers {
            plan.add_chamber(room, arrival, &place);
        }
        let open = station.stairs.iter().filter(|s| s.is_open(era.year));
        for (index, s) in open.enumerate() {
            let at = place(s.at);
            let along = turn(s.dir).normalize();
            let top = ground(site.at(s.at)) - datum + f64::from(SIDEWALK_M);
            let drop = top + station.floor;
            // Ground much lower than the table's leaves no stair to draw.
            if drop < 1.2 {
                continue;
            }
            // Under lower ground than the table's the stair is shorter and the landing longer.
            let length = (drop / SLOPE)
                .min(s.run)
                .max(drop / STEEPEST)
                .max(OPEN_M + 0.6);
            let run = Run {
                top: Vec3::new(at.x, top as f32, at.y),
                along,
                length: length as f32,
                drop: drop as f32,
                half: STAIR_HALF_M as f32,
                open: OPEN_M as f32,
                arrival: height,
                street: Some(s.exit),
                vaulted: false,
                roofed: match plan.city {
                    City::NewYork => false,
                    City::Beijing | City::Shanghai => true,
                    City::Seoul => seoul::has_canopy(era.year, index),
                    City::Paris => index == 0 && paris::has_kiosk(station, era.year),
                },
            };
            let end = s.run.max(length) + LANDING_M;
            let half = PASSAGE_HALF_M as f32;
            plan.spaces.push(Space {
                corners: wound(run.plan((length - OVERLAP_M) as f32, end as f32, half)),
                open: [false; 4],
                floor: arrival,
                height,
                kind: Use::Passage,
            });
            if let Some(to) = s.to {
                let from = at + along * (end - PASSAGE_HALF_M) as f32;
                let way = place(to) - from;
                let dir = way.normalize_or(along);
                let side = dir.perp() * half;
                let (a, b) = (from - dir * (0.6 * half), from + dir * (way.length() + 1.2));
                plan.spaces.push(Space {
                    corners: wound([a - side, b - side, b + side, a + side]),
                    open: [false; 4],
                    floor: arrival,
                    height,
                    kind: Use::Passage,
                });
            }
            plan.runs.push(run);
        }
        for f in &station.flights {
            let at = place(f.at);
            let foot = -station.halls[f.hall].depth as f32;
            let drop = f.drop as f32;
            let mut run = Run {
                top: Vec3::new(at.x, foot + drop, at.y),
                along: turn(f.dir).normalize(),
                length: drop / SLOPE as f32,
                drop,
                half: f.half.unwrap_or(STAIR_HALF_M) as f32,
                open: ((HEADROOM_M + FLOOR_SLAB_M) / SLOPE as f32).min(drop / SLOPE as f32 - 0.3),
                arrival: station.height_m(f.hall) as f32,
                street: None,
                vaulted: station.design == Design::CityHall,
                roofed: false,
            };
            if let Some(hall) = plan.hall_under(&run) {
                run.arrival = hall.arrival(&run);
            }
            plan.runs.push(run);
        }
        if matches!(plan.design, Design::GrandCentral | Design::TimesSquare) {
            plan.piers = joined::piers(&plan, &plan.chambers);
        }
        plan.raise_walls();
        plan.lay_ceilings();
        plan
    }

    fn add_chamber(&mut self, room: &Chamber, floor: f32, place: &impl Fn([f64; 2]) -> Vec2) {
        let (centre, dir) = (DVec2::from(room.centre), DVec2::from(room.dir));
        let [a, b] = [dir * room.half[0], dir.perp() * room.half[1]];
        let corners = [-a - b, a - b, a + b, b - a];
        self.spaces.push(Space {
            corners: wound(corners.map(|c| place((centre + c).to_array()))),
            open: [false; 4],
            floor,
            height: room.height as f32,
            kind: match self.design {
                Design::CityHall => Use::Chamber,
                _ => Use::TicketHall,
            },
        });
    }

    fn open_ends(
        &mut self,
        first: bool,
        last: bool,
        near: [DVec2; 2],
        far: [DVec2; 2],
        place: &impl Fn([f64; 2]) -> Vec2,
    ) {
        let space = self.spaces.last_mut().expect("a room");
        for (open, ends) in [(first, near), (last, far)] {
            if !open {
                continue;
            }
            let mid = ends.map(|p| place(p.to_array()));
            let mid = (mid[0] + mid[1]) / 2.0;
            for i in 0..4 {
                let side = (space.corners[i] + space.corners[(i + 1) % 4]) / 2.0;
                if side.distance(mid) < 0.05 {
                    space.open[i] = true;
                }
            }
        }
    }

    fn add_hall(
        &mut self,
        index: usize,
        hall: &timefly_core::transport::subway::Hall,
        height: f64,
        place: &impl Fn([f64; 2]) -> Vec2,
    ) {
        let floor = -hall.depth as f32;
        let height = height as f32;
        let line = |t: f64| hall.line(t);
        let placed =
            |l: Vec<DVec2>| -> Vec<Vec2> { l.into_iter().map(|p| place(p.to_array())).collect() };
        let [left, right] = hall.walls.map(line);
        let n = left.len();
        for i in 1..n {
            self.spaces.push(Space {
                corners: wound(
                    [left[i - 1], left[i], right[i], right[i - 1]].map(|p| place(p.to_array())),
                ),
                open: [false; 4],
                floor,
                height,
                kind: Use::Hall(index),
            });
            self.open_ends(
                i > 1,
                i + 1 < n,
                [left[i - 1], right[i - 1]],
                [left[i], right[i]],
                place,
            );
        }
        let edge = |t: f64| {
            hall.platforms
                .iter()
                .any(|p| p.iter().any(|e| (e - t).abs() < 0.05))
        };
        self.halls.push(BuiltHall {
            floor,
            height,
            walls: hall.walls.map(|t| placed(line(t))),
            platforms: hall
                .platforms
                .iter()
                .map(|p| p.map(|t| placed(line(t))))
                .collect(),
            tracks: hall.tracks.iter().map(|&t| placed(line(t))).collect(),
            on_platform: hall.walls.map(edge),
            own_columns: match self.design {
                Design::CityHall => true,
                Design::GrandCentral => index == 0,
                _ => self.city == City::Paris,
            },
            vaulted: self.city == City::Paris,
            routes: hall.routes.clone(),
        });
        let bore = match self.design {
            Design::CityHall => city_hall::BORE_M,
            _ if self.city == City::Paris => vault::BORE_M,
            _ => height,
        };
        // The tracks between two platforms, or beside the outer one, run on together.
        let mut edges = vec![hall.walls[0]];
        edges.extend(hall.platforms.iter().flatten());
        edges.push(hall.walls[1]);
        let length = hall.length_m();
        for beds in edges.as_chunks::<2>().0 {
            if beds[1] - beds[0] < 2.0 {
                continue;
            }
            for (from, to) in [
                (-TUNNEL_M, OVERLAP_M),
                (length - OVERLAP_M, length + TUNNEL_M),
            ] {
                let corner = |s, t| place(hall.point(s, t));
                self.spaces.push(Space {
                    corners: wound([
                        corner(from, beds[0]),
                        corner(to, beds[0]),
                        corner(to, beds[1]),
                        corner(from, beds[1]),
                    ]),
                    open: [false; 4],
                    floor: floor - BED_M as f32,
                    height: bore + BED_M as f32,
                    kind: Use::Tunnel,
                });
            }
        }
    }

    /// Whether a wall of a tunnel stands across it, not along it.
    fn is_across_a_track(&self, wall: &Wall) -> bool {
        let middle = (wall.from + wall.to) / 2.0;
        let tracks = self.halls.iter().flat_map(|h| &h.tracks);
        let ends = tracks.flat_map(|t| {
            let n = t.len();
            [(t[0], t[0] - t[1]), (t[n - 1], t[n - 1] - t[n - 2])]
        });
        let near = ends.min_by(|a, b| a.0.distance(middle).total_cmp(&b.0.distance(middle)));
        near.is_some_and(|(_, out)| wall.inward.dot(out.normalize_or_zero()).abs() > 0.7)
    }

    /// Whether two rooms are on one level, so that they open into each other where they meet.
    fn meet(a: &Space, b: &Space) -> bool {
        (a.floor - b.floor).abs() < BED_M as f32 + 0.1
    }

    /// The stairs that come down into rooms at `floor`, or stand in them.
    fn arriving(&self, floor: f32) -> impl Iterator<Item = &Run> {
        self.runs
            .iter()
            .filter(move |r| (r.foot() - floor).abs() < BED_M as f32 + 0.1)
    }

    fn raise_walls(&mut self) {
        let mut walls = Vec::new();
        for (i, space) in self.spaces.iter().enumerate() {
            let centre = mean(&space.corners);
            for k in (0..4).filter(|&k| !space.open[k]) {
                let (a, b) = (space.corners[k], space.corners[(k + 1) % 4]);
                if a.distance(b) < 0.02 {
                    continue;
                }
                let others = self
                    .spaces
                    .iter()
                    .enumerate()
                    .filter(|(j, s)| *j != i && Self::meet(space, s))
                    .map(|(_, s)| s.corners);
                // A vaulted stair opens the wall it leaves by as well.
                let leaving = self.runs.iter().filter(|r| {
                    r.vaulted && space.kind == Use::Chamber && (r.top.y - space.floor).abs() < 0.1
                });
                let bodies = self.arriving(space.floor).chain(leaving).map(Run::body);
                let mut gone: Vec<(f32, f32)> = others
                    .chain(bodies)
                    .filter_map(|q| inside(a, b, &q))
                    .collect();
                gone.sort_by(|p, q| p.0.total_cmp(&q.0));
                let out = (b - a).perp().normalize();
                let inward = if out.dot(centre - a) < 0.0 { -out } else { out };
                let mut from = 0.0;
                for (s, e) in gone.into_iter().chain([(1.0, 1.0)]) {
                    if (s - from) * a.distance(b) > 0.02 {
                        walls.push(Wall {
                            from: a.lerp(b, from),
                            to: a.lerp(b, s),
                            floor: space.floor,
                            top: space.floor + space.height,
                            inward,
                            kind: space.kind,
                        });
                    }
                    from = from.max(e);
                }
            }
        }
        self.walls = walls;
    }

    fn lay_ceilings(&mut self) {
        for space in &self.spaces {
            if let Use::Hall(i) = space.kind
                && self.halls[i].vaulted
            {
                continue;
            }
            let top = space.floor + space.height;
            let mut pieces = vec![space.corners.to_vec()];
            // A lower room's ceiling, seen from a higher one, would lie across the stair.
            for run in &self.runs {
                if run.foot() < top - 0.5 && run.top.y > top {
                    pieces = pieces
                        .into_iter()
                        .flat_map(|p| cut_out(p, &run.body()))
                        .collect();
                }
            }
            self.ceilings
                .extend(pieces.into_iter().map(|p| (p, top, space.kind)));
            if matches!(space.kind, Use::TicketHall | Use::Passage) {
                let mut pieces = vec![space.corners.to_vec()];
                for run in self.runs.iter().filter(|r| r.street.is_none()) {
                    if (run.top.y - space.floor).abs() < 0.1 {
                        let hole = run.plan(0.0, run.open, run.half);
                        pieces = pieces.into_iter().flat_map(|p| cut_out(p, &hole)).collect();
                    }
                }
                self.floors
                    .extend(pieces.into_iter().map(|p| (p, space.floor, space.kind)));
            }
        }
    }

    /// Each platform's top in convex pieces, open where a stair goes on down through it.
    fn platform_tops(&self, hall: &BuiltHall) -> Vec<Vec<Vec<Vec2>>> {
        let through = |r: &&Run| r.top.y > hall.floor - 0.1 && r.foot() < hall.floor - 1.0;
        hall.platforms
            .iter()
            .map(|[left, right]| {
                let mut pieces: Vec<Vec<Vec2>> = (1..left.len())
                    .map(|i| vec![left[i - 1], left[i], right[i], right[i - 1]])
                    .collect();
                for run in self.runs.iter().filter(through) {
                    let hole = if run.top.y > hall.floor + 1.0 {
                        run.body()
                    } else {
                        run.plan(0.0, run.open, run.half)
                    };
                    pieces = pieces.into_iter().flat_map(|p| cut_out(p, &hole)).collect();
                }
                pieces
            })
            .collect()
    }

    /// Whether a stair goes through the space over `p` between the heights `low` and `high`.
    fn in_a_stair(&self, p: Vec2, low: f32, high: f32) -> bool {
        self.runs.iter().any(|r| {
            let quad = r.plan(-0.8, r.length + 0.5, r.half + STAIR_WALL_M as f32 + 0.35);
            r.foot() < high && r.top.y > low && inside(p, p + Vec2::splat(1e-3), &quad).is_some()
        })
    }

    /// Whether a straight walk from `a` to `b` on the platform at `floor_y` stays on one platform
    /// and clears stairs and `posts`.
    pub fn clear_walk(&self, a: Vec2, b: Vec2, floor_y: f32, posts: &[Vec2]) -> bool {
        let Some(hall) = self.halls.iter().find(|h| (h.floor - floor_y).abs() < 0.35) else {
            return false;
        };
        let samples: [Vec2; 5] = std::array::from_fn(|i| a.lerp(b, i as f32 / 4.0));
        let on_plat = |p: Vec2, [l, r]: &[Vec<Vec2>; 2]| {
            (1..l.len()).any(|k| {
                inside(p, p + Vec2::splat(1e-3), &[l[k - 1], l[k], r[k], r[k - 1]]).is_some()
            })
        };
        let same_platform = hall
            .platforms
            .iter()
            .any(|plat| samples.iter().all(|&p| on_plat(p, plat)));
        if !same_platform {
            return false;
        }
        let seg = b - a;
        let len_sq = seg.length_squared();
        let clear_posts = posts.iter().all(|&post| {
            let t = if len_sq > 1e-6 {
                ((post - a).dot(seg) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (a + seg * t).distance(post) >= 0.42
        });
        clear_posts
            && samples
                .iter()
                .all(|&p| !self.in_a_stair(p, floor_y, floor_y + 2.0))
    }

    /// The countdown clocks over its platforms, between the signs with its name.
    pub fn clocks(&self) -> Vec<PlatformClocks> {
        /// How far (m) a clock hangs under the ceiling, and from a sign or a stair at the least.
        const DOWN_M: f32 = 0.72;
        const CLEAR_M: f32 = 2.0;
        if self.design == Design::CityHall || !has_clocks(self.era.year) {
            return Vec::new();
        }
        let mut all = Vec::new();
        for (h, hall) in self.halls.iter().enumerate() {
            for (p, [left, right]) in hall.platforms.iter().enumerate() {
                let mid: Vec<Vec2> = left.iter().zip(right).map(|(a, b)| (a + b) / 2.0).collect();
                let signs: Vec<Vec2> = spaced(&mid, SIGNS_EVERY_M).map(|s| s.0).collect();
                let free = |(at, _): &(Vec2, Vec2)| {
                    let y = hall.ceiling(*at) - DOWN_M;
                    signs.iter().all(|s| s.distance(*at) > CLEAR_M)
                        && !self.in_a_stair(*at, y - 0.5, y + 0.5)
                };
                let mut clocks = PlatformClocks::new([h, p]);
                let places: Vec<(Vec2, Vec2)> = spaced(&mid, 1.0).filter(free).collect();
                // Three to a full train's length, each as near to its best place as may be.
                for share in [1, 3, 5] {
                    let best = mid[0].lerp(mid[mid.len() - 1], share as f32 / 6.0);
                    let near = places
                        .iter()
                        .min_by(|a, b| a.0.distance(best).total_cmp(&b.0.distance(best)));
                    if let Some(&(at, dir)) = near.filter(|n| n.0.distance(best) < 12.0) {
                        let top = hall.ceiling(at);
                        let y = top - DOWN_M;
                        clocks.hang(Vec3::new(at.x, y, at.y), Vec3::new(dir.x, 0.0, dir.y), top);
                    }
                }
                if !clocks.is_empty() {
                    all.push(clocks);
                }
            }
        }
        all
    }

    /// The floor the street stairs arrive on.
    fn spaces_floor(&self) -> f32 {
        let street = self.runs.iter().find(|r| r.street.is_some());
        street.map_or(0.0, Run::foot)
    }

    fn world(&self, p: Vec2, y: f32) -> DVec3 {
        self.origin + Vec3::new(p.x, y, p.y).as_dvec3()
    }

    /// The rooms the fly may be in under the street, in region metres. A platform hall's floor is
    /// its track bed: the platforms are boxes that stand on it.
    pub fn rooms(&self) -> Vec<Room> {
        let mut rooms = Vec::new();
        for (space, bed) in self
            .spaces
            .iter()
            .map(|s| (s, matches!(s.kind, Use::Hall(_))))
        {
            let c = space.corners;
            let drop = if bed { BED_M as f32 } else { 0.0 };
            // Along whichever way it is longer; a bent hall's parts are wedges, and overlap.
            let (p, q) = (c[1] - c[0], c[2] - c[1]);
            let (a, b) = if p.length() + (c[3] - c[2]).length() >= 2.0 * q.length() {
                ((c[0] + c[3]) / 2.0, (c[1] + c[2]) / 2.0)
            } else {
                ((c[0] + c[1]) / 2.0, (c[3] + c[2]) / 2.0)
            };
            // Wide enough for every corner: between two parts of a bend there may be no gap.
            let half = {
                let dir = (b - a).normalize_or_zero();
                c.iter()
                    .map(|&k| dir.perp_dot(k - a).abs())
                    .fold(0.0f32, f32::max)
            };
            let skew = {
                let dir = (b - a).normalize_or_zero();
                let reach = c.map(|k| (k - a).dot(dir));
                let last = (b - a).length();
                reach.iter().fold(0.0f32, |m, &r| m.max(-r).max(r - last))
            };
            let dir = (b - a).normalize_or_zero();
            let y = space.floor - drop;
            rooms.push(Room {
                ends: [self.world(a - dir * skew, y), self.world(b + dir * skew, y)],
                half_width_m: f64::from(half),
                height_m: f64::from(space.height + drop),
            });
        }
        for run in &self.runs {
            let ends =
                |a: f32, b: f32| [a, b].map(|u| self.world(run.at(u, 0.0, 0.0).xz(), run.floor(u)));
            rooms.push(Room {
                ends: ends(0.0, run.length),
                half_width_m: f64::from(run.half),
                height_m: f64::from(HEADROOM_M),
            });
            if run.street.is_some() {
                // Open to the sky, so that the fly can also come in from above.
                let under = f64::from(run.top.y - run.floor(run.open));
                rooms.push(Room {
                    ends: ends(0.0, run.open),
                    half_width_m: f64::from(run.half),
                    height_m: under + OVER_STREET_M,
                });
            }
        }
        rooms
    }

    /// How high the wall over the foot of a stair goes that comes out under a vault.
    fn over_foot(&self, run: &Run) -> Option<f32> {
        let hall = self.hall_under(run)?;
        Some(hall.floor + hall.height)
    }

    /// The vaulted hall that a stair inside comes down to.
    fn hall_under(&self, run: &Run) -> Option<&BuiltHall> {
        let to = |h: &&BuiltHall| h.vaulted && (h.floor - run.foot()).abs() < 0.1;
        self.halls.iter().find(to).filter(|_| run.street.is_none())
    }

    /// The stairs with roofs over them.
    fn shelters(&self) -> impl Iterator<Item = &Run> {
        self.runs.iter().filter(|r| r.roofed)
    }

    /// Everything the fly bumps into, in region metres.
    pub fn obstacles(&self) -> Vec<Obstacle> {
        let mut out = Vec::new();
        let mut slab = |a: Vec2, b: Vec2, thick: f32, low: f32, high: f32| {
            let along = b - a;
            let mid = (a + b) / 2.0;
            out.push(Obstacle::OrientedBox {
                centre_m: self.world(mid, (low + high) / 2.0),
                half_m: Vec3::new(along.length() / 2.0, (high - low) / 2.0, thick / 2.0),
                // The box's own x axis, (cos, −sin) in plan, along the wall.
                yaw: (-along.y).atan2(along.x),
            });
        };
        for w in &self.walls {
            let low = match w.kind {
                Use::Hall(_) => w.floor - BED_M as f32,
                _ => w.floor,
            };
            let back = w.inward * (WALL_M / 2.0);
            slab(w.from - back, w.to - back, WALL_M, low, w.top);
        }
        for hall in &self.halls {
            for p in hall.columns() {
                slab(
                    p - Vec2::X * 0.14,
                    p + Vec2::X * 0.14,
                    0.28,
                    hall.floor - BED_M as f32,
                    hall.floor + hall.height,
                );
            }
        }
        for (p, along) in self.turnstiles() {
            let floor = self.spaces_floor();
            slab(p - along * 0.45, p + along * 0.45, 0.24, floor, floor + 1.0);
        }
        for p in &self.piers {
            let side = p.along * joined::PIER_HALF_M;
            let thick = 2.0 * joined::PIER_HALF_M;
            slab(p.at - side, p.at + side, thick, p.floor, p.top);
        }
        if let Some((at, along, half)) = city_hall::booth(self) {
            let floor = self.spaces_floor();
            let side = along * half.x;
            slab(
                at - side,
                at + side,
                half.z * 2.0,
                floor,
                floor + half.y * 2.0,
            );
        }
        let wall = STAIR_WALL_M as f32;
        for run in &self.runs {
            let half = run.half + wall / 2.0;
            let at = |u: f32, v: f32| run.at(u, v, 0.0).xz();
            if run.vaulted {
                for v in [-half, half] {
                    let high = run.top.y + city_hall::OVER_STAIR_M;
                    slab(at(0.0, v), at(run.length, v), wall, run.foot(), high);
                }
                continue;
            }
            let railing = match run.street {
                Some(_) if self.has_kiosks() => city_hall::EAVES_M,
                Some(_) => RAILING_M,
                None => 1.0,
            };
            let (low, rim) = (run.foot(), run.top.y + railing);
            for v in [-half, half] {
                slab(at(0.0, v), at(run.open + wall, v), wall, low, rim);
                slab(
                    at(run.open, v),
                    at(run.length, v),
                    wall,
                    low,
                    run.top.y - 0.1,
                );
            }
            if let Some(high) = self.over_foot(run) {
                let end = run.length - wall / 2.0;
                slab(at(end, -half), at(end, half), wall, run.soffit(end), high);
            }
            // Its far end over the street, and the back of it under its top step.
            let far = run.open + wall / 2.0;
            slab(
                at(far, -half),
                at(far, half),
                wall,
                run.soffit(run.open),
                rim,
            );
            let back = -wall / 2.0;
            slab(at(back, -half), at(back, half), wall, low, run.top.y - 0.1);
        }
        for (a, b, thick, [low, high]) in self.shelters().flat_map(street::shelter_boxes) {
            slab(a, b, thick, low, high);
        }
        let mut slabs = self.flats();
        let lift = |p: Vec2, y: f32| (self.world(p, y)).as_vec3();
        if self.design == Design::CityHall {
            slabs.extend(city_hall::shells(self).map(|(face, thick)| {
                let up = Vec3::Y * thick;
                (
                    face.map(|p| (self.origin + (p + up).as_dvec3()).as_vec3()),
                    thick,
                )
            }));
        }
        for run in &self.runs {
            let half = run.half + wall / 2.0;
            // Its ceiling, and its steps: a room round it may have a lower floor.
            for (from, height) in [(run.open, None), (0.0, Some(0.0f32))] {
                if run.vaulted && height.is_none() {
                    continue;
                }
                let c = [
                    (from, -half),
                    (run.length, -half),
                    (run.length, half),
                    (from, half),
                ]
                .map(|(u, v)| {
                    let y = height.map_or(run.soffit(u) + WALL_M, |h| run.floor(u) + h);
                    lift(run.at(u, v, 0.0).xz(), y)
                });
                slabs.push(([c[0], c[1], c[2]], WALL_M));
                slabs.push(([c[0], c[2], c[3]], WALL_M));
            }
        }
        out.extend(slabs.into_iter().map(|([a, b, c], depth)| Obstacle::Slab {
            // Wound to face up.
            top: if (b - a).cross(c - a).y >= 0.0 {
                [a, b, c]
            } else {
                [a, c, b]
            },
            bottom: SlabBottom::Depth(depth),
        }));
        out
    }

    /// The ceilings, the vaults and the platforms' tops as triangles, each with how thick it is
    /// from there down.
    fn flats(&self) -> Vec<([Vec3; 3], f32)> {
        let mut found = Vec::new();
        let mut fan = |corners: &[Vec3], thick: f32| {
            let c: Vec<Vec3> = corners
                .iter()
                .map(|p| self.world(p.xz(), p.y).as_vec3())
                .collect();
            found.extend((2..c.len()).map(|i| ([c[0], c[i - 1], c[i]], thick)));
        };
        let level = |piece: &[Vec2], y: f32| -> Vec<Vec3> {
            piece.iter().map(|p| Vec3::new(p.x, y, p.y)).collect()
        };
        for (piece, top, _) in &self.ceilings {
            fan(&level(piece, top + WALL_M), WALL_M);
        }
        for hall in &self.halls {
            for piece in self.platform_tops(hall).into_iter().flatten() {
                fan(&level(&piece, hall.floor), BED_M as f32);
            }
            for piece in hall.vault(&self.runs) {
                let raised = piece.corners.iter().map(|(p, _)| *p + Vec3::Y * WALL_M);
                fan(&raised.collect::<Vec<_>>(), WALL_M);
            }
        }
        found
    }

    /// Of [`Self::obstacles`], what stands up out of the street: the stairs' railings and walls.
    pub fn over_street<'a>(&self, all: &'a [Obstacle]) -> impl Iterator<Item = &'a Obstacle> {
        // Everything else lies under the datum, the lowest ground over it.
        let least = self.origin.y + f64::from(RAILING_M) / 2.0;
        all.iter().filter(move |o| o.top_m() > least)
    }

    /// Whether a room of `kind` is built and fitted as in every station, or by hand.
    fn is_plain(&self, kind: Use) -> bool {
        self.design != Design::CityHall || kind == Use::Passage
    }

    /// Whether its street stairs have roofs, as the first subway's entrances did.
    fn has_kiosks(&self) -> bool {
        self.design == Design::CityHall && self.era.year <= CalendarYear(1945)
    }

    /// The turnstiles across the landing at each street stair's foot, with the way through them.
    /// City Hall closed before it had any.
    fn turnstiles(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.runs
            .iter()
            .filter(|r| r.street.is_some() && self.design != Design::CityHall)
            .flat_map(|r| {
                // Space three cabinets symmetrically on the landing, well clear of the stair foot.
                [-0.95f32, 0.0, 0.95].map(|v| (r.at(r.length + 1.85, v, 0.0).xz(), r.along))
            })
            // None where the next stair down begins.
            .filter(|(p, _)| {
                self.runs.iter().filter(|r| r.street.is_none()).all(|r| {
                    let q = *p - r.top.xz();
                    let (u, v) = (r.along.dot(q), r.along.perp_dot(q).abs());
                    u < -2.0 || u > r.open + 0.8 || v > BODY_HALF_M + 0.8
                })
            })
    }

    /// How far (m) `p` is from the nearest of its street stairs, in plan.
    pub fn distance_to_street_m(&self, p: DVec2) -> f64 {
        self.runs
            .iter()
            .filter(|r| r.street.is_some())
            .map(|r| self.world(r.top.xz(), 0.0).xz().distance(p))
            .fold(f64::INFINITY, f64::min)
    }

    /// How far (m) `p` is from the nearest of its tracks, in plan.
    pub fn distance_to_tracks_m(&self, p: DVec2) -> f64 {
        let p = (p - self.origin.xz()).as_vec2();
        let tracks = self.halls.iter().flat_map(|h| &h.tracks);
        let legs = tracks.flat_map(|t| t.windows(2));
        let nearest = legs.map(|leg| {
            let along = leg[1] - leg[0];
            let share = (p - leg[0]).dot(along) / along.length_squared();
            leg[0].lerp(leg[1], share.clamp(0.0, 1.0)).distance(p)
        });
        f64::from(nearest.fold(f32::INFINITY, f32::min))
    }
}

impl BuiltHall {
    /// The feet of its columns: along both edges of each platform and between its tracks.
    fn columns(&self) -> Vec<Vec2> {
        if self.own_columns {
            return Vec::new();
        }
        /// Between columns, and from a platform's edge to its columns (m).
        const EVERY_M: f32 = 4.57;
        const IN_M: f32 = 0.62;
        let mut found = Vec::new();
        for (i, [left, right]) in self.platforms.iter().enumerate() {
            let outer = [
                i == 0 && self.on_platform[0],
                i + 1 == self.platforms.len() && self.on_platform[1],
            ];
            for (edge, other, wall) in [(left, right, outer[0]), (right, left, outer[1])] {
                if wall {
                    continue;
                }
                for (p, q) in spaced(edge, EVERY_M).zip(spaced(other, EVERY_M)) {
                    found.push(p.0 + (q.0 - p.0).normalize_or_zero() * IN_M);
                }
            }
        }
        for pair in self.tracks.windows(2) {
            let gap = pair[0][0].distance(pair[1][0]);
            if gap < 4.5 {
                let mid: Vec<Vec2> = pair[0]
                    .iter()
                    .zip(&pair[1])
                    .map(|(a, b)| (a + b) / 2.0)
                    .collect();
                found.extend(spaced(&mid, EVERY_M).map(|p| p.0));
            }
        }
        found
    }
}

/// Points every `step` metres along `line`, with the line's direction there.
fn spaced(line: &[Vec2], step: f32) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    let length: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
    let count = (length / step).floor() as usize;
    let first = (length - (count.max(1) - 1) as f32 * step) / 2.0;
    (0..count).map(move |i| {
        let mut s = first + i as f32 * step;
        for w in line.windows(2) {
            let l = w[0].distance(w[1]);
            if s <= l {
                let dir = (w[1] - w[0]) / l;
                return (w[0] + dir * s, dir);
            }
            s -= l;
        }
        (line[line.len() - 1], Vec2::X)
    })
}

/// What a station looks like in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Era {
    pub year: CalendarYear,
}

impl Era {
    /// Fluorescent tubes, not bulbs.
    fn tubes(self) -> bool {
        self.year >= CalendarYear(1960)
    }

    /// The black signs with white letters and coloured discs.
    fn black_signs(self) -> bool {
        self.year >= CalendarYear(1972)
    }

    /// The street lamps tell by their colour whether the entrance is always open.
    fn coloured_globes(self) -> bool {
        self.year >= CalendarYear(1982)
    }
}

#[cfg(test)]
mod tests;
