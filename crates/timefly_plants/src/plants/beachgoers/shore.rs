//! Where people are on a beach, and what they do there.
use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use timefly_core::deep_time::CalendarYear;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::hydrology::params::RIBBON_NONE_M;
use timefly_core::region::{biome::BiomeClass, grid::RegionGrid};
use timefly_core::settlement::bathing::bathed_in;
use timefly_core::settlement::city::footprint::covers;
use timefly_core::terrain::swash::swash_swing_m;
use timefly_core::terrain::{LodSettings, blended_height_m, blended_water, drawn_ground_m};
use timefly_core::vegetation::{
    lattice::TileRect,
    place::{biome_at, sandy_waterfront},
};
use timefly_people::bathers::{Act, Bather, Fashion, Kind};
use timefly_people::roll;

use crate::plants::{solids, tiles::PlantTiles};
use crate::scene::PlantView;
use crate::settlement::SettlementTiles;
use timefly_plant_models::beach::things::{Prop, What};

/// When beach volleyball began appearing on warm town beaches.
pub(super) const VOLLEYBALL_SINCE: CalendarYear = CalendarYear(1930);
/// Beaches are peopled in squares this large (m).
pub(super) const CELL_M: f64 = 48.0;
/// Clear half-footprint kept around a volleyball court (m) so bathers stay off the court.
const COURT_CLEAR_HALF_X_M: f64 = 10.5;
const COURT_CLEAR_HALF_Z_M: f64 = 6.5;
/// How steep the sand may be under a volleyball court (m/m), and how far any sample may deviate
/// from the fitted plane (m).
const COURT_STEEP: f32 = 0.085;
const COURT_FLAT_M: f32 = 0.15;
const COURT_TRIES: u64 = 12;
/// How far from its square's edge a party keeps, and from the next one (m).
const EDGE_M: f64 = 2.3;
const APART_M: f64 = 4.8;
/// How many spots in a square are tried.
const TRIES: u64 = 110;
/// The most parties of a square on the sand and in the sea, by how near a town is (m).
const BUSY: [(f64, [usize; 2]); 2] = [(250.0, [11, 6]), (900.0, [4, 2])];
/// How deep the sea is (m) where children play, where people stand, and where they swim.
const PLAY_M: [f32; 2] = [0.22, 0.52];
const STAND_M: [f32; 2] = [0.45, 1.25];
const SWIM_M: [f32; 2] = [1.5, 2.5];
/// How far (m) from the sand anybody bathes, and how that is looked for.
const FROM_SAND_M: f64 = 70.0;
const STEP_M: f64 = 5.0;
/// How steep sand may be to lie on, and how steep it is when nobody lies up and down it.
const STEEP: f32 = 0.2;
const TILTED: f32 = 0.05;

/// A volleyball court placed in a beach square, relative to the square's middle.
#[derive(Clone, Copy, Debug)]
pub(super) struct PlacedCourt {
    pub at: Vec3,
    pub yaw: f32,
    pub slope: Vec2,
    pub seed: u64,
    pub world_xz: DVec2,
}

impl PlacedCourt {
    /// Whether world point `p` falls inside the padded court rectangle.
    pub(super) fn covers(&self, p: DVec2, pad_x: f64, pad_z: f64) -> bool {
        let d = p - self.world_xz;
        let (s, c) = self.yaw.sin_cos();
        // Inverse of yaw rotation: axis = (cos yaw, -sin yaw), perp = (sin yaw, cos yaw).
        let lx = d.x * f64::from(c) - d.y * f64::from(s);
        let lz = d.x * f64::from(s) + d.y * f64::from(c);
        lx.abs() < pad_x && lz.abs() < pad_z
    }
}

/// The people of a square and what they brought, about `at`.
#[derive(Debug, Default)]
pub(super) struct Party {
    pub at: DVec3,
    pub bathers: Vec<Bather>,
    pub props: Vec<Prop>,
    pub volleyball: Option<PlacedCourt>,
}

/// Whether something else stands at a place; `None` while that isn't known.
type Taken<'a> = Box<dyn Fn(DVec2) -> Option<bool> + 'a>;
/// Whether a town is this near (m) to a place.
type NearTown<'a> = Box<dyn Fn(DVec2, f64) -> bool + 'a>;

