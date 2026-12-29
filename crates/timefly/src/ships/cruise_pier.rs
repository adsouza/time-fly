//! The piers of the cruise ports ([`timefly_core::transport::cruise_berths`]) and the ships at
//! them. A pier is a concrete deck on piles with fenders, bollards and lamps, and a causeway to
//! the land where it stands off it. Ocean Circus has two striped ticket tents on each, and gangways
//! up to the ship in.
//!
//! They stand with the ferries' landings ([`super::boating`]). A ship at its pier is a
//! [`Moored`] one, marked [`Docked`].

use bevy::math::DVec2;
use bevy::prelude::*;
use timefly_core::maritime::harbours::Berth;
use timefly_core::maritime::shipped_vessels;
use timefly_core::region::grid::RegionGrid;
use timefly_core::terrain::blended_water;
use timefly_core::transport::cruise_berths::{CruiseBerth, DECK_M, FENDER_M, PIER_M, for_region};
use timefly_core::work::Checkpoint;
use timefly_geom::Builder;

use super::boating::Stage;
use super::craft::Finish;
use super::harbour::Moored;
use super::landing::{Axes, Model, Parts, built};
use super::{cruise, inside};

const CONCRETE: [u8; 3] = [176, 174, 168];
const SIDE: [u8; 3] = [138, 136, 131];
const RUBBER: [u8; 3] = [27, 28, 30];
const STEEL: [u8; 3] = [150, 156, 160];
const ROPE: [u8; 3] = [206, 196, 166];
const EDGE: [u8; 3] = [222, 186, 48];
const RED: [u8; 3] = [200, 34, 30];
const WHITE: [u8; 3] = [243, 244, 243];
const GOLD: [u8; 3] = [238, 158, 30];

/// The causeway's width (m), and how far from the land its deck starts down to the ground.
const CAUSEWAY_M: f32 = 11.0;
const RAMP_M: f32 = 26.0;
/// How far under the water the piles go (m).
const PILE_FOOT_M: f32 = -9.0;
/// The radius of a tent, its eaves and its peak over the pier (m).
const TENT_M: [f32; 3] = [4.6, 2.9, 8.2];
const PANELS: usize = 12;
/// Where the gangways are, as shares of the ship's half-length ahead of its middle.
const GANGWAYS: [f32; 2] = [-0.24, 0.45];

/// A ship at a cruise pier, which no ferry moves off.
#[derive(Component)]
pub struct Docked;

/// The cruise piers of the region of `grid`, and the ships at them.
pub async fn piers(
    grid: &RegionGrid,
    checkpoint: &mut impl Checkpoint,
) -> (Vec<Stage>, Vec<Moored>) {
    let (mut stages, mut ships) = (Vec::new(), Vec::new());
    for berth in for_region(&grid.spec) {
        let at = berth.ship_at();
        if !inside(at) {
            continue;
        }
        let level_m = blended_water(grid, at.x, at.y).level_m;
        let land_m = |p: DVec2| -blended_water(grid, p.x, p.y).thickness_m;
        let model = model(&berth, land_m);
        stages.push(Stage { model, level_m });
        ships.extend(ship(&berth, level_m));
        checkpoint.checkpoint().await;
    }
    (stages, ships)
}

/// The ship at `berth`; `None` where it lies empty.
fn ship(berth: &CruiseBerth, level_m: f32) -> Option<Moored> {
    let vessel = shipped_vessels()
        .iter()
        .position(|v| v.type_id == berth.ship.type_id)?;
    (!berth.empty).then(|| Moored {
        vessel,
        berth: Berth {
            at_m: berth.ship_at(),
            heading: berth.prow,
        },
        seed: u64::from(berth.seed),
        level_m: Some(level_m),
    })
}

