//! Cluster cultivation on the accessible side of a farming settlement. Work in
//! site metres, after water fitting, so the lane starts at a surviving house.
use super::{architecture::Design, layout::*, *};
use crate::{
    deep_time::PRESENT_YEAR_CE,
    ranges::{self, Area},
    spatial::blended_byte,
    terrain::{blended_height_m, blended_surface_m},
};

use std::sync::LazyLock;

pub const YARD_M: f64 = 34.;

/// Animals a farm keeps in its stockyard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub enum Livestock {
    /// Humpless (taurine) cattle.
    Cattle,
    Sheep,
    Llama,
    /// Humped cattle of South Asia, and crossed into Africa's herds.
    Zebu,
    Goat,
    Pig,
    Chicken,
    /// Water buffalo.
    Buffalo,
    Horse,
}

impl Livestock {
    /// Every kind, in declaration order (the shell's meshes index by it).
    pub const ALL: [Livestock; 9] = [
        Livestock::Cattle,
        Livestock::Sheep,
        Livestock::Llama,
        Livestock::Zebu,
        Livestock::Goat,
        Livestock::Pig,
        Livestock::Chicken,
        Livestock::Buffalo,
        Livestock::Horse,
    ];
}

/// The stockyard table in `data/ecology/livestock.json`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Herding {
    #[serde(rename = "about")]
    _about: String,
    regions: Vec<HerdRegion>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct HerdRegion {
    /// Names the region in table errors.
    region: String,
    areas: Vec<Area>,
    herds: Vec<Herd>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Herd {
    animals: Vec<Livestock>,
    #[serde(default)]
    since: Option<f64>,
    #[serde(default)]
    until: Option<f64>,
    #[serde(default)]
    since_ce: Option<f64>,
    #[serde(default)]
    until_ce: Option<f64>,
    /// Limits the herd to part of its region.
    #[serde(default)]
    areas: Vec<Area>,
    #[serde(default, rename = "note")]
    _note: Option<String>,
}

impl Herd {
    fn kept(&self, age: f64, lat: f64, lon: f64) -> bool {
        let dates = Area {
            lat: [-90., 90.],
            lon: [-180., 180.],
            since: self.since,
            until: self.until,
            since_ce: self.since_ce,
            until_ce: self.until_ce,
            ..Area::default()
        };
        dates.dated(age) && (self.areas.is_empty() || ranges::any(&self.areas, age, lat, lon))
    }
}

static HERDING: LazyLock<Herding> = LazyLock::new(|| {
    let table: Herding =
        serde_json::from_str(include_str!("../../../../data/ecology/livestock.json"))
            .unwrap_or_else(|e| panic!("data/ecology/livestock.json: {e}"));
    for r in &table.regions {
        let herds = r.herds.iter().flat_map(|h| &h.areas);
        if let Some(e) = r.areas.iter().chain(herds).find_map(|a| a.check().err()) {
            panic!("data/ecology/livestock.json, {}: {e}", r.region);
        }
    }
    table
});

/// The livestock farms kept at a present-day `lat`, `lon` (degrees) and
/// `age` (years before present); empty where none were herded yet. The
/// regions and dates are in `data/ecology/livestock.json`.
pub fn herded(lat: f64, lon: f64, age: f64) -> &'static [Livestock] {
    let Some(region) = HERDING
        .regions
        .iter()
        .find(|r| r.areas.iter().any(|a| a.covers(lat, lon)))
    else {
        return &[];
    };
    region
        .herds
        .iter()
        .find(|h| h.kept(age, lat, lon))
        .map_or(&[], |h| h.animals.as_slice())
}

