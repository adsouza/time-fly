//! Shops of before there was glass in their fronts: a room behind each open bay of a building,
//! its counter on the street with the goods on it, and a way in beside it. The fly goes in by
//! that way or over the counter, so a room is finished on every side, and the building's own wall
//! is cut open for it ([`crate::cut`]).
//!
//! A room is made in its shopfront's axes, as the glazed shops' are ([`crate::shop`]): x along
//! the front to the right as the street sees it, y up from the pavement, z out to the street.

use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;

use crate::build::{Hour, INSET_M, Inside, Space, mesh, meshes};
use crate::crafts;
use crate::cut::{Hole, Side, cut, surfaces};
use crate::facade::{Rect, pcg};
use crate::furnish::Furniture;
use crate::goods::{self, Ware};
use crate::layout::Role;
use crate::light::light;
use crate::patch::{Patch, Solid, Stand, Surface as S, Tint, shade, tint};
use crate::people::{Perch, Person, Shape, Table, To};
use crate::plan::{Gap, Home, Opening, Room, Run, Way};
use crate::rooms::ShopFinish;
use crate::shop::{FLOOR_Y, Filled, Trade};
use crate::stock::{Maker, Model, Piece, make};
use crate::style::{Dice, Place, Style, style};

/// How much of a bay's width is its opening's, and how far under the front's top the opening and
/// the room end (m): as `open_shopfront_model` draws them.
const PIERS_M: f32 = 0.56;
const LINTEL_M: f32 = 0.56;
const CEILING_M: f32 = 0.24;
/// The share of the opening that the counter takes, to the right, its top's height (m) and how
/// far that reaches out.
const COUNTER: f32 = 0.62;
const COUNTER_Y: f32 = 0.95;
const COUNTER_OUT_M: f32 = 0.5;
/// How far (m) behind the middle of the shopfront its room begins: the wall is as thick.
const WALL_M: f32 = 0.3;
/// How far (m) the building's wall is behind the shopfront's middle, and at the most: under the
/// eaves of a great gabled hall. The jetty of a timbered house is less than a metre.
const FACE_M: f32 = 0.04;
const SET_BACK_M: f32 = 5.0;
/// How deep a room is (m) at the most and at the least.
const DEEP_M: [f32; 2] = [1.7, 4.2];
/// A room's floor may be this much (m) over the pavement, where the ground climbs behind it.
const STEP_M: f32 = 0.55;

/// A shopfront with no glass, on the wall of a building.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Front {
    /// Its middle at the pavement, in the building's axes.
    pub at: Vec3,
    pub side: Side,
    pub width: f32,
    pub height: f32,
    pub trade: Trade,
    /// How far (m) along the counter from the middle the street has goods of its own on it.
    pub laid_m: f32,
    pub seed: u32,
}

impl Front {
    /// The size of its opening, from the pavement up.
    fn opening(&self) -> Vec2 {
        Vec2::new(
            (self.width - PIERS_M).max(1.2),
            (self.height - LINTEL_M).max(1.8),
        )
    }

    /// The way from its axes to the building's, `lift` metres over the pavement.
    fn stand(&self, lift: f32) -> Stand {
        Stand {
            at: self.at + Vec3::Y * lift,
            front: self.side.normal().xz(),
        }
    }

    /// The plan of a box of its axes in the building's.
    fn plan(&self, x: [f32; 2], z: [f32; 2]) -> Rect {
        let stand = self.stand(0.0);
        let [a, b] = [0, 1].map(|k| stand.place(Vec3::new(x[k], 0.0, z[k])).xz());
        Rect {
            lo: a.min(b),
            hi: a.max(b),
        }
    }

    /// Its room's plan with its back wall at `-deep`.
    fn room(&self, deep: f32) -> Rect {
        let half = self.width / 2.0 - 0.05;
        self.plan([-half, half], [-deep, -WALL_M])
    }
}

/// The shops of a building, made: all it has inside, and which of its fronts have a room.
pub struct Row {
    pub inside: Inside,
    pub open: Vec<usize>,
}

/// What of its building is behind a front (m).
#[derive(Copy, Clone)]
struct Behind {
    /// How far back its wall stands at the left end of the front and at the right one: endless
    /// where the front reaches past the wall's end, under the eaves.
    ends: [f32; 2],
    /// How far back the wall stands at the most.
    wall: f32,
    /// How far back the building, or the open air beside it, reaches everywhere behind the front.
    reach: f32,
}

