//! The first City Hall station, built by hand: its vaults of herringbone tile between ribs of
//! green and cream, the skylights and chandeliers, the domed ticket hall, and the entrances in
//! the park.
//!
//! The shapes, the tiles' colours and patterns, the lettering and where the plaques hang follow
//! the Historic American Engineering Record's photographs of 1978 and others from the Transit
//! Museum's tours. The heights are estimates from them, and the ticket booth, the roofs over the
//! stairs and the hatch are after the first subway's others.
//!
//! Unlike the plain stations' even light, every corner here is lit by the lamps near it
//! ([`Lamps`]), and by what the skylights let in.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use timefly_core::deep_time::CalendarYear;

use bevy_math::{Vec2, Vec3};
use timefly_core::transport::subway::{BED_M, STAIR_HALF_M, STAIR_WALL_M};

use super::interior::{Works, up};
use super::letters::{self, Board};
use super::paint::{ALL, Colour, Paint, STANDING, TILE_M, WEAVE_M, dim, rgb};
use super::{BuiltHall, Era, Plan, Run, Space, TUNNEL_M, Use, street};

/// The top of the tunnel's arch over the platforms (m).
pub(super) const BORE_M: f32 = 3.5;
/// How high (m) over the ticket hall the vault over the stair to the platform reaches.
pub(super) const OVER_STAIR_M: f32 = SPRING_M + 2.0;
/// How high (m) over the street the entrances' roofs begin.
pub(super) const EAVES_M: f32 = 2.45;
/// How high (m) those roofs rise over their eaves, and the tips on them over the street.
const DOME_M: f32 = 1.0;
const FINIAL_M: f32 = 0.35;
pub(super) const RIDGE_M: f32 = EAVES_M + DOME_M + FINIAL_M;

/// Where the platform's vaults spring from the walls, and how much higher their crown is (m).
const SPRING_M: f32 = 1.95;
const RISE_M: f32 = 3.7;
/// How high the arches along the walls rise over the same line, and the one over the way in.
const SIDE_RISE_M: f32 = 2.0;
const DOOR_RISE_M: f32 = 2.45;
/// Half an arch along the wall, as a share of its vault's length.
const SIDE_HALF: f32 = 0.43;
/// The ribs between the vaults: half their width and how far they stand out (m).
const RIB_HALF_M: f32 = 0.38;
const RIB_M: f32 = 0.1;
/// Where the arch over the way in springs (m).
const DOOR_SPRING_M: f32 = 1.75;
/// The vault with the way in, and those with skylights.
const DOOR: usize = 6;
const SKYLIGHTS: [usize; 3] = [4, 6, 8];
/// The angles (degrees round the vault) between which a skylight's three windows lie.
const WINDOWS: [[f32; 2]; 3] = [[44.0, 66.0], [72.0, 108.0], [114.0, 136.0]];

/// The ticket hall's vault: where it springs and how much higher its crown is (m).
const DOME_SPRING_M: f32 = 1.35;
const DOME_RISE_M: f32 = 2.7;
/// The ring in its middle and the skylight inside it (m).
const RING_M: f32 = 1.6;
const OCULUS_M: f32 = 0.95;
/// A passage's arch.
const PASSAGE_R_M: f32 = 1.4;

const CREAM: u32 = 0xf0e0b4;
const GREEN: u32 = 0x2d5c38;
const BROWN: u32 = 0x74482a;
const VAULT: u32 = 0xe2cda0;
const BRICK: u32 = 0xd2ab7c;
const WHITE: u32 = 0xf3eedf;
const MARBLE: u32 = 0xddd5c3;
const CONCRETE: u32 = 0xb8ae9d;
const BLUE: u32 = 0x23497f;
const BRONZE: u32 = 0x6d4b2a;
const BRASS: u32 = 0xa5803c;
const WARM: Colour = [1.0, 0.8, 0.52];
const SKY: Colour = [0.62, 0.84, 1.0];

/// What lights the station.
struct Lamps(Vec<(Vec3, Colour)>);

impl Lamps {
    const AMBIENT: Colour = [0.4, 0.34, 0.26];
    /// The distance (m) at which a lamp gives half its light.
    const HALF_M: f32 = 3.2;

    /// `colour` at `p` on a face towards `n`.
    fn on(&self, p: Vec3, n: Vec3, colour: Colour) -> Colour {
        let mut sum = Self::AMBIENT;
        for (lamp, light) in &self.0 {
            let d = *lamp - p;
            let r2 = d.length_squared();
            let facing = (n.dot(d) / r2.sqrt().max(0.05)).max(0.0) * 0.8 + 0.2;
            let by = facing / (1.0 + r2 / (Self::HALF_M * Self::HALF_M));
            for (s, l) in sum.iter_mut().zip(light) {
                *s += l * by;
            }
        }
        std::array::from_fn(|i| colour[i] * sum[i].min(1.35))
    }
}

/// One vault over the platform, between two ribs.
struct Vault {
    inner: [Vec2; 2],
    outer: [Vec2; 2],
    floor: f32,
    door: bool,
    skylight: bool,
}

/// The vaults over `hall`, from its first end on.
fn vaults(hall: &BuiltHall) -> impl Iterator<Item = Vault> + '_ {
    let [inner, outer] = &hall.walls;
    let lines = inner.windows(2).zip(outer.windows(2));
    lines.enumerate().map(|(i, (a, b))| Vault {
        inner: [a[0], a[1]],
        outer: [b[0], b[1]],
        floor: hall.floor,
        door: i == DOOR,
        skylight: SKYLIGHTS.contains(&i),
    })
}

impl Vault {
    /// The plan at `u` along it and `f` across it, each from 0 to 1, from the track's side out.
    fn plan(&self, u: f32, f: f32) -> Vec2 {
        let [a, b] = [self.inner, self.outer].map(|[p, q]| p.lerp(q, u));
        a.lerp(b, f)
    }

    /// How high over the platform the arch along a wall is at `u`.
    fn side(&self, u: f32, outer: bool) -> f32 {
        let rise = if outer && self.door {
            DOOR_RISE_M
        } else {
            SIDE_RISE_M
        };
        let off = (u - 0.5) / SIDE_HALF;
        SPRING_M + rise * (1.0 - off * off).max(0.0).sqrt()
    }

    /// The angle round the main vault at which that arch's own small vault meets it.
    fn meets(&self, u: f32, outer: bool) -> f32 {
        ((self.side(u, outer) - SPRING_M) / RISE_M).asin()
    }

    /// The main vault at the angle `turn` round it, from the track's side, `in_m` under its face.
    fn main(&self, u: f32, turn: f32, in_m: f32) -> Vec3 {
        let (s, c) = turn.sin_cos();
        let half = self.inner[0].distance(self.outer[0]) / 2.0;
        let f = (1.0 - c * (1.0 - in_m / half)) / 2.0;
        up(self.plan(u, f), self.floor + SPRING_M + (RISE_M - in_m) * s)
    }

    /// The middle of the room under it, that its faces look to.
    fn heart(&self) -> Vec3 {
        up(self.plan(0.5, 0.5), self.floor + SPRING_M)
    }

    fn length(&self) -> f32 {
        self.plan(0.0, 0.5).distance(self.plan(1.0, 0.5))
    }
}

/// An opening with a round head in a wall: how far along the wall its middle is, its radius, and
/// how high over the floor its arch springs.
#[derive(Clone, Copy)]
struct Arch {
    at: f32,
    radius: f32,
    spring: f32,
}

impl Arch {
    /// How high the opening is `d` along the wall.
    fn head(&self, d: f32) -> Option<f32> {
        let off = (d - self.at) / self.radius;
        (off.abs() < 1.0).then(|| self.spring + self.radius * (1.0 - off * off).sqrt())
    }
}

/// An upright plane of a room: from `a` to `b` on the floor, seen from the side `inward`.
#[derive(Clone, Copy)]
struct Plane {
    a: Vec2,
    b: Vec2,
    floor: f32,
    inward: Vec2,
}

impl Plane {
    fn at(&self, d: f32, y: f32, out: f32) -> Vec3 {
        let p = self.a + (self.b - self.a).normalize() * d + self.inward * out;
        up(p, self.floor + y)
    }

