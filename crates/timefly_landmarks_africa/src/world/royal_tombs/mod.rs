//! The painted tombs of the Theban kings and queens, cut into the rock at their real size. The fly
//! goes in by a sunken court and a door, down a flight of steps, and through the chambers.
//!
//! In a tomb's frame `+x` runs into the rock. One list of halls ([`Mine`]) gives the walls the fly
//! bounces off and the rooms that hold it over their floors. What is seen is drawn apart, with flat
//! walls: level rooms as [`Cutting`]s, sloping ways as a [`Hall`] each ([`way_down`]), and the
//! paintings a hair before them ([`Side`]).
use super::super::carved::Cutting;
use super::super::mine::{Hall, Mine};
use super::super::models::Dusk;
use super::super::paintings::{Corner, PROUD_M, Painting};
use super::*;
use crate::Mouth;

mod nefertari;
mod tutankhamun;

/// The door's plane and the front of its wall, and where the way in starts behind it.
const FRONT_X: f32 = 8.0;
const START_X: f32 = 8.8;
/// The court before the door: its far end, half its width inside its walls and how deep it lies.
const COURT_X: f32 = -8.6;
const COURT_HALF_M: f32 = 5.3;
const CUT_M: f32 = 3.0;
/// The floor at the door.
const FLOOR_M: f32 = super::super::interiors::FLOOR_Y;

/// The bare plaster under the paint, the ceilings' blue, and the hewn floors and steps.
const PLASTER: Colour = [222, 210, 182];
const NIGHT_BLUE: Colour = [34, 58, 99];
const HEWN: Colour = [158, 139, 108];
const STEP: Colour = [198, 182, 150];
/// The court's walls, its floor and the chips banked over the way in.
const RUBBLE_WALL: Colour = [204, 184, 148];
const COURT: Colour = [196, 172, 132];
const CHIPS: Colour = [214, 194, 156];
/// Plaster laid where the paint is gone.
const LOST: Colour = [178, 160, 130];

const OIL: Vec3 = Vec3::new(1.0, 0.72, 0.42);
const ELECTRIC: Vec3 = Vec3::new(1.0, 0.90, 0.76);

/// The colours of a tomb's bare walls and ceilings.
type Skin = [Colour; 2];

/// The model of the tomb `id`.
pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        nefertari::ID => nefertari::build(s),
        tutankhamun::ID => tutankhamun::build(s),
        _ => None,
    }
}

/// Where the tomb `site` comes out of the ground.
pub(super) fn mouth(site: &str) -> Option<Mouth> {
    match site {
        nefertari::ID => Some(opening(&nefertari::landing(), &nefertari::steps())),
        tutankhamun::ID => Some(opening(&tutankhamun::landing(), &tutankhamun::steps())),
        _ => None,
    }
}

/// The ground left out over the landing behind the door and the steps down from it, until these
/// have gone under it.
fn opening(landing: &Hall, steps: &Hall) -> Mouth {
    let half = 0.5 * (landing.hi.z - landing.lo.z);
    let under = steps.lo.x + 0.42 * (steps.hi.x - steps.lo.x);
    let at = |x: f32| Vec3::new(x, FLOOR_M, 0.).as_dvec3();
    Mouth {
        ends: [at(START_X), at(under)],
        half_width_m: half + 0.5,
        height_m: landing.hi.y - landing.lo.y + 0.9,
    }
}

/// The open air before the door.
fn porch(landing: &Hall) -> Hall {
    let ground = 0.3;
    let from = 2.0;
    Hall {
        fall: -(landing.lo.y - ground) / (START_X - from),
        ..Hall::level(
            [from, START_X],
            [landing.lo.z, landing.hi.z],
            ground,
            landing.hi.y - landing.lo.y,
        )
    }
}

/// The court dug into the wadi's floor, the wall with the door at its end, and the chips banked
/// over the way in. From afar no more than that is drawn, the door dark.
fn court(s: &mut Site, landing: &Hall, wall: Colour) {
    let half = landing.hi.z;
    let head = CUT_M + 0.75;
    let door = [-half, half, landing.hi.y];
    s.with_finish(Finish::Plaster, |s| {
        let (along, across) = ([-7.4, 7.4], [FRONT_X, START_X]);
        super::super::interiors::wall(&mut s.0.m, wall, false, along, across, [-1., head], &[door]);
        for side in [-1., 1.] {
            let z = side * (COURT_HALF_M + 0.3);
            for i in 0..4 {
                let long = (FRONT_X - COURT_X) / 4.;
                let x = COURT_X + long * (i as f32 + 0.5);
                let top = 1.3 + 0.62 * i as f32;
                s.block(wall, [x, z, long, 0.6], -1., top);
            }
        }
        let floor = [
            0.5 * (COURT_X + FRONT_X),
            0.,
            FRONT_X - COURT_X,
            2. * COURT_HALF_M,
        ];
        s.block(COURT, floor, -0.5, FLOOR_M - 0.02);
        bank(s, landing);
    });
    if !s.full() {
        s.block(NIGHT, [START_X + 0.5, 0., 0.6, 2. * half], 0., landing.hi.y);
    }
}

