//! D5's caption rules (Task 6), on the shipped chronology, regions and stops.

use proptest::prelude::*;

use super::*;
use crate::deep_time::{CalendarYear, StopCatalog, YearCe, YearsBp};
use crate::geo::{GeoDir, latlon_to_geo};

fn chron() -> &'static Chronology {
    Chronology::shipped()
}

fn regions() -> &'static Regions {
    Regions::shipped()
}

fn ce(n: f64) -> YearsBp {
    YearsBp(2026.0 - n)
}

fn bce(n: f64) -> YearsBp {
    YearsBp(2026.0 + n - 1.0)
}

fn entry(id: &str) -> EntryId {
    chron().find(id).unwrap_or_else(|| panic!("no entry {id}"))
}

const ECUADOR_COAST: (f64, f64) = (-0.95, -80.72);
const MOHENJO_DARO: (f64, f64) = (27.33, 68.14);
const URUK: (f64, f64) = (31.32, 45.64);
const LIMA: (f64, f64) = (-12.05, -77.04);
const LAKE_MUNGO: (f64, f64) = (-33.73, 143.07);
const JERUSALEM: (f64, f64) = (31.78, 35.22);
const SOUTH_ATLANTIC: (f64, f64) = (-45.0, -20.0);

/// A fly below which captions are asked, frame by frame.
struct Fly {
    geo: GeoDir,
    age: YearsBp,
    stay: u32,
    in_region: bool,
    busy: bool,
    now: f64,
    state: CaptionState,
    wall: Option<crate::landmarks::lines::Sections>,
    canals: Option<crate::landmarks::canals::Courses>,
}

impl Fly {
    fn new((lat, lon): (f64, f64), age: YearsBp, in_region: bool) -> Fly {
        Fly {
            geo: latlon_to_geo(lat, lon),
            age,
            stay: 0,
            in_region,
            busy: false,
            now: 0.0,
            state: CaptionState::new(age, 0),
            wall: None,
            canals: None,
        }
    }

    /// One step `dt` seconds after the last.
    fn step(&mut self, dt: f64) -> CaptionChange {
        self.now += dt;
        let input = CaptionInput {
            chron: chron(),
            regions: regions(),
            stops: StopCatalog::shipped(),
            geo: self.geo,
            age: self.age,
            stay: self.stay,
            in_region: self.in_region,
            centred_line_busy: self.busy,
            now_s: self.now,
            wall: self.wall.as_ref(),
            canals: self.canals.as_ref(),
        };
        let (change, state) = caption_step(&input, &self.state);
        self.state = state;
        change
    }

    /// The captions shown over `seconds`, stepping a tenth of a second at a time.
    fn shows_over(&mut self, seconds: f64) -> Vec<Caption> {
        let mut out = Vec::new();
        let steps = (seconds / 0.1).round() as usize;
        for _ in 0..steps {
            if let CaptionChange::Show(c) = self.step(0.1) {
                out.push(c);
            }
        }
        out
    }

    fn texts_over(&mut self, seconds: f64) -> Vec<String> {
        self.shows_over(seconds)
            .into_iter()
            .map(|c| c.text)
            .collect()
    }
}

#[test]
fn early_london_shows_the_local_history_on_arrival() {
    for (year, place) in [
        (26, "Iron Age Britain"),
        (250, "Londinium"),
        (520, "Post-Roman Britain"),
        (750, "Lundenwic"),
        (940, "Lundenburh"),
    ] {
        let texts = Fly::new((51.51, -0.10), ce(year as f64), true).texts_over(22.0);
        assert!(texts[0].starts_with(place), "{year}: {texts:?}");
        assert!(
            !texts.iter().any(|s| s.starts_with("Roman Empire · ")),
            "{year}: {texts:?}"
        );
    }
}

#[test]
fn dated_local_arrivals_end_at_the_harbour_city_and_fort() {
    for (centre, neighbour, year, local, regional) in [
        (
            (22.304389, 114.17),
            (22.55, 114.12),
            1929.,
            "British Hong Kong",
            "Republic of China",
        ),
        (
            (-26.174482, 28.04115),
            (-26.31, 28.01),
            1929.,
            "Johannesburg",
            "Sotho-Tswana communities",
        ),
        (
            (17.37579, 78.402),
            (15.335, 76.46),
            1526.,
            "Qutb Shahi",
            "Vijayanagara",
        ),
    ] {
        let texts = Fly::new(centre, ce(year), true).texts_over(20.0);
        assert!(texts[0].starts_with(local), "{texts:?}");
        assert!(!texts.iter().any(|s| s.contains(regional)), "{texts:?}");
        let outside = Fly::new(neighbour, ce(year), true).texts_over(20.0);
        assert!(outside.iter().any(|s| s.contains(regional)), "{outside:?}");
    }
    for (centre, local, regional) in [
        ((-6.131071, 106.80861), "Kingdom of Sunda", "Majapahit"),
        ((23.6997444, 90.4094444), "Bengal Sultanate", "Mughals"),
    ] {
        let texts = Fly::new(centre, ce(1526.), true).texts_over(20.);
        assert!(texts[0].starts_with(local), "{texts:?}");
        assert!(!texts.iter().any(|s| s.contains(regional)), "{texts:?}");
    }
    let cove = Fly::new((-33.8658, 151.2117), ce(1776.), true).texts_over(15.);
    assert!(cove[0].contains("Warrane"), "{cove:?}");
    for (place, year) in [((22.304389, 114.17), 1776.), ((17.37579, 78.402), 1026.)] {
        let texts = Fly::new(place, ce(year), true).shows_over(15.0);
        assert!(
            !texts.iter().any(|c| matches!(c.subject, Subject::Place(_))),
            "{texts:?}"
        );
    }
}

#[test]
fn crossing_850_ce_in_the_andes_shows_the_mantenos() {
    let mantenos = entry("andes-mantenos-guancavilcas-ce850");
    let mut fly = Fly::new(ECUADOR_COAST, ce(849.0), false);
    assert_eq!(
        fly.step(0.1),
        CaptionChange::None,
        "nothing before the date"
    );
    fly.age = ce(851.0);
    match fly.step(0.1) {
        CaptionChange::Show(c) => {
            assert_eq!(c.entry().expect("an entry"), mantenos);
            assert_eq!(
                c.text,
                "Manteños Guancavilcas · Ecuadorian Coast · began 850 CE"
            );
        }
        other => panic!("{other:?}"),
    }

    // A long jump crosses only what is younger than the next older stop: older dates are
    // history by then (the 4 Dec bench shots showed Gupta and Yayoi at the present).
    let mut far = Fly::new(ECUADOR_COAST, ce(750.0), false);
    far.step(0.1);
    far.age = ce(1000.0);
    let since = StopCatalog::shipped().next(ce(1000.0));
    for c in far.shows_over(20.0) {
        assert!(
            chron().get(c.entry().expect("an entry")).game_age.0 < since.0,
            "{c:?}"
        );
    }
    let mut to_now = Fly::new(ECUADOR_COAST, ce(750.0), false);
    to_now.step(0.1);
    to_now.age = YearsBp(0.0);
    assert!(to_now.shows_over(20.0).is_empty());

    // Arriving at 1000 CE from the younger side crosses nothing.
    let mut back = Fly::new(ECUADOR_COAST, YearsBp(0.0), false);
    back.step(0.1);
    back.age = ce(1000.0);
    assert!(back.shows_over(20.0).is_empty());
}

#[test]
fn going_back_across_it_cancels() {
    let mut fly = Fly::new(ECUADOR_COAST, ce(849.0), false);
    fly.step(0.1);
    fly.age = ce(851.0);
    assert!(matches!(fly.step(0.1), CaptionChange::Show(_)));
    fly.step(2.0);
    fly.age = ce(849.0);
    assert_eq!(fly.step(0.1), CaptionChange::Cancel);
    assert!(fly.shows_over(20.0).is_empty());
}

#[test]
fn arrival_names_the_culture_and_its_age() {
    let mut fly = Fly::new(MOHENJO_DARO, bce(2260.0), true);
    let texts = fly.texts_over(10.0);
    assert_eq!(
        texts.first().map(String::as_str),
        Some("Harappan civilization · Indus Valley · for 350 years, since 2610 BCE")
    );
    // At Harappa's own stop it simply began.
    let mut at_start = Fly::new(MOHENJO_DARO, bce(2610.0), true);
    assert_eq!(
        at_start.texts_over(1.0),
        vec!["Harappan civilization · Indus Valley · began 2610 BCE".to_string()]
    );
    // On the globe there is no arrival caption.
    let mut globe = Fly::new(MOHENJO_DARO, bce(2260.0), false);
    assert!(globe.shows_over(10.0).is_empty());
}

#[test]
fn palestine_arrivals_use_local_periods_and_keep_ancient_kingdoms_distinct() {
    for (place, age, expected) in [
        (JERUSALEM, bce(9060.), "Neolithic · Southern Levant"),
        (
            (31.5017, 34.4668),
            bce(850.),
            "Philistines · Southern coastal plain",
        ),
        (JERUSALEM, bce(850.), "Kingdom of Judah · Jerusalem"),
        ((32.28, 35.19), bce(850.), "Kingdom of Israel · Samaria"),
        (JERUSALEM, bce(230.), "Hellenistic period · Palestine"),
        (JERUSALEM, ce(250.), "Roman period · Palestine"),
        (JERUSALEM, ce(520.), "Byzantine period · Palestine"),
        (JERUSALEM, ce(750.), "Early Islamic period · Palestine"),
        (JERUSALEM, ce(1929.), "British rule · Palestine"),
        (JERUSALEM, ce(2026.), "Modern era · Occupied Palestine"),
        (
            (31.904, 35.204),
            ce(1991.),
            "Palestinian communities · West Bank",
        ),
        (
            (31.778, 35.234),
            ce(2026.),
            "Palestinian communities · East Jerusalem",
        ),
    ] {
        let lines = Fly::new(place, age, true).texts_over(1.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{place:?} at {age:?}"
        );
    }
}