/// The model of the pier at `berth`, where `land_m` is how high (m) the land stands out of the
/// water.
pub fn model(berth: &CruiseBerth, land_m: impl Fn(DVec2) -> f32) -> Model {
    let axes = Axes {
        at: Vec2::ZERO,
        ahead: berth.along().as_vec2(),
    };
    let half_m = berth.pier_length_m() as f32 / 2.0;
    let mut pier = Pier {
        axes,
        half_m,
        parts: Parts::default(),
        obstacles: Vec::new(),
    };
    pier.deck();
    pier.edge();
    for x in [-0.3, 0.3] {
        pier.tent(x * 2.0 * half_m);
    }
    if !berth.empty {
        let design = cruise::of_type(berth.ship.type_id).expect("a cruise ship");
        let deck_m = cruise::kit(design).form.deck_m;
        let beam_m = berth.ship.beam_m as f32;
        // Clear of the name on its side.
        let ahead = berth.prow.dot(berth.along()) as f32 * berth.ship.length_m as f32 / 2.0;
        for along in GANGWAYS {
            pier.gangway(along * ahead, deck_m);
        }
        pier.ropes(berth.ship.length_m as f32 / 2.0, beam_m, deck_m);
    }
    if let Some(ends) = berth.causeway() {
        let ground = land_m(ends[1]);
        let ends = ends.map(|p| (p - berth.middle).as_vec2());
        pier.causeway(ends, ground);
    }
    Model {
        at_m: berth.middle,
        parts: pier.parts.meshes(),
        obstacles: pier.obstacles,
    }
}

/// A pier while it is built, on the berth's own axes.
struct Pier {
    axes: Axes,
    half_m: f32,
    parts: Parts,
    obstacles: Vec<timefly_core::flight::obstacles::Obstacle>,
}

/// A slab from `y[0]` up to `y[1]`.
fn slab(b: &mut Builder, x: [f32; 2], y: [f32; 2], z: [f32; 2]) {
    let [low, high] = [0, 1].map(|k| Vec3::new(x[k], y[k], z[k]));
    b.cuboid((low + high) / 2.0, high - low, Quat::IDENTITY);
}

impl Pier {
    fn put(&mut self, finish: Finish, colour: [u8; 3], f: impl FnOnce(&mut Builder)) {
        self.parts.place(&self.axes, finish, colour, &built(f));
    }

    fn deck(&mut self) {
        let half = self.half_m;
        let across = [-PIER_M, 0.0];
        self.put(Finish::Matte, CONCRETE, |b| {
            slab(b, [-half, half], [DECK_M - 0.12, DECK_M], across);
        });
        self.put(Finish::Matte, SIDE, |b| {
            let under = [0.35 - PIER_M, -0.35];
            slab(
                b,
                [0.35 - half, half - 0.35],
                [DECK_M - 1.5, DECK_M - 0.12],
                under,
            );
            let rows = (2.0 * half / 14.0) as usize;
            for k in 0..=rows {
                let x = (half - 2.0) * (2.0 * k as f32 / rows as f32 - 1.0);
                for z in [-PIER_M + 1.6, -PIER_M / 2.0, -1.6] {
                    let head = Vec3::new(x, DECK_M - 1.4, z);
                    b.prism(head.with_y(PILE_FOOT_M), head, 0.55);
                }
            }
        });
        self.obstacles.push(self.axes.solid(
            Vec3::new(0.0, DECK_M / 2.0, -PIER_M / 2.0),
            Vec3::new(half, DECK_M / 2.0, PIER_M / 2.0),
        ));
    }