    /// A sign on it, `d` along it and `y` up.
    fn board(&self, d: f32, y: f32, out: f32) -> Board {
        let facing = up(self.inward, 0.0);
        Board {
            centre: self.at(d, y, out),
            along: Vec3::Y.cross(facing),
            out: facing,
        }
    }
}

/// What a wall is faced with: its colour, and its bricks' length and two courses' height (m).
#[derive(Clone, Copy)]
struct Facing(u32, Option<[f32; 2]>);

const ROMAN: Option<[f32; 2]> = Some([0.3, 0.1]);
const TILES: Option<[f32; 2]> = Some([TILE_M, TILE_M]);

/// The station's inside, with what the plain stations' [`Works`] draw of it as well.
pub(super) fn build(w: &mut Works) {
    let plan = w.plan;
    let hall = &plan.halls[0];
    let hung = lamps(plan, w.era);
    let mut on = Hand {
        w,
        lamps: hung,
        woven: Paint::default(),
    };
    let all: Vec<Vault> = vaults(hall).collect();
    for (i, vault) in all.iter().enumerate() {
        on.web(vault, i);
        on.sides(vault, i);
        on.platform(vault, hall);
        on.chandelier(vault);
    }
    let n = all.len();
    for (vault, u) in all.iter().map(|v| (v, 0.0)).chain([(&all[n - 1], 1.0)]) {
        on.rib(vault, u);
    }
    on.end(&all[0], 0.0);
    on.end(&all[n - 1], 1.0);
    let flight = plan.runs.iter().find(|r| r.vaulted).expect("a way down");
    on.flight(flight);
    let room = plan.spaces.iter().find(|s| s.kind == Use::Chamber);
    on.tickets(&Dome::of(room.expect("a ticket hall"), flight));
    let woven = on.woven;
    w.woven = woven;
}

/// Where the lamps hang: a chandelier under every vault, a ring of bulbs in the ticket hall, and
/// what the sky gives through each skylight.
fn lamps(plan: &Plan, era: Era) -> Lamps {
    let mut all = Vec::new();
    let sky = dim(SKY, daylight(era) * 0.75);
    for v in vaults(&plan.halls[0]) {
        all.push((chandelier(&v), dim(WARM, 0.8)));
        if v.skylight {
            all.push((v.main(0.5, FRAC_PI_2, 0.6), sky));
        }
    }
    for s in plan.spaces.iter().filter(|s| s.kind == Use::Chamber) {
        let middle = super::mean(&s.corners);
        let y = s.floor + DOME_SPRING_M + DOME_RISE_M;
        all.push((up(middle, y - 0.7), dim(WARM, 1.1)));
        all.push((up(middle, y - 0.6), dim(sky, 0.7)));
        for c in s.corners {
            all.push((up(middle.lerp(c, 0.6), s.floor + 2.9), dim(WARM, 0.35)));
        }
    }
    Lamps(all)
}

/// How much the skylights let in: they were tarred over in the Second World War, and since then
/// part of the tar has come off.
fn daylight(era: Era) -> f32 {
    if era.year < CalendarYear(1942) {
        1.0
    } else {
        0.62
    }
}

fn chandelier(v: &Vault) -> Vec3 {
    up(v.plan(0.5, 0.5), v.floor + 4.25)
}

/// The ticket hall: a square under four vaults that lean on a ring.
struct Dome {
    centre: Vec2,
    /// The unit directions out from the platform and to the left of that.
    out: Vec2,
    left: Vec2,
    half: f32,
    floor: f32,
}

impl Dome {
    fn of(space: &Space, flight: &Run) -> Self {
        let out = -flight.along;
        Self {
            centre: super::mean(&space.corners),
            out,
            left: out.perp(),
            half: space.corners[0].distance(space.corners[1]) / 2.0,
            floor: space.floor,
        }
    }

    /// The height over its floor of the vault that leans on a wall, `off` from its middle line.
    fn height(&self, off: f32) -> f32 {
        let t = off / self.half;
        DOME_SPRING_M + DOME_RISE_M * (1.0 - t * t).max(0.0).sqrt()
    }

    /// The four walls, each by the direction out through it.
    fn ways(&self) -> [Vec2; 4] {
        [-self.out, self.left, self.out, -self.left]
    }

    /// The vault towards `way`: `far` that way and `off` to its left.
    fn point(&self, way: Vec2, far: f32, off: f32) -> Vec3 {
        let p = self.centre + way * far + way.perp() * off;
        up(p, self.floor + self.height(off))
    }

    /// The offsets between which its vaults are drawn flat.
    fn offs(&self, n: usize) -> impl Iterator<Item = [f32; 2]> + '_ {
        let at = move |i: usize| ((i as f32 / n as f32 - 0.5) * PI).sin() * self.half;
        (0..n).map(move |i| [at(i), at(i + 1)])
    }
}

/// The vaults as the fly meets them: their under sides in triangles, in the plan's metres, and
/// how thick each is.
pub(super) fn shells(plan: &Plan) -> impl Iterator<Item = ([Vec3; 3], f32)> {
    const THICK_M: f32 = 0.8;
    let mut quads: Vec<([Vec3; 4], f32)> = Vec::new();
    let hall = &plan.halls[0];
    let all: Vec<Vault> = vaults(hall).collect();
    for v in &all {
        let turns: Vec<f32> = (0..=8).map(|i| i as f32 / 8.0 * PI).collect();
        let at = |u: f32, turn: f32| {
            let p = v.main(u, turn, 0.0);
            p.with_y(p.y.max(v.floor + v.side(u, turn > FRAC_PI_2)))
        };
        for us in [0.0, 0.2, 0.5, 0.8, 1.0].windows(2) {
            for t in turns.windows(2) {
                let c = [(us[0], t[0]), (us[1], t[0]), (us[1], t[1]), (us[0], t[1])];
                quads.push((c.map(|(u, t)| at(u, t)), THICK_M));
            }
        }
    }
    // The end walls over the tunnels' mouths.
    for (v, u) in [(&all[0], 0.0), (&all[all.len() - 1], 1.0)] {
        let out = (v.plan(u, 0.5) - v.plan(1.0 - u, 0.5)).normalize();
        let [p, q] = [0.0, 1.0].map(|f| v.plan(u, f));
        let c = [p, q, q + out, p + out].map(|p| up(p, v.floor + BORE_M));
        quads.push((c, SPRING_M + RISE_M - BORE_M + 0.1));
    }
    for run in plan.runs.iter().filter(|r| r.vaulted) {
        for t in arc(6).collect::<Vec<_>>().windows(2) {
            let c = [
                (0.0, t[0]),
                (run.length, t[0]),
                (run.length, t[1]),
                (0.0, t[1]),
            ];
            quads.push((c.map(|(u, t)| over_flight(run, u, t)), THICK_M));
        }
        for space in plan.spaces.iter().filter(|s| s.kind == Use::Chamber) {
            let dome = Dome::of(space, run);
            for way in dome.ways() {
                for [a, b] in dome.offs(6) {
                    let c = [(a.abs(), a), (dome.half, a), (dome.half, b), (b.abs(), b)];
                    quads.push((c.map(|(far, off)| dome.point(way, far, off)), THICK_M));
                }
            }
        }
    }
    quads
        .into_iter()
        .flat_map(|([a, b, c, d], thick)| [([a, b, c], thick), ([a, c, d], thick)])
        // Where two corners fall together there is nothing to meet.
        .filter(|([a, b, c], _)| (*b - *a).cross(*c - *a).y.abs() > 1e-3)
}

/// The angles of `n` steps round half a circle.
fn arc(n: usize) -> impl Iterator<Item = f32> {
    (0..=n).map(move |i| i as f32 / n as f32 * PI)
}

/// The vault over the stair to the platform, `u` along the stair and at the angle `turn`.
fn over_flight(run: &Run, u: f32, turn: f32) -> Vec3 {
    let (s, c) = turn.sin_cos();
    run.at(
        u,
        -c * run.half,
        run.floor(u) + DOOR_SPRING_M + run.half * s,
    )
}

/// The one who builds it.
struct Hand<'a, 'b> {
    w: &'a mut Works<'b>,
    lamps: Lamps,
    /// The herringbone of the vaults.
    woven: Paint,
}

