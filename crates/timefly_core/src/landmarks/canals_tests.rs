use super::*;
use crate::region::grid::{RIVER_NONE, decode_river};

fn spec(lat: f64, lon: f64, year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(lat, lon)),
        YearsBp::of_year(year),
        7,
    )
}

/// A course for each of `ids`, running north from Huai'an in steps of 0.01°.
fn courses(ids: &[&str]) -> Courses {
    Courses::new(
        ids.iter()
            .enumerate()
            .map(|(k, id)| Course {
                id: (*id).to_string(),
                points: (0..20)
                    .map(|i| [33.55 + 0.01 * f64::from(i), 119.08 + 0.02 * k as f64])
                    .collect(),
            })
            .collect(),
    )
}

#[test]
fn the_shipped_table_dates_every_reach() {
    let t = table();
    let ids: Vec<_> = t.reaches().map(|r| r.id.as_str()).collect();
    for id in [
        "li",
        "jiangnan",
        "zhong",
        "lu-summit",
        "nan",
        "tonghui",
        "tongji",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
    assert_eq!(t.reach("li").unwrap().0.name, "Grand Canal");
}

#[test]
fn beijing_imperial_waterways_appear_in_their_eras() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let ids = |year: i32| {
        let mut found: Vec<_> = for_region(&courses, &spec(39.92, 116.38, year))
            .into_iter()
            .map(|r| r.reach)
            .filter(|id| id.starts_with("beijing-"))
            .collect();
        found.sort_unstable();
        found
    };
    assert!(ids(1026).is_empty());
    assert_eq!(ids(1200), ["beijing-three-seas"]);
    assert_eq!(ids(1300), ["beijing-changhe", "beijing-three-seas"]);
    assert_eq!(
        ids(1526),
        [
            "beijing-changhe",
            "beijing-inner-moat",
            "beijing-three-seas"
        ]
    );
    assert_eq!(
        ids(1776),
        [
            "beijing-changhe",
            "beijing-inner-moat",
            "beijing-kunming-lake",
            "beijing-three-seas"
        ]
    );
}

#[test]
fn hanoi_lakes_and_waterways_appear_in_their_eras() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let ids = |year: i32| {
        let mut found: Vec<_> = for_region(&courses, &spec(21.035, 105.840, year))
            .into_iter()
            .map(|r| r.reach)
            .filter(|id| id.starts_with("hanoi-"))
            .collect();
        found.sort_unstable();
        found
    };
    assert_eq!(ids(400), ["hanoi-hoan-kiem", "hanoi-west-lake"]);
    assert_eq!(
        ids(1026),
        ["hanoi-hoan-kiem", "hanoi-to-lich", "hanoi-west-lake"]
    );
    assert_eq!(
        ids(1776),
        [
            "hanoi-hoan-kiem",
            "hanoi-to-lich",
            "hanoi-truc-bach",
            "hanoi-west-lake"
        ]
    );
}

#[test]
fn chicagos_engineered_main_stem_has_water_through_the_loop() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let marks = |year| water_marks(&for_region(&courses, &spec(41.8885, -87.626, year)));
    assert!(marks(1899).is_empty());
    for year in [1929, 1991, 2026] {
        assert!(
            marks(year)
                .iter()
                .any(|m| matches!(m, Mark::Water {a,b,half}
            if (65.0..80.0).contains(&(half[0]*2.0)) && a.distance(*b) > 100.)),
            "{year}"
        );
    }
}

#[test]
fn hare_island_keeps_its_narrow_northern_strait() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let marks = |year| water_marks(&for_region(&courses, &spec(59.951, 30.316, year)));
    assert!(marks(1526).is_empty());
    for year in [1776, 1929, 2026] {
        assert!(
            marks(year)
                .iter()
                .any(|mark| matches!(mark, Mark::Water { half, a, b }
            if (half[0] - 25.0).abs() < 0.1 && a.distance(*b) > 50.0)),
            "{year}"
        );
    }
}

/// The bend the Chao Phraya left in 1542 is the canals round Thonburi, and the capitals across
/// the river have their moats from the years they were dug. The river itself is the harbour box's
/// (`hydrology::coastmask`).
#[test]
fn thonburis_canals_lie_in_the_rivers_old_bend() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let widths = |year| -> Vec<f64> {
        water_marks(&for_region(&courses, &spec(13.744, 100.491, year)))
            .iter()
            .filter_map(|mark| match mark {
                Mark::Water { half, .. } => Some(half[0] * 2.0),
                _ => None,
            })
            .collect()
    };
    assert!(widths(1526).is_empty());
    let first = widths(1600);
    assert!(!first.is_empty() && first.iter().all(|w| (25.0..60.0).contains(w)));
    let moats = |year| widths(year).iter().filter(|&&w| w < 22.0).count();
    let (taksins, rattanakosins, modern) = (moats(1776), moats(1820), moats(1991));
    assert!(taksins < rattanakosins && rattanakosins < modern);
}

/// Venice's Grand Canal is a still canal at sea level, painted: the region's texels can't hold a
/// channel 30 to 90 m wide, which the harbour bake leaves out (2026-12-09: a string of round
/// pools over the islands at 1526). Its course is checked with the shipped courses (the shell's
/// `region::canals`).
#[test]
fn venices_grand_canal_runs_at_sea_level() {
    let t = table();
    let (canal, reach) = t
        .reach("venice-canal-grande")
        .expect("Venice's Grand Canal");
    assert_eq!(canal.id, "venice-canals");
    assert_eq!(reach.level_m, Some(0.0));
    assert!(reach.painted);
    let look = look_at(reach, CalendarYear(1526)).expect("standing in 1526");
    assert_eq!(look.state, State::Water);
    assert_eq!(look.width_m, 60.0);
    // Tapered narrows at the Rialto pinch while staying 60 m wide away from it.
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let grand: Vec<_> = for_region(&courses, &spec(45.438036, 12.3359744, 2026))
        .into_iter()
        .filter(|p| p.reach == "venice-canal-grande")
        .collect();
    let marks = water_marks(&grand);
    assert!(in_lagoon(&grand));
    let amsterdam = for_region(&courses, &spec(52.3730, 4.8930, 2026));
    assert!(!water_marks(&amsterdam).is_empty() && !in_lagoon(&amsterdam));
    let near_rialto = marks
        .iter()
        .filter_map(|m| match m {
            Mark::Water { a, b, half } if a.length().min(b.length()) < 20.0 => {
                Some(half[0].min(half[1]))
            }
            _ => None,
        })
        .fold(f64::INFINITY, f64::min);
    assert!((near_rialto - 14.5).abs() < 0.5, "{near_rialto}");
    let far_from_rialto = marks
        .iter()
        .filter_map(|m| match m {
            Mark::Water { a, b, half } if a.length().min(b.length()) > 250.0 => {
                Some(half[0].max(half[1]))
            }
            _ => None,
        })
        .fold(0.0, f64::max);
    assert!((far_from_rialto - 30.0).abs() < 0.5, "{far_from_rialto}");
}

