//! A settlement tile's wind turbines and windmills ([`timefly_core::settlement::wind`]): the
//! mapped ones where they really stand, before anything else is laid out, and those that a
//! village had to grind its grain, on the highest open ground beside it, and the pumps out in the
//! country, after everything else.
use std::sync::{Arc, OnceLock};

use timefly_core::deep_time::YearsBp;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::wind::wind_axis;
use timefly_core::settlement::field::Round;
use timefly_core::settlement::layout::{Layout, OrientedRect};
use timefly_core::settlement::sites::{drawn_water, layout_radius_m, seed_unit_at};
use timefly_core::settlement::wind::pumps;
use timefly_core::settlement::wind::villages::{Custom, custom, kind_at};
use timefly_core::settlement::wind::{Engine, Mill, Standing, standing_in};
use timefly_core::settlement::{Site, SiteOrigin};
use timefly_core::terrain::drawn_ground_m;
use timefly_core::vegetation::place::{near_drawn_water, open_country};

use crate::prelude::*;
use crate::survey::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};
use crate::wind_models::{HUB_AHEAD, LOOKS, SEA_FOOT_M, windmill};

/// Half the side (m) of the ground that a windmill keeps clear, and a turbine.
const MILL_HALF_M: f64 = 9.0;
const TURBINE_HALF_M: f64 = 11.0;
/// Trees keep this far (m) from a windmill, whose miller needs the wind.
const MILL_WIND_M: f64 = 90.0;
/// A building this small (m across) at a mapped windmill is the mill itself.
const OWN_BUILDING_M: f64 = 27.0;
/// Two windmills stand at least this far apart (m).
const MILLS_APART_M: f64 = 95.0;
/// The steepest ground (rise over run) that a village builds its mill on.
const STEEPEST: f32 = 0.24;
/// How far (m) beyond the last house a village looks for a place, and in how many directions.
const BEYOND_M: [f64; 4] = [28.0, 60.0, 110.0, 190.0];
const DIRECTIONS: usize = 16;

const STREAM_TURN: u32 = 0x4d11;
const STREAM_PLACE: u32 = 0x4d12;
const STREAM_FACING: u32 = 0x4d13;
const STREAM_LOOK: u32 = 0x4d14;
const STREAM_TURNS: u32 = 0x4d15;
const STREAM_PACE: u32 = 0x4d16;

/// How fast (m/s) the tips of a turbine's blades go.
const TIP_MS: f32 = 72.0;
/// The share of the turbines that turn, of the windmills in their time, and of those today.
const TURBINES_TURN: f64 = 0.92;
const MILLS_TURN: f64 = 0.75;
const MILLS_TURN_TODAY: f64 = 0.4;

/// A turbine or a windmill on the drawn ground (region-local).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Placed {
    /// Its foot. One at sea has the water's level.
    pub at: Vec3,
    pub engine: Engine,
    /// A turbine's hub height and rotor diameter (m).
    pub hub_m: f32,
    pub rotor_m: f32,
    pub at_sea: bool,
    /// Turned by this about y, its +X looks into the wind.
    pub yaw: f32,
    /// Whether a turbine's blades have red bands for aircraft to see, as the tall ones of
    /// Germany and its neighbours do.
    pub banded: bool,
    /// Which of its kind's models a windmill has.
    pub look: usize,
    pub seed: u32,
}

impl Placed {
    /// Whether the wind turns it now, in the present day or before.
    pub fn turns(&self, today: bool) -> bool {
        let share = match self.engine {
            Engine::Turbine | Engine::Lattice => TURBINES_TURN,
            Engine::Mill(_) if today => MILLS_TURN_TODAY,
            Engine::Mill(_) => MILLS_TURN,
        };
        self.unit(STREAM_TURNS) < share
    }

    /// How fast (radians a second) a turbine turns; for a windmill, the share of its model's
    /// speed.
    pub fn pace(&self) -> f32 {
        let own = 0.85 + 0.3 * self.unit(STREAM_PACE) as f32;
        match self.engine {
            Engine::Turbine | Engine::Lattice => own * TIP_MS / (self.rotor_m / 2.),
            Engine::Mill(_) => own,
        }
    }

    fn unit(&self, stream: u32) -> f64 {
        seed_unit_at(self.seed, stream, 0)
    }