/// What is behind `front`; none where its building has no wall there.
fn behind(walls: &[[Vec3; 3]], front: &Front) -> Option<Behind> {
    const LINES: usize = 5;
    let half = front.width / 2.0 - 0.05;
    let mut out = Behind {
        ends: [0.0; 2],
        wall: 0.0,
        reach: f32::INFINITY,
    };
    for up in [0.5, front.height / 2.0, front.height - 0.12] {
        for k in 0..LINES {
            let x = half * (k as f32 / 2.0 - 1.0) + 0.013;
            let end = [0, LINES - 1].iter().position(|&e| e == k);
            let [wall, reach] = match through(walls, front, Vec2::new(x, up)) {
                Line::Within(a, b) => {
                    out.wall = out.wall.max(a);
                    [a, b]
                }
                Line::Clear(b) if end.is_some() => [f32::INFINITY, b],
                _ => return None,
            };
            if let Some(end) = end {
                out.ends[end] = out.ends[end].max(wall);
            }
            out.reach = out.reach.min(reach);
        }
    }
    Some(out)
}

/// What a line back through a front meets of the building.
enum Line {
    /// It goes into the building and out again so far (m) behind the front.
    Within(f32, f32),
    /// It meets nothing until so far behind the front.
    Clear(f32),
    /// It comes out of the building first, or never does.
    Lost,
}

/// The line back through `at` (across and up) of `front`.
fn through(walls: &[[Vec3; 3]], front: &Front, at: Vec2) -> Line {
    /// Where the line starts, before the front.
    const FROM_M: f32 = 0.4;
    let from = front.stand(0.0).place(at.extend(FROM_M));
    let into = -front.side.normal();
    let mut met: Vec<(f32, i32)> = (walls.iter())
        .filter_map(|t| meets(t, from, into))
        .map(|(t, way)| (t - FROM_M, way))
        .collect();
    met.sort_by(|a, b| a.0.total_cmp(&b.0));
    let Some(&(first, way)) = met.first() else {
        return Line::Clear(f32::INFINITY);
    };
    if first > SET_BACK_M {
        return Line::Clear(first);
    }
    if way < 0 {
        return Line::Lost;
    }
    let mut within = 0;
    let last = met.iter().find(|(_, way)| {
        within += way;
        within <= 0
    });
    last.map_or(Line::Lost, |last| Line::Within(first, last.0))
}

/// How far along the line from `p` towards `to` it meets the triangle, and whether it goes in
/// there (1) or out (-1).
fn meets([a, b, c]: &[Vec3; 3], p: Vec3, to: Vec3) -> Option<(f32, i32)> {
    let normal = (*b - *a).cross(*c - *a);
    let steep = normal.dot(to);
    if steep.abs() < 1e-7 {
        return None;
    }
    let t = normal.dot(*a - p) / steep;
    let at = p + to * t;
    let inside = [(a, b), (b, c), (c, a)]
        .into_iter()
        .all(|(u, v)| (*v - *u).cross(at - *u).dot(normal) >= 0.0);
    (t > 0.0 && inside).then_some((t, if steep < 0.0 { 1 } else { -1 }))
}

/// A room to be made: its front, what is behind it, how far it reaches back and how far its floor
/// is lifted.
struct Stall<'a> {
    front: &'a Front,
    behind: Behind,
    deep: f32,
    lift: f32,
}

/// Which of `fronts` have room behind them, and how much.
fn stalls<'a>(
    form: &Mesh,
    scale: Vec3,
    fronts: &'a [Front],
    climb: impl Fn(Rect) -> f32,
) -> Vec<(usize, Stall<'a>)> {
    let walls = surfaces(form, scale);
    let mut taken: Vec<Rect> = Vec::new();
    let mut out = Vec::new();
    for (n, front) in fronts.iter().enumerate() {
        let Some(behind) = behind(&walls, front) else {
            continue;
        };
        let lift = |deep| (climb(front.room(deep)) - front.at.y - FLOOR_Y + 0.05).max(0.0);
        let fits = |deep: f32| {
            let own = front.room(deep).grown(0.08);
            lift(deep) <= STEP_M && !taken.iter().any(|t| t.meets(&own))
        };
        let mut deep = (behind.reach - 0.25).min(DEEP_M[1]);
        while deep > DEEP_M[0] && !fits(deep) {
            deep -= 0.2;
        }
        if deep < DEEP_M[0] || !fits(deep) {
            continue;
        }
        let (plan, lift) = (front.room(deep), lift(deep));
        taken.push(plan);
        let stall = Stall {
            front,
            behind,
            deep,
            lift,
        };
        out.push((n, stall));
    }
    out
}

