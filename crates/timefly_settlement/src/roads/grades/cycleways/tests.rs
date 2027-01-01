use super::*;
use crate::test_support::{flat_source_at, flat_source_in};
use timefly_core::deep_time::{CalendarYear, YearCe};
use timefly_core::settlement::city::street_detail::{Cycle, country_style};
use timefly_core::transport::bikes::Lane;

const RED: [u8; 3] = street_detail::CYCLE_PAVING[1];
const GREEN: [u8; 3] = street_detail::CYCLE_PAVING[2];
const BLUE: [u8; 3] = street_detail::CYCLE_PAVING[3];

fn way(city: &str, country: &str, one_way: Option<bool>) -> Cycleway {
    Cycleway {
        one_way,
        style: country_style(city, country, YearCe(2026.)),
        from_m: 0.,
    }
}

/// A street 10 m wide along the x axis.
fn street() -> StreetFrontages {
    let mut streets = StreetFrontages::default();
    streets.insert(1, DVec2::new(-500., 0.), DVec2::new(500., 0.), 5.);
    streets
}

/// The look of `way` along the street, its middle `gap` m from the street's edge.
fn beside(way: Cycleway, gap: f64) -> Look {
    let z = 5. + gap;
    way.look(&street(), DVec2::new(0., z), DVec2::new(20., z))
}

/// The Hudson River Greenway keeps some metres from West Street and takes both directions; a Dutch
/// track beside its street is one-way and red, and so is a path through a Dutch park.
#[test]
fn a_cycleway_beside_a_street_is_its_track_and_elsewhere_a_path() {
    let greenway = beside(way("New York", "United States of America", None), 6.);
    assert_eq!((greenway.width, greenway.colour), (TWO_WAY_M, ASPHALT));
    assert!(greenway.two_way && !greenway.on_pavement);

    let track = beside(way("Amsterdam", "Netherlands", None), 1.5);
    assert_eq!((track.width, track.colour), (ONE_WAY_M, RED));
    assert!(!track.two_way && track.on_pavement);
    let park = beside(way("Amsterdam", "Netherlands", None), 80.);
    assert_eq!((park.colour, park.two_way), (RED, true));

    // What the tags say goes first.
    let both = beside(way("Amsterdam", "Netherlands", Some(false)), 1.5);
    assert_eq!((both.width, both.two_way), (TWO_WAY_M, true));
    let far = beside(way("Berlin", "Germany", Some(true)), 7.);
    assert_eq!((far.colour, far.crossing), (GREEN, Some(RED)));
    let park = beside(way("Berlin", "Germany", None), 80.);
    assert_eq!(park.colour, ASPHALT);
    // A path that only crosses the street isn't its track.
    let across =
        way("Berlin", "Germany", None).look(&street(), DVec2::new(0., 4.), DVec2::new(0., 10.));
    assert_eq!((across.colour, across.two_way), (ASPHALT, true));
}

/// The pieces of `way` drawn from `a` to `b` in the first tile, on flat ground at the equator.
fn drawn(way: Cycleway, a: DVec2, b: DVec2) -> Vec<Piece> {
    let source = flat_source_at(0., 0., 10.);
    pieces(&source, &path(way, a, b), None)
}

fn path(way: Cycleway, a: DVec2, b: DVec2) -> Edge {
    Edge {
        a,
        b,
        width: 2.,
        colour: ASPHALT,
        crossing: 0,
        path: true,
        stepped: false,
        clearance: Clearance::default(),
        kerbs: None,
        one_way: None,
        cycleway: Some(way),
        footway: false,
        style: way.style,
    }
}

fn pieces(
    source: &SettlementSource,
    edge: &Edge,
    ends: Option<[Vec<street_detail::Arm>; 2]>,
) -> Vec<Piece> {
    laid(source, edge, ends)
        .chunks
        .values()
        .flat_map(|chunk| chunk.street.iter().cloned())
        .collect()
}

