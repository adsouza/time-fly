//! The works grade (landmark plan D4, B6; Task 4): the one pass that bakes built works into the
//! region grid, after the post pass, so that CPU collision and the GPU terrain read the same
//! ground. Airport strips grade as they always have ([`crate::aviation::grade_strip`]); then
//! landmark pads too large for the analytic ground features, two texels or more on both sides,
//! flatten to their height and feather into the land over their shoulder. Later kinds join in
//! D4's order: reclamation (sea to land), reservoirs (land to lake), pits, then large pads.
//!
//! Rivers and open water are never graded over: the reality checks of the water stay as they
//! were (scope doc 2.1).

use super::{Work, Works};
use crate::aviation;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::hills::HILLS_MAX_YEARS;
use crate::landmarks::park_ground;
use crate::landmarks::table::{RELIEF_REACH_M, Relief};
use crate::landmarks::{GroundKind, Placed};
use crate::region::grid::{Field, MAX_GRADED_STEP_M, RegionGrid, RegionSpec};
use crate::region::ground_feature::{GroundFeature, GroundShape};
use crate::transport::docks;
use bevy_math::DVec2;

mod terraces;

/// The fewest texels a pad spans on its shorter side to be graded into the grid; smaller pads
/// are the analytic ground features' (D4).
pub const GRID_PAD_TEXELS: f64 = 2.0;
/// The steepest mean grade (rise over run) of a pad's shoulder where it meets the land: the
/// smoothstep's steepest point is 1.5 times this, about 7°. A steeper bank, cut into rising
/// ground, faces away from the sun and reads from above as a dark band beside the footprint
/// (Giza's pyramids, west and south).
pub const SHOULDER_GRADE: f64 = 1.0 / 12.0;
/// The lattice (m) [`wet_within`] reads the water on: a sixth of the radius, within these.
const WET_LATTICE_M: [f64; 2] = [10.0, 40.0];
/// Standing water this far (m) above sea level (0) is a lake's, not the sea's ([`inland_wet`]).
const SEA_LEVEL_SLACK_M: f32 = 0.5;
/// How far (m) a container yard's ground lies under its paving, and how far in from the quay's
/// edge the bed of the basin rises to it.
const UNDER_PAVING_M: f64 = 0.4;
const QUAY_WALL_M: f64 = 10.0;
/// The steepest bank round a pad among Central Park's hills.
const HILL_GRADE: f64 = 1.0 / 3.0;
/// The widest (m) a shoulder grows to meet the land at [`SHOULDER_GRADE`].
pub const MAX_SHOULDER_M: f64 = 160.0;

/// Grade the region's works into its inner field, and lay the gorges cut at dams
/// ([`super::gorges`]), the relief knobs and the analytic pads of the landmarks too small for
/// the grid among its ground features.
pub fn grade(grid: &mut RegionGrid, wet: Wet) {
    let works = Works::for_region(&grid.spec);
    grade_with(&mut grid.inner, &works);
    let mut raised = relief_knobs(&grid.inner, &grid.spec, wet);
    raised.extend(hill_knobs(&grid.inner, &grid.spec, wet));
    let mut pads = analytic_pads(&grid.inner, &works, &raised, wet);
    pads.extend(quays(
        &mut grid.inner,
        &docks::quaysides(&grid.spec),
        &raised,
    ));
    grid.inner.ground_features_mut().extend(raised);
    // Cut surveyed channels after restoring narrow ridges, so their shores meet the ridge.
    if step_m(&grid.inner) <= MAX_GRADED_STEP_M {
        grid.inner
            .ground_features_mut()
            .extend(super::gorges::records(&grid.spec));
        grid.inner
            .ground_features_mut()
            .extend(excavation_records(&grid.spec));
    }
    grid.inner.ground_features_mut().extend(pads);
}