/// The rooms behind `fronts` in the building whose form's unit mesh is `form`, drawn at `scale`.
/// `climb` tells how high over the building's foot the ground comes under a part of its plan.
/// None where no front has room behind it.
pub fn inside(
    (form, scale): (&Mesh, Vec3),
    fronts: &[Front],
    place: &Place,
    hour: Hour,
    climb: impl Fn(Rect) -> f32,
) -> Option<Row> {
    let stalls = stalls(form, scale, fronts, climb);
    if stalls.is_empty() {
        return None;
    }
    let mut row = Made::default();
    for (_, stall) in &stalls {
        row.add(stall, place, hour);
    }
    let own = |p: &Patch| [p.colour; 4];
    Some(Row {
        open: stalls.iter().map(|s| s.0).collect(),
        inside: Inside {
            cut: cut(form, scale, &row.holes, &row.boxes),
            meshes: meshes(&row.lit),
            outside: Some(mesh(row.outside.iter().map(|p| (p, own(p))))),
            mirrors: Vec::new(),
            spaces: row.spaces,
            outer: Vec::new(),
            inner: row.inner,
            hollow: row.hollow,
            before: row.before,
            ways: row.ways,
            leaves: Vec::new(),
            fittings: Vec::new(),
            views: row.views,
            people: row.people,
            sights: row.sights,
        },
    })
}

/// The rooms made so far, in the building's axes.
#[derive(Default)]
struct Made {
    lit: Vec<(Patch, [Tint; 4])>,
    outside: Vec<Patch>,
    inner: Vec<Solid>,
    holes: Vec<Hole>,
    boxes: Vec<[Vec3; 2]>,
    spaces: Vec<Space>,
    hollow: Vec<(Rect, [f32; 2])>,
    before: Vec<(Rect, [f32; 2])>,
    ways: Vec<Way>,
    views: Vec<(Role, [Vec3; 2])>,
    people: Vec<(Person, Shape)>,
    sights: Vec<[Vec3; 2]>,
}

impl Made {
    fn add(&mut self, stall: &Stall, place: &Place, hour: Hour) {
        let front = stall.front;
        let stand = front.stand(stall.lift);
        let style = style(place, front.seed);
        let (home, mut room) = built(stall, &style);
        let (w, ceiling) = (room.size.x, home.rooms[0].y[1]);
        set_out(front.trade, &mut room, ceiling);
        let top = COUNTER_Y - stall.lift - FLOOR_Y;
        behind_counter(front.opening().x, top, &mut room.out);
        let trade = (front.trade, &style);
        for (one, shape) in crate::shop::staffed(&home, &room.out, trade, hour) {
            let one = one.moved(&stand);
            self.inner.push(one.solid);
            self.sights.push(sight(&one));
            self.people.push((one, shape));
        }
        let moved = |p: &Patch| Patch {
            at: p.at.map(|v| stand.place(v)),
            normal: p.normal.map(|v| stand.turn(v)),
            ..*p
        };
        let things: Vec<(usize, Patch)> = room.things.iter().map(|p| (0, *p)).collect();
        let lit = light(&home, &room.out, &things, hour.night, hour.gain);
        self.lit
            .extend(things.iter().zip(lit).map(|((_, p), c)| (moved(p), c)));
        let street = [on_counter(stall, &style), cheeks(stall, &style)];
        self.outside
            .extend(street.iter().flat_map(|m| &m.patches).map(moved));

        let open = front.opening();
        let bench = [open.x * (0.5 - COUNTER), open.x / 2.0];
        let top = COUNTER_Y - stall.lift;
        let bench = Solid::between(
            Vec3::new(bench[0], -stall.lift, -0.02),
            Vec3::new(bench[1], top, COUNTER_OUT_M),
        );
        let mut solids = room.out.solids.clone();
        solids.extend(street[1].solids.iter().map(|[a, b]| Solid::between(*a, *b)));
        solids.push(bench);
        self.inner.extend(solids.iter().map(|s| {
            let along = stand.turn(Vec3::new(s.along.x, 0.0, s.along.y));
            Solid {
                centre: stand.place(s.centre),
                half: s.half,
                along: along.xz(),
            }
        }));

        let foot = stand.at.y;
        let y = [foot + FLOOR_Y, foot + ceiling];
        let plan = front.room(stall.deep);
        let (mid, out) = front.side.place(front.at);
        let across = [mid.x - open.x / 2.0, mid.x + open.x / 2.0];
        let doorway = Rect::new([across[0], y[0]], [across[1], front.at.y + open.y]);
        let hole = Rect::new([across[0], front.at.y - 0.5], doorway.hi);
        self.holes.push(Hole {
            side: front.side,
            rect: hole,
            depth: [out - stall.behind.wall - 0.7, out + 0.5],
        });
        self.boxes.push([
            Vec3::new(plan.lo.x, y[0] - 0.03, plan.lo.y),
            Vec3::new(plan.hi.x, y[1] + 0.02, plan.hi.y),
        ]);
        self.hollow.push((plan, y));
        let through = front.plan([-open.x / 2.0, open.x / 2.0], [-WALL_M - 0.05, 0.9]);
        self.before.push((through, [y[0], doorway.hi.y]));
        self.ways.push(Way {
            side: front.side,
            rect: doorway,
            out: out - FACE_M,
            door: true,
        });
        self.spaces.push(Space {
            role: Role::Shop,
            plan: plan.grown(-INSET_M),
            y,
        });
        // From beside the doorway, across the room to its far corner.
        let up = (0.66 * (ceiling - FLOOR_Y)).min(1.65) + FLOOR_Y;
        let eye = Vec3::new(-0.36 * w, up, -WALL_M - 0.25);
        let to = Vec3::new(0.2 * w, 0.55 * up, -stall.deep);
        self.views
            .push((Role::Shop, [stand.place(eye), stand.place(to)]));
    }
}

