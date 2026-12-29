//! A home's rooms: its storeys, the walls between its rooms with their doorways, its stairs,
//! and which of its windows stand open. Everything is in the building's own axes, in metres:
//! x and z from its middle, y from its foot.
//!
//! **There is always a way through.** Every room is joined to the others by open doorways and
//! stairs, and a home has at least two ways out: windows its walls are painted with where it has
//! them, or its front door, or a window of its own making.

use bevy_math::{Vec2, Vec3};
use bevy_mesh::Mesh;
use timefly_settlement::kits::Facade;

use crate::cut::{Face, Hole, Side, faces};
use crate::facade::{PaneKind, Rect, pcg, unit};
use crate::layout::{Kind, Role, layouts, round_court, with_bath};
use crate::shell::{Plan, Shell, Slope, under};

/// The building a home is in.
pub struct Site<'a> {
    /// The room there is in it ([`crate::shell::shell`], [`crate::footprint::fit`]).
    pub shell: Shell,
    /// The mesh it is drawn with: its form's, or a mapped building's own walls.
    pub mesh: &'a Mesh,
    /// The size its mesh is drawn at (m to a unit).
    pub scale: Vec3,
    pub seed: u32,
    pub facade: Facade,
    /// How far (m) the ground under it climbs over its foot.
    pub rise_m: f32,
    /// Whether its people keep a room for each use.
    pub modern: bool,
    /// Whether its people had a bathroom or a latrine indoors.
    pub bath: bool,
    /// Whether the air at a point outside it is free of its neighbours and the ground.
    pub clear: &'a (dyn Fn(Vec3) -> bool + Sync),
}

/// What a gap in a wall is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    /// A window, glazed or shuttered or open to the air.
    Window { open: bool },
    /// The door to the street.
    Door { open: bool },
    /// A doorway to the next room.
    Passage,
}

impl Gap {
    /// Whether the fly can pass.
    pub fn open(self) -> bool {
        matches!(
            self,
            Gap::Passage | Gap::Window { open: true } | Gap::Door { open: true }
        )
    }
}

/// A gap in a room's wall: along the wall from its start, and up from the building's foot.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Opening {
    pub rect: Rect,
    pub gap: Gap,
}

/// One wall of a room, from `a` to `b` along its inner face, the room on its left.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub a: Vec2,
    pub b: Vec2,
    /// How much of the wall's thickness (m) is this room's.
    pub thick: f32,
    /// The side of the building it is on, if it is an outer wall.
    pub side: Option<Side>,
    pub openings: Vec<Opening>,
}

impl Run {
    pub fn length(&self) -> f32 {
        self.a.distance(self.b)
    }

    pub fn dir(&self) -> Vec2 {
        (self.b - self.a).normalize_or(Vec2::X)
    }

    /// Into the room.
    pub fn inward(&self) -> Vec2 {
        self.dir().perp()
    }

    /// The point `u` along it, `up`, and `out` through it from its inner face.
    pub fn at(&self, u: f32, up: f32, out: f32) -> Vec3 {
        let p = self.a + self.dir() * u - self.inward() * out;
        Vec3::new(p.x, up, p.y)
    }
}

/// A room.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    pub role: Role,
    pub storey: usize,
    /// Its floor and its ceiling.
    pub y: [f32; 2],
    /// The roof over it where it is open to the rafters.
    pub roof: Vec<Slope>,
    /// Its walls, in order round it.
    pub walls: Vec<Run>,
}

impl Room {
    /// Its corners, in the order of its walls.
    pub fn outline(&self) -> Vec<Vec2> {
        self.walls.iter().map(|w| w.a).collect()
    }

    /// The upright box round it, on its floor.
    pub fn bounds(&self) -> Rect {
        let corners = self.outline();
        let fold = |f: fn(Vec2, Vec2) -> Vec2| corners.iter().copied().reduce(f);
        Rect {
            lo: fold(Vec2::min).unwrap_or_default(),
            hi: fold(Vec2::max).unwrap_or_default(),
        }
    }

    /// The height of what is over `p`.
    pub fn over(&self, p: Vec2) -> f32 {
        under(&self.roof, self.y[1], p)
    }

    /// Whether it is a plain rectangle.
    pub fn square(&self) -> bool {
        self.walls.len() == 4
    }
}

/// A flight of stairs, or a ladder, from one storey to the next over the whole of `rect`, which
/// the floor above leaves open.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Stair {
    pub rect: Rect,
    /// The floors it joins.
    pub y: [f32; 2],
    /// The way it climbs.
    pub up: Vec2,
    pub ladder: bool,
    /// The storey it starts from.
    pub storey: usize,
}

/// A way out of a home into the open air.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Way {
    pub side: Side,
    /// Its place on the outside of the wall: across and up.
    pub rect: Rect,
    /// How far out from the building's middle that is.
    pub out: f32,
    pub door: bool,
}

impl Way {
    /// The middle of it, `out` metres outside the wall.
    pub fn middle(&self, out: f32) -> Vec3 {
        let m = self.rect.mid();
        self.side.at(m.x, m.y, self.out + out)
    }
}

