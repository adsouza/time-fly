//! Vessel, the climbable lattice of stairs at Hudson Yards (Heatherwick Studio, 2019).
//!
//! The plan is five-fold: sixteen half-storeys carry five landings each, turned by a tenth of a
//! circle from one half-storey to the next. Flights along the outer rim climb from the odd
//! levels and flights along the atrium climb from the even ones, ten to a half-storey, so every
//! rim reads as a zigzag band. With four flights up from the plaza that makes the published
//! 80 landings and 154 flights. A lift climbs the atrium on the fifth side.
//!
//! Local `+x` points north and `+z` east, so angles here are compass bearings.
use super::*;
use crate::geometry::Builder;

const COPPER: Colour = [203, 122, 84];
const SOFFIT: Colour = [116, 62, 43];
const STEEL: Colour = [58, 57, 59];
const DECK: Colour = [150, 149, 146];
const RAIL: Colour = [104, 74, 60];
const PAVING: Colour = [166, 163, 156];

/// Half-storeys above the plaza.
const LEVELS: usize = 16;
/// Landings on each half-storey.
const SIDES: usize = 5;
/// The plaza's paving, and the climb from one half-storey to the next (m).
const PLAZA: f32 = 0.6;
const CLIMB: f32 = 2.75;
/// Steps in a flight.
const STEPS: usize = 16;
/// Half the bearing a landing spans.
const HALF_SPAN: f32 = TAU / 36.;
/// The rims' upright edge, the keel below the deck, and the soffit between the two rims (m).
const EDGE: f32 = 0.5;
const KEEL: f32 = 1.3;
const BELLY: f32 = 1.15;
/// Height of the balustrades (m).
const RAIL_M: f32 = 1.1;
/// The side of the atrium the lift climbs.
const LIFT_SIDE: usize = 2;

/// Outer and atrium radii (m) of the landings on half-storeys 1 to 16.
const RADII: [[f32; 2]; LEVELS] = [
    [11.0, 6.8],
    [13.0, 8.4],
    [14.9, 9.6],
    [16.4, 10.8],
    [17.8, 11.9],
    [19.0, 12.9],
    [20.0, 13.8],
    [20.9, 14.5],
    [21.6, 15.1],
    [22.2, 15.6],
    [22.6, 16.0],
    [22.9, 16.3],
    [23.2, 16.5],
    [23.3, 16.5],
    [23.4, 16.5],
    [23.4, 16.5],
];

fn deck_y(level: usize) -> f32 {
    PLAZA + CLIMB * level as f32
}

/// The rim a flight follows.
#[derive(Clone, Copy, PartialEq)]
enum Rim {
    Outer,
    Atrium,
}

/// One landing: its half-storey (from 1) and its place round the ring.
#[derive(Clone, Copy)]
struct Landing {
    level: usize,
    side: usize,
}

impl Landing {
    fn bearing(self) -> f32 {
        let turn = if self.level.is_multiple_of(2) {
            0.5
        } else {
            0.
        };
        TAU * (self.side as f32 + turn) / SIDES as f32
    }
    fn radii(self) -> [f32; 2] {
        RADII[self.level - 1]
    }
    /// Width of the flights that meet this landing.
    fn flight_m(self) -> f32 {
        let [outer, atrium] = self.radii();
        ((outer - atrium) * 0.42).min(2.2)
    }
    /// The deck's corner on `rim`, `sign` ways round, moved `inset` metres into the landing.
    fn corner(self, rim: Rim, sign: f32, inset: f32) -> Vec3 {
        let [outer, atrium] = self.radii();
        let r = match rim {
            Rim::Outer => outer - inset,
            Rim::Atrium => atrium + inset,
        };
        let at = Vec2::from_angle(self.bearing() + sign * HALF_SPAN) * r;
        point(at, deck_y(self.level))
    }
    /// The open part of the landing's end, `sign` ways round, between the flights that meet it.
    /// The first and last landings have flights on their outer rim alone.
    fn gap(self, sign: f32) -> [Vec3; 2] {
        let w = self.flight_m();
        let atrium = if self.level == 1 || self.level == LEVELS {
            0.
        } else {
            w
        };
        [(Rim::Outer, w), (Rim::Atrium, atrium)].map(|(rim, inset)| self.corner(rim, sign, inset))
    }
    /// The two landings a half-storey up, with the way round to each.
    fn above(self) -> [(Landing, f32); 2] {
        let level = self.level + 1;
        let (back, on) = if self.level % 2 == 1 {
            (self.side + SIDES - 1, self.side)
        } else {
            (self.side, self.side + 1)
        };
        [(back, -1.), (on, 1.)].map(|(side, sign)| {
            let side = side % SIDES;
            (Landing { level, side }, sign)
        })
    }
}