/// From over the counter, or before it, a fly sees `one`.
fn sight(one: &Person) -> [Vec3; 2] {
    let ([eye, ..], to) = one.views();
    [eye, to]
}

/// The places behind the counter on the street of an opening `open` wide, `top` over the floor.
fn behind_counter(open: f32, top: f32, out: &mut Furniture) {
    let (left, right) = (open * (0.5 - COUNTER), open / 2.0);
    let n = ((right - left) / 0.8).floor().max(1.0) as i32;
    let stand = Stand {
        at: Vec3::new(0.0, FLOOR_Y, 0.0),
        front: Vec2::Y,
    };
    for k in 0..n {
        let perch = Perch {
            at: Vec3::new(
                left + (right - left) * (k as f32 + 0.5) / n as f32,
                0.0,
                -0.5,
            ),
            front: Vec2::Y,
            to: To::Counter {
                table: Table { top, edge: 0.44 },
                behind: true,
            },
        };
        out.perches.push((usize::MAX, stand, perch));
    }
}

/// The bare room, its wall open to the street, as a home of one room and as a room to be filled.
fn built<'a>(stall: &Stall, style: &'a Style) -> (Home, Filled<'a>) {
    let front = stall.front;
    let open = front.opening();
    let ceiling = front.height - CEILING_M - stall.lift;
    let head = open.y - stall.lift;
    let half = front.width / 2.0 - 0.05;
    let (near, far) = (-WALL_M, -stall.deep);
    let corners = [[-half, far], [half, far], [half, near], [-half, near]].map(Vec2::from);
    // The front wall runs from right to left.
    let gap = Opening {
        rect: Rect::new([half - open.x / 2.0, FLOOR_Y], [half + open.x / 2.0, head]),
        gap: Gap::Door { open: true },
    };
    let walls = (0..4)
        .map(|k| Run {
            a: corners[k],
            b: corners[(k + 1) % 4],
            thick: WALL_M,
            side: None,
            openings: if k == 2 { vec![gap] } else { Vec::new() },
        })
        .collect();
    let home = Home {
        rooms: vec![Room {
            role: Role::Shop,
            storey: 0,
            y: [FLOOR_Y, ceiling],
            roof: Vec::new(),
            walls,
        }],
        stairs: Vec::new(),
        ways: Vec::new(),
        seed: front.seed,
        flat: true,
    };
    let mut things = Vec::new();
    let finish = ShopFinish {
        wall: style.wall,
        dado: style.dado.map(|d| (d, 0.95)),
        skirting: shade(style.wall.1, 0.7),
        floor: style.floor,
        ceiling: style.ceiling,
    };
    crate::rooms::shop(&home.rooms[0], finish, &mut things);
    let mut room = Filled {
        style,
        dice: Dice::new(pcg(front.seed ^ 0x3b1a_77d1)),
        size: Vec2::new(2.0 * half, stall.deep),
        out: Furniture::default(),
        things,
    };
    room.put([0.0; 3], Vec2::Y, |m| {
        let (x, wall) = (open.x / 2.0, style.wall);
        for s in [-1.0_f32, 1.0] {
            let (a, b) = (s * x, s * (x + 0.02));
            let (lo, hi) = (a.min(b), a.max(b));
            m.block(wall.0, wall.1, [lo, FLOOR_Y, near], [hi, head, -FACE_M]);
        }
        m.block(wall.0, wall.1, [-x, head, near], [x, head + 0.02, -FACE_M]);
        let sill = style.floor;
        let foot = -stall.lift - 0.2;
        m.block(
            sill.0,
            sill.1,
            [-x, foot, near],
            [x, FLOOR_Y, -FACE_M + 0.02],
        );
        // The beams that carry the floor above.
        let beam = style.beams.unwrap_or(shade(style.wood, 0.8));
        let n = ((stall.deep - WALL_M) / 0.9).round().max(1.0);
        for k in 0..n as u32 {
            let z = near - (k as f32 + 0.5) * (stall.deep - WALL_M) / n;
            let (lo, hi) = ([-half, ceiling - 0.13, z - 0.06], [half, ceiling, z + 0.06]);
            m.block(S::Wood, beam, lo, hi);
        }
    });
    (home, room)
}