/// The Grand Canal is dug at its true width from the lagoon to the lagoon, as real water between
/// its quays (2026-12-23: only the Rialto's stretch was, and it met the paint in a hard line).
#[test]
fn the_grand_canal_is_dug_from_end_to_end() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let pieces = for_region(&courses, &spec(45.438036, 12.3359744, 2026));
    let records = dug(&pieces);
    const QUAY_M: f32 = 1.5;
    let ground = |p: DVec2| {
        records
            .iter()
            .fold(QUAY_M, |h, r| r.height(p.x as f32, p.y as f32, h))
    };
    let level = |p: DVec2| {
        GroundFeature::gorge_water_at(&records, p.x as f32, p.y as f32).map(|(level, _)| level)
    };
    let grand: Vec<_> = pieces
        .iter()
        .filter(|p| p.reach == "venice-canal-grande")
        .collect();
    let mut walked_m = 0.0;
    for piece in &grand {
        for (i, w) in piece.points.windows(2).enumerate() {
            walked_m += w[0].distance(w[1]);
            let [from, to] = piece.segment_half_widths(i);
            let (middle, half) = (w[0].lerp(w[1], 0.5), (from + to) * 0.5);
            assert_eq!(level(middle), Some(0.0), "no water at {middle}");
            assert!((ground(middle) + 3.0).abs() < 0.01, "{}", ground(middle));
            // Across it the water ends at the quays, but for a side that a bend opens.
            let side = (w[1] - w[0]).normalize().perp();
            let shut = [-1.0, 1.0].into_iter().filter(|s| {
                let at = |out: f64| ground(middle + side * (*s * (half + out)));
                at(-3.5) < 0.0 && at(3.0) > QUAY_M - 0.01
            });
            assert!(shut.count() >= 1, "no quay at {middle}, {half} m out");
        }
    }
    assert!(walked_m > 3_500.0, "{walked_m} m");
    // Another city's painted canals are not dug (Bruges', in the same region, are).
    let mut amsterdam = for_region(&courses, &spec(52.37, 4.89, 2026));
    amsterdam.retain(|p| !p.reach.starts_with("bruges"));
    assert!(!amsterdam.is_empty() && dug(&amsterdam).is_empty());
}

/// The rii are real water between stone quays, whose edges hide the ground's bank, and run into
/// the Grand Canal with no bank or quay across them.
#[test]
fn the_rii_run_between_quays_into_the_grand_canal() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let pieces = for_region(&courses, &spec(45.438036, 12.3359744, 2026));
    let (records, quays) = (dug(&pieces), quays(&pieces));
    let ground = |p: DVec2| {
        records
            .iter()
            .fold(1.5, |h: f32, r| r.height(p.x as f32, p.y as f32, h))
    };
    let (grand, rii): (Vec<_>, Vec<_>) = pieces
        .iter()
        .partition(|p| p.reach == "venice-canal-grande");
    assert!(rii.len() > 150 && rii.iter().all(|p| is_walled(p)));
    let nearest = |p: DVec2, of: &[&Piece]| {
        let gaps = of.iter().map(|piece| outside_m(piece, p).0);
        gaps.fold(f64::INFINITY, f64::min)
    };
    let all: Vec<_> = pieces.iter().collect();
    let on_quay = |p: DVec2| {
        quays.iter().any(|q| {
            (0..4).all(|i| (q.ring[(i + 1) % 4] - q.ring[i]).perp_dot(p - q.ring[i]) >= -1e-6)
        })
    };
    let (mut mouths, mut sides, mut bare) = (0, 0, 0);
    for piece in &rii {
        for end in [piece.points[0], piece.points[piece.points.len() - 1]] {
            let gap_m = nearest(end, &grand);
            assert!(
                !(0.0..MOUTH_GAP_M).contains(&gap_m),
                "{} stops {gap_m} m short",
                piece.reach
            );
            mouths += usize::from(gap_m < 0.0);
        }
        for (i, w) in piece.points.windows(2).enumerate() {
            let [from, to] = piece.segment_half_widths(i);
            let (middle, half) = (w[0].lerp(w[1], 0.5), (from + to) * 0.5);
            assert!(ground(middle) < -0.9, "{} is dry at {middle}", piece.reach);
            let side = (w[1] - w[0]).normalize().perp();
            for out in [side, -side] {
                let at = |m: f64| middle + out * (half + m);
                if nearest(at(QUAY_M), &all) < QUAY_M - 0.01 {
                    continue; // another canal's water beside it
                }
                sides += 1;
                assert!(ground(at(0.3)) < 0.0, "a bank before the quay at {middle}");
                assert_eq!(ground(at(1.5)), 1.5, "a bank behind the quay at {middle}");
                bare += usize::from(![0.1, 1.0, 1.9].iter().all(|m| on_quay(at(*m))));
            }
        }
    }
    assert!(mouths > 30, "{mouths} mouths");
    assert!(sides > 700 && bare * 100 < sides, "{bare} of {sides} bare");
    // No quay stands in a canal's water.
    for quay in &quays {
        let middle = quay.ring.iter().sum::<DVec2>() / 4.0;
        assert!(
            nearest(middle, &all) > -0.25,
            "a quay in the water at {middle}"
        );
    }
}

/// A rio that opens on a shoal has a bed out to deep water, straight ahead; one that opens on deep
/// water needs none, and one that ends at land, at another level's water or where the shoal goes on
/// too far gets none.
#[test]
fn a_rios_bed_runs_out_over_the_shoal_at_its_mouth() {
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let pieces: Vec<_> = for_region(&courses, &spec(45.438036, 12.3359744, 2026))
        .into_iter()
        .filter(|p| p.reach == "venice-rii-rio-dei-greci-1")
        .collect();
    let end = *pieces[0].points.last().unwrap();
    // South of the rio's end the sea bed falls by 1 m in `run_m` from half a metre down.
    let beds = |run_m: f64, level_m: f64| {
        dredged(&pieces, &|p| {
            let off_m = p.y - end.y;
            (off_m > 0.0).then_some([level_m, 0.5 + off_m / run_m])
        })
    };
    let shoal = beds(40.0, 0.0);
    assert_eq!(shoal.len(), 1, "the other end is ashore");
    let depth_m = |off_m: f64| {
        let natural = -(0.5 + off_m / 40.0) as f32;
        -shoal[0].height(end.x as f32, (end.y + off_m) as f32, natural)
    };
    for off_m in 0..60 {
        assert!(depth_m(f64::from(off_m)) >= 1.5, "{off_m} m off the end");
    }
    assert_eq!(beds(1.0, 0.0), [], "deep right off the end");
    assert_eq!(beds(400.0, 0.0), [], "no deep water within reach");
    assert_eq!(beds(40.0, 2.0), [], "a lake over the canal");
    assert_eq!(dredged(&pieces, &|_| None), [], "land");
}