/// A home: a whole house, or a flat.
#[derive(Clone, Debug, PartialEq)]
pub struct Home {
    pub rooms: Vec<Room>,
    pub stairs: Vec<Stair>,
    pub ways: Vec<Way>,
    pub seed: u32,
    /// Whether it is one of many in its building.
    pub flat: bool,
}

/// A building with homes the fly can enter.
#[derive(Clone, Debug, PartialEq)]
pub struct House {
    pub homes: Vec<Home>,
    pub shell: Shell,
    /// The holes its open windows leave in its walls.
    pub holes: Vec<Hole>,
}

/// An outer wall's thickness, and how much of a partition's is each room's (m).
const OUTER_M: f32 = 0.2;
pub const PARTITION_M: f32 = 0.06;
/// From a ceiling to the floor over it (m).
const SLAB_M: f32 = 0.2;
/// The lowest room there is room to furnish (m).
const LEAST_HEADROOM_M: f32 = 1.8;
/// The most flats opened in one building, and how high up.
const FLATS: usize = 6;
const FLAT_STOREYS: usize = 10;
/// A doorway inside.
const DOORWAY: Vec2 = Vec2::new(0.95, 2.05);
/// An open window is at least this large (m), so that a fly gets through one it can aim for.
const OPEN_LEAST: Vec2 = Vec2::new(0.8, 0.75);

/// One home to lay out: its floor on each storey, wall to wall, and the storeys' heights.
struct Dwelling {
    floors: Vec<Vec<(Role, Rect)>>,
    heights: Vec<[f32; 2]>,
    stairs: Option<Rect>,
    flat: bool,
    seed: u32,
}

/// The building's homes, or `None` where it has none the fly could enter.
pub fn house(site: &Site) -> Option<House> {
    let shell = site.shell.clone();
    let faces = faces(site.mesh, site.scale, site.seed, site.facade);
    let heights = storeys(site, &shell, &faces)?;
    let dwellings = match &shell.plan {
        Plan::Round(half) => {
            let home = round_home(site, &shell, *half, heights[0], &faces)?;
            return Some(finish(shell, vec![home]));
        }
        Plan::Block(floor) => block_dwellings(site, &shell, *floor, &heights),
        Plan::Court(outer, court) => court_dwellings(site, *outer, *court, &heights),
    };
    let flats = dwellings.iter().any(|d| d.flat);
    let mut homes = dwellings
        .into_iter()
        .map(|mut d| {
            if site.bath {
                with_bath(&mut d.floors, d.stairs);
            }
            d
        })
        .filter_map(|d| furnishable(site, &shell, &faces, d));
    // A family's house is laid out one way or another; a block's flats all stand.
    let most = if flats { FLATS } else { 1 };
    let homes: Vec<Home> = homes.by_ref().take(most).collect();
    (!homes.is_empty()).then(|| finish(shell, homes))
}

fn finish(shell: Shell, homes: Vec<Home>) -> House {
    let holes = homes
        .iter()
        .flat_map(|h| &h.ways)
        .map(|w| Hole {
            side: w.side,
            rect: w.rect,
            // Whatever stands proud of the wall there, a cornice or a post, is cut with it.
            depth: [w.out - 0.8, w.out + 0.4],
        })
        .collect();
    House {
        homes,
        shell,
        holes,
    }
}

/// The floor and the ceiling of each storey.
fn storeys(site: &Site, shell: &Shell, faces: &[Face]) -> Option<Vec<[f32; 2]>> {
    let area = |f: &Face| {
        let xs = f.outline.iter().map(|p| p.x);
        let (lo, hi) = xs.fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), x| {
            (a.min(x), b.max(x))
        });
        hi - lo + if f.side == Side::Front { 0.5 } else { 0.0 }
    };
    let painted = faces.iter().filter(|f| f.wall.code != 0);
    let wall = painted.max_by(|a, b| area(a).total_cmp(&area(b)));
    let mut floors = wall.map_or_else(|| vec![0.0], |f| f.wall.floors());
    if floors.len() == 1 && wall.is_none() && shell.eaves > 5.2 {
        floors.push(shell.eaves / 2.0);
    }
    let foot = shell.floor.max(site.rise_m) + 0.05;
    floors.retain(|&y| y > foot + LEAST_HEADROOM_M + SLAB_M);
    // A loft under an open roof has its headroom at the ridge.
    let top = if shell.open {
        under(&shell.roof, f32::INFINITY, Vec2::ZERO) - 0.6
    } else {
        shell.eaves
    };
    floors.retain(|&y| y < top - LEAST_HEADROOM_M - 0.12);
    if matches!(shell.plan, Plan::Round(_)) {
        floors.clear();
    }
    floors.insert(0, foot);
    let last = floors.len() - 1;
    let heights: Vec<[f32; 2]> = (0..=last)
        .map(|k| {
            let ceiling = match floors.get(k + 1) {
                Some(next) => next - SLAB_M,
                None if shell.open => f32::INFINITY,
                None => shell.eaves - 0.1,
            };
            [floors[k], ceiling]
        })
        .collect();
    let room = if shell.open { top } else { heights[0][1] } - heights[0][0];
    (room >= LEAST_HEADROOM_M).then_some(heights)
}

/// Whether a building this large on each floor and this many floors high is one family's.
fn one_familys(floor_m2: f32, storeys: usize, facade: Facade) -> bool {
    let most = if facade == Facade::Plain {
        260.0
    } else {
        170.0
    };
    floor_m2 <= most && storeys <= 4
}

