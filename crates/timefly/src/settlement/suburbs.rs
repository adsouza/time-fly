//! Present-day procedural infill. A measured street supplies both the lot and
//! its front door direction. Only beyond the survey do we infer a street plan.
use std::{f64::consts::FRAC_PI_2, sync::LazyLock};

use bevy::math::DVec2;
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::region::frame::FrameBasis;
use timefly_core::region::noise::hash3;
use timefly_core::settlement::architecture::{Design, brownstone_share};
use timefly_core::settlement::city::fabric::{District, Surface};
use timefly_core::settlement::city::playgrounds::{self, Era, Playground};
use timefly_core::settlement::city::survey::SurveyGround;
use timefly_core::settlement::layout::{
    FORM_HOUSE, MATERIAL_BAKED_BRICK, MATERIAL_MUD_BRICK, MATERIAL_REED,
};
use timefly_core::settlement::sites::seed_unit_at;
use timefly_core::settlement::{Building, Layout, OrientedRect, Path, Site, SiteCarry, SiteOrigin};

use super::{
    roads::{surveyed, tile_position},
    survey::Survey,
};

/// Where in a suburb its playground's park may go: this many tries, the seed's streams.
const PARK_TRIES: u64 = 24;
const PARK_STREAM: u32 = 40;

pub(super) fn district(site: &Site) -> Option<District> {
    match site.origin {
        SiteOrigin::Fabric(d) if d.lanes == Surface::Garden => Some(d),
        _ => None,
    }
}

// z14 x, y, bearing modulo 90°, aligned street length %, weaker axis %.
// See packaging/bake_suburban_streets.py. Never use downtown streets to
// extrapolate a grid past a differently aligned fringe.
static FRINGE: LazyLock<Vec<[u16; 5]>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../../data/roads/modern/fringe.json")).unwrap()
});

#[derive(Clone, Copy)]
struct Plan {
    grid: bool,
    yaw: f64,
    seed: u32,
    offset: DVec2,
}

impl Plan {
    fn nearest(tile: DVec2, metres: f64, seed: u32) -> Self {
        let mut best = 15_000_f64.powi(2);
        let mut plan = Self {
            grid: false,
            yaw: seed_unit_at(seed, 29, 0) * FRAC_PI_2,
            seed,
            offset: DVec2::ZERO,
        };
        for &[x, y, degrees, share, weak] in FRINGE.iter() {
            let mut delta = tile - DVec2::new(f64::from(x), f64::from(y)) - 0.5;
            delta.x -= 16384. * (delta.x / 16384.).round();
            let d = (delta * metres).length_squared();
            if d < best {
                best = d;
                let yaw = -f64::from(degrees).to_radians();
                plan = Self {
                    grid: share >= 60 && weak >= 15,
                    yaw,
                    seed: u32::from(x) << 16 | u32::from(y),
                    offset: DVec2::from_angle(yaw).rotate(delta * metres),
                }
            }
        }
        plan
    }

