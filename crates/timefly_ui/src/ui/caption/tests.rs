use std::time::Duration;

use bevy::time::TimeUpdateStrategy;
use timefly_core::culture::CAPTION_TOTAL_S;
use timefly_core::geo::{geo_to_render, latlon_to_geo};
use timefly_core::region::grid::RegionSpec;

use super::*;
use crate::ui::position::Place;

const ECUADOR_COAST: (f64, f64) = (-0.95, -80.72);
/// 850 CE and 750 CE, both cultural stops.
const CE_850: f64 = 1176.0;
const CE_750: f64 = 1276.0;
const FRAME_S: f64 = 0.1;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(CaptionUiPlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            FRAME_S,
        )));
    app.update();
    app
}

fn place_in_region((lat, lon): (f64, f64), era: f64) -> FlyPlace {
    FlyPlace(Some(Place {
        world: ShotWorld::Region,
        lat_deg: lat,
        lon_deg: lon,
        altitude_m: 300.0,
        heading_deg: 0.0,
        look_pitch_deg: 10.0,
        era_years: era,
    }))
}

/// The line's text and opacity when it shows.
fn line(app: &mut App) -> Option<(String, f32)> {
    let world = app.world_mut();
    let display = world
        .query_filtered::<&Node, With<CaptionLine>>()
        .single(world)
        .expect("the caption line")
        .display;
    let (text, color) = world
        .query_filtered::<(&Text, &TextColor), With<CaptionLineText>>()
        .single(world)
        .expect("the caption text");
    (display != Display::None).then(|| (text.0.clone(), color.0.alpha()))
}

/// Each frame's line over `seconds`.
fn frames(app: &mut App, seconds: f64) -> Vec<Option<(String, f32)>> {
    (0..(seconds / FRAME_S).round() as usize)
        .map(|_| {
            app.update();
            line(app)
        })
        .collect()
}