fn block_dwellings(site: &Site, shell: &Shell, floor: Rect, heights: &[[f32; 2]]) -> Vec<Dwelling> {
    let ground = shell.ground.unwrap_or(floor);
    if floor.size().min_element() < 2.4 {
        return Vec::new();
    }
    if !one_familys(floor.size().element_product(), heights.len(), site.facade) {
        return flats(site, &[floor], heights);
    }
    let kind = if site.modern { Kind::New } else { Kind::Old };
    let grounds = layouts(ground, kind, site.seed);
    if heights.len() == 1 {
        let homes = grounds
            .into_iter()
            .map(|g| dwelling(site, vec![g], heights, None));
        return homes.collect();
    }
    let mut tried = Vec::new();
    for g in &grounds {
        for up in layouts(floor, Kind::Up, pcg(site.seed ^ 0x51ed_270b)) {
            let mut floors = vec![g.clone()];
            floors.extend((1..heights.len()).map(|_| up.clone()));
            if let Some(rect) = stairwell(site, &floors) {
                tried.push(dwelling(site, floors, heights, Some(rect)));
            }
        }
    }
    // With no room on every floor for a stair, the family lives on the ground floor.
    let below = grounds.into_iter();
    tried.extend(below.map(|g| dwelling(site, vec![g], &heights[..1], None)));
    tried
}

fn dwelling(
    site: &Site,
    floors: Vec<Vec<(Role, Rect)>>,
    heights: &[[f32; 2]],
    stairs: Option<Rect>,
) -> Dwelling {
    Dwelling {
        floors,
        heights: heights.to_vec(),
        stairs,
        flat: false,
        seed: site.seed,
    }
}

fn court_dwellings(site: &Site, outer: Rect, court: Rect, heights: &[[f32; 2]]) -> Vec<Dwelling> {
    let wing = (outer.size() - court.size()).min_element() / 2.0;
    if wing < 2.2 {
        return Vec::new();
    }
    let built = outer.size().element_product() - court.size().element_product();
    if !one_familys(built, heights.len(), site.facade) {
        let wings = [
            Rect::new(outer.lo, [outer.hi.x, court.lo.y]),
            Rect::new([outer.lo.x, court.hi.y], outer.hi),
        ];
        return flats(site, &wings, heights);
    }
    let floors: Vec<_> = (0..heights.len())
        .map(|k| round_court(outer, court, k > 0, site.seed))
        .collect();
    let stairs = (heights.len() > 1).then(|| stairwell(site, &floors));
    match stairs {
        Some(None) => vec![dwelling(site, floors[..1].to_vec(), &heights[..1], None)],
        stairs => vec![dwelling(site, floors, heights, stairs.flatten())],
    }
}