    /// The radius (m) of a turbine's tower at its foot, and half a lattice one's width.
    pub fn tower_m(&self) -> f32 {
        match self.engine {
            Engine::Lattice => 0.065 * self.hub_m,
            _ => 0.5 + 0.0175 * self.hub_m,
        }
    }

    /// How high (m) over [`Placed::at`] a turbine's tower begins.
    pub fn tower_from_m(&self) -> f32 {
        if self.at_sea {
            SEA_FOOT_M.min(0.4 * self.hub_m)
        } else {
            0.
        }
    }

    /// Where a turbine's rotor is, from its foot, before it is turned by [`Placed::yaw`].
    pub fn hub(&self) -> Vec3 {
        Vec3::new(HUB_AHEAD * self.rotor_m / 2., self.hub_m, 0.)
    }

    /// The boxes of its parts that stand still: their middles from [`Placed::at`] and half
    /// sizes, before it is turned.
    fn solid(&self) -> Vec<(Vec3, Vec3)> {
        if let Engine::Mill(mill) = self.engine {
            return mill_solid(mill, self.look).to_vec();
        }
        let foot = self.tower_m();
        let head = foot
            * if self.engine == Engine::Lattice {
                0.32
            } else {
                0.6
            };
        let tall = self.hub_m / TOWER_BOXES as f32;
        let mut out: Vec<_> = (0..TOWER_BOXES)
            .map(|k| {
                let up = (k as f32 + 0.5) / TOWER_BOXES as f32;
                let half = 0.9 * (foot + (head - foot) * up);
                (Vec3::Y * up * self.hub_m, Vec3::new(half, tall / 2., half))
            })
            .collect();
        let r = self.rotor_m / 2.;
        out.push((
            Vec3::new(-0.07 * r + HUB_AHEAD * r * 0.4, self.hub_m, 0.),
            Vec3::new(0.12, 0.038, 0.034) * r,
        ));
        out
    }

    /// Its colliders, but for what turns.
    pub fn obstacles(&self) -> impl Iterator<Item = Obstacle> + use<> {
        let turn = Quat::from_rotation_y(self.yaw);
        let Placed { at, yaw, .. } = *self;
        self.solid()
            .into_iter()
            .map(move |(middle, half_m)| Obstacle::OrientedBox {
                centre_m: at.as_dvec3() + (turn * middle).as_dvec3(),
                half_m,
                yaw,
            })
    }

    fn ground(&self) -> DVec2 {
        DVec2::new(self.at.x.into(), self.at.z.into())
    }

    /// The ground round it that trees leave to the wind: a middle (region-local) and a radius (m).
    pub fn open_round(&self) -> Option<Round> {
        let radius = match self.engine {
            Engine::Mill(mill) if mill.pumps() => return None,
            Engine::Mill(_) => MILL_WIND_M,
            _ => (0.35 * f64::from(self.rotor_m)).clamp(15., 45.),
        };
        Some((self.ground().to_array(), radius))
    }

    fn is_mill(&self) -> bool {
        matches!(self.engine, Engine::Mill(_))
    }
}

const TOWER_BOXES: usize = 5;

/// The boxes of the model of a `mill`, by its look.
fn mill_solid(mill: Mill, look: usize) -> &'static [(Vec3, Vec3)] {
    type Solid = OnceLock<Vec<(Vec3, Vec3)>>;
    static SOLIDS: [[Solid; LOOKS]; Mill::ALL.len()] =
        [const { [const { OnceLock::new() }; LOOKS] }; Mill::ALL.len()];
    SOLIDS[mill as usize][look].get_or_init(|| windmill(mill, look).solid)
}

/// The yaw at which +X of an `engine` in the region of `source` looks into the wind. Each errs a
/// little its own way; the walls of a mill with upright vanes were built for the wind.
fn facing(source: &SettlementSource, engine: Engine, seed: u32) -> f32 {
    let toward = wind_axis(&source.grid.spec.frame()).0;
    let errs: f64 = match engine {
        Engine::Turbine | Engine::Lattice => 0.12,
        Engine::Mill(Mill::Panemone) => 0.,
        Engine::Mill(_) => 0.3,
    };
    let own = errs * (2. * seed_unit_at(seed, STREAM_FACING, 0) - 1.);
    (toward.y.atan2(-toward.x) + own) as f32
}