/// The texts in the order they appeared (each run of frames counts once).
fn appearances(frames: &[Option<(String, f32)>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut last: Option<&str> = None;
    for f in frames {
        let now = f.as_ref().map(|(t, _)| t.as_str());
        if let Some(t) = now
            && last != Some(t)
        {
            out.push(t.to_string());
        }
        last = now;
    }
    out
}

fn entered() -> RegionEntered {
    let (lat, lon) = ECUADOR_COAST;
    RegionEntered {
        spec: RegionSpec::new(geo_to_render(latlon_to_geo(lat, lon)), YearsBp(CE_850), 1),
        fallback: false,
    }
}

#[test]
fn entering_a_region_at_850_ce_on_the_ecuador_coast_shows_the_mantenos_once() {
    let mut app = app();
    app.insert_resource(place_in_region(ECUADOR_COAST, CE_850));
    app.world_mut().write_message(entered());
    let seen = appearances(&frames(&mut app, 30.0));
    let mantenos: Vec<&String> = seen.iter().filter(|t| t.contains("Manteños")).collect();
    assert_eq!(
        mantenos,
        vec!["Manteños Guancavilcas · Ecuadorian Coast · began 850 CE"],
        "{seen:?}"
    );

    let mut before = self::app();
    before.insert_resource(place_in_region(ECUADOR_COAST, CE_750));
    let seen = appearances(&frames(&mut before, 30.0));
    assert!(seen.iter().all(|t| !t.contains("Manteños")), "{seen:?}");
}

#[test]
fn geographic_line_yields_to_chronology_then_clears_in_a_gap() {
    use crate::globe::political::FlightCaption;

    let mut app = app();
    app.insert_resource(place_in_region(ECUADOR_COAST, CE_850));
    app.insert_resource(FlightCaption {
        jurisdictions: "Survey jurisdiction".to_string(),
        ..default()
    });
    app.world_mut().write_message(entered());
    let seen = appearances(&frames(&mut app, 30.0));
    assert!(seen.iter().any(|line| line.contains("Manteños")));
    assert_eq!(seen.last().map(String::as_str), Some("Survey jurisdiction"));

    app.insert_resource(FlightCaption::default());
    app.update();
    assert_eq!(line(&mut app), None);
}

/// The earlier occupiers' lines under the geographic line, when they show.
fn history(app: &mut App) -> Option<String> {
    let world = app.world_mut();
    let (node, text) = world
        .query_filtered::<(&Node, &Text), With<CaptionHistoryText>>()
        .single(world)
        .expect("the history text");
    (node.display != Display::None).then(|| text.0.clone())
}

#[test]
fn earlier_occupiers_take_a_line_each_under_the_geographic_line() {
    use crate::globe::political::FlightCaption;

    let mut app = app();
    // 1929 CE, before any chronology caption at the coast is due.
    app.insert_resource(place_in_region(ECUADOR_COAST, 97.0));
    app.insert_resource(FlightCaption {
        jurisdictions: "Menorca · Spanish occupation since 1782".to_string(),
        history: vec!["British since 1708".into(), "French since 1756".into()],
        ..default()
    });
    let seen = frames(&mut app, 30.0);
    assert_eq!(
        seen.last().cloned().flatten().map(|(t, _)| t).as_deref(),
        Some("Menorca · Spanish occupation since 1782")
    );
    assert_eq!(
        history(&mut app).as_deref(),
        Some("British since 1708\nFrench since 1756")
    );

    app.insert_resource(FlightCaption {
        jurisdictions: "Spain".to_string(),
        ..default()
    });
    app.update();
    assert_eq!(history(&mut app), None);
}

/// Owner, 2026-12-25: the town and country leave the box with the latitude and longitude for this
/// line, which shows from high up too.
#[test]
fn the_line_opens_with_the_town_and_shows_on_the_globe() {
    use crate::globe::political::FlightCaption;

    let mut app = app();
    let mut place = place_in_region(ECUADOR_COAST, 0.0);
    place.0.as_mut().unwrap().world = ShotWorld::Globe;
    app.insert_resource(place);
    app.insert_resource(FlightCaption {
        place: Some("Suzhou".to_string()),
        jurisdictions: "Jiangsu · China".to_string(),
        history: Vec::new(),
    });
    let seen = frames(&mut app, 1.0);
    let last = seen.last().cloned().flatten().map(|(text, _)| text);
    assert_eq!(last.as_deref(), Some("Suzhou · Jiangsu · China"));

    assert_eq!(
        place_names(None, Some("Berlin"), "Berlin · Germany"),
        ["Berlin", "Germany"]
    );
    assert_eq!(place_names(None, Some("Ur"), ""), ["Ur"]);
    assert_eq!(place_names(None, None, "Bolivia"), ["Bolivia"]);
    assert!(place_names(None, None, "").is_empty());
    assert_eq!(
        place_names(Some("Colosseum"), Some("Rome"), "Lazio · Italy"),
        ["Colosseum", "Rome", "Lazio", "Italy"]
    );
}

/// Owner, 2026-12-25: a landmark's name stays up for as long as the fly is near it.
#[test]
fn a_landmark_is_named_while_the_fly_is_near_it() {
    let names = |app: &App| app.world().resource::<PlaceNames>().0.clone();
    let mut app = app();
    let giza = (29.9792, 31.1342);
    app.insert_resource(place_in_region(giza, 0.0));
    frames(&mut app, 60.0);
    assert_eq!(names(&app), ["Great Pyramid of Khufu"]);
    // From high up, and away from it.
    let mut high = place_in_region(giza, 0.0);
    high.0.as_mut().unwrap().world = ShotWorld::Globe;
    app.insert_resource(high);
    frames(&mut app, 1.0);
    assert!(names(&app).is_empty());
    app.insert_resource(place_in_region((giza.0 - 1.0, giza.1), 0.0));
    frames(&mut app, 1.0);
    assert!(names(&app).is_empty(), "{:?}", names(&app));
}

#[test]
fn a_hop_cancels_a_caption_in_flight() {
    let mut app = app();
    app.insert_resource(place_in_region(ECUADOR_COAST, CE_850));
    frames(&mut app, 2.0);
    assert!(line(&mut app).is_some(), "showing before the hop");
    app.world_mut().write_message(entered());
    app.update();
    assert_eq!(line(&mut app), None);
}

#[test]
fn the_caption_fades_in_holds_and_fades_out() {
    let mut app = app();
    app.insert_resource(place_in_region(ECUADOR_COAST, CE_850));
    let seen = frames(&mut app, 10.0);
    let first = seen.iter().position(Option::is_some).expect("a caption");
    let alpha_at = |s: f64| {
        seen[first + (s / FRAME_S).round() as usize]
            .as_ref()
            .map(|(_, a)| *a)
    };
    let close = |a: Option<f32>, want: f32| a.is_some_and(|a| (a - want).abs() < 0.05);
    assert!(
        close(alpha_at(0.5), CAPTION_OPACITY * 0.5),
        "{:?}",
        alpha_at(0.5)
    );
    assert!(close(alpha_at(3.0), CAPTION_OPACITY), "{:?}", alpha_at(3.0));
    assert!(
        close(alpha_at(6.75), CAPTION_OPACITY * 0.5),
        "{:?}",
        alpha_at(6.75)
    );
    assert_eq!(alpha_at(CAPTION_TOTAL_S + 0.2), None);
}

#[test]
fn captions_wait_while_the_cloud_is_up() {
    let mut app = app();
    app.insert_resource(NavigationNotices {
        clouded: true,
        ..default()
    });
    app.insert_resource(place_in_region(ECUADOR_COAST, CE_850));
    assert!(frames(&mut app, 3.0).iter().all(Option::is_none));
    app.world_mut().resource_mut::<NavigationNotices>().clouded = false;
    assert!(frames(&mut app, 1.0).iter().any(Option::is_some));
}

#[test]
fn the_alpha_follows_the_d5_timings() {
    assert_eq!(caption_alpha(0.0), 0.0);
    assert!((caption_alpha(CAPTION_FADE_IN_S) - CAPTION_OPACITY).abs() < 1e-6);
    assert!((caption_alpha(CAPTION_FADE_IN_S + CAPTION_HOLD_S) - CAPTION_OPACITY).abs() < 1e-6);
    assert_eq!(caption_alpha(CAPTION_TOTAL_S), 0.0);
    assert_eq!(caption_alpha(CAPTION_TOTAL_S + 5.0), 0.0);
}

#[test]
fn eruption_caption_clears_wrapped_controls() {
    let below = 500. - 122. - 54.;
    let top = caption_top(500., below, 28.);
    assert!(top + 28. + 8. <= below);
    assert_eq!(caption_top(1080., 1080. - 122. - 24., 28.), 756.);
    assert!(caption_top(500., below, 54.) < top);
}

#[test]
fn a_quiet_place_is_asked_a_few_times_a_second_and_a_new_one_at_once() {
    let here = |stay| (CE_850.to_bits(), stay, false, ShotWorld::Region);
    let mut captions = Captions::default();
    let mut looks = |now, now_s| captions.looks(now, now_s);
    assert!(looks(here(0), 10.0));
    assert!(!looks(here(0), 10.1));
    assert!(looks(here(1), 10.1));
    assert!(!looks(here(1), 10.3));
    assert!(looks(here(1), 10.4));
    // A load clock that started again.
    assert!(looks(here(1), 0.0));
    // One that shows is seen through frame by frame.
    captions.showing = Some(("Mantenos".into(), 0.0));
    assert!(captions.looks(here(1), 0.1));
}

#[test]
fn metro_hides_surface_landmarks_and_chronology_but_keeps_city_names() {
    use crate::application::flight::FlyState;
    use crate::application::view::Underground;
    use crate::globe::political::FlightCaption;
    use bevy::math::DVec3;
    use timefly_core::flight::underground::{Cavity, Room};

    let room = Room {
        ends: [DVec3::new(-10.0, -12.0, 0.0), DVec3::new(10.0, -12.0, 0.0)],
        half_width_m: 5.0,
        height_m: 4.0,
    };
    let names = |app: &App| app.world().resource::<PlaceNames>().0.clone();
    let mut app = app();
    let giza = (29.9792, 31.1342);
    app.insert_resource(place_in_region(giza, 0.0));
    app.insert_resource(FlightCaption {
        place: Some("Giza".into()),
        jurisdictions: "Egypt".into(),
        history: Vec::new(),
    });
    app.insert_resource(FlyState {
        pos_m: DVec3::new(0.0, -10.0, 0.0),
        ..default()
    });
    frames(&mut app, 2.0);
    assert!(names(&app).iter().any(|n| n == "Great Pyramid of Khufu"));

    // Inside a metro station: surface landmark is hidden, city/jurisdiction stays.
    app.insert_resource(Underground {
        stations: Cavity(vec![room]),
        ..default()
    });
    frames(&mut app, 1.0);
    assert!(!names(&app).iter().any(|n| n == "Great Pyramid of Khufu"));
    assert_eq!(names(&app), ["Giza", "Egypt"]);

    // Inside a dark subway tunnel: same.
    app.insert_resource(Underground {
        dark: true,
        ..default()
    });
    frames(&mut app, 1.0);
    assert!(!names(&app).iter().any(|n| n == "Great Pyramid of Khufu"));
    assert_eq!(names(&app), ["Giza", "Egypt"]);

    // Inside a landmark's mine: landmark name still shows.
    app.insert_resource(Underground {
        mines: Cavity(vec![room]),
        ..default()
    });
    frames(&mut app, 1.0);
    assert!(names(&app).iter().any(|n| n == "Great Pyramid of Khufu"));
}