/// Chips and dust heaped over the way in, which run out into the ground on every side.
fn bank(s: &mut Site, landing: &Hall) {
    let half = landing.hi.z;
    // Across it, from one foot over the crown to the other.
    let across = |x: f32| {
        let t = ((x - START_X) / 9.).clamp(0., 1.);
        let crown = CUT_M + 0.6 - 0.25 * t;
        [
            (-half - 6.2, -0.6),
            (-half - 1.6, crown - 0.35),
            (0., crown),
            (half + 1.6, crown - 0.35),
            (half + 6.2, -0.6),
        ]
        .map(|(z, y)| Vec3::new(x, y + if z.abs() > half + 6. { 2.4 * t } else { 0. }, z))
    };
    let part = s.0.m.part(COURT);
    let far = START_X + 9.;
    for i in 0..4 {
        let x = |k: usize| START_X + (far - START_X) * k as f32 / 4.;
        let (a, b) = (across(x(i)), across(x(i + 1)));
        for k in 0..4 {
            face(part, &[a[k], a[k + 1], b[k + 1], b[k]], Vec3::Y);
        }
    }
    let end = across(far);
    let foot = end.map(|p| p.with_y(-0.6));
    for k in 0..4 {
        face(part, &[end[k], end[k + 1], foot[k + 1], foot[k]], Vec3::X);
    }
}

/// The leaves of the door, the daylight that dies behind it, and the eye that beckons there.
fn dress(s: &mut Site, wood: Colour, landing: &Hall) {
    let gate = [[landing.lo.z, landing.hi.z, landing.hi.y]];
    s.0.m
        .hang_doors(wood, false, &gate, [FRONT_X + 0.4, 1.], FLOOR_M);
    s.0.m.dusk = Some(Dusk {
        mouth: Vec3::X * (START_X + 0.6),
        inward: Vec3::X,
        fade_m: 2.4,
    });
    s.0.m.tomb = true;
}

/// A tomb's level rooms, cut from the rock between `lo` and `hi`, their walls and ceilings in the
/// two colours of its `skin`. The boxes that stop the fly come from its [`Mine`].
fn hew(s: &mut Site, [lo, hi]: [Vec3; 2], rooms: &[[Vec3; 2]], [wall, roof]: Skin) {
    let mut m = Model::default();
    Cutting {
        lo,
        hi,
        rooms,
        courses: &[],
        skin: None,
    }
    .carve(&mut m, &|_, out| match out.y {
        y if y > 0.5 => HEWN,
        y if y < -0.5 => roof,
        _ => wall,
    });
    m.colliders.clear();
    s.0.m.extend(m);
}

/// The box a hall is cut out as.
fn cut_out(h: &Hall) -> [Vec3; 2] {
    [h.lo, h.hi]
}

/// The walls and ceiling of a way along `x` that may fall as it goes, in `count` steps with a slide
/// down their middle, and the wall round the narrower doors at its ends (`x` and the door's hall).
fn way_down(s: &mut Site, way: &Hall, count: usize, [wall, ceiling]: Skin, ends: &[(f32, Hall)]) {
    let high = way.hi.y - way.lo.y;
    let at = |x: f32, up: f32, z: f32| Vec3::new(x, way.floor(x) + up, z);
    let (x0, x1) = (way.lo.x, way.hi.x);
    // The steps lie under the slope that the walls follow.
    let foot = -way.fall * (x1 - x0) / count.max(1) as f32;
    for (z, out) in [(way.lo.z, Vec3::Z), (way.hi.z, Vec3::NEG_Z)] {
        let ring = [
            at(x0, foot, z),
            at(x1, foot, z),
            at(x1, high, z),
            at(x0, high, z),
        ];
        face(s.0.m.part(wall), &ring, out);
    }
    let roof = [
        (x0, way.lo.z),
        (x1, way.lo.z),
        (x1, way.hi.z),
        (x0, way.hi.z),
    ];
    let roof = roof.map(|(x, z)| at(x, high, z));
    face(s.0.m.part(ceiling), &roof, Vec3::NEG_Y);
    flight(s, way, count);
    for (x, door) in ends {
        let out = if (x - x0).abs() < 0.01 {
            Vec3::X
        } else {
            Vec3::NEG_X
        };
        let foot = way.floor(*x);
        let mut put = |z: [f32; 2], y: [f32; 2]| {
            if z[1] - z[0] > 0.01 && y[1] - y[0] > 0.01 {
                let ring = [(y[0], z[0]), (y[0], z[1]), (y[1], z[1]), (y[1], z[0])];
                face(
                    s.0.m.part(wall),
                    &ring.map(|(y, z)| Vec3::new(*x, y, z)),
                    out,
                );
            }
        };
        put([way.lo.z, door.lo.z], [foot, foot + high]);
        put([door.hi.z, way.hi.z], [foot, foot + high]);
        put([door.lo.z, door.hi.z], [door.hi.y, foot + high]);
    }
}

