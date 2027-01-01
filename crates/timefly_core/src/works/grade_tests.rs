use super::*;
use crate::deep_time::YearsBp;
use crate::geo::{geo_to_render, latlon_to_geo};
use crate::landmarks::{armories, castles, power_plants};
use crate::region::falls_ground::{FallsGround, FallsPatch};
use crate::region::grid::{Field, RIVER_NONE, RegionGrid};
use crate::region::ground_feature::GroundFeature;
use crate::works::grade::{MAX_SHOULDER_M, SHOULDER_GRADE, raised_ground};
use bevy_math::DVec2;

const N: u32 = 129;
const SIZE_M: f64 = 32_768.0;
/// The column carrying a river in [`rolling`].
const RIVER_COL: usize = 70;

/// Rolling ground with a sea below 0 m and one river column: every branch of the grade.
fn rolling() -> Field {
    let n = N as usize;
    let elevation = (0..n * n)
        .map(|i| {
            let (row, col) = ((i / n) as f32, (i % n) as f32);
            18.0 + 22.0 * (col * 0.21).sin() * (row * 0.17).cos() - 0.08 * row
        })
        .collect();
    let mut f = Field::dry(N, SIZE_M, elevation, vec![[0; 4]; n * n]);
    f.water_level_m_mut().fill(0.0);
    for i in 0..n * n {
        f.ecology_mut()[i] = [9, 9, 9, 200];
        f.landuse_mut()[i] = [40, 30, 20, 10];
        if i % n == RIVER_COL {
            f.river_mut()[i] = [RIVER_NONE[0] ^ 1, 0, 0, 1];
        }
    }
    f
}

fn grid(year: i32, lat: f64, lon: f64) -> RegionGrid {
    RegionGrid {
        spec: RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        ),
        inner: rolling(),
        apron: rolling(),
        boulders: vec![],
    }
}

/// FNV-1a over every byte the grade may write.
fn digest(f: &Field) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |b: u8| h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
    for v in f.elevation_m().iter().chain(f.water_level_m()) {
        v.to_bits().to_le_bytes().into_iter().for_each(&mut eat);
    }
    for v in f.ecology().iter().chain(f.landuse()).chain(f.surface()) {
        v.iter().copied().for_each(&mut eat);
    }
    h
}

/// The fields the airport grade gave before it moved here (`aviation::grade`, main a540f9b).
/// Newark 1929 was re-pinned when Central Park (a pad from 1858) joined the landmark table: its
/// east end lies inside this 32.768 km grid, so the grade now flattens the park's pad too. The
/// airport's own grade is unchanged (without the park the old digest still holds). Re-pinned
/// again 2026-12-10, all but Chek Lap Kok 2026, when the small landmark pads nearby took the
/// detail relief off their footprints (`smooth_under`: water fade bytes only). The Newark 1929
/// grid also includes the unfinished Chrysler Building pad in Manhattan. Its 14.2 m
/// survey correction changes this grid. Grand Central Terminal (1913) also falls inside it.
/// Ellis Island's station lost its pad on 2026-12-23: it stands on narrow land.
/// London and New York city pads also reach the London and Newark grids.
/// Both Hong Kong grids have Kwai Chung's container yards levelled and dredged (2026-12-28),
/// and that of 1991 the cruise ships' berths at Ocean Terminal (2026-12-29).
/// Croydon 1929 was re-pinned on 2026-12-28 when Hyde Park, round the Serpentine, joined them,
/// and on 2026-12-29 when the Science Museum did.
/// Newark 1929 was re-pinned on 2026-12-30 when Central Park's sights got ground of their own.
/// All six were re-pinned on 2027-01-01 for the power plants in their grids, and again for the
/// Castles of the World entries in their grids.
/// London's three were re-pinned the same day when the Great Pagoda at Kew joined the table.
/// The controls below reproduce the earlier fields without those pads.
const AIRPORTS: [(i32, f64, f64, u64); 6] = [
    (1929, 51.36, -0.12, 0x093ee4fbd109c659),
    (1991, 51.4775, -0.4614, 0x5ff8fa3ecd05adda),
    (2026, 51.4775, -0.4614, 0xe2795f311baa4d40),
    (1991, 22.31355, 114.2055, 0xa460c2494258c970),
    (2026, 22.308, 113.918, 0x652add30cf00a128),
    (1929, 40.69, -74.17, 0x4ae25014c9bbda63),
];

#[test]
fn airport_grade_is_unchanged() {
    for (year, lat, lon, want) in AIRPORTS {
        let mut g = grid(year, lat, lon);
        assert!(
            !Works::for_region(&g.spec).works().is_empty(),
            "{year} {lat}"
        );
        grade(&mut g, &texel_wet);
        assert_eq!(digest(&g.inner), want, "{year} {lat} {lon}");
    }
}

fn before_city_pads(work: &Work) -> bool {
    // Only remove the New York and London batches, the two parks round a boating lake (Hyde
    // Park reaches London's grids), the Science Museum, Tate Britain, New York's old churches
    // and Museum of Modern Art, Central Park's sights, Kew's pagoda, the armories, the power
    // plants and the generic castles. All airport strips, earlier landmarks and generic venues
    // must still reproduce the original grades.
    !matches!(work, Work::Landmark(site) if matches!(site.entry.rank, 341..=370 | 382..=423 | 1689..=1693 | 2098..=2099 | 2151 | 2175..=2176 | 2221..=2242 | 2398)
        || [armories::GROUP, castles::GROUP, power_plants::GROUP].contains(&site.entry.group.as_str()))
}