fn landings() -> impl Iterator<Item = Landing> {
    (1..=LEVELS).flat_map(|level| (0..SIDES).map(move |side| Landing { level, side }))
}

/// A flight's four top corners: rim edge and inner edge at its foot, then at its head.
struct Flight {
    foot: [Vec3; 2],
    head: [Vec3; 2],
}

fn flights() -> Vec<Flight> {
    let mut out = Vec::new();
    for a in landings().filter(|a| a.level < LEVELS) {
        let rim = if a.level % 2 == 1 {
            Rim::Outer
        } else {
            Rim::Atrium
        };
        for (b, sign) in a.above() {
            out.push(Flight {
                foot: [0., a.flight_m()].map(|w| a.corner(rim, sign, w)),
                head: [0., b.flight_m()].map(|w| b.corner(rim, -sign, w)),
            });
        }
    }
    out
}

/// The flights from the plaza to the first landings, on every side but the lift's.
fn plaza_flights() -> impl Iterator<Item = Flight> {
    (0..SIDES).filter(|&side| side != LIFT_SIDE).map(|side| {
        let top = Landing { level: 1, side };
        let out = Vec2::from_angle(top.bearing());
        // As wide as the landing's atrium edge, so no rim shows beside the top step.
        let across = out.perp() * top.radii()[1] * HALF_SPAN.sin();
        let edge = top.radii()[1] * HALF_SPAN.cos();
        let ends = |r: f32, y: f32| [point(out * r - across, y), point(out * r + across, y)];
        Flight {
            foot: ends(2.7, PLAZA),
            head: ends(edge, deck_y(1)),
        }
    })
}

/// The structure's faces, gathered by material.
#[derive(Default)]
struct Steelwork {
    copper: Builder,
    soffit: Builder,
    steel: Builder,
    deck: Builder,
    rail: Builder,
}