#[test]
fn palestine_has_an_arrival_at_each_stop_since_the_natufians() {
    for place in [
        JERUSALEM,
        (31.778, 35.234),
        (31.5017, 34.4668),
        (31.904, 35.204),
    ] {
        for stop in StopCatalog::shipped()
            .stops()
            .iter()
            .filter(|s| s.age.0 <= bce(12000.).0)
        {
            let captions = Fly::new(place, stop.age, true).shows_over(9.);
            assert!(
                captions.iter().any(|c| c.wording == Wording::Arrival),
                "{place:?} at {:?}: {captions:?}",
                stop.age
            );
        }
    }
}

#[test]
fn arrival_lists_what_happened_since_the_next_older_stop() {
    // 420 BCE; the next older stop is 630 BCE.
    let mut fly = Fly::new(JERUSALEM, bce(420.0), true);
    let shows = fly.shows_over(60.0);
    let ago: Vec<&Caption> = shows.iter().filter(|c| c.wording == Wording::Ago).collect();
    assert!(
        shows.first().is_some_and(|c| c.wording == Wording::Arrival),
        "{shows:?}"
    );
    assert_eq!(shows[0].text, "Persian period · Southern Levant");
    let ages: Vec<f64> = ago
        .iter()
        .map(|c| chron().get(c.entry().expect("an entry")).game_age.0)
        .collect();
    assert!(
        ages.windows(2).all(|w| w[0] >= w[1]),
        "oldest first: {ages:?}"
    );
    let levant: Vec<&str> = ago
        .iter()
        .filter(|c| chron().get(c.entry().expect("an entry")).polygon == "levant")
        .map(|c| c.text.as_str())
        .collect();
    assert_eq!(
        levant,
        vec![
            "Babylonians arrive · Levant · 177 years earlier, 597 BCE",
            "Persians arrive · Levant · 119 years earlier, 539 BCE",
        ]
    );
    for c in &ago {
        let age = chron().get(c.entry().expect("an entry")).game_age.0;
        assert!(age < bce(630.0).0 && age >= bce(420.0).0, "{c:?}");
    }

    // One at a time: each starts only once the last has faded out.
    let mut timed = Fly::new(JERUSALEM, bce(420.0), true);
    let mut starts = Vec::new();
    for _ in 0..600 {
        if let CaptionChange::Show(_) = timed.step(0.1) {
            starts.push(timed.now);
        }
    }
    assert!(
        starts
            .windows(2)
            .all(|w| w[1] - w[0] >= CAPTION_TOTAL_S - 1e-9),
        "{starts:?}"
    );

    // At the 2976 BCE snapshot near Mohenjo-daro: the culture, and not the wheel 25 years
    // before (inventions don't caption).
    let mut india = Fly::new(MOHENJO_DARO, YearsBp(5000.0), true);
    let texts = india.texts_over(20.0);
    assert_eq!(
        texts,
        vec!["Hakra Wares · Indus Valley · for 825 years, since 3800 BCE".to_string()]
    );
    // At Harappa's start (4,635 years ago, the next older stop 5,000): Kot Diji began and ended
    // in between, so it stays out of the list (owner, 2026-12-04).
    let mut kot_diji = Fly::new(MOHENJO_DARO, bce(2610.0), true);
    let texts = kot_diji.texts_over(20.0);
    assert_eq!(
        texts,
        vec!["Harappan civilization · Indus Valley · began 2610 BCE".to_string()]
    );
}

/// Every caption shown at `(lat, lon)` over a minute, arriving at `age` from `from`.
fn shown_after_jump(
    (lat, lon): (f64, f64),
    from: YearsBp,
    age: YearsBp,
    in_region: bool,
) -> Vec<String> {
    let mut fly = Fly::new((lat, lon), from, in_region);
    fly.step(0.1);
    fly.age = age;
    fly.stay += 1;
    fly.texts_over(60.0)
}

#[test]
fn a_long_jump_forward_shows_only_what_fits_the_age() {
    // The 4 Dec bench shots, each arriving from the bench's stop before.
    const PUNJAB: (f64, f64) = (32.49, 74.49);
    const JAPAN_ALPS: (f64, f64) = (35.45, 138.41);
    const MONTANA: (f64, f64) = (48.5, -113.5);
    let none: Vec<String> = Vec::new();
    // Present over the Punjab (from 4,285 years ago): no Gupta, Maurya or Harappans.
    assert_eq!(
        shown_after_jump(PUNJAB, YearsBp(4285.0), YearsBp(0.0), true),
        none
    );
    // Present over Japan (from 21 ka): no Yayoi, Kofun or Korean kingdoms.
    assert_eq!(
        shown_after_jump(JAPAN_ALPS, YearsBp(21_000.0), YearsBp(0.0), true),
        none
    );
    // Present on the globe over Montana: no farming from 1800 BCE.
    assert_eq!(
        shown_after_jump(MONTANA, YearsBp(21_000.0), YearsBp(0.0), false),
        none
    );
    // Mature Harappan at Mohenjo-daro (from 21 ka): the Harappans, under their own name and
    // place, then Kot Diji's dates; no Hakra Wares and no copper.
    let texts = shown_after_jump(MOHENJO_DARO, YearsBp(21_000.0), YearsBp(4285.0), true);
    assert_eq!(
        texts.first().map(String::as_str),
        Some("Harappan civilization · Indus Valley · for 350 years, since 2610 BCE"),
        "{texts:?}"
    );
    for t in &texts {
        assert!(
            !t.contains("Hakra") && !t.contains("India") && !t.contains("Copper"),
            "{texts:?}"
        );
    }
}

#[test]
fn korea_and_japan_caption_apart() {
    const SEOUL: (f64, f64) = (37.57, 126.98);
    const NARA: (f64, f64) = (34.69, 135.80);
    let at = |place, age| shown_after_jump(place, age, age, true);
    // A stop while Kofun Japan (250 to 538 CE) and the Three Kingdoms (to 668 CE) both last.
    let stop = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .find(|a| a.0 > ce(538.0).0 && a.0 < ce(250.0).0)
        .expect("a stop between 250 and 538 CE");
    let korea = at(SEOUL, stop);
    assert!(
        korea
            .first()
            .is_some_and(|t| t.starts_with("Three Kingdoms of Korea · Korea · ")),
        "{korea:?}"
    );
    let japan = at(NARA, stop);
    assert!(
        japan
            .first()
            .is_some_and(|t| t.starts_with("Kofun · Japan · ")),
        "{japan:?}"
    );
    assert!(japan.iter().all(|t| !t.contains("Korea")), "{japan:?}");
}

#[test]
fn inventions_and_events_never_caption() {
    // Scrub across copper in Anatolia and the Great Pyramid in Egypt, and sit at a stop.
    for (place, before, after) in [
        ((38.0, 32.5), bce(7571.0), bce(7569.0)),
        ((29.98, 31.13), bce(2561.0), bce(2559.0)),
    ] {
        let mut fly = Fly::new(place, before, false);
        fly.step(0.1);
        fly.age = after;
        for id in fly.shows_over(30.0).iter().filter_map(Caption::entry) {
            assert!(chron().get(id).is_captioned(), "{:?}", chron().get(id));
        }
    }
    let mut at_stop = Fly::new(LAKE_MUNGO, YearsBp(21_000.0), true);
    for id in at_stop.shows_over(60.0).iter().filter_map(Caption::entry) {
        let kind = chron().get(id).kind;
        assert!(
            kind != EntryKind::Technology && kind != EntryKind::Event,
            "{:?}",
            chron().get(id)
        );
    }
}

#[test]
fn deep_prehistory_captions_at_the_snapshots() {
    // The epoch, then the culture.
    let mut fly = Fly::new(LAKE_MUNGO, YearsBp(21_000.0), true);
    let texts = fly.texts_over(30.0);
    assert_eq!(
        texts.iter().take(2).map(String::as_str).collect::<Vec<_>>(),
        [
            "Late Pleistocene · Quaternary period · 129,000 to 11,700 years ago",
            "First Australians · Australia · for about 29,000 years, since 48,000 BCE",
        ]
    );
}

#[test]
fn deep_time_names_the_epoch_once_per_stay() {
    // On the globe over open sea at 66 Ma: the epoch alone, once.
    let mut fly = Fly::new(SOUTH_ATLANTIC, YearsBp(66.0e6), false);
    let shows = fly.shows_over(30.0);
    assert_eq!(
        shows.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(),
        ["Late Cretaceous · Mesozoic era · 100.5 to 66 million years ago"]
    );
    assert_eq!(shows[0].wording, Wording::Epoch);
    // A step to 200 Ma names the new epoch; a dive (a new stay) names it again.
    fly.age = YearsBp(200.0e6);
    let texts = fly.texts_over(10.0);
    assert_eq!(
        texts,
        ["Early Jurassic · Mesozoic era · 201.4 to 174.7 million years ago"]
    );
    fly.stay += 1;
    fly.in_region = true;
    assert_eq!(fly.texts_over(10.0), texts);
}

#[test]
fn history_has_no_epoch_caption() {
    for age in [0.0, 500.0, 5_000.0, 10_000.0] {
        let mut fly = Fly::new(SOUTH_ATLANTIC, YearsBp(age), true);
        assert!(fly.shows_over(10.0).is_empty(), "at {age}");
    }
}

