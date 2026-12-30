use super::*;
use crate::test_support::flat_source_at;
use timefly_core::deep_time::YearCe;
use timefly_core::settlement::city::street_detail::{Cycle, country_style};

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
    let edge = Edge {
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
    };
    pieces(&source, &edge, None)
}

fn pieces(
    source: &SettlementSource,
    edge: &Edge,
    ends: Option<[Vec<street_detail::Arm>; 2]>,
) -> Vec<Piece> {
    let mut survey = Survey::default();
    survey.streets = std::sync::Arc::new(street());
    let network = (&CellMap::default(), &mouths::Mouths::default());
    let key = SettlementTileKey { ix: 0, iz: 0 };
    edge.draw(source, key, &mut survey, network, ends);
    survey
        .chunks
        .values()
        .flat_map(|chunk| chunk.street.iter().cloned())
        .collect()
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
    let mut kerbs = street_detail::kerbs(
        10.,
        Default::default(),
        true,
        country_style("Copenhagen", "Denmark", YearCe(2026.)),
    );
    kerbs.cycle = [Cycle::Lane; 2];
    let edge = Edge {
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
    };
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