/// A region's shore, as far as people look for a spot on it.
pub(super) struct Shore<'a> {
    pub grid: &'a RegionGrid,
    pub settings: &'a LodSettings,
    pub near_town: NearTown<'a>,
    pub taken: Taken<'a>,
    pub allow_volleyball: bool,
}

/// What a spot is good for.
enum Spot {
    /// Dry sand, and how it falls (m/m).
    Sand(Vec2),
    /// The sea, and how deep it is (m).
    Sea(f32),
}

impl<'a> Shore<'a> {
    /// The shore in view, or `None` while its towns are not known.
    pub fn of(
        v: &'a PlantView,
        settlements: &'a SettlementTiles,
        plants: Option<&'a PlantTiles>,
    ) -> Option<Self> {
        let source = settlements.source()?;
        std::sync::Arc::ptr_eq(&source.grid, &v.grid).then(|| Shore {
            grid: &v.grid,
            settings: &v.settings,
            near_town: Box::new(|p, far| {
                let dir = v.grid.spec.frame().local_to_dir(p.x, p.y);
                covers(&source.city_footprints, dir, far)
            }),
            taken: Box::new(move |p| {
                let rect = TileRect {
                    min_m: [p.x - 2.0, p.y - 2.0],
                    size_m: 4.0,
                };
                let field = settlements.field_for(rect, &v.grid)?;
                let stones = plants.map_or(vec![], |tiles| solids(tiles, p, 6.0));
                Some(
                    field.is_some_and(|f| f.reserved(p.x, p.y))
                        || (stones.iter()).any(|(at, r)| at.distance(p) < r + 1.6),
                )
            }),
            allow_volleyball: v.grid.spec.snapshot.year() >= VOLLEYBALL_SINCE,
        })
    }

    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(self.grid, self.settings, p.x, p.y, 0)
    }

    /// How the ground rises at `p` (m/m).
    fn rise(&self, p: DVec2) -> Vec2 {
        let h = |x: f64, z: f64| blended_height_m(self.grid, p.x + x, p.y + z);
        Vec2::new(h(1.5, 0.0) - h(-1.5, 0.0), h(0.0, 1.5) - h(0.0, -1.5)) / 3.0
    }

    /// How many parties there may be about `p` on the sand and in the sea.
    fn busy(&self, p: DVec2) -> [usize; 2] {
        let dir = self.grid.spec.frame().local_to_dir(p.x, p.y);
        let (lat, lon) = geo_to_latlon(render_to_geo(dir));
        if !bathed_in(lat, lon) {
            return [0; 2];
        }
        let near = |(far, _): &&(f64, _)| (self.near_town)(p, *far);
        BUSY.iter().find(near).map_or([0; 2], |b| b.1)
    }

    fn is_cold(&self, p: DVec2) -> bool {
        matches!(
            biome_at(self.grid, p.x, p.y),
            Some(BiomeClass::Boreal | BiomeClass::Tundra | BiomeClass::IceCap)
        )
    }

    /// Whether dry sand is near `p` in the sea, straight in to the shore.
    fn off_sand(&self, p: DVec2) -> bool {
        let mut at = p;
        for _ in 0..(FROM_SAND_M / STEP_M) as usize {
            let up = self.rise(at).normalize_or_zero();
            at += STEP_M * up.as_dvec2();
            if up == Vec2::ZERO || blended_height_m(self.grid, at.x, at.y) > 2.0 {
                return false;
            }
            if sandy_waterfront(self.grid, at.x, at.y) {
                return true;
            }
        }
        false
    }

    /// How deep the sea is at `p`, how high it stands, and how far the swash swings there.
    fn sea(&self, p: DVec2) -> Option<[f32; 3]> {
        let water = blended_water(self.grid, p.x, p.y);
        let still = f64::from(water.ribbon_m) >= RIBBON_NONE_M;
        let deep = water.level_m - self.ground(p);
        let swing = swash_swing_m(self.grid, p.x, p.y, &water);
        (still && deep > PLAY_M[0]).then_some([deep, water.level_m, swing])
    }

    fn spot(&self, p: DVec2) -> Option<Spot> {
        let h = blended_height_m(self.grid, p.x, p.y);
        if !(-3.5..2.0).contains(&h) {
            return None;
        }
        if sandy_waterfront(self.grid, p.x, p.y) {
            let rise = self.rise(p);
            return (rise.length() < STEEP).then_some(Spot::Sand(-rise));
        }
        let [deep, _, swing] = self.sea(p)?;
        let good = (PLAY_M[0]..PLAY_M[1]).contains(&deep) && safe_for_splash(deep, swing)
            || (STAND_M[0]..STAND_M[1]).contains(&deep) && safe_for_stand(deep, swing)
            || (SWIM_M[0]..SWIM_M[1]).contains(&deep);
        (good && self.off_sand(p)).then_some(Spot::Sea(deep))
    }

    /// Tries to place a single beach volleyball court inside square `cell`. Outer `Option` is
    /// `None` when occupancy isn't loaded yet.
    fn place_court(
        &self,
        low: DVec2,
        middle: DVec2,
        busy_sand: usize,
        seed: u64,
    ) -> Option<Option<PlacedCourt>> {
        if !self.allow_volleyball {
            return Some(None);
        }
        let chance = if busy_sand >= BUSY[0].1[0] {
            0.45
        } else {
            0.20
        };
        if roll(seed, 901) >= chance {
            return Some(None);
        }
        for k in 0..COURT_TRIES {
            let own = seed.wrapping_add(0x9b11 + (k << 16));
            let u = f64::from(roll(own, 1));
            let v = f64::from(roll(own, 2));
            let margin = COURT_CLEAR_HALF_X_M;
            let span = (CELL_M - 2.0 * margin).max(0.0);
            let p = low + margin + span * DVec2::new(u, v);
            let rise = self.rise(p);
            if rise.length() >= COURT_STEEP {
                continue;
            }
            let base_axis = if rise.length() < 0.015 {
                Vec2::from_angle(TAU * roll(own, 3))
            } else {
                rise.perp().normalize()
            };
            let jitter = 0.28 * (roll(own, 4) - 0.5);
            let axis = base_axis.rotate(Vec2::from_angle(jitter));
            let perp = axis.perp();
            let axis_d = axis.as_dvec2();
            let perp_d = perp.as_dvec2();

            let mut clear = true;
            for lx in [-9.0_f64, 0.0, 9.0] {
                for lz in [-5.0_f64, 0.0, 5.0] {
                    let q = p + axis_d * lx + perp_d * lz;
                    if !sandy_waterfront(self.grid, q.x, q.y)
                        || blended_height_m(self.grid, q.x, q.y) <= 0.25
                    {
                        clear = false;
                        break;
                    }
                    if (self.taken)(q)? {
                        clear = false;
                        break;
                    }
                }
                if !clear {
                    break;
                }
            }
            if !clear {
                continue;
            }

            let center_y = self.ground(p);
            let sx = (self.ground(p + axis_d * 8.0) - self.ground(p - axis_d * 8.0)) / 16.0;
            let sz = (self.ground(p + perp_d * 4.0) - self.ground(p - perp_d * 4.0)) / 8.0;
            let slope = Vec2::new(sx, sz);
            if slope.length() >= COURT_STEEP {
                continue;
            }
            let mut flat = true;
            for lx in [-9.0_f64, 0.0, 9.0] {
                for lz in [-5.0_f64, 0.0, 5.0] {
                    let q = p + axis_d * lx + perp_d * lz;
                    let expected = center_y + sx * lx as f32 + sz * lz as f32;
                    if (self.ground(q) - expected).abs() > COURT_FLAT_M {
                        flat = false;
                        break;
                    }
                }
                if !flat {
                    break;
                }
            }
            if !flat {
                continue;
            }
            return Some(Some(PlacedCourt {
                at: Vec3::new((p.x - middle.x) as f32, center_y, (p.y - middle.y) as f32),
                yaw: yaw(axis),
                slope,
                seed: own,
                world_xz: p,
            }));
        }
        Some(None)
    }

    /// The people of square `cell`, or `None` while what else is there isn't known.
    pub fn people(&self, cell: IVec2) -> Option<Party> {
        let low = cell.as_dvec2() * CELL_M;
        let middle = low + 0.5 * CELL_M;
        let mut left = self.busy(middle);
        if left == [0; 2] || self.is_cold(middle) {
            return Some(Party::default());
        }
        let seed = (u64::from(cell.x as u32) << 32 | u64::from(cell.y as u32)) ^ 0xbeac4;
        let volleyball = self.place_court(low, middle, left[0], seed)?;
        let mut party = Party {
            at: middle.extend(0.0).xzy(),
            volleyball,
            ..default()
        };
        let mut had: Vec<DVec2> = Vec::new();
        for k in 0..TRIES {
            let own = seed.wrapping_add(k << 20);
            let share = |salt| f64::from(roll(own, salt));
            let p = low + EDGE_M + (CELL_M - 2.0 * EDGE_M) * DVec2::new(share(1), share(2));
            if left == [0; 2] || had.iter().any(|q| q.distance(p) < APART_M) {
                continue;
            }
            if volleyball.is_some_and(|c| c.covers(p, COURT_CLEAR_HALF_X_M, COURT_CLEAR_HALF_Z_M)) {
                continue;
            }
            let Some(spot) = self.spot(p) else {
                continue;
            };
            let which = usize::from(matches!(spot, Spot::Sea(_)));
            if left[which] == 0 || (self.taken)(p)? {
                continue;
            }
            left[which] -= 1;
            had.push(p);
            let mut group = Group {
                shore: self,
                party: &mut party,
                p,
                seed: own,
            };
            match spot {
                Spot::Sand(fall) => group.on_the_sand(fall),
                Spot::Sea(deep) => group.in_the_sea(deep),
            }
        }
        Some(party)
    }
}

