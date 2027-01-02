//! What there is to see under the street: tiled walls with the station's name, platforms and
//! tracks, columns, lights, signs, and the stairs down.
//!
//! No sun reaches a station, so its colours are its own light: each face is painted as bright as
//! the lamps leave it ([`Light`]), and a stair from the street grows brighter towards the top.
//! The names, the companies' styles and the years of the lights and signs follow the real
//! subway; which colour a station has, and where its fittings stand, are Claude's choices.

use bevy_math::{Vec2, Vec3, Vec3Swizzles};
use bevy_mesh::Mesh;
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::{
    BED_M, City, Design, Division, SLOPE, STAIR_WALL_M, Station,
};
use timefly_wording::ads;

use super::letters::{self, Board};
use super::paint::{ALL, Colour, FLOOR_M, Faces, Paint, STANDING, TILE_M, dim, rgb};
use super::posters;
use super::waiters::{self, Bench, PlatformPeople};
use super::{
    BuiltHall, Era, Plan, Run, SIGNS_EVERY_M, TUNNEL_M, Use, Wall, city_hall, inside, joined,
    spaced, vault,
};

/// The parts of a station's inside: its tiled faces, its plain ones and its lights, and vaults of
/// herringbone tile where it has any.
pub struct Interior {
    pub tiled: Mesh,
    pub floor: Mesh,
    pub plain: Mesh,
    pub glow: Mesh,
    /// The advertisements on the walls, which are on the year's sheet of them.
    pub ads: Mesh,
    pub woven: Option<Mesh>,
    /// What shuts the tunnels off a little way past the halls' ends. A train that the fly rides
    /// goes on through there.
    pub ends: Mesh,
    /// Commuters waiting on the platforms' benches.
    pub people: Option<PlatformPeople>,
}

/// How bright the lamps leave each kind of face.
pub(super) struct Light;
impl Light {
    pub const WALL: f32 = 0.96;
    const FLOOR: f32 = 0.84;
    const CEILING: f32 = 0.76;
    const BED: f32 = 0.46;
    pub const TUNNEL: f32 = 0.16;
    /// At the top of a stair from the street.
    const DAY: f32 = 1.05;
}

const BASE_M: f32 = 0.22;
const BAND_LOW_M: f32 = 2.02;
const BAND_HIGH_M: f32 = 2.42;
const RISER_M: f32 = 0.175;
const NAME_EVERY_M: f32 = 13.7;

/// What a station's own choices are made by.
fn seed(station: &Station) -> u32 {
    let stop = station.stop.bytes();
    stop.fold(7, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)))
}

/// A station's own colours.
pub(super) struct Look {
    pub tile: Colour,
    pub band: Colour,
    pub edge: Colour,
    /// The name's ground and its letters.
    pub tablet: [Colour; 2],
    steel: Colour,
}

fn band_colours(station: &Station, pick: impl Fn(&[u32], u32) -> Colour) -> (Colour, Colour) {
    match station.division {
        _ if station.design == Design::CityHall => (rgb(0x2d5c38), rgb(0xd9b983)),
        _ if station.design == Design::GrandCentral => (rgb(0xb7a052), rgb(0x40597f)),
        _ if station.design == Design::TimesSquare => (rgb(0x23508c), rgb(0xd39a86)),
        // The first subway's mosaics: deep blues, greens and reds in buff frames.
        Division::Irt => (
            pick(&[0x1f4f7a, 0x2c6b4f, 0x7a2f2c, 0x5b4a86, 0x8a6a24], 1),
            rgb(0xc9b27a),
        ),
        Division::Bmt => (
            pick(&[0x2a6a8c, 0x8c4a2a, 0x3f7a4a, 0x7b3f5a, 0x4a5aa0], 1),
            rgb(0x9fb4b0),
        ),
        // The city's own lines had one plain colour to a station, with a darker edge.
        Division::Ind => {
            let c = pick(&[0x7a3f8f, 0x2f6fb3, 0x2f8a55, 0xd9a22b, 0xb8342f], 1);
            (c, dim(c, 0.45))
        }
        // Paris's posters and names have frames of glazed tile: honey-brown, and the second
        // company's its brown, or green where lines meet.
        Division::Paris => {
            let second = station.routes.iter().any(|r| r.starts_with("PA12"));
            let glaze = if second {
                pick(&[0x7a4a2c, 0x7a4a2c, 0x2f6b4a], 1)
            } else {
                pick(&[0xb98a4c, 0xa8773e, 0xe6dfcb], 1)
            };
            (glaze, dim(glaze, 0.8))
        }
        // Asia's stations have their line's.
        Division::Beijing | Division::Shanghai | Division::Seoul => {
            let line = rgb(letters::route(&station.routes[0])[0]);
            (line, dim(line, 0.45))
        }
    }
}

fn tablet_colours(station: &Station, band: Colour) -> [Colour; 2] {
    match station.division {
        _ if station.design == Design::GrandCentral => [rgb(0x54463a), rgb(0xe6d6a4)],
        Division::Ind => [dim(band, 0.55), rgb(0xf4f4ee)],
        Division::Beijing | Division::Seoul => [rgb(0xf4f3ec), rgb(0x17181a)],
        Division::Shanghai => letters::route(&station.routes[0]).map(rgb),
        Division::Paris => [rgb(0x17387f), rgb(0xf6f6f0)],
        _ => [dim(band, 0.8), rgb(0xf0ead6)],
    }
}

