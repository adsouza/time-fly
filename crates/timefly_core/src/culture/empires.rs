//! Empires' conquests read as occupation: every land an empire held outside
//! its homeland reads "<empire> occupation" while the empire held it (Tony,
//! 16 December 2026, "every conquest, every era"). The borders are
//! Cliopatria's (Seshat Global History Databank, CC BY 4.0), baked onto a
//! 0.1 degree grid by tools/bakers/bake_empires.py. See
//! data/culture/political/README.md.

use crate::deep_time::CalendarYear;
use serde::Deserialize;
use std::sync::LazyLock;

const OCCUPATION: &str = " occupation";

#[derive(Deserialize)]
struct Baked {
    resolution: f64,
    empires: Vec<Grid>,
}

/// One empire's grid: each cell holds an index into `runs`, the year ranges
/// (Cliopatria's whole years, BCE negative, both ends inclusive) in which
/// the cell's centre lay inside the empire. `rle` pairs an index with a
/// count of cells, row by row from the south-west corner (`x0`, `y0`).
#[derive(Deserialize)]
struct Grid {
    occupier: String,
    x0: i32,
    y0: i32,
    width: i32,
    runs: Vec<Vec<[i32; 2]>>,
    rle: Vec<u32>,
}

struct Empire {
    grid: Grid,
    /// The cell number at which each run-length entry ends, for a binary search.
    ends: Vec<u32>,
    height: i32,
}

static EMPIRES: LazyLock<(f64, Vec<Empire>)> = LazyLock::new(|| {
    let baked: Baked = serde_json::from_str(include_str!(
        "../../../../data/culture/political/empires.json"
    ))
    .expect("baked empire borders");
    let empires = baked
        .empires
        .into_iter()
        .map(|grid| {
            let mut end = 0;
            let ends: Vec<u32> = grid
                .rle
                .chunks(2)
                .map(|pair| {
                    end += pair[1];
                    end
                })
                .collect();
            let height = (end / grid.width as u32) as i32;
            Empire { grid, ends, height }
        })
        .collect();
    (baked.resolution, empires)
});

/// A Cliopatria year (negative BCE, no year zero) as the game's
/// astronomical year, in which 1 BCE is year 0.
fn astronomical(cliopatria: i32) -> f64 {
    CalendarYear::from_chronology(cliopatria).map_or(0., |y| f64::from(y.0))
}

impl Empire {
    fn cell_runs(&self, x: i32, y: i32) -> &[[i32; 2]] {
        if x < 0 || y < 0 || x >= self.grid.width || y >= self.height {
            return &[];
        }
        let cell = (y * self.grid.width + x) as u32;
        let entry = self.ends.partition_point(|&end| end <= cell);
        &self.grid.runs[self.grid.rle[entry * 2] as usize]
    }

    /// The year ranges at a point. A point in a cell the borders never
    /// covered, as a harbour town whose cell centre lies at sea, takes a
    /// neighbouring cell's.
    fn runs(&self, lon: f64, lat: f64, resolution: f64) -> &[[i32; 2]] {
        let x = (lon / resolution).floor() as i32 - self.grid.x0;
        let y = (lat / resolution).floor() as i32 - self.grid.y0;
        let own = self.cell_runs(x, y);
        if !own.is_empty() {
            return own;
        }
        [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ]
        .into_iter()
        .map(|(dx, dy)| self.cell_runs(x + dx, y + dy))
        .find(|runs| !runs.is_empty())
        .unwrap_or_default()
    }

    /// The start of the run that holds `year`, as an astronomical year.
    fn began(&self, lon: f64, lat: f64, year: YearCe, resolution: f64) -> Option<YearCe> {
        self.runs(lon, lat, resolution)
            .iter()
            .map(|&[from, to]| (astronomical(from), astronomical(to) + 1.))
            .find(|&(from, until)| from <= year.0 && year.0 < until)
            .map(|(from, _)| YearCe(from))
    }
}

use crate::deep_time::YearCe;

/// An empire's homeland in an era: lands there never read occupation.
struct Homeland {
    occupier: &'static str,
    from: YearCe,
    until: YearCe,
    outline: &'static [[f64; 2]],
}

const ALWAYS: (YearCe, YearCe) = (YearCe::NEG_INFINITY, YearCe::INFINITY);

