//! Regional forms occupy existing plots. Decide in the site's frame before water fitting,
//! so losing a plot cannot promote a different house in an overlapping region.
use super::layout::*;
use super::{Site, Style, Tier};
use crate::culture::Regions;
use crate::deep_time::{PRESENT_YEAR_CE, YearsBp};
use crate::geo::{geo_to_latlon, render_to_geo};

macro_rules! designs {
    ($($name:ident),+ $(,)?) => {
        #[derive(Debug, Copy, Clone, PartialEq, Eq)]
        #[repr(u16)]
        pub enum Design { $($name),+ }
        impl Design {
            pub const ALL: &[Self] = &[$(Self::$name),+];
            pub const fn name(self) -> &'static str {
                match self { $(Self::$name => stringify!($name)),+ }
            }
        }
    };
}
designs!(
    Minka,
    Pagoda,
    TempleHall,
    Shrine,
    Torii,
    CastleKeep,
    ChineseHouse,
    Pavilion,
    Palace,
    Gatehouse,
    Hanok,
    StonePagoda,
    PalaceGate,
    Stupa,
    Shikhara,
    Gopuram,
    Mughal,
    Khmer,
    Bagan,
    SplitGate,
    Meru,
    Borobudur,
    Pyramid,
    Pylon,
    Obelisk,
    Maya,
    Aztec,
    BallCourt,
    Kancha,
    Terrace,
    GreekTemple,
    Theatre,
    Basilica,
    Arena,
    Aqueduct,
    Pantheon,
    Iwan,
    WindTower,
    Byzantine,
    Ottoman,
    Banco,
    SahelHouse,
    Gothic,
    Romanesque,
    Castle,
    TimberFrame,
    Stave,
    Longhouse,
    Turf,
    Pueblo,
    EarthLodge,
    Mound,
    WoodlandHouse,
    RockChurch,
    RoundChurch,
    Stele,
    Enclosure,
    ConicalTower,
    Granary,
    Barn,
    Silo,
    Hayrick,
    Stockyard,
    Vimana,
    Factory,
    Brownstone,
);

impl Design {
    // Reserve the low ids for the shared layout roles.
    const FIRST: u16 = 64;
    pub fn form(self) -> FormId {
        FormId(Self::FIRST + self as u16)
    }
    pub fn from_form(form: FormId) -> Option<Self> {
        Self::ALL
            .get(usize::from(form.0.checked_sub(Self::FIRST)?))
            .copied()
    }
}

#[derive(Clone, Copy, Debug)]
struct Tradition {
    civic: Design,
    companion: Option<Design>,
    house: Option<Design>,
}

