//! The tables that date cultures, rulers, plans and houses, held against each other over every
//! listed city at every stop of the slider: a culture and a ruler nobody has checked together, a
//! plan built of houses it never had, or a dated entry no stop shows, fails here.
//!
//! - **Pairs** (`agreement_pairs.tsv`): each caption's culture and the ruler its survey line names
//!   last, where the two names differ, once someone has found them to agree: one state's two names
//!   or a province of it (`same`), or a people under another's rule (`under`). A new pair is either a
//!   mistake in one of the tables or a line to add; one no city shows any more is a line to drop.
//! - **Houses** (`HOUSES`): the building families each city plan is built of.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::{Style, Tier, coverage, layout, recorded, styles};
use crate::culture::political::{CaptionTile, cell};
use crate::culture::{Chronology, EntryId, EntryKind, Regions, culture_at, dated_rows, span_of};
use crate::deep_time::{StopCatalog, YearCe};

const PAIRS: &str = include_str!("agreement_pairs.tsv");

/// The families each plan is built of, over every listed city.
const HOUSES: &[(Style, &[&str])] = &[
    (
        Style::Castrum,
        &[
            "european-timber",
            "mediterranean-stone",
            "near-east-mud-brick",
        ],
    ),
    (
        Style::Colonial,
        &[
            "caribbean-timber",
            "european-timber",
            "georgian-brick",
            "mediterranean-stone",
            "pacific-colonial",
            "pueblo",
        ],
    ),
    (Style::Grid, &["indus"]),
    (
        Style::Hippodamian,
        &[
            "egyptian-mud-brick",
            "mediterranean-stone",
            "near-east-mud-brick",
        ],
    ),
    (
        Style::Homesteads,
        &[
            "african-forest",
            "african-homestead",
            "ethiopian-highland",
            "mediterranean-stone",
            "near-east-mud-brick",
        ],
    ),
    (
        Style::Kampong,
        &[
            "asian-stilts",
            "chinese-earth-timber",
            "southeast-asian-ground",
            "southeast-asian-town",
            "southeast-asian-town-ground",
        ],
    ),
    (Style::Lagoon, &["mediterranean-stone"]),
    (Style::Machi, &["chinese-earth-timber", "japanese-timber"]),
    (
        Style::Malagasy,
        &["malagasy-highland", "malagasy-highland-brick"],
    ),
    (
        Style::Medieval,
        &[
            "canal-brick",
            "east-slavic-khata",
            "european-timber",
            "european-town",
            "georgian-brick",
            "mediterranean-stone",
            "russian-izba",
        ],
    ),
    (
        Style::Medina,
        &[
            "egyptian-mud-brick",
            "mediterranean-stone",
            "near-east-mud-brick",
            "ottoman-timber",
            "south-asian-brick",
            "south-asian-brick-wet",
            "south-asian-village",
        ],
    ),
    (Style::Metro, &["metro"]),
    (
        Style::Modern,
        &["canal-brick", "european-town", "georgian-brick", "modern"],
    ),
    (Style::Packed, &["mediterranean-stone", "pueblo"]),
    (
        Style::Plaza,
        &[
            "american-adobe-stone",
            "eastern-woodlands",
            "north-american",
        ],
    ),
    (
        Style::Ring,
        &["african-homestead", "pacific-islands", "steppe-yurt"],
    ),
    (
        Style::Tell,
        &[
            "egyptian-mud-brick",
            "indus",
            "mediterranean-stone",
            "near-east-mud-brick",
            "south-asian-village",
        ],
    ),
    (Style::TempleTown, &["south-asian-village"]),
    (
        Style::Wards,
        &["asian-stilts", "chinese-earth-timber", "steppe-yurt"],
    ),
];