/// `count` steps down `way`, or its bare floor when there are none, with the slide down the middle
/// that the coffin went down on.
fn flight(s: &mut Site, way: &Hall, count: usize) {
    let (x0, x1) = (way.lo.x, way.hi.x);
    let run = (x1 - x0) / count.max(1) as f32;
    for i in 0..count.max(1) {
        let x = x0 + run * i as f32;
        // A step is level, a bare floor falls with its way.
        let top = |at: f32| way.floor(if count == 0 { at } else { x + run });
        let ring = [
            (x, way.lo.z),
            (x + run, way.lo.z),
            (x + run, way.hi.z),
            (x, way.hi.z),
        ];
        face(
            s.0.m.part(STEP),
            &ring.map(|(x, z)| Vec3::new(x, top(x), z)),
            Vec3::Y,
        );
        if count > 0 {
            let riser = way.floor(x);
            let ring = [
                (top(x), way.lo.z),
                (top(x), way.hi.z),
                (riser, way.hi.z),
                (riser, way.lo.z),
            ];
            face(
                s.0.m.part(HEWN),
                &ring.map(|(y, z)| Vec3::new(x, y, z)),
                Vec3::X,
            );
        }
    }
    if count > 0 {
        let mid = 0.5 * (way.lo.z + way.hi.z);
        let half = 0.17 * (way.hi.z - way.lo.z);
        let at = |x: f32, up: f32, z: f32| Vec3::new(x, way.floor(x) + up, z);
        let slide = [(x0, -half), (x1, -half), (x1, half), (x0, half)];
        let part = s.0.m.part(HEWN);
        face(part, &slide.map(|(x, z)| at(x, 0.02, mid + z)), Vec3::Y);
        for (z, out) in [(-half, Vec3::NEG_Z), (half, Vec3::Z)] {
            let ring = [(x0, 0.02), (x1, 0.02), (x1, -run), (x0, -run)];
            face(part, &ring.map(|(x, up)| at(x, up, mid + z)), out);
        }
    }
}

/// One side of a room as a picture lies on it: its foot at the left as one looks at it, the way to
/// the right, and its width and height. On a way down it falls by `fall` for each metre to the right.
#[derive(Clone, Copy)]
struct Side {
    foot: Vec3,
    right: Vec3,
    size: Vec2,
    fall: f32,
}

impl Side {
    const fn new(foot: [f32; 3], right: Vec3, size: [f32; 2]) -> Self {
        Self {
            foot: Vec3::from_array(foot),
            right,
            size: Vec2::from_array(size),
            fall: 0.,
        }
    }

    const fn falling(self, fall: f32) -> Self {
        Self { fall, ..self }
    }

    /// The way it looks.
    fn out(&self) -> Vec3 {
        self.right.cross(Vec3::Y)
    }

    /// The point `u` along it and `v` up it (m), `off` before it.
    fn at(&self, u: f32, v: f32, off: f32) -> Vec3 {
        self.foot + self.right * u + Vec3::Y * (v - self.fall * u) + self.out() * off
    }

    /// `picture`, or the part of it over `across` (shares of its width), all over this side but for
    /// `holes`: `[u0, u1, v0, v1]` (m).
    fn painted(&self, picture: &'static str, across: [f32; 2], holes: &[[f32; 4]]) -> Painting {
        let Vec2 { x: w, y: h } = self.size;
        let mut clear = vec![[0., w, 0., h]];
        for hole in holes {
            clear = clear.into_iter().flat_map(|r| without(r, *hole)).collect();
        }
        let mut sheets = clear.into_iter().map(|[u0, u1, v0, v1]| {
            Painting::sheet(picture, [1, 1], |s, t| {
                let (u, v) = (u0 + (u1 - u0) * s, v1 + (v0 - v1) * t);
                Corner {
                    at: self.at(u, v, PROUD_M),
                    out: self.out(),
                    uv: Vec2::new(across[0] + (across[1] - across[0]) * u / w, 1. - v / h),
                }
            })
        });
        let first = sheets.next().expect("some wall between the holes");
        sheets.fold(first, Painting::with)
    }