/// The ground of the container docks and the cruise berths: level yards just under their paving
/// (only cut down to it under a cruise berth's pier, which stands on piles), behind basins dredged
/// deep enough for the ships right up to the quay. The basins come last, and all are banks, which the terrain lays in this order: a yard's shoulder can reach far and would
/// fill the water before its own quay or the next one.
fn quays(f: &mut Field, quays: &[docks::Quayside], raised: &[GroundFeature]) -> Vec<GroundFeature> {
    let step = step_m(f);
    if step > MAX_GRADED_STEP_M {
        return Vec::new();
    }
    let level = f64::from(docks::DECK_M) - UNDER_PAVING_M;
    let pad = |along: DVec2, (centre, half), height_m, shoulder_m| Pad {
        centre,
        axis: along,
        half,
        shoulder_m,
        height_m: Some(height_m),
        cut_m: 0.0,
        walled: false,
    };
    let mut records = Vec::new();
    for (quay, ground) in quays.iter().filter_map(|q| Some((q, q.ground?))) {
        let yard = pad(quay.along, ground, level, 12.0);
        smooth_under(f, &yard, step);
        if !quay.filled {
            records.push(cut(&yard, level, yard.shoulder_m));
            continue;
        }
        // No wider than the basin: past it, it would raise the sea bed, and surf would break there.
        let shoulder = yard.shoulder_for(f, raised, level).min(docks::BASIN_M);
        records.push(bank(&yard, level, shoulder));
    }
    for quay in quays {
        // The quay's paving stands over the last of the slope.
        let basin = pad(quay.along, quay.basin, -quay.depth_m, QUAY_WALL_M);
        smooth_under(f, &basin, step);
        let deep = bank(&basin, -quay.depth_m, QUAY_WALL_M);
        emit_sea_basin(&mut records, &basin, deep, QUAY_WALL_M);
    }
    records
}

/// A long pad's ground where the land is higher than it, and the land as it is where not.
fn cut(pad: &Pad, height_m: f64, shoulder_m: f64) -> GroundFeature {
    GroundFeature {
        centre: pad.centre.as_vec2().to_array(),
        // It is as far round each end as at the sides.
        half_span_m: (pad.half.x - pad.half.y) as f32,
        elevation_m: height_m as f32,
        shape: GroundShape::Bed {
            yaw_rad: pad.axis.y.atan2(pad.axis.x) as f32,
            shoulder_m: shoulder_m as f32,
            half_width_m: pad.half.y as f32,
        },
    }
}

/// A pad's ground as part of the relief.
fn bank(pad: &Pad, height_m: f64, shoulder_m: f64) -> GroundFeature {
    GroundFeature {
        centre: pad.centre.as_vec2().to_array(),
        half_span_m: pad.half.x as f32,
        elevation_m: height_m as f32,
        shape: GroundShape::Bank {
            yaw_rad: pad.axis.y.atan2(pad.axis.x) as f32,
            shoulder_m: shoulder_m as f32,
            half_width_m: pad.half.y as f32,
        },
    }
}

/// Restore the envelope of a present-day excavation before cutting the benches of the
/// selected stage: a modern elevation tile can already have a large pit in a pre-mining year.
/// At a reflector site the natural karst depression predates construction.
fn excavation_records(spec: &RegionSpec) -> Vec<GroundFeature> {
    if spec.snapshot.0 > crate::region::fine_relief::FINE_RELIEF_MAX_YEARS {
        return vec![];
    }
    static SITES: std::sync::OnceLock<Vec<&'static crate::landmarks::Entry>> =
        std::sync::OnceLock::new();
    let sites = SITES.get_or_init(|| {
        crate::landmarks::table::shipped()
            .entries
            .iter()
            .filter(|e| {
                e.stages
                    .iter()
                    .any(|s| s.model() == "open_pit" || karst_basin(s).is_some())
            })
            .collect()
    });
    let basis = spec.frame().basis();
    let mut records = Vec::new();
    for e in sites {
        let [lat, lon] = e.anchor;
        let local = |lat| {
            basis
                .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
                .map(|(x, z)| DVec2::new(x, z))
        };
        let Some(c) = local(lat) else { continue };
        if c.abs().max_element() > crate::region::REGION_SIZE_M / 2. + e.reach_m() {
            continue;
        }
        let current = crate::landmarks::standing_at(e, spec.snapshot);
        if let Some(basin) = e.stages.first().and_then(karst_basin) {
            records.push(reflector_basin(c, basin, current.is_some()));
            continue;
        }
        let Some(n) = local(lat + 0.001) else {
            continue;
        };
        let north = (n - c).normalize();
        let yaw = north.y.atan2(north.x) + e.yaw_deg.to_radians();
        let Some(rim) = e.ground.height_m else {
            continue;
        };
        let at = [c.x as f32, c.y as f32];
        let rim = rim as f32;
        // A modern tile can contain a later excavation. Restore the mountain smoothly over
        // the widest worked area; levelling that entire area creates an artificial plateau
        // around the small early Bingham pit, with a cliff at the modern rim.
        let widest = e
            .stages
            .iter()
            .filter_map(|s| s.pit_m())
            .map(|[a, b, _]| a.max(b) as f32)
            .fold(0.0_f32, f32::max);
        records.push(GroundFeature::knob(at, widest, rim));
        if let Some((stage, [a, b, depth])) = current.and_then(|s| Some((s, s.pit_m()?))) {
            // Seat the active pit's lip on a narrow, feathered shoulder where the coarse
            // tile misses the local ridge. Outside it the original hills remain.
            let radius = a.max(b) as f32;
            let shoulder = |depth_m: f32| GroundFeature {
                centre: at,
                half_span_m: radius,
                elevation_m: rim,
                shape: GroundShape::Cone {
                    depth_m,
                    slope: 0.,
                    extent_m: radius + (radius * 0.4).clamp(60., 390.),
                },
            };
            if stage.sheer_pit() {
                records.push(shoulder(depth as f32));
                continue;
            }
            records.push(shoulder(0.));
            records.push(GroundFeature {
                centre: at,
                half_span_m: a as f32,
                elevation_m: rim,
                shape: GroundShape::Pit {
                    yaw_rad: yaw as f32,
                    depth_m: depth as f32,
                    half_width_m: b as f32,
                },
            });
        }
    }
    records
}

