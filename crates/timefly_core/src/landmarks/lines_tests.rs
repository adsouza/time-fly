use super::*;

/// A Ming masonry stretch running east through Badaling, about 5 km long.
fn badaling(build: Build, era: Era) -> Section {
    let points = (0..=60)
        .map(|i| {
            [
                40.35417 + 0.0005 * f64::from(i % 3),
                115.99 + 0.001 * f64::from(i),
            ]
        })
        .collect();
    Section {
        era,
        build,
        built: era.built_year(),
        points,
        inside: None,
    }
}

fn spec(year: i32) -> RegionSpec {
    RegionSpec::new(
        geo_to_render(latlon_to_geo(40.35, 116.0)),
        YearsBp::of_year(year),
        7,
    )
}

#[test]
fn masonry_stands_then_wears_then_falls() {
    let s = badaling(Build::Masonry, Era::Ming);
    let far = [40.35417, 115.9]; // outside every restoration
    assert!(look_at(&s, CalendarYear(1400), far).is_none());
    let l = look_at(&s, CalendarYear(1526), far).unwrap();
    assert_eq!(l.condition, Condition::Standing);
    assert!(!l.towers, "Qi Jiguang's hollow towers come in 1569");
    assert_eq!(l.caption, "Ming wall, built from 1474");
    let l = look_at(&s, CalendarYear(1776), far).unwrap();
    assert_eq!(l.condition, Condition::Worn);
    assert!(l.towers);
    assert_eq!(l.caption, "Ming wall, unkept since 1644");
    assert_eq!(
        look_at(&s, CalendarYear(1929), far).unwrap().condition,
        Condition::Ruin
    );
}

#[test]
fn restored_stretches_stand_from_their_year() {
    let s = badaling(Build::Masonry, Era::Ming);
    let at = [40.35417, 116.00694];
    assert_eq!(
        look_at(&s, CalendarYear(1929), at).unwrap().condition,
        Condition::Ruin
    );
    let l = look_at(&s, CalendarYear(1991), at).unwrap();
    assert_eq!(l.condition, Condition::Restored);
    assert_eq!(l.caption, "Badaling, restored 1952–1957");
    // 2.5 km away the wall is still a ruin.
    let beyond = [
        40.35417,
        116.00694 + 2_500.0 / (111_195.0 * 40.354_f64.to_radians().cos()),
    ];
    assert_eq!(
        look_at(&s, CalendarYear(2026), beyond).unwrap().condition,
        Condition::Ruin
    );
}

#[test]
fn earth_and_trench_decay_on_their_own_clocks() {
    let han = badaling(Build::Earth, Era::Han);
    let p = [40.0, 100.0];
    assert_eq!(
        look_at(&han, CalendarYear(26), p).unwrap().condition,
        Condition::Standing
    );
    assert_eq!(
        look_at(&han, CalendarYear(1026), p).unwrap().condition,
        Condition::Ruin
    );
    assert_eq!(
        look_at(&han, CalendarYear(26), p).unwrap().caption,
        "Han wall, built around 110 BCE"
    );
    let jin = badaling(Build::Trench, Era::Jin);
    assert!(look_at(&jin, CalendarYear(1026), p).is_none());
    assert_eq!(
        look_at(&jin, CalendarYear(1200), p).unwrap().condition,
        Condition::Standing
    );
    assert_eq!(
        look_at(&jin, CalendarYear(1526), p).unwrap().condition,
        Condition::Ruin
    );
    assert_eq!(
        look_at(&jin, CalendarYear(1526), p).unwrap().caption,
        "Jin border trench, dug 1123–1198"
    );
}