    /// Work in a common street frame across adjacent districts. Each run
    /// supplies lots on both sides. Spokes at a turning head face its centre.
    fn lanes(self, side: f64, mut run: impl FnMut(DVec2, DVec2, bool)) {
        let dir = DVec2::from_angle(-self.yaw);
        let point = |x, y| dir.rotate(DVec2::new(x, y) - self.offset);
        let rows = |centre: f64, pitch: f64| {
            let n = (side * 0.71 / pitch).ceil() as i32 + 1;
            let mid = (centre / pitch).round() as i32;
            mid - n..=mid + n
        };
        if self.grid {
            for j in rows(self.offset.y, 84.) {
                for i in rows(self.offset.x, 168.) {
                    let (x, y) = (168. * f64::from(i), 84. * f64::from(j));
                    run(point(x, y), point(x + 168., y), false);
                    run(point(x, y), point(x, y + 84.), false);
                }
            }
        } else {
            // Meandering collectors, with short staggered branches. Keep some
            // through streets connecting adjacent collectors.
            for j in rows(self.offset.y, 292.) {
                let y = 292. * f64::from(j);
                let bend = |x: f64| y + 27. * (x / 156. + f64::from(j)).sin();
                for i in rows(self.offset.x, 96.) {
                    let x = 96. * f64::from(i);
                    let start = point(x, bend(x));
                    let end = point(x + 96., bend(x + 96.));
                    run(start, end, false);
                    if i.rem_euclid(5) == 0 {
                        run(
                            start,
                            point(x, y + 292. + 27. * (x / 156. + f64::from(j + 1)).sin()),
                            false,
                        );
                        continue;
                    }
                    for sign in [-1., 1.] {
                        let seed = hash3([i, j, sign as i32], self.seed);
                        let stagger = if sign > 0. { 0.16 } else { 0.48 };
                        let base = start.lerp(end, stagger + 0.22 * seed_unit_at(seed, 2, 0));
                        let length = 74. + seed_unit_at(seed, 0, 0) * 28.;
                        let tip = base
                            + dir.rotate(DVec2::new(
                                30. * (seed_unit_at(seed, 1, 0) - 0.5),
                                sign * length,
                            ));
                        run(base, tip, true);
                    }
                }
            }
        }
    }
}

#[derive(Clone)]
struct Lots {
    district: District,
    seed: u32,
    brownstones: f64,
    occupied: SurveyGround,
    layout: Layout,
}

impl Lots {
    fn inside(&self, p: DVec2) -> bool {
        let d = self.district;
        let q = DVec2::from_angle(f64::from(d.turn)).rotate(p);
        d.built_at(q.x, q.y) && q.abs().max_element() < d.side_m() * 0.5 - 10.
    }

    fn house(&mut self, p: DVec2, front: DVec2, k: u64) {
        if !self.inside(p) {
            return;
        }
        let unit = |stream| seed_unit_at(self.seed, stream, k);
        let footprint = OrientedRect {
            centre: p.to_array(),
            half: [4.6 + unit(1) * 2.6, 4.3 + unit(2) * 2.4],
            // Local +z is the porch. It must face the street on either side.
            yaw: front.x.atan2(front.y),
        };
        if self.occupied.overlaps(&footprint) {
            return;
        }
        let guard = OrientedRect {
            half: footprint.half.map(|h| h + 3.),
            ..footprint
        };
        let [a, b, c, d] = guard.corners().map(DVec2::from);
        self.occupied.insert([a, b, c]);
        self.occupied.insert([a, c, d]);
        let material = match unit(3) {
            f if f < 0.31 => MATERIAL_MUD_BRICK,
            f if f < 0.79 => MATERIAL_REED,
            _ => MATERIAL_BAKED_BRICK,
        };
        self.layout.buildings.push(Building {
            footprint,
            form: FORM_HOUSE,
            material,
            height_m: (4.4 + unit(4) * 1.2 + if unit(5) < 0.48 { 2.8 } else { 0. }) as f32,
        });
    }

    /// A common building line, depth and roofline along each side of a
    /// street. Keep the stair and landing inside the plot. Reserve individual
    /// houses so a crossing or measured roof can interrupt a row.
    fn row_house(&mut self, p: DVec2, front: DVec2, pitch: f64, height_m: f32) {
        let footprint = OrientedRect {
            centre: p.to_array(),
            half: [0.5 * pitch - 0.01, 8.],
            yaw: front.x.atan2(front.y),
        };
        if !self.inside(p) || self.occupied.overlaps(&footprint) {
            return;
        }
        let [a, b, c, d] = footprint.corners().map(DVec2::from);
        self.occupied.insert([a, b, c]);
        self.occupied.insert([a, c, d]);
        self.layout.buildings.push(Building {
            footprint,
            form: Design::Brownstone.form(),
            material: MATERIAL_BAKED_BRICK,
            height_m,
        });
    }