/// Entries whose culture came and went between two stops, kept for the crossfades and the flights
/// that pass their dates, and for the entries that name them.
const BETWEEN_STOPS: &[&str] = &[
    "andes-monte-verde-bce12500",
    "north-america-clovis-bce11050",
    "north-america-folsom-bce10800",
    "india-kot-diji-bce2800",
    "anatolia-phrygians-bce800",
    "mesopotamia-neo-babylonians-bce626",
    "china-qin-bce221",
    "china-sui-ce581",
    "frangistan-latin-empire-ce1204",
    "frangistan-kingdom-of-serbia-ce1217",
    "india-kingdom-of-dambadeniya-ce1220",
    "southeast-asia-singhasari-ce1222",
    "mesopotamia-ilkhanate-ce1258",
    "india-mughal-bijapur-ce1686",
    "india-mughal-tungabhadra-ce1686",
    "east-africa-omani-mombasa-ce1698",
];

/// Rows of the rulers' tables that fall between two stops: true, and there for a stop between
/// them (1857, 1929 and 1950 were added so), by table, name and first year.
const ROWS_BETWEEN_STOPS: &[(&str, i32)] = &[
    ("asia: China", 1937),
    ("atlantic: Mosquito Reserve", 1860),
    ("atlantic: Obock", 1862),
    ("atlantic: People's Republic of Mozambique", 1975),
    ("dated: Araucanía · Chilean occupation", 1862),
    ("dated: Kingdom of Kauaʻi", 1795),
    ("dated: Korea", 1945),
    ("dated: Korea · Soviet administration", 1945),
    ("dated: Korea · US military administration", 1945),
    ("dated: Mombasa · Omani rule", 1729),
    ("dated: Mombasa · Omani rule", 1837),
    ("dated: Mombasa · Portuguese rule", 1728),
    (
        "dated: Rēkohu · Ngāti Mutunga and Ngāti Tama occupation",
        1835,
    ),
    ("dated: Zimbabwe Rhodesia · unrecognised government", 1979),
];

/// One listed city at one stop.
struct Shown {
    place: String,
    /// The first caption's culture.
    culture: Option<String>,
    /// The last name of the ruler's line, without its dates.
    ruler: Option<String>,
    style: Style,
    family: &'static str,
}

fn shown() -> Vec<Shown> {
    let (chron, regions) = (Chronology::shipped(), Regions::shipped());
    let mut tiles: HashMap<(u16, u16), Option<CaptionTile>> = HashMap::new();
    let mut out = Vec::new();
    for stop in StopCatalog::shipped().stops() {
        for c in recorded::shipped_cities() {
            if c.people_at(stop.age).is_none() {
                continue;
            }
            let (x, y) = cell(c.lon_deg, c.lat_deg);
            let tile = tiles.entry((x, y)).or_insert_with(|| {
                let path = format!(
                    "{}/../timefly/assets/ohm-political/{x}-{y}.opm",
                    env!("CARGO_MANIFEST_DIR")
                );
                let bytes = std::fs::read(path).ok()?;
                Some(CaptionTile::decode(&bytes).expect("a caption tile"))
            });
            let ruler = tile.as_ref().and_then(|t| {
                t.at(c.lon_deg, c.lat_deg, stop.age.date(), "en", false)
                    .jurisdictions
                    .last()
                    .map(|line| line.split(" since ").next().unwrap_or(line).to_owned())
            });
            let culture = culture_at(chron, regions, c.centre, stop.age)
                .first()
                .map(|a| {
                    let e = chron.get(a.civilization);
                    e.label.as_ref().unwrap_or(&e.name).clone()
                });
            let style = styles::style_at(c.centre, stop.age, Tier::Town);
            out.push(Shown {
                place: format!("{} {:.0}", c.name, stop.age.calendar_year()),
                culture,
                ruler,
                style,
                family: coverage::family_at(c.centre, stop.age, Tier::Town, style),
            });
        }
    }
    out
}

/// Whether two names share a telling word: "Ottomans" and "Ottoman occupation" do, "Kingdom of
/// France" and "Kingdom of England" don't.
fn alike(a: &str, b: &str) -> bool {
    const PLAIN: &[&str] = &[
        "kingdom",
        "of",
        "the",
        "empire",
        "sultanate",
        "caliphate",
        "dynasty",
        "occupation",
        "state",
        "mandala",
        "and",
        "khanate",
        "emirate",
        "republic",
        "grand",
        "duchy",
        "principality",
        "great",
        "overlordship",
        "rule",
        "rulers",
        "confederacy",
        "culture",
        "civilization",
        "civilisation",
        "crown",
        "imamate",
        "upper",
        "lower",
        "eastern",
        "western",
        "northern",
        "southern",
    ];
    let words = |s: &str| -> BTreeSet<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty() && !PLAIN.contains(w))
            .map(|w| w.chars().take(5).collect())
            .collect()
    };
    !words(a).is_disjoint(&words(b))
}