/// Venice's rii are painted from their survey and dated: open since de' Barbari's view of 1500
/// unless dug later, and the rii terà gone from the year they were filled.
#[test]
fn venices_rii_stand_by_their_dates() {
    let t = table();
    let (canal, _) = t.reach("venice-rii-rio-novo-1").expect("the Rio Novo");
    assert_eq!(canal.id, "venice-canals");
    assert!(canal.reaches.len() > 150, "{}", canal.reaches.len());
    assert!(canal.reaches.iter().all(|r| r.painted));
    // Narrow water: the lagoon's channels and the Giudecca canal are the harbour grid's.
    assert!(
        canal
            .reaches
            .iter()
            .all(|r| (4.0..200.0).contains(&r.width_m))
    );
    let state = |id: &str, year: i32| {
        look_at(t.reach(id).expect(id).1, CalendarYear(year)).map(|l| l.state)
    };
    let water = Some(State::Water);
    // A reach not yet dug or gone looks like nothing.
    let gone = None;
    // An old rio at every stop.
    for year in [1526, 1776, 1857, 1929, 1991, 2026] {
        assert_eq!(state("venice-rii-rio-della-sensa-1", year), water, "{year}");
    }
    // The Rio Novo, dug 1932 to 1933; the Rio de la Crea, filled 1834 and dug out in 1998.
    assert_eq!(state("venice-rii-rio-novo-1", 1929), None);
    assert_eq!(state("venice-rii-rio-novo-1", 1991), water);
    let crea = "venice-rii-rio-de-la-crea-1";
    assert_eq!(state(crea, 1776), water);
    assert_eq!(state(crea, 1929), gone);
    assert_eq!(state(crea, 1991), gone);
    assert_eq!(state(crea, 2026), water);
    // Rii terà: water at 1776, gone after they were filled.
    for id in [
        "venice-rii-filled-rio-tera-lista-di-spagna",
        "venice-rii-filled-via-giuseppe-garibaldi",
        "venice-rii-filled-rio-tera-dei-assassini",
    ] {
        assert_eq!(state(id, 1776), water, "{id}");
        assert_eq!(state(id, 1929), gone, "{id}");
    }
    // Rii on land made later stand from that land's year: Sacca Fisola, 1965.
    assert_eq!(state("venice-rii-rio-de-sacca-fisola-1", 1929), None);
    assert_eq!(state("venice-rii-rio-de-sacca-fisola-1", 1991), water);
}

/// The Rideau Canal, Ottawa to Kingston, painted: its cuts dug in 1832, the Rideau and Cataraqui
/// rivers they join standing at every stop.
#[test]
fn the_rideau_canal_opens_in_1832() {
    let t = table();
    let (canal, _) = t.reach("rideau-rideau-canal-2").expect("the Ottawa cut");
    assert_eq!(canal.id, "rideau-canal");
    assert!(canal.reaches.iter().all(|r| r.painted));
    let state = |id: &str, year: i32| {
        look_at(t.reach(id).expect(id).1, CalendarYear(year)).map(|l| l.state)
    };
    let water = Some(State::Water);
    for r in &canal.reaches {
        if r.name == "Rideau Canal" {
            assert_eq!(state(&r.id, 1776), None, "{}", r.id);
            assert_eq!(state(&r.id, 1929), water, "{}", r.id);
        } else {
            assert_eq!(state(&r.id, 1526), water, "{}", r.id);
        }
    }
    // Both rivers and the cuts, about 125 km of them.
    for name in ["Rideau Canal", "Rideau River", "Cataraqui River"] {
        assert!(canal.reaches.iter().any(|r| r.name == name), "{name}");
    }
    assert!(canal.reaches.len() > 30, "{}", canal.reaches.len());
}

#[test]
fn reaches_stand_wear_and_go_by_their_stages() {
    let reach = |id| table().reach(id).unwrap().1;
    // The Hangou, 486 BCE, narrow then; nothing before.
    assert!(look_at(reach("li"), CalendarYear::from_chronology(-500).unwrap()).is_none());
    let l = look_at(reach("li"), CalendarYear(26)).unwrap();
    assert_eq!((l.state, l.width_m), (State::Water, 20.0));
    // The summit: cut by the Yellow River in 1855, dry by 1901, navigable again later.
    assert_eq!(
        look_at(reach("lu-summit"), CalendarYear(1776))
            .unwrap()
            .state,
        State::Water
    );
    assert_eq!(
        look_at(reach("lu-summit"), CalendarYear(1929))
            .unwrap()
            .state,
        State::Dry
    );
    assert_eq!(
        look_at(reach("lu-summit"), CalendarYear(2026))
            .unwrap()
            .state,
        State::Water
    );
    // The Sui's Tongji Canal: water in 1026, gone by 1526.
    assert_eq!(
        look_at(reach("tongji"), CalendarYear(1026)).unwrap().state,
        State::Water
    );
    assert!(look_at(reach("tongji"), CalendarYear(1526)).is_none());
    // Today's width once no stage gives one.
    assert_eq!(
        look_at(reach("jiangnan"), CalendarYear(2026))
            .unwrap()
            .width_m,
        70.0
    );
}