fn lit(paint: &mut Paint, lamps: &Lamps, pts: &[(Vec3, Vec2)], colour: Colour, towards: Vec3) {
    let n = towards.normalize_or(Vec3::Y);
    let corners: Vec<_> = pts
        .iter()
        .map(|&(p, uv)| (p, lamps.on(p, n, colour), uv))
        .collect();
    paint.face(&corners, towards);
}

impl Hand<'_, '_> {
    fn plain(&mut self, corners: [Vec3; 4], colour: u32, towards: Vec3) {
        let pts = corners.map(|p| (p, Vec2::ZERO));
        lit(&mut self.w.plain, &self.lamps, &pts, rgb(colour), towards);
    }

    /// A solid lit as a whole.
    fn block(&mut self, centre: Vec3, along: Vec3, half: Vec3, colour: u32) {
        let c = self
            .lamps
            .on(centre + Vec3::Y * half.y, Vec3::Y, rgb(colour));
        self.w.plain.block(centre, along, half, c, STANDING);
    }

    /// The faces of a vault: the small vaults behind the arches along the walls, and the main
    /// one between them, with a skylight's windows left out of it and glazed.
    fn web(&mut self, v: &Vault, index: usize) {
        let mut us = vec![0.0];
        us.extend((0..=12).map(|i| 0.5 + SIDE_HALF * ((i as f32 / 12.0 - 0.5) * PI).sin()));
        us.push(1.0);
        let heart = v.heart();
        let half = v.inner[0].distance(v.outer[0]) / 2.0;
        let round = (half + RISE_M) / 2.0;
        // Laid at half a right angle, so that the zigzags run along the vault.
        let weave = |u: f32, across: f32| {
            let along = (index as f32 + u) * v.length();
            Vec2::new(along + across, along - across) * std::f32::consts::FRAC_1_SQRT_2 / WEAVE_M
        };
        for pair in us.windows(2) {
            for outer in [false, true] {
                let wall = if outer { 1.0 } else { 0.0 };
                let point = |u: f32, at_wall: bool| {
                    let turn = v.meets(u, outer);
                    let f = if at_wall {
                        0.0
                    } else {
                        (1.0 - turn.cos()) / 2.0
                    };
                    let f = if outer { 1.0 - f } else { f };
                    let p = up(v.plan(u, f), v.floor + v.side(u, outer));
                    (p, weave(u, (f - wall) * half * 2.0))
                };
                let c = [
                    point(pair[0], true),
                    point(pair[1], true),
                    point(pair[1], false),
                    point(pair[0], false),
                ];
                if c[0].0.distance(c[3].0) + c[1].0.distance(c[2].0) < 1e-3 {
                    continue;
                }
                let middle = (c[0].0 + c[1].0) / 2.0;
                let down = Vec3::NEG_Y + (heart - middle).normalize() * 0.6;
                lit(&mut self.woven, &self.lamps, &c, rgb(VAULT), down);
            }
            let breaks = |u: f32| {
                let mut b = vec![v.meets(u, false)];
                b.extend(WINDOWS.iter().flatten().map(|d| d.to_radians()));
                b.push(PI - v.meets(u, true));
                b
            };
            let clear = v.skylight && pair[0] > 0.01 && pair[1] < 0.99;
            let (b0, b1) = (breaks(pair[0]), breaks(pair[1]));
            for k in 1..b0.len() {
                if clear && k % 2 == 0 {
                    continue;
                }
                // As many beside each other, or the tiles would part between them.
                let ends = k == 1 || k == b0.len() - 1;
                let steps = if ends {
                    6
                } else {
                    ((b0[k] - b0[k - 1]) / 0.13).ceil().max(1.0) as usize
                };
                for s in 0..steps {
                    let turn = |b: &[f32], s: usize| {
                        b[k - 1] + (b[k] - b[k - 1]) * s as f32 / steps as f32
                    };
                    let c = [
                        (pair[0], turn(&b0, s)),
                        (pair[1], turn(&b1, s)),
                        (pair[1], turn(&b1, s + 1)),
                        (pair[0], turn(&b0, s + 1)),
                    ]
                    .map(|(u, t)| (v.main(u, t, 0.0), weave(u, t * round)));
                    let towards = heart - c[0].0;
                    lit(&mut self.woven, &self.lamps, &c, rgb(VAULT), towards);
                }
            }
        }
        if v.skylight {
            for window in WINDOWS {
                self.window(v, window.map(f32::to_radians));
            }
        }
    }

    /// A skylight's window between two angles round the vault: panes of glass in lead, with a
    /// flower of eight petals in a circle.
    fn window(&mut self, v: &Vault, [from, to]: [f32; 2]) {
        const DOWN: usize = 6;
        const ALONG: usize = 8;
        let [first, last] = [0.5 - SIDE_HALF, 0.5 + SIDE_HALF];
        let at = |x: f32, y: f32, in_m: f32| {
            v.main(first + (last - first) * x, from + (to - from) * y, in_m)
        };
        let heart = v.heart();
        let bright = dim(SKY, daylight(self.w.era) * 1.15);
        for i in 0..ALONG {
            for j in 0..DOWN {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                    .map(|(i, j)| at(i as f32 / ALONG as f32, j as f32 / DOWN as f32, -0.02));
                // The old panes differ a little.
                let shade = 0.88 + 0.12 * ((i * 7 + j * 5 + i * j) % 5) as f32 / 4.0;
                self.w.glow.quad(c, dim(bright, shade), heart - c[0]);
            }
        }
        let lead = dim(rgb(0x3b3328), 0.8);
        let mut line = |a: Vec2, b: Vec2, r: f32| {
            let [p, q] = [a, b].map(|p| at(p.x, p.y, 0.015));
            self.w.plain.bar(p, q, [r, r], 3, lead);
        };
        for i in 0..=ALONG {
            let x = i as f32 / ALONG as f32;
            for j in 0..DOWN {
                let y = [j, j + 1].map(|j| j as f32 / DOWN as f32);
                line(Vec2::new(x, y[0]), Vec2::new(x, y[1]), 0.012);
            }
        }
        for j in 0..=DOWN {
            let y = j as f32 / DOWN as f32;
            line(Vec2::new(0.0, y), Vec2::new(1.0, y), 0.012);
        }
        // The flower, round in metres whatever the window's sides.
        let size = Vec2::new((last - first) * v.length(), (to - from) * RISE_M);
        let r = size.min_element() * 0.46;
        let round =
            |radius: f32, turn: f32| Vec2::splat(0.5) + Vec2::from_angle(turn) * radius / size;
        for i in 0..24 {
            let [a, b] = [i, i + 1].map(|i| i as f32 / 24.0 * TAU);
            line(round(r, a), round(r, b), 0.018);
            line(round(r * 0.16, a), round(r * 0.16, b), 0.02);
        }
        for petal in 0..8 {
            let axis = petal as f32 / 8.0 * TAU;
            for side in [-1.0, 1.0] {
                for k in 0..5 {
                    let [a, b] = [k, k + 1].map(|k| {
                        let t = k as f32 / 5.0;
                        round(r * (0.16 + 0.84 * t), axis + side * 0.34 * (t * PI).sin())
                    });
                    line(a, b, 0.014);
                }
            }
        }
    }

    /// The arch between two vaults, or against an end wall: blocks of glazed tile, cream beside
    /// green.
    fn rib(&mut self, v: &Vault, u: f32) {
        let half = v.inner[0].distance(v.outer[0]) / 2.0;
        let along = up(v.plan(1.0, 0.5) - v.plan(0.0, 0.5), 0.0).normalize();
        let heart = up(v.plan(u, 0.5), v.floor + SPRING_M);
        let path = |t: f32| {
            let p = v.main(u, t * PI, RIB_M);
            debug_assert!(half > RIB_M);
            (p, (heart - p).normalize())
        };
        self.quoins(path, along, RIB_HALF_M, 32);
    }