    /// What stands along the pier's edges: the yellow line, fenders, bollards and lamps.
    fn edge(&mut self) {
        let half = self.half_m;
        let along = |pitch: f32| {
            let n = (2.0 * half / pitch) as usize;
            (0..n).map(move |k| (k as f32 + 0.5) * 2.0 * half / n as f32 - half)
        };
        self.put(Finish::Matte, EDGE, |b| {
            slab(b, [-half, half], [DECK_M, DECK_M + 0.03], [-0.75, -0.35]);
        });
        self.put(Finish::Matte, RUBBER, |b| {
            let r = FENDER_M as f32 / 2.0 - 0.1;
            for x in along(26.0) {
                let mid = Vec3::new(x, 0.9, r + 0.1);
                b.prism(mid - Vec3::X * 2.4, mid + Vec3::X * 2.4, r);
            }
            for x in along(18.0) {
                let foot = Vec3::new(x, DECK_M, -1.1);
                b.prism(foot, foot + Vec3::Y * 0.6, 0.24);
                b.prism(foot + Vec3::Y * 0.5, foot + Vec3::Y * 0.75, 0.38);
            }
        });
        self.put(Finish::Metal, STEEL, |b| {
            for x in along(36.0) {
                let foot = Vec3::new(x, DECK_M, 0.8 - PIER_M);
                let head = foot + Vec3::Y * 9.0;
                b.prism(foot, head, 0.11);
                b.prism(head, head + Vec3::new(0.0, 0.3, 2.2), 0.07);
            }
        });
        self.put(Finish::White, WHITE, |b| {
            for x in along(36.0) {
                let lamp = Vec3::new(x, DECK_M + 9.25, 3.0 - PIER_M);
                b.cuboid(lamp, Vec3::new(0.5, 0.16, 1.1), Quat::IDENTITY);
            }
        });
    }

    /// A round tent in red and white panels, a gold ball on its pole.
    fn tent(&mut self, x: f32) {
        let foot = Vec3::new(x, DECK_M, 0.4 - PIER_M / 2.0 - 1.6);
        let [radius, eaves, peak] = TENT_M;
        let round = |k: usize, r: f32, y: f32| {
            let (sin, cos) = (std::f32::consts::TAU * k as f32 / PANELS as f32).sin_cos();
            foot + Vec3::new(cos * r, y, sin * r)
        };
        let rings = [
            (0.92 * radius, 0.0),
            (0.92 * radius, eaves),
            (1.06 * radius, eaves - 0.35),
            (0.45 * radius, 0.55 * (eaves + peak)),
            (0.03, peak),
        ];
        for (turn, finish, colour) in [(0, Finish::Maroon, RED), (1, Finish::White, WHITE)] {
            self.put(finish, colour, |b| {
                for k in (turn..PANELS).step_by(2) {
                    for pair in rings.windows(2) {
                        let [(r0, y0), (r1, y1)] = [pair[0], pair[1]];
                        let corners = [
                            round(k + 1, r0, y0),
                            round(k, r0, y0),
                            round(k, r1, y1),
                            round(k + 1, r1, y1),
                        ];
                        b.add(&corners, &[[0, 1, 2], [0, 2, 3]]);
                    }
                }
            });
        }
        self.put(Finish::Matte, GOLD, |b| {
            let top = foot + Vec3::Y * peak;
            b.prism(top - Vec3::Y * 0.2, top + Vec3::Y * 1.2, 0.06);
            timefly_geom::oval(b, top + Vec3::Y * 1.4, Vec3::splat(0.35));
        });
        self.obstacles.push(self.axes.solid(
            foot + Vec3::Y * eaves,
            Vec3::new(0.8 * radius, eaves, 0.8 * radius),
        ));
    }