#[test]
fn one_caption_at_a_time_by_priority() {
    // Sumer, Caral and Yamnaya share 3300 BCE: only the polygon holding the point shows.
    for (place, want) in [
        (URUK, "mesopotamia-sumer-bce3300"),
        ((-10.89, -77.52), "andes-caral-bce3300"),
    ] {
        let mut fly = Fly::new(place, bce(3310.0), false);
        fly.step(0.1);
        fly.age = bce(3300.0);
        let first = fly.shows_over(CAPTION_TOTAL_S - 0.5);
        assert_eq!(
            first
                .iter()
                .map(|c| c.entry().expect("an entry"))
                .collect::<Vec<_>>(),
            vec![entry(want)]
        );
    }
}

#[test]
fn no_repeat_within_a_stay() {
    let mut fly = Fly::new(ECUADOR_COAST, ce(851.0), false);
    let shows = fly.shows_over(60.0);
    assert_eq!(shows.len(), 1, "{shows:?}");
}

#[test]
fn a_hop_or_age_change_starts_a_new_stay() {
    let mut fly = Fly::new(ECUADOR_COAST, ce(851.0), false);
    assert_eq!(fly.shows_over(10.0).len(), 1);
    fly.stay += 1;
    assert_eq!(fly.shows_over(10.0).len(), 1, "a hop");
    fly.age = ce(852.0);
    assert_eq!(fly.shows_over(10.0).len(), 1, "an age change");
    // A hop with a caption in flight cancels it.
    fly.stay += 1;
    assert!(matches!(fly.step(0.1), CaptionChange::Show(_)));
    fly.step(1.0);
    fly.stay += 1;
    assert_eq!(fly.step(0.1), CaptionChange::Cancel);
}

#[test]
fn waits_while_the_centred_line_shows() {
    let mut fly = Fly::new(ECUADOR_COAST, ce(851.0), false);
    fly.busy = true;
    assert!(fly.shows_over(5.0).is_empty());
    fly.busy = false;
    assert!(matches!(fly.step(0.1), CaptionChange::Show(_)));
    // In flight when the line returns: taken down, and shown again after.
    fly.step(1.0);
    fly.busy = true;
    assert_eq!(fly.step(0.1), CaptionChange::Cancel);
    assert!(fly.shows_over(2.0).is_empty());
    fly.busy = false;
    assert_eq!(fly.shows_over(1.0).len(), 1);
}

#[test]
fn a_place_outside_every_polygon_shows_only_the_epoch() {
    for stop in StopCatalog::shipped().stops() {
        for in_region in [false, true] {
            let mut fly = Fly::new(SOUTH_ATLANTIC, stop.age, in_region);
            let shows = fly.shows_over(30.0);
            assert!(
                shows.iter().all(|c| c.entry().is_none()),
                "at {:?}: {shows:?}",
                stop.age
            );
        }
    }
}

#[test]
fn counts_round_to_two_figures_past_a_thousand() {
    use super::captions::years_count_text;
    assert_eq!(years_count_text(1.0), "1 year");
    assert_eq!(years_count_text(350.0), "350 years");
    assert_eq!(years_count_text(1_000.0), "1,000 years");
    assert_eq!(years_count_text(1_234.0), "about 1,200 years");
    assert_eq!(years_count_text(219_600.0), "about 220,000 years");
}

/// Ages to try: the stops up to 100 ka and a few between.
fn ages() -> Vec<YearsBp> {
    let mut v: Vec<YearsBp> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .filter(|a| a.0 <= 100_000.0)
        .collect();
    v.extend([1175.0, 1177.0, 4300.0, 5324.0, 5326.0, 42_000.0].map(YearsBp));
    v
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(crate::testkit::proptest_cases(64)))]

    #[test]
    fn no_caption_before_its_date(
        pick in 0usize..282,
        jitter_lat in -3.0f64..3.0,
        jitter_lon in -3.0f64..3.0,
        from in 0usize..40,
        to in 0usize..40,
        in_region in any::<bool>(),
    ) {
        // A point near a city whose region holds entries, moved a little.
        let cities = [ECUADOR_COAST, MOHENJO_DARO, URUK, LIMA, LAKE_MUNGO, JERUSALEM];
        let (lat, lon) = cities[pick % cities.len()];
        let ages = ages();
        let (from, to) = (ages[from % ages.len()], ages[to % ages.len()]);
        let mut fly = Fly::new((lat + jitter_lat, lon + jitter_lon), from, in_region);
        for id in fly.shows_over(8.0).iter().filter_map(Caption::entry) {
            prop_assert!(chron().get(id).game_age.0 >= from.0 - 0.5, "{id:?} at {from:?}");
        }
        fly.age = to;
        for id in fly.shows_over(16.0).iter().filter_map(Caption::entry) {
            prop_assert!(chron().get(id).game_age.0 >= to.0 - 0.5, "{id:?} at {to:?}");
        }
    }
}

#[test]
fn volcano_caption_is_local_once_and_only_after_the_eruption() {
    let lines = |place, age, region| {
        Fly::new(place, YearsBp(age), region)
            .texts_over(35.)
            .into_iter()
            .filter(|s| s.contains("Parícutin"))
            .count()
    };
    let cone = (19.49306, -102.25139);
    // The 1943 eruption falls between the 1929 and 1950 stops.
    assert_eq!(lines(cone, 97., true), 0);
    assert_eq!(lines(cone, 76., true), 1);
    assert_eq!(lines(cone, 35., true), 0);
    assert_eq!(lines(cone, 0., true), 0);
    assert_eq!(lines(cone, 76., false), 0);
    assert_eq!(lines((19.6, -102.25), 76., true), 0);
}

const KHUFU: (f64, f64) = (29.97917, 31.13417);
const SPHINX: (f64, f64) = (29.97526, 31.13758);

fn landmark_lines(place: (f64, f64), age: YearsBp, in_region: bool) -> Vec<String> {
    Fly::new(place, age, in_region)
        .shows_over(60.0)
        .into_iter()
        .filter(|c| matches!(c.subject, Subject::Landmark(..)))
        .map(|c| c.text)
        .collect()
}

#[test]
fn landmark_caption_wording() {
    // Ruling L3: the name and the stage shown.
    let today = landmark_lines(KHUFU, YearsBp(0.0), true);
    assert_eq!(
        today.first().map(String::as_str),
        Some("Great Pyramid of Khufu · built around 2560 BCE")
    );
    // Khafre's pad is within its own radius of Khufu's anchor; it follows, once.
    assert_eq!(
        today,
        [
            "Great Pyramid of Khufu · built around 2560 BCE",
            "Pyramid of Khafre · built around 2530 BCE",
        ]
    );
    // Nearest first: at the Sphinx it captions before the pyramids behind it.
    let sphinx = landmark_lines(SPHINX, YearsBp(500.0), true);
    assert_eq!(
        sphinx.first().map(String::as_str),
        Some("Great Sphinx of Giza · carved around 2500 BCE")
    );
    assert_eq!(sphinx.iter().filter(|l| l.contains("Sphinx")).count(), 1);
    // Not before it was built, and only in a region.
    assert!(landmark_lines(KHUFU, bce(2600.0), true).is_empty());
    assert!(landmark_lines(KHUFU, YearsBp(0.0), false).is_empty());
}

#[test]
fn the_nazca_lines_caption_over_the_condor() {
    let condor = (-14.69724, -75.12634);
    assert_eq!(
        landmark_lines(condor, YearsBp(0.0), true),
        ["Nazca lines · drawn from about 400 BCE"]
    );
    assert!(landmark_lines(condor, bce(1000.0), true).is_empty());
}

#[test]
fn a_wreck_captions_from_the_year_it_sank_till_it_was_raised() {
    let at = |place, year| landmark_lines(place, YearsBp::of_year(year), true);
    let thistlegorm = (27.814167, 33.92);
    assert_eq!(at(thistlegorm, 2026), ["SS Thistlegorm · sank in 1941"]);
    assert!(at(thistlegorm, 1929).is_empty());
    let atlas = (25.0056, -77.5494);
    assert_eq!(at(atlas, 2026), ["Ocean Atlas · placed in 2014"]);
    assert!(at((27.83, 33.92), 2026).is_empty(), "a mile off");
    let mary_rose = (50.763904, -1.104232);
    assert_eq!(at(mary_rose, 1728), ["Mary Rose · sank in 1545"]);
    assert!(at(mary_rose, 1991).is_empty());
    let uluburun = (36.1376, 29.6886);
    assert_eq!(
        landmark_lines(uluburun, bce(1200.0), true),
        ["Uluburun ship · sank around 1320 BCE"]
    );
    // A town that sank has one caption, not its landmark's too.
    let thonis = (31.31297, 30.12723);
    assert_eq!(at(thonis, 850), ["Thonis-Heracleion · sank around 786"]);
}

#[test]
fn landmark_captions_one_at_a_time() {
    let mut fly = Fly::new(KHUFU, YearsBp(0.0), true);
    let mut starts = Vec::new();
    for _ in 0..600 {
        if let CaptionChange::Show(c) = fly.step(0.1) {
            starts.push((fly.now, c.subject));
        }
    }
    let landmarks = starts
        .iter()
        .filter(|(_, s)| matches!(s, Subject::Landmark(..)))
        .count();
    assert!(landmarks >= 2, "{starts:?}");
    for pair in starts.windows(2) {
        assert!(
            pair[1].0 - pair[0].0 >= CAPTION_TOTAL_S - 1e-6,
            "{starts:?}"
        );
    }
}