    /// A band of glazed blocks along `path`, which gives its middle and the way it faces, `half`
    /// wide to either side of it along `side`.
    fn quoins(&mut self, path: impl Fn(f32) -> (Vec3, Vec3), side: Vec3, half: f32, blocks: usize) {
        const GAP: f32 = 0.05;
        for k in 0..blocks {
            let t = |x: f32| (k as f32 + x) / blocks as f32;
            let (whole, near, far) = (
                [path(t(0.0)), path(t(1.0))],
                path(t(GAP)),
                path(t(1.0 - GAP)),
            );
            let facing = (near.1 + far.1) / 2.0;
            // The joints, just behind the blocks.
            let joint = whole.map(|(p, n)| p - n * 0.008);
            let s = side * half;
            self.plain(
                [joint[0] - s, joint[1] - s, joint[1] + s, joint[0] + s],
                0x5a4c38,
                facing,
            );
            let odd = k % 2 == 1;
            for (a, b, middle) in [
                (-1.0, -0.42, false),
                (-0.42, 0.42, true),
                (0.42, 1.0, false),
            ] {
                let colour = if odd == middle { GREEN } else { CREAM };
                let [a, b] = [a + 0.03, b - 0.03].map(|x| side * (half * x));
                self.plain(
                    [near.0 + a, far.0 + a, far.0 + b, near.0 + b],
                    colour,
                    facing,
                );
            }
            for way in [-1.0, 1.0] {
                let [p, q] = whole.map(|(p, _)| p + s * way);
                let [m, n] = whole.map(|(_, n)| n * (RIB_M + 0.06));
                let colour = if odd { GREEN } else { CREAM };
                self.plain([p, q, q - n, p - m], colour, side * way);
            }
        }
    }

    /// The walls either side of a vault, up to their arches.
    fn sides(&mut self, v: &Vault, index: usize) {
        let bed = -(BED_M as f32);
        for outer in [false, true] {
            let [a, b] = if outer { v.outer } else { v.inner };
            let inward = (v.plan(0.5, 0.5) - (a + b) / 2.0).normalize();
            let wall = Plane {
                a,
                b,
                floor: v.floor,
                inward,
            };
            let length = a.distance(b);
            let door = (outer && v.door).then_some(Arch {
                at: length / 2.0,
                radius: 2.0,
                spring: DOOR_SPRING_M,
            });
            let courses = [
                (bed, 0.0, Facing(0x6b6459, None)),
                (0.0, 1.8, Facing(BRICK, ROMAN)),
                (1.8, SPRING_M, Facing(MARBLE, None)),
                (SPRING_M, 9.0, Facing(0xdcb98c, ROMAN)),
            ];
            let from = usize::from(outer);
            let top = |d: f32| v.side(d / length, outer);
            self.wall(&wall, length, &courses[from..], top, door);
            let rise = v.side(0.5, outer) - SPRING_M;
            let arch = [SIDE_HALF * length, rise];
            self.ring(
                &wall,
                [length / 2.0, SPRING_M],
                arch,
                0.17,
                [GREEN, BROWN],
                22,
            );
            if let Some(door) = door {
                self.way_in(&wall, door);
            } else if outer && (index == 2 || index == 9) {
                tablet(
                    &mut self.w.plain,
                    &self.lamps,
                    &wall.board(length / 2.0, 2.75, 0.02),
                );
            } else if !outer && index.abs_diff(DOOR) <= 1 && self.has_plaques() {
                self.plaque(&wall, length / 2.0);
            }
        }
    }

    /// The bronze plaques went to Brooklyn Bridge station by 1962 and came back in 1996.
    fn has_plaques(&self) -> bool {
        let year = self.w.era.year;
        !(CalendarYear(1962)..CalendarYear(1996)).contains(&year)
    }