#[test]
fn city_pads_account_for_the_changes_in_the_airport_grids() {
    for (year, lat, lon, expected) in [
        (1929, 51.36, -0.12, 0x1c22e0f43c20bd21),
        (1991, 51.4775, -0.4614, 0x12f670e177632a22),
        (2026, 51.4775, -0.4614, 0xc62500bf6ec52788),
        (1929, 40.69, -74.17, 0x4d8515fa2d9b2db),
    ] {
        let mut g = grid(year, lat, lon);
        let works = Works::for_region(&g.spec);
        let previous = Works::of(
            works
                .works()
                .iter()
                .filter(|w| before_city_pads(w))
                .cloned(),
        );
        grade_with(&mut g.inner, &previous);
        assert_eq!(digest(&g.inner), expected, "{year} {lat} {lon}");
    }
}

#[test]
fn newark_1929_keeps_its_earlier_grades_without_the_new_manhattan_pads() {
    let mut g = grid(1929, 40.69, -74.17);
    let works = Works::for_region(&g.spec);
    for (id, year) in [("grand-central", 1913), ("chrysler-building", 1929)] {
        let site = works
            .landmarks()
            .find(|site| site.entry.id == id)
            .expect("the Manhattan stage reaches the Newark grid");
        assert_eq!(site.stage.from, CalendarYear(year));
    }
    for (exclude, expected) in [
        (&["grand-central"][..], 0x73608841ab7f10f3),
        (
            &["grand-central", "chrysler-building"][..],
            0xc6ee32701269f5bb,
        ),
    ] {
        let previous = Works::of(works.works().iter().filter(|work| {
            before_city_pads(work) && !matches!(work, Work::Landmark(site) if exclude.contains(&site.entry.id.as_str()))
        }).cloned());
        g.inner = rolling();
        grade_with(&mut g.inner, &previous);
        assert_eq!(digest(&g.inner), expected, "without {exclude:?}");
    }
}

/// A pad `l × w` m with a `shoulder` m feather, at `height` (or the ground's), turned `yaw`
/// degrees clockwise from north.
fn pad(l: f64, w: f64, shoulder: f64, height: Option<f64>, yaw: f64) -> Pad {
    Pad {
        centre: DVec2::new(-3_000.0, 4_000.0),
        axis: DVec2::new(yaw.to_radians().sin(), -yaw.to_radians().cos()),
        half: DVec2::new(l / 2.0, w / 2.0),
        shoulder_m: shoulder,
        height_m: height,
        walled: false,
        cut_m: 0.0,
    }
}

fn step() -> f64 {
    SIZE_M / f64::from(N - 1)
}

fn point(p: &Pad, along: f64, across: f64) -> DVec2 {
    p.centre + p.axis * along + p.axis.perp() * across
}

fn texel(f: &Field, x: f64, z: f64) -> usize {
    let n = f.res() as usize;
    let step = f.size_m / (n - 1) as f64;
    let idx = |v: f64| ((v + f.size_m / 2.0) / step).round() as usize;
    idx(z) * n + idx(x)
}

#[test]
fn large_pads_grade_once() {
    // Each pad is graded once, by one of the two: Khufu's pad is the analytic features' at the
    // region grid's texel (the grid grade leaves it alone); a 1.2 km pad is the grid's.
    let giza = RegionSpec::new(geo_to_render(latlon_to_geo(29.98, 31.13)), YearsBp(0.0), 7);
    let works = Works::for_region(&giza);
    let khufu = works
        .landmarks()
        .find(|l| l.entry.id == "giza-khufu")
        .and_then(Pad::of)
        .expect("Khufu");
    assert!(!khufu.grid_graded(step()));
    let mut f = rolling();
    grade_with(&mut f, &works);
    // Only the water fade under the small pads changes (`smooth_under`); the ground is the
    // analytic features' to flatten.
    let mut unfaded = f.clone();
    let mut plain = rolling();
    for e in unfaded.ecology_mut().iter_mut().chain(plain.ecology_mut()) {
        e[3] = 0;
    }
    assert_eq!(digest(&unfaded), digest(&plain));
    assert_ne!(digest(&f), digest(&rolling()));

    let large = pad(1_200.0, 900.0, 200.0, Some(12.0), 30.0);
    assert!(large.grid_graded(step()));
    grade_pad(&mut f, &large, step());
    let before = rolling();
    let mut flat = 0;
    for (along, across) in [
        (0.0, 0.0),
        (500.0, 350.0),
        (-500.0, -350.0),
        (300.0, -200.0),
    ] {
        let p = point(&large, along, across);
        let i = texel(&f, p.x, p.y);
        if before.is_river(i) || before.elevation_m()[i] <= before.water_level_m()[i] {
            assert_eq!(
                f.elevation_m()[i],
                before.elevation_m()[i],
                "{along} {across}"
            );
            continue;
        }
        assert_eq!(f.elevation_m()[i], 12.0, "{along} {across}");
        assert_eq!(f.ecology()[i][3], 0);
        flat += 1;
    }
    assert!(flat >= 2, "{flat}");
    // Feathered: past the shoulder and a texel, the ground is as it was.
    let far = point(&large, 600.0 + 200.0 + step() + 1.0, 0.0);
    let i = texel(&f, far.x, far.y);
    assert_eq!(f.elevation_m()[i], before.elevation_m()[i]);
}

#[test]
fn grade_keeps_rivers() {
    // A pad across the river column and into the sea: neither is graded over.
    let before = rolling();
    let mut f = rolling();
    let p = pad(12_000.0, 12_000.0, 300.0, Some(40.0), 0.0);
    grade_pad(&mut f, &p, step());
    let n = N as usize;
    let mut graded = 0;
    let mut river_under = false;
    for i in 0..n * n {
        let wet = before.elevation_m()[i] <= before.water_level_m()[i];
        if before.is_river(i) || wet {
            assert_eq!(f.elevation_m()[i], before.elevation_m()[i], "{i}");
            let (x, z) = before.local_of((i / n) as u32, (i % n) as u32);
            river_under |= before.is_river(i) && p.outside(DVec2::new(x, z)) == 0.0;
        } else {
            graded += usize::from(f.elevation_m()[i] != before.elevation_m()[i]);
        }
    }
    assert!(graded > 500, "{graded}");
    assert!(river_under);
}