#[test]
fn every_city_agrees_with_itself_at_every_stop() {
    let shown = shown();
    assert!(shown.len() > 12_000, "{} cities seen", shown.len());
    let known: BTreeSet<(&str, &str)> = PAIRS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| {
            let mut parts = l.split('\t');
            let (culture, ruler, why) = (parts.next(), parts.next(), parts.next());
            assert!(matches!(why, Some("same" | "under")), "{l}");
            (culture.expect("a culture"), ruler.expect("a ruler"))
        })
        .collect();
    let mut differ: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut houses = Vec::new();
    for s in &shown {
        if let (Some(c), Some(r)) = (&s.culture, &s.ruler)
            && !alike(c, r)
        {
            differ.entry((c, r)).or_insert(&s.place);
        }
        let built = HOUSES.iter().find(|(style, _)| *style == s.style);
        if !built.is_some_and(|(_, families)| families.contains(&s.family)) {
            houses.push(format!("{}: {:?} of {}", s.place, s.style, s.family));
        }
    }
    let new: Vec<String> = differ
        .iter()
        .filter(|(pair, _)| !known.contains(*pair))
        .map(|((c, r), place)| format!("{c}\t{r}\t({place})"))
        .collect();
    let gone: Vec<_> = known.iter().filter(|p| !differ.contains_key(*p)).collect();
    assert!(houses.is_empty(), "plans of the wrong houses: {houses:#?}");
    assert!(
        new.is_empty() && gone.is_empty(),
        "cultures and rulers nobody has checked together:\n{}\nno longer seen: {gone:#?}",
        new.join("\n")
    );
}

#[test]
fn a_stop_shows_every_dated_entry() {
    let stops: Vec<_> = StopCatalog::shipped()
        .stops()
        .iter()
        .map(|s| s.age)
        .collect();
    let chron = Chronology::shipped();
    let unseen: Vec<&str> = chron
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == EntryKind::Civilization)
        .filter(|(i, _)| {
            let span = span_of(chron, EntryId(*i));
            !stops.iter().any(|age| span.covers(*age))
        })
        .map(|(_, e)| e.id.as_str())
        .collect();
    let new: Vec<_> = unseen
        .iter()
        .filter(|id| !BETWEEN_STOPS.contains(id))
        .collect();
    let gone: Vec<_> = BETWEEN_STOPS
        .iter()
        .filter(|id| !unseen.contains(id))
        .collect();
    assert!(
        new.is_empty() && gone.is_empty(),
        "unseen: {new:#?}, seen: {gone:#?}"
    );

    let years: Vec<YearCe> = stops.iter().map(|age| age.date()).collect();
    let unseen: Vec<(String, i32)> = dated_rows()
        .into_iter()
        .flat_map(|(table, rows)| rows.into_iter().map(move |r| (table, r)))
        .filter(|(_, (_, from, until))| !years.iter().any(|y| from <= y && y < until))
        .map(|(table, (name, from, _))| (format!("{table}: {name}"), from.0.floor() as i32))
        .collect();
    let reviewed = |(name, from): &(String, i32)| ROWS_BETWEEN_STOPS.contains(&(name, *from));
    let new: Vec<_> = unseen.iter().filter(|row| !reviewed(row)).collect();
    assert!(new.is_empty(), "no stop shows {new:#?}");
    for &(name, from) in ROWS_BETWEEN_STOPS {
        let still = unseen.iter().any(|(n, y)| n == name && *y == from);
        assert!(still, "a stop shows {name} {from}, or it is gone");
    }
}