    /// A gangway that climbs along the pier to a door in the ship's side, `deck_m` its deck's height.
    fn gangway(&mut self, x: f32, deck_m: f32) {
        let door = Vec3::new(x, (0.52 * deck_m).max(DECK_M + 0.6), FENDER_M as f32 + 0.1);
        let head = door.with_z(-1.7);
        let foot = Vec3::new(x + 4.0 + 2.6 * (door.y - DECK_M), DECK_M, -1.7);
        let slope = |lift: f32, z: f32| [foot, head].map(|p| p + Vec3::new(0.0, lift, z));
        self.put(Finish::Metal, STEEL, |b| {
            for z in [-0.9, 0.9] {
                for lift in [0.0, 1.1] {
                    let [a, c] = slope(lift, z);
                    b.prism(a, c, 0.07);
                }
            }
            for z in [-1.0, 1.0] {
                for x in [-1.0, 1.0] {
                    let post = head + Vec3::new(x, 0.0, z);
                    b.prism(post.with_y(DECK_M), post, 0.12);
                }
            }
        });
        self.put(Finish::Matte, CONCRETE, |b| {
            let [a, c] = slope(0.05, 0.0);
            let side = Vec3::Z * 0.85;
            let thick = Vec3::Y * 0.1;
            b.add(
                &[a - side, c - side, c + side, a + side],
                &[[0, 2, 1], [0, 3, 2]],
            );
            let under = [a - side, c - side, c + side, a + side].map(|p| p - thick);
            b.add(&under, &[[0, 1, 2], [0, 2, 3]]);
        });
        // The covered bridge over the water, under a red roof.
        let z = [head.z - 1.1, door.z];
        self.put(Finish::White, WHITE, |b| {
            slab(b, [x - 1.2, x + 1.2], [door.y - 0.2, door.y + 1.0], z);
            for x in [x - 1.1, x + 1.1] {
                for k in 0..4 {
                    let z = z[0] + 0.1 + (z[1] - z[0] - 0.2) * k as f32 / 3.0;
                    let post = Vec3::new(x, door.y + 1.0, z);
                    b.prism(post, post + Vec3::Y * 1.3, 0.06);
                }
            }
        });
        self.put(Finish::Maroon, RED, |b| {
            slab(
                b,
                [x - 1.45, x + 1.45],
                [door.y + 2.3, door.y + 2.5],
                [z[0] - 0.2, z[1]],
            );
        });
        self.obstacles.push(self.axes.solid(
            Vec3::new(x, door.y + 1.1, (z[0] + z[1]) / 2.0),
            Vec3::new(1.4, 1.5, (z[1] - z[0]) / 2.0),
        ));
    }

    /// The mooring lines at both ends of a ship `half_l` half its length.
    fn ropes(&mut self, half_l: f32, beam_m: f32, deck_m: f32) {
        let end = self.half_m - 1.2;
        self.put(Finish::Matte, ROPE, |b| {
            for side in [-1.0, 1.0] {
                for (from, to) in [(0.0, 0.9), (4.0, 0.84), (56.0, 0.82)] {
                    let bollard = Vec3::new(side * (end - from), DECK_M + 0.5, -1.1);
                    let aboard = Vec3::new(
                        side * to * half_l,
                        0.86 * deck_m,
                        FENDER_M as f32 + 0.5 * beam_m,
                    );
                    b.prism(bollard, aboard, 0.05);
                }
            }
        });
    }