/// A radio telescope's karst sinkhole `[radius, rim, natural floor, built floor]`, where the
/// stage has one.
fn karst_basin(stage: &crate::landmarks::table::Stage) -> Option<[f32; 4]> {
    match &stage.params {
        crate::landmarks::params::Params::Reflector(p) => p.karst_basin_m,
        _ => None,
    }
}

/// A natural karst depression, with the extra excavation for the reflector only once `built`.
/// `basin` is [rim radius, lowest saddle, natural floor, excavated floor], in metres. The
/// smooth, circular crater profile carries both the drawn and sampled ground.
fn reflector_basin(c: DVec2, basin: [f32; 4], built: bool) -> GroundFeature {
    let [radius, rim, natural, dug] = basin;
    let floor = if built { dug } else { natural };
    GroundFeature {
        centre: [c.x as f32, c.y as f32],
        half_span_m: radius,
        elevation_m: rim,
        shape: GroundShape::Cone {
            depth_m: rim - floor,
            slope: 0.,
            extent_m: radius + 240.,
        },
    }
}

/// The landmarks' relief ([`crate::landmarks::table::Relief`]) as knob records
/// ([`GroundFeature::knob`]), in the region frame. The rock is older than what was built on it,
/// so it stands at every date drawn from today's terrain ([`HILLS_MAX_YEARS`]), before the
/// landmark's first stage too. A knob whose inner half reaches a river or open water is left
/// out, so no rock rises over the water the pass drew.
pub fn relief_knobs(f: &Field, spec: &RegionSpec, wet: Wet) -> Vec<GroundFeature> {
    if step_m(f) > MAX_GRADED_STEP_M || spec.snapshot.0 > HILLS_MAX_YEARS {
        return Vec::new();
    }
    static SITES: std::sync::OnceLock<Vec<(&'static crate::landmarks::Entry, &'static Relief)>> =
        std::sync::OnceLock::new();
    let sites = SITES.get_or_init(|| {
        (crate::landmarks::table::shipped().entries.iter())
            .filter_map(|e| Some((e, e.relief.as_ref()?)))
            .collect()
    });
    sites
        .iter()
        .filter_map(|&(e, relief)| {
            Some(surveyed_knobs(
                f,
                frame_at(f, spec, e.anchor)?,
                &relief.knobs_m,
                wet,
            ))
        })
        .flatten()
        .collect()
}

/// The region-local place of `anchor` (lat, lon) and the unit direction of north there, if its
/// surveyed knobs can reach the field ([`RELIEF_REACH_M`]).
fn frame_at(f: &Field, spec: &RegionSpec, [lat, lon]: [f64; 2]) -> Option<(DVec2, DVec2)> {
    let basis = spec.frame().basis();
    let local = |lat: f64| {
        basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .map(|(x, z)| DVec2::new(x, z))
    };
    let centre = local(lat)?;
    if centre.abs().max_element() > f.size_m / 2.0 + RELIEF_REACH_M {
        return None;
    }
    // A point 100 m north of it.
    let north = (local(lat + 100.0 / 111_195.0)? - centre).normalize();
    Some((centre, north))
}

/// `knobs_m` (`[east, north, top, radius]` from `centre`) as knob records, each kept off the
/// water ([`dry_radius`]); those off the field are left out.
fn surveyed_knobs(
    f: &Field,
    (centre, north): (DVec2, DVec2),
    knobs_m: &[[f64; 4]],
    wet: Wet,
) -> Vec<GroundFeature> {
    let east = north.perp();
    knobs_m
        .iter()
        .filter_map(|&[e, n, top, radius]| {
            let at = centre + east * e + north * n;
            let radius = dry_radius(f, at, radius, wet)?;
            Some(GroundFeature::knob(
                [at.x as f32, at.y as f32],
                radius as f32,
                top as f32,
            ))
        })
        .collect()
}