const fn home(
    occupier: &'static str,
    (from, until): (YearCe, YearCe),
    outline: &'static [[f64; 2]],
) -> Homeland {
    Homeland {
        occupier,
        from,
        until,
        outline,
    }
}

const fn rect(w: f64, s: f64, e: f64, n: f64) -> [[f64; 2]; 4] {
    [[w, s], [e, s], [e, n], [w, n]]
}

const AKKAD: [[f64; 2]; 4] = rect(43.5, 32.3, 45.5, 33.8);
const ASSYRIA: [[f64; 2]; 4] = rect(42.5, 35.0, 44.5, 37.2);
const CARTHAGE: [[f64; 2]; 4] = rect(8.8, 35.3, 11.2, 37.4);
const PERSIS: [[f64; 2]; 4] = rect(50.5, 27.5, 55.5, 31.5);
const MACEDONIA: [[f64; 2]; 4] = rect(20.8, 39.8, 24.2, 41.6);
const MAGADHA: [[f64; 2]; 4] = rect(83.3, 24.3, 88.3, 27.5);
const PARTHIA: [[f64; 2]; 4] = rect(55.0, 35.0, 61.5, 38.5);
const IFRIQIYA: [[f64; 2]; 4] = rect(7.5, 33.0, 11.6, 37.4);
const MONGOLIA: [[f64; 2]; 4] = rect(87.0, 41.5, 120.0, 52.5);
const TRANSOXIANA: [[f64; 2]; 4] = rect(63.0, 37.5, 70.5, 42.5);
const KABUL: [[f64; 2]; 4] = rect(67.5, 33.5, 71.5, 35.8);
const MEXICO_VALLEY: [[f64; 2]; 4] = rect(-99.5, 19.0, -98.6, 20.0);
const CUSCO: [[f64; 2]; 4] = rect(-72.5, -14.0, -71.3, -13.0);
/// Greece and Thrace, with Crete.
const GREECE_THRACE: [[f64; 2]; 4] = rect(19.3, 34.8, 29.0, 43.0);

/// The Italian peninsula, without Sicily, Sardinia and Corsica.
const ITALY: &[[f64; 2]] = &[
    [6.6, 44.0],
    [7.5, 46.5],
    [10.5, 47.1],
    [13.9, 46.6],
    [13.8, 45.6],
    [12.3, 44.2],
    [14.3, 42.3],
    [16.2, 41.9],
    [18.6, 40.4],
    [17.1, 39.9],
    [16.6, 38.0],
    [15.6, 37.9],
    [15.6, 38.3],
    [15.9, 39.6],
    [15.0, 40.2],
    [12.5, 41.6],
    [11.0, 42.4],
    [10.3, 43.5],
    [9.0, 44.3],
    [7.5, 43.8],
];

const ANATOLIA: &[[f64; 2]] = &[
    [26.0, 40.5],
    [29.0, 41.3],
    [31.0, 41.3],
    [35.0, 42.1],
    [41.6, 41.6],
    [43.5, 41.1],
    [44.8, 39.7],
    [44.3, 37.3],
    [42.3, 37.1],
    [40.0, 36.9],
    [38.0, 36.8],
    [36.6, 36.8],
    [36.1, 36.0],
    [34.0, 36.2],
    [32.0, 36.0],
    [29.5, 36.1],
    [27.2, 36.9],
    [26.2, 38.5],
];

const ARABIA: &[[f64; 2]] = &[
    [34.5, 28.0],
    [35.0, 29.5],
    [37.5, 30.5],
    [39.0, 32.0],
    [42.0, 31.5],
    [46.5, 29.1],
    [48.0, 29.5],
    [48.5, 28.0],
    [51.5, 24.0],
    [56.5, 26.5],
    [60.0, 22.5],
    [52.0, 16.0],
    [43.5, 12.5],
    [42.5, 15.0],
    [39.0, 21.0],
    [36.5, 26.0],
];

const EGYPT: &[[f64; 2]] = &[
    [24.7, 31.6],
    [29.0, 30.9],
    [32.3, 31.4],
    [34.2, 31.32],
    [34.9, 29.5],
    [34.0, 26.5],
    [36.0, 22.0],
    [24.7, 22.0],
];

