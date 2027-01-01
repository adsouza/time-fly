use super::*;
use crate::region::falls_ground::FallsGround;
use crate::region::frame::RegionFrame;

fn basis(f: &Falls) -> FrameBasis {
    RegionFrame::at(f.lat, f.lon).basis()
}

/// Country a coarse survey blurred: a slope 500 m long down each falls, and no river.
struct Slope {
    brink: [f32; 2],
    down: [f32; 2],
    levels: [f32; 2],
}

impl Land for Slope {
    fn height_m(&self, at: [f32; 2]) -> f32 {
        let along: f32 = (0..2).map(|k| (at[k] - self.brink[k]) * self.down[k]).sum();
        let t = (along / 500.0 + 0.5).clamp(0.0, 1.0);
        self.levels[0] + (self.levels[1] - self.levels[0]) * t
    }

    fn river(&self, _: [f32; 2]) -> Option<made::River> {
        None
    }

    fn lake_m(&self, _: [f32; 2]) -> Option<f32> {
        None
    }
}

fn slope(f: &Falls, age: YearsBp) -> Slope {
    let curtains = f.curtains(age);
    let sheet = curtains.iter().max_by_key(|c| c.columns.len());
    let Some(sheet) = sheet else {
        return Slope {
            brink: [0.0; 2],
            down: [1.0, 0.0],
            levels: [0.0; 2],
        };
    };
    let p = f.patches[sheet.patch]
        .laid(&basis(f), Vec::new())
        .expect("near");
    let column = &sheet.columns[sheet.columns.len() / 2];
    let [x, lip, z] = p.local(column.point(1));
    Slope {
        brink: [x, z],
        down: p.turned(column.out),
        levels: [lip + 4.0, lip - column.drop_m()],
    }
}

fn laid(f: &Falls, age: YearsBp) -> Option<Vec<FallsPatch>> {
    f.ground(age, &basis(f), &slope(f, age), |_| 0.0)
}

fn falls(id: &str) -> &'static Falls {
    all().iter().find(|f| f.id == id).expect("a falls")
}

#[test]
fn the_great_falls_are_there_with_their_cited_drops() {
    // The drop (m) of each at its highest: Niagara's Horseshoe 57, Victoria 108, Iguazu's Devil's
    // Throat 62 to 82, Angel's plunge 807, Kaieteur 226, Yosemite's Upper Fall 440, Gullfoss' lower
    // step 21. The shapes come from surveys that see a cliff to within a few metres.
    let ranges = [
        ("niagara", 48.0, 60.0),
        ("victoria", 90.0, 110.0),
        ("iguazu", 55.0, 82.0),
        ("angel", 760.0, 810.0),
        ("kaieteur", 215.0, 230.0),
        ("yosemite", 400.0, 440.0),
        ("gullfoss", 16.0, 22.0),
    ];
    // The highest single leap of the others, as published (tools/bakers/falls/falls.json).
    let cited = [
        ("dettifoss", 44.0),
        ("godafoss", 12.0),
        ("skogafoss", 60.0),
        ("seljalandsfoss", 60.0),
        ("voringsfossen", 163.0),
        ("rhine-falls", 23.0),
        ("krimml", 140.0),
        ("gavarnie", 281.0),
        ("murchison-falls", 43.0),
        ("blue-nile-falls", 42.0),
        ("tugela", 411.0),
        ("maletsunyane", 192.0),
        ("kalandula", 105.0),
        ("epupa", 37.0),
        ("augrabies", 56.0),
        ("jog-falls", 253.0),
        ("detian", 30.0),
        ("huangguoshu", 67.0),
        ("hukou", 20.0),
        ("kegon", 97.0),
        ("khone-phapheng", 21.0),
        ("sutherland-falls", 248.0),
        ("wallaman", 268.0),
        ("yellowstone-falls", 94.0),
        ("shoshone", 65.0),
        ("multnomah", 165.0),
        ("virginia-falls", 96.0),
        ("montmorency", 83.0),
        ("gocta", 540.0),
        ("caracol", 131.0),
        // The listed ones (tools/bakers/falls/listed.json), as published or as surveyed where less.
        ("casca-danta", 186.0),
        ("ruacana", 112.0),
        ("cornet", 58.0),
        ("shivanasamudra", 98.0),
        ("paulo-afonso", 84.0),
        ("twin-falls", 45.0),
        ("zongo", 65.0),
        ("grand-falls", 56.0),
        ("kongou", 30.0),
        ("kiubo", 27.0),
        ("churchill-falls", 75.0),
        ("missouri-falls", 26.5),
        ("rainbow-falls", 13.6),
        ("shawinigan-falls", 41.0),
        ("exploits-falls", 28.0),
        ("elizabeth-falls", 12.0),
        ("dynkur", 20.0),
        ("gljufurleitarfoss", 28.0),
        ("doubs-falls", 23.0),
        ("couto-magalhaes", 22.0),
        ("athabasca-falls", 24.0),
        ("fundy-falls", 23.0),
        ("limestone-falls", 20.5),
        ("granite-falls", 21.0),
        ("sarpsfossen", 20.5),
        ("cohoes-falls", 20.0),
        ("jari-falls", 16.0),
        ("juanacatlan", 20.0),
        ("chunchanakatte", 20.0),
        ("minneapolis-falls", 15.0),
        ("potomac-falls", 14.0),
        ("willamette-falls", 12.0),
        ("cascadero-falls", 20.0),
        ("parry-falls", 25.0),
        ("mbouto-falls", 12.0),
        ("eutobarima", 22.0),
        ("ngonye-falls", 9.5),
        ("awash-falls", 12.0),
        ("pit-falls", 12.0),
    ];
    // A sheet's foot may stand in the scree or the pool, a few metres down.
    let others = cited.map(|(id, drop)| (id, 0.93 * drop, 1.07 * drop + 3.0));
    for (id, low, high) in ranges.into_iter().chain(others) {
        let curtains = falls(id).curtains(YearsBp(0.0));
        let drop = curtains
            .iter()
            .flat_map(|c| &c.columns)
            .map(Column::drop_m)
            .fold(0.0, f32::max);
        assert!((low..=high).contains(&drop), "{id} drops {drop} m");
    }
    assert_eq!(all().len(), ranges.len() + cited.len());
}