/// The surveyed hills' knobs ([`crate::landmarks::hills`]) in the region frame: in regions drawn
/// from today's terrain ([`HILLS_MAX_YEARS`]), for each hill not under
/// an ice cap, each knob kept off rivers and lakes as a landmark's relief is ([`dry_radius`]).
/// The sea does not drop a knob ([`inland_wet`]): the fit keeps each hill's knobs off the
/// surveyed sea already, and the one-minute coast drowns the shore of a hill on a narrow
/// headland (Sugarloaf and Urca, whose summit knobs went: 2026-12-11 renders). Knobs off the
/// inner field are left out.
pub fn hill_knobs(f: &Field, spec: &RegionSpec, wet: Wet) -> Vec<GroundFeature> {
    use crate::region::biome::BiomeClass;
    if step_m(f) > MAX_GRADED_STEP_M || spec.snapshot.0 > HILLS_MAX_YEARS {
        return Vec::new();
    }
    let inland = |f: &Field, p: DVec2| inland_wet(f, p, wet);
    let mut out = Vec::new();
    for h in &crate::landmarks::hills::shipped().hills {
        let Some(at) = frame_at(f, spec, h.anchor) else {
            continue;
        };
        let iced = texel(f, at.0)
            .is_some_and(|i| BiomeClass::from_u8(f.surface()[i][0]) == Some(BiomeClass::IceCap));
        if !iced {
            out.extend(surveyed_knobs(f, at, &h.knobs_m, &inland));
        }
    }
    out
}

/// Whether `wet` holds at region-local `p` and the water is not the open sea: a river runs in a
/// texel round `p`'s nearest (its ribbon reaches over the dry texels beside it), or one of them
/// holds standing water above sea level ([`SEA_LEVEL_SLACK_M`]), a lake.
pub fn inland_wet(f: &Field, p: DVec2, wet: Wet) -> bool {
    if !wet(f, p) {
        return false;
    }
    let Some(i) = texel(f, p) else {
        return true;
    };
    let n = f.res() as usize;
    let (r, c) = (i / n, i % n);
    (r.saturating_sub(1)..=(r + 1).min(n - 1)).any(|r| {
        (c.saturating_sub(1)..=(c + 1).min(n - 1)).any(|c| {
            let j = r * n + c;
            f.is_river(j)
                || (f.water_level_m()[j] > SEA_LEVEL_SLACK_M
                    && f.water_level_m()[j] > f.elevation_m()[j])
        })
    })
}

/// The widest radius (m), up to `radius`, at which a knob at `p` keeps its inner half off the
/// water: shrunk in steps of a fifth, down to the narrowest a relief allows, else `None`. A knob
/// beside a river keeps its summit, narrower, rather than going (Machu Picchu's ridge above
/// the Urubamba, 2026-12-10 renders).
fn dry_radius(f: &Field, p: DVec2, radius: f64, wet: Wet) -> Option<f64> {
    let narrowest = crate::landmarks::table::RELIEF_RADIUS_M[0];
    let mut r = radius;
    loop {
        if !wet_within(f, p, r / 2.0, wet) {
            return Some(r);
        }
        if r <= narrowest {
            return None;
        }
        r = (r * 0.8).max(narrowest);
    }
}

/// Whether water stands within `radius` metres of region-local `p` (`wet` on a lattice over
/// the disc), or `p` lies off the field. Measured from `p` itself, not the texel it falls in: on the inner field's 293 m
/// texels that rounding dropped every knob within about 450 m of a river (Machu Picchu's ridge
/// over the Urubamba, 2026-12-10).
fn wet_within(f: &Field, p: DVec2, radius: f64, wet: Wet) -> bool {
    if texel(f, p).is_none() {
        return true;
    }
    // A lattice over the disc, fine enough that no ribbon narrower than it slips between.
    let s = (radius / 6.0).clamp(WET_LATTICE_M[0], WET_LATTICE_M[1]);
    let k = (radius / s).ceil() as i64;
    (-k..=k).any(|i| {
        (-k..=k).any(|j| {
            let d = DVec2::new(i as f64, j as f64) * s;
            d.length() <= radius && wet(f, p + d)
        })
    })
}