// These are deliberately bounded art directions, not political borders. Intersect the
// small subregions with the game's culture polygons. Dates use astronomical years.
fn tradition(site: &Site, age: YearsBp) -> Option<Tradition> {
    use Design::*;
    if site.tier == Tier::Camp
        || site.city
        || matches!(site.style, Style::Modern | Style::Metro | Style::Colonial)
        || !(76.0..=4800.0).contains(&age.0)
    {
        return None;
    }
    let year = (f64::from(PRESENT_YEAR_CE) - age.0).floor() as i32;
    let geo = render_to_geo(site.centre);
    let (lat, lon) = geo_to_latlon(geo);
    let regions = Regions::shipped();
    let within = |id| regions.id(id).is_some_and(|r| regions.contains(r, geo));
    let patch = |south: f64, north: f64, west: f64, east: f64| {
        (south..=north).contains(&lat) && (west..=east).contains(&lon)
    };
    let choice = |options: &[Design]| options[site.seed as usize % options.len()];
    let pair = |civic, companion, house| {
        Some(Tradition {
            civic,
            companion: Some(companion),
            house,
        })
    };
    let single = |civic, house| {
        Some(Tradition {
            civic,
            companion: None,
            house,
        })
    };
    if within("korea") && year >= 650 {
        return pair(StonePagoda, PalaceGate, Some(Hanok));
    }
    if within("japan-and-korea") && !within("korea") && year >= 600 && lat < 41.5 {
        return match site.seed % 5 {
            0 if year >= 1570 && site.tier >= Tier::MarketTown && site.buildings >= 200 => {
                pair(CastleKeep, Gatehouse, Some(Minka))
            }
            1 | 2 if year >= 900 => pair(Shrine, Torii, Some(Minka)),
            _ => pair(Pagoda, TempleHall, Some(Minka)),
        };
    }
    if within("china") && year >= -200 {
        return pair(
            if year >= 300 && site.seed.is_multiple_of(3) {
                Pavilion
            } else {
                Palace
            },
            Gatehouse,
            Some(ChineseHouse),
        );
    }
    if within("india") && year >= -250 {
        return if year >= 1550 && lat > 23. && lon < 89. && site.seed.is_multiple_of(3) {
            single(Mughal, None)
        } else if (lat < 14. || site.style == Style::TempleTown) && year >= 1100 {
            // The vimana first: a temple town's sanctum, then the gateway at its court's gate
            // (Vijayanagara's too: Hampi's Virupaksha gopura stands some 50 m).
            pair(Vimana, Gopuram, None)
        } else if lat < 16. && year >= 600 {
            // The Dravidian temple of the Pallavas, Chalukyas and Cholas: a square shrine under
            // a pyramid of storeys and a domed cap (Mamallapuram's Shore Temple, about 700;
            // Thanjavur, 1010), before the gateways outgrew it.
            single(Vimana, None)
        } else if year >= 650 {
            single(Shikhara, None)
        } else {
            single(Stupa, None)
        };
    }
    if within("southeast-asia") {
        if patch(10., 16., 102., 106.8) && (850..=1431).contains(&year) {
            return single(Khmer, None);
        }
        if patch(18., 23., 93., 97.) && (1050..=1300).contains(&year) {
            return single(Bagan, None);
        }
        if patch(-8.9, -8., 114.45, 115.8) && year >= 1350 {
            return pair(Meru, SplitGate, None);
        }
        if patch(-8.5, -6., 108., 112.) && (780..=950).contains(&year) {
            return single(Borobudur, None);
        }
    }
    if within("egypt") {
        if (-2650..=-1650).contains(&year) && lat > 28. {
            return single(Pyramid, None);
        }
        if (-1550..=-30).contains(&year) {
            return pair(Pylon, Obelisk, None);
        }
    }
    if within("central-mexico") && (1325..=1521).contains(&year) {
        return pair(Aztec, BallCourt, None);
    }
    if within("mesoamerica") && patch(13., 22., -93., -87.) && (250..=1500).contains(&year) {
        return pair(Maya, BallCourt, None);
    }
    if within("andes") && patch(-22., -3., -80., -66.) && (1430..=1533).contains(&year) {
        return single(Terrace, Some(Kancha));
    }
    if within("aegean") && (-600..=-145).contains(&year) {
        return pair(GreekTemple, Theatre, None);
    }
    if within("italy") && (-100..=476).contains(&year) {
        return pair(
            if year >= 125 {
                choice(&[Basilica, Arena, Pantheon])
            } else {
                Basilica
            },
            Aqueduct,
            None,
        );
    }
    if within("persia") && year >= 1100 {
        return single(Iwan, if lat < 34. { Some(WindTower) } else { None });
    }
    if within("anatolia") || (within("aegean") && lon > 25.) {
        if (540..=1070).contains(&year) {
            return single(Byzantine, None);
        }
        if year >= 1453 && lon < 36. {
            return single(Ottoman, None);
        }
    }
    if (within("sahel") || within("western-sahel")) && patch(11., 18., -13., 15.) && year >= 1250 {
        return single(Banco, Some(SahelHouse));
    }
    if within("frangistan") {
        if patch(55., 68., 4., 24.) && (800..=1350).contains(&year) {
            return single(
                if year >= 1100 { Stave } else { Longhouse },
                Some(if year < 1100 { Longhouse } else { Turf }),
            );
        }
        if (1000..=1500).contains(&year) && patch(44., 55., -6., 19.) {
            return single(
                if year < 1150 {
                    Romanesque
                } else {
                    choice(&[Gothic, Castle])
                },
                Some(TimberFrame),
            );
        }
    }
    if within("southwest-us") && (900..=1500).contains(&year) {
        return single(Pueblo, Some(Pueblo));
    }
    if within("mississippi") && (900..=1500).contains(&year) {
        return single(Mound, None);
    }
    if within("north-america") && (1100..=1600).contains(&year) {
        if patch(39., 49., -81., -73.) {
            return single(WoodlandHouse, Some(WoodlandHouse));
        }
        if patch(39., 48., -103., -95.) {
            return single(EarthLodge, Some(EarthLodge));
        }
    }
    if within("ethiopian-highlands") {
        if (100..=350).contains(&year) {
            return single(Stele, None);
        }
        if (1150..=1450).contains(&year) && patch(11., 13., 38., 40.) {
            return single(RockChurch, None);
        }
        if year >= 1500 {
            return single(RoundChurch, None);
        }
    }
    if patch(-21.5, -18., 29., 33.) && (1100..=1450).contains(&year) && within("southern-africa") {
        return pair(Enclosure, ConicalTower, None);
    }
    None
}