/// A dry plateau sloping gently east, 60 m and up: no water, no rivers.
fn plateau() -> Field {
    let n = N as usize;
    let elevation = (0..n * n)
        .map(|i| 60.0 + 0.3 * (i % n) as f32 + 4.0 * ((i / n) as f32 * 0.4).sin())
        .collect();
    let mut f = Field::dry(N, SIZE_M, elevation, vec![[0; 4]; n * n]);
    f.water_level_m_mut().fill(0.0);
    f
}

#[test]
fn small_pads_lie_flat_among_the_ground_features() {
    // Giza's pads are narrower than two texels: none touches the grid; each joins the craters,
    // flat at its height over the footprint, and the land past its shoulder is as it was.
    let mut g = grid(2026, 29.98, 31.13);
    g.inner = plateau();
    g.apron = plateau();
    // Giza's own works: Cairo's generic stadiums share the region but not this test.
    let works = Works::of(
        Works::for_region(&g.spec)
            .works()
            .iter()
            .filter(|w| matches!(w, Work::Landmark(l) if l.entry.group == "giza"))
            .cloned(),
    );
    let pads: Vec<Pad> = works
        .landmarks()
        .filter_map(Pad::of)
        .filter(|p| !p.grid_graded(step()))
        .collect();
    assert!(pads.len() >= 4, "{}", pads.len());
    let before = g.clone();
    // As `grade` does, over those works alone.
    grade_with(&mut g.inner, &works);
    let laid = analytic_pads(&g.inner, &works, &[], &texel_wet);
    g.inner.ground_features_mut().extend(laid);
    assert_eq!(digest(&g.inner), digest(&before.inner));
    assert_eq!(
        g.ground_features().len(),
        before.ground_features().len() + pads.len()
    );
    // The ground the CPU and shader read: the inner field, then each crater record in turn.
    let blended = |g: &RegionGrid, p: DVec2| {
        let h = g.inner.height_at(p.x, p.y).expect("on the field");
        g.ground_features()
            .iter()
            .fold(h, |h, c| c.height(p.x as f32, p.y as f32, h))
    };
    for pad in &pads {
        let height = pad
            .height_m
            .map(|h| h as f32)
            .or_else(|| pad.mean_ground(&before.inner, &[]))
            .expect("on the field");
        // Inside: flat, unless a neighbouring pad's shoulder overlaps it.
        let centre = blended(&g, pad.centre);
        assert!((centre - height).abs() < 0.5, "{centre} {height}");
        // Well clear of every pad: untouched.
        let far = point(pad, pad.half.x + 2_000.0, 0.0);
        assert_eq!(blended(&g, far), blended(&before, far));
    }
}

#[test]
fn analytic_pads_keep_off_water() {
    // The same pads over the sea are left out.
    let mut f = plateau();
    f.water_level_m_mut().fill(500.0);
    let giza = RegionSpec::new(geo_to_render(latlon_to_geo(29.98, 31.13)), YearsBp(0.0), 7);
    assert!(analytic_pads(&f, &Works::for_region(&giza), &[], &texel_wet).is_empty());
    assert!(!analytic_pads(&plateau(), &Works::for_region(&giza), &[], &texel_wet).is_empty());
}

#[test]
fn submerged_pad_in_sea_emits_bank_and_sea_level_water() {
    // Itsukushima Shrine: height_m = -2.5, anchor in the bay, rear over dry shore.
    let mut g = grid(1950, 34.296524, 132.319133);
    let works = Works::for_region(&g.spec);
    let shrine = works
        .landmarks()
        .find(|l| l.entry.id == "itsukushima-shrine")
        .expect("Itsukushima Shrine stands in 1950");
    // Sea water at 0.0 m over the centre and dry shore (+2.0 m) on the south-east half.
    let n = g.inner.res() as usize;
    let shore_dir = -shrine.axis.perp();
    for r in 0..n {
        for c in 0..n {
            let (x, z) = g.inner.local_of(r as u32, c as u32);
            let along = (DVec2::new(x, z) - shrine.centre).dot(shore_dir);
            let i = r * n + c;
            if along > 20.0 {
                g.inner.elevation_m_mut()[i] = 2.0;
                g.inner.water_level_m_mut()[i] =
                    2.0 - crate::hydrology::params::NO_WATER_DROP_M as f32;
            } else {
                g.inner.elevation_m_mut()[i] = -3.0;
                g.inner.water_level_m_mut()[i] = 0.0;
            }
        }
    }
    g.apron = g.inner.clone();
    let laid = analytic_pads(&g.inner, &works, &[], &texel_wet);
    assert!(laid.iter().any(|f| {
        matches!(
            f.shape,
            crate::region::ground_feature::GroundShape::Bank { .. }
        ) && (f.elevation_m - (-2.5)).abs() < 1e-4
    }));
    assert!(
        laid.iter()
            .any(|f| f.is_gorge_water() && f.elevation_m == 0.0)
    );
    g.inner.ground_features_mut().extend(laid);
    // A formerly-dry shore point inside the shrine's footprint is now at -2.5 m under sea water.
    let rear = shrine.point(0.0, -100.0);
    let raw_h = g.inner.height_at(rear.x, rear.y).expect("on the field");
    let ground_h = g
        .ground_features()
        .iter()
        .fold(raw_h, |h, f| f.height(rear.x as f32, rear.y as f32, h));
    assert!((ground_h - (-2.5)).abs() < 0.01, "{ground_h}");
    let (level_m, flow) =
        GroundFeature::gorge_water_at(g.ground_features(), rear.x as f32, rear.y as f32)
            .expect("sea-level water covers rear of footprint");
    assert!((level_m - 0.0).abs() < 1e-4);
    assert_eq!(flow, [0.0, 0.0]);
    assert!((level_m - ground_h - 2.5).abs() < 0.01);

    // On an inland lake (standing water > SEA_LEVEL_SLACK_M), the submerged pad is still skipped.
    let mut lake = g.inner.clone();
    lake.ground_features_mut().clear();
    lake.elevation_m_mut().fill(-3.0);
    lake.water_level_m_mut().fill(5.0);
    let only_shrine = Works::of(vec![Work::Landmark(shrine.clone())]);
    assert!(analytic_pads(&lake, &only_shrine, &[], &texel_wet).is_empty());

    // On a river texel, the submerged pad is also skipped.
    let mut river = g.inner.clone();
    river.ground_features_mut().clear();
    river.elevation_m_mut().fill(-3.0);
    river.water_level_m_mut().fill(0.0);
    let ci = texel(&river, shrine.centre.x, shrine.centre.y);
    river.river_mut()[ci] = crate::region::grid::encode_river(10.0, 1.0, 0.0, 0.0);
    assert!(analytic_pads(&river, &only_shrine, &[], &texel_wet).is_empty());
}