    /// A wall of `courses` (each from and to a height, and its facing), up to `top(d)` along it
    /// and open under `door`.
    fn wall(
        &mut self,
        on: &Plane,
        length: f32,
        courses: &[(f32, f32, Facing)],
        top: impl Fn(f32) -> f32,
        door: Option<Arch>,
    ) {
        let mut cuts: Vec<f32> = (0..=24)
            .map(|i| (0.5 + 0.5 * ((i as f32 / 24.0 - 0.5) * PI).sin()) * length)
            .collect();
        if let Some(door) = door {
            cuts.extend(arc(18).map(|t| door.at - door.radius * t.cos()));
            cuts.sort_by(f32::total_cmp);
        }
        let facing = up(on.inward, 0.0);
        for pair in cuts.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            if b - a < 1e-3 {
                continue;
            }
            let open = |d: f32| door.and_then(|o| o.head(d));
            let through = open((a + b) / 2.0).is_some();
            for &(low, high, Facing(colour, bricks)) in courses {
                let part = |d: f32| {
                    let under = if through {
                        open(d).unwrap_or(door.map_or(0.0, |o| o.spring))
                    } else {
                        f32::NEG_INFINITY
                    };
                    let high = high.min(top(d));
                    (low.max(under).min(high), high)
                };
                let ((l0, h0), (l1, h1)) = (part(a), part(b));
                if (h0 - l0) + (h1 - l1) < 1e-3 {
                    continue;
                }
                let [w, h] = bricks.unwrap_or([1.0; 2]);
                let c = [(a, l0), (b, l1), (b, h1), (a, h0)]
                    .map(|(d, y)| (on.at(d, y, 0.0), Vec2::new(d / w, -y / h)));
                let paint = if bricks.is_some() {
                    &mut self.w.tiled
                } else {
                    &mut self.w.plain
                };
                lit(paint, &self.lamps, &c, rgb(colour), facing);
            }
        }
    }

    /// A ring of blocks `wide` inside the arch round `middle` (along the wall and up) with the
    /// half axes `radii`.
    fn ring(
        &mut self,
        on: &Plane,
        middle: [f32; 2],
        radii: [f32; 2],
        wide: f32,
        colours: [u32; 2],
        blocks: usize,
    ) {
        let at = |t: f32, less: f32| {
            let (s, c) = t.sin_cos();
            on.at(
                middle[0] - (radii[0] - less) * c,
                middle[1] + (radii[1] - less) * s,
                0.015,
            )
        };
        let facing = up(on.inward, 0.0);
        for k in 0..blocks {
            let [a, b] = [0.04, 0.96].map(|x| (k as f32 + x) / blocks as f32 * PI);
            self.plain(
                [at(a, 0.0), at(b, 0.0), at(b, wide), at(a, wide)],
                colours[k % 2],
                facing,
            );
        }
    }

    /// The arch over the way in, with the station's name round it.
    fn way_in(&mut self, wall: &Plane, door: Arch) {
        const WIDE_M: f32 = 0.42;
        let r = door.radius + WIDE_M;
        self.ring(
            wall,
            [door.at, door.spring],
            [r, r],
            WIDE_M,
            [GREEN, CREAM],
            34,
        );
        for (d, tall) in [
            (door.at - r, door.spring),
            (door.at + door.radius, door.spring),
        ] {
            for k in 0..9 {
                let [a, b] = [0.03, 0.97].map(|x| (k as f32 + x) / 9.0 * tall);
                let c = [(d, a), (d + WIDE_M, a), (d + WIDE_M, b), (d, b)]
                    .map(|(d, y)| wall.at(d, y, 0.015));
                let colour = if k % 2 == 0 { GREEN } else { CREAM };
                self.plain(c, colour, up(wall.inward, 0.0));
            }
        }
        // The tablet, bent round the arch, and its letters.
        let middle = wall.board(door.at, door.spring, 0.03);
        let on_arch = |turn: f32, radius: f32, out: f32| {
            middle.at(Vec2::new(turn.sin(), turn.cos()) * radius, out)
        };
        const REACH: f32 = 0.62;
        let r = door.radius + WIDE_M / 2.0;
        for k in 0..16 {
            let [a, b] = [k, k + 1].map(|k| (k as f32 / 8.0 - 1.0) * REACH);
            for (half, out, colour) in [(0.2, 0.0, BLUE), (0.165, 0.008, 0xf1e8d2)] {
                self.plain(
                    [
                        on_arch(a, r - half, out),
                        on_arch(b, r - half, out),
                        on_arch(b, r + half, out),
                        on_arch(a, r + half, out),
                    ],
                    colour,
                    middle.out,
                );
            }
        }
        let height = 0.24;
        let text = "CITY HALL";
        let pitch = (letters::width("AA", height) - letters::width("A", height)) * 1.35;
        for (i, c) in text.chars().enumerate() {
            let turn = (i as f32 - (text.len() - 1) as f32 / 2.0) * pitch / r;
            let centre = on_arch(turn, r, 0.014);
            let board = Board {
                centre,
                along: middle.along * turn.cos() - Vec3::Y * turn.sin(),
                out: middle.out,
            };
            let ink = self.lamps.on(centre, middle.out, rgb(BLUE));
            let letter = c.to_string();
            board.write(&mut self.w.plain, &letter, Vec2::ZERO, height, 0.0, ink);
        }
    }

    /// A bronze plaque with a round head, in the arch over the track.
    fn plaque(&mut self, wall: &Plane, d: f32) {
        let (r, low) = (1.42, SPRING_M + 0.06);
        let facing = up(wall.inward, 0.0);
        let turns: Vec<f32> = arc(18).collect();
        for (less, out, shade) in [(0.0, 0.03, 0.75), (0.07, 0.045, 1.0)] {
            let bronze = dim(rgb(BRONZE), shade);
            let rim: Vec<_> = turns
                .iter()
                .map(|t| {
                    let p = wall.at(d - (r - less) * t.cos(), low + (r - less) * t.sin(), out);
                    (p, Vec2::ZERO)
                })
                .collect();
            lit(&mut self.w.plain, &self.lamps, &rim, bronze, facing);
        }
        // Its lines of names, and a wreath over them.
        let board = wall.board(d, low, 0.05);
        let raised = self.lamps.on(board.centre, facing, rgb(0xb08a55));
        for (y, half) in [
            (0.12, 1.0),
            (0.2, 1.0),
            (0.28, 1.0),
            (0.42, 0.9),
            (0.54, 0.8),
            (0.64, 0.6),
        ] {
            for side in [-0.5, 0.5] {
                board.panel(
                    &mut self.w.plain,
                    Vec2::new(side * half, y),
                    Vec2::new(half * 0.45, 0.018),
                    0.0,
                    raised,
                );
            }
        }
        for i in 0..12 {
            let at = Vec2::new(0.0, 0.98) + Vec2::from_angle(i as f32 / 12.0 * TAU) * 0.2;
            board.panel(&mut self.w.plain, at, Vec2::splat(0.045), 0.0, raised);
        }
    }

    /// The platform under a vault.
    fn platform(&mut self, v: &Vault, hall: &BuiltHall) {
        const N: usize = 6;
        let [edge, _] = &hall.platforms[0];
        let i = (0..edge.len() - 1)
            .min_by(|&i, &j| {
                let off = |i: usize| edge[i].distance(v.inner[0]);
                off(i).total_cmp(&off(j))
            })
            .expect("a platform");
        let at = |x: usize, y: usize| {
            let (x, y) = (x as f32 / N as f32, y as f32 / N as f32);
            let a = edge[i].lerp(edge[i + 1], x);
            a.lerp(v.outer[0].lerp(v.outer[1], x), y)
        };
        for x in 0..N {
            for y in 0..N {
                let c = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)]
                    .map(|(x, y)| up(at(x, y), v.floor));
                self.plain(c, CONCRETE, Vec3::Y);
            }
        }
        let (a, b) = (edge[i], edge[i + 1]);
        let back = (v.outer[0] - a).normalize();
        let lip = [a, b, b + back * 0.3, a + back * 0.3].map(|p| up(p, v.floor + 0.006));
        self.plain(lip, 0xd6cbb4, Vec3::Y);
        let low = v.floor - BED_M as f32;
        self.plain(
            [up(a, low), up(b, low), up(b, v.floor), up(a, v.floor)],
            0x7b7263,
            -up(back, 0.0),
        );
    }

    /// Brass arms with a bulb on each: five near the skylights, four elsewhere.
    fn chandelier(&mut self, v: &Vault) {
        let hub = chandelier(v);
        let brass = rgb(BRASS);
        let crown = v.floor + SPRING_M + RISE_M;
        let paint = &mut self.w.plain;
        paint.bar(hub.with_y(crown), hub, [0.025, 0.025], 6, brass);
        paint.bar(
            hub.with_y(crown),
            hub.with_y(crown - 0.08),
            [0.14, 0.05],
            10,
            brass,
        );
        paint.ball(hub, 0.1, brass, dim(brass, 0.8));
        paint.bar(hub, hub - Vec3::Y * 0.2, [0.06, 0.02], 8, brass);
        let arms = if v.skylight { 5 } else { 4 };
        for i in 0..arms {
            let way = Vec2::from_angle(i as f32 / arms as f32 * TAU + 0.4);
            let bend = hub + up(way * 0.32, 0.1);
            let tip = hub + up(way * 0.55, 0.0);
            paint.bar(hub, bend, [0.02; 2], 5, brass);
            paint.bar(bend, tip, [0.02; 2], 5, brass);
            paint.bar(tip, tip - Vec3::Y * 0.09, [0.05, 0.035], 8, brass);
            bulb(&mut self.w.glow, tip - Vec3::Y * 0.15, 0.075);
        }
    }

    /// The wall across an end of the platform, with the tunnel's mouth in it, and the tunnel.
    fn end(&mut self, v: &Vault, u: f32) {
        let (a, b) = (v.plan(u, 0.0), v.plan(u, 1.0));
        let inward = (v.plan(0.5, 0.5) - v.plan(u, 0.5)).normalize();
        let on = Plane {
            a,
            b,
            floor: v.floor,
            inward,
        };
        let length = a.distance(b);
        let track = &self.w.plan.halls[0].tracks[0];
        let line = if u == 0.0 {
            track[0]
        } else {
            track[track.len() - 1]
        };
        let mouth = Arch {
            at: line.distance(a),
            radius: line.distance(a) - 0.04,
            spring: BORE_M - (line.distance(a) - 0.04),
        };
        let courses = [
            (0.0, 1.8, Facing(BRICK, ROMAN)),
            (1.8, SPRING_M, Facing(MARBLE, None)),
            (SPRING_M, 9.0, Facing(WHITE, TILES)),
        ];
        let top = |d: f32| {
            let off = 2.0 * d / length - 1.0;
            SPRING_M + RISE_M * (1.0 - off * off).max(0.0).sqrt()
        };
        self.wall(&on, length, &courses, top, Some(mouth));
        let r = mouth.radius + 0.2;
        self.ring(
            &on,
            [mouth.at, mouth.spring],
            [r, r],
            0.2,
            [GREEN, GREEN],
            24,
        );
        // The bore, a little lit at its mouth.
        let away = up(-inward, 0.0);
        let bed = v.floor - BED_M as f32;
        let mut rim: Vec<Vec3> = vec![on.at(mouth.at - mouth.radius, 0.0, 0.0).with_y(bed)];
        rim.extend(arc(12).map(|t| {
            let (s, c) = t.sin_cos();
            on.at(
                mouth.at - mouth.radius * c,
                mouth.spring + mouth.radius * s,
                0.0,
            )
        }));
        rim.push(on.at(mouth.at + mouth.radius, 0.0, 0.0).with_y(bed));
        let heart = on.at(mouth.at, 1.0, 0.0);
        let far = TUNNEL_M as f32;
        let shade = |x: f32| dim(rgb(0x5b5348), 0.4 * (-x / 4.0).exp() + 0.03);
        for p in rim.windows(2) {
            for x in [0.0, 1.5, 4.0, far].windows(2) {
                let c = [(p[0], x[0]), (p[1], x[0]), (p[1], x[1]), (p[0], x[1])]
                    .map(|(p, x)| (p + away * x, shade(x), Vec2::ZERO));
                self.w.plain.face(&c, heart - p[0]);
            }
        }
        let back: Vec<_> = rim
            .iter()
            .map(|p| (*p + away * far, shade(far), Vec2::ZERO))
            .collect();
        self.w.plain.face(&back, -away);
    }

    /// The wide stair from the platform up to the tickets, under a vault that climbs with it.
    fn flight(&mut self, run: &Run) {
        const RISER_M: f32 = 0.175;
        let steps = (run.drop / RISER_M).round();
        let (rise, tread) = (run.drop / steps, run.length / steps);
        let half = run.half;
        let down = up(run.along, 0.0);
        for i in 0..steps as usize {
            let (u, y) = (i as f32 * tread, run.top.y - i as f32 * rise);
            for (v0, v1) in [(-half, 0.0), (0.0, half)] {
                let riser = [(v0, y), (v1, y), (v1, y - rise), (v0, y - rise)];
                self.plain(riser.map(|(v, y)| run.at(u, v, y)), 0x8d8371, down);
                let step = [(u, v0), (u + tread, v0), (u + tread, v1), (u, v1)];
                self.plain(step.map(|(u, v)| run.at(u, v, y - rise)), CONCRETE, Vec3::Y);
            }
        }
        for v in [-half, half] {
            let inward = up(-run.along.perp() * v.signum(), 0.0);
            for k in 0..4 {
                let [a, b] = [k, k + 1].map(|k| k as f32 / 4.0 * run.length);
                let point = |u: f32, over: f32| {
                    let y = run.floor(u) + over;
                    (run.at(u, v, y), Vec2::new(u, -y) / TILE_M)
                };
                let c = [
                    point(a, -0.2),
                    point(b, -0.2),
                    point(b, DOOR_SPRING_M),
                    point(a, DOOR_SPRING_M),
                ];
                lit(&mut self.w.tiled, &self.lamps, &c, rgb(WHITE), inward);
            }
            let rail = v - 0.08 * v.signum();
            self.w.plain.bar(
                run.at(0.0, rail, run.top.y + 0.9),
                run.at(run.length, rail, run.foot() + 0.9),
                [0.025; 2],
                6,
                dim(rgb(BRASS), 0.9),
            );
        }
        let turns: Vec<f32> = arc(16).collect();
        for (k, t) in turns.windows(2).enumerate() {
            for j in 0..4 {
                let [a, b] = [j, j + 1].map(|j| j as f32 / 4.0 * run.length);
                let c = [(a, t[0]), (b, t[0]), (b, t[1]), (a, t[1])].map(|(u, t)| {
                    let uv = Vec2::new(u + t * half, u - t * half);
                    (
                        over_flight(run, u, t),
                        uv * std::f32::consts::FRAC_1_SQRT_2 / WEAVE_M,
                    )
                });
                let u = (a + b) / 2.0;
                let heart = run.at(u, 0.0, run.floor(u) + DOOR_SPRING_M);
                let towards = heart - (c[0].0 + c[2].0) / 2.0;
                let colour = if k % 15 == 0 { GREEN } else { VAULT };
                lit(&mut self.woven, &self.lamps, &c, rgb(colour), towards);
            }
        }
    }

    /// The ticket hall.
    fn tickets(&mut self, dome: &Dome) {
        const N: usize = 8;
        let at = |x: usize, y: usize| {
            let [x, y] = [x, y].map(|i| (i as f32 / N as f32 * 2.0 - 1.0) * dome.half);
            up(dome.centre + dome.out * x + dome.left * y, dome.floor)
        };
        for x in 0..N {
            for y in 0..N {
                let c = [at(x, y), at(x + 1, y), at(x + 1, y + 1), at(x, y + 1)];
                self.plain(c, CONCRETE, Vec3::Y);
            }
        }
        let crown = up(dome.centre, dome.floor + DOME_SPRING_M);
        for way in dome.ways() {
            for [a, b] in dome.offs(16) {
                for k in 0..3 {
                    let far =
                        |off: f32, k: usize| off.abs() + (dome.half - off.abs()) * k as f32 / 3.0;
                    let c = [
                        (far(a, k), a),
                        (far(a, k + 1), a),
                        (far(b, k + 1), b),
                        (far(b, k), b),
                    ]
                    .map(|(far, off)| {
                        let round = (off / dome.half).asin() * dome.half;
                        let uv = Vec2::new(far + round, far - round);
                        let uv = uv * std::f32::consts::FRAC_1_SQRT_2 / WEAVE_M;
                        (dome.point(way, far, off), uv)
                    });
                    let towards = crown - (c[0].0 + c[2].0) / 2.0;
                    lit(&mut self.woven, &self.lamps, &c, rgb(VAULT), towards);
                }
            }
            self.tickets_wall(dome, way);
        }
        self.dome_ribs(dome);
        self.oculus(dome);
        if let Some((at, along, half)) = booth(self.w.plan) {
            self.booth(up(at, dome.floor), up(along, 0.0), half);
        }
    }

    fn tickets_wall(&mut self, dome: &Dome, way: Vec2) {
        let side = way.perp() * dome.half;
        let middle = dome.centre + way * dome.half;
        let on = Plane {
            a: middle - side,
            b: middle + side,
            floor: dome.floor,
            inward: -way,
        };
        let length = dome.half * 2.0;
        let to_platform = way == -dome.out;
        let back = way == dome.out;
        let beyond = middle + way * 0.5;
        let open = self.w.plan.spaces.iter().any(|s| {
            s.kind == Use::Passage
                && super::inside(beyond, beyond + Vec2::splat(1e-3), &s.corners).is_some()
        });
        let arch = |radius: f32, spring: f32| Arch {
            at: dome.half,
            radius,
            spring,
        };
        let passage = arch(PASSAGE_R_M, PASSAGE_R_M);
        let door = if to_platform {
            Some(arch(2.0, DOOR_SPRING_M))
        } else if !back && open {
            Some(passage)
        } else {
            None
        };
        let courses = [
            (0.0, 1.2, Facing(BRICK, ROMAN)),
            (1.2, DOME_SPRING_M, Facing(GREEN, None)),
            (DOME_SPRING_M, 9.0, Facing(WHITE, TILES)),
        ];
        self.wall(&on, length, &courses, |d| dome.height(d - dome.half), door);
        self.ring(
            &on,
            [dome.half, DOME_SPRING_M],
            [dome.half, DOME_RISE_M],
            0.2,
            [GREEN, BROWN],
            36,
        );
        if back {
            tablet(
                &mut self.w.plain,
                &self.lamps,
                &on.board(dome.half, 2.3, 0.02),
            );
        } else if let Some(door) = door {
            let r = door.radius + 0.24;
            self.ring(
                &on,
                [door.at, door.spring],
                [r, r],
                0.24,
                [GREEN, CREAM],
                26,
            );
        } else {
            // The way to the stair that has been covered over is walled up.
            let r = passage.radius + 0.24;
            self.ring(
                &on,
                [passage.at, passage.spring],
                [r, r],
                0.24,
                [GREEN, CREAM],
                26,
            );
            let mut infill: Vec<_> = arc(16)
                .map(|t| {
                    let (s, c) = t.sin_cos();
                    let (d, y) = (
                        passage.at - c * PASSAGE_R_M,
                        passage.spring + s * PASSAGE_R_M,
                    );
                    (on.at(d, y, 0.012), Vec2::new(d / 0.22, -y / 0.14))
                })
                .collect();
            for d in [passage.at + PASSAGE_R_M, passage.at - PASSAGE_R_M] {
                infill.push((on.at(d, 0.0, 0.012), Vec2::new(d / 0.22, 0.0)));
            }
            let facing = up(on.inward, 0.0);
            lit(
                &mut self.w.tiled,
                &self.lamps,
                &infill,
                rgb(0xa8603f),
                facing,
            );
        }
    }

    /// The four arms that rise from the corners to the ring, with bulbs along them.
    fn dome_ribs(&mut self, dome: &Dome) {
        for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let way = (dome.out * x + dome.left * y).normalize();
            let reach = dome.half * std::f32::consts::SQRT_2;
            let path = |t: f32| {
                // From the ring out, closer together where the vault falls steeply.
                let far = RING_M * 0.97 + (reach - RING_M * 0.97) * (t * FRAC_PI_2).sin();
                let off = far * std::f32::consts::FRAC_1_SQRT_2;
                let p = up(
                    dome.centre + way * far,
                    dome.floor + dome.height(off) - 0.07,
                );
                let lean = up(-way, 0.0) * (0.15 + t * 1.1) - Vec3::Y * (1.1 - t);
                (p, lean.normalize())
            };
            self.quoins(path, up(way.perp(), 0.0), 0.36, 20);
            for t in [0.2, 0.42, 0.66] {
                let (p, n) = path(t);
                bulb(&mut self.w.glow, p + n * 0.09, 0.055);
            }
        }
    }

    /// The ring in the middle of the vault, the bulbs round it and the skylight in it.
    fn oculus(&mut self, dome: &Dome) {
        const BLOCKS: usize = 40;
        let y = dome.floor + DOME_SPRING_M + DOME_RISE_M - 0.14;
        let at = |turn: f32, r: f32, y: f32| up(dome.centre + Vec2::from_angle(turn) * r, y);
        let mid = (RING_M + OCULUS_M) / 2.0;
        for k in 0..BLOCKS {
            let [a, b] = [0.04, 0.96].map(|x| (k as f32 + x) / BLOCKS as f32 * TAU);
            let [c, d] = [k, k + 1].map(|k| k as f32 / BLOCKS as f32 * TAU);
            let odd = k % 2 == 1;
            for (r0, r1, green) in [(OCULUS_M, mid - 0.01, odd), (mid + 0.01, RING_M, !odd)] {
                let colour = if green { GREEN } else { CREAM };
                self.plain(
                    [at(a, r0, y), at(b, r0, y), at(b, r1, y), at(a, r1, y)],
                    colour,
                    Vec3::NEG_Y,
                );
            }
            let joint = y + 0.008;
            self.plain(
                [
                    at(c, OCULUS_M, joint),
                    at(d, OCULUS_M, joint),
                    at(d, RING_M, joint),
                    at(c, RING_M, joint),
                ],
                0x5a4c38,
                Vec3::NEG_Y,
            );
            // Its outer and inner lips.
            for (r, deep, way) in [(RING_M, 0.25, 1.0), (OCULUS_M, 0.08, -1.0)] {
                let out = up(Vec2::from_angle((c + d) / 2.0) * way, 0.0);
                let q = [
                    at(c, r, y),
                    at(d, r, y),
                    at(d, r, y + deep),
                    at(c, r, y + deep),
                ];
                self.plain(q, BROWN, out);
            }
        }
        for k in 0..10 {
            let turn = (k as f32 + 0.5) / 10.0 * TAU;
            bulb(&mut self.w.glow, at(turn, mid, y - 0.07), 0.06);
        }
        let glass = y + 0.06;
        let sky = dim(SKY, daylight(self.w.era) * 1.2);
        let disc: Vec<_> = (0..32)
            .map(|k| (at(k as f32 / 32.0 * TAU, OCULUS_M, glass), sky, Vec2::ZERO))
            .collect();
        self.w.glow.face(&disc, Vec3::NEG_Y);
        // Its lead: rings, and a star of four points in a circle.
        let lead = dim(rgb(0x3b3328), 0.8);
        let under = glass - 0.02;
        let mut line = |a: Vec3, b: Vec3, r: f32| self.w.plain.bar(a, b, [r, r], 3, lead);
        for k in 0..32 {
            let [a, b] = [k, k + 1].map(|k| k as f32 / 32.0 * TAU);
            for r in [0.12, 0.5, 0.78] {
                line(
                    at(a, OCULUS_M * r, under),
                    at(b, OCULUS_M * r, under),
                    0.012,
                );
            }
        }
        for k in 0..16 {
            let turn = k as f32 / 16.0 * TAU;
            line(at(turn, 0.12, under), at(turn, OCULUS_M, under), 0.009);
            if k % 4 == 0 {
                for side in [-1.0, 1.0] {
                    let near = at(turn + side * TAU / 8.0, OCULUS_M * 0.36, under);
                    line(at(turn, OCULUS_M * 0.97, under), near, 0.016);
                }
            }
        }
    }

    /// The oak booth where a clerk sold paper tickets.
    fn booth(&mut self, foot: Vec3, along: Vec3, half: Vec3) {
        const OAK: u32 = 0x8a5a30;
        let across = along.cross(Vec3::Y);
        self.block(
            foot + Vec3::Y * 0.5,
            along,
            Vec3::new(half.x, 0.5, half.z),
            OAK,
        );
        self.block(
            foot + Vec3::Y * 1.03,
            along,
            Vec3::new(half.x + 0.06, 0.03, half.z + 0.06),
            0x6d4422,
        );
        for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let post = foot + along * (x * (half.x - 0.05)) + across * (z * (half.z - 0.05));
            self.block(post + Vec3::Y * 1.6, along, Vec3::new(0.05, 0.6, 0.05), OAK);
        }
        self.block(
            foot + Vec3::Y * (half.y * 2.0 - 0.1),
            along,
            Vec3::new(half.x + 0.09, 0.1, half.z + 0.09),
            OAK,
        );
        // Brass bars at its windows.
        let brass = dim(rgb(BRASS), 0.95);
        for (way, side, wide, deep) in [
            (along, across, half.x, half.z),
            (across, along, half.z, half.x),
        ] {
            let n = (wide * 2.0 / 0.11) as usize;
            for end in [-1.0, 1.0] {
                for i in 1..n {
                    let x = (i as f32 / n as f32 * 2.0 - 1.0) * wide;
                    let p = foot + way * x + side * (end * (deep - 0.05));
                    self.w.plain.bar(
                        p + Vec3::Y * 1.05,
                        p + Vec3::Y * (half.y * 2.0 - 0.2),
                        [0.008; 2],
                        4,
                        brass,
                    );
                }
            }
        }
        bulb(
            &mut self.w.glow,
            foot + Vec3::Y * (half.y * 2.0 - 0.32),
            0.06,
        );
    }
}