/// Work within the existing water, vegetation and collision budgets.
pub fn regional_layout(site: &Site, age: YearsBp) -> Layout {
    if let super::SiteOrigin::Fabric(d) = site.origin
        && matches!(site.style, Style::Modern | Style::Metro)
        && age.calendar_year() >= 1840.
    {
        let (lat, lon) = geo_to_latlon(render_to_geo(site.centre));
        let share = brownstone_share(lat, lon, age.calendar_year());
        if share > 0. {
            return super::fabric::layout_with_brownstones(d, site, share);
        }
    }
    let mut out = layout(site);
    super::south_asia::mix(site, age, &mut out);
    let Some(t) = tradition(site, age) else {
        return out;
    };
    // A fraction of villages have a small sanctuary. Palaces, castles and
    // monumental civic complexes need a town. Hamlets only receive houses.
    let sanctuary = site.tier == Tier::Village
        && site.seed.rotate_left(13).is_multiple_of(7)
        && matches!(
            t.civic,
            Design::Shrine
                | Design::Pagoda
                | Design::StonePagoda
                | Design::Stupa
                | Design::Bagan
                | Design::Shikhara
                | Design::Vimana
                | Design::Stave
                | Design::Romanesque
                | Design::RoundChurch
        );
    // A district of a city ringed round its great temple raises no temple of its own: the
    // district that holds the great temple raises it ([`super::fabric::rings`]).
    let ringed_elsewhere = matches!(
        site.origin,
        super::SiteOrigin::Fabric(d) if d.temple.is_some() && !d.holds_temple()
    );
    // A district of a city whose temples open onto bazaar streets raises a temple for each one
    // standing on its ground, and none where none does ([`super::fabric::bazaars`]).
    let temples = match site.origin {
        super::SiteOrigin::Fabric(d) if d.bazaars != 0 => super::fabric::temples_held(d, site),
        _ => 1,
    };
    let town = (site.tier >= Tier::MarketTown || sanctuary) && !ringed_elsewhere && temples > 0;
    let mut civic = std::iter::repeat_n([Some(t.civic), t.companion], temples)
        .flatten()
        .flatten();
    for b in &mut out.buildings {
        if matches!(b.form, FORM_SPHERE | FORM_MOUND | FORM_PALISADE) {
            continue;
        }
        let feature = if town { civic.next() } else { None };
        let residence = if b.form == FORM_STEPPED {
            None
        } else {
            t.house
        };
        let Some(design) = feature.or(residence) else {
            continue;
        };
        if feature.is_some() {
            let width = 2. * b.footprint.half[0].min(b.footprint.half[1]) as f32;
            let ratio = match design {
                Design::Pagoda
                | Design::Pavilion
                | Design::StonePagoda
                | Design::Shikhara
                | Design::Vimana
                | Design::Gopuram
                | Design::Stele
                | Design::Obelisk
                | Design::Bagan => 1.8,
                Design::BallCourt
                | Design::Arena
                | Design::Theatre
                | Design::Enclosure
                | Design::Terrace => 0.35,
                _ => 0.85,
            };
            b.height_m = (width * ratio).clamp(3., if sanctuary { 12. } else { 42. });
            b.material = MATERIAL_MONUMENT;
        }
        b.form = design.form();
    }
    out
}