/// Emits a submerged sea basin (`GroundShape::Bank`) and a matching sea-level
/// `GroundShape::GorgeWater` capsule so sea water fills the pad and shoulder even where coarse
/// coastal texels were dry.
fn emit_sea_basin(
    records: &mut Vec<GroundFeature>,
    pad: &Pad,
    mut base: GroundFeature,
    shoulder: f64,
) {
    if let GroundShape::Pad {
        yaw_rad,
        shoulder_m,
        half_width_m,
    } = base.shape
    {
        base.shape = GroundShape::Bank {
            yaw_rad,
            shoulder_m,
            half_width_m,
        };
    }
    records.push(base);
    let (long_axis, long_half, short_half) = if pad.half.y > pad.half.x {
        (pad.axis.perp(), pad.half.y, pad.half.x)
    } else {
        (pad.axis, pad.half.x, pad.half.y)
    };
    let a = (pad.centre - long_axis * long_half).as_vec2().to_array();
    let b = (pad.centre + long_axis * long_half).as_vec2().to_array();
    records.push(GroundFeature::gorge_water(
        a,
        b,
        [0.0, 0.0],
        (short_half + shoulder) as f32,
    ));
}

/// The bilinear ground (m) of `f` at region-local `p` with its surveyed patches and the knobs of
/// `raised` on it, or `None` off the field.
pub(super) fn raised_ground(f: &Field, raised: &[GroundFeature], p: DVec2) -> Option<f32> {
    let (x, z) = (p.x as f32, p.y as f32);
    let ground = f.falls().fold(x, z, f.height_at(p.x, p.y)?);
    Some(raised.iter().fold(ground, |h, k| k.height(x, z, h)))
}

/// The analytic ground features (D4) of the landmark pads that the grid grade leaves alone,
/// narrower than [`GRID_PAD_TEXELS`]: each flat at its surveyed height, or the mean ground under
/// its footprint, and blending into the land over its shoulder. A pad whose centre lies on a
/// river or inland lake is left out, as is a non-negative pad on the sea. A negative-height pad
/// whose centre lies in the sea is emitted as a submerged sea basin filled to sea level.
/// Terraced water uses the pad height as a datum for sloping ground instead.
///
/// The ground under and round a pad is the field's with the knobs of `raised` on it, the
/// hills and relief the pads are laid over: Sutro Tower's pad, levelled at the coarse field's
/// height, stood 80 m down a pit in the hill its knobs restore (2026-12-27).
pub fn analytic_pads(
    f: &Field,
    works: &Works,
    raised: &[GroundFeature],
    wet: Wet,
) -> Vec<GroundFeature> {
    let step = step_m(f);
    if step > MAX_GRADED_STEP_M {
        return Vec::new();
    }
    let mut records = Vec::new();
    // What is dug into the park's hills comes last, so that no neighbour's bank fills it.
    let mut dug = Vec::new();
    let park = works.landmarks().find(|l| l.entry.id == park_ground::PARK);
    for landmark in works.landmarks() {
        let Some(pad) = Pad::of(landmark).filter(|p| !p.grid_graded(step)) else {
            continue;
        };
        if texel(f, pad.centre).is_none() {
            continue;
        }
        let sea_basin = pad.height_m.is_some_and(|h| h < 0.0)
            && wet(f, pad.centre)
            && !inland_wet(f, pad.centre, wet);
        if wet(f, pad.centre) && !sea_basin {
            continue;
        }
        let Some(height) = pad
            .height_m
            .map(|h| h as f32)
            .or_else(|| pad.mean_ground(f, raised).map(|h| h - pad.cut_m as f32))
        else {
            continue;
        };
        // The hills are laid over the field later, under the pads. A cut there is measured from the
        // park's level, which its waters share.
        let park = park.filter(|park| park_ground::holds(park, pad.centre));
        let hill = park.filter(|_| pad.cut_m == 0.0);
        let height = height
            + hill.map_or(0.0, |park| {
                park_ground::under(park, pad.centre, pad.axis, pad.half) as f32
            });
        let shoulder = match hill {
            // Among hills the bank is short and steep, or it would level the hill round the pad.
            Some(park) => pad.shoulder_over(HILL_GRADE, f64::from(height), |p| {
                raised_ground(f, raised, p).map(|h| h + park_ground::over(park, p))
            }),
            None => pad.shoulder_for(f, raised, f64::from(height)),
        };
        let base = GroundFeature::pad(
            [pad.centre.x as f32, pad.centre.y as f32],
            [pad.half.x as f32, pad.half.y as f32],
            pad.axis.y.atan2(pad.axis.x) as f32,
            height,
            shoulder as f32,
        );
        if sea_basin {
            emit_sea_basin(&mut records, &pad, base, shoulder);
        } else if landmark.stage.model() == "terraced_water" {
            terraces::grade(&mut records, landmark, base, f, wet);
        } else if park.is_some() && hill.is_none() {
            dug.push(base);
        } else {
            records.push(base);
        }
    }
    records.append(&mut dug);
    records
}