fn laid(
    source: &SettlementSource,
    edge: &Edge,
    ends: Option<[Vec<street_detail::Arm>; 2]>,
) -> Survey {
    let mut survey = Survey {
        streets: std::sync::Arc::new(street()),
        ..Default::default()
    };
    let network = (&CellMap::default(), &mouths::Mouths::default());
    let key = SettlementTileKey { ix: 0, iz: 0 };
    edge.draw(source, key, &mut survey, network, ends);
    survey
}

/// The paint of `colour` among `pieces`: the least and greatest x and z of each.
fn paint(pieces: &[Piece], colour: [u8; 3]) -> Vec<(Vec3, Vec3)> {
    let of = |piece: &Piece| match piece {
        Piece::Paint { corners, colour: c } if *c == colour => Some((
            corners.iter().copied().reduce(Vec3::min)?,
            corners.iter().copied().reduce(Vec3::max)?,
        )),
        _ => None,
    };
    pieces.iter().filter_map(of).collect()
}

/// A path's centre line is dashed, yellow in North America, and breaks off where the path crosses a
/// street, over which its place's colour carries it.
#[test]
fn a_path_has_a_dashed_line_and_its_paint_over_a_street() {
    let (a, b) = (DVec2::new(30., -0.), DVec2::new(30., 100.));
    let york = drawn(way("New York", "United States of America", None), a, b);
    let dashes = paint(&york, YELLOW);
    let long: f32 = dashes.iter().map(|(lo, hi)| hi.z - lo.z).sum();
    // A third of the 95 m that lie off the street.
    assert!((28. ..36.).contains(&long), "{long} m of dashes");
    assert!(
        dashes.iter().all(|(lo, _)| lo.z > 3.9),
        "none on the street"
    );
    assert!(!paint(&york, PAINT).is_empty(), "bicycle symbols");

    let dutch = drawn(way("Amsterdam", "Netherlands", None), a, b);
    assert!(paint(&dutch, YELLOW).is_empty());
    let over = paint(&dutch, RED);
    let reach = over.iter().map(|(_, hi)| hi.z).fold(0., f32::max);
    assert!(
        (4. ..=6.1).contains(&reach),
        "to the street's edge: {reach}"
    );
    let wide = over[0].1.x - over[0].0.x;
    assert!((wide - TWO_WAY_M as f32).abs() < 0.01, "{wide} m wide");
}

/// Markings run on from one edge of a way to the next: two edges have the dashes of one.
#[test]
fn a_ways_dashes_run_on_over_its_bends() {
    let way = way("New York", "United States of America", None);
    let at = |z: f64| DVec2::new(30., z);
    let on = |z: f64| Cycleway {
        from_m: z - 20.,
        ..way
    };
    let long = |pieces: &[Piece]| -> f32 {
        paint(pieces, YELLOW)
            .iter()
            .map(|(lo, hi)| hi.z - lo.z)
            .sum()
    };
    let whole = long(&drawn(on(20.), at(20.), at(110.)));
    let split =
        long(&drawn(on(20.), at(20.), at(57.3))) + long(&drawn(on(57.3), at(57.3), at(110.)));
    assert!((whole - split).abs() < 0.2, "{whole} and {split} m");
}

/// A track on a street's pavement stands over it; a path does not stand up from the ground.
#[test]
fn a_track_on_a_pavement_shows_over_it() {
    let slabs = |z: f64| {
        let way = way("Amsterdam", "Netherlands", None);
        drawn(way, DVec2::new(10., z), DVec2::new(60., z))
            .into_iter()
            .filter(|p| matches!(p, Piece::Slab { colour: RED, .. }))
            .count()
    };
    assert!(slabs(7.) >= 25);
    // One mapped within the edge of a street guessed too wide is its track all the same.
    assert!(slabs(4.5) >= 25);
    assert_eq!(slabs(60.), 0);
}