/// The level of the water shown at a point of a patch, over its base.
fn level_at(p: &FallsPatch, u: f32, v: f32) -> Option<f32> {
    let i = (u / p.step_m + (p.columns - 1) as f32 / 2.0).round() as usize;
    let j = (v / p.step_m + (p.rows - 1) as f32 / 2.0).round() as usize;
    let water = NodeWater::unpack(p.nodes[j * p.columns as usize + i][1]);
    water.shown.then_some(water.level_m)
}

#[test]
fn every_sheet_leaves_a_river_and_lands_on_its_water() {
    for f in all() {
        for phase in &f.phases {
            let age = YearsBp(phase.to_age_years.min(f.to_age_years));
            let ground = laid(f, age).expect("its ground");
            let curtains = f.curtains(age);
            assert!(
                !curtains.is_empty(),
                "{} has no fall {} years ago",
                f.id,
                age.0
            );
            for c in &curtains {
                let p = &ground[c.patch];
                let above = c.columns.iter().filter(|column| {
                    let [u, y, v] = column.point(0);
                    level_at(p, u, v).is_some_and(|level| (level - y).abs() < 4.0)
                });
                let share = above.count() as f32 / c.columns.len() as f32;
                // The lower sheets at Iguazu leave a steep shelf, where a node's level can be
                // the next ledge's, and a narrow jet's outer columns leave the bank.
                let least = if c.columns.len() < 12 { 0.4 } else { 0.6 };
                assert!(
                    share > least,
                    "{} {} years ago: {share} of a sheet leaves water",
                    f.id,
                    age.0
                );
            }
        }
    }
}

#[test]
fn niagaras_brink_has_worn_upstream() {
    let f = falls("niagara");
    let at = |years: f64| {
        let curtains = f.curtains(YearsBp(years));
        let c = curtains
            .iter()
            .max_by_key(|c| c.columns.len())
            .expect("a fall");
        let [u, _, v] = c.columns[c.columns.len() / 2].point(1);
        let ([x, z], yaw) = f.patches[c.patch].place(&basis(f)).expect("near");
        let (sin, cos) = (yaw as f32).sin_cos();
        [x as f32 + u * cos - v * sin, z as f32 + u * sin + v * cos]
    };
    let now = at(0.0);
    let moved = |years: f64| (at(years)[0] - now[0]).hypot(at(years)[1] - now[1]);
    assert!(moved(35.0) < 5.0);
    // Hennepin's fall of 1678 stood about 300 m below today's (1.1 to 1.5 m a year).
    assert!((180.0..380.0).contains(&moved(250.0)), "{}", moved(250.0));
    assert!(
        (700.0..1300.0).contains(&moved(1000.0)),
        "{}",
        moved(1000.0)
    );
    assert!(moved(11_995.0) > 5_000.0, "{}", moved(11_995.0));
    assert!(
        f.curtains(YearsBp(21_000.0)).is_empty(),
        "the ice lay over it"
    );
}