/// The index of the texel nearest region-local `p`, if it lies on the field.
fn texel(f: &Field, p: DVec2) -> Option<usize> {
    let (step, last) = (step_m(f), f64::from(f.res() - 1));
    let at = |v: f64| {
        let t = ((v + f.size_m / 2.0) / step).round();
        (0.0..=last).contains(&t).then_some(t as usize)
    };
    Some(at(p.y)? * f.res() as usize + at(p.x)?)
}

fn dry(f: &Field, i: usize) -> bool {
    !f.is_river(i) && f.elevation_m()[i] > f.water_level_m()[i]
}

/// Whether the water stands at region-local `p` on field `f` (a reader the works are given):
/// regions read it as drawn (`terrain::drawn::field_wet`), since a river carries its ribbon on
/// the dry texels either side of it too.
pub type Wet<'a> = &'a dyn Fn(&Field, DVec2) -> bool;

/// The texel rule, for tests and readers without the drawn water: `p` off the field, or its
/// nearest texel a river's (dry banks included) or under standing water.
pub fn texel_wet(f: &Field, p: DVec2) -> bool {
    texel(f, p).is_none_or(|i| !dry(f, i))
}

/// Grade `works` into `f`, strips first, in the order given.
pub fn grade_with(f: &mut Field, works: &Works) {
    let step = step_m(f);
    if step > MAX_GRADED_STEP_M {
        return;
    }
    for work in works.works() {
        if let Work::Strip(s) = work {
            aviation::grade_strip(f, s);
        }
    }
    for pad in works.landmarks().filter_map(Pad::of) {
        if pad.grid_graded(step) {
            grade_pad(f, &pad, step);
        } else {
            smooth_under(f, &pad, step);
        }
    }
    for area in works
        .landmarks()
        .filter(|l| l.wild_precinct())
        .filter_map(|l| l.precinct)
    {
        leave_wild(f, &area, step);
    }
}

/// Clears the land use (fields, pasture, built ground and felled clearing) from every texel
/// within a texel of a wild precinct ([`crate::landmarks::table::PrecinctGround::Wild`]), so
/// neither the painted fields nor the plants' clearing reach into it and the land's own cover
/// stands there. Unknown land use stays unknown.
pub fn leave_wild(f: &mut Field, area: &crate::landmarks::Area, step: f64) {
    let n = f.res() as usize;
    let reach = area.half.length() + step;
    let size = f.size_m;
    let idx = |v: f64| ((v + size / 2.0) / step).clamp(0.0, (n - 1) as f64) as usize;
    let (lo, hi) = (area.centre - reach, area.centre + reach);
    let widened = crate::landmarks::Area {
        half: area.half + step,
        ..*area
    };
    for row in idx(lo.y)..=idx(hi.y) {
        for col in idx(lo.x)..=idx(hi.x) {
            let (x, z) = f.local_of(row as u32, col as u32);
            if !widened.contains(DVec2::new(x, z)) {
                continue;
            }
            for share in &mut f.landuse_mut()[row * n + col] {
                if *share != crate::region::grid::LANDUSE_UNKNOWN {
                    *share = 0;
                }
            }
        }
    }
}

fn step_m(f: &Field) -> f64 {
    f.size_m / f64::from(f.res() - 1)
}

/// A pad to grade: a landmark's footprint (region-local, as [`Placed`]) and its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pad {
    pub centre: DVec2,
    /// The unit length axis.
    pub axis: DVec2,
    /// Half the length and width (m).
    pub half: DVec2,
    /// The feather band (m) outside the footprint.
    pub shoulder_m: f64,
    /// The surveyed height (m), if any; otherwise the ground under the footprint decides.
    pub height_m: Option<f64>,
    /// Depth excavated below the local grade in an unsurveyed pad.
    pub cut_m: f64,
    /// Held by retaining walls: the shoulder never widens ([`Pad::shoulder_for`]).
    pub walled: bool,
}

impl Pad {
    /// The pad of a landmark whose ground is a pad.
    pub fn of(l: &Placed) -> Option<Pad> {
        let (kind, height_m) = l.ground();
        (kind == GroundKind::Pad).then_some(Pad {
            centre: l.centre,
            axis: l.axis,
            // An excavation's cleared floor may stop inside the model's rock rim.
            // Its shoulder meets the original hillside behind the carved face.
            half: if l.entry.ground.cut_m > 0.0 {
                l.clear_half()
            } else {
                l.half
            },
            shoulder_m: l.entry.ground.shoulder_m,
            height_m,
            cut_m: l.entry.ground.cut_m,
            walled: l.entry.ground.walled,
        })
    }