    fn frontage(
        &mut self,
        a: DVec2,
        b: DVec2,
        half: f64,
        head: bool,
        mapped: bool,
        covered: &impl Fn(DVec2) -> bool,
    ) {
        let Some(axis) = (b - a).try_normalize() else {
            return;
        };
        let length = a.distance(b);
        let seed = hash3(
            [
                a.x.round() as i32,
                a.y.round() as i32,
                length.round() as i32,
            ],
            self.seed,
        );
        let row = !head
            && length >= 12.
            && self.brownstones > 0.
            && seed_unit_at(seed, 12, 0) < self.brownstones;
        let pitch = if row {
            6.3
        } else {
            28. - 7. * f64::from(self.district.core) / 255.
        };
        let count = (length / pitch).round().max(1.) as usize;
        for i in 0..count {
            let mid = a.lerp(b, (i as f64 + 0.5) / count as f64);
            let step = (b - a) * 0.5 / count as f64;
            if !mapped
                && (!self.inside(mid) || covered(mid) || covered(mid - step) || covered(mid + step))
            {
                continue;
            }
            for (j, side) in [axis.perp(), -axis.perp()].into_iter().enumerate() {
                if row {
                    let p = mid + side * (half + 10.5);
                    if mapped || !covered(p) {
                        let height = 11.5 + 1.6 * seed_unit_at(seed, 13, j as u64) as f32;
                        self.row_house(p, -side, length / count as f64, height);
                    }
                    continue;
                }
                let k = (u64::from(seed) << 32) | (i * 2 + j) as u64;
                let p = mid
                    + side * (half + 9. + 4. * seed_unit_at(self.seed, 9, k))
                    + step * (0.38 * seed_unit_at(self.seed, 7, k) - 0.19);
                if mapped || !covered(p) {
                    self.house(p, -side, k);
                }
            }
            if !mapped {
                self.layout.paths.push(Path {
                    points: vec![(mid - step).to_array(), (mid + step).to_array()],
                    width_m: half * 2.,
                });
            }
        }
        if head
            && self.inside(b)
            && !covered(b)
            && !covered(b + axis * 6.)
            && !covered(b - axis * 6.)
        {
            self.layout.paths.push(Path {
                points: vec![(b - axis * 6.).to_array(), (b + axis * 6.).to_array()],
                width_m: 13.,
            });
            for i in -1..=1 {
                let face = DVec2::from_angle(f64::from(i) * 0.98).rotate(axis);
                let p = b + face * 22.;
                if !covered(p) {
                    self.house(p, -face, u64::from(seed) + (i + 1) as u64);
                }
            }
        }
    }
}

/// Keep street fitting incremental, like the other tile jobs on the browser's
/// main thread. Reserve inferred lanes only after placing the measured lots.
#[derive(Clone)]
pub(super) struct Infill {
    pub site: Site,
    lots: Lots,
    tile: DVec2,
    metres: f64,
    streets: std::vec::IntoIter<(DVec2, DVec2, f64)>,
    /// The mapped streets again, for the playground's park to keep off.
    mapped: Vec<(DVec2, DVec2, f64)>,
    lanes: Option<std::vec::IntoIter<(DVec2, DVec2, bool)>>,
}