impl Steelwork {
    /// The skin between matching sections at two ends of a piece. Each strip `k` runs from
    /// section point `k` to the next, and `strip` names its material.
    fn skin(&mut self, a: &[Vec3], b: &[Vec3], strips: &[Strip]) {
        let mid = a.iter().chain(b).copied().sum::<Vec3>() / (a.len() + b.len()) as f32;
        for (k, strip) in strips.iter().enumerate() {
            let j = (k + 1) % a.len();
            let quad = [a[k], a[j], b[j], b[k]];
            let out = quad.iter().copied().sum::<Vec3>() / 4. - mid;
            let part = match strip {
                Strip::Copper => &mut self.copper,
                Strip::Soffit => &mut self.soffit,
                Strip::Steel => &mut self.steel,
                Strip::Deck => &mut self.deck,
            };
            // The strips twist where the rim widens from one level to the next.
            face(part, &[quad[0], quad[1], quad[2]], out);
            face(part, &[quad[0], quad[2], quad[3]], out);
        }
    }
    fn landing(&mut self, a: Landing) {
        let w = a.flight_m();
        let section = |sign: f32| {
            let at = |rim, inset: f32, drop: f32| a.corner(rim, sign, inset) - Vec3::Y * drop;
            [
                at(Rim::Outer, 0., 0.),
                at(Rim::Outer, 0., EDGE),
                at(Rim::Outer, w * 0.6, KEEL),
                at(Rim::Outer, w, BELLY),
                at(Rim::Atrium, w, BELLY),
                at(Rim::Atrium, w * 0.6, KEEL),
                at(Rim::Atrium, 0., EDGE),
                at(Rim::Atrium, 0., 0.),
            ]
        };
        use Strip::*;
        let [lo, hi] = [-1., 1.].map(section);
        self.skin(
            &lo,
            &hi,
            &[Copper, Soffit, Soffit, Steel, Soffit, Soffit, Copper, Deck],
        );
        let along = hi[0] - lo[0];
        face(&mut self.steel, &lo, -along);
        face(&mut self.steel, &hi, along);
    }
    fn flight(&mut self, f: &Flight) {
        let section = |[rim, inner]: [Vec3; 2]| {
            [
                rim,
                rim - Vec3::Y * EDGE,
                rim.lerp(inner, 0.6) - Vec3::Y * KEEL,
                inner - Vec3::Y * BELLY,
                inner,
            ]
        };
        use Strip::*;
        self.skin(
            &section(f.foot),
            &section(f.head),
            &[Copper, Soffit, Soffit, Steel, Deck],
        );
    }
    /// The treads and risers, whose nosings stand over the flight's sloping deck.
    fn steps(&mut self, f: &Flight) {
        let rise = Vec3::Y * (f.head[0].y - f.foot[0].y) / STEPS as f32;
        let at = |edge: usize, k: usize| f.foot[edge].lerp(f.head[edge], k as f32 / STEPS as f32);
        let back = (f.foot[0] - f.head[0]).with_y(0.);
        for k in 0..STEPS {
            let [a, b] = [at(0, k), at(1, k)];
            face(&mut self.deck, &[a, b, b + rise, a + rise], back);
            let [c, d] = [at(0, k + 1), at(1, k + 1)];
            face(&mut self.deck, &[a + rise, b + rise, d, c], Vec3::Y);
        }
    }
    /// A balustrade along an edge: a handrail, and at close range its glazing bars.
    fn rail(&mut self, a: Vec3, b: Vec3, bars: bool) {
        let up = Vec3::Y * RAIL_M;
        wire(&mut self.rail, a + up, b + up, 0.06);
        if bars {
            let n = ((b - a).length() / 1.6).round().max(1.) as usize;
            for k in 0..=n {
                let p = a.lerp(b, k as f32 / n as f32);
                wire(&mut self.rail, p, p + up, 0.025);
            }
        }
    }
    /// A pier from the plaza to the underside of a first landing.
    fn pier(&mut self, a: Landing) {
        let plan = |[outer, atrium]: [f32; 2], span: f32, y: f32| {
            [(outer, -1.), (outer, 1.), (atrium, 1.), (atrium, -1.)]
                .map(|(r, sign)| point(Vec2::from_angle(a.bearing() + sign * span) * r, y))
        };
        let foot = plan([7.6, 5.4], HALF_SPAN * 1.2, PLAZA - 0.1);
        let [outer, atrium] = a.radii();
        let head = plan([outer - 0.5, atrium + 0.3], HALF_SPAN * 0.9, deck_y(1) - 1.);
        use Strip::*;
        self.skin(&foot, &head, &[Soffit, Steel, Steel, Steel]);
    }
    fn into_model(self, m: &mut Model) {
        for (colour, b) in [
            (COPPER, self.copper),
            (SOFFIT, self.soffit),
            (STEEL, self.steel),
            (DECK, self.deck),
            (RAIL, self.rail),
        ] {
            m.part(colour).append_shifted(&b, Vec3::ZERO);
        }
    }
}

/// What a strip of the skin is made of.
#[derive(Clone, Copy)]
enum Strip {
    Copper,
    Soffit,
    Steel,
    Deck,
}

/// Boxes along a flight and its balustrades, turned with it, so the lattice's openings stay clear.
fn flight_colliders(m: &mut Model, f: &Flight) {
    const PIECES: usize = 3;
    let mid = |[a, b]: [Vec3; 2]| (a + b) * 0.5;
    let (foot, head) = (mid(f.foot), mid(f.head));
    let step = (head - foot) / PIECES as f32;
    let run = step.xz();
    let width = (f.foot[0] - f.foot[1]).length();
    for k in 0..PIECES {
        let c = foot + step * (k as f32 + 0.5);
        m.colliders.push(super::super::models::Collider {
            shell: None,
            yaw: -run.to_angle(),
            centre: c + Vec3::Y * (RAIL_M - BELLY) * 0.5,
            half: Vec3::new(run.length(), step.y + RAIL_M + BELLY, width) * 0.5,
        });
    }
}