/// Copenhagen's lanes go plain along the street and blue past a side street, on its side alone.
#[test]
fn a_lane_is_carried_past_a_side_street_in_its_colour() {
    let source = flat_source_at(0., 0., 10.);
    let copenhagen = country_style("Copenhagen", "Denmark", YearCe(2026.));
    let edge = laned(copenhagen, [Cycle::Lane; 2]);
    let arm = |dir: DVec2| street_detail::Arm {
        dir,
        half: 4.,
        inbound: true,
    };
    let blue = |far: Vec<street_detail::Arm>| {
        let ends = Some([Vec::new(), far]);
        paint(&pieces(&source, &edge, ends), BLUE)
    };
    let past = blue(vec![arm(DVec2::X), arm(DVec2::Y)]);
    assert_eq!(past.len(), 1);
    let (lo, hi) = past[0];
    assert!((lo.x - 76.).abs() < 0.1 && (hi.x - 80.).abs() < 0.1);
    assert!(lo.z > 40., "on the side street's side: {lo}");
    assert!(blue(vec![arm(DVec2::X)]).is_empty(), "no side street");
    assert!(
        blue(vec![arm(DVec2::Y), arm(-DVec2::Y)]).is_empty(),
        "no way on"
    );
}

/// A street 10 m wide and 60 m long, with these cycle lanes on its left and right.
fn laned(style: Style, cycle: [Cycle; 2]) -> Edge {
    let mut kerbs = street_detail::kerbs(10., Default::default(), true, style);
    kerbs.cycle = cycle;
    Edge {
        a: DVec2::new(20., 40.),
        b: DVec2::new(80., 40.),
        width: 10.,
        colour: ASPHALT,
        crossing: 0,
        path: false,
        stepped: false,
        clearance: Clearance::default(),
        kerbs: Some(kerbs),
        one_way: None,
        cycleway: None,
        footway: false,
        style,
    }
}

/// Where people ride along `edge`: how far across, whether toward greater x, and how high.
fn ridden(edge: &Edge) -> Vec<(f64, bool, Over)> {
    let source = flat_source_at(0., 0., 10.);
    let ends = edge.kerbs.map(|_| [Vec::new(), Vec::new()]);
    let lanes = laid(&source, edge, ends).rides;
    let of = |lane: &Lane| {
        let [a, b] = lane.ends;
        assert!((a.y - b.y).abs() < 1e-9 && (a.distance(b) - 60.).abs() < 1e-9);
        (a.y, b.x > a.x, lane.over)
    };
    lanes.iter().map(of).collect()
}

/// People keep to the side that traffic keeps to, and to the one way of a one-way street.
#[test]
fn people_ride_with_the_traffic() {
    let year = YearCe(2026.);
    let berlin = country_style("Berlin", "Germany", year);
    let london = country_style("London", "United Kingdom", year);
    let road = Over::Road(0.);
    let mut street = laned(berlin, [Cycle::Lane; 2]);
    let (left, right) = (35.75, 44.25);
    assert_eq!(ridden(&street), [(left, false, road), (right, true, road)]);
    street.one_way = Some(false);
    assert_eq!(ridden(&street), [(left, false, road), (right, false, road)]);
    let street = laned(london, [Cycle::SharedLane; 2]);
    assert_eq!(ridden(&street), [(36.2, true, road), (43.8, false, road)]);
    // A track is on the ground beside the road.
    let track = ridden(&laned(berlin, [Cycle::BusLane, Cycle::Track]));
    assert!(
        matches!(track[..], [(z, true, Over::Ground(m))] if z > 45.5 && m > ROAD_RISE),
        "{track:?}"
    );

    let (a, b) = (DVec2::new(20., 60.), DVec2::new(80., 60.));
    let mut path = path(way("Berlin", "Germany", None), a, b);
    assert_eq!(ridden(&path), [(60.75, true, road), (59.25, false, road)]);
    // Over a bridge too, but nobody is seen in a tunnel.
    path.crossing = 1;
    assert_eq!(ridden(&path).len(), 2);
    path.crossing = 3;
    assert!(ridden(&path).is_empty());
}