#[test]
fn rushmore_s_relief_rises_round_the_carving_and_keeps_off_water() {
    // Mount Rushmore's neighbouring granite knobs (Tony, 2026-12-09: the mountain stood alone
    // on a plain): each a record among the craters, raising the ground toward its surveyed top
    // and leaving the land past its radius alone.
    let mut g = grid(2026, 43.878944, -103.458921);
    g.inner = plateau();
    g.apron = plateau();
    let works = Works::for_region(&g.spec);
    let rushmore = works
        .landmarks()
        .find(|l| l.entry.id == "mount-rushmore")
        .expect("Mount Rushmore stands at present");
    let relief = rushmore.entry.relief.as_ref().expect("its relief");
    let knobs = relief_knobs(&g.inner, &g.spec, &texel_wet);
    assert_eq!(knobs.len(), relief.knobs_m.len());
    assert!(knobs.iter().all(|k| !k.is_pad()));
    // North and east at the anchor: the first knob lies where its offsets say.
    let [e, n, top, radius] = relief.knobs_m[0];
    let at = rushmore.centre + rushmore.north().perp() * e + rushmore.north() * n;
    let [x, z] = knobs[0].centre;
    let (r, t) = (knobs[0].half_span_m, knobs[0].elevation_m);
    assert!((f64::from(x) - at.x).abs() < 0.01 && (f64::from(z) - at.y).abs() < 0.01);
    assert_eq!((r, t), (radius as f32, top as f32));
    // North is -z near the region's centre.
    assert!(rushmore.north().y < -0.99, "{}", rushmore.north());
    // No knob rises inside the carving's footprint: the mountain's model draws that.
    for &[e, n, _, radius] in &relief.knobs_m {
        let p = rushmore.centre + rushmore.north().perp() * e + rushmore.north() * n;
        assert!(!rushmore.contains(p, radius), "{e} {n} {radius}");
    }
    // The ground under a knob's centre reaches its top; far off it is untouched.
    g.inner.ground_features_mut().extend(knobs.iter().copied());
    let blended = |g: &RegionGrid, x: f32, z: f32| {
        let h = g
            .inner
            .height_at(f64::from(x), f64::from(z))
            .expect("on the field");
        g.ground_features().iter().fold(h, |h, c| c.height(x, z, h))
    };
    let tallest = knobs
        .iter()
        .max_by(|a, b| a.elevation_m.total_cmp(&b.elevation_m))
        .unwrap();
    let [x, z] = tallest.centre;
    let top = tallest.elevation_m;
    assert!(blended(&g, x, z) >= top - 0.01);
    let far = rushmore.centre + DVec2::new(9_000.0, 0.0);
    let flat = g.inner.height_at(far.x, far.y).unwrap();
    assert_eq!(blended(&g, far.x as f32, far.y as f32), flat);
    // Over water, none.
    let mut sea = plateau();
    sea.water_level_m_mut().fill(5_000.0);
    assert!(relief_knobs(&sea, &g.spec, &texel_wet).is_empty());
}

/// Machu Picchu's ridge and peaks stand before the Inca build on them (1450), and Potala's hill
/// before the palace: until 2026-12-22 the rock came with the building.
#[test]
fn a_landmarks_rock_stands_before_the_landmark() {
    for (id, year, lat, lon) in [
        ("machu-picchu", 1350, -13.163425, -72.545021),
        ("potala", 1600, 29.6580286, 91.1174675),
    ] {
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            7,
        );
        let standing = Works::for_region(&spec);
        assert!(standing.landmarks().all(|l| l.entry.id != id), "{id}");
        let entry = (crate::landmarks::table::shipped().entries.iter())
            .find(|e| e.id == id)
            .unwrap();
        let knobs = relief_knobs(&plateau(), &spec, &|_: &Field, _: DVec2| false);
        assert_eq!(knobs.len(), entry.relief.as_ref().unwrap().knobs_m.len());
    }
    // Before the ice-age eras the ground is not today's.
    let old = RegionSpec::new(
        geo_to_render(latlon_to_geo(-13.163425, -72.545021)),
        YearsBp(66.0e6),
        7,
    );
    assert!(relief_knobs(&plateau(), &old, &|_: &Field, _: DVec2| false).is_empty());
}