#[test]
fn the_baked_layout_round_trips_and_refuses_damage() {
    let sections = Sections::new(vec![
        badaling(Build::Masonry, Era::Ming),
        badaling(Build::Earth, Era::Han),
    ]);
    let bytes = sections.to_bytes();
    let back = Sections::parse(&bytes).unwrap();
    assert_eq!(back.sections().len(), 2);
    for (a, b) in sections.sections().iter().zip(back.sections()) {
        assert_eq!((a.era, a.build, a.built), (b.era, b.build, b.built));
        for (p, q) in a.points.iter().zip(&b.points) {
            assert!((p[0] - q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6);
        }
    }
    assert_eq!(Sections::parse(b"XXXX"), Err(ParseError::Magic));
    assert_eq!(
        Sections::parse(&bytes[..bytes.len() - 1]),
        Err(ParseError::Truncated)
    );
    let mut bad = bytes.clone();
    bad[8] = 10;
    assert_eq!(Sections::parse(&bad), Err(ParseError::Era(10)));
}

#[test]
fn pieces_are_short_joined_and_split_where_the_look_changes() {
    let sections = Sections::new(vec![badaling(Build::Masonry, Era::Ming)]);
    let pieces = for_region(&sections, &spec(1991));
    assert!(pieces.len() > 10, "{}", pieces.len());
    for w in pieces.windows(2) {
        // Consecutive pieces of the section share their joining point: no gaps.
        assert_eq!(w[0].points.last(), w[1].points.first());
        assert!(w[1].start_m > w[0].start_m);
    }
    for p in &pieces {
        assert!(p.length() <= PIECE_M + 1e-6, "{}", p.length());
    }
    // Badaling's restored stretch and the ruin beyond it are separate pieces.
    let restored = pieces
        .iter()
        .filter(|p| p.look.condition == Condition::Restored)
        .count();
    let ruins = pieces
        .iter()
        .filter(|p| p.look.condition == Condition::Ruin)
        .count();
    assert!(restored > 0 && ruins > 0, "{restored} {ruins}");
    // Before it was built, nothing.
    assert!(for_region(&sections, &spec(1400)).is_empty());
    // Deterministic.
    assert_eq!(pieces, for_region(&sections, &spec(1991)));
}

#[test]
fn a_piece_measures_distance_to_its_course() {
    let sections = Sections::new(vec![badaling(Build::Masonry, Era::Ming)]);
    let pieces = for_region(&sections, &spec(1526));
    let p = &pieces[0];
    let on = p.points[0].lerp(p.points[1], 0.5);
    assert!(p.distance(on) < 1e-6);
    let off = on + (p.points[1] - p.points[0]).perp().normalize() * 7.0;
    assert!((p.distance(off) - 7.0).abs() < 0.5);
}

#[test]
fn near_finds_the_wall_and_its_caption() {
    let sections = Sections::new(vec![badaling(Build::Masonry, Era::Ming)]);
    let (look, d) = near(&sections, [40.3545, 116.005], YearsBp::of_year(2026), 500.0).unwrap();
    assert!(d < 100.0, "{d}");
    assert_eq!(look.caption, "Badaling, restored 1952–1957");
    assert!(near(&sections, [41.0, 116.0], YearsBp::of_year(2026), 500.0).is_none());
}

#[test]
fn captions_name_the_wall_and_its_stage() {
    let s = badaling(Build::Masonry, Era::Ming);
    let look = look_at(&s, CalendarYear(1600), [40.5, 117.0]).expect("built");
    assert_eq!(
        caption_text(&look),
        "Great Wall · Ming wall, built from 1474"
    );
    let later = look_at(&s, CalendarYear(1700), [40.5, 117.0]).expect("built");
    assert_ne!(look.code(), later.code());
    assert_eq!(
        look.code(),
        look_at(&s, CalendarYear(1610), [40.5, 117.0])
            .unwrap()
            .code()
    );
}

#[test]
fn sections_meeting_at_a_node_carry_on_into_the_straightest() {
    let section = |points: Vec<[f64; 2]>| Section {
        era: Era::Ming,
        build: Build::Earth,
        built: CalendarYear(1474),
        points,
        inside: None,
    };
    let node = [38.0, 106.0];
    let sections = Sections::new(vec![
        // Arrives at the node from the west.
        section(vec![[38.0, 105.99], node]),
        // Leaves east: straight on from the first.
        section(vec![node, [38.0, 106.01]]),
        // A branch north from the same node.
        section(vec![node, [38.01, 106.0]]),
        // A closed ring elsewhere.
        section(vec![
            [39.0, 106.0],
            [39.0, 106.01],
            [39.01, 106.0],
            [39.0, 106.0],
        ]),
    ]);
    assert_eq!(sections.links(0), [None, Some([38.0, 106.01])]);
    assert_eq!(sections.links(1), [Some([38.0, 105.99]), None]);
    assert_eq!(
        sections.links(2),
        [None, None],
        "the branch keeps its own end"
    );
    assert_eq!(
        sections.links(3),
        [Some([39.01, 106.0]), Some([39.0, 106.01])],
        "a ring's ends carry on into each other"
    );
}

#[test]
fn long_runs_are_cut_short_and_pieces_mitre_into_their_neighbours() {
    // One straight 3 km run and a bend: long segments still make pieces of at most 200 m.
    let s = Section {
        era: Era::Jin,
        build: Build::Trench,
        built: CalendarYear(1123),
        points: vec![[40.35, 115.98], [40.35, 116.015], [40.36, 116.02]],
        inside: None,
    };
    let pieces = for_region(&Sections::new(vec![s]), &spec(1929));
    assert!(pieces.len() > 15);
    for p in &pieces {
        assert!(p.length() <= PIECE_M + 1.0, "{}", p.length());
    }
    assert_eq!(pieces[0].before, None, "the section's free end");
    assert_eq!(pieces.last().unwrap().after, None);
    for w in pieces.windows(2) {
        assert_eq!(w[0].points.last(), w[1].points.first());
        assert_eq!(w[0].after, Some(w[1].points[1]));
        assert_eq!(w[1].before, Some(w[0].points[w[0].points.len() - 2]));
    }
}

#[test]
fn verges_cover_the_course_in_few_straight_runs() {
    // A course with a right-angle bend after 300 m of straight wall, and a wobble under the
    // tolerance on the straight.
    let piece = Piece {
        section: 0,
        era: Era::Ming,
        build: Build::Masonry,
        look: look_at(
            &badaling(Build::Masonry, Era::Ming),
            CalendarYear(2026),
            [40.35417, 115.9],
        )
        .unwrap(),
        points: vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(100.0, 1.0),
            DVec2::new(200.0, -1.0),
            DVec2::new(300.0, 0.0),
            DVec2::new(300.0, 150.0),
        ],
        start_m: 0.0,
        before: None,
        after: None,
        inside: None,
    };
    let verges = piece.verges(8.0);
    assert_eq!(verges.len(), 2, "{verges:?}");
    assert!((verges[0].half.x - 158.0).abs() < 1e-9);
    assert!((verges[0].half.y - (8.0 + VERGE_TOLERANCE_M)).abs() < 1e-9);
    // Every point within the reach of the course lies in a run; none far from it does.
    for t in 0..=450 {
        let on = if t <= 300 {
            DVec2::new(f64::from(t), 0.0)
        } else {
            DVec2::new(300.0, f64::from(t - 300))
        };
        for side in [-7.0, 0.0, 7.0] {
            let q = on
                + if t <= 300 {
                    DVec2::new(0.0, side)
                } else {
                    DVec2::new(side, 0.0)
                };
            assert!(verges.iter().any(|v| v.contains(q)), "{q:?}");
        }
    }
    assert!(!verges.iter().any(|v| v.contains(DVec2::new(150.0, 30.0))));
    assert!(!verges.iter().any(|v| v.contains(DVec2::new(250.0, 100.0))));
}