/// Approximate share of residential blocks with high-stoop rowhouses. These
/// are art direction for already built districts, not a survey of addresses.
/// Neighbourhood centres (degrees), radius (km), first era and peak share.
/// See NYC LPC's Rowhouse Manual and historic district maps, Boston's South
/// End, Albany's Center Square and the Spruce Street houses in Philadelphia.
pub fn brownstone_share(lat: f64, lon: f64, year: f64) -> f64 {
    if year < 1840. || !(39.8..43.).contains(&lat) || !(-76.0..-70.9).contains(&lon) {
        return 0.;
    }
    let east = 111.2 * lat.to_radians().cos();
    let mut share: f64 = 0.;
    for (y, x, radius, start, peak) in [
        // Brooklyn, from the Heights through the western and central belts.
        (40.694, -73.996, 1.25, 1840., 0.90), // Brooklyn Heights
        (40.683, -73.995, 1.55, 1850., 0.90), // Cobble Hill / Carroll Gardens
        (40.688, -73.969, 1.70, 1850., 0.88), // Fort Greene / Clinton Hill
        (40.674, -73.966, 1.15, 1870., 0.91), // Prospect Heights
        (40.667, -73.981, 1.95, 1870., 0.96), // Park Slope
        (40.684, -73.943, 2.45, 1870., 0.94), // Bedford-Stuyvesant
        (40.674, -73.945, 1.90, 1880., 0.83), // Crown Heights
        (40.713, -73.957, 1.70, 1860., 0.45), // Williamsburg
        (40.728, -73.954, 1.10, 1870., 0.56), // Greenpoint
        (40.697, -73.922, 1.85, 1880., 0.43), // Bushwick
        (40.644, -74.008, 1.55, 1890., 0.57), // Sunset Park
        // Western Queens. More brick and mixed housing beyond Hunters Point.
        (40.747, -73.947, 1.05, 1870., 0.91),
        (40.766, -73.927, 1.85, 1880., 0.48), // Astoria
        (40.744, -73.920, 1.45, 1900., 0.37), // Sunnyside
        (40.705, -73.907, 1.85, 1890., 0.66), // Ridgewood
        (40.719, -73.906, 1.20, 1900., 0.32), // southwestern Maspeth
        // Manhattan and the Hudson waterfront.
        (40.733, -74.001, 1.25, 1840., 0.53),
        (40.745, -74.001, 1.15, 1850., 0.50),
        (40.783, -73.978, 1.65, 1880., 0.55),
        (40.806, -73.947, 1.75, 1880., 0.78),
        (40.825, -73.944, 1.15, 1890., 0.67),
        (40.742, -74.030, 1.40, 1860., 0.69), // Hoboken
        (40.722, -74.046, 1.25, 1850., 0.74), // Jersey City
        // Boston, Albany, Troy and Philadelphia.
        (42.342, -71.074, 1.35, 1850., 0.87), // South End
        (42.352, -71.081, 1.35, 1860., 0.78), // Back Bay
        (42.653, -73.764, 1.05, 1850., 0.68), // Center Square
        (42.726, -73.690, 0.85, 1860., 0.46),
        (39.948, -75.174, 1.10, 1860., 0.35), // Rittenhouse
    ] {
        let distance = ((lat - y) * 111.2).hypot((lon - x) * east);
        if year >= start && distance < radius {
            // Let the mix taper over the outer third of each neighbourhood.
            share = share.max(peak * (3. * (1. - distance / radius)).min(1.));
        }
    }
    share
}