/// A few people who came together, about `p`.
struct Group<'a, 'b> {
    shore: &'b Shore<'a>,
    party: &'b mut Party,
    p: DVec2,
    seed: u64,
}

/// How someone or something is turned about the vertical that faces along `way`.
fn yaw(way: Vec2) -> f32 {
    (-way.y).atan2(way.x)
}

impl Group<'_, '_> {
    fn roll(&self, salt: u64) -> f32 {
        roll(self.seed, salt)
    }

    /// From the middle of the square to `off` the group's own.
    fn local(&self, off: Vec2, y: f32) -> Vec3 {
        let p = self.p + off.as_dvec2() - self.party.at.xz();
        Vec3::new(p.x as f32, y, p.y as f32)
    }

    fn add(&mut self, at: Vec3, way: Vec2, (act, kind): (Act, Kind)) {
        let n = self.party.bathers.len() as u64;
        self.party.bathers.push(Bather {
            at,
            yaw: yaw(way),
            act,
            kind,
            seed: self.seed.wrapping_add(7919 * (n + 1)),
            since: Fashion::Twenties,
        });
    }

    fn bring(&mut self, what: What, off: Vec2, up: f32, turn: Quat) {
        let ground = self.shore.ground(self.p + off.as_dvec2());
        let n = self.party.props.len() as u64;
        self.party.props.push(Prop {
            what,
            at: self.local(off, ground + up),
            turn,
            seed: self.seed.wrapping_add(104_729 * (n + 1)),
        });
    }