#[test]
fn a_patch_keeps_its_north_beside_a_regions_middle() {
    let f = falls("gullfoss");
    let own = f.patches[0].place(&basis(f)).expect("near");
    assert!(own.1.abs() < 1e-3);
    // Two degrees to the west the meridians lean 1.8 degrees at 64 N.
    let beside = RegionFrame::at(f.lat, f.lon - 2.0).basis();
    let (_, yaw) = f.patches[0].place(&beside).expect("near");
    assert!(
        (yaw.to_degrees().abs() - 1.8).abs() < 0.05,
        "{}",
        yaw.to_degrees()
    );
}

#[test]
fn mist_rises_along_the_whole_foot() {
    let curtains = falls("victoria").curtains(YearsBp(0.0));
    let sources = mist_sources(&curtains, 80.0);
    let width: f32 = sources.iter().map(|s| s.width_m).sum();
    assert!((1000.0..1900.0).contains(&width), "{width}");
    assert!(sources.iter().all(|s| s.drop_m > 20.0));
}

#[test]
fn a_broken_table_is_refused() {
    assert!(parse(b"nope").is_err());
    assert!(parse(&falls_bin()[..falls_bin().len() - 1]).is_err());
}

#[test]
fn each_falls_is_marked_at_its_own_brink_of_the_time() {
    let at = |id: &str, years: f64| {
        let site = sites(YearsBp(years)).find(|s| s.falls.id == id);
        site.unwrap_or_else(|| panic!("{id} {years} years ago"))
    };
    assert_eq!(sites(YearsBp(0.0)).count(), all().len());
    for f in all() {
        let site = at(&f.id, 0.0);
        let dir = geo_to_render(latlon_to_geo(f.lat, f.lon));
        let (found, away_m) = near(dir, YearsBp(0.0)).next().expect("near itself");
        assert_eq!(found.falls.id, f.id);
        assert!(away_m < 1_500.0, "{} is marked {away_m} m away", f.id);
        assert!(site.width_m > 10.0 && site.drop_m > 3.0, "{site:?}");
        assert_eq!(site.caption(), f.name);
        // The mark agrees with where a region puts the brink.
        let basis = basis(f);
        let c = f.curtains(YearsBp(0.0));
        let c = c.iter().max_by_key(|c| c.columns.len()).expect("a sheet");
        let [u, _, v] = c.columns[c.columns.len() / 2].point(1);
        let ([x, z], yaw) = f.patches[c.patch].place(&basis).expect("near");
        let (sin, cos) = yaw.sin_cos();
        let (u, v) = (f64::from(u), f64::from(v));
        let mark = geo_to_render(latlon_to_geo(site.at[0], site.at[1]));
        let (mx, mz) = basis.dir_to_local(mark).expect("near");
        let apart = (x + u * cos - v * sin - mx).hypot(z + u * sin + v * cos - mz);
        assert!(apart < 5.0, "{}: {apart} m apart", f.id);
    }
    let old = at("niagara", 11_995.0).caption();
    assert!(
        old.starts_with("Niagara Falls · ") && old.ends_with(" km downstream of today's"),
        "{old}"
    );
    assert!(sites(YearsBp(50_000.0)).next().is_none());
    let far = geo_to_render(latlon_to_geo(0.0, 0.0));
    assert!(near(far, YearsBp(0.0)).next().is_none());
}