fn tile_and_steel(
    station: &Station,
    band: Colour,
    default_steel: Colour,
    pick: impl Fn(&[u32], u32) -> Colour,
) -> (Colour, Colour) {
    // Slabs of marble, not white tiles, and its columns are clad in it.
    match station.division {
        Division::Beijing => (rgb(0xd9d4c6), rgb(0xe4e0d4)),
        // Panels of white enamel.
        Division::Shanghai => (rgb(0xe9ecec), rgb(0xf0f1f0)),
        // Glazed tiles, cream or pale green, and granite.
        Division::Seoul => (
            pick(&[0xe6dfca, 0xdfe3d6, 0xe9e4d8, 0xd8dfe0], 3),
            rgb(0xc4c1ba),
        ),
        // Milky white, and what frames the posters.
        Division::Paris => (rgb(0xf6f4ec), band),
        _ => (rgb(0xf1efe6), default_steel),
    }
}

impl Look {
    fn of(station: &Station) -> Self {
        let seed = seed(station);
        let pick = |of: &[u32], salt: u32| rgb(of[(seed / salt) as usize % of.len()]);
        let steel = pick(
            &[0x2f5d46, 0x27466e, 0x6b2a2a, 0x57605f, 0x8a7a3e, 0x35606b],
            5,
        );
        let (band, edge) = band_colours(station, pick);
        let tablet = tablet_colours(station, band);
        let (tile, steel) = tile_and_steel(station, band, steel, pick);
        Self {
            tile,
            band,
            edge,
            tablet,
            steel,
        }
    }
}

pub(super) struct Works<'a> {
    pub plan: &'a Plan,
    station: &'a Station,
    pub era: Era,
    pub look: Look,
    pub tiled: Paint,
    pub floor: Paint,
    pub plain: Paint,
    pub glow: Paint,
    pub woven: Paint,
    ends: Paint,
    ads: Paint,
    /// How many of those hang so far.
    hung: usize,
    benches: Vec<Bench>,
}

/// Everything under the street of `plan`, in the metres of its origin.
pub fn interior(plan: &Plan, station: &Station, era: Era) -> Interior {
    let mut w = Works {
        plan,
        station,
        era,
        look: Look::of(station),
        tiled: Paint::default(),
        floor: Paint::default(),
        plain: Paint::default(),
        glow: Paint::default(),
        woven: Paint::default(),
        ends: Paint::default(),
        ads: Paint::default(),
        hung: seed(station) as usize % ads::PLACES,
        benches: Vec::new(),
    };
    for wall in plan.walls.iter().filter(|w| plan.is_plain(w.kind)) {
        w.wall(wall);
    }
    w.ceilings_and_floors();
    for hall in &plan.halls {
        w.tracks(hall);
        if station.design != Design::CityHall {
            w.platforms(hall);
            w.columns(hall);
            w.platform_lights(hall);
            w.platform_signs(hall);
        }
    }
    for run in plan.runs.iter().filter(|r| !r.vaulted) {
        w.stair(run);
    }
    match station.design {
        Design::Plain => {}
        Design::CityHall => city_hall::build(&mut w),
        Design::GrandCentral | Design::TimesSquare => joined::build(&mut w),
    }
    w.turnstiles();
    for clocks in plan.clocks() {
        clocks.cases(&mut w.plain);
    }
    let people = seat_people(&w);
    Interior {
        tiled: w.tiled.mesh(),
        floor: w.floor.mesh(),
        plain: w.plain.mesh(),
        glow: w.glow.mesh(),
        woven: (!w.woven.is_empty()).then(|| w.woven.mesh()),
        ends: w.ends.mesh(),
        ads: w.ads.mesh(),
        people,
    }
}

fn seat_people(w: &Works<'_>) -> Option<PlatformPeople> {
    if w.station.design == Design::CityHall || w.benches.is_empty() {
        return None;
    }
    let posts: Vec<Vec2> = w
        .plan
        .halls
        .iter()
        .flat_map(BuiltHall::columns)
        .chain(w.plan.piers.iter().map(|p| p.at))
        .collect();
    let mut people = waiters::seat(
        &w.benches,
        &w.station.stop,
        w.plan.city,
        w.era,
        Light::WALL,
        |at, face| {
            let seat = Vec2::new(at.x, at.z);
            let y = at.y;
            let front = seat + face * 0.48;
            let clear_stair = |p: Vec2| !w.in_a_stair(p, y, y + 2.0);
            let clear_post = |p: Vec2| posts.iter().all(|c| c.distance(p) >= 0.80);
            clear_stair(seat) && clear_stair(front) && clear_post(seat) && clear_post(front)
        },
    )?;
    people.posts = posts;
    Some(people)
}

pub(super) fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

/// `line` with each end moved `by` metres on.
fn longer(line: &[Vec2], by: f32) -> Vec<Vec2> {
    let mut out = line.to_vec();
    let n = out.len();
    out[0] -= (line[1] - line[0]).normalize_or_zero() * by;
    out[n - 1] += (line[n - 1] - line[n - 2]).normalize_or_zero() * by;
    out
}

fn midway(a: &[Vec2], b: &[Vec2]) -> Vec<Vec2> {
    a.iter().zip(b).map(|(a, b)| (a + b) / 2.0).collect()
}

/// Unit direction from `left` toward `right` across the platform at `p`.
fn transverse(left: &[Vec2], right: &[Vec2], p: Vec2, fallback_along: Vec2) -> Vec2 {
    let mut best = (f32::INFINITY, 0usize, 0.0f32);
    for k in 0..left
        .len()
        .saturating_sub(1)
        .min(right.len().saturating_sub(1))
    {
        let a = (left[k] + right[k]) * 0.5;
        let b = (left[k + 1] + right[k + 1]) * 0.5;
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let dist = (a + d * t).distance_squared(p);
        if dist < best.0 {
            best = (dist, k, t);
        }
    }
    let (_, k, t) = best;
    (right[k].lerp(right[k + 1], t) - left[k].lerp(left[k + 1], t))
        .normalize_or(fallback_along.perp())
}