pub fn fit_farm(inputs: &SiteInputs, site: &Site, layout: &mut Layout) {
    let candidates = std::mem::take(&mut layout.fields);
    if !site.farming || site.city || site.tier == Tier::Camp || candidates.is_empty() {
        return;
    }
    let year = PRESENT_YEAR_CE as f64 - inputs.age().0;
    // The modern architecture rule applies only to towns. Nearby villages
    // share that regional transition to mechanised farming.
    let modern = year >= 1900.
        && (matches!(site.style, Style::Modern | Style::Metro)
            || matches!(
                style_at(
                    crate::geo::render_to_geo(site.centre),
                    inputs.age(),
                    Tier::Town,
                ),
                Style::Modern | Style::Metro
            ));
    let (length, width, strip, lane) = match site.style {
        _ if modern => (380., 270., 135., 5.),
        Style::Medieval => (310., 195., 13., 3.),
        Style::Wards | Style::Tell | Style::Packed => (175., 160., 20., 2.),
        Style::Ring | Style::Homesteads | Style::Spheres | Style::Terraces => (90., 76., 19., 1.4),
        Style::Castrum | Style::Hippodamian | Style::Colonial => (240., 200., 50., 3.5),
        _ if year < -1000. => (120., 96., 24., 1.5),
        _ => (200., 160., 40., 2.5),
    };
    let grid = inputs.grid;
    let basis = grid.spec.frame().basis();
    let Some(carry) = SiteCarry::new(&basis, site) else {
        return;
    };
    let scale = if site.tier == Tier::Hamlet { 0.7 } else { 1. };
    let length = length * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 0));
    let width = width * (0.85 + 0.3 * sites::seed_unit_at(site.seed, 71, 1));
    let (length, width) = (length * scale, width * scale);
    // Rank the dry sectors left by WaterFit. Start at the outermost wall on
    // that side, keeping the yard, then the fields, beyond the village bounds.
    let Some((x, z)) = carry.point(&basis, [0.; 2]) else {
        return;
    };
    let village_height = blended_height_m(grid, x, z);
    let mut options = Vec::with_capacity(4);
    let mut tried = [false; 4];
    'sector: for patch in candidates {
        let [x, z] = patch.area.centre;
        let side = if x.abs() > z.abs() {
            if x > 0. { 0 } else { 2 }
        } else if z > 0. {
            1
        } else {
            3
        };
        if tried[side] {
            continue;
        }
        tried[side] = true;
        let yaw = -(side as f64) * std::f64::consts::FRAC_PI_2;
        let (s, c) = yaw.sin_cos();
        let along = |[x, z]: [f64; 2]| x * c - z * s;
        let Some(edge) = layout
            .buildings
            .iter()
            .flat_map(|b| b.footprint.corners())
            .max_by(|a, b| along(*a).total_cmp(&along(*b)))
        else {
            continue;
        };
        let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
        let mut heights = [f32::MAX, f32::MIN];

        let mut water = false;
        for u in [0., 15., YARD_M, YARD_M + length * 0.5, YARD_M + length] {
            for v in [-1., 0., 1.] {
                let Some((x, z)) =
                    carry.point(&basis, at(u, v * if u < YARD_M { 22. } else { width / 2. }))
                else {
                    continue 'sector;
                };
                let h = blended_height_m(grid, x, z);
                if grid.volcanic_at(x, z).excluded()
                    || h < 1.5
                    || blended_surface_m(grid, x, z) > h + 0.05
                    || blended_byte(grid, x, z, |f, i| f.surface()[i][2]) > 0.1
                {
                    continue 'sector;
                }
                heights = [heights[0].min(h), heights[1].max(h)];
                if u > YARD_M && v != 0. {
                    let (x, z) = (x + s * v * 90., z + c * v * 90.);
                    let level = blended_surface_m(grid, x, z);
                    water |= level > 0.01 && level > blended_height_m(grid, x, z) + 0.05;
                }
            }
        }
        let relief = heights[1] - heights[0];
        if relief > length as f32 * 0.10 {
            continue;
        }
        // Check the full route at the same spacing as the village paths.
        let steps = ((YARD_M + length) / PATH_PROBE_M).ceil() as usize;
        for k in 1..steps {
            let Some((x, z)) =
                carry.point(&basis, at((YARD_M + length) * k as f64 / steps as f64, 0.))
            else {
                continue 'sector;
            };
            if blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + 0.05 {
                continue 'sector;
            }
        }
        let alignment = site.setting.axis_yaw.map_or(0., |a| (a - yaw).cos().abs());
        // Prefer the low, level valley floor. On flat plains use a seeded
        // tie-break so every village does not grow eastwards.
        let rise = ((heights[0] + heights[1]) * 0.5 - village_height).clamp(-10., 10.);
        let tie = sites::seed_unit_at(site.seed, 72, side as u64) as f32;
        let score = relief + 0.3 * rise + tie - if water { 6. } else { 0. } - alignment as f32 * 2.;
        options.push((score, edge, yaw));
    }
    // The best side first; if its farmyard would stand in water, the next.
    options.sort_by(|a, b| a.0.total_cmp(&b.0));
    let geo = crate::geo::render_to_geo(site.centre);
    let (lat, lon) = crate::geo::geo_to_latlon(geo);
    let pen = (inputs.landuse)(geo).pasture.unwrap_or_default() > 0.02
        && !herded(lat, lon, inputs.age().0).is_empty();
    for (_, edge, yaw) in options {
        if let Some(buildings) = farmyard(&carry, &basis, grid, site, modern, pen, edge, yaw) {
            let (s, c) = yaw.sin_cos();
            let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
            layout.buildings.extend(buildings);
            layout.paths.push(Path {
                points: vec![edge, at(YARD_M + length, 0.)],
                width_m: lane,
            });
            let farm = OrientedRect {
                centre: at(YARD_M + length / 2., 0.),
                half: [length / 2., width / 2.],
                yaw,
            };
            layout.fields.push(FieldPatch {
                area: farm,
                lane_m: lane,
                strip_m: strip,
            });
            tracks(&carry, &basis, grid, site, layout, &farm);
            return;
        }
    }
}