/// Beside Niagara's Horseshoe the river above stood 11 m deep over the face of its own cliff, in
/// white scraps (2026-12-30).
#[test]
fn no_river_stands_deeper_over_a_cliff_than_beside_it() {
    for f in all() {
        for mut p in laid(f, YearsBp(0.0)).expect("its ground") {
            (p.centre, p.yaw_rad) = ([0.0; 2], 0.0);
            let columns = p.columns as usize;
            let own = |k: usize, n: u32| (k as f32 - 0.5 * (n - 1) as f32) * p.step_m;
            let nodes = p.nodes.clone();
            let ground = FallsGround::new(vec![p.clone()]);
            for k in (0..nodes.len() - columns).filter(|k| k % columns < columns - 1) {
                let cell = [k, k + 1, k + columns, k + columns + 1].map(|k| nodes[k]);
                let deepest = cell
                    .iter()
                    .map(|n| (n[0] - p.base_m, NodeWater::unpack(n[1])))
                    .filter(|(h, water)| water.speed_mps > 0 && water.shown || water.is_pool(*h))
                    .map(|(height, water)| water.level_m - height)
                    .fold(f32::NEG_INFINITY, f32::max);
                // Where no river runs, no water stands.
                let most = if deepest == f32::NEG_INFINITY {
                    0.0
                } else {
                    deepest.max(0.0) + UNDER_LEVEL_M
                };
                let (u, v) = (own(k % columns, p.columns), own(k / columns, p.rows));
                for at in [[0.5, 0.5], [0.1, 0.5], [0.9, 0.5], [0.5, 0.1], [0.5, 0.9]] {
                    let [x, z] = [u + at[0] * p.step_m, v + at[1] * p.step_m];
                    let Some(water) = ground.water(x, z) else {
                        continue;
                    };
                    assert!(
                        water.thickness_m <= most,
                        "{}: {} m at {x}, {z} beside water {deepest} m deep",
                        f.id,
                        water.thickness_m
                    );
                }
            }
        }
    }
}

/// A falls as it stands in a region: its patches, and its sheets let down onto them.
fn stood(f: &Falls, age: YearsBp) -> (Vec<FallsPatch>, Vec<Curtain>) {
    let ground = laid(f, age).expect("its ground");
    let mut curtains = f.curtains(age);
    for c in &mut curtains {
        c.land(&ground[c.patch]);
    }
    (ground, curtains)
}

/// The sheets of 20 of the falls ended over what was drawn under them, 5 m over it at Victoria, and
/// dark rock showed through the gap (bug shot of Ban Gioc-Detian, 2026-12-30).
#[test]
fn every_sheet_goes_down_into_what_is_drawn_under_it() {
    for f in all() {
        for phase in f.phases.iter().step_by(6) {
            let (ground, curtains) = stood(f, YearsBp(phase.to_age_years.min(f.to_age_years)));
            for c in &curtains {
                let p = &ground[c.patch];
                for pair in c.columns.windows(2) {
                    let [a, b] = [&pair[0], &pair[1]].map(|c| c.point(PROFILE_POINTS - 1));
                    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                        let [u, y, v] = std::array::from_fn(|k| a[k] + t * (b[k] - a[k]));
                        let over = y - p.surface_m(u, v);
                        assert!(over < -0.3, "{}: {over} m over at {u}, {v}", f.id);
                    }
                }
            }
        }
    }
}

/// The river below each brink began some metres out from the cliff, with bare rock between it and
/// the falling water.
#[test]
fn the_river_below_reaches_the_sheets_that_fall_into_it() {
    for id in [
        "victoria",
        "kaieteur",
        "detian",
        "khone-phapheng",
        "kalandula",
    ] {
        let (ground, curtains) = stood(falls(id), YearsBp(0.0));
        let widest = curtains.iter().max_by_key(|c| c.columns.len()).unwrap();
        let mut p = ground[widest.patch].clone();
        (p.centre, p.yaw_rad) = ([0.0; 2], 0.0);
        let ground = FallsGround::new(vec![p]);
        let feet = widest.columns.iter().map(|c| c.point(PROFILE_POINTS - 1));
        let struck = feet.filter(|&[u, _, v]| {
            let water = ground.water(u, v).expect("on its patch");
            water.thickness_m > 0.0 && water.flow[0].hypot(water.flow[1]) > 1.0
        });
        let share = struck.count() as f32 / widest.columns.len() as f32;
        assert!(share > 0.8, "{id}: {share}");
    }
}