/// Where the ticket booth stands while tickets were sold: its middle, the way its first side runs
/// and half its sides (m).
pub(super) fn booth(plan: &Plan) -> Option<(Vec2, Vec2, Vec3)> {
    let room = plan.spaces.iter().find(|s| s.kind == Use::Chamber)?;
    let flight = plan.runs.iter().find(|r| r.vaulted)?;
    let dome = Dome::of(room, flight);
    let half = Vec3::new(0.85, 1.15, 0.7);
    let far = dome.half - 0.12;
    let at = dome.centre + dome.out * (far - half.z) + dome.left * (far - half.x);
    plan.has_kiosks().then_some((at, dome.left, half))
}

fn bulb(glow: &mut Paint, at: Vec3, radius: f32) {
    let light = rgb(0xffe9bd);
    glow.ball(at, radius, dim(light, 1.4), dim(light, 1.9));
}

/// The name in blue on a white tablet, with a triangle at either end and a frame of green and
/// buff.
fn tablet(paint: &mut Paint, lamps: &Lamps, board: &Board) {
    let height = 0.26;
    let half = Vec2::new(letters::width("CITY HALL", height) / 2.0 + 0.42, 0.24);
    let lit = |c: u32| lamps.on(board.centre, board.out, rgb(c));
    for (more, out, colour) in [
        (0.13, 0.0, GREEN),
        (0.07, 0.005, 0xd9b983),
        (0.03, 0.01, BLUE),
        (0.0, 0.015, 0xf4eedd),
    ] {
        board.panel(paint, Vec2::ZERO, half + more, out, lit(colour));
    }
    let blue = lit(BLUE);
    board.write(paint, "CITY HALL", Vec2::ZERO, height, 0.02, blue);
    for side in [-1.0, 1.0] {
        let x = side * (half.x - 0.06);
        let c = [(x, 0.13), (x, -0.13), (x - side * 0.2, 0.0)]
            .map(|(x, y)| (board.at(Vec2::new(x, y), 0.02), blue, Vec2::ZERO));
        paint.face(&c, board.out);
    }
}