    /// The causeway between `ends`, about the pier's middle, down to `ground` over the water.
    fn causeway(&mut self, ends: [Vec2; 2], ground: f32) {
        let long = ends[0].distance(ends[1]);
        let axes = Axes {
            at: ends[0],
            ahead: (ends[1] - ends[0]) / long,
        };
        let half = CAUSEWAY_M / 2.0;
        let flat = (long - RAMP_M).max(0.0);
        // The ramp goes on under the ground, so that no step shows.
        let low = (ground - 0.2).clamp(0.6, DECK_M + 2.0);
        let rise = |x: f32| DECK_M + (low - DECK_M) * ((x - flat) / (long - flat)).max(0.0);
        let stops = [-0.3, flat, long];
        let deck = built(|b| {
            for pair in stops.windows(2) {
                let [a, c] = [pair[0], pair[1]];
                let at = |x: f32, z: f32, down: f32| Vec3::new(x, rise(x) - 0.02 - down, z);
                let ring = |x: f32| {
                    [
                        at(x, -half, 0.0),
                        at(x, half, 0.0),
                        at(x, half, 1.2),
                        at(x, -half, 1.2),
                    ]
                };
                let points = [ring(a), ring(c)].concat();
                let mut tris = Vec::new();
                for k in 0..4 {
                    let j = (k + 1) % 4;
                    tris.extend([[k, j, 4 + j], [k, 4 + j, 4 + k]]);
                }
                b.add(&points, &tris);
            }
        });
        self.parts.place(&axes, Finish::Matte, CONCRETE, &deck);
        let piles = built(|b| {
            let rows = (long / 14.0) as usize;
            for k in 1..=rows {
                let x = k as f32 * long / (rows + 1) as f32;
                for z in [-0.7 * half, 0.7 * half] {
                    let head = Vec3::new(x, rise(x) - 1.1, z);
                    b.prism(head.with_y(PILE_FOOT_M), head, 0.5);
                }
            }
        });
        self.parts.place(&axes, Finish::Matte, SIDE, &piles);
        let rails = built(|b| {
            for z in [-half + 0.2, half - 0.2] {
                for pair in stops.windows(2) {
                    let [a, c] = [pair[0], pair[1]].map(|x| Vec3::new(x, rise(x), z));
                    for y in [0.6, 1.1] {
                        b.prism(a + Vec3::Y * y, c + Vec3::Y * y, 0.05);
                    }
                }
                for k in 0..=(long / 6.0) as usize {
                    let x = k as f32 * 6.0;
                    let post = Vec3::new(x, rise(x) - 0.1, z);
                    b.prism(post, post + Vec3::Y * 1.2, 0.05);
                }
            }
        });
        self.parts.place(&axes, Finish::Metal, STEEL, &rails);
        self.obstacles.push(axes.solid(
            Vec3::new(long / 2.0, DECK_M / 2.0, 0.0),
            Vec3::new(long / 2.0, DECK_M / 2.0, half),
        ));
    }
}

/// How far from its middle a pier's parts reach at the most (m).
pub const REACH_M: f64 = 700.0;