#[test]
fn the_table_refuses_bad_entries() {
    let ok = r#"{"version":1,"canals":[{"id":"c","name":"C","reaches":[
        {"id":"a","name":"A","width_m":30,"depth_m":2,"stages":[
            {"from":100,"state":"water","caption":"x","sources":["s"]}]}]}]}"#;
    assert!(Table::parse(ok).is_ok());
    let unordered = ok.replace(
        r#"{"from":100,"state":"water","caption":"x","sources":["s"]}"#,
        r#"{"from":100,"state":"water","caption":"x","sources":["s"]},{"from":50,"state":"dry","caption":"y","sources":["s"]}"#,
    );
    assert_eq!(
        Table::parse(&unordered),
        Err(TableError::StagesOutOfOrder("a".into()))
    );
    let unsourced = ok.replace(r#""sources":["s"]"#, r#""sources":[]"#);
    assert_eq!(
        Table::parse(&unsourced),
        Err(TableError::NoSources("a".into(), CalendarYear(100)))
    );
    let wide = ok.replace(r#""width_m":30"#, r#""width_m":3000"#);
    assert_eq!(Table::parse(&wide), Err(TableError::BadSize("a".into())));
    let undug = ok.replace(r#""width_m":30"#, r#""width_m":30,"walled":true"#);
    assert_eq!(Table::parse(&undug), Err(TableError::BadLevel("a".into())));
}

#[test]
fn the_baked_layout_round_trips_and_refuses_damage() {
    // Points are stored in millionths of a degree, so a parsed layout
    // writes back the same bytes.
    let bytes = courses(&["li", "zhong"]).to_bytes();
    let parsed = Courses::parse(&bytes).expect("layout parses");
    assert_eq!(parsed.to_bytes(), bytes);
    assert_eq!(parsed.courses().len(), 2);
    assert_eq!(parsed.get("zhong").map(|c| c.points.len()), Some(20));
    assert_eq!(
        Courses::parse(&bytes[..bytes.len() - 1]),
        Err(ParseError::Truncated)
    );
    assert_eq!(Courses::parse(b"TFL1\0\0\0\0"), Err(ParseError::Magic));
}

#[test]
fn pieces_follow_the_reaches_standing_at_the_regions_age() {
    let c = courses(&["li", "zhong", "tongji"]);
    let at = |year| {
        let mut ids: Vec<_> = for_region(&c, &spec(33.6, 119.1, year))
            .into_iter()
            .map(|p| p.reach)
            .collect();
        ids.dedup();
        ids
    };
    assert_eq!(at(1026), ["li", "tongji"]);
    assert_eq!(at(1776), ["li", "zhong"]);
    assert!(at(-600).is_empty());
    // Far away, nothing.
    assert!(for_region(&c, &spec(40.0, 100.0, 1776)).is_empty());
}

#[test]
fn locks_step_the_pounds_with_the_ground() {
    // Flat, then a rise of 6 m, then a fall below the pound.
    let ground = [10.0, 10.2, 10.1, 13.0, 16.0, 16.1, 15.5, 9.0];
    let l = levels(&ground);
    assert_eq!(l[..4], [9.0; 4]);
    assert_eq!(l[4], 15.0, "a lock up where the cut passes 4 m");
    assert_eq!(l[6], 15.0);
    assert_eq!(l[7], 8.0, "a lock down where the ground falls to the water");
    for (g, l) in ground.iter().zip(&l) {
        assert!(g - l >= MIN_CUT_M && g - l <= MAX_CUT_M);
    }
    assert!(levels(&[]).is_empty());
}

#[test]
fn a_canal_writes_still_water_at_its_true_width() {
    // A flat field at 10 m, 293 m texels, with a river texel to leave alone.
    let res = 101;
    let mut f = Field::dry(
        res,
        29_300.0,
        vec![10.0; (res * res) as usize],
        vec![[0; 4]; (res * res) as usize],
    );
    let n = res as usize;
    let river_at = 50 * n + 80;
    f.river_mut()[river_at] = encode_river(5.0, 1.0, 0.0, 0.0);
    f.water_level_m_mut()[river_at] = 9.5;
    // Two texels on a river's bank, outside its water, a texel north of the canal: one far from
    // the river's centreline (the canal is nearer), one close to it (the river is nearer).
    let (far_bank, near_bank) = (49 * n + 30, 49 * n + 32);
    f.river_mut()[far_bank] = encode_river(-580.0, 0.5, 0.0, 600.0);
    f.river_mut()[near_bank] = encode_river(-80.0, 0.5, 0.0, -100.0);
    // East along z = 0 (row 50), 60 m wide.
    let piece = Piece {
        reach: "li".into(),
        look: Look {
            state: State::Water,
            width_m: 60.0,
            depth_m: 3.0,
            level_m: None,
            embanked: false,
            painted: false,
            fields_m: 0.0,
            caption: String::new(),
        },
        points: vec![DVec2::new(-10_000.0, 0.0), DVec2::new(12_000.0, 0.0)],
        half_widths: Vec::new(),
    };
    grade_pieces(&mut f, std::slice::from_ref(&piece));
    // The course runs into the river at its east end, so its one pound takes the river's level.
    let on = 50 * n + 50;
    assert_eq!(f.water_level_m()[on], 9.5);
    assert_eq!(f.elevation_m()[on], 9.5 - CARVE_M);
    let [ribbon, east, north, offset] = decode_river(f.river()[on]);
    // It flows slowly along the course (east), at the speed that marks a canal's texels.
    assert!((east - CANAL_FLOW_MPS as f32).abs() < 1e-3, "{east}");
    assert_eq!((north, offset), (0.0, 0.0));
    assert_eq!(ribbon, 30.0);
    // One texel north (row 49, z = -293): the left bank looking east, outside the water.
    let [ribbon, _, _, offset] = decode_river(f.river()[49 * n + 50]);
    assert!((offset - 293.0).abs() < 0.5, "{offset}");
    assert!((ribbon + 263.0).abs() < 0.5, "{ribbon}");
    assert_eq!(f.elevation_m()[49 * n + 50], 9.5 - CARVE_M);
    // Two texels off, and past the ends: untouched.
    assert_eq!(f.river()[48 * n + 50], RIVER_NONE);
    assert_eq!(f.elevation_m()[48 * n + 50], 10.0);
    assert_eq!(f.river()[50 * n + 10], RIVER_NONE);
    // On a river's bank, the nearer channel holds the texel.
    assert!((decode_river(f.river()[far_bank])[3] - 293.0).abs() < 0.5);
    assert_eq!(decode_river(f.river()[near_bank])[3], -100.0);
    // The river keeps its own water.
    assert_eq!(f.water_level_m()[river_at], 9.5);
    assert_eq!(decode_river(f.river()[river_at])[1], 1.0);
    // Dry reaches write nothing.
    let mut g = Field::dry(res, 29_300.0, vec![10.0; n * n], vec![[0; 4]; n * n]);
    let dry = Piece {
        look: Look {
            state: State::Dry,
            ..piece.look.clone()
        },
        ..piece
    };
    grade_pieces(&mut g, &[dry]);
    assert!((0..n * n).all(|i| g.river()[i] == RIVER_NONE));
}

#[test]
fn a_pound_meeting_a_river_takes_its_level() {
    // Two pounds; the first meets a river 1.2 m below it, the second one 9 m below (a lock's
    // rise past MAX_CUT_M: the junction stays a lock).
    let mut level = vec![10.0, 10.0, 10.0, 7.0, 7.0];
    let touch = [None, None, Some(8.8), None, Some(-2.0)];
    meet_water(&mut level, &touch);
    assert_eq!(level, [8.8, 8.8, 8.8, 7.0, 7.0]);
    // Off the field (NaN) nothing is set.
    let mut off = vec![f64::NAN, f64::NAN];
    meet_water(&mut off, &[Some(1.0), None]);
    assert!(off.iter().all(|l| l.is_nan()));
}

#[test]
fn a_surveyed_level_holds_one_pound_cut_through_the_hills() {
    // Ground rising east from 5 m to a 60 m ridge and down again, 293 m texels.
    let res = 101;
    let n = res as usize;
    let size = 29_300.0;
    let step = size / f64::from(res - 1);
    let ground: Vec<f32> = (0..n * n)
        .map(|i| {
            let x = (i % n) as f64 * step - size / 2.0;
            (5.0 + 55.0 * (1.0 - (x / 6_000.0).powi(2)).max(0.0)) as f32
        })
        .collect();
    let mut f = Field::dry(res, size, ground.clone(), vec![[0; 4]; n * n]);
    let piece = Piece {
        reach: "panama-culebra".into(),
        look: Look {
            state: State::Water,
            width_m: 92.0,
            depth_m: 12.5,
            level_m: Some(26.0),
            embanked: false,
            painted: false,
            fields_m: 0.0,
            caption: String::new(),
        },
        points: vec![DVec2::new(-12_000.0, 0.0), DVec2::new(12_000.0, 0.0)],
        half_widths: Vec::new(),
    };
    grade_pieces(&mut f, std::slice::from_ref(&piece));
    // One pound at 26 m through the ridge, cut down, without a lock.
    for col in (35..=65).step_by(5) {
        let i = 50 * n + col;
        assert_eq!(f.water_level_m()[i], 26.0, "{col}");
        assert!(f.elevation_m()[i] <= 26.0 - CARVE_M, "{col}");
    }
    // Where the land lies far under the pound, the water is a lake's: nothing stands over it.
    for col in [10, 90] {
        assert_eq!(f.river()[50 * n + col], RIVER_NONE, "{col}");
        assert_eq!(f.elevation_m()[50 * n + col], 5.0, "{col}");
    }
    // Off the course the ridge stands as it was.
    assert!(f.elevation_m()[45 * n + 50] > 59.0);
    // No texel holds water over land lying more than a cut under it, out to the claim's
    // reach beside the course's ends on the ridge's flanks.
    for i in (0..n * n).filter(|&i| f.river()[i] != RIVER_NONE) {
        assert!(
            f64::from(ground[i]) >= 26.0 - MAX_CUT_M,
            "{i}: {}",
            ground[i]
        );
    }
    // Embanked, the pound runs on over the low ground, its channel raised to the water; the
    // land beside the channel stays as it was.
    let mut f = Field::dry(res, size, ground.clone(), vec![[0; 4]; n * n]);
    let banked = Piece {
        look: Look {
            embanked: true,
            painted: false,
            ..piece.look.clone()
        },
        ..piece.clone()
    };
    grade_pieces(&mut f, std::slice::from_ref(&banked));
    for col in [10, 50, 90] {
        let i = 50 * n + col;
        assert_eq!(f.water_level_m()[i], 26.0, "{col}");
        assert_eq!(f.elevation_m()[i], 26.0 - CARVE_M, "{col}");
    }
    assert_eq!(f.elevation_m()[47 * n + 10], 5.0);
    // A table entry may give a level only within reason.
    let bad = super::shipped_parts()
        .0
        .replacen("\"level_m\": 26.0", "\"level_m\": 9000.0", 1);
    assert!(matches!(Table::parse(&bad), Err(TableError::BadLevel(_))));
}

/// Amsterdam's canals (2026-12-11, the owner asked whether the canal ring shows): painted, and
/// dated by the city's expansions and the years canals were filled in, at the slider's stops.
#[test]
fn amsterdams_canals_stand_by_the_citys_expansions() {
    let t = table();
    let (canal, _) = t.reach("amsterdam-singel-1").expect("the Singel");
    assert_eq!(canal.id, "amsterdam-canals");
    assert!(canal.reaches.len() > 60, "{}", canal.reaches.len());
    assert!(canal.reaches.iter().all(|r| r.painted));
    let state = |id: &str, year: i32| {
        look_at(t.reach(id).expect(id).1, CalendarYear(year)).map(|l| l.state)
    };
    let water = Some(State::Water);
    // 1526: the medieval town's burgwallen and moat, the Oudeschans; no ring yet.
    for id in [
        "amsterdam-singel-1",
        "amsterdam-oudezijds-voorburgwal-1",
        "amsterdam-nieuwezijds-voorburgwal",
        "amsterdam-kloveniersburgwal-1",
        "amsterdam-oudeschans-1",
        "amsterdam-damrak-filled",
    ] {
        assert_eq!(state(id, 1526), water, "{id}");
    }
    let ring = |name: &str| -> Vec<String> {
        canal
            .reaches
            .iter()
            .filter(|r| r.name == name)
            .map(|r| r.id.clone())
            .collect()
    };
    for id in [
        ring("Herengracht"),
        ring("Prinsengracht"),
        ring("Singelgracht"),
    ]
    .concat()
    {
        assert_eq!(state(&id, 1526), None, "{id}");
        assert_eq!(state(&id, 1776), water, "{id}");
        assert_eq!(state(&id, 2026), water, "{id}");
    }
    // The ring's north-western sector from 1613, its south-eastern from 1662.
    let first = |id: &str| t.reach(id).unwrap().1.stages[0].from;
    let years: std::collections::BTreeSet<i32> = ring("Keizersgracht")
        .iter()
        .map(|id| first(id).get())
        .collect();
    assert_eq!(years.into_iter().collect::<Vec<_>>(), vec![1613, 1662]);
    // Filled in the 19th century: open in 1776, gone by 1929; the Rokin's north end in 1936.
    for id in [
        "amsterdam-nieuwezijds-voorburgwal",
        "amsterdam-rozengracht",
        "amsterdam-lindengracht",
        "amsterdam-anjeliersgracht",
    ] {
        assert_eq!(state(id, 1776), water, "{id}");
        assert_eq!(state(id, 1929), None, "{id}");
    }
    assert_eq!(state("amsterdam-rokin-filled", 1929), water);
    assert_eq!(state("amsterdam-rokin-filled", 1991), None);
    assert_eq!(state("amsterdam-vijzelgracht", 1929), water);
    assert_eq!(state("amsterdam-vijzelgracht", 1991), None);
}

/// A painted canal is never graded into the texels; its water goes to the paint as strokes at
/// its true width.
#[test]
fn painted_canals_go_to_the_paint_not_the_grade() {
    let res = 101u32;
    let n = res as usize;
    let mut f = Field::dry(res, 29_300.0, vec![1.0; n * n], vec![[0; 4]; n * n]);
    let piece = Piece {
        reach: "amsterdam-herengracht-1".into(),
        look: Look {
            state: State::Water,
            width_m: 25.0,
            depth_m: 2.5,
            level_m: None,
            embanked: false,
            painted: true,
            fields_m: 0.0,
            caption: String::new(),
        },
        points: vec![
            DVec2::new(-1_000.0, 0.0),
            DVec2::new(0.0, 0.0),
            DVec2::new(800.0, 300.0),
        ],
        half_widths: Vec::new(),
    };
    grade_pieces(&mut f, std::slice::from_ref(&piece));
    assert!((0..n * n).all(|i| f.river()[i] == RIVER_NONE));
    let marks = water_marks(std::slice::from_ref(&piece));
    assert_eq!(marks.len(), 2);
    assert!(matches!(marks[0], Mark::Water { half, .. } if half == [12.5; 2]));
    // A painted reach gone or dry paints nothing; an unpainted one never does.
    for look in [
        Look {
            state: State::Dry,
            ..piece.look.clone()
        },
        Look {
            painted: false,
            ..piece.look.clone()
        },
    ] {
        let p = Piece {
            look,
            ..piece.clone()
        };
        assert!(water_marks(&[p]).is_empty());
    }
}

#[test]
fn grade_connected_channels_skips_unlevelled_dry_canals_only() {
    let res = 101u32;
    let n = res as usize;
    let size = 29_300.0;
    let base_piece = |level_m: Option<f64>, points: Vec<DVec2>| Piece {
        reach: "test-canal".into(),
        look: Look {
            state: State::Water,
            width_m: 30.0,
            depth_m: 2.0,
            level_m,
            embanked: false,
            painted: false,
            fields_m: 0.0,
            caption: String::new(),
        },
        points,
        half_widths: Vec::new(),
    };
    let line = vec![DVec2::new(-1_000.0, 0.0), DVec2::new(1_000.0, 0.0)];

    // 1. Unlevelled canal with zero water touches is skipped.
    let mut dry_field = Field::dry(res, size, vec![10.0; n * n], vec![[0; 4]; n * n]);
    grade_connected_channels(
        &mut dry_field,
        &[base_piece(None, line.clone())],
        CANAL_FLOW_MPS,
        true,
    );
    assert!((0..n * n).all(|i| dry_field.river()[i] == RIVER_NONE));

    // 2. Curated levelled canal with zero water touches is still graded.
    let mut levelled_field = Field::dry(res, size, vec![10.0; n * n], vec![[0; 4]; n * n]);
    grade_connected_channels(
        &mut levelled_field,
        &[base_piece(Some(9.0), line.clone())],
        CANAL_FLOW_MPS,
        true,
    );
    assert!((0..n * n).any(|i| levelled_field.river()[i] != RIVER_NONE));

    // 3. Unlevelled canal touching a river texel is graded.
    let mut wet_field = Field::dry(res, size, vec![10.0; n * n], vec![[0; 4]; n * n]);
    let touch_idx = 50 * n + 50;
    wet_field.river_mut()[touch_idx] = crate::region::grid::encode_river(10.0, 1.0, 0.0, 0.0);
    wet_field.water_level_m_mut()[touch_idx] = 9.5;
    grade_connected_channels(
        &mut wet_field,
        &[base_piece(None, line)],
        CANAL_FLOW_MPS,
        true,
    );
    assert!((0..n * n).any(|i| i != touch_idx && wet_field.river()[i] != RIVER_NONE));
}

#[test]
fn suzhou_canals_date_from_helu_and_shantang_from_bai_juyi() {
    let t = table();
    let (canal, moat) = t
        .reach("suzhou-outer-moat-1")
        .expect("Suzhou outer city moat");
    assert_eq!(canal.id, "suzhou-canals");
    assert!(moat.painted);
    let (_, shantang) = t.reach("suzhou-shantang-1").expect("Shantang Canal");
    assert_eq!(look_at(moat, CalendarYear(-514)), None);
    assert_eq!(
        look_at(moat, CalendarYear(-513)).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(look_at(shantang, CalendarYear(824)), None);
    assert_eq!(
        look_at(shantang, CalendarYear(825)).map(|l| l.state),
        Some(State::Water)
    );
    let (_, bytes) = shipped_parts();
    let courses = Courses::parse(bytes).unwrap();
    let early = water_marks(&for_region(&courses, &spec(31.3108, 120.6211, 26)));
    let song = water_marks(&for_region(&courses, &spec(31.3108, 120.6211, 1229)));
    assert!(early.len() > 200, "early={}", early.len());
    assert!(
        song.len() > early.len(),
        "song={} early={}",
        song.len(),
        early.len()
    );
}

#[test]
fn cairo_khalij_and_ponds_follow_their_historical_dates() {
    let t = table();
    let state = |id: &str, year: i32| {
        t.reach(id)
            .unwrap()
            .1
            .painted
            .then(|| look_at(t.reach(id).unwrap().1, CalendarYear(year)).map(|l| l.state))
            .flatten()
    };
    assert_eq!(state("cairo-khalij-south", 50), None);
    assert_eq!(state("cairo-khalij-south", 1526), Some(State::Water));
    assert_eq!(state("cairo-khalij-south", 1857), Some(State::Water));
    assert_eq!(state("cairo-khalij-south", 1929), None);
    assert_eq!(state("cairo-khalij-south", 2026), None);

    assert_eq!(state("cairo-birkat-al-fil", 1526), Some(State::Water));
    assert_eq!(state("cairo-birkat-al-fil", 1857), None);
    assert_eq!(state("cairo-birkat-al-fil", 1929), None);

    assert_eq!(state("cairo-birkat-al-azbakiyya", 1400), None);
    assert_eq!(state("cairo-birkat-al-azbakiyya", 1526), Some(State::Water));
    assert_eq!(state("cairo-birkat-al-azbakiyya", 1929), None);
    assert_eq!(state("cairo-birkat-al-azbakiyya", 2026), None);
}

/// The Khalij doesn't stop at Cairo's edge (the owner's bug shot, 2026-12-25): it runs on without
/// a gap from the Nile through the fields to al-Khusus, thinning out there.
#[test]
fn cairo_khalij_runs_on_through_the_fields() {
    let end = |id: &str, last: bool| {
        let points = &shipped_courses().get(id).unwrap().points;
        points[if last { points.len() - 1 } else { 0 }]
    };
    let (south, north, fields) = (
        "cairo-khalij-south",
        "cairo-khalij-north",
        "cairo-khalij-fields",
    );
    assert_eq!(end(south, true), end(north, false));
    assert_eq!(end(north, true), end(fields, false));
    // Its mouth lies in the Nile as the regions draw it: 31.213 to 31.216 E here, a kilometre
    // west of the bank of the time.
    let [lat, lon] = end(south, false);
    assert!((30.017..30.020).contains(&lat) && (31.2131..31.2161).contains(&lon));
    let [lat, lon] = end(fields, true);
    assert!(lat > 30.16 && lon > 31.30, "ends at {lat}, {lon}");

    let pieces = for_region(shipped_courses(), &spec(30.1, 31.28, 1776));
    let piece = |id: &str| pieces.iter().find(|p| p.reach == id).unwrap();
    let (city, fields) = (piece(north), piece(fields));
    let widths: Vec<f64> = (0..fields.points.len())
        .map(|i| fields.half_width(i))
        .collect();
    assert_eq!(widths[0], city.half_width(0), "one width where they meet");
    assert!(widths[widths.len() - 1] <= 1.5 + 1e-9);
    assert!(widths.windows(2).all(|w| w[1] <= w[0] + 1e-9), "{widths:?}");
    assert!(fields.look.fields_m > 0.0 && city.look.fields_m == 0.0);
    // Filled in with the rest.
    let later = for_region(shipped_courses(), &spec(30.1, 31.28, 1929));
    assert!(later.iter().all(|p| !p.reach.starts_with("cairo-khalij")));
}

/// Damascus's river runs whole from its gorge to the oasis, thinning at both ends, and its canals
/// stay outside the walled city (Tony's shot of 1776, 2026-12-26: three straight lines that
/// stopped dead, one of them across the old town).
#[test]
fn the_barada_runs_from_its_gorge_to_the_oasis() {
    let course = |id: &str| &shipped_courses().get(id).unwrap().points;
    let (gorge, city, oasis) = (
        course("damascus-barada-gorge"),
        course("damascus-barada-main"),
        course("damascus-barada-ghouta"),
    );
    assert_eq!(gorge.last(), city.first());
    assert_eq!(city.last(), oasis.first());
    assert!(gorge[0][1] < 36.17 && oasis.last().unwrap()[1] > 36.6);
    let banyas = course("damascus-banyas-moat");
    for end in [banyas[0], banyas[banyas.len() - 1]] {
        assert!(
            city.contains(&end),
            "the Banyas leaves the river at {end:?}"
        );
    }
    assert!(gorge.contains(&course("damascus-qanawat")[0]));
    // The old city's west wall stands at 36.3015 E.
    for canal in [banyas, course("damascus-qanawat")] {
        assert!(canal.iter().all(|p| p[1] < 36.3015), "{canal:?}");
    }

    let pieces = for_region(shipped_courses(), &spec(33.51, 36.31, 1776));
    let widths = |id: &str| -> Vec<f64> {
        let piece = pieces.iter().find(|p| p.reach == id).unwrap();
        (0..piece.points.len())
            .map(|i| 2.0 * piece.half_width(i))
            .collect()
    };
    let (gorge, oasis) = (
        widths("damascus-barada-gorge"),
        widths("damascus-barada-ghouta"),
    );
    assert_eq!(gorge[gorge.len() - 1], 14.0);
    assert_eq!(oasis[0], 14.0);
    println!(
        "{:.1} m at the west edge, {:.1} m at the east",
        gorge[0],
        oasis[oasis.len() - 1]
    );
    assert!(gorge[0] < 14.0 && oasis[oasis.len() - 1] < 14.0);
}

/// Only a canal that the paint draws waters fields, and not farther than a great river does.
#[test]
fn the_table_refuses_fields_by_a_graded_canal() {
    let table = |painted: bool, fields_m: f64| {
        Table::parse(&format!(
            r#"{{"version": 1, "canals": [{{"id": "c", "name": "C", "reaches": [{{"id": "r",
            "name": "R", "width_m": 10, "depth_m": 2, "painted": {painted}, "fields_m": {fields_m},
            "stages": [{{"from": 100, "state": "water", "caption": "", "sources": ["s"]}}]}}]}}]}}"#
        ))
    };
    assert!(table(true, 3_000.0).is_ok());
    assert!(table(false, 0.0).is_ok());
    for bad in [
        table(false, 3_000.0),
        table(true, -1.0),
        table(true, 13_000.0),
    ] {
        assert_eq!(bad, Err(TableError::BadSize("r".into())));
    }
}