#[test]
fn the_wall_captions_by_its_nearest_stretch() {
    use crate::landmarks::lines::{Build, Era, Section, Sections};
    // A Ming stretch east through Badaling, about 5 km.
    let section = Section {
        era: Era::Ming,
        build: Build::Masonry,
        built: CalendarYear(1474),
        points: (0..=60)
            .map(|i| [40.35417, 115.99 + 0.001 * f64::from(i)])
            .collect(),
        inside: None,
    };
    let lines = |place: (f64, f64), year: f64| {
        let mut fly = Fly::new(place, ce(year), true);
        fly.wall = Some(Sections::new(vec![section.clone()]));
        fly.shows_over(60.0)
            .into_iter()
            .filter(|c| matches!(c.subject, Subject::Landmark(id, _) if id == "great-wall"))
            .map(|c| c.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lines((40.3560, 116.03), 1600.0),
        ["Great Wall · Ming wall, built from 1474"]
    );
    assert_eq!(
        lines((40.3545, 116.005), 2026.0),
        ["Great Wall · Badaling, restored 1952–1957"]
    );
    // Beyond its reach, or before it was built, nothing.
    assert!(lines((40.40, 116.03), 1600.0).is_empty());
    assert!(lines((40.3560, 116.03), 1400.0).is_empty());
}

#[test]
fn a_canal_captions_by_its_nearest_reach() {
    use crate::landmarks::canals::{Course, Courses};
    // The Li Canal north from Yangzhou, about 20 km.
    let course = Course {
        id: "li".into(),
        points: (0..=20)
            .map(|i| [32.40 + 0.01 * f64::from(i), 119.45])
            .collect(),
    };
    let lines = |place: (f64, f64), year: f64| {
        let mut fly = Fly::new(place, ce(year), true);
        fly.canals = Some(Courses::new(vec![course.clone()]));
        fly.shows_over(60.0)
            .into_iter()
            .filter(|c| matches!(c.subject, Subject::Landmark(id, _) if id == "grand-canal"))
            .map(|c| c.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lines((32.50, 119.452), 1776.0),
        ["Grand Canal · rebuilt by the Sui from 605"]
    );
    assert_eq!(
        lines((32.50, 119.452), 26.0),
        ["Grand Canal · Hangou, dug from 486 BCE"]
    );
    // Beyond its reach, or before it was dug, nothing.
    assert!(lines((32.50, 119.48), 1776.0).is_empty());
    assert!(lines((32.50, 119.452), -600.0).is_empty());
}

#[test]
fn regional_arrivals_keep_local_histories_separate_from_colonial_rule() {
    for (place, year, expected) in [
        ((58.15, 68.52), 1526., "Siberian Tatars · Tobol and Irtysh"),
        ((61.25, 73.4), 1526., "Khanty · Ob basin"),
        ((52.29, 104.3), 1526., "Buryaad · Lake Baikal"),
        ((62.03, 129.73), 1776., "Sakha · Lena and Vilyuy"),
        ((64.73, 177.51), 1776., "Luoravetlan (Chukchi) · Chukotka"),
        (
            (66.16, -169.81),
            1526.,
            "Siberian Yupik and Luoravetlan (Chukchi) · Bering Strait",
        ),
        ((53.04, 158.65), 1526., "Itelmen · Kamchatka"),
        (
            (43.12, 131.89),
            1776.,
            "Udege and other Tungusic peoples · Primorye",
        ),
        (
            (43.65, -79.38),
            1526.,
            "Ancestral Wendat · North shore of Lake Ontario",
        ),
        (
            (43.65, -79.38),
            1776.,
            "Mississaugas · North shore of Lake Ontario",
        ),
        ((57.05, -135.33), 1526., "Tlingit · Southeast Alaska"),
        ((9.86, -83.92), 1526., "Huetar · El Guarco Valley"),
        (
            (25.08, -77.34),
            1526.,
            "Forced removal of the Lucayans · Bahamas",
        ),
        ((8.95, -79.54), 1776., "Panamá · Casco Antiguo"),
        ((15.31, -61.38), 1776., "Kalinago · Dominica"),
        (
            (13.1, -59.61),
            1776.,
            "Sugar plantations and slavery · Barbados",
        ),
        ((32.72, -117.16), 1526., "Kumeyaay · San Diego region"),
        ((61.22, -149.9), 1526., "Dena’ina · Cook Inlet"),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{place:?} {year} {lines:?}"
        );
        assert!(
            !lines.iter().any(|s| [
                "Russian Empire",
                "Qing ·",
                "Inuit · Arctic",
                "Haudenosaunee",
                "New Spain",
                "Thirteen Colonies"
            ]
            .iter()
            .any(|label| s.contains(label))),
            "{place:?} {lines:?}"
        );
    }
}

#[test]
fn regional_arrivals_include_nunaat_and_distinguish_the_thirteen_colonies() {
    let nuuk = Fly::new((64.18, -51.72), ce(1776.), true).texts_over(12.);
    assert!(nuuk[0].starts_with("Inuit · Nunaat · "), "{nuuk:?}");
    let iqaluit = Fly::new((63.75, -68.52), ce(1776.), true).texts_over(12.);
    assert!(iqaluit[0].starts_with("Inuit · Arctic · "), "{iqaluit:?}");
    for (place, people) in [
        ((43.077, -70.757), "Abenaki"),
        ((38.978, -76.492), "Algonquian"),
        ((42.36, -71.06), "Massachusett"),
        ((39.95, -75.15), "Lenape"),
        ((40.707, -74.011), "Lenape"),
        ((42.97, -76.15), "Haudenosaunee"),
    ] {
        let lines = Fly::new(place, ce(1776.), true).texts_over(24.);
        assert!(lines[0].starts_with(people), "{place:?} {lines:?}");
        assert!(
            lines
                .iter()
                .any(|s| s == "Thirteen Colonies · British America"),
            "{place:?} {lines:?}"
        );
        assert!(!lines.iter().any(|s| s.contains("1607")));
    }
}

#[test]
fn regional_histories_keep_tibet_taiwan_kashmir_and_ukraine_distinct() {
    for (point, year, expected) in [
        ((29.65, 91.13), 750., "Tibetan Empire · Tibetan Plateau"),
        ((29.65, 91.13), 1929., "Ganden Phodrang · Tibet"),
        ((29.65, 91.13), 2026., "Tibet · Chinese occupation"),
        ((22.304389, 114.17), 2026., "Hong Kong · China"),
        ((22.19, 113.54), 2026., "Macao · China"),
        ((25.04, 121.56), 1526., "Indigenous peoples · Taiwan"),
        ((25.04, 121.56), 1929., "Japanese rule · Taiwan"),
        ((39.9, 116.4), 390., "Sixteen Kingdoms · Youzhou"),
        ((39.9, 116.4), 1026., "Liao dynasty · Nanjing (Yanjing)"),
        (
            (39.9, 116.4),
            1526.,
            "Ming · China · for 158 years, since 1368 CE",
        ),
        (
            (39.9, 116.4),
            1776.,
            "Qing · China · for 132 years, since 1644 CE",
        ),
        (
            (39.9, 116.4),
            1929.,
            "Republic of China · China · for 17 years, since 1912 CE",
        ),
        ((44.95, 34.1), 2026., "Crimea · Ukraine"),
        ((48.01, 37.8), 2026., "Donbas · Ukraine"),
        ((34.16, 77.58), 2026., "Ladakhi communities · Ladakh"),
        ((35.1, 79.), 2026., "Aksai Chin · Kashmir"),
    ] {
        let mut fly = Fly::new(point, ce(year), true);
        let lines = fly.texts_over(20.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{point:?} {year} {lines:?}"
        );
        assert!(
            !lines.iter().skip(1).any(|s| s.contains("Republic of China")
                || s.contains("Russian Empire")
                || s.contains("British Raj")),
            "{lines:?}"
        );
    }
}

#[test]
fn beijing_local_arrival_covers_non_stop_dynasties() {
    for (year, expected) in [
        (250., Some("Cao Wei · Youzhou")),
        (400., Some("Northern Wei · Youzhou")),
        (1026., Some("Liao dynasty · Nanjing (Yanjing)")),
        (1123., Some("Northern Song · Yanshan")),
        (1140., Some("Jin dynasty · Yanjing")),
        (1180., Some("Jin dynasty · Zhongdu")),
        (1240., Some("Mongol Empire · Yanjing")),
        (1300., None),
        (1940., Some("Japanese occupation · Beiping")),
    ] {
        assert_eq!(
            captions::beijing_arrival(39.9, 116.4, YearCe(year)),
            expected,
            "{year}"
        );
    }
}

#[test]
fn communities_continue_after_the_chronology_cutoffs() {
    for (lat, lon, expected) in [
        (53.25, -132.08, "Haida Nation · Haida Gwaii"),
        (48.37, -124.62, "Makah · Cape Flattery and Neah Bay"),
        (-33.8658, 151.2117, "Gadigal · Sydney Cove"),
        (-37.81, 144.96, "Wurundjeri Woi-wurrung · Birrarung"),
        (-10.58, 142.22, "Kaurareg · Inner Torres Strait Islands"),
        (-9.92, 144.05, "Meriam · Mer · Torres Strait"),
        (-25.3, 131.03, "Anangu · Uluru"),
        // Kalgoorlie: no nation's area yet, so the shared line holds.
        (
            -30.75,
            121.47,
            "Aboriginal and Torres Strait Islander peoples · Australia",
        ),
        (-38.14, 176.25, "Māori · Aotearoa"),
        (-38.74, -72.59, "Mapuche · Araucanía"),
        (21.31, -157.86, "Kānaka Maoli · Hawaiʻi"),
        (42.97, -76.15, "Haudenosaunee · Onondaga homelands"),
        (
            43.06,
            -80.0,
            "Haudenosaunee · Six Nations of the Grand River",
        ),
        (45., -74.7, "Mohawk · Akwesasne · Haudenosaunee"),
        (64.18, -51.72, "Inuit · Nunaat"),
        (63.75, -68.52, "Inuit · Nunavut · Inuit Nunangat"),
        (58.10, -68.4, "Inuit · Nunavik · Inuit Nunangat"),
        (56.54, -61.69, "Inuit · Nunatsiavut · Inuit Nunangat"),
        (
            68.36,
            -133.72,
            "Inuvialuit · Inuvialuit Settlement Region · Inuit Nunangat",
        ),
        (69.47, 25.51, "Sámi · Sápmi"),
        (67.86, 20.22, "Sámi · Sápmi"),
        (68.9, 27.02, "Sámi · Sápmi"),
        (68.01, 35.02, "Sámi · Sápmi"),
        (43.06, 141.35, "Ainu · Hokkaidō"),
        (45.23, 147.88, "Ainu heritage · Kuril Islands"),
        (46.95, 142.74, "Ainu heritage · Southern Sakhalin"),
        (
            26.21,
            127.68,
            "Ryūkyūan peoples · Okinawa and the southern islands",
        ),
        (27.15, -13.2, "Sahrawi people · Western Sahara"),
        (26.16, -10.56, "Sahrawi people · Western Sahara"),
    ] {
        let lines = Fly::new((lat, lon), ce(2026.), true).texts_over(22.);
        assert!(
            lines.iter().any(|s| s == expected),
            "{lat} {lon}: {lines:?}"
        );
    }
}

#[test]
fn local_communities_and_earlier_periods_coexist() {
    for (point, local) in [
        ((-36.85, 174.76), "Ngāti Whātua Ōrākei · Tāmaki Makaurau"),
        ((-43.53, 172.63), "Ngāi Tūāhuriri · Ngāi Tahu · Canterbury"),
    ] {
        let lines = Fly::new(point, ce(2026.), true).texts_over(22.);
        assert!(
            lines.starts_with(&["Māori · Aotearoa".into(), local.into()]),
            "{lines:?}"
        );
        assert!(
            !Fly::new(point, ce(1526.), true)
                .texts_over(22.)
                .iter()
                .any(|s| s == local)
        );
    }
    for (point, year, expected) in [
        ((-33.8658, 151.2117), 1929., "Gadigal · Sydney Cove"),
        ((43.06, 141.35), 1776., "Ainu · Ezo"),
        ((45.23, 147.88), 1776., "Ainu · Kuril Islands"),
        ((-38.74, -72.59), 1776., "Mapuche · Araucanía"),
        ((37.56, 126.98), 1929., "Korean people · Korean Peninsula"),
    ] {
        let lines = Fly::new(point, ce(year), true).texts_over(22.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{point:?} {lines:?}"
        );
    }
}

#[test]
fn local_maori_and_moriori_captions_survive_changes_of_government() {
    for (point, year, expected) in [
        ((-38.14, 176.25), 1526., "Māori · Aotearoa · since 1280 CE"),
        ((-38.14, 176.25), 1776., "Te Arawa · Rotorua"),
        ((-35.27, 174.08), 1776., "Ngāpuhi · Bay of Islands"),
        ((-37.79, 175.28), 1929., "Waikato-Tainui · Waikato River"),
        (
            (-36.85, 174.76),
            1776.,
            "Ngāti Whātua Ōrākei · Tāmaki Makaurau",
        ),
        (
            (-43.53, 172.63),
            1776.,
            "Ngāi Tūāhuriri · Ngāi Tahu · Canterbury",
        ),
        ((-43.95, -176.55), 1776., "Moriori · Rēkohu"),
        ((-43.95, -176.55), 2026., "Moriori · Rēkohu"),
        (
            (-43.95, -176.55),
            2026.,
            "Ngāti Mutunga and Ngāti Tama · Wharekauri",
        ),
    ] {
        let lines = Fly::new(point, ce(year), true).texts_over(30.);
        assert!(
            lines.iter().any(|s| s == expected),
            "{point:?} {year} {lines:?}"
        );
    }
}

#[test]
fn african_communities_have_local_arrivals_across_periods() {
    for (point, year, expected) in [
        ((-22.55, 27.13), 940., "Toutswe · Eastern Botswana"),
        ((-22.19, 29.36), 940., "Schroda · Shashe–Limpopo confluence"),
        (
            (-28.3, 31.42),
            940.,
            "Farming and pastoral communities · Southern Africa",
        ),
        (
            (-28.3, 31.42),
            1776.,
            "Nguni-speaking communities · Southeast Africa",
        ),
        ((-28.3, 31.42), 1929., "amaZulu · Zululand"),
        ((-28.3, 31.42), 2026., "amaZulu · Zululand"),
        ((-29.34, 31.29), 2026., "amaZulu · KwaDukuza"),
        (
            (-29.86, 31.02),
            1929.,
            "amaZulu and other communities · eThekwini",
        ),
        (
            (-26.174482, 28.04115),
            1776.,
            "Sotho-Tswana communities · Highveld",
        ),
        ((-31.59, 28.78), 1776., "abaThembu · Mthatha region"),
        ((-29.31, 27.48), 1929., "Basotho · Lesotho"),
        (
            (-33.93, 18.42),
            1776.,
            "Khoekhoe communities · Cape Peninsula and surrounds",
        ),
        ((-20.27, 30.93), 1776., "Shona communities · Great Zimbabwe"),
        ((6.69, -1.62), 1929., "Asante · Kumasi region"),
        (
            (-4.32, 15.31),
            2026.,
            "Teke and Humbu communities · Pool Malebo",
        ),
        ((0.32, 32.58), 2026., "Baganda · Buganda"),
        (
            (-4.05, 39.67),
            2026.,
            "Swahili communities · East African coast",
        ),
    ] {
        let lines = Fly::new(point, ce(year), true).texts_over(30.);
        assert!(
            lines.iter().any(|s| s == expected),
            "{point:?} {year} {lines:?}"
        );
        if year == 940. {
            assert_eq!(
                lines
                    .iter()
                    .filter(|s| s.contains("Schroda") || s.contains("Toutswe"))
                    .count(),
                usize::from(expected.contains("Schroda") || expected.contains("Toutswe")),
                "{lines:?}"
            );
        }
    }
}

#[test]
fn peoples_russia_took_stay_named_after_the_tsars() {
    for (place, year, expected) in [
        ((62.03, 129.73), 1929., "Sakha · Lena and Vilyuy"),
        ((62.03, 129.73), 2026., "Sakha · Lena and Vilyuy"),
        ((61.0, 69.0), 1991., "Khanty · Ob basin"),
        ((66.53, 66.6), 2026., "Nenets · Yamal and the Gulf of Ob"),
        (
            (67.64, 53.0),
            1776.,
            "Nenets · Pechora and the Bolshezemelskaya tundra",
        ),
        ((51.72, 94.45), 2026., "Tyva · Upper Yenisei"),
        ((56.01, 92.85), 1929., "Khakas communities · Middle Yenisei"),
        ((67.45, 153.7), 1857., "Odul (Yukaghir) · Kolyma basin"),
        (
            (59.08, 159.95),
            1991.,
            "Nymylan and Chavchu (Koryak) · Northern Kamchatka",
        ),
        ((64.73, 177.51), 2026., "Luoravetlan (Chukchi) · Chukotka"),
        (
            (53.14, 140.73),
            1929.,
            "Nivkh and Nani (Ulchi) · Lower Amur",
        ),
        ((54.98, 49.05), 1026., "Volga Bulgars · Middle Volga"),
        ((55.79, 49.12), 1526., "Kazan Tatars · Middle Volga"),
        ((55.79, 49.12), 2026., "Kazan Tatars · Middle Volga"),
        (
            (54.74, 55.97),
            1776.,
            "Bashqort (Bashkirs) · Southern Urals",
        ),
        ((46.31, 44.26), 1776., "Kalmyks · Caspian steppe"),
        (
            (43.32, 45.69),
            2026.,
            "Nokhchi (Chechens) and Ghalghai (Ingush) · North Caucasus",
        ),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{place:?} {year} {lines:?}"
        );
        // The occupier belongs on the political line, not the peoples' one.
        assert!(
            !lines
                .iter()
                .any(|s| s.starts_with("Soviet Union") || s.starts_with("Russian Empire")),
            "{place:?} {year} {lines:?}"
        );
    }
}