    /// People on their towels, where the sand falls along `fall`.
    fn on_the_sand(&mut self, fall: Vec2) {
        let kind = self.roll(11);
        // Their feet to the sea, or level if it is steep.
        let aside = 1.1 * (self.roll(12) - 0.5);
        let sea = fall.normalize_or(Vec2::from_angle(TAU * self.roll(13)));
        let way = if fall.length() < TILTED {
            sea.rotate(Vec2::from_angle(aside))
        } else {
            sea.rotate(Vec2::from_angle(FRAC_PI_2 + 0.2 * aside))
        };
        let side = way.perp();
        let many = match kind {
            ..0.28 => 1,
            ..0.76 => 2,
            _ => 3,
        };
        let shaded = self.roll(14) < 0.5;
        for k in 0..many {
            let off = side * 1.12 * (k as f32 - 0.5 * (many as f32 - 1.0))
                + way * 0.24 * (self.roll(20 + k) - 0.5);
            self.lie(
                off,
                way.rotate(Vec2::from_angle(0.16 * (self.roll(30 + k) - 0.5))),
                k,
            );
        }
        let head = -way * 1.05 + side * (0.56 * f32::from(u8::from(many != 2)));
        if shaded {
            let lean = Quat::from_rotation_arc(
                Vec3::Y,
                Vec3::new(0.14 * way.x, 1.0, 0.14 * way.y).normalize(),
            );
            let turn = lean * Quat::from_rotation_y(TAU * self.roll(15));
            self.bring(What::Umbrella, head, 0.0, turn);
        }
        if self.roll(16) < 0.5 {
            let off = side * (0.62 + 0.56 * many as f32) - way * 0.5;
            let turn = Quat::from_rotation_y(TAU * self.roll(17));
            self.bring(What::Bag, off, 0.0, turn);
        }
    }