    /// Whether the grid grade, rather than the analytic ground features, flattens the pad at
    /// texel size `step` (m): [`GRID_PAD_TEXELS`] or more on its shorter side.
    pub fn grid_graded(&self, step: f64) -> bool {
        2.0 * self.half.min_element() >= GRID_PAD_TEXELS * step
    }

    /// The mean bilinear ground (m) over a 5 × 5 lattice spanning the footprint, or `None` if
    /// it lies off the field, with the knobs of `raised` on it.
    pub fn mean_ground(&self, f: &Field, raised: &[GroundFeature]) -> Option<f32> {
        let steps = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let mut sum = 0.0f64;
        for u in steps {
            for v in steps {
                let p = self.centre
                    + self.axis * (u * self.half.x)
                    + self.axis.perp() * (v * self.half.y);
                sum += f64::from(raised_ground(f, raised, p)?);
            }
        }
        Some((sum / 25.0) as f32)
    }

    /// The shoulder (m) over which the pad at `height` meets the land round it no steeper than
    /// [`SHOULDER_GRADE`]: the table's, widened by the largest step between `height` and the
    /// ground where the bank ends, up to [`MAX_SHOULDER_M`]. The ground is read twice, at the
    /// table's shoulder and again where the widened bank ends, with the knobs of `raised` on it.
    pub fn shoulder_for(&self, f: &Field, raised: &[GroundFeature], height: f64) -> f64 {
        self.shoulder_over(SHOULDER_GRADE, height, |p| raised_ground(f, raised, p))
    }

    /// [`Self::shoulder_for`] no steeper than `grade`, over any `ground`.
    fn shoulder_over(&self, grade: f64, height: f64, ground: impl Fn(DVec2) -> Option<f32>) -> f64 {
        let mut shoulder = self.shoulder_m;
        if self.walled {
            return shoulder;
        }
        for _ in 0..2 {
            let step = self
                .ring(shoulder)
                .filter_map(&ground)
                .fold(0.0f64, |m, g| m.max((f64::from(g) - height).abs()));
            shoulder = shoulder.max((step / grade).min(MAX_SHOULDER_M));
        }
        shoulder
    }

    /// Points `out` m outside the footprint, nine along each side.
    fn ring(&self, out: f64) -> impl Iterator<Item = DVec2> + '_ {
        let grown = self.half + out;
        [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .into_iter()
            .flat_map(move |(a, c)| {
                (0..9).map(move |k| {
                    let s = f64::from(k) / 4.0 - 1.0;
                    let (u, v) = if a == 0.0 {
                        (s * self.half.x, c * grown.y)
                    } else {
                        (a * grown.x, s * self.half.y)
                    };
                    self.centre + self.axis * u + self.axis.perp() * v
                })
            })
    }

    /// How far outside the footprint (m) region-local `p` lies; 0 inside.
    pub fn outside(&self, p: DVec2) -> f64 {
        let d = p - self.centre;
        let q = DVec2::new(d.dot(self.axis).abs(), d.dot(self.axis.perp()).abs()) - self.half;
        q.max(DVec2::ZERO).length()
    }
}

/// Takes the terrain's detail relief off an analytic pad ([`analytic_pads`]): the water fade of
/// every texel whose cell reaches the footprint goes to 0, so the relief (which reads the fade
/// bilinearly) is 0 over the whole footprint, as on a grid-graded pad. Without it a pad drew up
/// to about 1.2 m of relief near the camera and buried the surfaces laid on it (St. Peter's
/// piazza drew as grass, 2026-12-10 renders). The relief comes back within about a texel round.
pub fn smooth_under(f: &mut Field, pad: &Pad, step: f64) {
    let n = f.res() as usize;
    let reach = pad.half.length() + step;
    let size = f.size_m;
    let idx = |v: f64| ((v + size / 2.0) / step).clamp(0.0, (n - 1) as f64) as usize;
    let (lo, hi) = (pad.centre - reach, pad.centre + reach);
    for row in idx(lo.y)..=idx(hi.y) {
        for col in idx(lo.x)..=idx(hi.x) {
            let (x, z) = f.local_of(row as u32, col as u32);
            if pad.outside(DVec2::new(x, z)) < step * std::f64::consts::SQRT_2 {
                f.ecology_mut()[row * n + col][3] = 0;
            }
        }
    }
}

