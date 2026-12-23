use super::*;

fn year(y: i32) -> CalendarYear {
    CalendarYear::from_chronology(y).unwrap()
}

/// The friary of the table at `name`'s town.
fn house(town: &str, country: &str) -> House {
    friaries()
        .into_iter()
        .find(|h| h.town == town && h.country == country)
        .unwrap_or_else(|| panic!("{town}"))
}

fn town(lat: f64, lon: f64) -> &'static Town {
    let at = latlon_to_geo(lat, lon);
    TOWNS
        .iter()
        .min_by(|a, b| metres(a.centre, at).total_cmp(&metres(b.centre, at)))
        .unwrap()
}

/// Every rule closes some friary, so no country or region is misspelt; and no country of the table
/// is left out, but for the Habsburg lands, whose friaries stay.
#[test]
fn every_closure_rule_holds_for_some_friary() {
    let houses = friaries();
    for rule in CLOSED {
        let (country, _, end) = rule;
        assert!(
            houses
                .iter()
                .any(|h| h.country == *country && closed(h) == year(*end)),
            "{rule:?}"
        );
    }
    let mut open: Vec<_> = houses
        .iter()
        .filter(|h| !CLOSED.iter().any(|(c, ..)| *c == h.country))
        .map(|h| h.country.as_str())
        .collect();
    open.sort_unstable();
    open.dedup();
    assert_eq!(open, ["austria", "czech republic", "slovakia", "slovenia"]);
}

#[test]
fn friaries_close_when_their_country_closed_them() {
    for (name, country, end) in [
        ("London", "united kingdom", 1538),
        ("assisi", "italy", 1866),
        ("Paris", "france", 1790),
        ("Oschatz", "germany", 1535),
        ("cologne", "germany", 1803),
    ] {
        assert_eq!(closed(&house(name, country)), year(end), "{name}");
    }
}

#[test]
fn friaries_a_few_streets_apart_share_a_town() {
    assert!((1_000..2_600).contains(&TOWNS.len()), "{}", TOWNS.len());
    let north_to_south = |w: &[Town]| w[0].centre.0.z >= w[1].centre.0.z;
    assert!(TOWNS.windows(2).all(north_to_south));
    for (i, a) in TOWNS.iter().enumerate() {
        assert!(a.friaries.is_sorted_by_key(|f| f.from), "{}", a.name);
        for b in TOWNS[i + 1..]
            .iter()
            .take_while(|b| a.centre.0.z - b.centre.0.z < 0.001)
        {
            let apart = metres(a.centre, b.centre);
            assert!(apart >= SAME_TOWN_M, "{} {}: {apart}", a.name, b.name);
        }
    }
    let florence = town(43.77, 11.25);
    assert_eq!(florence.city.map(|c| c.name.as_str()), Some("Florence"));
    assert_eq!(florence.open_at(year(1200)), 0);
    assert!(florence.open_at(year(1500)) >= 1);
}

/// Every town with a friary is among the gazetteers' sites once, occupied from its first friary to
/// the surveys, near its own place.
#[test]
fn every_town_with_a_friary_is_on_the_map() {
    let mut seen = vec![0; TOWNS.len()];
    for s in shipped_sites() {
        let Some(k) = s.friary_town else { continue };
        seen[usize::from(k)] += 1;
        let t = &TOWNS[usize::from(k)];
        assert!(metres(s.centre, t.centre) < TOWN_REACH_M, "{}", s.name);
        assert!(s.area_ha.is_some() && s.gazetteer(), "{}", s.name);
        assert!(s.occupied(YearsBp::of_year(t.friaries[0].from.chronology())));
    }
    assert!(seen.iter().all(|&n| n == 1));
}