/// The flats on the lower storeys of a block of `wings`, each a stretch of a wing on one side of
/// it, in the order they are to be opened in.
fn flats(site: &Site, wings: &[Rect], heights: &[[f32; 2]]) -> Vec<Dwelling> {
    let mut all = Vec::new();
    for (storey, &y) in heights.iter().enumerate().take(FLAT_STOREYS) {
        for (k, &wing) in wings.iter().enumerate() {
            let size = wing.size();
            let along = if size.x >= size.y { Vec2::X } else { Vec2::Y };
            let (long, deep) = (size.max_element(), size.min_element());
            let count = (long / 9.0).round().max(1.0);
            // Past this depth there are flats to the front and to the back of a landing.
            let halves = if deep > 12.5 { 2 } else { 1 };
            let depth = (deep / halves as f32 - if halves == 2 { 0.7 } else { 0.0 }).min(9.0);
            for half in 0..halves {
                for n in 0..count as u32 {
                    let (from, to) = (n as f32 / count, (n + 1) as f32 / count);
                    let across = Vec2::ONE - along;
                    let mut flat = Rect::new(
                        wing.lo + along * long * from,
                        wing.lo + along * long * to + across * depth,
                    );
                    if half == 1 {
                        let by = across * (deep - depth);
                        flat = Rect::new(flat.lo + by, flat.hi + by);
                    }
                    let id = storey as u32 * 4096 + k as u32 * 512 + half * 128 + n;
                    let seed = pcg(site.seed ^ id.wrapping_mul(0x9e37_79b1));
                    all.push((unit(seed), flat, y, seed));
                }
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let flats = all.into_iter();
    flats
        .map(|(_, flat, y, seed)| Dwelling {
            floors: layouts(flat, Kind::Flat, seed)
                .into_iter()
                .take(1)
                .collect(),
            heights: vec![y],
            stairs: None,
            flat: true,
            seed,
        })
        .collect()
}

/// Where a stair fits in one room on every floor, against its walls.
fn stairwell(site: &Site, floors: &[Vec<(Role, Rect)>]) -> Option<Rect> {
    let size = if site.modern || site.facade != Facade::Plain {
        Vec2::new(2.5, 0.95)
    } else {
        Vec2::new(1.1, 1.0)
    };
    let holds = |room: &Rect, r: &Rect| room.holds(r.lo) && room.holds(r.hi);
    let mut best: Option<(f32, Rect)> = None;
    for (role, room) in &floors[0] {
        let inner = room.grown(-OUTER_M);
        for (k, size) in [size, Vec2::new(size.y, size.x)].into_iter().enumerate() {
            let span = inner.size() - size;
            if span.min_element() < 0.0 || inner.size().min_element() < size.min_element() + 0.8 {
                continue;
            }
            for (i, corner) in [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE]
                .into_iter()
                .enumerate()
            {
                let lo = inner.lo + span * corner;
                let rect = Rect::new(lo, lo + size);
                let fits = |floor: &Vec<(Role, Rect)>| {
                    let mut rooms = floor.iter().map(|r| r.1.grown(-0.19));
                    rooms.any(|r| holds(&r, &rect) && r.size().min_element() > 1.7)
                };
                if !floors.iter().all(fits) {
                    continue;
                }
                let drawn = unit(site.seed ^ ((k * 4 + i) as u32).wrapping_mul(0x85eb_ca6b));
                let score = drawn + if *role == Role::Hall { 0.0 } else { 1.0 };
                if best.is_none_or(|b| score < b.0) {
                    best = Some((score, rect));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// The sides of the open air a floor laid out in `rooms` has: where an outer wall runs, how far
/// out from the middle, and the stretch of it that is open.
struct Outside {
    walls: Vec<(Side, f32, [f32; 2])>,
}

impl Outside {
    fn of(shell: &Shell, storey: usize) -> Self {
        let mut walls = Vec::new();
        let mut round = |r: &Rect, inner: bool| {
            for side in Side::ALL {
                let (out, span) = match side {
                    Side::Back => (-r.lo.y, [r.lo.x, r.hi.x]),
                    Side::Front => (r.hi.y, [r.lo.x, r.hi.x]),
                    Side::Left => (-r.lo.x, [r.lo.y, r.hi.y]),
                    Side::Right => (r.hi.x, [r.lo.y, r.hi.y]),
                };
                // A court's walls face its middle.
                let (side, out) = if inner {
                    (opposite(side), -out)
                } else {
                    (side, out)
                };
                walls.push((side, out, span));
            }
        };
        match &shell.plan {
            Plan::Block(floor) => {
                let ground = shell.ground.as_ref().filter(|_| storey == 0);
                round(ground.unwrap_or(floor), false);
            }
            Plan::Court(outer, court) => {
                round(outer, false);
                round(court, true);
            }
            Plan::Round(_) => {}
        }
        walls.retain(|w| !shell.blind.contains(&w.0));
        Self { walls }
    }

    /// The stretch of open air along the wall of the room `r` on its `side`.
    fn along(&self, r: &Rect, side: Side) -> Option<[f32; 2]> {
        let (out, span) = edge(r, side);
        self.walls.iter().find_map(|(s, o, w)| {
            let both = [w[0].max(span[0]), w[1].min(span[1])];
            (*s == side && (o - out).abs() < 0.02 && both[1] - both[0] > 0.3).then_some(both)
        })
    }
}

fn opposite(side: Side) -> Side {
    match side {
        Side::Back => Side::Front,
        Side::Front => Side::Back,
        Side::Left => Side::Right,
        Side::Right => Side::Left,
    }
}

/// How far out the `side` of `r` is, and the stretch it covers.
fn edge(r: &Rect, side: Side) -> (f32, [f32; 2]) {
    match side {
        Side::Back => (-r.lo.y, [r.lo.x, r.hi.x]),
        Side::Front => (r.hi.y, [r.lo.x, r.hi.x]),
        Side::Left => (-r.lo.x, [r.lo.y, r.hi.y]),
        Side::Right => (r.hi.x, [r.lo.y, r.hi.y]),
    }
}

/// Where the wall of a rectangular room runs on its `side`: along it, `across` a [`Rect`]'s way
/// is this far from its start.
fn from_start(inner: &Rect, side: Side, across: [f32; 2]) -> [f32; 2] {
    match side {
        Side::Back => across.map(|x| x - inner.lo.x),
        Side::Front => [inner.hi.x - across[1], inner.hi.x - across[0]],
        Side::Right => across.map(|z| z - inner.lo.y),
        Side::Left => [inner.hi.y - across[1], inner.hi.y - across[0]],
    }
}

/// The dwelling as a home, with its doorways and its open windows; `None` where its rooms can't
/// all be reached or it has fewer than two ways out.
fn furnishable(site: &Site, shell: &Shell, faces: &[Face], d: Dwelling) -> Option<Home> {
    let mut plans: Vec<(Rect, Room)> = Vec::new();
    for (storey, (rooms, y)) in d.floors.iter().zip(&d.heights).enumerate() {
        let outside = Outside::of(shell, storey);
        for &(role, outline) in rooms {
            plans.push((outline, walled(shell, &outside, role, outline, *y, storey)));
        }
    }
    let stairs = flights(&d);
    for (outline, room) in &mut plans {
        let outside = Outside::of(shell, room.storey);
        window(shell, faces, &outside, outline, room);
    }
    if !passages(&mut plans, &stairs, d.seed) {
        return None;
    }
    let mut rooms: Vec<Room> = plans.iter().map(|p| p.1.clone()).collect();
    let outlines: Vec<Rect> = plans.iter().map(|p| p.0).collect();
    let ways = open_ways(site, &mut rooms, &outlines, &stairs, d.seed)?;
    Some(Home {
        rooms,
        stairs,
        ways,
        seed: d.seed,
        flat: d.flat,
    })
}

/// A room over `outline`, its walls whole.
fn walled(
    shell: &Shell,
    outside: &Outside,
    role: Role,
    outline: Rect,
    y: [f32; 2],
    storey: usize,
) -> Room {
    let thick = Side::ALL.map(|side| {
        let outer =
            outside.along(&outline, side).is_some() || on_edge(shell, storey, &outline, side);
        if outer { OUTER_M } else { PARTITION_M }
    });
    let [back, right, front, left] = thick;
    let inner = Rect::new(
        outline.lo + Vec2::new(left, back),
        outline.hi - Vec2::new(right, front),
    );
    let corners = [
        inner.lo,
        Vec2::new(inner.hi.x, inner.lo.y),
        inner.hi,
        Vec2::new(inner.lo.x, inner.hi.y),
    ];
    let walls = Side::ALL
        .into_iter()
        .enumerate()
        .map(|(k, side)| Run {
            a: corners[k],
            b: corners[(k + 1) % 4],
            thick: thick[k],
            side: outside.along(&outline, side).map(|_| side),
            openings: Vec::new(),
        })
        .collect();
    Room {
        role,
        storey,
        y,
        roof: if y[1].is_finite() {
            Vec::new()
        } else {
            shell.roof.clone()
        },
        walls,
    }
}

/// Whether the room's `side` is the building's edge, though something may stand against it.
fn on_edge(shell: &Shell, storey: usize, outline: &Rect, side: Side) -> bool {
    let whole = Shell {
        blind: Vec::new(),
        ..shell.clone()
    };
    Outside::of(&whole, storey).along(outline, side).is_some()
}

/// The stairs from each storey to the next.
fn flights(d: &Dwelling) -> Vec<Stair> {
    let Some(rect) = d.stairs else {
        return Vec::new();
    };
    let size = rect.size();
    let along = if size.x >= size.y { Vec2::X } else { Vec2::Y };
    let up = if d.seed & 4 == 0 { along } else { -along };
    (0..d.heights.len() - 1)
        .map(|k| Stair {
            rect,
            y: [d.heights[k][0], d.heights[k + 1][0]],
            up,
            ladder: size.max_element() < 1.5,
            storey: k,
        })
        .collect()
}

/// The inner outline of a rectangular room.
fn inner(room: &Room) -> Rect {
    room.bounds()
}

/// Gives the room the windows and doors painted on its outer walls.
fn window(shell: &Shell, faces: &[Face], outside: &Outside, outline: &Rect, room: &mut Room) {
    let within = inner(room);
    let (y0, y1) = (room.y[0], room.y[1]);
    let roof = shell.roof.clone();
    let open = !y1.is_finite();
    for (k, side) in Side::ALL.into_iter().enumerate() {
        if outside.along(outline, side).is_none() {
            continue;
        }
        let (out, _) = edge(outline, side);
        let (_, span) = edge(&within, side);
        let panes = faces
            .iter()
            .filter(|f| f.side == side && (f.out - out).abs() < 0.45)
            .flat_map(Face::panes);
        for pane in panes {
            let door = pane.kind == PaneKind::Door;
            let low = if door { y0 } else { y0 + 0.12 };
            let mut top = if open { f32::INFINITY } else { y1 - 0.06 };
            if open {
                for x in [pane.rect.lo.x, pane.rect.hi.x] {
                    let p = side.at(x, 0.0, out);
                    top = top.min(under(&roof, y1, Vec2::new(p.x, p.z)) - 0.08);
                }
            }
            let seen = pane
                .rect
                .within(&Rect::new([span[0] + 0.05, low], [span[1] - 0.05, top]));
            let least = if door {
                Vec2::new(0.7, 1.0)
            } else {
                Vec2::new(0.35, 0.3)
            };
            if seen.size().cmplt(least).any() {
                continue;
            }
            let u = from_start(&within, side, [seen.lo.x, seen.hi.x]);
            room.walls[k].openings.push(Opening {
                rect: Rect::new([u[0], seen.lo.y], [u[1], seen.hi.y]),
                gap: if door {
                    Gap::Door { open: false }
                } else {
                    Gap::Window { open: false }
                },
            });
        }
    }
}

/// A place for a doorway between two rooms: their walls and the stretch they share.
struct Shared {
    rooms: [usize; 2],
    walls: [usize; 2],
    across: [f32; 2],
    order: f32,
}

/// Opens doorways until every room is reached, and a few more. Whether it could.
fn passages(plans: &mut [(Rect, Room)], stairs: &[Stair], seed: u32) -> bool {
    let mut shared = Vec::new();
    for i in 0..plans.len() {
        for j in 0..plans.len() {
            let ((a, ra), (b, rb)) = (&plans[i], &plans[j]);
            if ra.storey != rb.storey || i == j {
                continue;
            }
            for (k, side) in [(1, Side::Right), (2, Side::Front)] {
                let (out, span) = edge(a, side);
                let (back, other) = edge(b, opposite(side));
                if (out + back).abs() > 0.02 {
                    continue;
                }
                let both = [span[0].max(other[0]), span[1].min(other[1])];
                if both[1] - both[0] < DOORWAY.x + 0.5 {
                    continue;
                }
                let n = (i * 31 + j * 7 + k) as u32;
                let hall = [ra.role, rb.role]
                    .iter()
                    .map(|r| match r {
                        Role::Hall => 0.0,
                        Role::One | Role::Living => 0.3,
                        Role::Bath => 0.9,
                        _ => 0.6,
                    })
                    .sum::<f32>();
                shared.push(Shared {
                    rooms: [i, j],
                    walls: [k, (k + 2) % 4],
                    across: both,
                    order: hall + 0.3 * unit(seed ^ n.wrapping_mul(0xc2b2_ae35)),
                });
            }
        }
    }
    shared.sort_by(|a, b| a.order.total_cmp(&b.order));
    let mut group: Vec<usize> = (0..plans.len()).collect();
    // A stair joins the rooms at its foot and its head.
    for s in stairs {
        let at = s.rect.mid();
        let found = |storey| {
            let here = |p: &(Rect, Room)| p.1.storey == storey && p.0.holds(at);
            plans.iter().position(here)
        };
        if let (Some(a), Some(b)) = (found(s.storey), found(s.storey + 1)) {
            join(&mut group, a, b);
        }
    }
    for (n, s) in shared.iter().enumerate() {
        let [i, j] = s.rooms;
        let new = group[i] != group[j];
        let bath = [i, j].iter().any(|&r| plans[r].1.role == Role::Bath);
        let more = !bath && unit(seed ^ (n as u32).wrapping_mul(0x27d4_eb2f)) < 0.3;
        if (new || more) && doorway(plans, stairs, s, seed ^ n as u32) && new {
            join(&mut group, i, j);
        }
    }
    group.iter().all(|&g| g == group[0])
}

fn join(group: &mut [usize], a: usize, b: usize) {
    let (from, to) = (group[a], group[b]);
    for g in group.iter_mut().filter(|g| **g == from) {
        *g = to;
    }
}

/// Opens a doorway between two rooms clear of the stairs. Whether there was a place for it.
fn doorway(plans: &mut [(Rect, Room)], stairs: &[Stair], s: &Shared, seed: u32) -> bool {
    let [i, j] = s.rooms;
    let side = Side::ALL[s.walls[0]];
    let (out, _) = edge(&plans[i].0, side);
    let floor = plans[i].1.y[0];
    let storey = plans[i].1.storey;
    let room = s.across[1] - s.across[0] - DOORWAY.x - 0.4;
    let first = unit(seed);
    for k in 0..7 {
        let t = (first + k as f32 * 0.37).fract();
        let from = s.across[0] + 0.2 + room * t;
        let mid = from + DOORWAY.x / 2.0;
        let at = side.at(mid, 0.0, out);
        let around = Rect::around(Vec2::new(at.x, at.z), Vec2::splat(DOORWAY.x + 0.7));
        // A stair stands on its own storey, and its well opens the one over it.
        let near =
            |f: &Stair| (f.storey == storey || f.storey + 1 == storey) && f.rect.meets(&around);
        if stairs.iter().any(near) {
            continue;
        }
        let over = [from, from + DOORWAY.x].map(|x| {
            let p = side.at(x, 0.0, out);
            plans[i].1.over(Vec2::new(p.x, p.z))
        });
        let top = (floor + DOORWAY.y).min(over[0].min(over[1]) - 0.1);
        if top - floor < 1.3 {
            continue;
        }
        for (r, wall, side) in [(i, s.walls[0], side), (j, s.walls[1], opposite(side))] {
            let within = inner(&plans[r].1);
            let u = from_start(&within, side, [from, from + DOORWAY.x]);
            plans[r].1.walls[wall].openings.push(Opening {
                rect: Rect::new([u[0], floor], [u[1], top]),
                gap: Gap::Passage,
            });
        }
        return true;
    }
    false
}

/// A window or a door that could stand open.
struct Chance {
    room: usize,
    wall: usize,
    /// The opening it is, or the place of a new one.
    opening: Result<usize, Rect>,
    rect: Rect,
    order: f32,
}

/// Opens at least two of the home's windows to the air, or its door for want of windows, or
/// windows its walls were not painted with. The ways out, or `None` where there aren't two.
fn open_ways(
    site: &Site,
    rooms: &mut [Room],
    outlines: &[Rect],
    stairs: &[Stair],
    seed: u32,
) -> Option<Vec<Way>> {
    let wanted = (2 + rooms.len() / 4).min(4);
    let mut ways: Vec<Way> = Vec::new();
    let mut chances = Vec::new();
    for (r, room) in rooms.iter().enumerate() {
        let bath = room.role == Role::Bath;
        for (w, run) in room.walls.iter().enumerate().filter(|w| w.1.side.is_some()) {
            // A bathroom's window is never open on the street, and elsewhere only for want of
            // others.
            if bath && run.side == Some(Side::Front) {
                continue;
            }
            let last = if bath { 3.0 } else { 0.0 };
            for (n, o) in run.openings.iter().enumerate() {
                let door = matches!(o.gap, Gap::Door { .. });
                if !door && o.gap == Gap::Passage {
                    continue;
                }
                let id = (r * 64 + w * 16 + n) as u32;
                chances.push(Chance {
                    room: r,
                    wall: w,
                    opening: Ok(n),
                    rect: if door {
                        o.rect
                    } else {
                        widened(room, run, o.rect)
                    },
                    order: unit(seed ^ id.wrapping_mul(0x1b87_3593))
                        + if door { 4.0 } else { last },
                });
            }
            let id = (r * 64 + w) as u32;
            chances.extend(new_window(room, run).map(|rect| Chance {
                room: r,
                wall: w,
                opening: Err(rect),
                rect,
                order: 8.0 + last + unit(seed ^ id.wrapping_mul(0xe654_6b64)),
            }));
        }
    }
    chances.sort_by(|a, b| a.order.total_cmp(&b.order));
    for spread in [true, false] {
        for c in &chances {
            // Once there are two ways out, only the home's own windows are opened too.
            let enough = if c.order < 4.0 { wanted } else { 2 };
            if ways.len() >= enough {
                break;
            }
            let run = &rooms[c.room].walls[c.wall];
            let taken = run
                .openings
                .iter()
                .any(|o| o.gap.open() && o.rect.grown(0.1).meets(&c.rect));
            let doubled = spread
                && run
                    .openings
                    .iter()
                    .any(|o| matches!(o.gap, Gap::Window { open: true }));
            if taken || doubled {
                continue;
            }
            let Some(way) = way(site, &rooms[c.room], run, &outlines[c.room], c, stairs) else {
                continue;
            };
            ways.push(way);
            let run = &mut rooms[c.room].walls[c.wall];
            let gap = if way.door {
                Gap::Door { open: true }
            } else {
                Gap::Window { open: true }
            };
            let opening = Opening { rect: c.rect, gap };
            match c.opening {
                Ok(n) => run.openings[n] = opening,
                Err(_) => {
                    run.openings.retain(|o| !o.rect.meets(&c.rect));
                    run.openings.push(opening);
                }
            }
        }
    }
    blind_blocked(site, rooms, outlines);
    // A bathroom's walls are for its fittings: it keeps one window.
    for room in rooms.iter_mut().filter(|r| r.role == Role::Bath) {
        let mut kept = room
            .walls
            .iter()
            .flat_map(|w| &w.openings)
            .any(|o| matches!(o.gap, Gap::Window { open: true }));
        for run in &mut room.walls {
            run.openings.retain(|o| {
                o.gap != (Gap::Window { open: false }) || !std::mem::replace(&mut kept, true)
            });
        }
    }
    (ways.len() >= 2).then_some(ways)
}

/// `rect` made large enough to fly through, as far as its wall allows.
fn widened(room: &Room, run: &Run, rect: Rect) -> Rect {
    let size = rect.size().max(OPEN_LEAST);
    let mut r = Rect::around(rect.mid(), size);
    let over = [r.lo.x, r.hi.x].map(|u| {
        let p = run.at(u, 0.0, 0.0);
        room.over(Vec2::new(p.x, p.z))
    });
    let limits = Rect::new(
        [0.1, room.y[0] + 0.55_f32.min(rect.lo.y - room.y[0])],
        [run.length() - 0.1, over[0].min(over[1]) - 0.08],
    );
    // Slid back within the wall, and then cut to it.
    let slide = (limits.lo - r.lo).max(Vec2::ZERO) - (r.hi - limits.hi).max(Vec2::ZERO);
    r = Rect::new(r.lo + slide, r.hi + slide);
    r.within(&limits)
}

/// A window for a wall painted with none: at a person's height, in the middle or beside it.
fn new_window(room: &Room, run: &Run) -> impl Iterator<Item = Rect> {
    let (length, floor) = (run.length(), room.y[0]);
    let places = [0.5, 0.3, 0.7].map(|t| t * length);
    let rects: Vec<Rect> = places
        .into_iter()
        .filter(|u| *u > 0.6 && *u < length - 0.6)
        .filter_map(|u| {
            let over = [u - 0.45, u + 0.45].map(|u| {
                let p = run.at(u, 0.0, 0.0);
                room.over(Vec2::new(p.x, p.z))
            });
            let top = (floor + 1.95).min(over[0].min(over[1]) - 0.12);
            let low = (top - 1.0).max(floor + 0.6);
            (top - low >= 0.6).then(|| Rect::new([u - 0.45, low], [u + 0.45, top]))
        })
        .collect();
    rects.into_iter()
}

/// The way out that `c` makes, unless something stands inside or outside it.
fn way(
    site: &Site,
    room: &Room,
    run: &Run,
    outline: &Rect,
    c: &Chance,
    stairs: &[Stair],
) -> Option<Way> {
    let side = run.side?;
    let size = c.rect.size();
    if size.x < 0.55 || size.y < 0.5 {
        return None;
    }
    let mid = c.rect.mid();
    let inside = run.at(mid.x, mid.y, -0.5);
    let at = Vec2::new(inside.x, inside.z);
    let near = |s: &Stair| {
        (s.storey == room.storey || s.storey + 1 == room.storey) && s.rect.grown(0.35).holds(at)
    };
    if stairs.iter().any(near) {
        return None;
    }
    let (out, _) = edge(outline, side);
    let (a, b) = (run.at(c.rect.lo.x, 0.0, 0.0), run.at(c.rect.hi.x, 0.0, 0.0));
    let across = [side.place(a).0.x, side.place(b).0.x];
    let way = Way {
        side,
        rect: Rect::new(
            [across[0].min(across[1]), c.rect.lo.y],
            [across[0].max(across[1]), c.rect.hi.y],
        ),
        out,
        door: matches!(c.opening, Ok(n) if matches!(run.openings[n].gap, Gap::Door { .. })),
    };
    let free = [0.35, 0.8]
        .into_iter()
        .all(|o| open_at(site, way.middle(o)));
    free.then_some(way)
}

/// Whether there is open air at `p` outside of a wall.
fn open_at(site: &Site, p: Vec3) -> bool {
    let balconies = site.shell.balconies.as_ref();
    balconies.is_none_or(|b| b.open_at(p)) && (site.clear)(p)
}

/// Walls up the shut windows that something stands against: there is nothing to see through them.
fn blind_blocked(site: &Site, rooms: &mut [Room], outlines: &[Rect]) {
    for (room, outline) in rooms.iter_mut().zip(outlines) {
        for run in &mut room.walls {
            let Some(side) = run.side else { continue };
            let (out, _) = edge(outline, side);
            let (a, dir, inward) = (run.a, run.dir(), run.inward());
            run.openings.retain(|o| {
                if o.gap != (Gap::Window { open: false }) {
                    return true;
                }
                let m = o.rect.mid();
                let p = a + dir * m.x + inward;
                let across = side.place(Vec3::new(p.x, 0.0, p.y)).0.x;
                open_at(site, side.at(across, m.y, out + 0.3))
            });
        }
    }
}

/// A round hut or a tent: one room, its door and for want of windows a second gap in its wall.
fn round_home(site: &Site, shell: &Shell, half: Vec2, y: [f32; 2], faces: &[Face]) -> Option<Home> {
    if half.min_element() < 1.35 {
        return None;
    }
    let tent = shell.eaves < 0.5;
    let thick = if tent { 0.05 } else { 0.14 };
    let lining = half - thick;
    let step = std::f32::consts::FRAC_PI_4;
    let corner = |k: usize| {
        // Against the clock from the front's right-hand corner, so the room is on the left.
        let a = (0.5 - k as f32) * step;
        Vec2::new(a.sin(), a.cos()) * lining / (step / 2.0).cos()
    };
    let mut walls: Vec<Run> = (0..8)
        .map(|k| Run {
            a: corner(k),
            b: corner(k + 1),
            thick,
            side: None,
            openings: Vec::new(),
        })
        .collect();
    for run in &mut walls {
        let out = -run.inward();
        let straight = |s: &Side| {
            let n = s.normal();
            Vec2::new(n.x, n.z).dot(out) > 0.999
        };
        run.side = Side::ALL.into_iter().find(straight);
    }
    let mut room = Room {
        role: Role::One,
        storey: 0,
        y,
        roof: shell.roof.clone(),
        walls,
    };
    let painted = faces
        .iter()
        .filter(|f| f.side == Side::Front)
        .flat_map(Face::panes)
        .find(|p| p.kind == PaneKind::Door);
    let mut ways = Vec::new();
    for side in [Side::Front, Side::Back, Side::Right, Side::Left] {
        if ways.len() == 2 {
            break;
        }
        let run = room.walls.iter_mut().find(|r| r.side == Some(side))?;
        let n = side.normal();
        let out = half.dot(Vec2::new(n.x, n.z).abs());
        let door = side == Side::Front;
        let (width, low, top) = if door {
            let top = painted.map_or(1.4, |p| p.rect.hi.y).max(y[0] + 0.85);
            (0.45_f32.min(run.length() / 2.0 - 0.12), y[0], top)
        } else if tent {
            // The cover is rolled up from the ground behind, for the air.
            (0.42_f32.min(run.length() / 2.0 - 0.12), y[0], y[0] + 0.85)
        } else {
            let top = shell.eaves - 0.12;
            (
                0.42_f32.min(run.length() / 2.0 - 0.12),
                (top - 0.75).max(y[0] + 0.45),
                top,
            )
        };
        let shift = painted.filter(|_| door).map_or(0.0, |p| p.rect.mid().x);
        let most = (run.length() / 2.0 - width - 0.1).max(0.0);
        let mid = shift.clamp(-most, most);
        if width < 0.28 || top - low < 0.45 {
            continue;
        }
        let way = Way {
            side,
            rect: Rect::new([mid - width, low], [mid + width, top]),
            out,
            door,
        };
        if !(site.clear)(way.middle(0.5)) {
            continue;
        }
        let place = |across: f32| {
            let p = side.at(across, 0.0, 0.0);
            (Vec2::new(p.x, p.z) - run.a).dot(run.dir())
        };
        let u = [place(mid - width), place(mid + width)];
        run.openings.push(Opening {
            rect: Rect::new([u[0].min(u[1]), low], [u[0].max(u[1]), top]),
            gap: if door {
                Gap::Door { open: true }
            } else {
                Gap::Window { open: true }
            },
        });
        ways.push(way);
    }
    (ways.len() == 2).then_some(Home {
        rooms: vec![room],
        stairs: Vec::new(),
        ways,
        seed: site.seed,
        flat: false,
    })
}