#[test]
fn nations_name_the_country_of_australias_cities() {
    for (place, year, expected) in [
        (
            (-27.47, 153.03),
            1857.,
            "Turrbal and Jagera · Meanjin (Brisbane)",
        ),
        ((-31.95, 115.86), 2026., "Whadjuk Noongar · Boorloo (Perth)"),
        ((-34.93, 138.6), 1929., "Kaurna · Tarntanya (Adelaide)"),
        ((-42.88, 147.33), 1857., "muwinina · nipaluna (Hobart)"),
        ((-12.46, 130.84), 1991., "Larrakia · Gulumoerrgin (Darwin)"),
        ((-35.28, 149.13), 2026., "Ngunnawal · Canberra"),
        (
            (-23.7, 133.88),
            1929.,
            "Arrernte · Mparntwe (Alice Springs)",
        ),
        ((-25.34, 131.04), 2026., "Anangu · Uluru"),
        ((-16.92, 145.77), 1929., "Yidinji · Gimuy (Cairns)"),
        ((-17.96, 122.24), 1991., "Yawuru · Rubibi (Broome)"),
        ((-12.25, 136.89), 1857., "Yolngu · North-east Arnhem Land"),
        (
            (-38.15, 144.36),
            1857.,
            "Wadawurrung · Geelong and Ballarat",
        ),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert!(
            lines.iter().any(|line| line == expected),
            "{place:?} {year}: {lines:?}"
        );
    }
    // The nations' areas begin at the 1788 cutoff, as Sydney Cove's does.
    let lines = Fly::new((-27.47, 153.03), ce(1776.), true).texts_over(24.);
    assert!(
        !lines.iter().any(|line| line.starts_with("Turrbal")),
        "{lines:?}"
    );
}