fn near_line(p: Vec2, line: &[Vec2]) -> bool {
    line.windows(2).any(|w| {
        let d = w[1] - w[0];
        let t = ((p - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0);
        (w[0] + d * t).distance(p) < 0.12
    })
}

impl Works<'_> {
    fn is_paris(&self) -> bool {
        self.plan.city == City::Paris
    }

    fn in_a_stair(&self, p: Vec2, low: f32, high: f32) -> bool {
        self.plan.in_a_stair(p, low, high)
    }

    /// Whether this wall of a hall stands on a track bed.
    fn on_bed(&self, wall: &Wall) -> bool {
        let Use::Hall(i) = wall.kind else {
            return false;
        };
        let hall = &self.plan.halls[i];
        let mid = (wall.from + wall.to) / 2.0;
        (0..2).any(|k| !hall.on_platform[k] && near_line(mid, &hall.walls[k]))
    }

    /// The heights between which the coloured band runs round a room of `kind`. Over the platforms
    /// of Grand Central and Times Square it is a deep frieze under the ceiling.
    pub fn band(&self, kind: Use) -> [f32; 2] {
        match (self.station.design, kind) {
            (Design::GrandCentral | Design::TimesSquare, Use::Hall(_)) => [2.72, 3.24],
            _ => [BAND_LOW_M, BAND_HIGH_M],
        }
    }

    fn wall(&mut self, wall: &Wall) {
        let ends = (wall.from, wall.to);
        if wall.kind == Use::Tunnel {
            let c = [0x5a5751, 0x4a4843].map(rgb);
            let lit = Light::TUNNEL;
            let q = [
                up(wall.from, wall.floor),
                up(wall.to, wall.floor),
                up(wall.to, wall.top),
                up(wall.from, wall.top),
            ];
            let paint = if self.plan.is_across_a_track(wall) {
                &mut self.ends
            } else {
                &mut self.plain
            };
            paint.quad(q, dim(c[0], lit), up(wall.inward, 0.0));
            return;
        }
        let l = Light::WALL;
        let tile = |by: f32| dim(self.look.tile, l * by);
        let f = wall.floor;
        let [band_low, band_high] = self.band(wall.kind);
        let (base, band, edge) = (rgb(0x6d6a62), self.look.band, self.look.edge);
        let mut bands = vec![
            (f, f + BASE_M, [dim(base, l), dim(base, l)]),
            (f + BASE_M, f + band_low, [tile(0.92), tile(1.0)]),
            (f + band_low, f + band_low + 0.05, [dim(edge, l); 2]),
            (f + band_low + 0.05, f + band_high - 0.05, [dim(band, l); 2]),
            (f + band_high - 0.05, f + band_high, [dim(edge, l); 2]),
            (f + band_high, wall.top, [tile(1.0), tile(0.86)]),
        ];
        if self.is_paris() {
            // White from the plinth to where the vault springs, and on.
            bands.truncate(1);
            bands.push((f + BASE_M, wall.top, [tile(0.92), tile(1.0)]));
        }
        if self.on_bed(wall) {
            let dark = rgb(0x4f4b44);
            bands.insert(
                0,
                (f - BED_M as f32, f, [dim(dark, Light::BED), dim(dark, l)]),
            );
        }
        for (low, high, colours) in bands {
            self.tiled
                .band(ends, (low, high), colours, 0.0, wall.inward);
        }
        // Art has the wall to itself.
        let taken = [
            joined::mural_wall(self.plan, self.era),
            joined::revel_wall(self.plan, self.era),
        ];
        let same = |w: &Wall| w.from == wall.from && w.to == wall.to;
        if !taken.iter().flatten().any(same) {
            self.names(wall);
        }
    }

    /// The station's name along a wall, on tablets, or on the coloured band itself.
    fn names(&mut self, wall: &Wall) {
        let along = wall.to - wall.from;
        let length = along.length();
        let platform = matches!(wall.kind, Use::Hall(_));
        // Paris's plates are as long as the name.
        let most = if self.is_paris() { 40 } else { 22 };
        let name = letters::shown(self.station.sign(self.era.year), most);
        // In letters that all can read, under its own.
        let two = self.plan.city.has_two_scripts();
        let under = two.then(|| letters::shown(&self.station.name, 22));
        let own_band = self.station.division == Division::Ind;
        let height = match () {
            _ if own_band => 0.2,
            // Four metres are the most a plate has.
            _ if self.is_paris() => letters::fit(&name, 0.3, 4.0),
            _ => 0.24,
        };
        let second = under
            .as_ref()
            .map_or(0.0, |text| letters::width(text, height / 2.0));
        let wide = letters::width(&name, height).max(second) + 0.36;
        if length < wide + 0.6 || !(platform || length > 9.0) {
            self.posters(wall, &[], 0.0);
            return;
        }
        // Text runs to the reader's right: the way of the wall as seen from the room.
        let mut dir = along / length;
        if up(dir, 0.0).cross(Vec3::Y).dot(up(wall.inward, 0.0)) < 0.0 {
            dir = -dir;
        }
        let count = ((length - wide) / NAME_EVERY_M).floor() as usize + 1;
        let first = (length - (count - 1) as f32 * NAME_EVERY_M) / 2.0;
        let y = if own_band {
            (BAND_LOW_M + BAND_HIGH_M) / 2.0
        } else {
            1.62
        };
        let l = Light::WALL;
        let places: Vec<_> = (0..count)
            .map(|i| first + i as f32 * NAME_EVERY_M)
            .collect();
        self.posters(wall, &places, if own_band { 0.0 } else { wide + 0.2 });
        for s in places {
            let at = wall.from + along / length * s;
            let board = Board {
                centre: up(at, wall.floor + y) + up(wall.inward, 0.0) * 0.012,
                along: up(dir, 0.0),
                out: up(wall.inward, 0.0),
            };
            let deep = if two { 0.24 } else { 0.13 };
            let half = Vec2::new(wide / 2.0, height / 2.0 + deep);
            let [ground, ink] = self.look.tablet.map(|c| dim(c, l));
            if !own_band {
                board.panel(
                    &mut self.plain,
                    Vec2::ZERO,
                    half + 0.09,
                    0.0,
                    dim(self.look.edge, l),
                );
                board.panel(
                    &mut self.plain,
                    Vec2::ZERO,
                    half + 0.045,
                    0.004,
                    dim(self.look.band, l),
                );
                board.panel(&mut self.plain, Vec2::ZERO, half, 0.008, ground);
            } else {
                board.panel(
                    &mut self.plain,
                    Vec2::ZERO,
                    half - Vec2::Y * 0.06,
                    0.004,
                    ground,
                );
            }
            let mut write = |text: &str, y: f32, height: f32| {
                board.write(&mut self.plain, text, Vec2::Y * y, height, 0.014, ink);
            };
            if let Some(under) = &under {
                write(&name, 0.09, height);
                write(under, -0.2, height / 2.0);
            } else {
                write(&name, 0.0, height);
            }
        }
    }

    /// The posters on a wall, clear of the station's `names`, which are `wide`.
    fn posters(&mut self, wall: &Wall, names: &[f32], wide: f32) {
        const MIDDLE_M: f32 = 1.3;
        // Old City Hall was built without any.
        if self.station.design == Design::CityHall {
            return;
        }
        let along = wall.to - wall.from;
        let length = along.length();
        let way = along / length.max(1e-3);
        let out = up(wall.inward, 0.0);
        for s in posters::between(length, names, wide) {
            let centre = up(wall.from + way * s, wall.floor + MIDDLE_M);
            let ends = [-1.0, 1.0].map(|e| wall.from + way * (s + e * posters::POSTER_M.x));
            let (low, high) = (centre.y - 0.6, centre.y + 0.6);
            if ends.iter().any(|&p| self.in_a_stair(p, low, high)) {
                continue;
            }
            let board = posters::facing(centre, up(way, 0.0), out);
            let paints = (&mut self.plain, &mut self.ads);
            posters::poster(paints, &board, self.look.steel, self.hung, Light::WALL);
            self.hung += 1;
        }
    }

    fn flat(&mut self, piece: &[Vec2], y: f32, colour: Colour, facing: Vec3) {
        let corners: Vec<_> = piece
            .iter()
            .map(|&p| (up(p, y), colour, Vec2::ZERO))
            .collect();
        self.plain.face(&corners, facing);
    }

    fn tiled_floor(&mut self, piece: &[Vec2], y: f32, colour: Colour) {
        let corners: Vec<_> = piece
            .iter()
            .map(|&p| (up(p, y), colour, p / FLOOR_M))
            .collect();
        self.floor.face(&corners, Vec3::Y);
    }

    /// The tiled vault over a hall, with the walls at its ends and over the stairs' feet.
    fn vault(&mut self, hall: &BuiltHall) {
        let runs = &self.plan.runs;
        let to = |r: &&Run| {
            self.plan
                .hall_under(r)
                .is_some_and(|h| std::ptr::eq(h, hall))
        };
        let feet = runs.iter().filter(to).flat_map(|run| hall.over_foot(run));
        let arch = hall.vault(runs).into_iter();
        let walls: Vec<_> = hall.mouths().into_iter().chain(feet).collect();
        let lit = |by: f32| dim(self.look.tile, Light::WALL * by);
        let high = hall.height - vault::SPRING_M;
        for (piece, upright) in arch
            .map(|p| (p, false))
            .chain(walls.into_iter().map(|p| (p, true)))
        {
            let corners: Vec<_> = piece
                .corners
                .iter()
                .map(|&(p, round)| {
                    // The lamps hang under it: it is a little darker toward the crown.
                    let over = (p.y - hall.floor - vault::SPRING_M) / high;
                    let light = lit(1.0 - 0.16 * over.clamp(0.0, 1.0));
                    let along = piece.along.dot(p.xz());
                    let uv = if upright {
                        Vec2::new(round, -p.y)
                    } else {
                        Vec2::new(along, -round)
                    };
                    (p, light, uv / TILE_M)
                })
                .collect();
            self.tiled.face(&corners, piece.towards);
        }
    }

    fn ceilings_and_floors(&mut self) {
        let plan = self.plan;
        for hall in plan.halls.iter().filter(|h| h.vaulted) {
            self.vault(hall);
        }
        for (piece, y, kind) in plan.ceilings.iter().filter(|c| plan.is_plain(c.2)) {
            let c = match kind {
                Use::Tunnel => dim(rgb(0x4a4843), Light::TUNNEL),
                _ => dim(rgb(0xe6e1d2), Light::CEILING),
            };
            self.flat(piece, *y, c, Vec3::NEG_Y);
        }
        for (piece, y, _) in &self.plan.floors {
            self.tiled_floor(piece, *y, dim(rgb(0x9b978d), Light::FLOOR));
        }
        for space in &self.plan.spaces {
            let (y, light) = match space.kind {
                Use::Hall(_) => (space.floor - BED_M as f32, Light::BED),
                Use::Tunnel => (space.floor, Light::TUNNEL),
                _ => continue,
            };
            self.flat(&space.corners, y, dim(rgb(0x4b463e), light), Vec3::Y);
        }
        // Lamps down the middle of the passages and in rows across the ticket halls.
        for space in &self.plan.spaces {
            if !matches!(space.kind, Use::TicketHall | Use::Passage) {
                continue;
            }
            let c = space.corners;
            let (mut a, mut b) = (c[1] - c[0], c[2] - c[1]);
            let mut from = c[0];
            if a.length() < b.length() {
                (a, b, from) = (b, -a, c[1]);
            }
            let rows = (b.length() / 5.0).round().max(1.0) as usize;
            let along = a.normalize_or_zero();
            for r in 0..rows {
                let line = b * ((r as f32 + 0.5) / rows as f32);
                let n = (a.length() / 3.6).round().max(1.0) as usize;
                for i in 0..n {
                    let p = from + line + a * ((i as f32 + 0.5) / n as f32);
                    let y = space.floor + space.height;
                    if !self.in_a_stair(p, space.floor + 0.5, y + 0.5) {
                        self.lamp(p, y, along);
                    }
                }
            }
        }
    }

    /// A lamp on the ceiling at `p`: a tube, or in the early years a bare bulb.
    fn lamp(&mut self, p: Vec2, y: f32, along: Vec2) {
        let dir = up(along, 0.0);
        if self.era.tubes() {
            let c = up(p, y - 0.07);
            self.plain
                .block(c, dir, Vec3::new(0.66, 0.05, 0.1), rgb(0xb9bcb8), ALL);
            let q = [
                (-0.62, -0.045),
                (0.62, -0.045),
                (0.62, 0.045),
                (-0.62, 0.045),
            ]
            .map(|(u, v)| up(p + along * u + along.perp() * v, y - 0.126));
            self.glow.quad(q, dim(rgb(0xf3fbff), 1.5), Vec3::NEG_Y);
        } else {
            self.plain
                .bar(up(p, y), up(p, y - 0.12), [0.03, 0.03], 6, rgb(0x3a3630));
            self.glow.ball(
                up(p, y - 0.19),
                0.075,
                dim(rgb(0xffe6b0), 1.3),
                dim(rgb(0xffe6b0), 1.7),
            );
        }
    }

    fn platforms(&mut self, hall: &BuiltHall) {
        let y = hall.floor;
        let tops = self.plan.platform_tops(hall);
        for piece in tops.iter().flatten() {
            self.tiled_floor(piece, y, dim(rgb(0xa09c92), Light::FLOOR));
        }
        let last = hall.platforms.len() - 1;
        for (i, [left, right]) in hall.platforms.iter().enumerate() {
            let walled = [
                i == 0 && hall.on_platform[0],
                i == last && hall.on_platform[1],
            ];
            for (edge, other, wall) in [(left, right, walled[0]), (right, left, walled[1])] {
                if wall {
                    continue;
                }
                for k in 1..edge.len() {
                    let (a, b) = (edge[k - 1], edge[k]);
                    let back = (
                        (other[k - 1] - a).normalize_or_zero(),
                        (other[k] - b).normalize_or_zero(),
                    );
                    let out = -up(back.0, 0.0);
                    let low = y - BED_M as f32;
                    self.plain.quad(
                        [up(a, low), up(b, low), up(b, y), up(a, y)],
                        dim(rgb(0x6b675f), Light::BED * 1.3),
                        out,
                    );
                    // The warning strip along the edge.
                    let (strip, wide) = if self.era.year >= CalendarYear(1990) {
                        (rgb(0xe8b81c), 0.6)
                    } else {
                        (rgb(0xc9c3b2), 0.14)
                    };
                    let q = [a, b, b + back.1 * wide, a + back.0 * wide].map(|p| up(p, y + 0.006));
                    self.plain.quad(q, dim(strip, Light::FLOOR * 1.15), Vec3::Y);
                }
            }
            // Benches down the middle, clear of the stairs.
            let mid = midway(left, right);
            for (n, (p, dir)) in spaced(&mid, 9.14).enumerate() {
                if n % 2 == 1 && !self.in_a_stair(p, y, y + 2.0) {
                    let wood = dim(rgb(0x7a5230), Light::WALL);
                    let along = up(dir, 0.0);
                    self.plain.block(
                        up(p, y + 0.43),
                        along,
                        Vec3::new(0.95, 0.03, 0.24),
                        wood,
                        STANDING,
                    );
                    for e in [-0.8, 0.8] {
                        self.plain.block(
                            up(p + dir * e, y + 0.2),
                            along,
                            Vec3::new(0.03, 0.2, 0.22),
                            wood,
                            STANDING,
                        );
                    }
                    let face = match walled {
                        [true, false] => Some(transverse(left, right, p, dir)),
                        [false, true] => Some(-transverse(left, right, p, dir)),
                        _ => None,
                    };
                    self.benches.push(Bench {
                        at: up(p, y + 0.46),
                        along: dir,
                        half_len: 0.95,
                        face,
                    });
                }
            }
        }
    }

    fn tracks(&mut self, hall: &BuiltHall) {
        let bed = hall.floor - BED_M as f32;
        let bar = Faces {
            ends: false,
            bottom: false,
        };
        for track in &hall.tracks {
            let line = longer(track, TUNNEL_M as f32);
            let light = |p: Vec2| {
                let inside = near_line(p, track);
                if inside {
                    Light::BED * 1.4
                } else {
                    Light::TUNNEL
                }
            };
            for (p, dir) in spaced(&line, 0.62) {
                let (a, b) = (dir * 0.12, dir.perp() * 1.25);
                let q = [p - a - b, p + a - b, p + a + b, p - a + b].map(|p| up(p, bed + 0.1));
                self.plain.quad(q, dim(rgb(0x5a4636), light(p)), Vec3::Y);
            }
            for (off, height, wide, colour) in [
                (-0.7175, 0.13, 0.036, 0xb9b6b0),
                (0.7175, 0.13, 0.036, 0xb9b6b0),
                // The third rail under its board.
                (1.38, 0.2, 0.13, 0x7d6a4c),
            ] {
                for w in line.windows(2) {
                    let dir = (w[1] - w[0]).normalize_or_zero();
                    let side = dir.perp() * off;
                    let (a, b) = (w[0] + side, w[1] + side);
                    self.plain.block(
                        up((a + b) / 2.0, bed + 0.1 + height / 2.0),
                        up(dir, 0.0),
                        Vec3::new(a.distance(b) / 2.0, height / 2.0, wide),
                        dim(rgb(colour), Light::BED * 1.3),
                        bar,
                    );
                }
            }
            // A signal beside the far end of each track.
            let n = track.len();
            let dir = (track[n - 1] - track[n - 2]).normalize_or_zero();
            let p = track[n - 1] + dir * 3.0 + dir.perp() * 1.5;
            self.glow
                .ball(up(p, hall.floor + 1.1), 0.07, rgb(0x2bd86a), rgb(0x2bd86a));
            self.glow.ball(
                up(p, hall.floor + 0.8),
                0.07,
                dim(rgb(0xd83a2b), 0.15),
                dim(rgb(0xd83a2b), 0.15),
            );
        }
    }

    fn columns(&mut self, hall: &BuiltHall) {
        const BEAM_M: f32 = 0.22;
        if hall.vaulted {
            return;
        }
        // Beams across the hall, clipped cleanly around any stairwell that intersects them.
        let y = hall.floor + hall.height - BEAM_M / 2.0;
        let [left, right] = &hall.walls;
        let beams: Vec<[Vec2; 2]> = spaced(left, 4.57)
            .zip(spaced(right, 4.57))
            .flat_map(|((p, _), (q, _))| clip_beam_against_stairs(p, q, y, &self.plan.runs))
            .collect();
        for &[p, q] in &beams {
            self.plain.block(
                up((p + q) / 2.0, y),
                up((q - p).normalize_or_zero(), 0.0),
                Vec3::new(p.distance(q) / 2.0, BEAM_M / 2.0, 0.12),
                dim(rgb(0xd9d3c2), Light::CEILING),
                Faces {
                    ends: false,
                    bottom: true,
                },
            );
        }
        let steel = self.look.steel;
        for p in hall.columns() {
            let low = if self.over_platform(hall, p) {
                hall.floor
            } else {
                hall.floor - BED_M as f32
            };
            let under_beam = beams.iter().any(|b| near_line(p, b));
            let top = hall.floor + hall.height - if under_beam { BEAM_M } else { 0.0 };
            if self.in_a_stair(p, low, top) {
                continue;
            }
            let along = up(
                (hall.walls[0][1] - hall.walls[0][0]).normalize_or_zero(),
                0.0,
            );
            let mid = up(p, (low + top) / 2.0);
            let tall = (top - low) / 2.0;
            if self.plan.city.has_two_scripts() {
                let half = Vec3::new(0.17, tall, 0.17);
                self.plain
                    .block(mid, along, half, dim(steel, Light::WALL), STANDING);
                continue;
            }
            // An H of rolled steel: two flanges and the web between them.
            let across = along.cross(Vec3::Y);
            for side in [-0.12, 0.12] {
                self.plain.block(
                    mid + across * side,
                    along,
                    Vec3::new(0.14, tall, 0.018),
                    dim(steel, Light::WALL),
                    STANDING,
                );
            }
            self.plain.block(
                mid,
                along,
                Vec3::new(0.014, tall, 0.11),
                dim(steel, Light::WALL * 0.8),
                STANDING,
            );
        }
    }

    fn over_platform(&self, hall: &BuiltHall, p: Vec2) -> bool {
        hall.platforms.iter().any(|[l, r]| {
            (1..l.len()).any(|i| {
                inside(p, p + Vec2::splat(1e-3), &[l[i - 1], l[i], r[i], r[i - 1]]).is_some()
            })
        })
    }

    fn platform_lights(&mut self, hall: &BuiltHall) {
        let hung = if self.era.tubes() { 0.24 } else { 0.22 };
        for (i, [left, right]) in hall.platforms.iter().enumerate() {
            let width = left[0].distance(right[0]);
            let rows: &[f32] = match (hall.vaulted, width > 7.0) {
                // Over the edges, where the vault is high.
                (true, false) if hall.platforms.len() > 1 => &[[0.85, 0.15][i.min(1)]],
                (_, true) => &[0.25, 0.75],
                _ => &[0.5],
            };
            for &t in rows {
                let line: Vec<Vec2> = left.iter().zip(right).map(|(a, b)| a.lerp(*b, t)).collect();
                for (p, dir) in spaced(&line, 4.57 / 2.0) {
                    let y = hall.ceiling(p) - hung;
                    if !self.in_a_stair(p, y - 0.5, y + 0.5) {
                        self.lamp(p, y, dir);
                    }
                }
            }
        }
    }

    /// The signs that hang over the platforms and tell the station and its trains.
    fn platform_signs(&mut self, hall: &BuiltHall) {
        // The walls have the names in Paris; these lead out.
        let name = if self.is_paris() {
            "SORTIE".to_owned()
        } else {
            letters::both(self.station, 20, self.era.year)
        };
        let black = self.era.black_signs();
        let routes = if hall.routes.is_empty() {
            &self.station.routes
        } else {
            &hall.routes
        };
        let routes = letters::lines(routes);
        let discs = if black { routes.len().min(6) } else { 0 };
        let height = 0.15;
        let wide = letters::width(&name, height) + 0.3 + discs as f32 * 0.3;
        for [left, right] in &hall.platforms {
            for (p, dir) in spaced(&midway(left, right), SIGNS_EVERY_M) {
                let top = hall.ceiling(p);
                let y = top - if hall.vaulted { 0.6 } else { 0.85 };
                if self.in_a_stair(p, y - 0.4, y + 0.4) {
                    continue;
                }
                let across = up(dir.perp(), 0.0);
                let front = Board {
                    centre: up(p, y),
                    along: across,
                    out: across.cross(Vec3::Y),
                };
                let half = Vec2::new(wide / 2.0, 0.17);
                let (ground, ink) = if black && !hall.vaulted {
                    (rgb(0x111111), rgb(0xf6f6f2))
                } else {
                    (rgb(0x16325c), rgb(0xf6f6f2))
                };
                self.plain.block(
                    front.centre,
                    across,
                    Vec3::new(half.x, half.y, 0.03),
                    ground,
                    ALL,
                );
                for e in [-0.8, 0.8] {
                    let q = up(p, 0.0) + across * (e * half.x);
                    self.plain.bar(
                        q.with_y(y + 0.17),
                        q.with_y(top),
                        [0.012, 0.012],
                        5,
                        rgb(0x303030),
                    );
                }
                for board in [
                    Board {
                        centre: front.centre + front.out * 0.034,
                        ..front
                    },
                    front.back(0.034),
                ] {
                    let mut x = -half.x + 0.2;
                    for r in routes.iter().take(discs) {
                        let ink = letters::route(r).map(rgb);
                        board.disc(&mut self.plain, Vec2::new(x, 0.0), 0.125, r, ink);
                        x += 0.3;
                    }
                    let middle = (x - 0.1 + half.x - 0.1) / 2.0;
                    board.write(
                        &mut self.plain,
                        &name,
                        Vec2::new(middle, 0.0),
                        height,
                        0.004,
                        ink,
                    );
                }
            }
        }
    }

    fn stair(&mut self, run: &Run) {
        let half = run.half;
        let day = |u: f32| {
            if run.street.is_none() {
                return Light::WALL;
            }
            let t = (u / (run.open * 1.5)).clamp(0.0, 1.0);
            Light::DAY + (Light::WALL - Light::DAY) * t
        };
        // The steps.
        let steps = (run.drop / RISER_M).round().max(1.0);
        let (rise, tread) = (run.drop / steps, run.length / steps);
        let down = up(run.along, 0.0);
        for i in 0..steps as usize {
            let u = i as f32 * tread;
            let y = run.top.y - i as f32 * rise;
            let l = day(u) * 0.86;
            let riser = [
                run.at(u, -half, y),
                run.at(u, half, y),
                run.at(u, half, y - rise),
                run.at(u, -half, y - rise),
            ];
            self.plain.quad(riser, dim(rgb(0x6e6a62), l), down);
            let step = |from: f32, to: f32, y: f32| {
                [(from, -half), (to, -half), (to, half), (from, half)].map(|(u, v)| run.at(u, v, y))
            };
            self.plain
                .quad(step(u, u + tread, y - rise), dim(rgb(0x9a958a), l), Vec3::Y);
            self.plain.quad(
                step(u + tread - 0.05, u + tread, y - rise + 0.004),
                dim(rgb(0xc9b24a), l),
                Vec3::Y,
            );
        }
        // Its walls inside, course by course of one height so that the tiles stay level, and the
        // rail along each.
        let walls = [half, -half];
        for v in walls {
            let inward = -run.along.perp() * v.signum();
            let mut cut = vec![0.0, run.open * 0.5, run.open, run.length];
            cut.dedup();
            for k in 1..cut.len() {
                let (a, b) = (cut[k - 1], cut[k]);
                let top = |u: f32| {
                    if b <= run.open + 1e-3 {
                        run.top.y
                    } else {
                        run.soffit(u)
                    }
                };
                let corner = |u: f32, y: f32| {
                    (
                        run.at(u, v, y),
                        dim(self.look.tile, day(u)),
                        Vec2::new(u, -y) / TILE_M,
                    )
                };
                self.tiled.face(
                    &[
                        corner(a, run.floor(a) - 0.2),
                        corner(b, run.floor(b) - 0.2),
                        corner(b, top(b)),
                        corner(a, top(a)),
                    ],
                    up(inward, 0.0),
                );
            }
            let rail = v - 0.07 * v.signum();
            // On mezzanine-to-platform stairs, start the wall-mounted rail once it lies below
            // the floor so bare diagonal bars do not poke up inside the guardrail.
            let u_start = if run.street.is_none() {
                (0.92 / SLOPE as f32).min(run.length)
            } else {
                0.15
            };
            if u_start < run.length - 0.1 {
                self.plain.bar(
                    run.at(u_start, rail, run.floor(u_start) + 0.92),
                    run.at(run.length, rail, run.foot() + 0.92),
                    [0.025, 0.025],
                    6,
                    dim(rgb(0xa8adb0), Light::WALL),
                );
            }
        }
        // The ceiling over it, and the edge of the street or floor it goes in under.
        let c = [
            (run.open, -half),
            (run.length, -half),
            (run.length, half),
            (run.open, half),
        ]
        .map(|(u, v)| run.at(u, v, run.soffit(u)));
        self.plain
            .quad(c, dim(rgb(0xe6e1d2), Light::CEILING), Vec3::NEG_Y);
        let edge = |y: f32, v: f32| run.at(run.open, v, y);
        let high = run.top.y + if run.street.is_some() { 0.1 } else { 0.0 };
        let low = run.soffit(run.open);
        let fascia_shade = day(run.open) * 0.9;
        let fascia = [
            (edge(low, -half), Vec2::new(-half, -low)),
            (edge(low, half), Vec2::new(half, -low)),
            (edge(high, half), Vec2::new(half, -high)),
            (edge(high, -half), Vec2::new(-half, -high)),
        ]
        .map(|(p, uv)| (p, dim(self.look.tile, fascia_shade), uv / TILE_M));
        self.tiled.face(&fascia, -down);
        self.stairwell(run);
        if run.street.is_none() {
            self.guard(run);
        }
    }

    /// The outside of a stair that stands in a hall.
    fn stairwell(&mut self, run: &Run) {
        let low = run.foot();
        // Up to the ceiling, or past a vault.
        let hall = self.plan.hall_under(run);
        let top = low + hall.map_or(run.arrival, |h| h.height);
        let top = if run.street.is_some() {
            top.min(run.top.y)
        } else {
            top
        };
        let back = -(STAIR_WALL_M as f32);
        let wall_t = STAIR_WALL_M as f32;
        let half = run.half + wall_t;
        let l = Light::WALL;
        let tile = [dim(self.look.tile, l * 0.9), dim(self.look.tile, l * 0.85)];
        let p = |u: f32, v: f32| run.at(u, v, 0.0).xz();
        let band = if self.is_paris() {
            tile
        } else {
            [dim(self.look.band, l); 2]
        };
        for (a, b, out) in [
            (p(back, half), p(run.length, half), run.along.perp()),
            (p(back, -half), p(run.length, -half), -run.along.perp()),
            (p(back, -half), p(back, half), -run.along),
        ] {
            for (y0, y1, c) in [
                (low, low + BAND_LOW_M, tile),
                (low + BAND_LOW_M, low + BAND_HIGH_M, band),
                (low + BAND_HIGH_M, top, tile),
            ] {
                self.tiled.band((a, b), (y0, y1), c, 0.0, out);
            }
        }
        // The ends of its walls, either side of the way out.
        for (v0, v1) in [(run.half, half), (-half, -run.half)] {
            let (a, b) = (p(run.length, v0), p(run.length, v1));
            self.tiled.band((a, b), (low, top), tile, 0.0, run.along);
        }
    }

    /// The railing round the opening in the floor a stair goes down through.
    fn guard(&mut self, run: &Run) {
        let half = run.half + STAIR_WALL_M as f32 - 0.08;
        let y = run.top.y;
        let steel = dim(rgb(0x8f9698), Light::WALL);
        let far = run.open + 0.1;
        for (a, b) in [
            ((0.0, half), (far, half)),
            ((far, half), (far, -half)),
            ((far, -half), (0.0, -half)),
        ] {
            let (a, b) = (run.at(a.0, a.1, y), run.at(b.0, b.1, y));
            for h in [0.5, 1.0] {
                self.plain
                    .bar(a + Vec3::Y * h, b + Vec3::Y * h, [0.025; 2], 6, steel);
            }
            let n = (a.distance(b) / 1.3).ceil() as usize;
            for i in 0..=n {
                let p = a.lerp(b, i as f32 / n as f32);
                self.plain.bar(p, p + Vec3::Y, [0.022; 2], 5, steel);
            }
        }
    }

    fn turnstiles(&mut self) {
        let all: Vec<_> = self.plan.turnstiles().collect();
        for (i, &(p, along)) in all.iter().enumerate() {
            let y = -self.station.floor as f32;
            let (body, dir) = (dim(rgb(0xa9b0b2), Light::WALL), up(along, 0.0));
            self.plain.block(
                up(p, y + 0.5),
                dir,
                Vec3::new(0.45, 0.5, 0.12),
                body,
                STANDING,
            );
            // Emit tripod arms only into an interior lane towards a neighbouring cabinet.
            let next_in_row = all.iter().enumerate().any(|(j, &(q, _))| {
                j != i && (q - p).dot(along.perp()) > 0.5 && q.distance(p) < 1.3
            });
            if !next_in_row {
                continue;
            }
            let hub = up(p + along.perp() * 0.13, y + 0.82);
            let out = up(along.perp(), 0.0);
            for k in 0..3 {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 3.0 + 0.4).sin_cos();
                let tip = hub + out * 0.36 + (dir * c + Vec3::Y * s) * 0.2;
                self.plain.bar(hub, tip, [0.02; 2], 5, body);
            }
        }
    }
}

/// Clips a ceiling beam `[p, q]` at height `y` against all stairwells intersecting `y ± 0.5`.
pub(super) fn clip_beam_against_stairs(p: Vec2, q: Vec2, y: f32, runs: &[Run]) -> Vec<[Vec2; 2]> {
    let mut parts = vec![[p, q]];
    let pad = STAIR_WALL_M as f32;
    for run in runs {
        if !(run.foot() < y + 0.5 && run.top.y > y - 0.5) {
            continue;
        }
        let quad = run.plan(-pad, run.length + 0.15, run.half + pad + 0.15);
        parts = parts
            .into_iter()
            .flat_map(|[a, b]| match inside(a, b, &quad) {
                Some((t0, t1)) => [
                    (t0 > 1e-3).then(|| [a, a.lerp(b, t0)]),
                    (t1 < 1.0 - 1e-3).then(|| [a.lerp(b, t1), b]),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>(),
                None => vec![[a, b]],
            })
            .collect();
    }
    parts
}