/// How far a track runs out from the village into its fields (m), before the
/// seeded spread and the hamlet scale: the painted fields gather within a
/// kilometre or two (`timefly_worldgen::generate::landuse::GATHER_REACH_M`).
pub const TRACK_LENGTH_M: [f64; 2] = [900., 1600.];

/// A field track's width (m): a cart or a herd's way, wider than a farm's own
/// footpath lane so it still reads from a few hundred metres up (the paint
/// fades a lane once a pixel spans about 2 m). Its rect is twice as wide: the
/// track's grass verges, where the painted fields stop (`terrain.wesl`) and the
/// crops and trees keep off ([`super::SettlementField::cultivated`]).
pub const TRACK_WIDTH_M: f64 = 4.;

/// The track probe spacing (m).
const TRACK_PROBE_M: f64 = 20.;

/// A track ends where the ground climbs more than this share of a probe step.
const TRACK_MAX_GRADE: f32 = 0.15;

/// A track shorter than this (m) is left out.
const TRACK_MIN_M: f64 = 150.;

/// How far a track turns at a time (rad), up to [`TRACK_TURNS`] times, away
/// from the farm's own field until it clears it.
const TRACK_TURN_RAD: f64 = 0.12;
const TRACK_TURNS: usize = 8;

/// Two to four field tracks out from the village (hamlets two), spread round
/// it away from the farm's own lane along `farm`'s axis: lane-only
/// [`FieldPatch`]es (`strip_m` 0) that start at the outermost wall on their
/// side. A track that would cross the farm's field, verges and all, turns
/// away from it until it clears it, or is left out. Each stops at water, the
/// sea, volcanic ground, a steep rise, the region's edge, or at the site's
/// [`Site::room_m`] from its centre (halfway to its nearest neighbour, so
/// neighbours' tracks never cross); a site with no room lays none.
#[allow(clippy::too_many_arguments)]
fn tracks(
    carry: &SiteCarry,
    basis: &crate::region::frame::FrameBasis,
    grid: &crate::region::grid::RegionGrid,
    site: &Site,
    layout: &mut Layout,
    farm: &OrientedRect,
) {
    // Room to its nearest neighbour's half of the way (Site::room_m); none, no tracks.
    let Some(room) = site.room_m else {
        return;
    };
    let width = TRACK_WIDTH_M;
    let farm_yaw = farm.yaw;
    let n = if site.tier == Tier::Hamlet {
        2
    } else {
        2 + (sites::seed_unit_at(site.seed, 73, 0) * 3.).floor().min(2.) as usize
    };
    let scale = if site.tier == Tier::Hamlet { 0.7 } else { 1. };
    let spread = std::f64::consts::TAU / n as f64;
    for k in 0..n {
        let jitter = (sites::seed_unit_at(site.seed, 74, k as u64) - 0.5) * 0.6 * spread;
        let aim = spread * (k as f64 + 0.5) + jitter;
        // Turning away from the farm's axis: the way the aim already leans from it.
        let away = if aim.sin() >= 0. { 1. } else { -1. };
        let [lo, hi] = TRACK_LENGTH_M;
        let want = scale * (lo + (hi - lo) * sites::seed_unit_at(site.seed, 75, k as u64));
        // The wall it starts at, along `yaw`, and whether it then clears the field.
        let start = |yaw: f64| {
            let (s, c) = yaw.sin_cos();
            let along = |[x, z]: [f64; 2]| x * c - z * s;
            let edge = layout
                .buildings
                .iter()
                .flat_map(|b| b.footprint.corners())
                .max_by(|a, b| along(*a).total_cmp(&along(*b)))?;
            let steps = (want / (TRACK_PROBE_M * 0.5)).ceil() as usize;
            let clear = (0..=steps).all(|i| {
                let u = want * i as f64 / steps as f64;
                !farm.contains(edge[0] + c * u, edge[1] - s * u, width + 2.)
            });
            clear.then_some((yaw, edge))
        };
        let Some((yaw, edge)) = (0..=TRACK_TURNS)
            .find_map(|t| start(farm_yaw + aim + away * TRACK_TURN_RAD * t as f64))
        else {
            continue;
        };
        let (s, c) = yaw.sin_cos();
        let at = |u: f64| [edge[0] + c * u, edge[1] - s * u];
        let mut length = 0.;
        let mut last = None;
        let mut u = 0.;
        while u < want {
            let next = (u + TRACK_PROBE_M).min(want);
            let [ex, ez] = at(next);
            if ex.hypot(ez) > room {
                break;
            }
            let Some((x, z)) = carry.point(basis, at(next)) else {
                break;
            };
            let h = blended_height_m(grid, x, z);
            if grid.volcanic_at(x, z).excluded()
                || h < 1.5
                || blended_surface_m(grid, x, z) > h + 0.05
                || last.is_some_and(|l: f32| (h - l).abs() > TRACK_MAX_GRADE * (next - u) as f32)
            {
                break;
            }
            last = Some(h);
            length = next;
            u = next;
        }
        if length < TRACK_MIN_M {
            continue;
        }
        // The lane paints from YARD_M behind the rect: start the rect there so
        // the track meets the wall.
        let span = length - YARD_M;
        layout.fields.push(FieldPatch {
            area: OrientedRect {
                centre: at(YARD_M + span / 2.),
                half: [span / 2., width],
                yaw,
            },
            lane_m: width,
            strip_m: 0.,
        });
    }
}