/// Syria, Lebanon, Palestine, Jordan and Iraq below the Kurdish hills, the
/// Arab caliphates' lands outside Arabia.
const LEVANT_IRAQ: &[[f64; 2]] = &[
    [34.2, 31.32],
    [35.1, 33.1],
    [35.6, 34.5],
    [35.9, 35.5],
    [35.8, 36.3],
    [36.6, 36.8],
    [38.0, 36.8],
    [40.0, 36.9],
    [41.5, 36.6],
    [42.5, 36.4],
    [43.3, 36.2],
    [44.0, 35.4],
    [45.3, 34.3],
    [46.2, 33.3],
    [47.5, 32.3],
    [48.0, 31.0],
    [48.6, 29.95],
    [47.7, 29.3],
    [46.5, 29.1],
    [42.0, 31.5],
    [39.0, 32.0],
    [37.5, 30.5],
    [35.0, 29.5],
    [34.9, 29.5],
];

/// The Maghreb from Cyrenaica to the Atlantic, north of the Sahara.
const MAGHREB: &[[f64; 2]] = &[
    [-13.2, 27.7],
    [-9.8, 29.6],
    [-9.6, 30.4],
    [-9.8, 31.4],
    [-8.5, 33.3],
    [-6.8, 34.1],
    [-5.9, 35.8],
    [-5.3, 35.9],
    [-2.2, 35.1],
    [1.0, 36.5],
    [3.0, 36.9],
    [8.6, 36.95],
    [10.3, 37.3],
    [11.1, 36.9],
    [10.3, 34.3],
    [11.2, 33.2],
    [13.2, 32.9],
    [15.3, 32.3],
    [19.9, 30.9],
    [20.1, 32.2],
    [22.5, 32.8],
    [25.0, 31.7],
    [25.0, 29.0],
    [16.0, 29.0],
    [10.0, 30.0],
    [3.0, 30.0],
    [-2.0, 29.5],
    [-8.7, 27.7],
];

/// The Iranian plateau.
pub(super) const IRAN: &[[f64; 2]] = &[
    [44.0, 39.5],
    [48.0, 38.5],
    [54.0, 37.5],
    [61.0, 36.8],
    [61.5, 31.0],
    [61.8, 25.2],
    [57.0, 25.6],
    [54.0, 26.6],
    [50.5, 29.5],
    [48.6, 30.2],
    [47.5, 31.5],
    [45.5, 33.9],
    [44.5, 35.5],
    [44.0, 37.5],
];

/// Manchuria with the Amur and Ussuri lands (Primorye), the Jurchens' home.
const MANCHURIA: &[[f64; 2]] = &[
    [119.0, 40.5],
    [121.5, 40.8],
    [124.2, 39.8],
    [128.0, 41.9],
    [130.6, 42.4],
    [133.0, 42.7],
    [136.0, 44.0],
    [140.5, 48.5],
    [141.0, 52.5],
    [135.0, 54.5],
    [127.5, 53.5],
    [121.0, 53.3],
    [119.5, 50.3],
    [119.5, 47.0],
    [117.8, 45.0],
];

/// China proper, the eighteen provinces inside the Great Wall with Hainan
/// (not Taiwan, Tibet, Kokonor, Xinjiang, Mongolia or Manchuria). The
/// Republic and the People's Republic both count the Yuan and the Qing as
/// Chinese dynasties, so their rule here is not occupation (Tony, 16
/// December 2026, "be consistent").
const CHINA_PROPER: &[[f64; 2]] = &[
    [97.5, 24.2],
    [98.9, 23.2],
    [99.2, 22.1],
    [100.2, 21.4],
    [101.7, 21.1],
    [102.4, 22.5],
    [103.5, 22.6],
    [104.5, 22.8],
    [105.5, 23.2],
    [106.7, 22.8],
    [106.6, 22.0],
    [107.9, 21.3],
    [108.3, 18.0],
    [111.3, 18.0],
    [111.5, 20.2],
    [112.5, 21.4],
    [114.5, 22.0],
    [116.5, 22.6],
    [117.8, 23.3],
    [118.9, 24.3],
    [119.8, 25.3],
    [120.1, 26.6],
    [121.2, 27.8],
    [122.4, 29.5],
    [122.6, 31.0],
    [121.5, 32.5],
    [120.5, 34.5],
    [122.8, 36.8],
    [122.8, 37.6],
    [120.5, 38.2],
    [120.0, 39.8],
    [119.6, 40.1],
    [117.8, 40.7],
    [116.5, 41.0],
    [115.0, 40.9],
    [114.0, 40.6],
    [113.3, 40.4],
    [111.2, 39.6],
    [109.7, 38.6],
    [108.0, 37.7],
    [107.0, 37.8],
    [106.5, 39.3],
    [105.8, 38.9],
    [103.5, 38.8],
    [102.5, 39.2],
    [100.0, 40.0],
    [97.5, 40.8],
    [94.5, 41.0],
    [93.5, 40.0],
    [95.0, 39.3],
    [98.0, 38.8],
    [100.3, 37.0],
    [101.0, 35.8],
    [103.5, 33.0],
    [102.6, 31.5],
    [102.3, 29.5],
    [101.3, 28.2],
    [100.2, 27.8],
    [99.0, 28.6],
    [98.6, 27.5],
    [98.6, 25.8],
];