fn paints_bands((lat, lon): (f64, f64)) -> bool {
    (46.4..55.1).contains(&lat) && (6.0..24.2).contains(&lon)
}

/// Which of its models an `engine` has: its country's.
fn look_of(engine: Engine, (lat, lon): (f64, f64), seed: u32) -> usize {
    let Engine::Mill(mill) = engine else {
        return 0;
    };
    // The British Isles, and the English colonies in America and Australia.
    let english = (lat > 49.8 && (-11. ..1.9).contains(&lon)) || lon < -30. || lat < -10.;
    let looks: &[usize] = match (mill, english) {
        (Mill::Post, true) => &[1],
        (Mill::Post, false) => &[0, 2],
        (Mill::Smock, true) => &[3],
        (Mill::Tower, true) => &[1, 2],
        (Mill::Tower, false) => &[0],
        _ => &[0, 1, 2],
    };
    let roll = (seed_unit_at(seed, STREAM_LOOK, 0) * looks.len() as f64) as usize;
    looks[roll.min(looks.len() - 1)]
}

fn square(at: DVec2, half: f64) -> OrientedRect {
    OrientedRect {
        centre: at.to_array(),
        half: [half; 2],
        yaw: 0.,
    }
}

fn faces(rect: &OrientedRect) -> [[DVec2; 3]; 2] {
    let [a, b, c, d] = rect.corners().map(DVec2::from);
    [[a, b, c], [a, c, d]]
}

fn reserve(survey: &mut Survey, rect: &OrientedRect) {
    let ground = Arc::make_mut(&mut survey.generated_only);
    for face in faces(rect) {
        ground.insert(face);
    }
}

fn on_rails(source: &SettlementSource, rect: &OrientedRect) -> bool {
    let rails = source.rails.as_ref();
    rails.is_some_and(|r| r.overlaps_footprint(rect.centre, rect.half, rect.yaw))
}

/// Stands `it` on the drawn ground or water; `None` where a landmark, an airport or a railway
/// has its place.
fn stood(source: &SettlementSource, it: &Standing) -> Option<Placed> {
    let DVec2 { x, y: z } = it.at;
    let half = match it.engine {
        Engine::Mill(_) => MILL_HALF_M,
        _ => it.rotor_m as f64 / 20.,
    };
    if source.works.reserved(x, z) || on_rails(source, &square(it.at, half)) {
        return None;
    }
    let ground = drawn_ground_m(&source.grid, &source.settings, x, z, 0);
    let water = drawn_water(&source.grid, x, z);
    let mill = matches!(it.engine, Engine::Mill(_));
    let y = match water {
        // A mill at the water's edge has its own bit of bank.
        Some(level) if mill => level.max(ground) + 0.4,
        Some(level) => level,
        None => ground,
    };
    Some(Placed {
        at: Vec3::new(x as f32, y, z as f32),
        engine: it.engine,
        hub_m: it.hub_m,
        rotor_m: it.rotor_m,
        at_sea: water.is_some() && !mill,
        yaw: facing(source, it.engine, it.seed),
        banded: !mill
            && it.hub_m + it.rotor_m / 2. > 100.
            && paints_bands(present_place(source, it.at)),
        look: look_of(it.engine, present_place(source, it.at), it.seed),
        seed: it.seed,
    })
}

/// Stands the mapped turbines and windmills in the tile `key`, and keeps their ground, and that
/// of the ones just outside it, from everything made up.
pub fn lay_mapped(source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
    let spec = &source.grid.spec;
    let tile = key.rect();
    let lo = DVec2::from(tile.min_m) - MILLS_APART_M;
    let hi = DVec2::from(tile.min_m) + tile.size_m + MILLS_APART_M;
    for it in standing_in(&spec.frame().basis(), spec.snapshot, lo, hi) {
        let Some(placed) = stood(source, &it) else {
            continue;
        };
        if placed.at_sea {
            // Nothing else stands there.
        } else if placed.is_mill() {
            stand_mill(survey, it.at);
        } else {
            reserve(survey, &square(it.at, TURBINE_HALF_M));
        }
        if tile.contains(it.at.x, it.at.y) {
            survey.wind.push(placed);
        }
    }
}

fn stand_mill(survey: &mut Survey, at: DVec2) {
    let rect = square(at, MILL_HALF_M);
    reserve(survey, &rect);
    let mills = Arc::make_mut(&mut survey.mills);
    for face in faces(&rect) {
        mills.insert(face);
    }
}