#[test]
fn alexandria_mahmudiya_and_damascus_barada_follow_historical_dates() {
    let t = table();
    let look = |id: &str, year: i32| {
        let (_, reach) = t.reach(id).unwrap();
        assert!(reach.painted);
        look_at(reach, CalendarYear(year))
    };
    assert!(look("alexandria-mahmudiya-east", -400).is_none());
    assert_eq!(
        look("alexandria-mahmudiya-east", 100).map(|l| (l.state, l.width_m)),
        Some((State::Water, 14.0))
    );
    assert_eq!(
        look("alexandria-mahmudiya-east", 1857).map(|l| (l.state, l.width_m)),
        Some((State::Water, 24.0))
    );
    assert_eq!(
        look("alexandria-mahmudiya-west", 1929).map(|l| (l.state, l.width_m)),
        Some((State::Water, 24.0))
    );
    assert!(look("alexandria-mahmudiya-east", 2026).is_none());
    assert!(look("alexandria-mahmudiya-west", 2026).is_none());

    assert_eq!(
        look("damascus-barada-main", -500).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("damascus-barada-main", 2026).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("damascus-banyas-moat", 1526).map(|l| l.state),
        Some(State::Water)
    );
    assert!(look("damascus-banyas-moat", 1991).is_none());
    assert_eq!(
        look("damascus-qanawat", 1929).map(|l| l.state),
        Some(State::Water)
    );
    assert!(look("damascus-qanawat", 1950).is_none());

    assert!(look("xian-city-moat", 1300).is_none());
    assert_eq!(
        look("xian-city-moat", 1500).map(|l| (l.state, l.width_m)),
        Some((State::Water, 32.0))
    );
    assert_eq!(
        look("xian-qujiang-pool", 700).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("xian-qujiang-pool", 1500).map(|l| l.state),
        Some(State::Dry)
    );
    assert_eq!(
        look("xian-qujiang-pool", 2026).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("xian-taiye-pool", 700).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("xian-taiye-pool", 1200).map(|l| l.state),
        Some(State::Dry)
    );
    assert_eq!(
        look("xian-kunming-pool", 100).map(|l| l.state),
        Some(State::Water)
    );
    assert_eq!(
        look("xian-kunming-pool", 900).map(|l| l.state),
        Some(State::Dry)
    );
}