#[test]
fn nations_name_canadas_cities_after_the_chronology() {
    for (place, year, expected) in [
        (
            (49.28, -123.12),
            1857.,
            "Musqueam, Squamish and Tsleil-Waututh · Vancouver",
        ),
        (
            (51.05, -114.07),
            1929.,
            "Niitsitapi (Blackfoot), Tsuut’ina and Stoney Nakoda · Mohkínstsis (Calgary)",
        ),
        (
            (53.55, -113.49),
            2026.,
            "Nêhiyawak (Cree) · amiskwacîwâskahikan (Edmonton)",
        ),
        (
            (49.9, -97.14),
            1857.,
            "Anishinaabe, Nêhiyawak (Cree) and Métis · Red River (Winnipeg)",
        ),
        (
            (43.65, -79.38),
            1929.,
            "Mississaugas of the Credit · Tkaronto (Toronto)",
        ),
        ((45.42, -75.7), 2026., "Algonquin Anishinaabe · Ottawa"),
        (
            (45.5, -73.57),
            1857.,
            "Kanien’kehá:ka (Mohawk) · Tiohtià:ke (Montreal)",
        ),
        ((46.81, -71.21), 1929., "Wendat · Wendake (Quebec City)"),
        ((44.65, -63.57), 2026., "Mi’kmaq · Kjipuktuk (Halifax)"),
        // The Arctic region no longer reaches the Dene and the Yukon's nations.
        (
            (62.45, -114.37),
            1526.,
            "Yellowknives Dene and Tlicho · Yellowknife",
        ),
        (
            (60.72, -135.05),
            1526.,
            "Kwanlin Dün and Ta’an Kwäch’än · Whitehorse",
        ),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert!(
            lines.iter().any(|line| line == expected),
            "{place:?} {year}: {lines:?}"
        );
    }
    for place in [(62.45, -114.37), (60.72, -135.05)] {
        let lines = Fly::new(place, ce(1526.), true).texts_over(24.);
        assert!(
            !lines.iter().any(|line| line.starts_with("Thule")),
            "{lines:?}"
        );
    }
}

#[test]
fn nations_name_us_cities_after_the_chronology() {
    for (place, year, expected) in [
        ((40.71, -74.0), 1857., "Lenape · Lenapehoking (Manhattan)"),
        ((42.36, -71.06), 2026., "Massachusett · Shawmut (Boston)"),
        (
            (41.88, -87.63),
            1929.,
            "Bodéwadmi (Potawatomi), Odawa and Ojibwe · Chicago",
        ),
        (
            (44.98, -93.27),
            2026.,
            "Dakhóta Oyáte · Bdote (Minneapolis and Saint Paul)",
        ),
        (
            (43.03, -102.55),
            1929.,
            "Oglala Lakota Nation · Pine Ridge Reservation",
        ),
        (
            (44.08, -103.23),
            1857.,
            "Lakota Oyáte · He Sápa (Black Hills)",
        ),
        ((36.15, -95.99), 1929., "Muscogee (Creek) Nation · Tulsa"),
        ((34.05, -118.24), 1857., "Tongva · Tovaangar (Los Angeles)"),
        ((47.61, -122.33), 2026., "Duwamish and Suquamish · Seattle"),
        ((13.47, 144.75), 2026., "CHamoru · Guåhan"),
        // Diné lands, not the Pueblos', at Window Rock from about 1500.
        ((35.67, -109.05), 1776., "Diné (Navajo) · Dinétah"),
        ((35.67, -109.05), 2026., "Diné (Navajo) · Diné Bikéyah"),
        // The Arctic region no longer reaches Cook Inlet or the Tanana.
        ((61.22, -149.9), 1929., "Dena’ina · Cook Inlet (Anchorage)"),
        (
            (64.84, -147.72),
            1857.,
            "Lower Tanana Dene · Troth Yeddha’ (Fairbanks)",
        ),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert!(
            lines.iter().any(|line| line == expected),
            "{place:?} {year}: {lines:?}"
        );
    }
    for place in [(61.22, -149.9), (64.84, -147.72)] {
        let lines = Fly::new(place, ce(1929.), true).texts_over(24.);
        assert!(
            !lines.iter().any(|line| line.starts_with("Inuit")),
            "{lines:?}"
        );
    }
}

#[test]
fn iwi_name_the_cities_of_aotearoa() {
    for (place, year, expected) in [
        ((-41.29, 174.78), 2026., "Te Āti Awa · Te Whanganui-a-Tara"),
        ((-41.13, 174.84), 1857., "Ngāti Toa Rangatira · Porirua"),
        (
            (-41.27, 173.28),
            1929.,
            "Ngāti Toa, Te Āti Awa and allied iwi · Whakatū",
        ),
        ((-45.87, 170.5), 2026., "Ngāi Tahu · Ōtākou"),
        ((-46.41, 168.35), 1857., "Ngāi Tahu · Murihiku"),
        ((-39.49, 176.91), 1776., "Ngāti Kahungunu · Heretaunga"),
        (
            (-37.69, 176.17),
            1991.,
            "Ngāi Te Rangi, Ngāti Ranginui and Ngāti Pūkenga · Tauranga Moana",
        ),
        ((-38.69, 176.07), 1776., "Ngāti Tūwharetoa · Taupō"),
        ((-38.6, 177.0), 1929., "Ngāi Tūhoe · Te Urewera"),
        ((-39.06, 174.08), 1857., "Te Āti Awa · Ngāmotu"),
        ((-37.89, 178.32), 2026., "Ngāti Porou · Te Tairāwhiti"),
        (
            (-38.66, 178.02),
            1776.,
            "Rongowhakaata, Te Aitanga-a-Māhaki and Ngāi Tāmanuhiri · Tūranganui-a-Kiwa",
        ),
        ((-37.14, 175.54), 1857., "Marutūahu · Hauraki"),
        // Waitangi, Rēkohu's township, lies on the islands' generalized shore.
        ((-43.95, -176.56), 1776., "Moriori · Rēkohu"),
    ] {
        let lines = Fly::new(place, ce(year), true).texts_over(24.);
        assert!(
            lines.iter().any(|line| line == expected),
            "{place:?} {year}: {lines:?}"
        );
    }
    // The migrations of the 1820s reached Te Whanganui-a-Tara after the 1776 stop.
    let lines = Fly::new((-41.29, 174.78), ce(1776.), true).texts_over(24.);
    assert!(
        !lines.iter().any(|line| line.starts_with("Te Āti Awa")),
        "{lines:?}"
    );
}

#[test]
fn hanoi_captions_replace_wrong_southeast_asian_empires() {
    for (year, expected) in [
        (-200.0, Some("Âu Lạc · Cổ Loa")),
        (41.0, Some("Trưng Sisters · Mê Linh")),
        (250.0, Some("Chinese domination · Giao Chỉ (Long Biên)")),
        (560.0, Some("Early Lý (Vạn Xuân) · Long Biên")),
        (800.0, Some("Tang–Sui · Annam Protectorate (Đại La)")),
        (940.0, Some("Ngô dynasty · Cổ Loa")),
        (1026.0, Some("Lý dynasty · Đại Việt (Thăng Long)")),
        (1300.0, Some("Trần dynasty · Đại Việt (Thăng Long)")),
        (1415.0, Some("Ming occupation · Đông Quan")),
        (1526.0, Some("Later Lê · Đại Việt (Đông Kinh)")),
        (1776.0, Some("Restored Lê & Trịnh Lords · Đông Kinh")),
        (1850.0, Some("Nguyễn dynasty · Việt Nam (Hà Nội)")),
        (1929.0, Some("French Indochina · Tonkin (Hanoi)")),
        (1946.0, Some("Democratic Republic of Vietnam · Hanoi")),
        (1950.0, Some("French-held Hanoi")),
        (1960.0, None),
        (1991.0, None),
        (2026.0, None),
    ] {
        assert_eq!(
            captions::hanoi_arrival(21.03, 105.85, YearCe(year)),
            expected,
            "{year}"
        );
    }
    for (year, expected) in [
        (250.0, "Chinese domination · Giao Chỉ (Long Biên)"),
        (1026.0, "Lý dynasty · Đại Việt (Thăng Long)"),
        (1526.0, "Later Lê · Đại Việt (Đông Kinh)"),
        (1929.0, "French Indochina · Tonkin (Hanoi)"),
        (1950.0, "French-held Hanoi"),
    ] {
        let lines = Fly::new((21.03, 105.85), ce(year), true).texts_over(20.);
        assert_eq!(
            lines.first().map(String::as_str),
            Some(expected),
            "{year}: {lines:?}"
        );
        assert!(
            !lines.iter().any(|s| s.contains("Funan")
                || s.contains("Srivijaya")
                || s.contains("Khmer Empire")),
            "{year}: {lines:?}"
        );
    }
}

/// D5 breaks a tie between captions of the same age and polygon by kind, in this order.
#[test]
fn kind_rank_orders_ties_by_d5() {
    use EntryKind::*;
    let order = [Civilization, End, Admixture, Phase, Event, Technology];
    let ranks: Vec<u8> = order.iter().map(|&k| captions::kind_rank(k)).collect();
    assert_eq!(ranks, vec![0, 1, 2, 3, 4, 5]);
}

