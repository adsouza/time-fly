//! The floating landings that harbour ferries call at ([`timefly_core::maritime::ferries`]): a
//! barge held by piles, most under a white roof, with gangways to the shore. The pier map has a
//! flat deck where some of them lie, so a barge's deck is a little higher and wider than that.
//! Double-enders come in to slips instead ([`slip`]).

use std::f32::consts::{PI, TAU};

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::GeoDir;
use timefly_core::maritime::ferries::{Barge, Landing, Roof, aligned};
use timefly_geom::{Builder, taper};

use super::craft::{Finish, Layers};
use super::slip;

/// A barge's deck and a gangway's floor over the water (m), a hand higher than the pier map's.
pub const DECK_M: f32 = 2.36;
/// How much wider a barge is all round than its measured roof and deck (m).
const FENDER_M: f32 = 0.35;
/// The eaves of a roof over the deck, and its rise (m).
const EAVES_M: f32 = 2.7;
const RISE_M: f32 = 0.55;
/// The tents' eaves and masts over the deck (m).
const TENT_M: [f32; 2] = [3.6, 11.0];
/// A pile's top over the water and its foot under it (m).
const PILE_M: [f32; 2] = [5.2, -7.0];
/// Rails stay open this far (m) to each side of a boat's bow or a gangway's foot.
const OPEN_M: f32 = 3.0;

const STEEL_HULL: [u8; 3] = [54, 66, 80];
const FLOOR: [u8; 3] = [158, 160, 158];
const EDGE: [u8; 3] = [222, 186, 48];
const RUBBER: [u8; 3] = [27, 28, 30];
const WHITE: [u8; 3] = [243, 244, 243];
const RAIL: [u8; 3] = [170, 176, 180];
const PILE: [u8; 3] = [70, 58, 50];
const SEAT: [u8; 3] = [48, 92, 146];

/// A landing's parts about its middle, `+y` up from the water, on the region's axes.
pub struct Model {
    /// The middle (region-local `(x, z)`).
    pub at_m: DVec2,
    pub parts: Vec<(Finish, Mesh)>,
    /// About the middle and the water's level.
    pub obstacles: Vec<Obstacle>,
}

/// A barge's own axes on the landing's: `+x` along it.
pub struct Axes {
    pub at: Vec2,
    pub ahead: Vec2,
}

impl Axes {
    pub fn out(&self, p: Vec3) -> Vec3 {
        let at = self.at + self.ahead * p.x + self.ahead.perp() * p.z;
        Vec3::new(at.x, p.y, at.y)
    }

    fn within(&self, p: Vec2) -> Vec2 {
        let d = p - self.at;
        Vec2::new(d.dot(self.ahead), d.dot(self.ahead.perp()))
    }

    fn yaw(&self) -> f32 {
        (-self.ahead.y).atan2(self.ahead.x)
    }

    pub fn solid(&self, centre: Vec3, half_m: Vec3) -> Obstacle {
        Obstacle::OrientedBox {
            centre_m: self.out(centre).as_dvec3(),
            half_m,
            yaw: self.yaw(),
        }
    }
}

/// The [`Layers`] of each finish, in [`Finish::ALL`]'s order.
#[derive(Default)]
pub struct Parts([Layers; Finish::ALL.len()]);

impl Parts {
    /// Adds `other`, built on `axes`.
    pub fn place(&mut self, axes: &Axes, finish: Finish, colour: [u8; 3], other: &Builder) {
        let k = Finish::ALL.iter().position(|f| *f == finish).unwrap();
        self.0[k].of(colour).append_with(other, |p| axes.out(p));
    }

    /// A mesh of each finish that has parts.
    pub fn meshes(&self) -> Vec<(Finish, Mesh)> {
        let each = Finish::ALL.into_iter().zip(&self.0);
        each.filter_map(|(f, l)| Some((f, l.mesh()?))).collect()
    }
}

pub fn built(f: impl FnOnce(&mut Builder)) -> Builder {
    let mut b = Builder::default();
    f(&mut b);
    b
}

/// A rail from `a` to `b` in 2 m lengths, without those that `open` says stand in a way.
fn rail(b: &mut Builder, a: Vec3, z: Vec3, open: impl Fn(Vec3) -> bool) {
    let n = (a.distance(z) / 2.0).round().max(1.0) as usize;
    for k in 0..n {
        let (from, to) = (
            a.lerp(z, k as f32 / n as f32),
            a.lerp(z, (k + 1) as f32 / n as f32),
        );
        if open((from + to) / 2.0) {
            continue;
        }
        for y in [0.55, 1.1] {
            b.prism(from + Vec3::Y * y, to + Vec3::Y * y, 0.03);
        }
        for foot in [from, to] {
            b.prism(foot, foot + Vec3::Y * 1.1, 0.035);
        }
    }
}

