use super::*;

fn drawn(id: &str, phase: &str, lod: Lod) -> Model {
    let mut s = Site {
        founded: false,
        m: Model::default(),
        lod,
        phase: Some(phase),
    };
    build(&mut s, id).expect("a phase of the plan");
    s.m
}

fn top_within(m: &Model, at: Vec2, reach: f32) -> f32 {
    m.triangles()
        .flatten()
        .filter(|p| p.xz().distance(at) < reach)
        .fold(0., |a, p| a.max(p.y))
}

fn wet(plan: &Plan, year: CalendarYear) -> usize {
    let pools = plan.water.iter().filter(|p| p.span.holds(year));
    pools.count()
}

#[test]
fn a_span_holds_from_its_first_year_until_its_last() {
    let s = Span {
        from: Some(CalendarYear(1585)),
        to: Some(CalendarYear(1615)),
    };
    assert_eq!(
        [1584, 1585, 1614, 1615].map(|y| s.holds(CalendarYear(y))),
        [false, true, true, false]
    );
    assert!(Span::default().holds(CalendarYear(-500)));
}

#[test]
fn osaka_loses_its_outer_moats_after_the_siege_and_gets_them_back() {
    let plan = Plan::named("osaka-castle").unwrap();
    let [full, filled, dug] = [1600, 1616, 1628].map(|y| wet(&plan, CalendarYear(y)));
    assert_eq!(full, dug);
    assert_eq!(full - filled, 4, "the four outer moats");
}

#[test]
fn each_keep_stands_to_its_height_over_its_ward() {
    // The main wards stand 20 m and 18 m over the moats.
    for (id, phase, height) in [
        ("osaka-castle", "hideyoshi", 20. + 39.),
        ("osaka-castle", "shogun", 20. + 58.),
        ("osaka-castle", "keep", 20. + 54.8),
        ("edo-castle", "kanei", 18. + 58.6),
    ] {
        for lod in [Lod::Full, Lod::Mid, Lod::Far] {
            let top = top_within(&drawn(id, phase, lod), Vec2::ZERO, 1e4);
            // The dolphins stand a little over the ridge.
            assert!((0. ..3.).contains(&(top - height)), "{id} {phase} {top}");
        }
    }
}

#[test]
fn edo_s_last_keep_burned_and_only_its_base_stands() {
    let plan = Plan::named("edo-castle").unwrap();
    let base = plan.buildings.iter().find(|b| b.is("keep_base")).unwrap();
    let top = |phase| top_within(&drawn("edo-castle", phase, Lod::Mid), base.middle(), 32.);
    assert!(top("kanei") > 70.);
    assert!((top("keepless") - 29.).abs() < 1., "{}", top("keepless"));
    assert!((top("today") - 29.).abs() < 1.);
}

#[test]
fn every_dated_thing_shows_in_some_phase() {
    for (site, _) in PLANS {
        let plan = Plan::named(site).unwrap();
        let shows = |s: Span| plan.phases.values().any(|&y| s.holds(y));
        assert!(plan.buildings.iter().all(|b| shows(b.span)), "{site}");
        assert!(plan.water.iter().all(|w| shows(w.span)), "{site}");
        assert!(plan.wards.iter().all(|w| shows(w.span)), "{site}");
    }
}

#[test]
fn the_ways_in_are_open_to_fly_along() {
    let year = CalendarYear(1628);
    let plan = Plan::named("osaka-castle").unwrap();
    let m = drawn("osaka-castle", "shogun", Lod::Mid);
    for r in plan.ramps.iter().filter(|r| r.span.holds(year)) {
        // Two metres over the middle of each ramp.
        for t in [0.1_f32, 0.3, 0.5, 0.7, 0.9] {
            let at = point(r.a.lerp(r.b, t), r.level(t) + 2.);
            let hit = m.colliders.iter().find(|c| {
                let d = Quat::from_rotation_y(-c.yaw) * (at - c.centre);
                d.abs().cmplt(c.half).all()
            });
            assert!(hit.is_none(), "{at} {hit:?}");
        }
    }
}