#[test]
fn a_wild_precinct_has_its_fields_taken_out_of_the_land_use() {
    // Mount Rushmore's precinct: every texel within a texel of it loses its fields, pasture,
    // built ground and felled clearing; the land beyond keeps its own.
    let mut g = grid(2026, 43.878944, -103.458921);
    let works = Works::for_region(&g.spec);
    let rushmore = works
        .landmarks()
        .find(|l| l.entry.id == "mount-rushmore")
        .unwrap();
    let area = rushmore.precinct.expect("its precinct");
    // Some unknown land use stays unknown.
    let unknown = texel(&g.inner, area.centre.x, area.centre.y);
    g.inner.landuse_mut()[unknown] = crate::region::grid::LANDUSE_NONE;
    grade_with(&mut g.inner, &works);
    let n = g.inner.res() as usize;
    let widened = crate::landmarks::Area {
        half: area.half + step(),
        ..area
    };
    let (mut cleared, mut kept) = (0, 0);
    for i in 0..n * n {
        let (x, z) = g.inner.local_of((i / n) as u32, (i % n) as u32);
        let lu = g.inner.landuse()[i];
        if i == unknown {
            assert_eq!(lu, crate::region::grid::LANDUSE_NONE);
        } else if widened.contains(DVec2::new(x, z)) {
            assert_eq!(lu, [0; 4], "{x} {z}");
            cleared += 1;
        } else if (DVec2::new(x, z) - area.centre).length() > 3_000.0 {
            assert_eq!(lu, [40, 30, 20, 10]);
            kept += 1;
        }
    }
    assert!(cleared >= 4, "{cleared}");
    assert!(kept > 0);
}

/// Ground rising `grade` m per m toward -x (west), level along z.
fn slope(grade: f32) -> Field {
    let n = N as usize;
    let step = (SIZE_M / f64::from(N - 1)) as f32;
    let elevation = (0..n * n)
        .map(|i| 100.0 - grade * ((i % n) as f32 * step - SIZE_M as f32 / 2.0))
        .collect();
    let mut f = Field::dry(N, SIZE_M, elevation, vec![[0; 4]; n * n]);
    f.water_level_m_mut().fill(-1_000.0);
    f
}

#[test]
fn shoulders_widen_to_meet_rising_ground_gently() {
    // Giza from above: a 40 m shoulder cut into ground rising west left a steep bank facing
    // away from the sun, a dark band beside each pyramid. The shoulder widens until its mean
    // grade is at most SHOULDER_GRADE, up to MAX_SHOULDER_M.
    let mut p = pad(230.0, 230.0, 40.0, None, 0.0);
    p.centre = DVec2::ZERO;
    let gentle = slope(0.001);
    assert_eq!(
        p.shoulder_for(&gentle, &[], 100.0),
        40.0,
        "level ground keeps the table's"
    );
    let f = slope(0.04);
    let height = f64::from(p.mean_ground(&f, &[]).expect("on the field"));
    let shoulder = p.shoulder_for(&f, &[], height);
    assert!(shoulder > 40.0 && shoulder < MAX_SHOULDER_M, "{shoulder}");
    let crater = GroundFeature::pad(
        [0.0, 0.0],
        [115.0, 115.0],
        p.axis.y.atan2(p.axis.x) as f32,
        height as f32,
        shoulder as f32,
    );
    // The steepest grade across the west bank, sampled every metre.
    let ground = |x: f64| {
        let g = f.height_at(x, 0.0).expect("on the field");
        f64::from(crater.height(x as f32, 0.0, g))
    };
    let steepest = (115..(115 + shoulder as i32 + 2))
        .map(|d| (ground(-f64::from(d) - 1.0) - ground(-f64::from(d))).abs())
        .fold(0.0, f64::max);
    // The land's own 0.04 adds to the bank's.
    assert!(steepest <= 1.5 * SHOULDER_GRADE + 0.04 + 0.01, "{steepest}");
    // Far ground is never the reason: a steep wall caps at MAX_SHOULDER_M.
    assert_eq!(p.shoulder_for(&slope(0.5), &[], 100.0), MAX_SHOULDER_M);
}

#[test]
fn a_walled_pad_keeps_its_own_shoulder() {
    // Versailles: the groves' terrace, 9 m below Latona's, widened its shoulder to 160 m and
    // graded Latona's 190 m terrace into a ramp. A terrace held by walls keeps its 15 m.
    let mut p = pad(230.0, 230.0, 15.0, Some(100.0), 0.0);
    p.centre = DVec2::ZERO;
    p.walled = true;
    assert_eq!(p.shoulder_for(&slope(0.5), &[], 100.0), 15.0);
}

/// The one test here that reads the terrain context. `works` may not import `terrain`, and the
/// architecture check lets only a test module cross contexts: it knows one by an inline
/// `#[cfg(test)] mod`, not by this file's name.
#[cfg(test)]
mod lit {
    use super::*;

    #[test]
    fn pads_are_lit_as_the_land_they_were_cut_from() {
        use crate::terrain::{blended_height_m, lit_height_m, surface_normal};
        // A pad cut into ground rising west: its bank is in the drawn height, not in the lit one.
        let mut g = grid(2026, 29.98, 31.13);
        g.inner = slope(0.04);
        g.apron = slope(0.04);
        g.inner.ground_features_mut().push(GroundFeature::pad(
            [0.0, 0.0],
            [115.0, 115.0],
            0.0,
            100.0,
            40.0,
        ));
        let (x, z) = (-140.0, 0.0);
        assert_ne!(blended_height_m(&g, x, z), lit_height_m(&g, x, z));
        let n = surface_normal(&g, [x, z], x, z);
        let mut bare = g.clone();
        bare.inner.ground_features_mut().clear();
        assert_eq!(n, surface_normal(&bare, [x, z], x, z));
    }
}

#[test]
fn rushmore_keeps_plants_off_its_cleared_middle_only() {
    // The footprint clears only the ground under the granite; between it and the footprint's
    // edge the pines stand (2026-12-09 renders: a bare pad round the mountain's foot).
    let g = grid(2026, 43.878944, -103.458921);
    let works = Works::for_region(&g.spec);
    let rushmore = works
        .landmarks()
        .find(|l| l.entry.id == "mount-rushmore")
        .expect("Mount Rushmore stands at present");
    let clear = rushmore.clear_half();
    assert!(clear.x < rushmore.half.x && clear.y < rushmore.half.y);
    let at = |along: f64, across: f64| {
        let p = rushmore.point(along, across);
        works.reserved(p.x, p.y)
    };
    assert!(at(0.0, 0.0));
    assert!(at(clear.x - 1.0, clear.y - 1.0));
    // Inside the footprint, past the cleared middle: no reservation.
    assert!(!at(clear.x + 20.0, 0.0));
    assert!(!at(0.0, -(clear.y + 20.0)));
    assert!(!at(rushmore.half.x - 5.0, rushmore.half.y - 5.0));
}