/// What closes the room off from the street where the building's wall stands back from its front,
/// or ends short of it.
fn cheeks(stall: &Stall, style: &Style) -> Model {
    let mut m = Maker {
        style,
        dice: Dice::new(0),
        out: Model::default(),
    };
    let (surface, colour) = style.wall;
    let half = stall.front.width / 2.0;
    let (foot, top) = (-stall.lift - 0.3, stall.front.height - stall.lift - 0.02);
    let back = stall.deep + 0.04;
    let ends = stall.behind.ends.map(|wall| (wall + 0.1).min(back));
    for (end, x) in [[0.01 - half, 0.04 - half], [half - 0.04, half - 0.01]]
        .into_iter()
        .enumerate()
    {
        if ends[end] < 0.2 {
            continue;
        }
        let (lo, hi) = ([x[0], foot, -ends[end]], [x[1], top, -FACE_M]);
        m.block(surface, colour, lo, hi);
        m.out.solids.push([lo.into(), hi.into()]);
    }
    let far = ends[0].max(ends[1]);
    if far >= 0.2 {
        let (lo, hi) = ([0.04 - half, top - 0.03, -far], [half - 0.04, top, -FACE_M]);
        m.block(surface, colour, lo, hi);
    }
    if far >= back {
        let (lo, hi) = ([0.04 - half, foot, -back], [half - 0.04, top, 0.01 - back]);
        m.block(surface, colour, lo, hi);
        m.out.solids.push([lo.into(), hi.into()]);
    }
    m.out
}

/// The goods on the counter in the street's own light.
fn on_counter(stall: &Stall, style: &Style) -> Model {
    let front = stall.front;
    let open = front.opening().x;
    let mut m = Maker {
        style,
        dice: Dice::new(pcg(front.seed ^ 0x0c0a_11e5)),
        out: Model::default(),
    };
    let [shelf, counter, _] = front.trade.old_wares();
    let from = match front.laid_m {
        laid if laid > 0.0 => laid,
        _ => open * (0.5 - COUNTER) + 0.06,
    };
    let long = open / 2.0 - 0.06 - from;
    let n = (long / 1.1).floor().clamp(1.0, 3.0) as u32;
    let each = long / n as f32;
    if each < 0.4 {
        return m.out;
    }
    for k in 0..n {
        let kinds = if counter.is_empty() { shelf } else { counter };
        let ware = m.dice.pick(kinds);
        let x = from + each * k as f32;
        let y = COUNTER_Y - stall.lift;
        crafts::on_counter(&mut m, ware, [x, x + each], y);
    }
    m.out
}