#[test]
fn a_listed_falls_names_what_its_row_lacks() {
    let row = |width: f32, leaps: &str, line: &str| {
        made::parse(&format!(
            r#"[{{"id": "x", "name": "X", "to_age_years": 1.0, "flow_m3s": 1.0, "width_m": {width},
                "sources": "s", "around_m": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
                "leaps": [{leaps}], "line": [{line}]}}]"#
        ))
    };
    let leap =
        |lip: f32, drop: f32| format!(r#"{{"at": [0.0, 0.0], "lip_m": {lip}, "drop_m": {drop}}}"#);
    let line = "[0.01, 0.0], [-0.01, 0.0]";
    assert_eq!(
        row(20.0, &leap(100.0, 50.0), line).expect("a falls").len(),
        1
    );
    assert!(row(20.0, "", line).is_err(), "no leap");
    assert!(
        row(20.0, &leap(100.0, 50.0), "[0.0, 0.0]").is_err(),
        "no river"
    );
    assert!(row(1.0, &leap(100.0, 50.0), line).is_err(), "no width");
    assert!(row(20.0, &leap(100.0, 4.0), line).is_err(), "no drop");
    let up = format!("{}, {}", leap(100.0, 50.0), leap(80.0, 20.0));
    assert!(
        row(20.0, &up, line).is_err(),
        "a leap over the last one's foot"
    );
}

#[test]
fn a_listed_falls_stream_runs_unbroken_down_a_slope() {
    for f in all().iter().filter(|f| !f.made.is_empty()) {
        let patches = laid(f, YearsBp(0.0)).expect("its ground");
        let (p, made) = (patches[0].clone(), &f.made[0]);
        let ground = FallsGround::new(patches);
        let brinks: Vec<_> = made::brinks(YearsBp(0.0)).collect();
        assert!(
            brinks.iter().any(|b| (b.lat - f.lat).abs() < 1e-9),
            "{}",
            f.id
        );
        for [u, v] in made.course_past_brinks(&p) {
            let [x, _, z] = p.local([u, 0.0, v]);
            let water = ground.water(x, z).map_or(-1.0, |w| w.thickness_m);
            assert!(water > 0.0, "{}: a gap in its river at {u}, {v}", f.id);
        }
    }
}

/// Churchill Falls (75 m) carries the whole river until 1970 and a stream since: the same cliff,
/// with less water and a narrower sheet.
#[test]
fn churchill_falls_is_full_until_1970_and_a_trickle_since() {
    let f = falls("churchill-falls");
    let at = |year: i32| {
        let age = YearsBp::of_year(year);
        let sheets = f.curtains(age);
        assert_eq!(sheets.len(), 1, "{year}");
        let ends = [0, sheets[0].columns.len() - 1].map(|k| sheets[0].columns[k].point(1));
        let wide = (ends[0][0] - ends[1][0]).hypot(ends[0][2] - ends[1][2]);
        assert!(laid(f, age).is_some(), "{year}");
        (f.flow_at(age), wide, sheets[0].columns[0].drop_m())
    };
    let (full, left) = (at(1970), at(1971));
    assert_eq!(full, at(1500));
    assert_eq!(left, at(crate::deep_time::PRESENT_YEAR_CE));
    assert!(full.0 > 500.0 && left.0 < 20.0, "{full:?} {left:?}");
    assert!(full.1 > 4.0 * left.1, "{full:?} {left:?}");
    assert!((full.2 - left.2).abs() < 2.0, "{full:?} {left:?}");
    // Every other falls runs today as it always did.
    for f in all().iter().filter(|f| f.id != "churchill-falls") {
        assert_eq!(f.flow_at(YearsBp(0.0)), f.flow_m3s, "{}", f.id);
    }
}

/// The country round Churchill Falls comes from its row, not from the region, whose texels the river
/// has cut into a broad valley: 350 m to each side of the river below, the walls stand over the lip's
/// level again.
#[test]
fn churchill_falls_stands_in_its_own_canyon() {
    let f = falls("churchill-falls");
    for year in [1950, 2026] {
        let age = YearsBp::of_year(year);
        let patch = laid(f, age).expect("its ground").remove(0);
        let ground = |lat: f64, lon: f64| {
            let (x, z) = RegionFrame {
                center: geo_to_render(latlon_to_geo(f.lat, f.lon)),
            }
            .dir_to_local(geo_to_render(latlon_to_geo(lat, lon)))
            .expect("near");
            FallsGround::new(vec![patch.clone()]).fold(x as f32, z as f32, 0.0)
        };
        // Bowdoin Canyon where it turns north-east, 600 m on, and the plateau on both sides.
        let (river, north, south) = (
            ground(53.5966, -64.2963),
            ground(53.5995, -64.2975),
            ground(53.5930, -64.2975),
        );
        assert!(river < 300.0, "{year}: {river}");
        assert!(north > 370.0 && south > 370.0, "{year}: {north} {south}");
    }
}