/// What marks the station in the park: roofs of iron and glass over both stairs while it was
/// open, and since then a hatch over the one that is left, which stands open for a tour.
pub(super) fn park(plan: &Plan, iron: &mut Paint, globes: &mut Paint) {
    for run in plan.runs.iter().filter(|r| r.street.is_some()) {
        if plan.has_kiosks() {
            kiosk(iron, globes, run);
        } else {
            hatch(iron, run);
        }
    }
}

/// Half a kiosk's width and its length (m), over its stair's opening.
fn over_stair(run: &Run) -> (f32, f32) {
    let wall = STAIR_WALL_M as f32;
    (STAIR_HALF_M as f32 + wall, run.open + wall)
}

fn kiosk(iron: &mut Paint, globes: &mut Paint, run: &Run) {
    const SILL_M: f32 = 0.85;
    let paint = rgb(0x3f4a40);
    let glass = rgb(0xaebfb8);
    let (half, length) = over_stair(run);
    let y = run.top.y;
    let along = up(run.along, 0.0);
    street::threshold(iron, run);
    // The two long sides and the far end: iron panels, and panes between bars over them.
    let mid = half + 0.05;
    let far = length + 0.05;
    for ((u0, v0), (u1, v1)) in [
        ((0.0, mid), (far, mid)),
        ((far, mid), (far, -mid)),
        ((far, -mid), (0.0, -mid)),
    ] {
        let [a, b] = [(u0, v0), (u1, v1)].map(|(u, v)| run.at(u, v, y));
        let dir = (b - a).normalize();
        let long = a.distance(b) / 2.0;
        let middle = (a + b) / 2.0;
        let deep = 0.45;
        for (low, high, thick, colour) in [
            (-deep, 0.12, 0.13, rgb(0x9d9a92)),
            (0.12, SILL_M, 0.05, paint),
            (SILL_M, SILL_M + 0.07, 0.09, paint),
            (SILL_M + 0.07, EAVES_M - 0.1, 0.012, glass),
            (EAVES_M - 0.1, EAVES_M, 0.09, paint),
        ] {
            iron.block(
                middle + Vec3::Y * (low + high) / 2.0,
                dir,
                Vec3::new(long + thick, (high - low) / 2.0, thick),
                colour,
                STANDING,
            );
        }
        let n = (2.0 * long / 0.62).round().max(1.0) as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let post = if i == 0 || i == n { 0.075 } else { 0.028 };
            iron.block(
                p + Vec3::Y * EAVES_M / 2.0,
                dir,
                Vec3::new(post, EAVES_M / 2.0, post),
                paint,
                STANDING,
            );
        }
        let bar = middle + Vec3::Y * (EAVES_M - 0.62);
        iron.block(bar, dir, Vec3::new(long, 0.02, 0.026), paint, ALL);
    }
    // The roof: a low dome over an oblong, of iron scales.
    let centre = run.at(length / 2.0, 0.0, y + EAVES_M);
    let [a, b] = [length / 2.0 + 0.32, half + 0.32];
    let across = up(run.along.perp(), 0.0);
    let roof = |turn: f32, k: f32| {
        // An oblong with round corners at the eaves, rounder as it closes in.
        let (s, c) = turn.sin_cos();
        let square = |x: f32| x.signum() * x.abs().powf(0.45 + 0.5 * k);
        let shrink = (1.0 - k * k).max(0.0).sqrt();
        centre
            + along * (a * square(c) * shrink)
            + across * (b * square(s) * shrink)
            + Vec3::Y * (DOME_M * k)
    };
    let rows = [0.0, 0.18, 0.36, 0.54, 0.7, 0.84, 0.94, 1.0];
    for (r, k) in rows.windows(2).enumerate() {
        for i in 0..32 {
            let [t0, t1] = [i, i + 1].map(|i| i as f32 / 32.0 * TAU);
            let c = [
                roof(t0, k[0]),
                roof(t1, k[0]),
                roof(t1, k[1]),
                roof(t0, k[1]),
            ];
            let shade = if (i + r) % 2 == 0 { 1.0 } else { 0.86 };
            let out = (c[0] + c[1]) / 2.0 - centre + Vec3::Y * 0.4;
            iron.quad(c, dim(rgb(0x55665a), shade), out);
        }
    }
    let under: Vec<_> = (0..32)
        .map(|i| {
            (
                roof(i as f32 / 32.0 * TAU, 0.0),
                dim(paint, 1.2),
                Vec2::ZERO,
            )
        })
        .collect();
    iron.face(&under, Vec3::NEG_Y);
    let tip = centre + Vec3::Y * DOME_M;
    iron.bar(
        tip - Vec3::Y * 0.05,
        tip + Vec3::Y * FINIAL_M,
        [0.06, 0.01],
        8,
        paint,
    );
    iron.ball(tip + Vec3::Y * 0.1, 0.09, paint, paint);
    // Over the way in: what it is, and a lamp either side.
    let front = Board {
        centre: run.at(-0.16, 0.0, y + EAVES_M - 0.14),
        along: across,
        out: -along,
    };
    // Its lines run to the reader's right.
    let front = Board {
        along: Vec3::Y.cross(front.out),
        ..front
    };
    iron.block(
        front.centre,
        across,
        Vec3::new(half, 0.24, 0.04),
        paint,
        ALL,
    );
    let ink = rgb(0xf4f1e6);
    let sign = Board {
        centre: front.centre + front.out * 0.045,
        ..front
    };
    sign.panel(
        iron,
        Vec2::ZERO,
        Vec2::new(half - 0.06, 0.2),
        0.0,
        rgb(0x16325c),
    );
    sign.write(iron, "ENTRANCE", Vec2::new(0.0, 0.08), 0.15, 0.005, ink);
    sign.write(iron, "UP TOWN", Vec2::new(0.0, -0.1), 0.12, 0.005, ink);
    let milk = dim(rgb(0xf6f1df), 1.15);
    for side in [-1.0, 1.0] {
        let p = run.at(-0.2, side * (half + 0.05), y + EAVES_M + 0.28);
        iron.bar(
            p - Vec3::Y * 0.4,
            p - Vec3::Y * 0.12,
            [0.03, 0.07],
            8,
            paint,
        );
        globes.ball(p, 0.17, milk, milk);
    }
}