#[test]
fn xian_arrival_captions_cover_banpo_through_present() {
    let at = (34.261, 108.9423);
    for (year, expected) in [
        (-4000., "Yangshao culture · Banpo"),
        (-900., "Western Zhou · Feng-Hao"),
        (-220., "Qin dynasty · Xianyang"),
        (1., "Western Han · Chang'an"),
        (250., "Cao Wei · Chang'an"),
        (300., "Western Jin · Chang'an"),
        (400., "Sixteen Kingdoms & Northern Dynasties · Chang'an"),
        (600., "Sui dynasty · Daxing"),
        (700., "Tang dynasty · Chang'an"),
        (1150., "Jin dynasty · Jingzhao"),
        (1300., "Yuan dynasty · Fengyuan"),
        (1526., "Ming dynasty · Xi'an"),
        (1940., "Republic of China · Xijing"),
    ] {
        assert_eq!(
            captions::xian_arrival(at.0, at.1, YearCe(year)),
            Some(expected)
        );
    }
    for (year, expected) in [
        (1026., "Five Dynasties & Northern Song · Jingzhao"),
        (1526., "Ming dynasty · Xi'an"),
        (1776., "Qing dynasty · Xi'an"),
        (1929., "Republic of China · Xi'an"),
    ] {
        let lines = Fly::new(at, ce(year), true).texts_over(24.);
        assert!(lines.iter().any(|l| l == expected), "{year}: {lines:?}");
    }
    assert_eq!(captions::xian_arrival(39.9, 116.4, YearCe(700.)), None);
}

/// From 1950 no caption names a country's government: the place line opens there, in China,
/// Vietnam, Ukraine and Taiwan as in Monterey (2026-12-23). Peoples' lines stay.
#[test]
fn modern_captions_name_no_government() {
    for (place, name) in [
        ((31.31, 120.62), "Suzhou"),
        ((39.9, 116.4), "Beijing"),
        ((34.261, 108.9423), "Xi'an"),
        ((43.82, 87.6), "Ürümqi"),
        ((21.03, 105.85), "Hanoi"),
        ((50.45, 30.52), "Kyiv"),
        ((25.04, 121.56), "Taipei"),
        ((24.43, 118.32), "Kinmen"),
        ((36.6, -121.89), "Monterey"),
    ] {
        for year in [1974., 1991., 2026.] {
            let lines = Fly::new(place, ce(year), true).texts_over(24.);
            assert!(
                !lines
                    .iter()
                    .any(|l| l.contains("Republic") || l.contains("Independence")),
                "{name} {year}: {lines:?}"
            );
        }
    }
    let sydney = Fly::new((-33.861, 151.21), ce(2026.), true).texts_over(24.);
    assert_eq!(
        sydney.first().map(String::as_str),
        Some("Gadigal · Sydney Cove")
    );
}

/// The 1200, 1350 and 1450 CE stops name the polity that held each city then (2026-12-21).
#[test]
fn medieval_stops_name_the_polity_of_the_day() {
    let first = |at: (f64, f64), year: f64| {
        Fly::new(at, ce(year), true)
            .texts_over(40.0)
            .into_iter()
            .next()
            .unwrap_or_default()
    };
    for (at, year, want) in [
        ((41.01, 28.97), 1450., "Byzantines · Constantinople"),
        ((41.01, 28.97), 1200., "Byzantines · Constantinople"),
        ((30.04, 31.24), 1200., "Ayyubids · Egypt"),
        ((32.93, 35.08), 1200., "Crusader states · Crusader Coast"),
        ((33.51, 36.29), 1200., "Ayyubids · Levant"),
        ((33.31, 44.36), 1450., "Qara Qoyunlu · Mesopotamia"),
        ((32.65, 51.67), 1450., "Timurids · Iran"),
        ((39.65, 66.96), 1450., "Timurids · Central Asia"),
        ((34.35, 62.20), 1350., "Kartids · Herat"),
        ((37.18, -3.60), 1450., "Emirate of Granada · Granada"),
        ((37.39, -5.98), 1350., "Crown of Castile · Castile"),
        ((37.39, -5.98), 1200., "Almohads · Al-Andalus"),
        ((41.39, 2.17), 1350., "Crown of Aragon · Aragon"),
        ((34.03, -5.00), 1350., "Marinids · Morocco"),
        ((36.81, 10.18), 1450., "Hafsids · Ifriqiya"),
        (
            (54.69, 25.28),
            1350.,
            "Grand Duchy of Lithuania · Lithuania",
        ),
        ((58.52, 31.27), 1350., "Novgorod Republic · Novgorod"),
        ((47.55, 46.95), 1450., "Golden Horde · Steppes"),
        ((59.33, 18.07), 1450., "Kalmar Union · Scandinavia"),
        ((28.61, 77.21), 1200., "Ghurids · Hindustan"),
        ((34.80, 114.31), 1200., "Jin dynasty · North China"),
        ((35.01, 135.77), 1200., "Kamakura · Japan"),
        ((7.47, 4.56), 1200., "Ife · Yorubaland"),
        ((-13.53, -71.97), 1350., "Kingdom of Cusco · Cusco Valley"),
        ((25.04, 102.72), 850., "Nanzhao · Yunnan"),
        ((25.04, 102.72), 1200., "Dali Kingdom · Yunnan"),
        ((39.47, 75.99), 1026., "Kara-Khanids · Altishahr"),
        ((39.47, 75.99), 1200., "Qara Khitai · Altishahr"),
        (
            (42.95, 89.19),
            1026.,
            "Kingdom of Qocho · Turpan and Beshbalik",
        ),
        ((30.27, 120.15), 1200., "Song · China"),
        (
            (13.41, 103.87),
            1200.,
            "Khmer Empire · Mainland Southeast Asia",
        ),
        ((18.79, 98.98), 1200., "Hariphunchai · Lan Na"),
        ((14.60, 120.98), 1200., "Tondo · Manila Bay"),
        ((4.89, 114.94), 1200., "Po-ni · Northern Borneo"),
        ((37.87, 32.49), 1200., "Seljuks · Anatolia"),
        ((37.87, 32.49), 1350., "Karamanids · Karaman"),
        ((38.42, 27.14), 1200., "Byzantines · Anatolia"),
        (
            (38.42, 27.14),
            1350.,
            "Anatolian beyliks · Western Anatolia",
        ),
        ((38.42, 27.14), 1450., "Ottomans · Anatolia"),
        ((40.19, 29.06), 1350., "Ottomans · Bithynia"),
        ((41.00, 39.72), 1200., "Byzantines · Anatolia"),
        ((41.00, 39.72), 1350., "Empire of Trebizond · Pontus"),
        ((37.00, 35.33), 1200., "Cilician Armenia · Cilicia"),
        ((37.00, 35.33), 1450., "Ramadanids · Cilicia"),
        ((39.75, 37.02), 1350., "Eretnids · Eastern Anatolia"),
        ((39.90, 41.27), 1200., "Saltukids · Erzurum"),
        ((37.91, 40.24), 1200., "Artuqids · Diyar Bakr"),
        ((37.91, 40.24), 1450., "Aq Qoyunlu · Eastern Anatolia"),
        ((38.50, 43.38), 1200., "Shah-Armens · Lake Van"),
        ((38.50, 43.38), 1450., "Qara Qoyunlu · Lake Van"),
        ((41.67, 26.56), 1350., "Byzantines · Thrace"),
        ((36.20, 36.16), 1200., "Principality of Antioch · Antioch"),
        ((37.16, 38.79), 1200., "Ayyubids · Edessa"),
        ((42.75, 75.25), 1200., "Qara Khitai · Zhetysu"),
    ] {
        let line = first(at, year);
        assert!(line.starts_with(want), "{at:?} at {year}: {line}");
    }
}

/// The 1600 and 1655 CE stops name the polity that held each city then (2026-12-22).
#[test]
fn early_modern_stops_name_the_polity_of_the_day() {
    let first = |at: (f64, f64), year: f64| {
        Fly::new(at, ce(year), true)
            .texts_over(40.0)
            .into_iter()
            .next()
            .unwrap_or_default()
    };
    for (at, year, want) in [
        ((55.75, 37.62), 1600., "Tsardom of Russia · Rus"),
        ((50.45, 30.52), 1655., "Cossack Hetmanate · Ukraine"),
        ((47.50, 19.04), 1655., "Ottomans · Central Hungary"),
        ((50.85, 4.35), 1655., "Spanish Netherlands"),
        ((34.03, -5.00), 1600., "Saadis · Morocco"),
        ((34.35, 62.20), 1600., "Safavids · Herat"),
        ((31.61, 65.71), 1600., "Mughals · Kandahar"),
        ((31.61, 65.71), 1655., "Safavids · Kandahar"),
        ((39.47, 75.99), 1655., "Yarkent Khanate · Altishahr"),
        ((34.69, 135.53), 1600., "Azuchi–Momoyama · Japan"),
        ((23.00, 120.21), 1600., "Siraya · Taiwan"),
        ((23.00, 120.21), 1655., "Dutch Formosa · Taiwan"),
        ((2.19, 102.25), 1600., "Portuguese Malacca · Malacca"),
        ((2.19, 102.25), 1655., "Dutch Malacca · Malacca"),
        ((-6.13, 106.81), 1655., "Dutch Batavia · Batavia"),
        ((-5.14, 119.41), 1655., "Gowa · South Sulawesi"),
        ((16.83, 75.71), 1655., "Bijapur sultanate · Bijapur"),
        ((15.335, 76.46), 1526., "Vijayanagara · South India"),
        ((15.335, 76.46), 1655., "Bijapur sultanate · Tungabhadra"),
        ((15.50, 73.91), 1600., "Portuguese Goa · Goa"),
        ((6.93, 79.85), 1655., "Portuguese Ceylon · Sri Lanka"),
        ((6.93, 79.85), 1776., "Dutch Ceylon · Sri Lanka"),
        ((16.77, -3.01), 1600., "Pashalik of Timbuktu"),
        ((-34.60, -58.38), 1655., "Spanish Río de la Plata"),
        ((4.60, -74.08), 1600., "New Kingdom of Granada"),
        ((12.11, -68.93), 1655., "Dutch Curaçao · Curaçao"),
        ((13.48, 144.75), 1600., "Chamorro · Mariana Islands"),
        ((31.55, -91.40), 1655., "Natchez · Lower Mississippi"),
    ] {
        let line = first(at, year);
        assert!(line.starts_with(want), "{at:?} at {year}: {line}");
    }
}