/// The ruling people's own lands, which never read occupation. Seleucid
/// and Ptolemaic (Macedonian dynasties), Seljuk and Delhi Sultanate rulers
/// came from outside every land they held, so they have none.
const HOMELANDS: &[Homeland] = &[
    home("Akkadian", ALWAYS, &AKKAD),
    home("Assyrian", ALWAYS, &ASSYRIA),
    home("Carthaginian", ALWAYS, &CARTHAGE),
    home("Achaemenid", ALWAYS, &PERSIS),
    home("Macedonian", ALWAYS, &MACEDONIA),
    home("Mauryan", ALWAYS, &MAGADHA),
    home("Parthian", ALWAYS, &PARTHIA),
    // Rome's homeland is Italy until the West fell in 476; from the
    // division in 395 the East's Greek lands are Constantinople's own.
    home("Roman", (YearCe::NEG_INFINITY, YearCe(476.7)), ITALY),
    home("Roman", (YearCe(395.), YearCe::INFINITY), &GREECE_THRACE),
    home("Roman", (YearCe(395.), YearCe::INFINITY), ANATOLIA),
    home("Sasanian", ALWAYS, &PERSIS),
    home("Rashidun", ALWAYS, ARABIA),
    home("Umayyad", ALWAYS, ARABIA),
    home("Abbasid", ALWAYS, ARABIA),
    home("Fatimid", ALWAYS, &IFRIQIYA),
    // The caliphates' states became their people's own where the people
    // took their language and faith (Tony, 17 December 2026): Syria, Iraq,
    // Egypt and the Maghreb.
    home("Rashidun", ALWAYS, LEVANT_IRAQ),
    home("Rashidun", ALWAYS, EGYPT),
    home("Rashidun", ALWAYS, MAGHREB),
    home("Umayyad", ALWAYS, LEVANT_IRAQ),
    home("Umayyad", ALWAYS, EGYPT),
    home("Umayyad", ALWAYS, MAGHREB),
    home("Abbasid", ALWAYS, LEVANT_IRAQ),
    home("Abbasid", ALWAYS, EGYPT),
    home("Abbasid", ALWAYS, MAGHREB),
    home("Fatimid", ALWAYS, LEVANT_IRAQ),
    home("Fatimid", ALWAYS, EGYPT),
    home("Fatimid", ALWAYS, MAGHREB),
    home("Mongol", ALWAYS, &MONGOLIA),
    // The Yuan from Kublai's proclamation of 1271; the Mongol conquest of
    // the north before it reads occupation.
    home("Mongol", (YearCe(1271.), YearCe::INFINITY), CHINA_PROPER),
    home("Mamluk", ALWAYS, EGYPT),
    home("Timurid", ALWAYS, &TRANSOXIANA),
    home("Ottoman", ALWAYS, ANATOLIA),
    home("Safavid", ALWAYS, IRAN),
    home("Mughal", ALWAYS, &KABUL),
    home("Qing", ALWAYS, MANCHURIA),
    home("Qing", ALWAYS, CHINA_PROPER),
    home("Aztec", ALWAYS, &MEXICO_VALLEY),
    home("Inca", ALWAYS, &CUSCO),
];