/// Whether the outline of a mapped building from `lo` to `hi` is that of a windmill which
/// already stands there.
pub fn is_a_mills(survey: &Survey, lo: DVec2, hi: DVec2) -> bool {
    let middle = (lo + hi) / 2.;
    !survey.mills.is_empty()
        && (hi - lo).max_element() < OWN_BUILDING_M
        && survey.mills.near(middle.x, middle.y, 0.1)
}

/// Stands a windmill in place of the outline from `lo` to `hi`, which a dated survey says is
/// one, if it has the size of one.
pub fn stand_surveyed(
    source: &SettlementSource,
    owns: bool,
    survey: &mut Survey,
    [lo, hi]: [DVec2; 2],
    seed: u32,
) -> bool {
    if (hi - lo).max_element() >= OWN_BUILDING_M {
        return false;
    }
    let at = (lo + hi) / 2.;
    let (lat, lon) = present_place(source, at);
    let year = source.grid.spec.snapshot.year();
    let it = Standing {
        at,
        engine: Engine::Mill(kind_at(year, lat, lon, seed)),
        hub_m: 0.,
        rotor_m: 0.,
        seed,
    };
    let Some(placed) = stood(source, &it) else {
        return false;
    };
    stand_mill(survey, at);
    if owns {
        survey.wind.push(placed);
    }
    true
}

fn present_place(source: &SettlementSource, at: DVec2) -> (f64, f64) {
    let dir = source.grid.spec.frame().local_to_dir(at.x, at.y);
    geo_to_latlon(render_to_geo(dir))
}

/// Gives the villages of the tile their windmills, where and when they had them.
pub fn lay_villages(source: &SettlementSource, sites: &[(Site, Layout)], survey: &mut Survey) {
    let age: YearsBp = source.grid.spec.snapshot;
    let basis = source.grid.spec.frame().basis();
    for (site, layout) in sites {
        if site.city || matches!(site.origin, SiteOrigin::Skyline(_) | SiteOrigin::Fabric(_)) {
            continue;
        }
        let Some(centre) = basis.dir_to_local(site.centre).map(DVec2::from) else {
            continue;
        };
        let (lat, lon) = present_place(source, centre);
        let Some(custom) = custom(age, lat, lon) else {
            continue;
        };
        beside(source, survey, custom, centre, (site, layout));
    }
}

/// Stands the pumps of the tile's open country, clear of its villages.
pub fn lay_pumps(
    source: &SettlementSource,
    key: SettlementTileKey,
    sites: &[(Site, Layout)],
    survey: &mut Survey,
) {
    let spec = &source.grid.spec;
    let basis = spec.frame().basis();
    let lo = DVec2::from(key.rect().min_m);
    let found = pumps::sites_in(&basis, spec.snapshot, lo, lo + key.rect().size_m);
    if found.is_empty() {
        return;
    }
    let villages: Vec<(DVec2, f64)> = sites
        .iter()
        .filter_map(|(site, layout)| {
            let at = basis.dir_to_local(site.centre).map(DVec2::from)?;
            Some((at, layout_radius_m(layout) + 2. * MILL_HALF_M))
        })
        .collect();
    let nowhere = Layout::default();
    for site in found {
        let stands = |at: &DVec2| {
            let ground = open_ground(source, survey, &nowhere, *at, *at)?;
            let clear = villages.iter().all(|(v, r)| v.distance(*at) > *r)
                && survey
                    .wind
                    .iter()
                    .all(|w| w.ground().distance(*at) > MILLS_APART_M.min(site.apart_m * 0.4));
            (clear && ground <= site.below_m && open_country(&source.grid, at.x, at.y))
                .then_some((*at, ground))
        };
        // A mill that drains a polder stands on a bank if there is one near.
        let mut places = vec![site.pump.at];
        if site.below_m < f32::MAX {
            let ways =
                (0..8).map(|k| DVec2::from_angle(f64::from(k) * std::f64::consts::FRAC_PI_4));
            let about = ways.flat_map(|way| [60., 140.].map(|r| site.pump.at + way * r));
            let bank = |p: &DVec2| near_drawn_water(&source.grid, p.x, p.y);
            let banks: Vec<_> = about.filter(bank).collect();
            places.splice(0..0, banks);
        }
        let Some((at, ground)) = places.iter().find_map(stands) else {
            continue;
        };
        let mut placed = Placed {
            at: Vec3::new(at.x as f32, ground, at.y as f32),
            engine: site.pump.engine,
            hub_m: 0.,
            rotor_m: 0.,
            at_sea: false,
            yaw: facing(source, site.pump.engine, site.pump.seed),
            banded: false,
            look: look_of(site.pump.engine, present_place(source, at), site.pump.seed),
            seed: site.pump.seed,
        };
        // The tall kind with a gallery stood in towns, to grind.
        if placed.engine == Engine::Mill(Mill::Smock) && placed.look == 0 {
            placed.look = 1;
        }
        reserve(survey, &square(at, MILL_HALF_M));
        survey.wind.push(placed);
    }
}

