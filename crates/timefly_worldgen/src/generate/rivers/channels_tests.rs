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
    assert!(
        channel(52.5210, 13.3763, -20_000.0).is_none(),
        "before the channel's date"
    );
}

#[test]
fn a_dams_lake_and_a_castles_moat_are_no_rivers_channel() {
    // Lake Kariba at its dam and Chambord's moat keep to mapped banks, on no surveyed reach.
    assert!(channel(-16.5221, 28.7616, 2026.0).is_none());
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