/// Names for a dynasty at home where the survey has no line for it: the
/// survey has no Yuan, so China proper would otherwise read nothing.
const HOME_NAMES: &[(Homeland, &str)] = &[(
    home("Mongol", (YearCe(1271.), YearCe::INFINITY), CHINA_PROPER),
    "Great Yuan",
)];

pub(super) fn inside(outline: &[[f64; 2]], lon: f64, lat: f64) -> bool {
    let mut inside = false;
    let mut j = outline.len() - 1;
    for (i, &[x, y]) in outline.iter().enumerate() {
        let [u, v] = outline[j];
        if (y > lat) != (v > lat) && lon < x + (u - x) * (lat - y) / (v - y) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

impl Homeland {
    fn covers(&self, lon: f64, lat: f64, year: YearCe) -> bool {
        self.from <= year && year < self.until && inside(self.outline, lon, lat)
    }
}

fn at_home(occupier: &str, lon: f64, lat: f64, year: YearCe) -> bool {
    HOMELANDS
        .iter()
        .any(|h| h.occupier == occupier && h.covers(lon, lat, year))
}

/// The dynasty's own name at home, while its empire holds the point.
fn home_name(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
    HOME_NAMES
        .iter()
        .find(|(h, _)| h.covers(lon, lat, year) && began(h.occupier, lon, lat, year).is_some())
        .map(|&(_, name)| name)
}

/// Kandahar changed hands with the Mughal–Safavid wars, and the borders, which pass by the city,
/// leave it Mughal to 1740: Abbas I took it in 1622, its governor gave it to Shah Jahan in 1638,
/// Abbas II took it back in 1649, and the Hotaks threw the Safavids out in 1709. `None` elsewhere
/// and in other years; `Some(None)` while no empire held it.
#[expect(clippy::option_option, reason = "no correction here, or no empire")]
fn kandahar(lon: f64, lat: f64, year: YearCe) -> Option<Option<(&'static str, YearCe)>> {
    const HOLDERS: &[(Option<&str>, f64, f64)] = &[
        (Some("Safavid"), 1622., 1638.),
        (Some("Mughal"), 1638., 1649.),
        (Some("Safavid"), 1649., 1709.),
        (None, 1709., 1738.),
    ];
    if !(65.2..66.3).contains(&lon) || !(31.2..32.1).contains(&lat) {
        return None;
    }
    HOLDERS
        .iter()
        .find(|&&(_, from, until)| (from..until).contains(&year.0))
        .map(|&(who, from, _)| who.map(|who| (who, YearCe(from))))
}

/// Lands an empire had lost by a year the borders still give it, as (occupier, outline, from,
/// until): the empire doesn't hold them in those years.
const LOST: &[(&str, &[[f64; 2]], YearCe, YearCe)] = &[
    // The caliph al-Muqtafi held Iraq against the last Seljuk siege of Baghdad, in 1157, the year
    // Sanjar died.
    ("Seljuk", &SELJUK_IRAQ, YearCe(1157.), YearCe(1258.)),
    // The Khwarazmshah Tekish killed the last Seljuk of Iran, Tughril III, at Rayy in 1194.
    ("Seljuk", IRAN, YearCe(1194.), YearCe::INFINITY),
    // Babur took Delhi and Agra in 1526, and the Ottomans Diyarbakır in 1515.
    (
        "Delhi Sultanate",
        &HINDUSTAN,
        YearCe(1526.),
        YearCe::INFINITY,
    ),
    ("Safavid", &DIYAR_BAKR, YearCe(1516.), YearCe::INFINITY),
    // The treaty of 1590 gave the Ottomans Azerbaijan and Luristan, but not these three towns.
    ("Ottoman", &HAMADAN, YearCe(1588.), YearCe(1609.)),
    ("Ottoman", &KERMANSHAH, YearCe(1588.), YearCe(1609.)),
    ("Ottoman", &GILAN, YearCe(1588.), YearCe(1609.)),
];

const SELJUK_IRAQ: [[f64; 2]; 4] = rect(42.5, 29.5, 48.5, 34.8);
const HINDUSTAN: [[f64; 2]; 4] = rect(65.0, 20.0, 92.0, 35.0);
const DIYAR_BAKR: [[f64; 2]; 4] = rect(38.5, 37.0, 42.0, 39.0);
const HAMADAN: [[f64; 2]; 4] = rect(48.0, 34.4, 49.2, 35.3);
const KERMANSHAH: [[f64; 2]; 4] = rect(46.6, 33.9, 47.6, 34.8);
const GILAN: [[f64; 2]; 4] = rect(48.8, 36.7, 50.6, 38.0);

fn lost(occupier: &str, lon: f64, lat: f64, year: YearCe) -> bool {
    LOST.iter().any(|&(who, outline, from, until)| {
        who == occupier && from <= year && year < until && inside(outline, lon, lat)
    })
}

/// The empire holding a point outside its homeland, with the start of its
/// run there. Where two borders overlap the later conqueror holds it.
pub(crate) fn holder(lon: f64, lat: f64, year: YearCe) -> Option<(&'static str, YearCe)> {
    if let Some(held) = kandahar(lon, lat, year) {
        return held;
    }
    let (resolution, empires) = &*EMPIRES;
    empires
        .iter()
        .filter_map(|e| {
            let began = e.began(lon, lat, year, *resolution)?;
            let occupier = e.grid.occupier.as_str();
            (!at_home(occupier, lon, lat, year) && !lost(occupier, lon, lat, year))
                .then_some((occupier, began))
        })
        .max_by(|a, b| a.1.total_cmp(b.1))
}

/// When `occupier`'s run at a point began, from its borders.
pub(super) fn began(occupier: &str, lon: f64, lat: f64, year: YearCe) -> Option<YearCe> {
    let (resolution, empires) = &*EMPIRES;
    empires
        .iter()
        .find(|e| e.grid.occupier == occupier)?
        .began(lon, lat, year, *resolution)
}

/// Words in a survey name for the empire itself ("Ottoman Empire").
const STATE_WORDS: &[&str] = &[
    "Empire",
    "Caliphate",
    "Sultanate",
    "Dynasty",
    "Kingdom",
    "Khanate",
    "Horde",
];

/// The survey's own name for an empire, which the occupation replaces.
/// The empire's own name goes, and so does another baked empire's where the
/// survey's border and Cliopatria's disagree (the survey's Parthians hold
/// Babylon a century before Cliopatria's).
pub(super) fn names_empire(label: &str) -> bool {
    let (_, empires) = &*EMPIRES;
    !label.starts_with("Holy Roman")
        && empires.iter().any(|e| {
            let occupier = e.grid.occupier.as_str();
            label == occupier
                || (label.contains(occupier) && STATE_WORDS.iter().any(|w| label.contains(w)))
        })
}

/// Name the empire holding a conquered land in its line, unless the line
/// already says who holds it (a colony, a settler state, an occupation row).
pub(super) fn with_empire(
    labels: Vec<String>,
    (lon, lat, year): (f64, f64, YearCe),
) -> Vec<String> {
    if super::settler::says_who_holds(&labels) || labels.iter().any(|l| l.ends_with(" partition")) {
        return labels;
    }
    let Some((occupier, _)) = holder(lon, lat, year) else {
        return or_home_name(labels, (lon, lat, year));
    };
    let mut labels: Vec<String> = labels.into_iter().filter(|l| !names_empire(l)).collect();
    labels.push(format!("{occupier}{OCCUPATION}"));
    labels
}

fn or_home_name(labels: Vec<String>, (lon, lat, year): (f64, f64, YearCe)) -> Vec<String> {
    match home_name(lon, lat, year) {
        Some(name) if labels.is_empty() => vec![name.to_owned()],
        _ => labels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(lon: f64, lat: f64, year: YearCe) -> Option<&'static str> {
        holder(lon, lat, year).map(|(o, _)| o)
    }

    #[test]
    fn every_homeland_names_a_baked_empire() {
        let (_, empires) = &*EMPIRES;
        for h in HOMELANDS {
            assert!(
                empires.iter().any(|e| e.grid.occupier == h.occupier),
                "{}",
                h.occupier
            );
        }
        for e in empires {
            let cells: u32 = e.grid.rle.chunks(2).map(|p| p[1]).sum();
            assert_eq!(cells as i32, e.grid.width * e.height, "{}", e.grid.occupier);
        }
    }

    #[test]
    fn conquered_lands_read_their_empire_and_homelands_do_not() {
        // Jerusalem under Rome and the Ottomans; the Umayyad caliphate's
        // state became its people's own.
        assert_eq!(who(35.23, 31.78, YearCe(100.)), Some("Roman"));
        assert_eq!(who(35.23, 31.78, YearCe(700.)), None);
        // Isfahan under the Umayyads stays occupation.
        assert_eq!(who(51.67, 32.65, YearCe(700.)), Some("Umayyad"));
        assert_eq!(who(35.23, 31.78, YearCe(1700.)), Some("Ottoman"));
        // Rome itself, Mecca, Cusco and Tenochtitlan are homelands.
        assert_eq!(who(12.48, 41.89, YearCe(100.)), None);
        assert_eq!(who(39.83, 21.42, YearCe(700.)), None);
        assert_eq!(who(-71.97, -13.53, YearCe(1500.)), None);
        assert_eq!(who(-99.13, 19.43, YearCe(1500.)), None);
        // Quito under the Inca; Delhi under the Sultanate and the Mughals.
        assert_eq!(who(-78.47, -0.18, YearCe(1500.)), Some("Inca"));
        assert_eq!(who(77.21, 28.61, YearCe(1400.)), Some("Delhi Sultanate"));
        assert_eq!(who(77.21, 28.61, YearCe(1650.)), Some("Mughal"));
        // Kandahar between the Mughals and the Safavids, then the Hotaks'.
        assert_eq!(who(65.71, 31.61, YearCe(1600.)), Some("Mughal"));
        assert_eq!(who(65.71, 31.61, YearCe(1655.)), Some("Safavid"));
        assert_eq!(who(65.71, 31.61, YearCe(1720.)), None);
        // Baghdad after the Seljuks' last siege, Isfahan before and after Tughril III, and the
        // towns the treaty of 1590 left to the Safavids.
        assert_eq!(who(44.36, 33.31, YearCe(1100.)), Some("Seljuk"));
        assert_eq!(who(44.36, 33.31, YearCe(1200.)), None);
        assert_eq!(who(51.67, 32.65, YearCe(1180.)), Some("Seljuk"));
        assert_eq!(who(51.67, 32.65, YearCe(1200.)), None);
        assert_eq!(who(48.51, 34.80, YearCe(1600.)), None);
        assert_eq!(who(47.06, 34.31, YearCe(1600.)), None);
        assert_eq!(who(49.58, 37.28, YearCe(1600.)), None);
        assert_eq!(who(46.29, 38.08, YearCe(1600.)), Some("Ottoman"));
        // China proper is the Yuan's and the Qing's own; Tibet, Xinjiang,
        // Mongol lands beyond the Wall and Taiwan are not.
        assert_eq!(who(116.4, 39.9, YearCe(1260.)), Some("Mongol"));
        assert_eq!(who(116.4, 39.9, YearCe(1300.)), None);
        assert_eq!(who(116.4, 39.9, YearCe(1700.)), None);
        assert_eq!(who(102.71, 25.04, YearCe(1776.)), None);
        assert_eq!(who(91.13, 29.65, YearCe(1300.)), Some("Mongol"));
        assert_eq!(who(91.13, 29.65, YearCe(1857.)), Some("Qing"));
        assert_eq!(who(87.62, 43.83, YearCe(1776.)), Some("Qing"));
        assert_eq!(who(111.67, 40.82, YearCe(1776.)), Some("Qing"));
        assert_eq!(who(121.56, 25.04, YearCe(1776.)), Some("Qing"));
        // Present: every empire has ended.
        assert_eq!(who(35.23, 31.78, YearCe(2026.)), None);
    }

    #[test]
    fn the_occupier_replaces_the_empires_own_name() {
        let labels = vec!["Province of Judaea".to_owned(), "Roman Empire".to_owned()];
        assert_eq!(
            with_empire(labels, (35.23, 31.78, YearCe(100.))),
            ["Province of Judaea", "Roman occupation"]
        );
        assert_eq!(
            with_empire(vec![], (116.4, 39.9, YearCe(1300.))),
            ["Great Yuan"]
        );
        assert!(with_empire(vec![], (116.4, 39.9, YearCe(1500.))).is_empty());
        let held = vec!["British occupation".to_owned()];
        assert_eq!(
            with_empire(held.clone(), (35.23, 31.78, YearCe(1920.))),
            held
        );
    }
}
