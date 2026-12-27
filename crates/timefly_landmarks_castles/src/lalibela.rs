//! Inside the churches of Lalibela, cut down into the red tuff and then hollowed out through
//! their doors: Biete Medhane Alem with its five aisles behind an outer colonnade, Biete Maryam
//! under its painted arcades, Biete Amanuel banded like an Aksumite palace, and the cross of
//! Biete Giyorgis. Each is one block of rock ([`super::carved`]) with its aisles run through it.
//!
//! In the church's frame: `+x` east to the sanctuary, the main door in the west end, `y` up from
//! the court. The plans follow the churches' measures; the counts of their pillars are real, the
//! rest is schematic.

use crate::prelude::*;

use super::carved::{Arches, Cutting};
use super::doors::Door;
use super::interiors::{Shell, deco_box, solid_box, vault};
use super::models::{Lod, Model};
use super::ornament::{Faces, Panel, Quarter, lining};

/// The churches' floor, over the plinth they stand on.
pub(super) const FLOOR_M: f32 = 1.3;

const ROCK: [u8; 3] = [141, 91, 67];
const CUT: [u8; 3] = [178, 124, 92];
const TRIM: [u8; 3] = [198, 146, 110];
const GROUND: [u8; 3] = [128, 88, 68];
const WOOD: [u8; 3] = [98, 64, 42];
/// The paint of Biete Maryam, and its hangings and carpets.
const PLASTER: [u8; 3] = [222, 200, 164];
const RED: [u8; 3] = [166, 52, 40];
const YELLOW: [u8; 3] = [218, 166, 70];
const GREEN: [u8; 3] = [70, 112, 82];
const BLACK: [u8; 3] = [56, 44, 42];
const GOLD: [u8; 3] = [212, 170, 78];

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// How one church is hollowed.
struct Plan {
    /// Half the nave, the pillars' side, and each aisle's width, out from the nave.
    nave: f32,
    pillar: f32,
    aisles: &'static [f32],
    /// Pillars along each side of the nave.
    pillars: usize,
    /// How thick the walls are, and an open colonnade round them (the width of its pillars and
    /// of the walk behind).
    wall: f32,
    colonnade: Option<[f32; 2]>,
    /// The nave's barrel springs here, the arcades' arches here, and the aisles' flat ceiling is
    /// here (m).
    spring: f32,
    arcade: f32,
    aisle_top: f32,
    /// The doorways' half width and height.
    door: [f32; 2],
    /// Doors in the long sides too.
    side_doors: bool,
    painted: bool,
    /// Banded without and within like an Aksumite wall.
    banded: bool,
}

fn plan(style: &str) -> Option<Plan> {
    Some(match style {
        "medhane-alem" => Plan {
            nave: 1.7,
            pillar: 1.0,
            aisles: &[1.7, 2.1],
            pillars: 7,
            wall: 1.3,
            colonnade: Some([1.1, 1.6]),
            spring: 7.6,
            arcade: 4.9,
            aisle_top: 7.0,
            door: [1.0, 3.4],
            side_doors: true,
            painted: false,
            banded: false,
        },
        "maryam" => Plan {
            nave: 1.35,
            pillar: 0.75,
            aisles: &[1.5],
            pillars: 3,
            wall: 0.9,
            colonnade: None,
            spring: 6.7,
            arcade: 3.9,
            aisle_top: 5.6,
            door: [0.8, 2.8],
            side_doors: true,
            painted: true,
            banded: false,
        },
        "amanuel" => Plan {
            nave: 1.6,
            pillar: 0.95,
            aisles: &[2.15],
            pillars: 4,
            wall: 1.3,
            colonnade: None,
            spring: 7.7,
            arcade: 4.6,
            aisle_top: 6.6,
            door: [0.85, 3.0],
            side_doors: true,
            painted: false,
            banded: true,
        },
        _ => return None,
    })
}

/// A box over the rectangle from `lo` to `hi` (`x`, `z`) between two heights.
fn space(lo: Vec2, hi: Vec2, y: [f32; 2]) -> [Vec3; 2] {
    [v(lo.x, y[0], lo.y), v(hi.x, y[1], hi.y)]
}