/// The commonest way of building among `houses`, form and material, and its share of them.
fn commonest(houses: &[layout::Building]) -> (String, f64) {
    use super::architecture::Design;
    let mut n: BTreeMap<(u16, u16), usize> = BTreeMap::new();
    for b in houses {
        *n.entry((b.form.0, b.material.0)).or_default() += 1;
    }
    let Some((&(form, material), &most)) = n.iter().max_by_key(|(_, n)| **n) else {
        return (String::new(), 0.0);
    };
    let name = Design::from_form(layout::FormId(form))
        .map_or_else(|| format!("form {form}"), |d| d.name().to_string());
    let share = most as f64 / houses.len() as f64;
    (format!("{name} in material {material}"), share)
}

/// Where most of the houses had a court of their own: the plan, the families that build it so,
/// and the years (CE) between which they do. Nowhere else may a town draw them: the courtyard
/// house was the first building in the game, the Harappan one, and any plan or kit that named no
/// house of its own used to get it.
const COURTYARDS: &[(Style, &[&str], [f64; 2])] = &[
    // Harappa, Mohenjo-daro and the towns of their plan.
    (Style::Grid, &["indus"], [-2700.0, -1850.0]),
    // The Indus towns before the planned streets and after them.
    (Style::Tell, &["indus"], [-3500.0, -1300.0]),
    // Mud-brick towns from Jericho to the Nubian Nile, Iran and India (Ur, Hattusa, Ujjain).
    (
        Style::Tell,
        &[
            "near-east-mud-brick",
            "egyptian-mud-brick",
            "mediterranean-stone",
            "south-asian-village",
        ],
        [-8000.0, 1950.0],
    ),
    // Greek, Punic and Hellenistic towns (Olynthus, Priene, Dura-Europos).
    (
        Style::Hippodamian,
        &[
            "near-east-mud-brick",
            "egyptian-mud-brick",
            "mediterranean-stone",
        ],
        [-850.0, 650.0],
    ),
    // Etruscan and Roman atrium houses and insulae, and Constantinople.
    (
        Style::Castrum,
        &[
            "near-east-mud-brick",
            "european-timber",
            "mediterranean-stone",
        ],
        [-630.0, 1450.0],
    ),
    // The Islamic town and the bazaar towns of India (havelis), until their modern streets.
    (
        Style::Medina,
        &[
            "near-east-mud-brick",
            "egyptian-mud-brick",
            "mediterranean-stone",
            "ottoman-timber",
            "african-round-house",
            "south-asian-village",
            "south-asian-brick",
            "south-asian-brick-wet",
        ],
        [640.0, 1950.0],
    ),
    // Brahmin row houses round a court (Kumbakonam, Thanjavur).
    (Style::TempleTown, &["south-asian-village"], [850.0, 1850.0]),
    // China's, Korea's and Vietnam's walled compounds, and the Chinese quarters of Mongolia.
    (
        Style::Wards,
        &["chinese-earth-timber", "steppe-yurt"],
        [-8000.0, 1950.0],
    ),
    // Tainan under the Dutch and the Zhengs.
    (Style::Kampong, &["chinese-earth-timber"], [1600.0, 1700.0]),
    // The steppe's few towns: Sarai, Astrakhan, Urga's temple courts.
    (Style::Ring, &["steppe-yurt"], [850.0, 1950.0]),
    // Apartment compounds round patios and the Andean kancha (Teotihuacan, Cuzco).
    (Style::Plaza, &["american-adobe-stone"], [-8000.0, 1550.0]),
    // Spanish and Portuguese America's patio houses.
    (Style::Colonial, &["mediterranean-stone"], [1500.0, 1950.0]),
    // Patio houses of Italy, Catalonia and Greece.
    (Style::Medieval, &["mediterranean-stone"], [500.0, 1500.0]),
];

/// The least share of a town's buildings that makes it a town of courtyard houses.
const COURTYARD_TOWN: f64 = 0.05;
/// The most of a small town's buildings that stand round courts, but for the Harappans' own.
const COURTYARD_MOST: f64 = 0.5;