/// How far a point of `model` is from its middle.
#[cfg(test)]
fn reach_m(model: &Model) -> f64 {
    use timefly_core::flight::obstacles::Obstacle;
    let corners = model.obstacles.iter().map(|o| match o {
        Obstacle::OrientedBox {
            centre_m, half_m, ..
        } => centre_m.xz().length() + f64::from(half_m.xz().length()),
        _ => 0.0,
    });
    corners.fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::geo::{geo_to_render, latlon_to_geo};
    use timefly_core::region::grid::RegionSpec;

    /// The berths of ports with every way ashore and every ship.
    fn berths() -> Vec<CruiseBerth> {
        let at = [
            (2026, 25.7765, -80.17),
            (2026, 20.51, -86.95),
            (2026, 18.462, -66.1098),
            (2026, -54.81, -68.30),
            (1974, 25.7765, -80.17),
        ];
        at.into_iter()
            .flat_map(|(year, lat, lon)| {
                let centre = geo_to_render(latlon_to_geo(lat, lon));
                for_region(&RegionSpec::new(centre, YearsBp::of_year(year), 7))
            })
            .collect()
    }

    fn points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no points");
        };
        p.iter().copied().map(Vec3::from).collect()
    }

    #[test]
    fn a_pier_is_light_and_stands_beside_its_ship() {
        let berths = berths();
        assert!(berths.len() > 12);
        assert!(berths.iter().any(|b| b.causeway().is_some()));
        assert!(berths.iter().any(|b| b.causeway().is_none()));
        for b in &berths {
            let model = model(b, |_| 1.5);
            let vertices: usize = model.parts.iter().map(|(_, m)| m.count_vertices()).sum();
            assert!(vertices < 30_000, "{vertices}");
            assert!(reach_m(&model) < REACH_M);
            for p in model.parts.iter().flat_map(|(_, m)| points(m)) {
                assert!(p.is_finite());
                let out = p.xz().as_dvec2().dot(b.out);
                // Only the ropes go aboard.
                assert!(out < FENDER_M + b.ship.beam_m * 0.51, "{p}");
            }
        }
    }

    /// The deck is solid to stand on, and nothing solid of the pier is in the ship's place.
    #[test]
    fn a_ship_lies_clear_of_the_pier() {
        for b in berths() {
            let model = model(&b, |_| 1.5);
            for along in [-0.4, 0.0, 0.4] {
                let ship = (b.ship_at() - b.middle) + b.along() * along * b.ship.length_m;
                for o in &model.obstacles {
                    assert!(o.ground_distance_m(ship) > b.ship.beam_m / 2.0 - 0.5);
                }
            }
        }
    }

    #[test]
    fn every_ship_at_berth_is_a_vessel_of_its_type() {
        for b in berths() {
            let Some(m) = ship(&b, 0.0) else {
                assert!(b.empty);
                continue;
            };
            let v = &shipped_vessels()[m.vessel];
            assert_eq!(v.type_id, b.ship.type_id);
            let hull = [v.hull.length_m, v.hull.beam_m, v.hull.draft_m];
            assert_eq!(hull, [b.ship.length_m, b.ship.beam_m, b.ship.draft_m]);
            assert!(m.berth.heading.is_normalized());
        }
    }

    /// Every ship at a berth is of a type that sailed at that date.
    #[test]
    fn the_ships_at_berth_sailed_then() {
        let mut seen = std::collections::BTreeSet::new();
        for (lat, lon) in [(25.7765, -80.17), (-54.81, -68.30), (-17.54, -149.57)] {
            for year in [1974, 1991, 2026] {
                let centre = geo_to_render(latlon_to_geo(lat, lon));
                let age = YearsBp::of_year(year);
                for b in for_region(&RegionSpec::new(centre, age, 7)) {
                    let types = &timefly_core::maritime::shipped_table().types;
                    let known = types.iter().find(|t| t.id == b.ship.type_id).unwrap();
                    assert!(age.0 <= known.era.0.0 && age.0 >= known.era.1.0);
                    seen.insert(b.ship.type_id);
                }
            }
        }
        assert!(seen.len() >= 5, "{seen:?}");
    }

    /// No ferry of New York sails through a cruise ship in port or its pier.
    #[test]
    fn ferries_keep_off_the_cruise_ships() {
        use timefly_core::maritime::ferries::{round, shipped_ferries};
        let table = shipped_ferries();
        let centre = geo_to_render(latlon_to_geo(40.72, -73.98));
        for year in [1974, 1991, 2026] {
            let spec = RegionSpec::new(centre, YearsBp::of_year(year), 7);
            let berths = for_region(&spec);
            assert!(berths.len() >= 2, "{year}");
            let basis = spec.frame().basis();
            let local = |at| {
                let (x, z) = basis.dir_to_local(geo_to_render(at))?;
                Some(DVec2::new(x, z))
            };
            let mut near = Vec::new();
            for route in &table.routes {
                let Some(vessel) = route.vessel(spec.snapshot) else {
                    continue;
                };
                let v = &shipped_vessels()[vessel];
                let mut unpaced = ();
                let way = round(table, route, &v.hull, v.speed_mps, local, &mut unpaced);
                let way = bevy::tasks::block_on(way).expect("in the region");
                for t in 0..way.lap_s as usize {
                    let (along, _) = way.travel(0, route.headway_s(), t as f64);
                    let at_m = way.pose(along, v.hull.length_m).at_m;
                    for (k, b) in berths.iter().enumerate() {
                        let off = at_m - b.ship_at();
                        let out = off.dot(b.out).abs() - b.ship.beam_m / 2.0;
                        let past = off.dot(b.along()).abs() - b.pier_length_m() / 2.0;
                        let apart_m = out.max(past) - v.hull.length_m / 2.0;
                        if apart_m <= 0.0 {
                            near.push(format!("{} at {t} s: {apart_m:.0} m, {k}", route.id));
                        }
                    }
                }
            }
            assert!(near.is_empty(), "{year}: {near:#?}");
        }
    }
}