/// `[lo, hi]` cut into pieces `solid` wide with `n` of them standing between `n + 1` equal gaps:
/// the gaps.
fn gaps([lo, hi]: [f32; 2], n: usize, solid: f32) -> Vec<[f32; 2]> {
    let gap = (hi - lo - n as f32 * solid) / (n + 1) as f32;
    (0..=n)
        .map(|i| {
            let from = lo + (gap + solid) * i as f32;
            [from, from + gap]
        })
        .collect()
}

/// A church being hollowed: its plan, half its block and half its inside, and its height.
struct Church {
    plan: Plan,
    half: Vec2,
    inner: Vec2,
    h: f32,
}

impl Church {
    fn arches(&self) -> Arches {
        let painted = self.plan.painted;
        Arches {
            wall: if painted { PLASTER } else { CUT },
            under: if painted { RED } else { TRIM },
            point: 0.0,
            segs: 6,
        }
    }

    /// The ways through the arcades, along `x`: each is arched over [`Plan::arcade`].
    fn bays(&self) -> Vec<[f32; 2]> {
        gaps(
            [-self.inner.x, self.inner.x],
            self.plan.pillars,
            self.plan.pillar,
        )
    }

    /// Each row of pillars on the `+z` side: its inner and outer faces.
    fn rows(&self) -> Vec<[f32; 2]> {
        let mut z = self.plan.nave;
        let mut out = Vec::new();
        for aisle in self.plan.aisles {
            out.push([z, z + self.plan.pillar]);
            z += self.plan.pillar + aisle;
        }
        out
    }

