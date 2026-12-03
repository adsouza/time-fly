//! D5's caption rules (Task 6), on the shipped chronology, regions and stops.

use proptest::prelude::*;

use super::*;
use crate::deep_time::{StopCatalog, YearsBp};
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
            assert_eq!(c.entry, mantenos);
            assert_eq!(c.text, "Manteños Guancavilcas · Andes · began 850 CE");
        }
        other => panic!("{other:?}"),
    }

    // A long jump crosses it too, though 1000 CE is outside the window: Chimú (900 CE) is the
    // nearer date, so it goes first.
    let mut far = Fly::new(ECUADOR_COAST, ce(750.0), false);
    far.step(0.1);
    far.age = ce(1000.0);
    let shown: Vec<EntryId> = far.shows_over(20.0).iter().map(|c| c.entry).collect();
    assert_eq!(shown, vec![entry("andes-chimu-ce900"), mantenos]);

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
        Some("Harappa · India · for 350 years, since 2610 BCE")
    );
    // At Harappa's own stop it simply began.
    let mut at_start = Fly::new(MOHENJO_DARO, bce(2610.0), true);
    assert_eq!(
        at_start.texts_over(1.0),
        vec!["Harappa · India · began 2610 BCE".to_string()]
    );
    // On the globe there is no arrival caption.
    let mut globe = Fly::new(MOHENJO_DARO, bce(2260.0), false);
    assert!(globe.shows_over(10.0).is_empty());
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
    let ages: Vec<f64> = ago
        .iter()
        .map(|c| chron().get(c.entry).game_age.0)
        .collect();
    assert!(
        ages.windows(2).all(|w| w[0] >= w[1]),
        "oldest first: {ages:?}"
    );
    let levant: Vec<&str> = ago
        .iter()
        .filter(|c| chron().get(c.entry).polygon == "levant")
        .map(|c| c.text.as_str())
        .collect();
    assert_eq!(
        levant,
        vec![
            "End of Israel · Levant · 189 years ago, 609 BCE",
            "Babylonians arrive · Levant · 177 years ago, 597 BCE",
            "Tyre surrenders · Levant · 152 years ago, 572 BCE",
            "Persians arrive · Levant · 119 years ago, 539 BCE",
        ]
    );
    for c in &ago {
        let age = chron().get(c.entry).game_age.0;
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

    // At the 2976 BCE snapshot near Mohenjo-daro: the culture, then the wheel 25 years before.
    let mut india = Fly::new(MOHENJO_DARO, YearsBp(5000.0), true);
    let texts = india.texts_over(20.0);
    assert!(
        texts.contains(&"Wheels · India · 25 years ago, by 3000 BCE".to_string()),
        "{texts:?}"
    );
}

#[test]
fn deep_prehistory_captions_at_the_snapshots() {
    let mut fly = Fly::new(LAKE_MUNGO, YearsBp(21_000.0), true);
    let texts = fly.texts_over(30.0);
    assert!(
        texts.contains(
            &"Lake Mungo burials · Australia · about 21,000 years ago, 40,000 BCE".to_string()
        ),
        "{texts:?}"
    );
    assert_eq!(
        texts.first().map(String::as_str),
        Some("First Australians · Australia · for about 29,000 years, since 48,000 BCE")
    );
}

#[test]
fn one_caption_at_a_time_by_priority() {
    // Sumer, Caral and Yamnaya share 3300 BCE: only the polygon holding the point shows.
    for (place, want) in [
        (URUK, "mesopotamia-sumer-bce3300"),
        (LIMA, "andes-caral-bce3300"),
    ] {
        let mut fly = Fly::new(place, bce(3310.0), false);
        fly.step(0.1);
        fly.age = bce(3300.0);
        let first = fly.shows_over(CAPTION_TOTAL_S - 0.5);
        assert_eq!(
            first.iter().map(|c| c.entry).collect::<Vec<_>>(),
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
fn a_place_outside_every_polygon_never_captions() {
    for stop in StopCatalog::shipped().stops() {
        for in_region in [false, true] {
            let mut fly = Fly::new(SOUTH_ATLANTIC, stop.age, in_region);
            assert!(fly.shows_over(1.0).is_empty(), "at {:?}", stop.age);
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
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn no_caption_before_its_date(
        pick in 0usize..278,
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
        for c in fly.shows_over(8.0) {
            prop_assert!(chron().get(c.entry).game_age.0 >= from.0 - 0.5, "{c:?} at {from:?}");
        }
        fly.age = to;
        for c in fly.shows_over(16.0) {
            prop_assert!(chron().get(c.entry).game_age.0 >= to.0 - 0.5, "{c:?} at {to:?}");
        }
    }
}