    /// Patches where the paint has fallen, `share` of this side's width in all, most of them low.
    fn worn(&self, s: &mut Site, seed: u32, share: f32, holes: &[[f32; 4]]) {
        let unit = |k: u32| super::super::parts::unit(seed, k);
        let count = (self.size.x * share * 3.6).round() as u32;
        for i in 0..count {
            let k = 40 * i;
            let r = 0.09 + 0.2 * unit(k) * unit(k + 4);
            let c = Vec2::new(
                self.size.x * (i as f32 + unit(k + 1)) / count as f32,
                0.06 + 0.42 * self.size.y * unit(k + 2) * unit(k + 3),
            );
            let n = 11;
            let ring: Vec<Vec2> = (0..n)
                .map(|j| {
                    let far = r * (0.62 + 0.6 * unit(k + 5 + j));
                    let p =
                        c + Vec2::from_angle(TAU * j as f32 / n as f32) * far * Vec2::new(1.35, 1.);
                    p.clamp(Vec2::splat(0.005), self.size - 0.005)
                })
                .collect();
            let hits = |h: &[f32; 4]| {
                ring.iter().any(|p| {
                    p.x > h[0] - 0.05 && p.x < h[1] + 0.05 && p.y > h[2] - 0.05 && p.y < h[3] + 0.05
                })
            };
            if holes.iter().any(hits) {
                continue;
            }
            let part = s.0.m.part(LOST);
            for j in 0..n as usize {
                let ring = [c, ring[j], ring[(j + 1) % n as usize]];
                if (ring[1] - ring[0]).perp_dot(ring[2] - ring[0]).abs() > 1e-4 {
                    face(
                        part,
                        &ring.map(|p| self.at(p.x, p.y, PROUD_M + 0.012)),
                        self.out(),
                    );
                }
            }
        }
    }
}

/// What is left of the rectangle `[u0, u1, v0, v1]` with `hole` cut out of it.
fn without([u0, u1, v0, v1]: [f32; 4], hole: [f32; 4]) -> Vec<[f32; 4]> {
    let (a0, a1) = (hole[0].max(u0), hole[1].min(u1));
    let (b0, b1) = (hole[2].max(v0), hole[3].min(v1));
    if a1 - a0 < 1e-3 || b1 - b0 < 1e-3 {
        return vec![[u0, u1, v0, v1]];
    }
    [
        [u0, a0, v0, v1],
        [a1, u1, v0, v1],
        [a0, a1, v0, b0],
        [a0, a1, b1, v1],
    ]
    .into_iter()
    .filter(|r| r[1] - r[0] > 1e-3 && r[3] - r[2] > 1e-3)
    .collect()
}

/// The picture `tile`, `size` metres square, over and over on the ceilings of `halls`.
fn starred(tile: &'static str, size: f32, halls: &[Hall]) -> Option<Painting> {
    let mut sheets = Vec::new();
    for h in halls {
        let high = h.hi.y - h.lo.y;
        let [nx, nz] = [h.hi.x - h.lo.x, h.hi.z - h.lo.z].map(|l| (l / size).ceil() as usize);
        for i in 0..nx * nz {
            let x0 = h.lo.x + size * (i % nx) as f32;
            let z0 = h.lo.z + size * (i / nx) as f32;
            let (x1, z1) = ((x0 + size).min(h.hi.x), (z0 + size).min(h.hi.z));
            sheets.push(Painting::sheet(tile, [1, 1], |s, t| {
                let (x, z) = (x0 + (x1 - x0) * s, z0 + (z1 - z0) * t);
                Corner {
                    at: Vec3::new(x, h.floor(x) + high - PROUD_M, z),
                    out: Vec3::NEG_Y,
                    uv: Vec2::new((x - x0) / size, (z - z0) / size),
                }
            }));
        }
    }
    sheets.into_iter().reduce(Painting::with)
}

/// A lamp that lights `hall`, burning on a stand from its floor.
fn lamp(s: &mut Site, hall: &Hall, colour: Vec3, [x, up, z]: [f32; 3], reach_m: f32) {
    let foot = hall.floor(x);
    mining::hang(&mut s.0, hall, colour, Vec3::new(x, foot + up, z), reach_m);
}