#[test]
fn ur_waterways_stand_until_the_euphrates_avulsion() {
    let t = table();
    let look = |id, y| look_at(t.reach(id).unwrap().1, CalendarYear(y));
    assert_eq!(
        look("ur-euphrates-channel", -2000).map(|l| (l.state, l.width_m)),
        Some((State::Water, 55.0))
    );
    assert_eq!(
        look("ur-north-harbour", -550).map(|l| l.state),
        Some(State::Water)
    );
    assert!(look("ur-west-harbour", -300).is_none());
}

#[test]
fn uruk_canals_follow_its_active_occupation() {
    let t = table();
    let look = |id, y| look_at(t.reach(id).unwrap().1, CalendarYear(y));
    assert_eq!(
        look("uruk-main-canal", -2500).map(|l| (l.state, l.width_m)),
        Some((State::Water, 32.0))
    );
    assert_eq!(
        look("uruk-north-harbour", -250).map(|l| l.state),
        Some(State::Water)
    );
    assert!(look("uruk-east-branch", 400).is_none());
}

#[test]
fn babylon_waterways_stand_through_the_parthian_era() {
    let t = table();
    let look = |id, y| look_at(t.reach(id).unwrap().1, CalendarYear(y));
    for id in [
        "babylon-inner-moat",
        "babylon-libil-hegalla",
        "babylon-outer-moat",
    ] {
        assert_eq!(look(id, -550).map(|l| l.state), Some(State::Water), "{id}");
        assert!(look(id, 300).is_none(), "{id}");
    }
}