    /// Someone on a towel along `way`, `off` the group's middle; one in six towels is empty.
    fn lie(&mut self, off: Vec2, way: Vec2, k: u64) {
        let (shore, p) = (self.shore, self.p);
        let ground = |far: Vec2| shore.ground(p + (off + far).as_dvec2());
        let side = way.perp();
        // The towel lies as the sand does.
        let ahead = (ground(0.8 * way) - ground(-0.8 * way)) / 1.6;
        let across = (ground(0.35 * side) - ground(-0.35 * side)) / 0.7;
        let x = Vec3::new(way.x, ahead, way.y).normalize();
        let z = Vec3::new(side.x, across, side.y).normalize();
        let y = z.cross(x).normalize();
        let turn = Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)));
        self.bring(What::Towel, off, 0.02, turn);
        if k > 0 && self.roll(40 + k) < 0.17 {
            return;
        }
        let at = self.local(off, ground(Vec2::ZERO) + 0.03);
        let small = k > 0 && self.roll(50 + k) < 0.3;
        let kind = if small { Kind::Child } else { Kind::Basker };
        self.add(at, way, (Act::Bask, kind));
    }

    /// People in the sea where it is `deep`.
    fn in_the_sea(&mut self, deep: f32) {
        let r = self.roll(11);
        let way = Vec2::from_angle(TAU * self.roll(12));
        if deep < PLAY_M[1] && r < 0.75 {
            for side in [-0.95, 0.95] {
                let splash = |deep| (Act::Splash { deep }, Kind::Child);
                self.wade(side * way, -side * way, PLAY_M, splash);
            }
        } else if deep < STAND_M[1] {
            let many = 1 + (3.0 * self.roll(13)) as usize;
            for k in 0..many {
                let from = way.rotate(Vec2::from_angle(TAU * k as f32 / many as f32));
                let kind = if k > 0 && deep < 0.7 && self.roll(14 + k as u64) < 0.5 {
                    Kind::Child
                } else {
                    Kind::Adult
                };
                let depths = [0.15, STAND_M[1] + 0.1];
                self.wade(0.8 * from, -from, depths, |deep| {
                    (Act::Stand { deep }, kind)
                });
            }
        } else {
            let act = match r {
                ..0.5 => Act::Round {
                    radius: 1.3 + 0.7 * self.roll(13),
                },
                ..0.75 => Act::Float,
                _ => Act::Tread,
            };
            self.wade(Vec2::ZERO, way, [1.3, 3.0], |_| (act, Kind::Adult));
        }
    }

    /// Someone in the sea, if it is as deep as they like there (at both ends of the swash when
    /// standing or splashing on the bed).
    fn wade(
        &mut self,
        off: Vec2,
        way: Vec2,
        [lo, hi]: [f32; 2],
        what: impl Fn(f32) -> (Act, Kind),
    ) {
        let there = self.shore.sea(self.p + off.as_dvec2());
        if let Some([deep, level, swing]) = there
            && (lo..hi).contains(&deep)
        {
            let (act, kind) = what(deep);
            let safe = match act {
                Act::Splash { .. } => safe_for_splash(deep, swing),
                Act::Stand { .. } => safe_for_stand(deep, swing),
                _ => true,
            };
            if safe {
                self.add(self.local(off, level), way, (act, kind));
            }
        }
    }
}

/// Whether splashing children stay wet at the swash trough and unsubmerged at its crest.
fn safe_for_splash(deep: f32, swing: f32) -> bool {
    deep - swing >= 0.10 && deep + swing <= 0.65
}

/// Whether standing bathers stay wet at the swash trough and chest-deep or less at its crest.
fn safe_for_stand(deep: f32, swing: f32) -> bool {
    deep - swing >= 0.10 && deep + swing <= 1.15
}