/// Two steel leaves laid open either side of the stair, a chain across the far end, and a board
/// that tells what goes on.
fn hatch(iron: &mut Paint, run: &Run) {
    let (half, length) = over_stair(run);
    let y = run.top.y;
    let along = up(run.along, 0.0);
    let steel = rgb(0x6f7678);
    street::threshold(iron, run);
    let mid = half + 0.08;
    for (u0, v0, u1, v1) in [
        (0.0, mid, length, mid),
        (length, mid, length, -mid),
        (length, -mid, 0.0, -mid),
    ] {
        let (a, b) = (run.at(u0, v0, y), run.at(u1, v1, y));
        iron.block(
            (a + b) / 2.0 - Vec3::Y * 0.14,
            (b - a).normalize(),
            Vec3::new(a.distance(b) / 2.0 + 0.08, 0.31, 0.08),
            rgb(0x9d9a92),
            STANDING,
        );
    }
    for side in [-1.0, 1.0] {
        // Each leaf leans a little out from its hinge.
        let foot = |u: f32| run.at(u, side * (mid + 0.05), y + 0.17);
        let head = |u: f32| run.at(u, side * (mid + 0.32), y + 1.12);
        let c = [foot(0.05), foot(length), head(length), head(0.05)];
        let out = up(run.along.perp() * side, -0.2);
        let thick = out.normalize() * 0.03;
        iron.quad(c, steel, -out);
        iron.quad(c.map(|p| p + thick), dim(steel, 0.8), out);
        let rim = [(0, 1), (1, 2), (2, 3), (3, 0)];
        for (i, j) in rim {
            iron.bar(
                c[i] + thick * 0.5,
                c[j] + thick * 0.5,
                [0.03; 2],
                6,
                rgb(0x4d5355),
            );
        }
        for u in [0.28, 0.72] {
            let (a, b) = (foot(length * u), head(length * u));
            iron.bar(
                a - thick * 0.3,
                b - thick * 0.3,
                [0.02; 2],
                5,
                rgb(0x4d5355),
            );
        }
        let post = run.at(length + 0.05, side * mid, y);
        iron.bar(post, post + Vec3::Y * 1.1, [0.03; 2], 8, rgb(0x4d5355));
    }
    for h in [0.55, 1.05] {
        let [a, b] = [mid, -mid].map(|v| run.at(length + 0.05, v, y + h));
        let sag = |t: f32| a.lerp(b, t) - Vec3::Y * 0.12 * (t * PI).sin();
        for i in 0..8 {
            let (p, q) = (sag(i as f32 / 8.0), sag((i + 1) as f32 / 8.0));
            iron.bar(p, q, [0.012; 2], 4, rgb(0xc8a23a));
        }
    }
    let out = -along;
    let board = Board {
        centre: run.at(-0.5, -(mid + 0.5), y + 0.52),
        along: Vec3::Y.cross(out),
        out,
    };
    iron.block(
        board.centre,
        board.along,
        Vec3::new(0.36, 0.5, 0.025),
        rgb(0x1c1c1c),
        ALL,
    );
    let ink = rgb(0xf7f7f3);
    for (i, text) in ["TRANSIT", "MUSEUM", "TOUR"].into_iter().enumerate() {
        let at = Vec2::new(0.0, 0.26 - i as f32 * 0.2);
        board.write(iron, text, at, 0.115, 0.03, ink);
    }
}