fn piles(parts: &mut Parts, obstacles: &mut Vec<Obstacle>, at: impl Iterator<Item = Vec2>) {
    let here = Axes {
        at: Vec2::ZERO,
        ahead: Vec2::X,
    };
    let (mut posts, mut caps) = (Builder::default(), Builder::default());
    let [top, foot] = PILE_M;
    for p in at {
        let up = |y: f32| Vec3::new(p.x, y, p.y);
        posts.prism(up(foot), up(top), 0.38);
        taper(&mut caps, up(top), up(top + 0.6), 0.42, 0.05);
        obstacles.push(Obstacle::Capsule {
            base_m: up(0.0).as_dvec3(),
            height_m: top + 0.5,
            radius_m: 0.4,
        });
    }
    parts.place(&here, Finish::Matte, PILE, &posts);
    parts.place(&here, Finish::White, WHITE, &caps);
}

/// The barge of `half` its size on `axes`, its rails open where `ways` lead aboard.
fn barge(parts: &mut Parts, axes: &Axes, half: Vec2, ways: &[Vec2]) {
    let long = half * 2.0;
    let mut put = |finish, colour, b: Builder| parts.place(axes, finish, colour, &b);
    put(
        Finish::Gloss,
        STEEL_HULL,
        built(|b| {
            let deep = 1.2;
            b.cuboid(
                Vec3::Y * ((DECK_M - 0.05 - deep) / 2.0),
                Vec3::new(long.x, DECK_M - 0.05 + deep, long.y),
                Quat::IDENTITY,
            );
        }),
    );
    let deck = |inset: f32, y: f32| {
        built(|b| {
            let size = Vec3::new(long.x - inset, 0.08, long.y - inset);
            b.cuboid(Vec3::Y * (y - 0.04), size, Quat::IDENTITY);
        })
    };
    put(Finish::Matte, EDGE, deck(0.1, DECK_M - 0.02));
    put(Finish::Matte, FLOOR, deck(1.1, DECK_M));
    put(
        Finish::Matte,
        RUBBER,
        built(|b| {
            for side in [-1.0, 1.0] {
                let mut fenders = |length: f32, at: &dyn Fn(f32) -> Vec3| {
                    let n = (length / 2.4).floor() as usize;
                    for k in 0..n {
                        let s = (k as f32 + 0.5) / n as f32 * length - length / 2.0;
                        b.cuboid(at(s), Vec3::new(0.45, 1.3, 0.45), Quat::IDENTITY);
                    }
                };
                fenders(long.x, &|s| Vec3::new(s, 1.45, side * half.y));
                fenders(long.y, &|s| Vec3::new(side * half.x, 1.45, s));
            }
        }),
    );
    let ways: Vec<Vec2> = ways.iter().map(|w| axes.within(*w)).collect();
    let open = |p: Vec3| ways.iter().any(|w| w.distance(p.xz()) < OPEN_M);
    put(
        Finish::Metal,
        RAIL,
        built(|b| {
            let c = half - 0.25;
            let ring = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)]
                .map(|(x, z)| Vec3::new(x * c.x, DECK_M, z * c.y));
            for k in 0..4 {
                rail(b, ring[k], ring[(k + 1) % 4], open);
            }
        }),
    );
}