#[test]
fn hadrians_wall_streams_between_the_tyne_and_solway_by_era() {
    let sections = Sections::new(vec![]).with_hadrians_wall();
    assert_eq!(sections.sections().len(), 80);
    // The measured curtain bends over both crags and meets opposite ends of the
    // enclosure. Closing the gap with a straight segment would block its north gate.
    let east = &sections.sections()[38].points;
    let west = &sections.sections()[39].points;
    assert!(east.len() > 25 && west.len() > 20);
    let gap = surface_m(*east.last().unwrap(), west[0]);
    assert!(
        (17.0..20.0).contains(&gap),
        "surveyor's north wall: {gap} m"
    );
    let center = sections.sections()[38].points[0];
    let at = |year| near(&sections, center, YearsBp::of_year(year), 50.);
    assert!(at(26).is_none());
    let (roman, _) = at(250).unwrap();
    assert_eq!(roman.condition, Condition::Standing);
    assert_eq!(roman.landmark_id(), "hadrians-wall");
    assert!(caption_text(&roman).starts_with("Hadrian’s Wall"));
    assert_eq!(at(2026).unwrap().0.condition, Condition::Ruin);
    let east = sections.sections()[0].points[0];
    assert!(near(&sections, east, YearsBp::of_year(2026), 50.).is_none());
    assert!(near(&sections, east, YearsBp::of_year(250), 50.).is_some());
    let length: f64 = sections
        .sections()
        .iter()
        .flat_map(|s| s.points.windows(2))
        .map(|p| surface_m(p[0], p[1]))
        .sum();
    assert!((107_000. ..121_000.).contains(&length), "{length}");
}

#[test]
fn every_era_has_its_own_caption_name() {
    let names: Vec<_> = Era::ALL.iter().map(|e| e.name()).collect();
    assert_eq!(names[0], "Warring States");
    assert_eq!(names[9], "Roman");
    let distinct: std::collections::HashSet<_> = names.iter().collect();
    assert_eq!(distinct.len(), Era::ALL.len());
    assert!(
        names
            .iter()
            .all(|n| !n.is_empty() && n.chars().next().unwrap().is_uppercase())
    );
}