/// The farm buildings beside `edge`, facing `yaw`, or `None` if any of them
/// would stand in water.
#[allow(clippy::too_many_arguments)]
fn farmyard(
    carry: &SiteCarry,
    basis: &crate::region::frame::FrameBasis,
    grid: &crate::region::grid::RegionGrid,
    site: &Site,
    modern: bool,
    pen: bool,
    edge: [f64; 2],
    yaw: f64,
) -> Option<Vec<Building>> {
    let (s, c) = yaw.sin_cos();
    let at = |u: f64, v: f64| [edge[0] + c * u + s * v, edge[1] - s * u + c * v];
    let mut buildings = Vec::with_capacity(3);
    let mut add = |design: Design, u, v, half, height_m| {
        buildings.push(Building {
            footprint: OrientedRect {
                centre: at(u, v),
                half,
                yaw,
            },
            height_m,
            form: design.form(),
            material: MATERIAL_REED,
        })
    };
    if modern
        || matches!(
            site.style,
            Style::Medieval | Style::Colonial | Style::Longhouses | Style::Stockade
        )
    {
        add(Design::Barn, 12., -10., [8., 5.], 8.);
    } else {
        add(Design::Granary, 12., -9., [3., 3.], 4.5);
    }
    if modern {
        add(Design::Silo, 23., -10., [2.5; 2], 15.);
    } else if !matches!(
        site.style,
        Style::Ring | Style::Homesteads | Style::Spheres | Style::Terraces
    ) {
        add(Design::Hayrick, 23., -9., [2.5; 2], 4.);
    }
    if pen {
        add(Design::Stockyard, 14., 12., [9., 7.], 1.6);
    }
    for b in &buildings {
        for p in b
            .footprint
            .corners()
            .into_iter()
            .chain([b.footprint.centre])
        {
            let (x, z) = carry.point(basis, p)?;
            if blended_surface_m(grid, x, z) > blended_height_m(grid, x, z) + 0.05 {
                return None;
            }
        }
    }
    Some(buildings)
}