/// What stands on the floor of a stall besides its goods, by its trade.
fn stores(trade: Trade) -> &'static [Piece] {
    use Trade as T;
    match trade {
        T::Baker | T::Pizza | T::Grocer | T::Spicer => &[Piece::Sacks, Piece::Baskets],
        T::Tavern | T::Cookshop | T::Cafe | T::Noodles => &[Piece::Jars, Piece::BigJar],
        T::Potter | T::Chemist | T::Perfumer | T::Chandler => &[Piece::BigJar, Piece::Jars],
        T::Smith | T::Cooper | T::Coppersmith => &[Piece::Baskets, Piece::Barrel],
        T::Butcher | T::Fishmonger => &[Piece::Barrel, Piece::Baskets],
        _ => &[Piece::Chest, Piece::Baskets],
    }
}

/// Sets out the goods and the tools of `trade` in the room, whose ceiling is `ceiling` high. The
/// way in from the street is on the left, and is left free.
fn set_out(trade: Trade, room: &mut Filled, ceiling: f32) {
    use Trade as T;
    let (w, d) = (room.size.x, room.size.y);
    let year = room.style.year;
    let high = (ceiling - FLOOR_Y - 0.2).min(2.0);
    let [shelf, ..] = trade.old_wares();
    let long = w - 0.3;
    let (right, roomy) = (w / 2.0 - 0.02, d >= 2.9);
    // How far a thing made to hang on a full wall comes down under this ceiling.
    let sunk = (ceiling - FLOOR_Y - 2.32).min(0.0);
    // Shelves over the part of the back wall that a workshop's own piece leaves.
    let beside = |room: &mut Filled, own: f32| {
        let rest = long - own;
        if rest > 0.7 {
            room.stand(-long / 2.0 + rest / 2.0, 0.0, |m| {
                goods::shelves(m, rest, high, shelf);
            });
        }
    };
    let corner = |own: f32| long / 2.0 - own / 2.0;
    match trade {
        T::Tavern if year.0 < 800.0 => room.stand(0.0, 0.0, |m| crafts::amphorae(m, long)),
        T::Tavern => room.stand(0.0, 0.0, |m| goods::casks(m, long)),
        T::Cooper => room.stand(0.0, 0.0, |m| crafts::cooperage(m, long)),
        T::Butcher | T::Grill => {
            room.put([0.0, FLOOR_Y + sunk, -d], Vec2::Y, |m| {
                goods::meat_rail(m, long);
            });
            room.stand(w * 0.12, 0.75, chopping_block);
        }
        T::Smith => {
            beside(room, 1.45);
            room.put([corner(1.35), FLOOR_Y, -d], Vec2::Y, crafts::forge);
            if roomy {
                room.stand(corner(1.35) - 0.75, 1.45, crafts::anvil);
            }
        }
        T::Baker | T::Pizza => {
            beside(room, 1.1);
            let oven = make(Piece::ClayOven, room.style, 7);
            room.set([corner(1.0), FLOOR_Y, -d], Vec2::Y, oven);
        }
        T::Cookshop | T::Noodles | T::Curry | T::Dining | T::Sushi | T::Burgers => {
            let bench = (long * 0.55).min(2.2);
            beside(room, bench + 0.1);
            room.stand(corner(bench), 0.0, |m| crafts::sunk_jars(m, bench));
        }
        T::Potter if roomy => {
            room.stand(0.0, 0.0, |m| goods::shelves(m, long, high, shelf));
            room.stand(w * 0.2, 1.35, crafts::potters_wheel);
        }
        T::Chandler if high > 1.7 => {
            beside(room, 1.6);
            room.stand(corner(1.5), 0.1, |m| crafts::dipping_frame(m, 1.5));
        }
        T::Printer if roomy && high > 1.88 => {
            beside(room, 1.3);
            room.stand(corner(1.2), 0.1, crafts::press);
            let at = [-w * 0.18, ceiling - 0.16, -d * 0.55];
            room.put(at, Vec2::Y, |m| crafts::drying_sheets(m, w * 0.5));
        }
        T::Bank => {
            room.stand(0.0, 0.0, |m| goods::shelves(m, long, high.min(1.5), shelf));
            if roomy {
                room.stand(w * 0.14, 1.0, |m| crafts::money_table(m, 1.7));
            }
        }
        _ => room.stand(0.0, 0.0, |m| goods::shelves(m, long, high, shelf)),
    }
    let worked = matches!(
        trade,
        T::Butcher | T::Grill | T::Smith | T::Potter | T::Chandler | T::Printer | T::Bank
    );
    if d >= 3.4 && !worked {
        room.stand(w * 0.06, 1.5, |m| goods_table(m, shelf));
    }
    along_the_side(trade, room, (right, high));
    let lamps = if w > 5.0 { 2 } else { 1 };
    for k in 0..lamps {
        let x = (k as f32 - (lamps - 1) as f32 / 2.0) * w * 0.45;
        let at = [x, ceiling - 0.13, -d * 0.52];
        room.put(at, Vec2::Y, |m| crafts::hung_lamp(m, 0.12));
    }
}