/// Stands a village's mills on the highest places free beside it.
fn beside(
    source: &SettlementSource,
    survey: &mut Survey,
    custom: Custom,
    centre: DVec2,
    (site, layout): (&Site, &Layout),
) {
    let mills = custom.mills(site);
    if mills.is_empty() {
        return;
    }
    let turn = seed_unit_at(site.seed, STREAM_TURN, 0);
    let edge = layout_radius_m(layout);
    let mut places: Vec<(f64, Placed)> = Vec::new();
    for (ring, beyond) in BEYOND_M.into_iter().enumerate() {
        for k in 0..DIRECTIONS {
            let angle = (k as f64 + turn) / DIRECTIONS as f64 * std::f64::consts::TAU;
            let offset = DVec2::from_angle(angle) * (edge + beyond);
            let at = centre + offset;
            let Some(ground) = open_ground(source, survey, layout, at, offset) else {
                continue;
            };
            let seed = (ring * DIRECTIONS + k) as u64;
            // On the level any place does, but the nearer the better.
            let taste = 2.5 * seed_unit_at(site.seed, STREAM_PLACE, seed) - beyond / 40.;
            let placed = Placed {
                at: Vec3::new(at.x as f32, ground, at.y as f32),
                engine: Engine::Mill(Mill::Post),
                hub_m: 0.,
                rotor_m: 0.,
                at_sea: false,
                yaw: 0.,
                banded: false,
                look: 0,
                seed: 0,
            };
            places.push((f64::from(ground) + taste, placed));
        }
    }
    places.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut places = places.into_iter().map(|(_, p)| p);
    for (mill, seed) in mills {
        let clear = |p: &Placed| {
            let mills = survey.wind.iter().filter(|w| w.is_mill());
            mills
                .map(|w| w.ground().distance(p.ground()))
                .all(|d| d > MILLS_APART_M)
        };
        let Some(place) = places.find(clear) else {
            return;
        };
        let engine = Engine::Mill(mill);
        reserve(survey, &square(place.ground(), MILL_HALF_M));
        survey.wind.push(Placed {
            engine,
            yaw: facing(source, engine, seed),
            look: look_of(engine, present_place(source, place.ground()), seed),
            seed,
            ..place
        });
    }
}

/// The ground's height at `at` (`offset` from its village's centre), where a mill can stand.
fn open_ground(
    source: &SettlementSource,
    survey: &Survey,
    layout: &Layout,
    at: DVec2,
    offset: DVec2,
) -> Option<f32> {
    let rect = square(at, MILL_HALF_M);
    let taken = source.works.reserved(at.x, at.y)
        || on_rails(source, &rect)
        || survey.blocks.overlaps(&rect)
        || survey.ground.overlaps(&rect)
        || survey.lanes.overlaps(&rect)
        || survey.generated_only.overlaps(&rect)
        || survey.wayleaves.overlaps(&rect)
        || survey.planted_only.overlaps(&rect)
        || on_a_track(layout, offset);
    let points = std::iter::once(at).chain(rect.corners().map(DVec2::from));
    if taken
        || points
            .clone()
            .any(|p| drawn_water(&source.grid, p.x, p.y).is_some())
    {
        return None;
    }
    let height = |p: DVec2| drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
    let (low, high) = points
        .map(height)
        .fold((f32::MAX, f32::MIN), |(l, h), y| (l.min(y), h.max(y)));
    let run = (2. * MILL_HALF_M * std::f64::consts::SQRT_2) as f32;
    (high - low < STEEPEST * run).then(|| height(at))
}