/// Flatten `pad`'s footprint to its height and feather it out over its shoulder
/// ([`Pad::shoulder_for`]) plus a texel, so the blend shows at the grid's resolution. Without a surveyed height, the mean of the dry
/// ground inside the footprint decides. Trees inside the footprint go; rivers and water stay.
pub fn grade_pad(f: &mut Field, pad: &Pad, step: f64) {
    let n = f.res() as usize;
    let reach = pad.half.length() + MAX_SHOULDER_M.max(pad.shoulder_m) + step;
    let size = f.size_m;
    let idx = |v: f64| ((v + size / 2.0) / step).clamp(0.0, (n - 1) as f64) as usize;
    let (lo, hi) = (pad.centre - reach, pad.centre + reach);
    let texels = || {
        (idx(lo.y)..=idx(hi.y)).flat_map(move |row| (idx(lo.x)..=idx(hi.x)).map(move |c| (row, c)))
    };
    let height = match pad.height_m {
        Some(h) => h as f32,
        None => {
            let (mut sum, mut count) = (0.0f64, 0u32);
            for (row, col) in texels() {
                let i = row * n + col;
                let (x, z) = f.local_of(row as u32, col as u32);
                if dry(f, i) && pad.outside(DVec2::new(x, z)) == 0.0 {
                    sum += f64::from(f.elevation_m()[i]);
                    count += 1;
                }
            }
            if count == 0 {
                return;
            }
            (sum / f64::from(count) - pad.cut_m) as f32
        }
    };
    let feather = pad.shoulder_for(f, &[], f64::from(height)) + step;
    for (row, col) in texels() {
        let i = row * n + col;
        let (x, z) = f.local_of(row as u32, col as u32);
        let d = pad.outside(DVec2::new(x, z));
        if d >= feather || !dry(f, i) {
            continue;
        }
        let t = (1.0 - d / feather) as f32;
        let w = t * t * (3.0 - 2.0 * t);
        let h = f.elevation_m()[i];
        f.elevation_m_mut()[i] = h + (height - h) * w;
        if d == 0.0 {
            f.ecology_mut()[i][3] = 0;
        }
    }
}

#[cfg(test)]
mod excavation_tests {
    use super::*;
    use crate::deep_time::YearsBp;

    #[test]
    fn radio_reflectors_clear_their_surveyed_karst_depressions() {
        let table = crate::landmarks::table::shipped();
        for (id, natural_floor) in [("arecibo", 235.0), ("fast", 841.2)] {
            let entry = table.entries.iter().find(|e| e.id == id).unwrap();
            let [lat, lon] = entry.anchor;
            let at = |year| {
                let spec = RegionSpec::new(
                    geo_to_render(latlon_to_geo(lat, lon)),
                    YearsBp::of_year(year),
                    7,
                );
                excavation_records(&spec)[0]
            };
            assert!((at(1929).height(0., 0., 500.) - natural_floor).abs() < 0.2);
            let basin = at(2026);
            let crate::landmarks::params::Params::Reflector(p) = &entry.stages[0].params else {
                panic!("Arecibo is a reflector");
            };
            let (r, sag) = (p.radius_m, p.sag_m);
            let sphere = (r * r + sag * sag) / (2. * sag);
            let vertex = entry.ground.height_m.unwrap() as f32 + 1.;
            for i in 0..=100 {
                let x = r * i as f32 / 100.;
                let dish = vertex + sphere - (sphere * sphere - x * x).sqrt();
                let floor = basin.height(x, 0., 500.);
                assert!(floor < dish - 1., "{id} at {x}: floor {floor}, dish {dish}");
            }
            assert!(basin.height(r, 0., 500.) > vertex + 0.8 * sag, "{id}");
        }
    }

    #[test]
    fn early_bingham_workings_leave_sloping_ground_outside_the_pit() {
        let entry = crate::landmarks::table::shipped()
            .entries
            .iter()
            .find(|e| e.id == "bingham-canyon")
            .unwrap();
        let [lat, lon] = entry.anchor;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(1929),
            7,
        );
        let records = excavation_records(&spec);
        let at = |x| records.iter().fold(2000., |h, r| r.height(x, 0., h));
        // The 2,168 m mean rim feathers into a 2,000 m regional hillside.
        assert!(at(1200.) > at(1650.) + 30.);
        assert!(at(1650.) < 2050.);
        assert_eq!(at(2500.), 2000.);
    }

    #[test]
    fn mirs_modern_cut_is_backfilled_before_mining_and_deepens_with_its_benches() {
        let floor = |year| {
            let spec = RegionSpec::new(
                geo_to_render(latlon_to_geo(62.5295, 113.9934)),
                YearsBp::of_year(year),
                7,
            );
            let records = excavation_records(&spec);
            records.iter().fold(-190., |h, r| r.height(0., 0., h))
        };
        assert!((floor(1929) - 335.).abs() < 0.01);
        assert!((floor(1991) + 5.).abs() < 0.01);
        assert!((floor(2026) + 190.).abs() < 0.01);
    }
}