/// The 1728 CE stop names the polity that held each city then (2026-12-22).
#[test]
fn the_1728_stop_names_the_polity_of_the_day() {
    let first = |at: (f64, f64), year: f64| {
        Fly::new(at, ce(year), true)
            .texts_over(40.0)
            .into_iter()
            .next()
            .unwrap_or_default()
    };
    for (at, year, want) in [
        ((32.65, 51.68), 1655., "Safavids · "),
        ((32.65, 51.68), 1728., "Hotaks · Persia"),
        ((36.30, 59.61), 1728., "Safavids · Persia"),
        ((38.08, 46.29), 1728., "Ottomans · South Caucasus"),
        ((34.80, 48.51), 1728., "Ottomans · Persia"),
        ((40.40, 49.87), 1728., "Russian Empire · Caspian coast"),
        ((31.61, 65.71), 1728., "Hotaks · Kandahar"),
        ((34.35, 62.20), 1728., "Abdalis · Herat"),
        ((39.47, 75.99), 1728., "Dzungars · Altishahr"),
        ((44.82, 20.46), 1655., "Ottomans · Balkans"),
        ((44.82, 20.46), 1728., "Habsburg Serbia · Serbia"),
        ((44.82, 20.46), 1776., "Ottomans · Balkans"),
        ((44.32, 23.80), 1728., "Habsburg Oltenia · Oltenia"),
        ((44.32, 23.80), 1776., "Principality of Wallachia"),
        ((54.71, 20.51), 1655., "Duchy of Prussia · East Prussia"),
        ((54.71, 20.51), 1728., "Kingdom of Prussia · East Prussia"),
        ((17.38, 78.48), 1728., "Asaf Jahis · Golconda"),
        ((17.68, 74.00), 1655., "Bijapur sultanate · Bijapur"),
        ((17.68, 74.00), 1728., "Marathas · Maharashtra"),
        ((26.85, 80.95), 1728., "Awadh"),
        ((24.18, 88.27), 1728., "Nawabs of Bengal · Bengal"),
        ((28.65, 77.23), 1728., "Mughals · South Asia"),
        ((-4.06, 39.68), 1655., "Portuguese Mombasa · Mombasa"),
        ((-4.06, 39.68), 1728., "Portuguese Mombasa · Mombasa"),
        ((10.63, -11.83), 1728., "Futa Jallon"),
        ((-34.47, -57.84), 1728., "Portuguese Colônia · Colônia"),
        ((10.65, -61.52), 1728., "Spanish Trinidad · Trinidad"),
        ((18.34, -64.93), 1728., "Danish West Indies"),
    ] {
        let line = first(at, year);
        assert!(line.starts_with(want), "{at:?} at {year}: {line}");
    }
}

/// A dynasty that began over a wide region is not announced on ground a narrower region gives to
/// another: the Qing at Yarkent's Kashgar, the Mughals at Portuguese Goa.
#[test]
fn a_wide_regions_new_dynasty_is_silent_where_a_narrower_one_holds() {
    for (at, year, absent) in [
        ((39.47, 75.99), 1655., "Qing"),
        ((15.50, 73.91), 1526., "Mughals"),
        ((20.59, 92.99), 1526., "Taungoo"),
    ] {
        let lines = Fly::new(at, ce(year), true).texts_over(40.0);
        assert!(
            !lines.is_empty() && lines.iter().all(|t| !t.contains(absent)),
            "{lines:?}"
        );
    }
}

/// A local arrival stands for the smaller regions drawn inside the one it replaces: Beijing's
/// Jin line is not followed by North China's, nor Hanoi's dynasties by Vietnam's Dai Viet.
#[test]
fn a_local_arrival_also_replaces_the_regions_inside_its_own() {
    let beijing = Fly::new((39.90, 116.40), ce(1200.), true).texts_over(40.0);
    assert!(
        beijing.iter().all(|t| !t.contains("North China")),
        "{beijing:?}"
    );
    let hanoi = Fly::new((21.03, 105.85), ce(1350.), true).texts_over(40.0);
    assert!(
        hanoi.iter().all(|t| !t.contains("· Vietnam ·")),
        "{hanoi:?}"
    );
}

/// An arrival's line and an earlier start's, by kind: a culture *began*, an invention is dated
/// *by*, anything else just dated; counted back from the present as *ago*, else *earlier*; and
/// plain at its own age.
#[test]
fn a_captions_line_words_each_kind() {
    use super::captions::{Wording, caption_line};
    let since = |e: &Entry, years: f64| YearsBp(e.game_age.0 - years);
    let line = |e: &Entry, wording, age| caption_line(chron(), regions(), e, wording, age);
    for (kind, said) in [
        (EntryKind::Civilization, "began 200 years earlier, "),
        (EntryKind::Technology, "200 years earlier, by "),
    ] {
        let e = chron()
            .entries()
            .iter()
            .find(|e| e.kind == kind && !e.attested_by && e.game_age.0 > 1_000.0)
            .unwrap();
        let plain = caption_text(chron(), regions(), e);
        let ago = line(e, Wording::Ago, since(e, 200.0));
        assert!(ago.contains(said), "{ago}");
        assert!(
            line(e, Wording::Ago, YearsBp(0.0)).contains(" ago, "),
            "{ago}"
        );
        let arrival = line(e, Wording::Arrival, since(e, 200.0));
        assert!(arrival.contains(" · for 200 years, since "), "{arrival}");
        assert_eq!(line(e, Wording::Ago, e.game_age), plain);
        assert_eq!(line(e, Wording::Entry, since(e, 200.0)), plain);
    }
}

#[test]
fn hominin_captions_appear_at_deep_time_stops_without_overriding_chronology() {
    let arrivals = |place, age| {
        Fly::new(place, YearsBp(age), true)
            .shows_over(25.0)
            .into_iter()
            .filter(|c| c.wording == Wording::Arrival)
            .map(|c| c.text)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        arrivals((11.1, 40.5), 3.0e6),
        vec!["Australopithecus · East Africa"]
    );
    assert_eq!(
        arrivals((-26.01, 27.73), 3.0e6),
        vec!["Australopithecus · Southern Africa"]
    );
    assert!(arrivals((48.8, 2.3), 3.0e6).is_empty());
    assert!(arrivals((40.0, -74.0), 3.0e6).is_empty());
    assert_eq!(
        arrivals((-2.99, 35.35), 1.0e6),
        vec!["Homo erectus · Africa"]
    );
    assert_eq!(
        arrivals((-7.44, 110.83), 1.0e6),
        vec!["Homo erectus · Java and Sunda"]
    );
    assert_eq!(
        arrivals((31.86, -8.87), 300_000.0),
        vec!["Early Homo sapiens · Africa"]
    );
    assert_eq!(
        arrivals((48.8, 2.3), 300_000.0),
        vec!["Neanderthals · Europe"]
    );
    assert_eq!(
        arrivals((51.40, 84.68), 300_000.0),
        vec!["Neanderthals and Denisovans · Altai and Central Asia"]
    );
    assert_eq!(
        arrivals((-8.53, 120.44), 300_000.0),
        vec!["Homo floresiensis · Flores"]
    );
    assert_eq!(
        arrivals((-7.44, 110.83), 300_000.0),
        vec!["Homo erectus · Java and Sunda"]
    );
    assert_eq!(
        arrivals((48.8, 2.3), 100_000.0),
        vec!["Neanderthals · Europe"]
    );
    assert_eq!(
        arrivals((32.67, 34.97), 100_000.0),
        vec!["Neanderthals and early Homo sapiens · Levant"]
    );
    assert_eq!(
        arrivals((51.40, 84.68), 100_000.0),
        vec!["Neanderthals and Denisovans · Altai and Central Asia"]
    );
    assert_eq!(
        arrivals((-8.53, 120.44), 100_000.0),
        vec!["Homo floresiensis · Flores"]
    );
    assert_eq!(
        arrivals((48.8, 2.3), 50_000.0),
        vec!["Neanderthals and early Homo sapiens · Europe"]
    );
    assert_eq!(
        arrivals((51.40, 84.68), 50_000.0),
        vec!["Neanderthals and Denisovans · Altai and Central Asia"]
    );
    assert_eq!(
        arrivals((-8.53, 120.44), 50_000.0),
        vec!["Homo floresiensis · Flores"]
    );
    // Sahul keeps its chronology arrival caption at 50 ka without duplication.
    let sahul = arrivals(LAKE_MUNGO, 50_000.0);
    assert!(
        sahul.iter().any(|t| t.contains("First Australians")),
        "{sahul:?}"
    );
    assert!(
        !sahul.iter().any(|t| t.contains("Early Homo sapiens")),
        "{sahul:?}"
    );
    // 21 ka and Present emit no hominin captions.
    assert!(
        arrivals((48.8, 2.3), 21_000.0)
            .iter()
            .all(|t| !t.contains("Neanderthal"))
    );
    assert!(arrivals((48.8, 2.3), 0.0).is_empty());
}