fn on_a_track(layout: &Layout, at: DVec2) -> bool {
    layout.paths.iter().any(|path| {
        let clear = path.width_m / 2. + 5.;
        path.points.windows(2).any(|ends| {
            let [a, b] = [ends[0], ends[1]].map(DVec2::from);
            let along = (b - a).length_squared().max(1e-9);
            let t = ((at - a).dot(b - a) / along).clamp(0., 1.);
            a.lerp(b, t).distance(at) < clear
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_in;
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::city::playgrounds::overlaps;

    fn mapped(lat: f64, lon: f64, height: f32, year: i32) -> Vec<Survey> {
        let source = flat_source_in(lat, lon, height, CalendarYear(year));
        [(-1, -1), (0, -1), (-1, 0), (0, 0)]
            .map(|(ix, iz)| {
                let mut survey = Survey::default();
                lay_mapped(&source, SettlementTileKey { ix, iz }, &mut survey);
                survey
            })
            .into()
    }

    fn all(surveys: &[Survey]) -> impl Iterator<Item = &Placed> {
        surveys.iter().flat_map(|s| &s.wind)
    }

    #[test]
    fn altamonts_turbines_stand_on_their_ground_in_1991() {
        let surveys = mapped(37.73, -121.65, 200., 1991);
        assert!(all(&surveys).count() > 150);
        for t in all(&surveys) {
            assert!(t.at.y == 200. && !t.at_sea && t.hub_m > t.rotor_m / 2.);
            let house = square(t.ground(), 6.);
            assert!(surveys.iter().any(|s| s.generated_only.overlaps(&house)));
        }
        // Each belongs to one tile.
        let mut places: Vec<_> = all(&surveys).map(|t| t.at.to_array()).collect();
        let count = places.len();
        places.sort_by(|a, b| a.partial_cmp(b).unwrap());
        places.dedup();
        assert_eq!(places.len(), count);
    }

    #[test]
    fn a_farm_at_sea_stands_in_the_water() {
        let surveys = mapped(53.89, 1.79, -30., 2026);
        assert!(all(&surveys).count() > 10);
        assert!(all(&surveys).all(|t| t.at_sea && t.at.y == 0.));
        assert!(surveys.iter().all(|s| s.generated_only.is_empty()));
    }

    #[test]
    fn a_mapped_windmill_takes_its_own_outline_only() {
        let surveys = mapped(51.883, 4.638, 1., 2026);
        let (survey, mill) = surveys
            .iter()
            .find_map(|s| Some((s, s.wind.iter().find(|w| w.is_mill())?)))
            .unwrap();
        let at = mill.ground();
        let own = |half: f64| is_a_mills(survey, at - half, at + half);
        assert!(own(5.) && !own(20.));
        assert!(!is_a_mills(survey, at + 40., at + 50.));
    }

    /// A row of villages of the Dutch country in `year`, laid out, and their mills.
    fn villages(year: i32) -> (Vec<(Site, Layout)>, Survey) {
        use timefly_core::geo::RenderDir;
        use timefly_core::settlement::{KitId, Setting, Style, Tier, layout};
        let source = flat_source_in(52.35, 6.0, 12., CalendarYear(year));
        let frame = source.grid.spec.frame();
        let village = |k: u32| {
            let dir = frame.local_to_dir(f64::from(k) * 1_500. - 9_000., 0.);
            let site = Site {
                origin: SiteOrigin::Documented(0),
                tier: if k.is_multiple_of(4) {
                    Tier::Town
                } else {
                    Tier::Village
                },
                kit: KitId(0),
                centre: RenderDir(dir.0),
                seed: k * 7_919,
                buildings: 30,
                city: false,
                farming: true,
                platform_top_m: None,
                setting: Setting::OPEN,
                style: Style::Medieval,
                room_m: None,
            };
            (site, timefly_core::settlement::layout(&site))
        };
        let sites: Vec<_> = (0..12).map(village).collect();
        let mut survey = Survey::default();
        lay_villages(&source, &sites, &mut survey);
        (sites, survey)
    }

    #[test]
    fn villages_have_mills_beside_them_in_their_time() {
        let (sites, survey) = villages(1776);
        assert!(survey.wind.len() >= 6, "{}", survey.wind.len());
        for (k, mill) in survey.wind.iter().enumerate() {
            assert!(mill.is_mill() && !mill.at_sea);
            assert!((mill.at.y - 12.).abs() < 0.01);
            for other in &survey.wind[..k] {
                assert!(mill.ground().distance(other.ground()) > MILLS_APART_M);
            }
            // Beside its village, and clear of the houses.
            let near = |k: usize| mill.ground() - DVec2::new(k as f64 * 1_500. - 9_000., 0.);
            let k = (0..sites.len())
                .min_by(|a, b| near(*a).length().total_cmp(&near(*b).length()))
                .unwrap();
            assert!(near(k).length() < 600.);
            let own = square(near(k), MILL_HALF_M);
            let houses = &sites[k].1.buildings;
            assert!(!houses.iter().any(|h| overlaps(&h.footprint, &own, 0.)));
        }
        assert!(villages(2026).1.wind.is_empty());
        assert!(villages(1100).1.wind.is_empty());
    }

    #[test]
    fn pumps_stand_in_open_country_and_drain_low_ground_alone() {
        let pumps = |lat: f64, lon: f64, height: f32, year: i32| {
            let mut source = flat_source_in(lat, lon, height, CalendarYear(year));
            let steppe = timefly_core::region::biome::BiomeClass::Steppe as u8;
            let grid = Arc::get_mut(&mut source.grid).unwrap();
            for field in [&mut grid.inner, &mut grid.apron] {
                field.surface_mut().fill([steppe, 0, 0, 0]);
            }
            let mut survey = Survey::default();
            for (ix, iz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                lay_pumps(&source, SettlementTileKey { ix, iz }, &[], &mut survey);
            }
            survey.wind
        };
        let sandhills = pumps(42.2, -101., 900., 1950);
        assert!(sandhills.len() >= 5, "{}", sandhills.len());
        assert!(
            sandhills
                .iter()
                .all(|p| p.engine == Engine::Mill(Mill::FarmPump))
        );
        assert_eq!(pumps(42.2, -101., 900., 1776), []);
        let polder = pumps(52.6, 4.8, -0.5, 1776);
        assert!(
            polder
                .iter()
                .all(|m| m.engine == Engine::Mill(Mill::Smock) && m.look > 0)
        );
        assert_eq!(pumps(52.6, 4.8, 12., 1776), []);
    }

    #[test]
    fn they_face_the_wind() {
        let source = flat_source_in(52.35, 5.0, 2., CalendarYear(1776));
        let toward = wind_axis(&source.grid.spec.frame()).0.as_vec2();
        for seed in 0..50 {
            for engine in Mill::ALL
                .map(Engine::Mill)
                .into_iter()
                .chain([Engine::Turbine])
            {
                let ahead = Quat::from_rotation_y(facing(&source, engine, seed)) * Vec3::X;
                assert!(ahead.xz().dot(toward) < -0.95);
            }
        }
    }

    #[test]
    fn mills_look_like_their_countrys() {
        let looks = |mill, place| {
            let look = |seed| look_of(Engine::Mill(mill), place, seed);
            (0..60).map(look).collect::<std::collections::BTreeSet<_>>()
        };
        let [kent, holland, long_island] = [(51.1, 0.6), (52.4, 4.8), (40.9, -72.3)];
        assert_eq!(looks(Mill::Smock, kent), [3].into());
        assert_eq!(looks(Mill::Smock, long_island), [3].into());
        assert_eq!(looks(Mill::Smock, holland), [0, 1, 2].into());
        assert_eq!(looks(Mill::Post, holland), [0, 2].into());
    }

    #[test]
    fn a_turbines_tower_is_solid_up_to_its_hub() {
        let turbine = Placed {
            at: Vec3::new(100., 20., -50.),
            engine: Engine::Turbine,
            hub_m: 120.,
            rotor_m: 150.,
            at_sea: false,
            yaw: 1.,
            banded: false,
            look: 0,
            seed: 3,
        };
        let holds = |up: f64, out: f64| {
            let p = bevy_math::DVec3::new(100. + out, 20. + up, -50.);
            turbine.obstacles().any(|o| o.holds(p, 0.1))
        };
        assert!(holds(1., 0.) && holds(60., 0.) && holds(118., 0.));
        assert!(!holds(1., 5.) && !holds(60., 4.) && !holds(130., 0.));
        // A turn in some 5 seconds.
        assert!((0.7..1.3).contains(&turbine.pace()));
    }
}