/// A landing's boxes: its outer and atrium halves, each as wide as the deck there.
fn landing_colliders(m: &mut Model, a: Landing) {
    let [outer, atrium] = a.radii();
    let quarter = (outer - atrium) * 0.25;
    for r in [outer - quarter, atrium + quarter] {
        let at = Vec2::from_angle(a.bearing()) * r;
        m.colliders.push(super::super::models::Collider {
            shell: None,
            yaw: -a.bearing(),
            centre: point(at, deck_y(a.level) - BELLY * 0.5),
            half: Vec3::new(quarter, BELLY * 0.5, r * HALF_SPAN.sin()),
        });
    }
}

/// The lift: two curved tubes leaning with the atrium's edge, and its cab.
fn lift(s: &mut Site, work: &mut Steelwork) {
    let out = Vec2::from_angle(
        Landing {
            level: 1,
            side: LIFT_SIDE,
        }
        .bearing(),
    );
    let path: Vec<Vec3> = std::iter::once(point(out * 4.6, PLAZA))
        .chain((1..=LEVELS).map(|level| point(out * (RADII[level - 1][1] - 1.5), deck_y(level))))
        .collect();
    let stride = s.steps(1, 2, 8);
    let across = point(out.perp(), 0.);
    // One section at each stop, shared by the tube below it and the tube above.
    let section = |p: Vec3| {
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, z)| p + (point(out, 0.) * x + across * z) * 0.12)
    };
    let stops: Vec<Vec3> = path.iter().copied().step_by(stride).collect();
    for ends in stops.array_windows::<2>() {
        for side in [-1., 1.] {
            let [a, b] = ends.map(|p| section(p + across * 0.8 * side));
            work.skin(&a, &b, &[Strip::Steel; 4]);
        }
    }
    for (end, up) in [(stops[0], -Vec3::Y), (stops[stops.len() - 1], Vec3::Y)] {
        for side in [-1., 1.] {
            face(&mut work.steel, &section(end + across * 0.8 * side), up);
        }
    }
    if s.near() {
        let cab = path[7] - point(out * 1.2, 0.);
        s.block(DARK, [cab.x, cab.z, 1.9, 1.9], cab.y, cab.y + 2.5);
    }
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    (id == "newyorkcity-vessel").then(|| vessel(s))
}

fn vessel(s: &mut Site) {
    let mut work = Steelwork::default();
    let n = s.steps(40, 30, 20);
    let paving: Vec<_> = (0..n).map(|i| radial(i, n) * 23.4).collect();
    prism(s.m.part(PAVING), &paving, 0., PLAZA, false);
    s.m.collide(Vec3::Y * PLAZA * 0.5, Vec3::new(33., PLAZA, 33.));
    for a in landings() {
        work.landing(a);
        landing_colliders(&mut s.m, a);
        if a.level == 1 {
            work.pier(a);
        }
        if s.near() {
            for rim in [Rim::Outer, Rim::Atrium] {
                // The plaza's flights arrive through the first landings' atrium edge.
                if a.level > 1 || rim == Rim::Outer || a.side == LIFT_SIDE {
                    work.rail(a.corner(rim, -1., 0.), a.corner(rim, 1., 0.), s.full());
                }
            }
            for sign in [-1., 1.] {
                let [outer, atrium] = a.gap(sign);
                work.rail(outer, atrium, s.full());
            }
        }
    }
    for f in flights().into_iter().chain(plaza_flights()) {
        work.flight(&f);
        flight_colliders(&mut s.m, &f);
        if s.full() {
            work.steps(&f);
        }
        if s.near() {
            work.rail(f.foot[0], f.head[0], s.full());
            work.rail(f.foot[1], f.head[1], s.full());
        }
    }
    lift(s, &mut work);
    work.into_model(&mut s.m);
}

#[cfg(test)]
#[path = "vessel_tests.rs"]
mod tests;