#[test]
fn nineveh_khosr_persists_while_eastern_moat_dries_after_612_bce() {
    let t = table();
    let look = |id, y| look_at(t.reach(id).unwrap().1, CalendarYear(y));
    for y in [-1500, -650, 2026] {
        assert_eq!(
            look("nineveh-khosr-river", y).map(|l| l.state),
            Some(State::Water),
            "{y}"
        );
    }
    assert_eq!(
        look("nineveh-eastern-moat", -650).map(|l| l.state),
        Some(State::Water)
    );
    assert!(look("nineveh-eastern-moat", -500).is_none());
}

#[test]
fn birket_habu_holds_water_only_for_amenhotep_iiis_jubilees() {
    let t = table();
    let look = |id, y| look_at(t.reach(id).unwrap().1, CalendarYear(y));
    for id in ["thebes-birket-habu-basin", "thebes-birket-habu-channel"] {
        assert!(look(id, -1400).is_none(), "{id}");
        assert_eq!(look(id, -1350).map(|l| l.state), Some(State::Water), "{id}");
        assert!(look(id, -1300).is_none(), "{id}");
    }
}

/// The canal by a point is the nearest standing reach within the radius, whichever way its
/// course lies from the point.
#[test]
fn the_nearest_canal_answers_from_every_side() {
    let year = YearsBp::of_year(1700);
    let t = table();
    let reach = t
        .reaches()
        .find(|r| look_at(r, year.year()).is_some_and(|l| !l.caption.is_empty()))
        .expect("a captioned reach");
    let (lat, lon) = (33.0, 119.0);
    let m = 111_195.0;
    let east = m * f64::to_radians(lat).cos();
    // A bent course: 4 km east then 3 km north from the corner at (lat, lon).
    let at = |x: f64, y: f64| [lat + y / m, lon + x / east];
    let courses = Courses::new(vec![Course {
        id: reach.id.clone(),
        points: vec![at(4_000.0, 0.0), at(0.0, 0.0), at(0.0, 3_000.0)],
    }]);
    let near = |x: f64, y: f64| super::near(&courses, at(x, y), year, 500.0).map(|(_, _, d)| d);
    for (x, y, want) in [
        (2_000.0, 300.0, 300.0),
        (2_000.0, -300.0, 300.0),
        (300.0, 1_500.0, 300.0),
        (-300.0, 1_500.0, 300.0),
        (100.0, 200.0, 100.0),
        (4_300.0, 0.0, 300.0),
        (0.0, 3_400.0, 400.0),
        (2_000.0, 499.0, 499.0),
    ] {
        let got = near(x, y).unwrap_or(f64::INFINITY);
        assert!((got - want).abs() < 1.0, "({x}, {y}): {got} for {want}");
    }
    for (x, y) in [
        (2_000.0, 501.0),
        (2_000.0, -600.0),
        (-501.0, 1_500.0),
        (4_501.0, 0.0),
        (0.0, 3_501.0),
        (600.0, 600.0),
    ] {
        assert_eq!(near(x, y), None, "({x}, {y})");
    }
    assert_eq!(
        super::near(&courses, at(2_000.0, 0.0), YearsBp::of_year(-9_000), 500.0).map(|n| n.2),
        None
    );
}