#[test]
fn bagan_clears_round_each_monument_and_keeps_the_land_between() {
    // A field of monuments over the plain (Task 25): each temple's spot is cleared of plants
    // and houses, while the fields and villages between them stay.
    let main = crate::landmarks::table::shipped()
        .entries
        .iter()
        .find(|e| e.id == "bagan")
        .expect("Bagan's main cell");
    let g = grid(2026, main.anchor[0], main.anchor[1]);
    let works = Works::for_region(&g.spec);
    let bagan = works
        .landmarks()
        .find(|l| l.entry.id == "bagan")
        .expect("Bagan stands at present");
    let spots = bagan.entry.footprint.spots_m.as_ref().unwrap();
    let [a, c, r] = spots[0];
    let on = bagan.point(a, c);
    assert!(works.reserved(on.x, on.y));
    // Between the monuments, inside the footprint: the land's own.
    let open = (0..40)
        .flat_map(|i| (0..40).map(move |j| (i, j)))
        .map(|(i, j)| {
            (
                -bagan.half.x + (f64::from(i) + 0.5) * bagan.half.x / 20.0,
                -bagan.half.y + (f64::from(j) + 0.5) * bagan.half.y / 20.0,
            )
        })
        .find(|&(x, z)| {
            spots
                .iter()
                .all(|&[sa, sc, sr]| DVec2::new(x - sa, z - sc).length() > sr + 60.0)
        })
        .expect("open ground among the monuments");
    let p = bagan.point(open.0, open.1);
    assert!(!works.reserved(p.x, p.y));
    // A house may stand there, but not on a monument.
    let house = DVec2::splat(4.0);
    assert!(!works.overlaps_landmark(p, bagan.axis, house));
    assert!(works.overlaps_landmark(on, bagan.axis, house));
    assert!(r > 0.0);
}