impl Infill {
    pub fn new(
        d: District,
        site: Site,
        basis: &FrameBasis,
        carry: &SiteCarry,
        survey: &Survey,
    ) -> Self {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        let radius = d.side_m() * 0.71 + 36.;
        let centre = DVec2::from(basis.dir_to_local(site.centre).unwrap());
        let rotation = DVec2::from_angle(carry.turn);
        let local = |p: DVec2| rotation.rotate(p - centre);
        let streets: Vec<_> = survey
            .streets
            .nearby(centre, radius)
            .map(|(a, b, half)| (local(a), local(b), half))
            .collect();
        Self {
            site,
            tile: tile_position(lat, lon),
            metres: 40_030_174. / 16384. * lat.to_radians().cos(),
            lots: Lots {
                district: d,
                seed: site.seed,
                brownstones: brownstone_share(
                    lat,
                    lon,
                    f64::from(timefly_core::deep_time::PRESENT_YEAR_CE),
                ),
                occupied: SurveyGround::default(),
                layout: Layout::default(),
            },
            mapped: streets.clone(),
            streets: streets.into_iter(),
            lanes: None,
        }
    }

    fn prepare_lanes(&mut self) {
        let d = self.lots.district;
        let plan = Plan::nearest(self.tile, self.metres, self.site.seed);
        let mut lanes = Vec::new();
        plan.lanes(d.side_m(), |a, b, head| {
            let mid = (a + b) * 0.5;
            if mid.abs().max_element() > d.side_m() * 0.5 + a.distance(b) * 0.5 {
                return;
            }
            let side = (b - a).normalize().perp() * 4.;
            self.lots.occupied.insert([a + side, b + side, b - side]);
            self.lots.occupied.insert([a + side, b - side, a - side]);
            if head {
                let u = side * 1.9;
                let v = u.perp();
                self.lots.occupied.insert([b - u - v, b + u - v, b + u + v]);
                self.lots.occupied.insert([b - u - v, b + u + v, b - u + v]);
            }
            lanes.push((a, b, head));
        });
        self.lanes = Some(lanes.into_iter());
        if let Some(era) = d.play {
            self.park(era, plan.yaw);
        }
    }

    /// The district's playground: a park square to its lanes, near its middle, clear of the
    /// lanes, the mapped streets and the houses along them ([`timefly_core::settlement::city::playgrounds`]).
    /// Its ground is reserved before the lanes' houses, which keep off it.
    fn park(&mut self, era: Era, yaw: f64) {
        let Some((half, lawn_m)) = playgrounds::fit(era, [1e3, 1e3]) else {
            return;
        };
        let d = self.lots.district;
        let dir = DVec2::from_angle(-yaw);
        let street = |&(a, b, w): &(DVec2, DVec2, f64)| {
            let mid = (a + b) * 0.5;
            let along = b - a;
            OrientedRect {
                centre: mid.to_array(),
                half: [along.length() * 0.5, w],
                yaw: -along.y.atan2(along.x),
            }
        };
        for k in 0..PARK_TRIES {
            let unit = |stream| seed_unit_at(self.site.seed, stream, k);
            let at = dir.rotate(
                DVec2::new(unit(PARK_STREAM) - 0.5, unit(PARK_STREAM + 1) - 0.5) * d.side_m() * 0.6,
            );
            let park = OrientedRect {
                centre: at.to_array(),
                half,
                yaw,
            };
            if !std::iter::once(park.centre)
                .chain(park.corners())
                .all(|p| self.lots.inside(DVec2::from(p)))
                || self.lots.occupied.overlaps(&park)
                || self
                    .mapped
                    .iter()
                    .any(|s| playgrounds::overlaps(&park, &street(s), 0.0))
            {
                continue;
            }
            let [a, b, c, e] = park.corners().map(DVec2::from);
            self.lots.occupied.insert([a, b, c]);
            self.lots.occupied.insert([a, c, e]);
            self.lots.layout.playgrounds.push(Playground {
                park,
                lawn_m,
                era,
                seed: self.site.seed ^ k as u32,
            });
            return;
        }
    }