/// A canal's texel holds the distance and direction of its water: the flow along its course
/// (north is `-z`), and a water fade growing to full 600 m from its bank, never raising one a
/// nearer water already set.
#[test]
fn a_canal_texel_records_its_flow_and_fades_out_from_its_bank() {
    use crate::region::grid::ECOLOGY_WATER_FADE;
    let texel = |along: DVec2, offset: f64, fade: u8| {
        let mut f = Field::dry(2, 100.0, vec![10.0; 4], vec![[0; 4]; 4]);
        f.ecology_mut()[0][ECOLOGY_WATER_FADE] = fade;
        let claim = Claim {
            offset,
            half: 20.0,
            level: 9.0,
            along,
            raise: false,
        };
        write_claim(&mut f, 0, &claim, 0.5, true);
        (
            decode_river(f.river()[0]),
            f.ecology()[0][ECOLOGY_WATER_FADE],
        )
    };
    let (river, fade) = texel(DVec2::new(0.6, 0.8), 0.0, 255);
    for (got, want) in river.iter().zip([20.0, 0.3, -0.4, 0.0]) {
        assert!((got - want).abs() < 1e-3, "{river:?}");
    }
    assert_eq!(fade, 0);
    assert_eq!(texel(DVec2::X, 20.0, 255).1, 0);
    // 300 m from the bank: half way.
    assert_eq!(texel(DVec2::X, -320.0, 255).1, 127);
    assert_eq!(texel(DVec2::X, 320.0, 90).1, 90);
    assert_eq!(texel(DVec2::X, 900.0, 255).1, 255);
}

/// A canal takes a river's texels where it passes nearer than the river, but not beside the water
/// where rivers meet: the river would end short of the other.
#[test]
fn a_canal_leaves_the_texels_that_join_rivers() {
    use crate::region::grid::encode_river;
    use crate::region::river_joins::test_joins;
    let (res, n) = (101, 101);
    // Every texel's river runs 200 m off, its bank 180 m; the canal runs through row 50's.
    let river = encode_river(-180.0, 1.0, 0.0, 200.0);
    let canal = Piece {
        reach: "test-canal".into(),
        look: Look {
            state: State::Water,
            width_m: 30.0,
            depth_m: 2.0,
            level_m: Some(9.0),
            embanked: false,
            painted: false,
            fields_m: 0.0,
            caption: String::new(),
        },
        points: vec![DVec2::new(-2_000.0, 0.0), DVec2::new(2_000.0, 0.0)],
        half_widths: Vec::new(),
    };
    let taken = |joined: bool, river: [u16; 4]| -> Vec<usize> {
        let mut f = Field::dry(res, 29_300.0, vec![10.0; n * n], vec![[0; 4]; n * n]);
        f.river_mut().fill(river);
        if joined {
            f.set_river_joins(test_joins(50, 50));
        }
        grade_pieces(&mut f, std::slice::from_ref(&canal));
        (45..56)
            .filter(|c| f.river()[50 * n + c] != river)
            .collect()
    };
    assert_eq!(taken(false, river), (45..56).collect::<Vec<_>>());
    // The listed cells draw the texels of columns 50 and 51 from the rivers' courses.
    let left: Vec<usize> = (45..56).filter(|c| !(50..52).contains(c)).collect();
    assert_eq!(taken(true, river), left);
    // Far from the river's water, the canal keeps them.
    let far = encode_river(-580.0, 1.0, 0.0, 600.0);
    assert_eq!(taken(true, far), (45..56).collect::<Vec<_>>());
}

#[test]
fn a_place_in_a_canal_knows_its_reach_and_when_that_held_water() {
    let courses = courses(&["li"]);
    let pieces = for_region(&courses, &spec(33.6, 119.08, 1900));
    let li = pieces
        .iter()
        .find(|p| p.reach == "li")
        .expect("the Li canal");
    let (a, b) = (li.points[3], li.points[4]);
    let (middle, half) = (a.midpoint(b), li.half_width(3));
    let across = (b - a).perp().normalize();
    assert_eq!(reach_at(&pieces, middle), Some("li"));
    assert_eq!(
        reach_at(&pieces, middle + across * (half - 0.5)),
        Some("li")
    );
    assert_eq!(reach_at(&pieces, middle + across * (half + 0.5)), None);

    for reach in table().reaches() {
        let first = reach.stages[0].from;
        assert!(
            !holds_water(&reach.id, CalendarYear(first.0 - 1)),
            "{}",
            reach.id
        );
        for stage in &reach.stages {
            let water = stage.state == State::Water;
            assert_eq!(holds_water(&reach.id, stage.from), water, "{}", reach.id);
        }
    }
    assert!(!holds_water("no such reach", CalendarYear(1900)));
}
