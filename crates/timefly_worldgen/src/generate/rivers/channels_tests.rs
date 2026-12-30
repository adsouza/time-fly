use super::*;

fn at(lat: f64, lon: f64) -> DVec3 {
    geo_to_render(latlon_to_geo(lat, lon)).0
}

/// The channel under `(lat, lon)` in `year`.
fn channel(lat: f64, lon: f64, year: f64) -> Option<&'static Channel> {
    standing(YearCe(year))
        .into_iter()
        .find(|c| c.holds(at(lat, lon)))
}

#[test]
fn the_spree_and_the_mississippi_keep_to_their_mapped_banks() {
    for year in [1820.0, 1900.0, 1974.0, 2026.0] {
        // North of the Reichstag, and under the Gateway Arch.
        assert!(channel(52.5210, 13.3763, year).is_some(), "{year}");
        assert!(channel(38.6246, -90.1802, year).is_some(), "{year}");
        // By the cathedral, and upstream of the surveyed banks.
        assert!(channel(52.5201, 13.4009, year).is_some(), "{year}");
        assert!(channel(52.5133, 13.4120, year).is_none(), "{year}");
    }
    // Off the French Quarter, once the river had come back from Bayou Lafourche.
    assert!(channel(29.9537, -90.0592, 1026.0).is_some());
    assert!(channel(29.9537, -90.0592, 990.0).is_none());
    assert!(
        channel(52.5210, 13.3763, -20_000.0).is_none(),
        "before the channel's date"
    );
}

#[test]
fn a_dams_lake_and_a_castles_moat_are_no_rivers_channel() {
    // Lake Kariba 700 m above its dam stands still; the Zambezi ran there until 1958.
    assert!(channel(-16.526786, 28.757525, 2026.0).is_none());
    assert!(channel(-16.526786, 28.757525, 1929.0).is_some());
    // Chambord's moat keeps to mapped banks, on no surveyed reach.
    assert!(channel(47.6168, 1.5199, 2026.0).is_none());
}

#[test]
fn a_river_eases_to_its_channels_level_at_either_end() {
    let spree = channel(52.5210, 13.3763, 2026.0).unwrap();
    let [head, foot] = spree.ends();
    // The water falls 10 cm between them.
    for (end, other, level) in [(head, foot, 30.86), (foot, head, 30.76)] {
        let out = |m: f64| (end + (end - other).normalize() * (m / EARTH_RADIUS_M)).normalize();
        let at = |m: f64| spree.level_m(out(m), 33.0);
        // Level to the end of its water, 22 m or more past its last point.
        assert!((at(20.0) - level).abs() < 0.005, "{}", at(20.0));
        // Halfway through its easing, halfway between the two levels.
        let half = at(25.0 + LEVEL_EASE_M / 2.0);
        assert!((half - (level + 33.0) / 2.0).abs() < 0.05, "{half}");
        assert_eq!(at(4_000.0), 33.0);
    }
    // Along it, the channel's own level.
    assert!((spree.level_m(at(52.5210, 13.3763), 33.0) - 30.79).abs() < 0.04);
}

#[test]
fn along_a_dams_canyon_the_region_cuts_no_bed() {
    // Manicouagan 2's river, 3 m deep, below the dam's lake.
    let gorge = shipped().iter().find(|g| g.id == "gdw-95").unwrap();
    let (p, foot) = (&gorge.points[12], &gorge.points[23]);
    let canyon = channel(p.lat(), p.lon(), 2026.0).expect("the canyon's river");
    assert!(canyon.canyon);
    let eased = |p: &Point, coarse_m: f64| {
        let mut p = SubPoint {
            dir: at(p.lat(), p.lon()),
            coarse_m,
            bed_m: 145.0,
            level_m: 150.0,
            half_width_m: 100.0,
            depth_m: 5.0,
            speed_mps: 1.0,
            rapid: 0.0,
            tangent: DVec3::X,
            river: 0,
            k: 0,
        };
        ease(&mut p, &[canyon]);
        (p.bed_m, p.level_m, p.depth_m)
    };
    // The ground as it lies, dry; where it lies under the canyon's water, just over that.
    assert_eq!(eased(p, 160.0), (160.0, 160.0, 0.0));
    let (bed, level, depth) = eased(p, 20.0);
    assert!((f64::from(bed) - (p.floor_m() + 3.0 + TERRACE_M)).abs() < 0.01);
    assert_eq!((level, depth), (bed, 0.0));
    // By its foot, just over the canyon's water, for the river to go on from.
    let (bed, _, _) = eased(foot, 160.0);
    assert!((f64::from(bed) - (foot.floor_m() + 3.0 + TERRACE_M)).abs() < 0.01);
}

/// The fine steps into a channel are kept to courses of the shipped lattices' lengths: a test's
/// coarse lattice has courses of a thousand kilometres, which took seconds each to draw.
#[test]
fn only_a_course_of_a_shipped_lattices_length_takes_fine_steps() {
    // The Spree north of the Reichstag, and points due north of it.
    let on = at(52.5210, 13.3763);
    let up = |deg: f64| at(52.5210 + deg, 13.3763);
    let step = |path: &[DVec3]| course_step_m(path, 500.0, YearsBp(0.0));
    assert_eq!(step(&[up(0.2), on]), CHANNEL_SUBPOINT_M);
    let long = step(&[up(2.25), on]);
    assert!((long - 250.0).abs() < 2.0, "{long} m on a course of 250 km");
    assert_eq!(step(&[up(20.0), on]), 500.0);
    assert_eq!(step(&[up(2.25), up(2.0)]), 500.0, "away from any channel");
}