/// What stands or hangs along the wall behind the counter's end, and by the left one.
fn along_the_side(trade: Trade, room: &mut Filled, (right, high): (f32, f32)) {
    use Trade as T;
    let d = room.size.y;
    // Between what stands at the back and the counter.
    let free = d - WALL_M - 1.0;
    let [first, second] = [0, 1].map(|k| stores(trade)[k]);
    if free < 1.0 {
        return;
    }
    let z = -WALL_M - 0.15 - free / 2.0;
    let at = [right, FLOOR_Y, z];
    match trade {
        T::Cooper => room.put(at, Vec2::NEG_X, crafts::cart_wheel),
        T::Spicer | T::Chemist => {
            room.put(at, Vec2::NEG_X, |m| {
                crafts::hung(m, free, high, Ware::Heaps)
            });
        }
        T::Draper | T::Laundry | T::Boutique => {
            room.put(at, Vec2::NEG_X, |m| {
                crafts::hung(m, free, high, Ware::Bolts)
            });
        }
        T::Cobbler => {
            room.put(at, Vec2::NEG_X, |m| {
                crafts::hung(m, free, high, Ware::Shoes)
            });
        }
        T::Smith | T::Printer | T::Chandler | T::Potter => {}
        _ => {
            let [shelf, ..] = trade.old_wares();
            room.put(at, Vec2::NEG_X, |m| {
                goods::shelves(m, free, high * 0.8, shelf)
            });
        }
    }
    let hangs = matches!(
        trade,
        T::Spicer | T::Chemist | T::Draper | T::Laundry | T::Boutique | T::Cobbler
    );
    if hangs && free > 1.3 {
        let made = make(first, room.style, 19);
        room.set(at, Vec2::NEG_X, made);
    }
    if d > 3.2 {
        // By the left wall, past the way in.
        let made = make(second, room.style, 7);
        room.set([-right, FLOOR_Y, -d + 1.0], Vec2::X, made);
    }
}

/// A low table in the middle of the room with more of the goods, over a cloth.
fn goods_table(m: &mut Maker, wares: &[Ware]) {
    let (w, deep, high) = (1.5, 0.7, 0.72);
    m.table(w, deep, high, 0.0);
    let cloth = m.style.cloth[1];
    m.mid(S::Cloth, cloth, 0.9, [high, 0.006], [-0.004, deep + 0.008]);
    let ware = m.dice.pick(wares);
    goods::fill(m, ware, [-0.7, 0.7], high + 0.006, [0.2, 0.5]);
    m.solid(w, [0.0, high + 0.2], [0.0, deep]);
}

/// A round of a trunk to chop on, with a cleaver in it.
fn chopping_block(m: &mut Maker) {
    let wood = tint(0xa07a4e);
    let trunk = [[0.27, 0.0], [0.26, 0.74], [0.0, 0.74]];
    m.turned(S::Wood, wood, [0.0, 0.0, 0.3], 12, &trunk);
    m.block(
        S::Plain,
        tint(0x8d9499),
        [-0.08, 0.73, 0.297],
        [0.08, 0.84, 0.303],
    );
    m.block(
        S::Wood,
        shade(wood, 0.6),
        [0.08, 0.79, 0.285],
        [0.22, 0.825, 0.315],
    );
    let to = To::Strike {
        at: Vec3::new(0.46, 0.75, 0.0),
        anvil: false,
    };
    m.perch([0.0, -0.16], to);
    goods::fill(m, Ware::Meat, [-0.24, -0.06], 0.74, [0.36, 0.5]);
    m.solid(0.54, [0.0, 0.8], [0.03, 0.57]);
}

#[cfg(test)]
#[path = "market_tests.rs"]
pub(crate) mod tests;