/// Low white arches side by side along the barge, on posts, with benches under them.
fn arches(parts: &mut Parts, axes: &Axes, half: Vec2) {
    let (long, wide) = (half.x - 1.5, half.y - 0.7);
    let bays = (2.0 * long / 3.8).round().max(2.0);
    let eaves = DECK_M + EAVES_M;
    let roof = built(|b| {
        for (lift, flip) in [(0.0, 1.0), (-0.07, -1.0)] {
            b.sheet(1, bays as usize * 6, |s, t| {
                let arch = (s * bays * PI).sin().abs();
                Vec3::new(
                    (2.0 * s - 1.0) * long,
                    eaves + lift + RISE_M * arch,
                    (2.0 * t - 1.0) * wide * flip,
                )
            });
        }
        for side in [-1.0, 1.0] {
            // Gutters between the arches, and beams along the eaves.
            b.cuboid(
                Vec3::new(0.0, eaves - 0.08, side * wide),
                Vec3::new(2.0 * long, 0.22, 0.14),
                Quat::IDENTITY,
            );
        }
        for k in 0..=bays as usize {
            let x = (2.0 * k as f32 / bays - 1.0) * long;
            b.cuboid(
                Vec3::new(x, eaves - 0.06, 0.0),
                Vec3::new(0.16, 0.18, 2.0 * wide),
                Quat::IDENTITY,
            );
            for side in [-1.0, 1.0] {
                let foot = Vec3::new(x, DECK_M, side * (wide - 0.15));
                b.prism(foot, foot.with_y(eaves), 0.09);
            }
        }
    });
    parts.place(axes, Finish::White, WHITE, &roof);
    let benches = built(|b| {
        for k in [-1.0, 0.0, 1.0] {
            let at = Vec3::new(k * long * 0.55, DECK_M + 0.42, 0.0);
            b.cuboid(at, Vec3::new(3.0, 0.1, 0.5), Quat::IDENTITY);
            b.cuboid(
                at + Vec3::Y * 0.3,
                Vec3::new(3.0, 0.5, 0.06),
                Quat::IDENTITY,
            );
        }
    });
    parts.place(axes, Finish::Matte, SEAT, &benches);
}

/// White sails over three bays, two masts to a bay.
fn tents(parts: &mut Parts, axes: &Axes, half: Vec2) {
    let (long, wide) = (half.x - 2.0, half.y - 1.5);
    let [eaves, peak] = TENT_M;
    const BAYS: usize = 3;
    let bay = 2.0 * long / BAYS as f32;
    let sails = built(|b| {
        for k in 0..BAYS {
            let from = -long + bay * k as f32;
            b.sheet(20, 8, |s, t| {
                let ridge = 1.0 - (2.0 * s - 1.0).abs();
                let mast = 0.5 - 0.5 * (t * 2.0 * TAU).cos();
                let y = eaves + (peak - eaves) * ridge.powf(1.3) * (0.45 + 0.55 * mast);
                Vec3::new(from + bay * s, DECK_M + y, (2.0 * t - 1.0) * wide)
            });
        }
    });
    parts.place(axes, Finish::White, WHITE, &sails);
    let masts = built(|b| {
        for k in 0..BAYS {
            let x = -long + bay * (k as f32 + 0.5);
            for side in [-0.5, 0.5] {
                let foot = Vec3::new(x, DECK_M, side * wide);
                b.prism(foot, foot + Vec3::Y * (peak + 1.0), 0.18);
            }
        }
        for k in 0..=BAYS {
            let x = -long + bay * k as f32;
            for z in 0..=4 {
                let foot = Vec3::new(x, DECK_M, (z as f32 / 2.0 - 1.0) * wide);
                b.prism(foot, foot + Vec3::Y * eaves, 0.12);
            }
        }
    });
    parts.place(axes, Finish::Metal, RAIL, &masts);
}