#[test]
fn a_knob_beside_water_narrows_rather_than_going() {
    // Machu Picchu's ridge above the Urubamba (2026-12-10 renders): a knob whose inner half
    // reaches drawn water keeps its summit, narrowed until its inner half is dry.
    let g = grid(2026, 43.878944, -103.458921);
    let works = Works::for_region(&g.spec);
    let rushmore = works
        .landmarks()
        .find(|l| l.entry.id == "mount-rushmore")
        .unwrap();
    let [e, n, _, radius] = rushmore.entry.relief.as_ref().unwrap().knobs_m[0];
    let at = rushmore.centre + rushmore.north().perp() * e + rushmore.north() * n;
    let mut f = plateau();
    let step = f.spacing_m();
    // Water on the knob's row of texels, between a texel and a texel plus its full radius off
    // its centre: within its reach (the inner half and a texel's margin), not within the
    // narrowest knob's.
    let n = f.res() as usize;
    let texel_of = |v: f64| ((v + f.size_m / 2.0) / step).round() as usize;
    let row = texel_of(at.y);
    let (i, d) = (0..n)
        .map(|c| {
            let (x, z) = f.local_of(row as u32, c as u32);
            (row * n + c, DVec2::new(x, z).distance(at))
        })
        .filter(|&(_, d)| d > step + 20.0 && d < step + radius / 2.0 - 20.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a texel in the band");
    f.water_level_m_mut()[i] = f.elevation_m()[i] + 5.0;
    let knobs = relief_knobs(&f, &g.spec, &texel_wet);
    let knob = knobs
        .iter()
        .find(|k| {
            let [x, z] = k.centre;
            (f64::from(x) - at.x).abs() < 0.01 && (f64::from(z) - at.y).abs() < 0.01
        })
        .unwrap_or_else(|| panic!("the knob went: step {step} m, water {d} m off"));
    let r = knob.half_span_m;
    assert!(f64::from(r) < radius, "{r} of {radius}");
    assert!(
        f64::from(r) / 2.0 + step < d + step,
        "{r} with water {d} m off"
    );
}

#[test]
fn an_analytic_pad_takes_the_detail_relief_off_its_footprint() {
    // St. Peter's piazza drew as grass (2026-12-10 renders): the terrain's detail relief rose
    // over the paving on a pad too small for the grid. Every texel whose cell reaches the pad
    // loses its water fade, so the bilinear fade is 0 all over the footprint; far off the
    // land keeps its own.
    let mut f = rolling();
    let p = pad(250.0, 180.0, 20.0, None, 30.0);
    assert!(!p.grid_graded(step()));
    let n = f.res() as usize;
    for e in f.ecology_mut() {
        e[3] = 255;
    }
    smooth_under(&mut f, &p, step());
    for (u, v) in [(0.0, 0.0), (1.0, 1.0), (-1.0, 0.5), (0.3, -1.0)] {
        let q = point(&p, u * 125.0, v * 90.0);
        // The four texels round the point.
        let (fx, fz) = (
            (q.x + f.size_m / 2.0) / step(),
            (q.y + f.size_m / 2.0) / step(),
        );
        for (r, c) in [
            (fz.floor(), fx.floor()),
            (fz.floor(), fx.ceil()),
            (fz.ceil(), fx.floor()),
            (fz.ceil(), fx.ceil()),
        ] {
            assert_eq!(f.ecology()[r as usize * n + c as usize][3], 0, "{u} {v}");
        }
    }
    let far = point(&p, 3_000.0, 0.0);
    assert_eq!(f.ecology()[texel(&f, far.x, far.y)][3], 255);
}

#[test]
fn pads_and_knobs_read_the_water_they_are_given() {
    // The region gives the works its drawn water (`terrain::drawn::field_wet`): a river's dry
    // banks are not water there (2026-12-10). Whatever reader they get decides.
    let giza = RegionSpec::new(geo_to_render(latlon_to_geo(29.98, 31.13)), YearsBp(0.0), 7);
    let works = Works::for_region(&giza);
    let f = plateau();
    assert!(!analytic_pads(&f, &works, &[], &|_: &Field, _: DVec2| false).is_empty());
    assert!(analytic_pads(&f, &works, &[], &|_: &Field, _: DVec2| true).is_empty());
    let rushmore = grid(2026, 43.878944, -103.458921);
    assert!(!relief_knobs(&f, &rushmore.spec, &|_: &Field, _: DVec2| false).is_empty());
    assert!(relief_knobs(&f, &rushmore.spec, &|_: &Field, _: DVec2| true).is_empty());
}

/// A flat 40 m inner field round Mount Royal at `years`, its texels of `biome`.
fn flat_round_mount_royal(
    years: f64,
    biome: crate::region::biome::BiomeClass,
) -> (Field, RegionSpec) {
    let spec = RegionSpec {
        inner_res: 129,
        apron_res: 65,
        ..RegionSpec::new(
            geo_to_render(latlon_to_geo(45.50, -73.58)),
            YearsBp(years),
            1,
        )
    };
    let n = 129usize;
    let mut f = Field::dry(
        129,
        32_768.0,
        vec![40.0; n * n],
        vec![[biome as u8, 0, 0, 0]; n * n],
    );
    f.water_level_m_mut().fill(0.0);
    (f, spec)
}

fn nowhere_wet(_: &Field, _: DVec2) -> bool {
    false
}

#[test]
fn mount_royal_rises_to_its_summit_in_todays_terrain_only() {
    use crate::region::biome::BiomeClass;
    let (f, spec) = flat_round_mount_royal(0.0, BiomeClass::TemperateBroadleaf);
    let knobs = crate::works::hill_knobs(&f, &spec, &nowhere_wet);
    let royal = crate::landmarks::hills::shipped()
        .hills
        .iter()
        .find(|h| h.id == "mount-royal")
        .unwrap();
    assert_eq!(knobs.len(), royal.knobs_m.len());
    // The summit: the ground the knobs raise at the anchor's own point.
    let basis = spec.frame().basis();
    let (x, z) = basis
        .dir_to_local(geo_to_render(latlon_to_geo(45.5065, -73.5877)))
        .unwrap();
    let h = knobs
        .iter()
        .fold(40.0_f32, |h, k| k.height(x as f32, z as f32, h));
    assert!(h > 215.0 && h <= 233.5, "{h}");
    // An ice-age region (past today's terrain) or one under the ice draws no hill.
    let (f, spec) = flat_round_mount_royal(
        crate::landmarks::hills::HILLS_MAX_YEARS + 1.0,
        BiomeClass::TemperateBroadleaf,
    );
    assert!(crate::works::hill_knobs(&f, &spec, &nowhere_wet).is_empty());
    let (f, spec) = flat_round_mount_royal(20_000.0, BiomeClass::IceCap);
    assert!(crate::works::hill_knobs(&f, &spec, &nowhere_wet).is_empty());
}

#[test]
fn a_hill_keeps_its_knobs_by_the_sea_and_drops_them_in_a_lake() {
    use crate::region::biome::BiomeClass;
    let royal = crate::landmarks::hills::shipped()
        .hills
        .iter()
        .find(|h| h.id == "mount-royal")
        .unwrap()
        .knobs_m
        .len();
    // The coarse coast drowns the hill's ground: the sea (level 0) drops no knob.
    let (mut f, spec) = flat_round_mount_royal(0.0, BiomeClass::TemperateBroadleaf);
    f.elevation_m_mut().fill(-5.0);
    assert_eq!(crate::works::hill_knobs(&f, &spec, &texel_wet).len(), royal);
    // A lake over the same ground (level 30 m, over ground at 20 m) drops every knob.
    f.elevation_m_mut().fill(20.0);
    f.water_level_m_mut().fill(30.0);
    assert!(crate::works::hill_knobs(&f, &spec, &texel_wet).is_empty());
}

#[test]
fn castle_nick_keeps_the_saddle_between_the_whin_sill_crags() {
    let lat = 55.0036_f64;
    let lon = -2.37576;
    let region = grid(2026, lat, lon);
    let knobs = crate::works::hill_knobs(&region.inner, &region.spec, &nowhere_wet);
    let basis = region.spec.frame().basis();
    // Shipped ETOPO heights and Environment Agency bare-earth heights along a
    // west–east transect through Milecastle 39. The fit follows both shoulders.
    for (east, coarse, survey) in [
        (-50.0, 233.1_f32, 275.0_f32),
        (0.0, 232.6, 258.3),
        (50.0, 232.1, 268.6),
    ] {
        let sample_lon = lon + east / (111_195.0 * lat.to_radians().cos());
        let (x, z) = basis
            .dir_to_local(geo_to_render(latlon_to_geo(lat, sample_lon)))
            .unwrap();
        let fitted = knobs
            .iter()
            .fold(coarse, |h, k| k.height(x as f32, z as f32, h));
        assert!((fitted - survey).abs() < 2.0, "{east} m east: {fitted}");
    }
}

#[test]
fn lalibela_church_floor_is_cut_below_the_original_surface() {
    let mut g = grid(2026, 12.03163, 39.04114);
    g.inner = plateau();
    let works = Works::of(
        Works::for_region(&g.spec)
            .works()
            .iter()
            .filter(|w| matches!(w,Work::Landmark(l) if l.entry.id=="lalibela-giyorgis"))
            .cloned(),
    );
    let pad = works.landmarks().find_map(Pad::of).unwrap();
    let surface = pad.mean_ground(&g.inner, &[]).unwrap();
    let cut = analytic_pads(&g.inner, &works, &[], &texel_wet);
    assert_eq!(cut.len(), 1);
    let floor = cut[0].height(pad.centre.x as f32, pad.centre.y as f32, surface);
    assert!((surface - floor - 12.).abs() < 0.1);
    let lip = pad.centre + pad.axis * (pad.half.x + pad.shoulder_m + 0.05);
    assert!((cut[0].height(lip.x as f32, lip.y as f32, surface) - surface).abs() < 0.1);
    assert!(pad.half.x + pad.shoulder_m <= 12.91);
}

/// Sutro Tower's pad, whose height is the mean ground under it, lies on top of the hill that
/// a city's survey restores, not at the bottom of a pit through it.
#[test]
fn a_landmark_on_a_restored_hill_stands_on_top_of_it() {
    let mut g = grid(2026, 37.75523, -122.45284);
    g.inner = plateau();
    let coarse = 100.0_f32;
    g.inner.elevation_m_mut().fill(coarse);
    let sutro = Works::for_region(&g.spec)
        .landmarks()
        .filter(|l| l.entry.id == "sutro-tower")
        .find_map(Pad::of)
        .unwrap();
    assert_eq!(sutro.height_m, None);
    // A round hill 160 m high, as steep as the real one.
    let nodes = (0..81 * 81).map(|i| {
        let from_top = f32::hypot((i % 81) as f32 - 40.0, (i / 81) as f32 - 40.0) * 24.0;
        [coarse + (160.0 - 0.3 * from_top).max(0.0), 1.0]
    });
    let hill = FallsPatch {
        centre: [sutro.centre.x as f32, sutro.centre.y as f32],
        yaw_rad: 0.0,
        step_m: 24.0,
        shoulder_m: 100.0,
        base_m: 0.0,
        columns: 81,
        rows: 81,
        land: true,
        nodes: nodes.collect(),
    };
    g.inner.set_falls(FallsGround::new(vec![hill]));
    grade(&mut g, &nowhere_wet);
    let ground = |p: DVec2| raised_ground(&g.inner, g.ground_features(), p).unwrap();
    let top = ground(sutro.centre);
    assert!(top > coarse + 80.0, "{top}");
    // Its bank meets the hill round it: no cliff of more than one in one.
    for out in 0..40 {
        let at = |m: f64| ground(sutro.centre + sutro.axis * (sutro.half.x + m));
        let out = f64::from(out) * 5.0;
        let step = (at(out + 5.0) - at(out)).abs();
        assert!(step < 5.0, "{step} m in 5 m, {out} m off the pad");
    }
}

/// A pad's mean ground is over its whole footprint, turned with it.
#[test]
fn a_pads_mean_ground_covers_its_footprint() {
    let n = N as usize;
    let step = SIZE_M / f64::from(N - 1);
    for turn in [0.0, std::f64::consts::FRAC_PI_2] {
        // A valley along each axis: 1 m up per 100 m along the pad's length, 2 across it.
        let axis = DVec2::from_angle(turn);
        let elevation = (0..n * n)
            .map(|i| {
                let x = (i % n) as f64 * step - SIZE_M / 2.0;
                let z = (i / n) as f64 * step - SIZE_M / 2.0;
                let p = DVec2::new(x, z);
                (p.dot(axis).abs() / 100.0 + p.dot(axis.perp()).abs() / 50.0) as f32
            })
            .collect();
        let f = Field::dry(N, SIZE_M, elevation, vec![[0; 4]; n * n]);
        let pad = Pad {
            centre: DVec2::ZERO,
            axis,
            half: DVec2::new(4_096.0, 1_024.0),
            shoulder_m: 0.0,
            height_m: None,
            cut_m: 0.0,
            walled: false,
        };
        // Five samples a side: |-1|, |-1/2|, 0, 1/2 and 1 average 0.6 of the half size.
        let want = 0.6 * (40.96 + 20.48);
        let got = f64::from(pad.mean_ground(&f, &[]).unwrap());
        assert!((got - want).abs() < 0.01, "{got} for {want}");
    }
}

#[test]
fn ships_have_deep_water_right_up_to_every_quay() {
    // Hong Kong's quays look at each other over a narrow channel, and lie end to end.
    let mut grid = grid(2026, 22.3434, 114.1214);
    grade(&mut grid, &nowhere_wet);
    let mut docks = crate::transport::docks::for_region(&grid.spec);
    docks.retain(|d| d.middle.abs().max_element() < SIZE_M / 2.0 - 2_000.0);
    assert!(docks.len() > 3);
    let ground = |p: DVec2| raised_ground(&grid.inner, grid.ground_features(), p).unwrap();
    for dock in docks {
        for along in [-0.45, -0.2, 0.0, 0.2, 0.45] {
            let edge = dock.middle + dock.along() * along * dock.length_m;
            for out in [15.0, 40.0, 60.0] {
                let bed = ground(edge + dock.out * out);
                assert!(bed < -12.0, "{along} {out}: {bed}");
            }
            let yard = ground(edge - dock.out * 60.0);
            assert!((yard - 3.0).abs() < 0.05, "{along}: {yard}");
        }
    }
}

#[test]
fn cruise_ships_have_deep_water_beside_their_piers() {
    let mut grid = grid(2026, 25.7765, -80.17);
    grade(&mut grid, &nowhere_wet);
    let mut berths = crate::transport::cruise_berths::for_region(&grid.spec);
    berths.retain(|b| b.middle.abs().max_element() < SIZE_M / 2.0 - 2_000.0);
    assert!(berths.len() >= 4);
    let ground = |p: DVec2| raised_ground(&grid.inner, grid.ground_features(), p).unwrap();
    for b in berths {
        for along in [-0.5, -0.25, 0.0, 0.25, 0.5] {
            for across in [-0.35, 0.0, 0.5] {
                let at = b.ship_at()
                    + b.along() * along * b.ship.length_m
                    + b.out * across * b.ship.beam_m;
                let bed = f64::from(ground(at));
                assert!(bed < -b.ship.draft_m - 0.5, "{along} {across}: {bed}");
            }
        }
    }
}