    pub fn step(&mut self, budget: usize) -> Option<Layout> {
        if self.streets.len() > 0 {
            for (a, b, half) in self.streets.by_ref().take(budget) {
                self.lots.frontage(a, b, half, false, true, &|_| false);
            }
            return None;
        }
        if self.lanes.is_none() {
            self.prepare_lanes();
        }
        let covered = |p: DVec2| surveyed(self.tile + p / self.metres);
        let lanes = self.lanes.as_mut().unwrap();
        for (a, b, head) in lanes.by_ref().take(budget) {
            self.lots.frontage(a, b, 3., head, false, &covered);
        }
        (lanes.len() == 0).then(|| std::mem::take(&mut self.lots.layout))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use timefly_core::{
        geo::{geo_to_render, latlon_to_geo},
        region::frame::RegionFrame,
        settlement::{KitId, Setting, Style, Tier},
    };

    fn scene(lat: f64, lon: f64, survey: &Survey) -> Layout {
        scene_with(lat, lon, survey, None)
    }

    fn scene_with(lat: f64, lon: f64, survey: &Survey, play: Option<Era>) -> Layout {
        let d = District {
            mask: (1 << 25) - 1,
            core: 180,
            cell_m: 100.,
            turn: 0.,
            per_ha: 100.,
            main: Surface::Garden,
            lanes: Surface::Garden,
            temple: None,
            bazaars: 0,
            port: false,
            carthage: false,
            atlas: None,
            play,
        };
        let site = Site {
            origin: SiteOrigin::Fabric(d),
            tier: Tier::Town,
            kit: KitId(0),
            centre: geo_to_render(latlon_to_geo(lat, lon)),
            seed: 55,
            buildings: 300,
            city: false,
            farming: false,
            platform_top_m: None,
            setting: Setting::OPEN,
            style: Style::Metro,
            room_m: None,
        };
        let basis = RegionFrame {
            center: site.centre,
        }
        .basis();
        let carry = SiteCarry::new(&basis, &site).unwrap();
        let mut job = Infill::new(d, site, &basis, &carry, survey);
        loop {
            if let Some(layout) = job.step(4) {
                return layout;
            }
        }
    }

    #[test]
    fn surveyed_area_uses_only_street_frontages_and_faces_the_road_on_both_sides() {
        let mut survey = Survey::default();
        let render = |s: &Survey| scene(32.716, -117.161, s);
        assert_eq!(render(&survey), Layout::default());
        let axis = DVec2::new(3., 4.).normalize();
        Arc::make_mut(&mut survey.streets).insert(1, -axis * 110., axis * 110., 4.);
        let lots = render(&survey);
        assert!(lots.paths.is_empty() && lots.masses.is_empty());
        assert!(lots.buildings.len() >= 14);
        let mut sides = [0, 0];
        for b in lots.buildings {
            let p = DVec2::from(b.footprint.centre);
            let side = axis.perp().dot(p);
            sides[usize::from(side > 0.)] += 1;
            assert!((13.0..=17.0).contains(&side.abs()));
            let (s, c) = b.footprint.yaw.sin_cos();
            assert!(DVec2::new(s, c).dot(axis.perp()) * side.signum() < -0.9999);
        }
        assert!(sides.iter().all(|&n| n > 0));
    }

    /// A suburb with a playground lays its park clear of its lanes and the mapped streets,
    /// and its houses keep off it.
    #[test]
    fn a_suburbs_playground_keeps_off_its_lanes_and_houses() {
        let mut survey = Survey::default();
        let axis = DVec2::new(1., 0.);
        Arc::make_mut(&mut survey.streets).insert(1, axis * -240., axis * 240., 4.);
        // A grid fringe (Phoenix) and a meandering one (rural South Dakota).
        for (lat, lon) in [(33.45, -112.07), (44.37, -100.35)] {
            let without = scene(lat, lon, &survey);
            assert!(without.playgrounds.is_empty());
            let layout = scene_with(lat, lon, &survey, Some(Era::Painted));
            assert_eq!(layout.playgrounds.len(), 1, "{lat} {lon}");
            let park = layout.playgrounds[0].park;
            for b in &layout.buildings {
                assert!(
                    !playgrounds::overlaps(&park, &b.footprint, 0.0),
                    "{lat} {lon}"
                );
            }
            // Off the mapped street along x through the middle.
            let corners = park.corners();
            assert!(corners.iter().all(|c| c[1] > 4.0) || corners.iter().all(|c| c[1] < -4.0));
            assert!(layout.buildings.len() > 20, "{}", layout.buildings.len());
        }
    }

    #[test]
    fn brownstones_form_continuous_rows_on_both_sides_of_a_street() {
        let mut survey = Survey::default();
        let axis = DVec2::new(3., 4.).normalize();
        Arc::make_mut(&mut survey.streets).insert(1, -axis * 110., axis * 110., 4.);
        for (lat, lon) in [(40.667, -73.981), (40.747, -73.947), (42.342, -71.074)] {
            let layout = scene(lat, lon, &survey);
            let mut sides = [Vec::new(), Vec::new()];
            for b in layout.buildings {
                if b.form != Design::Brownstone.form() {
                    continue;
                }
                let f = b.footprint;
                let p = DVec2::from(f.centre);
                let side = axis.perp().dot(p);
                if (side.abs() - 14.5).abs() > 0.001 {
                    continue;
                }
                assert_eq!(f.half[1], 8.);
                assert!(f.to_local(0., 0.)[1] > 14.);
                sides[usize::from(side > 0.)].push((p.dot(axis), f.half[0]));
            }
            for row in sides {
                assert!(row.len() >= 28, "{lat}, {lon} has {} houses", row.len());
                for pair in row.windows(2) {
                    let gap = pair[1].0 - pair[0].0 - pair[0].1 - pair[1].1;
                    assert!((0.01..0.03).contains(&gap));
                }
            }
        }
    }

    #[test]
    fn edge_bearings_drive_grids_only_with_support_for_both_axes() {
        for (grid, weak_axis) in [(true, false), (false, true), (false, false)] {
            let &[x, y, degrees, _, _] = FRINGE
                .iter()
                .find(|&&[_, _, _, s, w]| {
                    if grid {
                        s >= 60 && w >= 15
                    } else if weak_axis {
                        s >= 60 && w < 15
                    } else {
                        s < 45
                    }
                })
                .unwrap();
            let plan = Plan::nearest(DVec2::new(f64::from(x), f64::from(y)) + 0.5, 2000., 123);
            assert_eq!(plan.grid, grid);
            assert_eq!(plan.yaw, -f64::from(degrees).to_radians());
            let mut heads = 0;
            plan.lanes(500., |a, b, head| {
                heads += usize::from(head);
                if grid {
                    let delta = DVec2::from_angle(plan.yaw).rotate(b - a);
                    assert!(delta.abs().min_element() < 0.001);
                }
            });
            assert_eq!(heads > 0, !grid);
        }
    }

    #[test]
    fn fallback_houses_keep_yards_clear_of_each_other_and_access_lanes() {
        let survey = Survey::default();
        let lots = scene(0., 0., &survey);
        assert_eq!(lots, scene(0., 0., &survey));
        assert!(lots.buildings.len() > 100 && !lots.paths.is_empty());
        assert!(lots.masses.is_empty());
        let mut occupied = SurveyGround::default();
        for path in lots.paths {
            let a = DVec2::from(path.points[0]);
            let b = DVec2::from(path.points[1]);
            let side = (b - a).normalize().perp() * path.width_m * 0.5;
            occupied.insert([a + side, b + side, b - side]);
            occupied.insert([a + side, b - side, a - side]);
        }
        for b in lots.buildings {
            assert!(b.height_m < 9. && b.footprint.half.iter().all(|h| *h < 7.5));
            assert!(!occupied.overlaps(&b.footprint));
            let [a, b, c, d] = b.footprint.corners().map(DVec2::from);
            occupied.insert([a, b, c]);
            occupied.insert([a, c, d]);
        }
    }
}