/// The share of `buildings` that `family` draws round a court.
fn courtyard_share(family: &str, buildings: &[layout::Building]) -> f64 {
    static DRAWN: std::sync::LazyLock<BTreeSet<String>> = std::sync::LazyLock::new(|| {
        let kits: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/culture/kits.json")).unwrap();
        let families = kits["families"].as_array().unwrap().iter();
        families
            .filter(|f| match &f["meshes"]["courtyard_house"] {
                // Left out, the form draws its own mesh, and `flats` stand round a yard.
                serde_json::Value::Null => true,
                mesh => mesh == "courtyard_house" || mesh == "flats",
            })
            .map(|f| f["id"].as_str().unwrap().to_string())
            .collect()
    });
    if !DRAWN.contains(family) {
        return 0.0;
    }
    let courts = |b: &&layout::Building| b.form == layout::FORM_COURTYARD_HOUSE;
    buildings.iter().filter(courts).count() as f64 / buildings.len().max(1) as f64
}

/// Whether [`COURTYARDS`] has a town of `family` in `style` build round courts in `year`.
fn courtyards_belong(style: Style, family: &str, year: YearCe) -> bool {
    COURTYARDS.iter().any(|&(s, families, [from, until])| {
        s == style && families.contains(&family) && year >= YearCe(from) && year <= YearCe(until)
    })
}

/// No town anywhere, at any stop, has courtyard houses unless its people built them
/// ([`COURTYARDS`]), and none but the Harappans' has them for most of its houses: one market
/// town for each plan and family of each region, off the recorded cities (those:
/// `no_city_is_one_building_repeated`). The owner, 2026-12-28, on a Maryland town of them: "I
/// thought we had changed the code so that didn't silently become the default structure for
/// places that lacked their own one."
#[test]
fn courtyard_towns_stand_only_where_they_were_built() {
    use super::{KitId, Setting, Site, SiteOrigin};
    let regions = Regions::shipped();
    let grid = (-54..=72).step_by(2);
    let grid = grid.flat_map(|lat| (-180..180).step_by(2).map(move |lon| (lat, lon)));
    let places: Vec<_> = grid
        .map(|(lat, lon)| crate::geo::latlon_to_geo(f64::from(lat) + 0.3, f64::from(lon) + 0.3))
        .filter_map(|geo| Some((geo, *regions.containing(geo).first()?)))
        .collect();
    let mut seen = BTreeSet::new();
    let mut stray: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for stop in StopCatalog::shipped().stops() {
        let year = stop.age.date();
        for &(geo, region) in &places {
            let style = styles::style_at(geo, stop.age, Tier::MarketTown);
            let family = coverage::family_at(geo, stop.age, Tier::MarketTown, style);
            if family == "camps"
                || !seen.insert((region, format!("{style:?}"), family, stop.age.0.to_bits()))
            {
                continue;
            }
            let site = Site {
                origin: SiteOrigin::Documented(0),
                tier: Tier::MarketTown,
                kit: KitId(0),
                centre: crate::geo::geo_to_render(geo),
                seed: 137,
                buildings: 160,
                city: false,
                farming: false,
                platform_top_m: None,
                setting: Setting::OPEN,
                style,
                room_m: None,
            };
            let laid = super::architecture::regional_layout(&site, stop.age);
            let share = courtyard_share(family, &laid.buildings);
            if style != Style::Grid && share > COURTYARD_MOST {
                stray
                    .entry(format!(
                        "mostly {family} in {style:?}, {}",
                        regions.get(region).id
                    ))
                    .or_default()
                    .insert(format!("{year:?} {share:.2}"));
            }
            if share > COURTYARD_TOWN && !courtyards_belong(style, family, year) {
                stray
                    .entry(format!("{family} in {style:?}, {}", regions.get(region).id))
                    .or_default()
                    .insert(format!("{year:?} {share:.2}"));
            }
        }
    }
    assert!(seen.len() > 1_000, "{}", seen.len());
    assert!(stray.is_empty(), "{stray:#?}");
}