    /// The windows, two tiers of them through the long walls: `[x0, x1, y0, y1]`.
    fn windows(&self) -> Vec<[f32; 4]> {
        let half = 0.35;
        let tiers = [
            [3.2, 4.8],
            [self.plan.aisle_top - 1.4, self.plan.aisle_top - 0.4],
        ];
        let doors = self.plan.side_doors;
        self.bays()
            .into_iter()
            .enumerate()
            .flat_map(|(i, [a, b])| {
                let mid = 0.5 * (a + b);
                let low = usize::from(doors && i == self.plan.pillars / 2);
                tiers[low..]
                    .iter()
                    .map(move |&[y0, y1]| [mid - half, mid + half, y0, y1])
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The middle of the side doors along `x`.
    fn side_door(&self) -> f32 {
        let [a, b] = self.bays()[self.plan.pillars / 2];
        0.5 * (a + b)
    }

    fn rooms(&self) -> Vec<[Vec3; 2]> {
        let (p, i) = (&self.plan, self.inner);
        let crown = p.spring + p.nave + 0.3;
        let mut out = vec![space(
            Vec2::new(-i.x, -p.nave),
            Vec2::new(i.x, p.nave),
            [FLOOR_M, crown],
        )];
        for s in [-1.0, 1.0] {
            let mut put = |from: f32, to: f32, x: [f32; 2], y: [f32; 2]| {
                let (z0, z1) = (f32::min(s * from, s * to), f32::max(s * from, s * to));
                out.push(space(Vec2::new(x[0], z0), Vec2::new(x[1], z1), y));
            };
            for ([_, face], aisle) in self.rows().into_iter().zip(p.aisles) {
                put(face, face + aisle, [-i.x, i.x], [FLOOR_M, p.aisle_top]);
            }
            for [a, b] in self.bays() {
                let top = self.arches().crown([a, b, p.arcade]);
                for [front, back] in self.rows() {
                    put(front - 0.01, back + 0.01, [a, b], [FLOOR_M, top]);
                }
            }
            for [x0, x1, y0, y1] in self.windows() {
                put(i.y - 0.1, self.half.y * 1.1, [x0, x1], [y0, y1]);
            }
            if p.side_doors {
                let x = self.side_door();
                let span = [x - p.door[0], x + p.door[0]];
                put(
                    i.y - 0.1,
                    self.half.y * 1.1,
                    span,
                    [FLOOR_M, FLOOR_M + p.door[1]],
                );
            }
        }
        out.push(space(
            Vec2::new(-self.half.x * 1.1, -p.door[0]),
            Vec2::new(0.1 - i.x, p.door[0]),
            [FLOOR_M, FLOOR_M + p.door[1]],
        ));
        if let Some([pillar, walk]) = p.colonnade {
            self.colonnade(&mut out, pillar, walk);
        }
        out
    }

    /// The open walk round the walls and the gaps between the pillars before it.
    fn colonnade(&self, out: &mut Vec<[Vec3; 2]>, pillar: f32, walk: f32) {
        let y = [FLOOR_M, self.h - 1.3];
        let (o, w) = (self.half, self.half - Vec2::splat(pillar));
        let back = w - Vec2::splat(walk);
        for s in [-1.0, 1.0] {
            let mut put = |a: Vec2, b: Vec2| out.push(space(a.min(b), a.max(b), y));
            put(Vec2::new(-w.x, s * back.y), Vec2::new(w.x, s * w.y));
            put(Vec2::new(s * back.x, -w.y), Vec2::new(s * w.x, w.y));
            for [a, b] in gaps([-w.x, w.x], 10, pillar) {
                put(Vec2::new(a, s * back.y), Vec2::new(b, s * o.y * 1.1));
            }
            for [a, b] in gaps([-w.y, w.y], 6, pillar) {
                put(Vec2::new(s * back.x, a), Vec2::new(s * o.x * 1.1, b));
            }
        }
    }

    fn carve(&self, m: &mut Model) {
        let (h, inner, painted) = (self.h, self.inner, self.plan.painted);
        let (dado, frieze) = (FLOOR_M + 1.1, self.plan.arcade - 0.35);
        let paint = |at: Vec3, out: Vec3| {
            let within = at.x.abs() < inner.x + 0.01 && at.z.abs() < inner.y + 0.01;
            match (within, out.y) {
                (false, _) => ROCK,
                (_, y) if y > 0.5 => GROUND,
                (_, y) if y < -0.5 && !painted => TRIM,
                _ if !painted => CUT,
                _ if at.y < dado => RED,
                _ if at.y > frieze && at.y < frieze + 0.35 => YELLOW,
                _ => PLASTER,
            }
        };
        Cutting {
            lo: v(-self.half.x, FLOOR_M, -self.half.y),
            hi: v(self.half.x, h, self.half.y),
            rooms: &self.rooms(),
            courses: if painted { &[2.4, 3.55, 3.9] } else { &[] },
            skin: Some(ROCK),
        }
        .carve(m, &paint);
        // The floor of the rooms is the plinth's top, which the block stands on.
        let edge = self.half - Vec2::splat(0.02);
        solid_box(
            m,
            GROUND,
            v(-edge.x, FLOOR_M - 0.3, -edge.y),
            v(edge.x, FLOOR_M + 0.01, edge.y),
        );
    }

    /// The arcades' round heads and the brackets they rise from, and the nave's barrel.
    fn arcades(&self, m: &mut Model) {
        let (p, i, arches) = (&self.plan, self.inner, self.arches());
        for s in [-1.0, 1.0] {
            for [front, back] in self.rows() {
                let across = [f32::min(s * front, s * back), f32::max(s * front, s * back)];
                for [a, b] in self.bays() {
                    arches.fill(m, true, [a, b, p.arcade], across);
                    let bracket = 0.28 * p.pillar;
                    for (x, out) in [(a, 1.0), (b, -1.0)] {
                        let at = |y: f32, out_m: f32, z: f32| v(x + out * out_m, y, z);
                        let lo = at(p.arcade - 0.45, 0.0, across[0] - 0.08);
                        let hi = at(p.arcade, bracket, across[1] + 0.08);
                        deco_box(m, TRIM, lo.min(hi), lo.max(hi));
                    }
                }
            }
        }
        let shell = Shell {
            outer: ROCK,
            inner: if p.painted { PLASTER } else { TRIM },
            edge: CUT,
        };
        vault(
            m,
            shell,
            true,
            [-i.x, i.x],
            0.0,
            p.nave,
            0.25,
            p.spring,
            0.0,
            10,
        );
        if p.painted {
            self.painted_vault(m);
        } else {
            // Ribs cut across the barrel over each pillar, too slight to need boxes of their own.
            let mut ribs = Model::default();
            for [_, x] in &self.bays()[..p.pillars] {
                let shell = Shell {
                    outer: ROCK,
                    inner: CUT,
                    edge: CUT,
                };
                let along = [*x, x + 0.6 * p.pillar];
                vault(
                    &mut ribs,
                    shell,
                    true,
                    along,
                    0.0,
                    p.nave - 0.12,
                    0.1,
                    p.spring,
                    0.0,
                    10,
                );
            }
            ribs.colliders.clear();
            m.extend(ribs);
        }
    }

    /// Biete Maryam's paint: lozenges and stars in the barrel and bands of them on the nave's
    /// walls.
    fn painted_vault(&self, m: &mut Model) {
        let (p, i) = (&self.plan, self.inner);
        let r = p.nave - 0.05;
        let round = |u: f32, w: f32| {
            let turn = std::f32::consts::PI * w;
            v(
                -i.x + 2.0 * i.x * u,
                p.spring + r * turn.sin(),
                -r * turn.cos(),
            )
        };
        let colours = |k: usize, j: usize, q: Quarter| match ((k + j) % 2, q) {
            (0, Quarter::Foot | Quarter::Head) => RED,
            (0, _) => YELLOW,
            (_, Quarter::Foot | Quarter::Head) => PLASTER,
            _ => GREEN,
        };
        lining(
            m,
            [20, 8],
            &round,
            Faces::Toward(v(0.0, p.spring, 0.0)),
            &colours,
        );
        let foot = self
            .arches()
            .crown([0.0, self.bays()[0][1] - self.bays()[0][0], p.arcade]);
        for s in [-1.0, 1.0] {
            let z = s * (p.nave - 0.03);
            let band = |u: f32, w: f32| {
                v(
                    -i.x + 2.0 * i.x * u,
                    foot + 0.12 + (p.spring - foot - 0.2) * w,
                    z,
                )
            };
            let colours = |k: usize, _: usize, q: Quarter| match (k % 2, q) {
                (_, Quarter::Foot | Quarter::Head) => BLACK,
                (0, _) => RED,
                _ => YELLOW,
            };
            lining(
                m,
                [24, 1],
                &band,
                Faces::Toward(v(0.0, foot, 0.0)),
                &colours,
            );
        }
    }

    /// Crosses cut and painted over the aisles' ceilings and at the ends of the nave.
    fn crosses(&self, m: &mut Model) {
        let (p, i) = (&self.plan, self.inner);
        let colour = if p.painted { RED } else { TRIM };
        for s in [-1.0, 1.0] {
            for (row, aisle) in self.rows().iter().zip(p.aisles) {
                for [a, b] in self.bays() {
                    let at = v(0.5 * (a + b), p.aisle_top, s * (row[1] + 0.5 * aisle));
                    let panel = Panel::ceiling(at, Vec3::X);
                    cross(m, &panel, colour, 0.4 * (b - a).min(*aisle));
                }
            }
            let at = v(s * i.x, p.spring - 0.2, 0.0);
            cross(m, &Panel::wall(at, v(-s, 0.0, 0.0)), GOLD, 0.7);
        }
    }

    /// The curtain over the sanctuary's arch, and the carpets down the nave.
    fn furnish(&self, m: &mut Model) {
        let (p, i) = (&self.plan, self.inner);
        let x = self.bays()[p.pillars][0] + 0.2;
        let top = p.arcade + 0.3;
        solid_box(m, RED, v(x, FLOOR_M, -p.nave), v(x + 0.08, top, p.nave));
        deco_box(
            m,
            GOLD,
            v(x - 0.03, top - 0.35, -p.nave),
            v(x, top - 0.15, p.nave),
        );
        cross(m, &Panel::wall(v(x, 3.1, 0.0), Vec3::NEG_X), GOLD, 0.8);
        let from = -i.x + 0.8;
        let n = ((x - from) / 2.6).floor() as usize;
        for k in 0..n {
            let a = from + (x - from) * k as f32 / n as f32;
            let b = a + (x - from) / n as f32 - 0.25;
            let at = |u: f32, w: f32| v(a + (b - a) * u, FLOOR_M + 0.03, p.nave * (1.6 * w - 0.8));
            let colours = [RED, GREEN, [120, 40, 48]];
            lining(
                m,
                [6, 4],
                &at,
                Faces::Toward(v(a, 9.0, 0.0)),
                &|u, w, q| match q {
                    _ if u == 0 || u == 5 || w == 0 || w == 3 => colours[k % 3],
                    Quarter::Foot | Quarter::Head => YELLOW,
                    _ => colours[(k + 1) % 3],
                },
            );
        }
    }

    fn doors(&self, m: &mut Model) {
        let p = &self.plan;
        let side = 0.5 * (self.inner.y + self.wall_face().y);
        let end = 0.5 * (self.inner.x + self.wall_face().x);
        let mut ways = vec![(Vec2::new(-end, 0.0), Vec2::X)];
        if p.side_doors {
            for s in [-1.0, 1.0] {
                ways.push((Vec2::new(self.side_door(), s * side), Vec2::new(0.0, -s)));
            }
        }
        for (at, inward) in ways {
            hang(m, at, inward, p.door);
        }
    }

    /// Half the block the walls' outer faces make: inside the colonnade, where there is one.
    fn wall_face(&self) -> Vec2 {
        self.inner + Vec2::splat(self.plan.wall)
    }

    /// Bands cut proud of the walls, as an Aksumite palace's beams and stones stood.
    fn bands(&self, m: &mut Model) {
        let f = self.half;
        for y in [2.2, 5.3, 8.1, self.h - 0.8] {
            for s in [-1.0, 1.0] {
                let door = self.plan.door[0] + 0.3;
                let ring = |m: &mut Model, lo: Vec2, hi: Vec2| {
                    let (a, b) = (lo.min(hi), lo.max(hi));
                    deco_box(m, TRIM, v(a.x, y, a.y), v(b.x, y + 0.35, b.y));
                };
                let (x, z) = (s * f.x, s * f.y);
                // Broken where a door stands.
                let mid = if self.plan.side_doors {
                    self.side_door()
                } else {
                    0.0
                };
                let cut = if y < 4.0 { door } else { 0.0 };
                ring(m, Vec2::new(-f.x, z), Vec2::new(mid - cut, z + 0.14 * s));
                ring(m, Vec2::new(mid + cut, z), Vec2::new(f.x, z + 0.14 * s));
                ring(m, Vec2::new(x, -f.y), Vec2::new(x + 0.14 * s, -cut));
                ring(m, Vec2::new(x, cut), Vec2::new(x + 0.14 * s, f.y));
            }
        }
    }
}

/// A door in a church's wall; the eye hovers over the pit's rim before it.
fn hang(m: &mut Model, at: Vec2, inward: Vec2, [half_m, tall]: [f32; 2]) {
    let door = Door {
        at,
        inward,
        half_m,
        y: [FLOOR_M, FLOOR_M + tall],
        colour: WOOD,
    };
    m.hang_door(door);
    let way = m.ways_in.last_mut().expect("just hung");
    way.y[1] = FLOOR_M + 16.0;
}

/// A cross with splayed arms, `half` from its middle to each end.
fn cross(m: &mut Model, p: &Panel, colour: [u8; 3], half: f32) {
    for k in 0..4 {
        let turn = Vec2::from_angle(std::f32::consts::FRAC_PI_2 * k as f32);
        let arm = [
            [0.0, 0.0],
            [0.12, -0.12],
            [1.0, -0.36],
            [1.0, 0.36],
            [0.12, 0.12],
        ]
        .map(|q| turn.rotate(Vec2::from(q)) * half);
        p.paint(m, colour, 0.03, &arm);
    }
}

/// The church in `style`, `size` over its walls and `h` tall, hollowed out; `None` when the
/// style has no plan.
pub(super) fn hollow(style: &str, size: Vec2, h: f32, lod: Lod) -> Option<Model> {
    let mut m = Model::default();
    if style == "giyorgis" {
        giyorgis(&mut m, 0.5 * size.x, h, lod);
        return Some(m);
    }
    let plan = plan(style)?;
    let z = plan.nave + plan.aisles.iter().map(|a| a + plan.pillar).sum::<f32>();
    let round = plan.wall + plan.colonnade.map_or(0.0, |c| c[0] + c[1]);
    let church = Church {
        inner: Vec2::new(0.5 * size.x - round, z),
        half: 0.5 * size,
        plan,
        h,
    };
    church.carve(&mut m);
    church.arcades(&mut m);
    church.furnish(&mut m);
    if lod == Lod::Full {
        church.crosses(&mut m);
    }
    if church.plan.banded {
        church.bands(&mut m);
    }
    church.doors(&mut m);
    church.lamps(&mut m);
    Some(m)
}

impl Church {
    fn lamps(&self, m: &mut Model) {
        let (p, i) = (&self.plan, self.inner);
        let room = [
            v(-i.x - 0.1, 1.0, -i.y - 0.1),
            v(i.x + 0.1, p.spring + p.nave + 0.1, i.y + 0.1),
        ];
        let n = (i.x / 3.6).round().max(2.0) as usize;
        for k in 0..n {
            let x = -i.x + 2.0 * i.x * (k as f32 + 0.5) / n as f32;
            m.light(v(x, p.arcade, 0.0), 5.5, room);
        }
        let doors = m.doors.clone();
        for d in &doors {
            m.light_doorway(d);
        }
    }
}

/// Biete Giyorgis: one lofty room in each arm of the cross round the crossing, on its stepped
/// plinth. Its windows are shut below and open above.
fn giyorgis(m: &mut Model, half: f32, h: f32, lod: Lod) {
    let arm = 0.38 * half;
    let wall = 0.75;
    let (inner, reach) = (arm - wall, half - wall);
    let top = 9.6;
    let arches = Arches {
        wall: CUT,
        under: TRIM,
        point: 0.0,
        segs: 10,
    };
    let spring = 6.6;
    let over = arches.crown([-inner, inner, spring]);
    let mut rooms = vec![
        space(Vec2::splat(-inner), Vec2::splat(inner), [FLOOR_M, top]),
        space(
            Vec2::new(-half - 1.0, -0.75),
            Vec2::new(0.1 - reach, 0.75),
            [FLOOR_M, 4.3],
        ),
    ];
    for [x, z] in [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]] {
        // Outside the cross.
        let (a, b) = (Vec2::new(x, z) * arm, Vec2::new(x, z) * (half + 1.0));
        rooms.push(space(a.min(b), a.max(b), [0.0, h + 1.0]));
    }
    for d in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        let along = d.perp();
        let mut put = |from: f32, to: f32, half: f32, y: [f32; 2]| {
            let (a, b) = (d * from - along * half, d * to + along * half);
            rooms.push(space(a.min(b), a.max(b), y));
        };
        // Each arm beyond the arch that opens to it from the crossing, and its high window.
        put(inner - 0.01, inner + 0.71, inner, [FLOOR_M, over]);
        put(inner + 0.7, reach, inner, [FLOOR_M, top - 0.6]);
        put(reach - 0.1, half + 1.0, 0.35, [6.6, 8.2]);
    }
    let paint = |at: Vec3, out: Vec3| {
        let within = at.x.abs().max(at.z.abs()) < reach + 0.01 && at.x.abs().min(at.z.abs()) < arm;
        let edge = at.x.abs().min(at.z.abs()) > arm - 0.01 && at.x.abs().max(at.z.abs()) > arm;
        match out.y {
            _ if !within || edge => ROCK,
            y if y > 0.5 => GROUND,
            y if y < -0.5 => TRIM,
            _ => CUT,
        }
    };
    Cutting {
        lo: v(-half, FLOOR_M, -half),
        hi: v(half, h, half),
        rooms: &rooms,
        courses: &[],
        skin: Some(ROCK),
    }
    .carve(m, &paint);
    for size in [Vec2::new(half, arm), Vec2::new(arm, half)] {
        let e = size - Vec2::splat(0.02);
        solid_box(
            m,
            GROUND,
            v(-e.x, FLOOR_M - 0.3, -e.y),
            v(e.x, FLOOR_M + 0.01, e.y),
        );
    }
    for (on_x, side) in [(true, 1.0), (true, -1.0), (false, 1.0), (false, -1.0)] {
        let across = [
            f32::min(side * inner, side * (inner + 0.7)),
            f32::max(side * inner, side * (inner + 0.7)),
        ];
        arches.fill(m, on_x, [-inner, inner, spring], across);
    }
    giyorgis_fittings(m, inner, reach, top, lod);
    hang(m, Vec2::new(0.4 - half, 0.0), Vec2::X, [0.75, 3.0]);
    let door = m.doors[0];
    m.light_doorway(&door);
    let (a, b) = (reach + 0.1, inner + 0.1);
    let tall = |x: f32, z: f32| [v(-x, 1.0, -z), v(x, top + 0.1, z)];
    m.light(v(0.0, 5.6, 0.0), 5.0, tall(b, b));
    for x in [-1.0, 1.0] {
        m.light(v(x * 0.62 * half, 4.4, 0.0), 4.0, tall(a, b));
        m.light(v(0.0, 4.4, x * 0.62 * half), 4.0, tall(b, a));
    }
}

/// The great cross cut in the crossing's ceiling, the curtain of the sanctuary in the east arm,
/// and a carpet.
fn giyorgis_fittings(m: &mut Model, inner: f32, reach: f32, top: f32, lod: Lod) {
    let x = inner + 0.9;
    solid_box(m, RED, v(x, FLOOR_M, -inner), v(x + 0.08, 5.6, inner));
    deco_box(m, GOLD, v(x - 0.03, 5.2, -inner), v(x, 5.4, inner));
    cross(m, &Panel::wall(v(x, 3.4, 0.0), Vec3::NEG_X), GOLD, 0.9);
    if lod == Lod::Full {
        let ceiling = Panel::ceiling(v(0.0, top, 0.0), Vec3::X);
        cross(m, &ceiling, CUT, 0.9 * inner);
        let over = Panel::ceiling(v(0.0, top - 0.03, 0.0), Vec3::X);
        cross(m, &over, GOLD, 0.45 * inner);
    }
    let at = |u: f32, w: f32| {
        v(
            -reach + 0.4 + (reach + inner) * u,
            FLOOR_M + 0.03,
            inner * (1.5 * w - 0.75),
        )
    };
    lining(
        m,
        [8, 4],
        &at,
        Faces::Toward(Vec3::Y * 9.0),
        &|u, w, q| match q {
            _ if u == 0 || u == 7 || w == 0 || w == 3 => RED,
            Quarter::Foot | Quarter::Head => YELLOW,
            _ => GREEN,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::{blocked, hits};

    fn church(style: &str) -> Model {
        let (size, h) = match style {
            "medhane-alem" => (Vec2::new(33.0, 23.0), 11.0),
            "maryam" => (Vec2::new(14.0, 9.0), 9.0),
            "amanuel" => (Vec2::new(18.0, 12.0), 11.0),
            _ => (Vec2::splat(12.8), 12.0),
        };
        hollow(style, size, h, Lod::Full).expect("a plan")
    }

    #[test]
    fn the_fly_goes_in_by_every_door_of_every_church() {
        for (style, doors) in [
            ("medhane-alem", 3),
            ("maryam", 3),
            ("amanuel", 3),
            ("giyorgis", 1),
        ] {
            let m = church(style);
            assert_eq!(m.doors.len(), doors, "{style}");
            for d in &m.doors {
                let at = |t: f32| (d.at + d.inward * t).extend(2.6).xzy();
                assert_eq!(blocked(&m, at(-3.0), at(2.2)), None, "{style} {d:?}");
            }
            assert_eq!(
                blocked(&m, v(-1.0, 1.6, 0.0), v(-1.0, 7.4, 0.0)),
                None,
                "{style}"
            );
            assert!(
                hits(&m.colliders, v(0.0, 8.7, 0.0), 1.0),
                "{style}: the roof"
            );
        }
    }

    #[test]
    fn medhane_alem_stands_on_twenty_eight_pillars() {
        let m = church("medhane-alem");
        let mut pillars = 0;
        let mut within = false;
        // Along each row, count the rock met at the height of a head.
        for z in [2.2, 4.9, -2.2, -4.9] {
            for k in 0..=500 {
                let p = v(-12.4 + 24.8 * k as f32 / 500.0, 3.0, z);
                let rock = hits(&m.colliders, p, 0.05);
                pillars += usize::from(rock && !within);
                within = rock;
            }
            within = false;
        }
        // The curtain of the sanctuary hangs only between the nave's pillars.
        assert_eq!(pillars, 28);
    }
}