#[cfg(test)]
mod tests {
    use super::{Livestock::*, herded};
    #[test]
    fn livestock_table_is_well_formed() {
        let last = super::HERDING.regions.last().unwrap();
        assert!(last.areas[0].covers(-89., -179.) && last.areas[0].covers(89., 179.));
    }

    #[test]
    fn livestock_spread_from_the_near_east() {
        // Anatolia at 9.5 ka, but not yet Europe, China or the Cape.
        assert_eq!(herded(38., 33., 9500.), [Sheep, Goat, Cattle, Pig]);
        assert!(herded(48., 2., 9500.).is_empty());
        assert!(herded(48., 2., 6000.).contains(&Pig));
        assert!(herded(35., 110., 6000.).contains(&Pig));
        assert!(herded(35., 110., 9500.).is_empty());
        assert!(herded(-33., 25., 3000.).is_empty());
        assert!(herded(-33., 25., 1000.).contains(&Cattle));
        // Llamas in the Andes before contact; cattle, sheep and horses after it.
        assert_eq!(herded(-13.5, -72., 1000.), [Llama]);
        assert!(herded(40., -90., 1000.).is_empty());
        let ranch = herded(40., -90., 97.);
        assert!(ranch.contains(&Cattle) && ranch.contains(&Horse));
        assert!(herded(-13.5, -72., 97.).contains(&Llama));
        // Australia from 1800.
        assert!(herded(-33., 150., 500.).is_empty());
        assert!(herded(-33., 150., 97.).contains(&Sheep));
    }

    #[test]
    fn later_animals_arrive_on_their_dates() {
        // Horses from about 2200 BCE, chickens from the early Iron Age, in Europe.
        assert!(!herded(48., 2., 4500.).contains(&Horse));
        assert!(herded(48., 2., 3500.).contains(&Horse));
        assert!(!herded(48., 2., 3500.).contains(&Chicken));
        assert!(herded(48., 2., 1000.).contains(&Chicken));
        // Zebu and buffalo in South Asia, not humpless cattle.
        let india = herded(25., 80., 1000.);
        assert!(india.contains(&Zebu) && india.contains(&Buffalo) && !india.contains(&Cattle));
        assert!(!herded(25., 80., 6000.).contains(&Buffalo));
        // Pigs leave the Near East after the Islamic conquests.
        assert!(herded(33., 44., 2000.).contains(&Pig));
        assert!(!herded(33., 44., 500.).contains(&Pig));
        // Every kind is kept somewhere today.
        let places = [
            (48., 2.),
            (25., 80.),
            (30., 110.),
            (-13.5, -72.),
            (10., 10.),
        ];
        for kind in super::Livestock::ALL {
            assert!(
                places
                    .iter()
                    .any(|&(lat, lon)| herded(lat, lon, 50.).contains(&kind)),
                "{kind:?}"
            );
        }
    }
}