/// Where people ride by the kerbs of a street in `year`: how far across, and whether toward
/// greater x.
fn by_the_kerbs(edge: &Edge, year: i32) -> Vec<(f64, bool)> {
    let source = flat_source_in(0., 0., 10., CalendarYear(year));
    let ends = Some([Vec::new(), Vec::new()]);
    let rides = laid(&source, edge, ends).rides;
    let of = |lane: &Lane| (lane.ends[0].y, lane.ends[1].x > lane.ends[0].x);
    rides.iter().filter(|lane| lane.street).map(of).collect()
}

/// Where a street has no lane for them they ride by its kerbs, in the years that people did: with
/// the traffic, and not beside a cycleway or in an alley.
#[test]
fn people_ride_by_the_kerbs_of_other_streets() {
    let style = |city, country, year| country_style(city, country, YearCe(f64::from(year)));
    let none = [Cycle::None; 2];
    let both = [(35.75, false), (44.25, true)];
    for year in [1900, 1929, 1950, 2026] {
        let edge = laned(style("Amsterdam", "Netherlands", year), none);
        assert_eq!(by_the_kerbs(&edge, year), both, "{year}");
    }
    let amsterdam = style("Amsterdam", "Netherlands", 1857);
    assert_eq!(by_the_kerbs(&laned(amsterdam, none), 1857), []);
    let cairo = |year| by_the_kerbs(&laned(style("Cairo", "Egypt", year), none), year);
    assert_eq!([cairo(1900).len(), cairo(1929).len()], [0, 2]);
    let london = laned(style("London", "United Kingdom", 1929), none);
    assert_eq!(by_the_kerbs(&london, 1929), [(35.75, true), (44.25, false)]);

    let mut street = laned(style("Lagos", "Nigeria", 2026), none);
    street.one_way = Some(true);
    assert_eq!(by_the_kerbs(&street, 2026), [(44.25, true)]);
    street.one_way = None;
    street.kerbs = street.kerbs.map(|kerbs| street_detail::Kerbs {
        cycle: [Cycle::Lane, Cycle::None],
        ..kerbs
    });
    assert_eq!(by_the_kerbs(&street, 2026), [(44.25, true)]);
    street.kerbs = street.kerbs.map(|kerbs| street_detail::Kerbs {
        cycle_path: true,
        ..kerbs
    });
    assert_eq!(by_the_kerbs(&street, 2026), []);
    street = laned(style("Lagos", "Nigeria", 2026), none);
    street.width = 3.0;
    assert_eq!(by_the_kerbs(&street, 2026), []);
}

/// A track on a pavement comes down to the street that it crosses.
#[test]
fn people_ride_down_to_a_street_and_up_again() {
    let source = flat_source_at(0., 0., 10.);
    let one_way = way("Amsterdam", "Netherlands", Some(true));
    let edge = path(one_way, DVec2::new(50., 8.), DVec2::new(50., 60.));
    let lanes = laid(&source, &edge, None).rides;
    assert_eq!(lanes.len(), 1, "{lanes:?}");
    let mut survey = Survey::default();
    let mut streets = street();
    for (k, x) in [40., 57.].into_iter().enumerate() {
        streets.insert(2 + k as u64, DVec2::new(x, 0.), DVec2::new(x, 90.), 3.);
    }
    streets.insert(9, DVec2::new(0., 40.), DVec2::new(90., 40.), 4.);
    survey.streets = std::sync::Arc::new(streets);
    let network = (&CellMap::default(), &mouths::Mouths::default());
    let key = SettlementTileKey { ix: 0, iz: 0 };
    edge.draw(&source, key, &mut survey, network, None);
    let rises: Vec<Over> = survey.rides.iter().map(|lane| lane.over).collect();
    let [on, over] = [TRACK_RISE, CROSSING_RISE].map(Over::Road);
    assert_eq!(rises, [on, over, on]);
    for pair in survey.rides.windows(2) {
        assert_eq!(pair[0].ends[1], pair[1].ends[0]);
    }
}