/// No recorded city of 20,000 people looks like one building repeated, near or far, at any stop
/// (Tony, 2026-12-23, on London in 1820 and then on Berlin: "Could there be a general fix for
/// this class of problem so we don't need to address it individually for each city?"). A new
/// kit family or street style without a mix of its own (`variety::ways`) fails here.
#[test]
fn no_city_is_one_building_repeated() {
    use super::city::{self, FabricDistrict as District};
    use super::{KitId, Setting, Site, SiteOrigin, europe};
    /// The most of a district's houses, and of its distant blocks, built one way.
    const HOUSES: f64 = 0.72;
    const BLOCKS: f64 = 0.8;
    // Rowhouses were built alike, and each takes its own stone or brick.
    use super::architecture::Design;
    let alike_by_design = [Design::Brownstone, Design::MarbleRowhouse].map(Design::name);
    let mut alike: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut read = 0;
    for stop in StopCatalog::shipped().stops() {
        let year = stop.age.date();
        if year < YearCe(1.0) {
            continue;
        }
        for c in recorded::shipped_cities() {
            if c.people_at(stop.age).is_none_or(|people| people < 20_000.0) {
                continue;
            }
            let style = styles::style_at(c.centre, stop.age, Tier::Town);
            let family = coverage::family_at(c.centre, stop.age, Tier::Town, style);
            let (main, lanes) = city::fabric::surfaces(style, year);
            let town = if style == Style::Metro {
                europe::kept_at(c.lat_deg, c.lon_deg, year)
            } else {
                europe::kind_at(c.lat_deg, c.lon_deg, year).filter(|k| k.family() == family)
            };
            // The present-day city's thinner districts, and its crowded ones.
            let densities: &[f32] = match style {
                Style::Metro | Style::Modern => &[120.0, 260.0],
                _ => &[200.0],
            };
            for &per_ha in densities {
                let d = District {
                    mask: (1 << 25) - 1,
                    core: 60,
                    cell_m: 100.0,
                    turn: 0.3,
                    per_ha,
                    main,
                    lanes,
                    temple: None,
                    bazaars: 0,
                    port: false,
                    carthage: false,
                    atlas: None,
                    play: None,
                    hospital: None,
                    school: None,
                    worship: None,
                    station: None,
                    water_tower: false,
                    // Africa's homesteads mix theirs by date (`africa::mix`).
                    homesteads: super::maya::lays_patios(style, c.centre),
                    // As `sites_in` lays the thinner outskirts from the 1950s on.
                    compact: matches!(style, Style::Metro | Style::Modern)
                        && !city::fabric::builds_garden_suburbs(&c.country)
                        && year >= city::fabric::GARDEN_SUBURBS_FROM_CE
                        && per_ha < city::fabric::DENSE_MIN_PER_HA
                        && town.is_none(),
                    town,
                };
                let site = Site {
                    origin: SiteOrigin::Fabric(d),
                    tier: Tier::Town,
                    kit: KitId(0),
                    centre: crate::geo::geo_to_render(c.centre),
                    seed: 137,
                    buildings: d.houses_wanted(style).round() as u32,
                    city: false,
                    farming: false,
                    platform_top_m: None,
                    setting: Setting::OPEN,
                    style,
                    room_m: None,
                };
                let laid = super::architecture::regional_layout(&site, stop.age);
                read += 1;
                let courts = courtyard_share(family, &laid.buildings);
                if courts > COURTYARD_TOWN && !courtyards_belong(style, family, year) {
                    alike
                        .entry(format!("{family} in {style:?}, courtyards"))
                        .or_default()
                        .push(format!("{} {year:?} {courts:.2}", c.name));
                }
                for (what, seen, most) in [
                    ("houses", &laid.buildings, HOUSES),
                    ("blocks", &laid.masses, BLOCKS),
                ] {
                    let (one, share) = commonest(seen);
                    if share > most && !alike_by_design.iter().any(|d| one.starts_with(d)) {
                        alike
                            .entry(format!("{family} in {style:?}, {what}: {one}"))
                            .or_default()
                            .push(format!("{} {year:?} {share:.2}", c.name));
                    }
                }
            }
        }
    }
    assert!(read > 10_000, "{read} districts read");
    let lines: Vec<String> = alike
        .iter()
        .map(|(way, at)| {
            format!(
                "{way}: {} times, e.g. {}",
                at.len(),
                at[..at.len().min(3)].join("; ")
            )
        })
        .collect();
    assert!(
        lines.is_empty(),
        "one building repeated:\n{}",
        lines.join("\n")
    );
}