/// The model of `landing` on the plane of `local`, where `ground` is how high (m) the land stands
/// out of the water; `None` where it is off the plane.
pub fn model(
    landing: &Landing,
    local: impl Fn(GeoDir) -> Option<DVec2>,
    ground: impl Fn(DVec2) -> f32,
) -> Option<Model> {
    let berths: Vec<DVec2> = landing
        .berths
        .iter()
        .map(|b| local(b.bow))
        .collect::<Option<_>>()?;
    let at_m = berths.iter().sum::<DVec2>() / berths.len() as f64;
    let near = |p: GeoDir| Some((local(p)? - at_m).as_vec2());
    let mut parts = Parts::default();
    let mut obstacles = Vec::new();
    let mut ways: Vec<Vec2> = berths.iter().map(|b| (*b - at_m).as_vec2()).collect();
    for g in &landing.gangways {
        ways.extend([near(g.from)?, near(g.to)?]);
    }
    let mut posts: Vec<Vec2> = landing
        .piles
        .iter()
        .map(|p| near(*p))
        .collect::<Option<_>>()?;
    for Barge {
        at,
        heading_deg,
        size_m,
        roof,
    } in &landing.barges
    {
        let (at, ahead) = aligned(&local, *at, *heading_deg)?;
        let axes = Axes {
            at: (at - at_m).as_vec2(),
            ahead: ahead.as_vec2(),
        };
        let half = Vec2::from_array(size_m.map(|m| m as f32 / 2.0)) + FENDER_M;
        barge(&mut parts, &axes, half, &ways);
        obstacles.push(axes.solid(
            Vec3::Y * (DECK_M / 2.0 - 0.5),
            Vec3::new(half.x, DECK_M / 2.0 + 0.5, half.y),
        ));
        if let Some(roof) = roof {
            let (eaves, over) = match roof {
                Roof::Arched => {
                    arches(&mut parts, &axes, half);
                    (EAVES_M, RISE_M)
                }
                Roof::Tented => {
                    tents(&mut parts, &axes, half);
                    (TENT_M[0], (TENT_M[1] - TENT_M[0]) * 0.7)
                }
            };
            obstacles.push(axes.solid(
                Vec3::Y * (DECK_M + eaves + over / 2.0),
                Vec3::new(half.x - 1.0, over / 2.0 + 0.1, half.y - 0.6),
            ));
        }
        // It rides up and down piles at its corners.
        let inset = Vec2::new(1.6, 0.42);
        for (x, z) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)] {
            let corner = Vec2::new(x * (half.x - inset.x), z * (half.y + inset.y));
            let p = axes.out(Vec3::new(corner.x, 0.0, corner.y)).xz();
            let clear = |w: &Vec2| w.distance(p) > OPEN_M + 2.0;
            if size_m[0] > 15.0 && ways.iter().all(clear) {
                posts.push(p);
            }
        }
    }
    for g in &landing.gangways {
        let (a, b) = (near(g.from)?, near(g.to)?);
        let axes = Axes {
            at: (a + b) / 2.0,
            ahead: (b - a).normalize_or(Vec2::X),
        };
        let (long, wide) = (a.distance(b), g.width_m as f32);
        let floor = built(|m| {
            m.cuboid(
                Vec3::Y * (DECK_M + 0.02),
                Vec3::new(long, 0.16, wide),
                Quat::IDENTITY,
            );
        });
        parts.place(&axes, Finish::Matte, FLOOR, &floor);
        // Its sides are trusses.
        let n = (long / 2.2).round().max(1.0) as usize;
        let sides = built(|m| {
            for side in [-1.0, 1.0] {
                let at = |s: f32, y: f32| {
                    Vec3::new((s - 0.5) * long, DECK_M + y, side * (wide / 2.0 - 0.05))
                };
                m.prism(at(0.0, 1.2), at(1.0, 1.2), 0.07);
                m.prism(at(0.0, 0.05), at(1.0, 0.05), 0.09);
                for k in 0..n {
                    let (s, e) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                    m.prism(at(s, 0.0), at(s, 1.2), 0.05);
                    m.prism(at(s, 0.05), at(e, 1.2), 0.04);
                }
                m.prism(at(1.0, 0.0), at(1.0, 1.2), 0.05);
            }
        });
        parts.place(&axes, Finish::White, WHITE, &sides);
        obstacles.push(axes.solid(
            Vec3::Y * (DECK_M + 0.5),
            Vec3::new(long / 2.0, 0.7, wide / 2.0),
        ));
    }
    piles(&mut parts, &mut obstacles, posts.into_iter());
    let floor_m = slip::floor_m(landing, &local, ground)?;
    for berth in &landing.berths {
        if let Some(one) = &berth.slip {
            let (bow, heading) = aligned(&local, berth.bow, berth.heading_deg)?;
            let axes = Axes {
                at: (bow - at_m).as_vec2(),
                ahead: -heading.as_vec2(),
            };
            slip::slip(&mut parts, &mut obstacles, &axes, one, floor_m);
        }
    }
    if let Some(house) = &landing.house {
        let (at, out) = aligned(&local, house.at, house.heading_deg)?;
        let axes = Axes {
            at: (at - at_m).as_vec2(),
            ahead: out.as_vec2(),
        };
        let doors: Vec<f32> = berths
            .iter()
            .map(|b| ((*b - at).as_vec2()).dot(axes.ahead.perp()))
            .collect();
        slip::house(&mut parts, &mut obstacles, &axes, house, floor_m, &doors);
    }
    Some(Model {
        at_m,
        parts: parts.meshes(),
        obstacles,
    })
}

/// `o` moved by `by`.
pub fn moved(o: &Obstacle, by: DVec3) -> Obstacle {
    let mut o = *o;
    match &mut o {
        Obstacle::Capsule { base_m, .. } => *base_m += by,
        Obstacle::OrientedBox { centre_m, .. } => *centre_m += by,
        _ => unreachable!("a landing is boxes and posts"),
    }
    o
}
