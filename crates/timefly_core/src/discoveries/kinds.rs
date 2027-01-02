//! Every kind of thing the fly can find, with the id its sightings are saved under, its name
//! and the section of the tally it stands in.
//!
//! An id is `family/name`: a landmark's, a volcano's or a vessel type's own table id, or an enum's variant
//! in lower case. Saved sightings refer to it, so an id never changes; a name may.

use crate::aviation::{Model, airships::AirshipClass, warplanes::Warplane};
use crate::deep_time::YearsBp;
use crate::falls;
use crate::fauna::ancient::Ancient;
use crate::fauna::cenozoic::{self, Species};
use crate::fauna::ducks::Duck;
use crate::fauna::hippos::Hippo;
use crate::fauna::modern::{self, Animal};
use crate::fauna::monkeys::Monkey;
use crate::fauna::ranges::PerchedAnimal;
use crate::fauna::swimmers::Swimmer;
use crate::fauna::{Camel, Creature};
use crate::geo::{EARTH_RADIUS_KM, RenderDir, latlon_to_geo};
use crate::landmarks::table::{self, Entry};
use crate::landmarks::types::LandmarkType;
use crate::landmarks::wrecks::{self, Ship};
use crate::maritime::{shipped_table, wildlife::Animal as SeaAnimal};
use crate::region::fine_relief::{self, FINE_RELIEF_MAX_YEARS};
use crate::region::volcano::{self, ActivityKind};
use crate::settlement::Hominin;
use crate::settlement::city::{Squirrel, WireBird};
use crate::settlement::farms::Livestock;
use crate::settlement::power::Pylon;
use crate::settlement::solar;
use crate::settlement::wind::Mill;
use crate::transport::buses::cars::Car as Auto;
use crate::transport::buses::carts::Cart;
use crate::transport::buses::kinds::Kind as Bus;
use crate::transport::buses::trikes::Trike;
use crate::transport::{cable, stock::Car, tanks::Tank};
use crate::voxel::RockKind;
use std::collections::HashMap;
use std::sync::LazyLock;

/// A part of the tally with its own heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Section {
    LivingAnimals,
    ExtinctAnimals,
    EarlyHumans,
    Boats,
    Trains,
    Tanks,
    Aircraft,
    Phenomena,
    Volcanoes,
    Waterfalls,
    Shipwrecks,
    Windmills,
    Solar,
    Power,
    Landmarks(LandmarkType),
}

/// The tally's four main groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Chapter {
    Animals,
    Vehicles,
    Phenomena,
    Landmarks,
}

impl Chapter {
    pub const ALL: [Chapter; 4] = [
        Chapter::Animals,
        Chapter::Vehicles,
        Chapter::Phenomena,
        Chapter::Landmarks,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Chapter::Animals => "Animals",
            Chapter::Vehicles => "Vehicles in motion",
            Chapter::Phenomena => "Natural phenomena",
            Chapter::Landmarks => "Landmarks",
        }
    }

    /// Its sections, in order.
    pub fn sections(self) -> Vec<Section> {
        match self {
            Chapter::Animals => vec![
                Section::LivingAnimals,
                Section::ExtinctAnimals,
                Section::EarlyHumans,
            ],
            Chapter::Vehicles => vec![
                Section::Boats,
                Section::Trains,
                Section::Tanks,
                Section::Aircraft,
            ],
            Chapter::Phenomena => vec![Section::Phenomena],
            Chapter::Landmarks => {
                let types = LandmarkType::ALL.map(Section::Landmarks);
                let more = [
                    Section::Windmills,
                    Section::Solar,
                    Section::Power,
                    Section::Shipwrecks,
                    Section::Volcanoes,
                    Section::Waterfalls,
                ];
                types.into_iter().chain(more).collect()
            }
        }
    }
}

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Section::LivingAnimals => "Living today",
            Section::ExtinctAnimals => "Extinct",
            Section::EarlyHumans => "Early humans",
            Section::Boats => "Boats and ships",
            Section::Trains => "Trains, trams, buses, trucks, tractors, carts and cable cars",
            Section::Tanks => "Tanks",
            Section::Aircraft => "Aircraft",
            Section::Phenomena => Chapter::Phenomena.name(),
            Section::Volcanoes => "Volcanoes",
            Section::Waterfalls => "Waterfalls",
            Section::Shipwrecks => "Shipwrecks",
            Section::Windmills => "Windmills and wind turbines",
            Section::Solar => "Solar power",
            Section::Power => "Power lines",
            Section::Landmarks(kind) => kind.name(),
        }
    }
}

/// One kind of thing to find.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    pub id: String,
    pub name: String,
    pub section: Section,
}

/// A kind to find: its place in [`kinds`]. Small enough to stand on every drawn animal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Find(u16);

/// What the volcanoes, the rock, the ice and the plants show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phenomenon {
    Vent(ActivityKind),
    LavaFountain,
    Geyser,
    Rock(RockKind),
    Iceberg,
    PackIce,
    Mangroves,
    BambooGrove,
    VenusFlytrap,
}

struct Catalogue {
    kinds: Vec<Kind>,
    by_id: HashMap<String, Find>,
}

static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(Catalogue::build);

/// Every kind, in the tally's order within each section. [`Find::index`] indexes it.
pub fn kinds() -> &'static [Kind] {
    &CATALOGUE.kinds
}

impl Find {
    pub fn index(self) -> usize {
        usize::from(self.0)
    }

    pub fn kind(self) -> &'static Kind {
        &kinds()[self.index()]
    }

    /// The kind saved as `id`; `None` for one this build does not know.
    pub fn by_id(id: &str) -> Option<Find> {
        CATALOGUE.by_id.get(id).copied()
    }

    fn known(id: &str) -> Find {
        Find::by_id(id).unwrap_or_else(|| panic!("{id} is not in the catalogue"))
    }

    pub fn creature(creature: Creature) -> Find {
        Find::known(&creature_kind(creature).0)
    }

    pub fn camel(camel: Camel) -> Find {
        Find::known(&camel_kind(camel).0)
    }

    pub fn scorpion() -> Find {
        Find::known(SCORPION.0)
    }

    pub fn perched(animal: PerchedAnimal) -> Find {
        Find::known(&perched_kind(animal).0)
    }

    pub fn wire_bird(bird: WireBird) -> Find {
        Find::known(&wire_bird_kind(bird).0)
    }

    pub fn squirrel(squirrel: Squirrel) -> Find {
        Find::known(&squirrel_kind(squirrel).0)
    }

    pub fn duck(duck: Duck) -> Find {
        Find::known(&duck_kind(duck).0)
    }

    pub fn hippo(hippo: Hippo) -> Find {
        Find::known(&hippo_kind(hippo).0)
    }

    pub fn monkey(monkey: Monkey) -> Find {
        Find::known(&monkey_kind(monkey).0)
    }

    pub fn hominin(kind: Hominin) -> Option<Find> {
        kind.discovery_id().map(Find::known)
    }

    /// One in a dumpster.
    pub fn raccoon() -> Find {
        Find::known(RACCOON.0)
    }

    pub fn at_sea(animal: SeaAnimal) -> Find {
        Find::known(&sea_kind(animal).0)
    }

    pub fn swimmer(swimmer: Swimmer) -> Find {
        Find::known(&swimmer_kind(swimmer).0)
    }

    pub fn livestock(animal: Livestock) -> Find {
        Find::known(&livestock_kind(animal).0)
    }

    /// The vessel type `type_id` of the maritime table.
    pub fn boat(type_id: &str) -> Option<Find> {
        Find::by_id(&format!("boat/{type_id}"))
    }

    /// The train an engine or cab leads; `None` for a car that never leads.
    pub fn train(engine: Car) -> Option<Find> {
        train_name(engine).map(|_| Find::known(&variant_id("train", engine)))
    }

    pub fn cable_car(kind: cable::Kind) -> Find {
        Find::known(cable_kind(kind).0)
    }

    /// An aerial tram's cabin, or a gondola line's.
    pub fn aerialway(tram: bool) -> Find {
        Find::known(if tram { AERIAL_TRAM.0 } else { GONDOLA.0 })
    }

    pub fn escalator() -> Find {
        Find::known(ESCALATOR.0)
    }

    /// A bus of London or Karachi, an ambulance of New York, or a cart or carriage of any town.
    pub fn bus(kind: Bus) -> Find {
        Find::known(bus(kind).0)
    }

    /// An eighteen-wheeler with a shipping container.
    pub fn container_truck() -> Find {
        Find::known(CONTAINER_TRUCK.0)
    }

    /// A quay's crane that lifts containers off ships.
    pub fn container_crane() -> Find {
        Find::known(CONTAINER_CRANE.0)
    }

    /// A tractor at work, whatever its age.
    pub fn tractor() -> Find {
        Find::known(TRACTOR.0)
    }

    pub fn combine_harvester() -> Find {
        Find::known(COMBINE_HARVESTER.0)
    }

    pub fn wind_turbine() -> Find {
        Find::known(WIND_TURBINE.0)
    }

    pub fn windmill(mill: Mill) -> Find {
        Find::known(windmill(mill).0)
    }

    /// A solar farm with such rows, or a tower that mirrors shine at.
    pub fn solar(kind: Option<solar::Kind>) -> Find {
        Find::known(kind.map_or(SOLAR_TOWER, solar_farm).0)
    }

    /// What holds a power line up, or the yard it ends in.
    pub fn power_line(pylon: Option<Pylon>) -> Find {
        Find::known(pylon.map_or(SUBSTATION, power_line).0)
    }

    pub fn aircraft(model: Model) -> Find {
        Find::known(&variant_id("plane", model))
    }

    pub fn airship(class: AirshipClass) -> Find {
        Find::known(&variant_id("airship", class))
    }

    /// A balloon lifted by gas, or by hot air.
    pub fn balloon(gas: bool) -> Find {
        Find::known(if gas { "balloon/gas" } else { "balloon/hotair" })
    }

    pub fn warplane(class: Warplane) -> Find {
        Find::known(&variant_id("warplane", class))
    }

    pub fn tank(class: Tank) -> Find {
        Find::known(&variant_id("tank", class))
    }

    pub fn phenomenon(what: Phenomenon) -> Find {
        Find::known(phenomenon_kind(what).0)
    }

    /// The landmark `entry` belongs to: itself, or the whole its part stands in. `None` for the
    /// generic stadiums, dam walls and strips of land, which the game never names.
    pub fn landmark(entry: &Entry) -> Option<Find> {
        let whole = entry.part_of.as_ref().unwrap_or(&entry.id);
        Find::by_id(&format!("landmark/{whole}"))
    }

    /// The famous wreck of `ship`, the landmark whose ruins it is, or the sculpture.
    pub fn wreck(ship: Ship) -> Find {
        Find::known(&wreck_id(ship))
    }
}

/// The volcanoes, canyons and great waterfalls a point stands in or by at `age`, which count as
/// landmarks. The canyons are cut into today's terrain only.
pub fn natural_landmarks(dir: RenderDir, age: YearsBp) -> impl Iterator<Item = Find> {
    let canyon = (age.0 <= FINE_RELIEF_MAX_YEARS)
        .then(|| fine_relief::shipped().canyon_at(dir))
        .flatten()
        .filter(|id| !no_canyon(id));
    volcano::standing_on(dir, age)
        .map(|id| Find::known(&format!("volcano/{id}")))
        .chain(canyon.map(|id| Find::known(&format!("canyon/{id}"))))
        .chain(falls::near(dir, age).map(|(site, _)| Find::known(&fall_id(site.falls))))
}

fn fall_id(falls: &falls::Falls) -> String {
    format!("waterfall/{}", falls.id)
}

/// The canyons of [`fine_relief`], by box id.
const CANYONS: [(&str, &str); 15] = [
    ("grand-canyon", "Grand Canyon"),
    ("colca", "Colca Canyon"),
    ("cotahuasi", "Cotahuasi Canyon"),
    ("yarlung-tsangpo", "Yarlung Tsangpo Grand Canyon"),
    ("kali-gandaki", "Kali Gandaki Gorge"),
    ("tiger-leaping", "Tiger Leaping Gorge"),
    ("copper-canyon", "Copper Canyon"),
    ("hells-canyon", "Hells Canyon"),
    ("tara", "Tara River Canyon"),
    ("black-canyon-gunnison", "Black Canyon of the Gunnison"),
    ("fish-river", "Fish River Canyon"),
    ("blyde-river", "Blyde River Canyon"),
    ("verdon", "Gorges du Verdon"),
    ("takachiho", "Takachiho Gorge"),
    ("canyonlands", "Canyonlands"),
];

/// Whether a box of [`fine_relief`] is no canyon to count.
fn no_canyon(id: &str) -> bool {
    NOT_CANYONS.contains(&id) || falls::all().iter().any(|f| f.id == id)
}

/// The boxes of [`fine_relief`] that sharpen a mountain, a bay, a city's valley or the hills round a
/// town, or that hold a great waterfall, which counts itself. Most of those bear their falls' own id.
const NOT_CANYONS: [&str; 51] = [
    "mount-olympus",
    "la-paz-rim",
    "bay-of-kotor",
    "visegrad",
    "gjirokastra",
    "mtskheta",
    "geghard",
    "haghpat",
    "ushguli",
    "khinalig",
    "derbent",
    "bandiagara",
    "cidade-velha",
    "sukur",
    "diy-gid-biy",
    "simien",
    "ambohimanga",
    "le-morne",
    "port-louis",
    "moroni",
    "meintjieskop",
    "fonserannes",
    "queribus",
    "barcelona",
    "hong-kong",
    "san-sebastian",
    "bilbao",
    "monaco",
    "porto",
    "mecca",
    "xiamen",
    "chongqing",
    "medellin",
    "nagasaki",
    "xochimilco",
    "santander",
    "eibar",
    "batoka",
    "auyan-tepui",
    "hvita",
    "nachi",
    "edmonton",
    "rio-de-janeiro",
    "istanbul",
    "lisbon",
    "rome",
    "athens",
    "seoul",
    "cape-town",
    "bogota",
    "lake-texcoco",
];

/// `family/variant`, the variant in lower case.
fn variant_id(family: &str, variant: impl std::fmt::Debug) -> String {
    format!("{family}/{}", format!("{variant:?}").to_lowercase())
}

type Named = (String, &'static str, Section);

fn animal(variant: impl std::fmt::Debug, name: &'static str, section: Section) -> Named {
    (variant_id("animal", variant), name, section)
}

use Section::{ExtinctAnimals as Extinct, LivingAnimals as Living};

const SCORPION: (&str, &str) = ("animal/scorpion", "Scorpion");
const AERIAL_TRAM: (&str, &str) = ("cable/aerial-tram", "Aerial tram");
const GONDOLA: (&str, &str) = ("cable/gondola", "Gondola lift");
const ESCALATOR: (&str, &str) = ("cable/escalator", "Outdoor escalator");
const CONTAINER_TRUCK: (&str, &str) = ("truck/container", "Container truck");
const CONTAINER_CRANE: (&str, &str) = ("truck/container-crane", "Container crane");
const TRACTOR: (&str, &str) = ("farm/tractor", "Tractor");
const COMBINE_HARVESTER: (&str, &str) = ("farm/combine-harvester", "Combine harvester");

const WIND_TURBINE: (&str, &str) = ("wind/turbine", "Wind turbine");

const SOLAR_TOWER: (&str, &str) = ("solar/tower", "Solar power tower");

fn solar_farm(kind: solar::Kind) -> (&'static str, &'static str) {
    match kind {
        solar::Kind::Fixed => ("solar/panels", "Solar farm"),
        solar::Kind::Tracked => ("solar/tracking-panels", "Solar farm that follows the sun"),
        solar::Kind::Troughs => ("solar/troughs", "Solar troughs"),
        solar::Kind::Mirrors => ("solar/mirrors", "Field of solar mirrors"),
    }
}

const SUBSTATION: (&str, &str) = ("power/substation", "Substation");

fn power_line(pylon: Pylon) -> (&'static str, &'static str) {
    match pylon {
        Pylon::Barrel | Pylon::Danube | Pylon::Delta | Pylon::Triangle => {
            ("power/lattice", "Steel pylon")
        }
        Pylon::HFrame => ("power/h-frame", "Wooden power line"),
        Pylon::Tube | Pylon::Pole => ("power/pole", "Power line on single poles"),
        Pylon::Guyed => ("power/guyed", "Guyed pylon"),
    }
}

fn windmill(mill: Mill) -> (&'static str, &'static str) {
    match mill {
        Mill::Post => ("wind/post-mill", "Post mill"),
        Mill::Smock => ("wind/smock-mill", "Smock mill"),
        Mill::Tower => ("wind/tower-mill", "Tower mill"),
        Mill::Stone => ("wind/stone-mill", "Whitewashed stone windmill"),
        Mill::Cloth => ("wind/cloth-sailed-mill", "Cloth-sailed windmill"),
        Mill::Panemone => ("wind/persian-mill", "Persian windmill"),
        Mill::FarmPump => ("wind/farm-pump", "Farm wind pump"),
        Mill::WoodPump => ("wind/wooden-pump", "Wooden wind pump"),
        Mill::SailPump => ("wind/sail-pump", "Cloth-sailed wind pump"),
    }
}

/// Today's keeps the plain id that finds from before the older ones were saved under.
fn bus(kind: Bus) -> (&'static str, &'static str) {
    match kind {
        Bus::LowFloor => ("bus/double-decker", "Double-decker bus"),
        Bus::Minibus => ("bus/w-11", "W-11 minibus"),
        Bus::NycEms => ("bus/nyc-ems", "NYC EMS ambulance"),
        Bus::Fdny => ("bus/fdny", "FDNY ambulance"),
        Bus::Metrobus => ("bus/metrobus", "Metrobus"),
        Bus::Routemaster => ("bus/routemaster", "Routemaster bus"),
        Bus::Rt => ("bus/rt", "RT bus"),
        Bus::Ns => ("bus/ns", "NS bus"),
        Bus::GardenSeat => ("bus/garden-seat", "Garden seat horse bus"),
        Bus::Knifeboard => ("bus/knifeboard", "Knifeboard horse bus"),
        Bus::Car(car) => auto(car),
        Bus::Trike(trike, _) => self::trike(trike),
        Bus::Cart(cart) => self::cart(cart),
    }
}

fn auto(car: Auto) -> (&'static str, &'static str) {
    match car {
        Auto::ModelK => ("cab/model-k", "Taxicab of the 1920s"),
        Auto::CheckerA4 => ("cab/a4", "Checker cab of the 1950s"),
        Auto::Marathon => ("cab/marathon", "Checker Marathon cab"),
        Auto::Caprice => ("cab/caprice", "Yellow cab of the 1990s"),
        Auto::Suv => ("cab/suv", "Yellow cab"),
        Auto::Minivan => ("cab/minivan", "Yellow minivan cab"),
        Auto::Robotaxi => ("car/robotaxi", "Self-driving car"),
        Auto::RobotaxiVan => ("car/robotaxi-van", "Self-driving van"),
    }
}

fn trike(trike: Trike) -> (&'static str, &'static str) {
    match trike {
        Trike::Auto => ("trike/auto", "Auto rickshaw"),
        Trike::TukTuk => ("trike/tuk-tuk", "Tuk-tuk"),
        Trike::Remork => ("trike/remork", "Cambodian remork"),
        Trike::Tricycle => ("trike/tricycle", "Philippine tricycle"),
        Trike::Mototaxi => ("trike/mototaxi", "Mototaxi"),
    }
}

fn cart(cart: Cart) -> (&'static str, &'static str) {
    match cart {
        Cart::FarmCart => ("cart/farm-cart", "Farm cart"),
        Cart::FarmWagon => ("cart/farm-wagon", "Farm wagon"),
        Cart::Stagecoach => ("cart/stagecoach", "Stagecoach"),
        Cart::Dray => ("cart/dray", "Brewer's dray"),
        Cart::Hansom => ("cart/hansom", "Hansom cab"),
        Cart::Cab => ("cart/cab", "Four-wheeled cab"),
        Cart::Omnibus => ("cart/omnibus", "Horse omnibus"),
        Cart::DeliveryVan => ("cart/van", "Horse-drawn delivery van"),
        Cart::Conestoga => ("cart/conestoga", "Conestoga wagon"),
        Cart::BullockCart => ("cart/bullock-cart", "Bullock cart"),
        Cart::SolidCart => ("cart/solid-wheels", "Ox cart with solid wheels"),
        Cart::PaintedCart => ("cart/costa-rica", "Costa Rican painted oxcart"),
        Cart::Tonga => ("cart/tonga", "Tonga"),
        Cart::PekingCart => ("cart/peking", "Peking cart"),
        Cart::OxDray => ("cart/kyoto", "Japanese ox cart"),
        Cart::Araba => ("cart/araba", "Araba"),
        Cart::HighCart => ("cart/high-wheels", "High-wheeled cart"),
        Cart::CapeWagon => ("cart/cape-wagon", "Cape ox wagon"),
    }
}

/// The animals of the last ages, all but one alive today.
const ANIMALS: [(Animal, &str, Section); 37] = {
    use Animal::*;
    [
        (Dragon, "Komodo dragon", Living),
        (Panda, "Giant panda", Living),
        (Elephant, "Elephant", Living),
        (Giraffe, "Giraffe", Living),
        (Rhino, "Rhinoceros", Living),
        (Zebra, "Zebra", Living),
        (Moose, "Moose", Living),
        (Roo, "Kangaroo", Living),
        (Tapir, "Tapir", Living),
        (Peacock, "Peacock", Living),
        (Grizzly, "Grizzly bear", Living),
        (Polar, "Polar bear", Living),
        (Penguin, "Penguin", Living),
        (Gorilla, "Gorilla", Living),
        (Orangutan, "Orangutan", Living),
        (Walrus, "Walrus", Living),
        (Tiger, "Tiger", Living),
        (Lion, "Lion", Living),
        (Leopard, "Leopard", Living),
        (Tortoise, "Giant tortoise", Living),
        (LandIguana, "Land iguana", Living),
        (MarineIguana, "Marine iguana", Living),
        (Turtle, "Sea turtle", Living),
        (Armadillo, "Armadillo", Living),
        (Ostrich, "Ostrich", Living),
        (Llama, "Llama", Living),
        (Dodo, "Dodo", Extinct),
        (Python, "Python", Living),
        (Boa, "Boa", Living),
        (GiantAnteater, "Giant anteater", Living),
        (SnowLeopard, "Snow leopard", Living),
        (Emu, "Emu", Living),
        (IcelandicHorse, "Icelandic horse", Living),
        (GilaMonster, "Gila monster", Living),
        (SunBear, "Sun bear", Living),
        (Perentie, "Perentie", Living),
        (Tegu, "Black and white tegu", Living),
    ]
};

/// The animals between the dinosaurs and today, all but one gone.
const SPECIES: [(Species, &str, Section); 48] = {
    use Species::*;
    [
        (Gastornis, "Gastornis", Extinct),
        (Megacerops, "Megacerops", Extinct),
        (Daeodon, "Daeodon", Extinct),
        (Moropus, "Moropus", Extinct),
        (Deinotherium, "Deinotherium", Extinct),
        (GroundSloth, "Giant ground sloth", Extinct),
        (TerrorBird, "Terror bird", Extinct),
        (EarlyMammoth, "Southern mammoth", Extinct),
        (SteppeMammoth, "Steppe mammoth", Extinct),
        (StraightTusk, "Straight-tusked elephant", Extinct),
        (GiantDeer, "Giant deer", Extinct),
        (Woolly, "Woolly mammoth", Extinct),
        (Rhino, "Woolly rhinoceros", Extinct),
        (CaveLion, "Cave lion", Extinct),
        (Diprotodon, "Diprotodon", Extinct),
        (Kangaroo, "Giant kangaroo", Extinct),
        (Smilodon, "Smilodon", Extinct),
        (Glyptodont, "Glyptodont", Extinct),
        (Aurochs, "Aurochs", Extinct),
        (Bison, "Bison", Living),
        (Mastodon, "Mastodon", Extinct),
        (Columbian, "Columbian mammoth", Extinct),
        (CaveBear, "Cave bear", Extinct),
        (Buffalo, "Giant buffalo", Extinct),
        (MarsupialLion, "Marsupial lion", Extinct),
        (Megalania, "Megalania", Extinct),
        (Uintatherium, "Uintatherium", Extinct),
        (Coryphodon, "Coryphodon", Extinct),
        (Numidotherium, "Numidotherium", Extinct),
        (Carodnia, "Carodnia", Extinct),
        (Notiolofos, "Notiolofos", Extinct),
        (GiantRhino, "Giant hornless rhinoceros", Extinct),
        (Embolotherium, "Embolotherium", Extinct),
        (Arsinoitherium, "Arsinoitherium", Extinct),
        (Palaeotherium, "Palaeotherium", Extinct),
        (Astrapothere, "Astrapothere", Extinct),
        (Gomphotherium, "Gomphotherium", Extinct),
        (Stegodon, "Stegodon", Extinct),
        (Dromornis, "Thunderbird", Extinct),
        (Moa, "Giant moa", Extinct),
        (ElephantBird, "Elephant bird", Extinct),
        (Elasmotherium, "Elasmotherium", Extinct),
        (Yak, "Wild yak", Living),
        (Muskox, "Muskox", Living),
        (MammothBones, "Mammoth skeleton", Extinct),
        (HornedBones, "Horned skeleton", Extinct),
        (BirdBones, "Giant bird skeleton", Extinct),
        (CatBones, "Big cat skeleton", Extinct),
    ]
};

fn creature_kind(creature: Creature) -> Named {
    match creature {
        Creature::Ancient(a) => (variant_id("animal/ancient", a), ancient_name(a), Extinct),
        Creature::Fossil(s) => {
            let (_, name, section) = row(&SPECIES, |r| r.0 == s);
            (variant_id("animal/fossil", s), name, section)
        }
        Creature::Living(a) => {
            let (_, name, section) = row(&ANIMALS, |r| r.0 == a);
            animal(a, name, section)
        }
    }
}

/// The row of a table that holds every variant; building the catalogue looks each of them up.
fn row<T: Copy>(table: &[T], is_it: impl Fn(&T) -> bool) -> T {
    let found = table.iter().copied().find(is_it);
    found.expect("every creature has a row")
}

fn ancient_name(ancient: Ancient) -> &'static str {
    use Ancient::*;
    match ancient {
        Browser => "Sauropod",
        Sleeper => "Theropod",
        Bones => "Dinosaur skeleton",
        Horned => "Horned dinosaur",
        Plated => "Stegosaur",
        Lystrosaurus => "Lystrosaurus",
        Proterosuchus => "Proterosuchus",
        Procolophonid => "Procolophonid",
        Arthropleura => "Giant millipede (Arthropleura)",
        Meganeura => "Giant dragonfly (Meganeura)",
        Sail => "Sail-backed synapsid",
        Tyrannosaur => "Tyrannosaur",
        Allosaur => "Allosaur",
        Abelisaur => "Abelisaur",
        Coelophysoid => "Crested theropod",
        Ankylosaur => "Ankylosaur",
        Nodosaur => "Nodosaur",
        Iguanodont => "Iguanodont",
        Edmontosaur => "Edmontosaurus",
        Torvosaur => "Torvosaurus",
        Spinosaur => "Spinosaurus",
    }
}

fn camel_kind(camel: Camel) -> Named {
    let name = match camel {
        Camel::Dromedary => "Dromedary",
        Camel::Bactrian => "Bactrian camel",
    };
    animal(camel, name, Living)
}

const PERCHED: [PerchedAnimal; 11] = {
    use PerchedAnimal::*;
    [
        Songbird,
        Raptor,
        BaldEagle,
        ScarletMacaw,
        AfricanGrey,
        Eclectus,
        AfricanScopsOwl,
        CommonMarmoset,
        Koala,
        RingTailedLemur,
        ThreeToedSloth,
    ]
};

fn perched_kind(perched: PerchedAnimal) -> Named {
    use PerchedAnimal::*;
    let name = match perched {
        Songbird => "Songbird",
        Raptor => "Bird of prey",
        BaldEagle => "Bald eagle",
        ScarletMacaw => "Scarlet macaw",
        AfricanGrey => "African grey parrot",
        Eclectus => "Eclectus parrot",
        AfricanScopsOwl => "African scops owl",
        CommonMarmoset => "Common marmoset",
        Koala => "Koala",
        RingTailedLemur => "Ring-tailed lemur",
        ThreeToedSloth => "Three-toed sloth",
    };
    animal(perched, name, Living)
}

/// The birds on the telephone wires.
fn wire_bird_kind(bird: WireBird) -> Named {
    let name = match bird {
        WireBird::Pigeon => "Pigeon",
        WireBird::Crow => "Crow",
        WireBird::HoodedCrow => "Hooded crow",
        WireBird::HouseCrow => "House crow",
        WireBird::PiedCrow => "Pied crow",
    };
    animal(bird, name, Living)
}

/// The squirrels of the cities' trees.
fn squirrel_kind(squirrel: Squirrel) -> Named {
    let (id, name) = match squirrel {
        Squirrel::Grey => ("animal/greysquirrel", "Grey squirrel"),
        Squirrel::Fox => ("animal/foxsquirrel", "Fox squirrel"),
        Squirrel::Red => ("animal/redsquirrel", "Red squirrel"),
        Squirrel::Mexican => ("animal/mexicansquirrel", "Red-bellied squirrel"),
        Squirrel::Palm => ("animal/palmsquirrel", "Palm squirrel"),
        Squirrel::Plantain => ("animal/plantainsquirrel", "Plantain squirrel"),
        Squirrel::Finlaysons => ("animal/finlaysonssquirrel", "Finlayson's squirrel"),
    };
    (id.to_string(), name, Living)
}

/// The ducks of the ponds and rivers.
fn duck_kind(duck: Duck) -> Named {
    let (id, name) = match duck {
        Duck::Mallard => ("animal/mallard", "Mallard"),
        Duck::BlackDuck => ("animal/blackduck", "American black duck"),
        Duck::WoodDuck => ("animal/woodduck", "Wood duck"),
        Duck::Mandarin => ("animal/mandarinduck", "Mandarin duck"),
        Duck::SpotBilled => ("animal/spotbilledduck", "Spot-billed duck"),
        Duck::PacificBlack => ("animal/pacificblackduck", "Pacific black duck"),
        Duck::YellowBilled => ("animal/yellowbilledduck", "Yellow-billed duck"),
        Duck::Whistling => ("animal/whistlingduck", "White-faced whistling duck"),
        Duck::Muscovy => ("animal/muscovyduck", "Muscovy duck"),
        Duck::Pintail => ("animal/yellowbilledpintail", "Yellow-billed pintail"),
        Duck::Early => return ("animal/fossil/duck".to_string(), "Early duck", Extinct),
    };
    (id.to_string(), name, Living)
}

fn hippo_kind(hippo: Hippo) -> Named {
    let (id, name, section) = match hippo {
        Hippo::Common => ("animal/hippo", "Hippo", Living),
        Hippo::Malagasy => ("animal/fossil/malagasyhippo", "Malagasy hippo", Extinct),
    };
    (id.to_string(), name, section)
}

/// The monkeys that swing through the forests, and the gibbon.
fn monkey_kind(monkey: Monkey) -> Named {
    let (id, name) = match monkey {
        Monkey::Spider => ("animal/spidermonkey", "Spider monkey"),
        Monkey::BlackSpider => ("animal/blackspidermonkey", "Black spider monkey"),
        Monkey::Guereza => ("animal/guereza", "Colobus monkey"),
        Monkey::Douc => ("animal/douc", "Red-shanked douc"),
        Monkey::HanumanLangur => ("animal/hanumanlangur", "Hanuman langur"),
        Monkey::LarGibbon => ("animal/largibbon", "White-handed gibbon"),
    };
    (id.to_string(), name, Living)
}

const RACCOON: (&str, &str) = ("animal/raccoon", "Raccoon");

const AT_SEA: [SeaAnimal; 13] = {
    use SeaAnimal::*;
    [
        Alligator,
        Crocodile,
        WaterMonitor,
        NileMonitor,
        Shark,
        Whale,
        Dolphin,
        Boto,
        SouthAsianDolphin,
        Megalodon,
        Basilosaurus,
        Plesiosaur,
        Mosasaur,
    ]
};

fn sea_kind(sea: SeaAnimal) -> Named {
    use SeaAnimal::*;
    let (name, section) = match sea {
        Alligator => ("Alligator", Living),
        Crocodile => ("Crocodile", Living),
        WaterMonitor => ("Water monitor", Living),
        NileMonitor => ("Nile monitor", Living),
        Shark => ("Shark", Living),
        Whale => ("Whale", Living),
        Dolphin => ("Dolphin", Living),
        Boto => ("Amazon river dolphin", Living),
        SouthAsianDolphin => ("South Asian river dolphin", Living),
        Megalodon => ("Megalodon", Extinct),
        Basilosaurus => ("Basilosaurus", Extinct),
        Plesiosaur => ("Plesiosaur", Extinct),
        Mosasaur => ("Mosasaur", Extinct),
    };
    animal(sea, name, section)
}

/// What swims round the nymph under the water.
fn swimmer_kind(swimmer: Swimmer) -> Named {
    use Swimmer::*;
    let (name, section) = match swimmer {
        Fry => ("Minnow", Living),
        Tetra => ("Tetra", Living),
        Perch => ("Perch", Living),
        Carp => ("Carp", Living),
        Trout => ("Trout", Living),
        ReefFish => ("Reef fish", Living),
        Bream => ("Sea bream", Living),
        Ganoid => ("Ganoid fish", Extinct),
        LobeFin => ("Lobe-finned fish", Extinct),
        Placoderm => ("Placoderm", Extinct),
        Jellyfish => ("Jellyfish", Living),
        Ammonite => ("Ammonite", Extinct),
        Trilobite => ("Trilobite", Extinct),
        Crab => ("Crab", Living),
        PondTurtle => ("Pond turtle", Living),
        Seahorse => ("Seahorse", Living),
        ElectricEel => ("Electric eel", Living),
        SeaStar => ("Sea star", Living),
        MantaRay => ("Manta ray", Living),
        Octopus => ("Octopus", Living),
        Manatee => ("Manatee", Living),
        Platypus => ("Platypus", Living),
        Swordfish => ("Swordfish", Living),
        Hammerhead => ("Hammerhead shark", Living),
        CombJelly => ("Comb jelly", Living),
        FireflySquid => ("Firefly squid", Living),
        // The same animals as the ones ashore.
        SeaTurtle => return creature_kind(Creature::Living(Animal::Turtle)),
        Penguin => return creature_kind(Creature::Living(Animal::Penguin)),
    };
    animal(swimmer, name, section)
}

fn livestock_kind(beast: Livestock) -> Named {
    use Livestock::*;
    let name = match beast {
        Cattle => "Cattle",
        Sheep => "Sheep",
        // The same animal as the wild-ranging herds'.
        Llama => return creature_kind(Creature::Living(Animal::Llama)),
        Zebu => "Zebu",
        Goat => "Goat",
        Pig => "Pig",
        Chicken => "Chicken",
        Buffalo => "Water buffalo",
        Horse => "Horse",
    };
    (variant_id("animal/farm", beast), name, Living)
}

/// The engines and cabs that lead a consist, oldest first.
const ENGINES: [Car; 20] = {
    use Car::*;
    [
        Pioneer,
        American,
        Pacific,
        Diesel,
        Hood,
        Electric,
        Bullet,
        Express,
        MetroCab,
        NewYorkCab,
        ChicagoCab,
        SkyTrainCab,
        LightCab,
        MonoCab,
        HangingCab,
        Trolley,
        Pcc,
        Toronto,
        Tram,
        Lisbon,
    ]
};
/// New Orleans' two lines.
const STREETCARS: [Car; 2] = [Car::StCharles, Car::Canal];

fn train_name(engine: Car) -> Option<&'static str> {
    use Car::*;
    Some(match engine {
        Pioneer => "Early steam train",
        American => "American-type steam train",
        Pacific => "Pacific steam train",
        Diesel => "Diesel train",
        Hood => "Freight train",
        Electric => "Electric train",
        Bullet => "Bullet train",
        Express => "High-speed train",
        MetroCab => "Metro train",
        NewYorkCab => "New York subway train",
        ChicagoCab => "Chicago 'L' train",
        SkyTrainCab => "Vancouver SkyTrain",
        LightCab => "Light rail train",
        MonoCab => "Monorail",
        HangingCab => "Suspended monorail",
        Trolley => "Early electric tram",
        Pcc => "PCC streetcar",
        Toronto => "Toronto streetcar",
        Tram => "Modern tram",
        Lisbon => "Lisbon tram",
        StCharles => "St. Charles streetcar",
        Canal => "Canal Street streetcar",
        Tender | Saloon | Coach | Boxcar | Tank | Trailer | Joint | Centre | Chicago | NewYork
        | SkyTrain | Metro | Mono | Hanging => return None,
    })
}

fn cable_kind(kind: cable::Kind) -> (&'static str, &'static str) {
    match kind {
        cable::Kind::Funicular => ("cable/funicular", "Funicular"),
        cable::Kind::California | cable::Kind::Mason | cable::Kind::Hyde => {
            ("cable/san-francisco", "San Francisco cable car")
        }
    }
}

const PHENOMENA: [Phenomenon; 16] = {
    use Phenomenon::*;
    [
        Vent(ActivityKind::Plume),
        LavaFountain,
        Vent(ActivityKind::LavaLake),
        Vent(ActivityKind::Fumarole),
        Vent(ActivityKind::Sulfur),
        Geyser,
        Rock(RockKind::SeaStack),
        Rock(RockKind::Arch),
        Rock(RockKind::Overhang),
        Rock(RockKind::Ledges),
        Rock(RockKind::KarstTower),
        Iceberg,
        PackIce,
        Mangroves,
        BambooGrove,
        VenusFlytrap,
    ]
};

fn phenomenon_kind(what: Phenomenon) -> (&'static str, &'static str) {
    use Phenomenon::*;
    match what {
        Vent(ActivityKind::Plume) => ("nature/eruption", "Erupting volcano"),
        LavaFountain => ("nature/lava-fountain", "Lava fountain"),
        Vent(ActivityKind::LavaLake) => ("nature/lava-lake", "Lava lake"),
        Vent(ActivityKind::Fumarole) => ("nature/fumarole", "Fumarole"),
        Vent(ActivityKind::Sulfur) => ("nature/burning-sulfur", "Burning sulfur"),
        Geyser => ("nature/geyser", "Erupting geyser"),
        Rock(RockKind::SeaStack) => ("nature/sea-stack", "Sea stack"),
        Rock(RockKind::Arch) => ("nature/arch", "Natural arch"),
        Rock(RockKind::Overhang) => ("nature/overhang", "Rock overhang"),
        Rock(RockKind::Ledges) => ("nature/ledges", "Rock ledges"),
        Rock(RockKind::KarstTower) => ("nature/karst-tower", "Karst tower"),
        Iceberg => ("nature/iceberg", "Iceberg"),
        PackIce => ("nature/pack-ice", "Pack ice"),
        Mangroves => ("nature/mangroves", "Mangrove forest"),
        BambooGrove => ("nature/bamboo-grove", "Bamboo grove"),
        VenusFlytrap => ("nature/venus-flytrap", "Venus flytrap"),
    }
}

/// Two entries of one name this near each other (km) are one landmark: Abu Simbel before and
/// after its move, the two arms of Versailles' Grand Canal.
const SAME_PLACE_KM: f64 = 20.0;

impl Catalogue {
    fn build() -> Catalogue {
        let mut all = Catalogue {
            kinds: Vec::new(),
            by_id: HashMap::new(),
        };
        all.animals();
        all.vehicles();
        for what in PHENOMENA {
            let (id, name) = phenomenon_kind(what);
            all.add(id.into(), name, Section::Phenomena);
        }
        all.landmarks();
        all
    }

    /// Adds a kind, unless its id is in already.
    fn add(&mut self, id: String, name: &str, section: Section) -> Find {
        if let Some(&find) = self.by_id.get(&id) {
            return find;
        }
        let find = Find(u16::try_from(self.kinds.len()).expect("fewer than 65,536 kinds"));
        self.kinds.push(Kind {
            id: id.clone(),
            name: name.into(),
            section,
        });
        self.by_id.insert(id, find);
        find
    }

    fn animals(&mut self) {
        let modern = modern::ALL
            .iter()
            .map(|&a| creature_kind(Creature::Living(a)));
        let fossil = cenozoic::ALL
            .iter()
            .map(|&s| creature_kind(Creature::Fossil(s)));
        let all: Vec<Named> = modern
            .chain([Camel::Dromedary, Camel::Bactrian].map(camel_kind))
            .chain([(SCORPION.0.to_string(), SCORPION.1, Living)])
            .chain(PERCHED.map(perched_kind))
            .chain(WireBird::ALL.map(wire_bird_kind))
            .chain(Squirrel::ALL.map(squirrel_kind))
            .chain(Duck::ALL.map(duck_kind))
            .chain([Hippo::Common, Hippo::Malagasy].map(hippo_kind))
            .chain(Monkey::ALL.map(monkey_kind))
            .chain([(RACCOON.0.to_string(), RACCOON.1, Living)])
            .chain(AT_SEA.map(sea_kind))
            .chain(Swimmer::ALL.map(swimmer_kind))
            .chain(Livestock::ALL.map(livestock_kind))
            .chain(fossil)
            .chain(Ancient::ALL.map(|a| creature_kind(Creature::Ancient(a))))
            .collect();
        for (id, name, section) in all {
            self.add(id, name, section);
        }
        for kind in Hominin::ARCHAIC {
            let id = kind.discovery_id().expect("archaic hominin has id");
            self.add(id.into(), kind.name(), Section::EarlyHumans);
        }
    }

    fn vehicles(&mut self) {
        for vessel in &shipped_table().types {
            self.add(format!("boat/{}", vessel.id), &vessel.name, Section::Boats);
        }
        for engine in ENGINES.into_iter().chain(STREETCARS) {
            let name = train_name(engine).expect("an engine leads a train");
            self.add(variant_id("train", engine), name, Section::Trains);
        }
        let cables = [cable::Kind::Funicular, cable::Kind::California].map(cable_kind);
        let buses = Bus::every().map(bus);
        let cables = cables.into_iter().chain([AERIAL_TRAM, GONDOLA, ESCALATOR]);
        for (id, name) in cables.chain(buses).chain([
            CONTAINER_TRUCK,
            CONTAINER_CRANE,
            TRACTOR,
            COMBINE_HARVESTER,
        ]) {
            self.add(id.into(), name, Section::Trains);
        }
        for (id, name) in Mill::ALL.map(windmill).into_iter().chain([WIND_TURBINE]) {
            self.add(id.into(), name, Section::Windmills);
        }
        let farms = solar::Kind::ALL.map(solar_farm);
        for (id, name) in farms.into_iter().chain([SOLAR_TOWER]) {
            self.add(id.into(), name, Section::Solar);
        }
        // Several pylons are one kind of find.
        let own = [Pylon::Barrel, Pylon::HFrame, Pylon::Tube, Pylon::Guyed].map(power_line);
        for (id, name) in own.into_iter().chain([SUBSTATION]) {
            self.add(id.into(), name, Section::Power);
        }
        for class in Tank::all() {
            self.add(
                variant_id("tank", class),
                class.frame().name,
                Section::Tanks,
            );
        }
        for model in Model::ALL {
            let name = model.airframe().name;
            self.add(variant_id("plane", model), name, Section::Aircraft);
        }
        for class in AirshipClass::all() {
            let id = variant_id("airship", class);
            self.add(id, class.frame().name, Section::Aircraft);
        }
        self.add("balloon/gas".into(), "Gas balloon", Section::Aircraft);
        self.add(
            "balloon/hotair".into(),
            "Hot-air balloon",
            Section::Aircraft,
        );
        for class in Warplane::all() {
            let id = variant_id("warplane", class);
            self.add(id, class.frame().name, Section::Aircraft);
        }
    }

    fn landmarks(&mut self) {
        let mut named: HashMap<&str, Vec<(&Entry, Find)>> = HashMap::new();
        for entry in table::shipped()
            .entries
            .iter()
            .filter(|e| e.part_of.is_none())
        {
            let id = format!("landmark/{}", entry.id);
            let twins = named.entry(&entry.name).or_default();
            let twin = twins
                .iter()
                .find(|(other, _)| apart_km(entry, other) < SAME_PLACE_KM);
            if let Some(&(_, find)) = twin {
                self.by_id.insert(id, find);
                continue;
            }
            let section = Section::Landmarks(LandmarkType::of(entry));
            let find = self.add(id, &entry.name, section);
            twins.push((entry, find));
        }
        let nature = Section::Landmarks(LandmarkType::Nature);
        for (id, name) in CANYONS {
            self.add(format!("canyon/{id}"), name, nature);
        }
        for (id, name) in volcano::named() {
            self.add(format!("volcano/{id}"), name, Section::Volcanoes);
        }
        for falls in falls::all() {
            self.add(fall_id(falls), &falls.name, Section::Waterfalls);
        }
        // A sunken town is a landmark already.
        let ships = wrecks::shipped().iter().filter(|w| w.ship.town().is_none());
        for wreck in ships {
            let section = if wreck.ship.is_art() {
                Section::Landmarks(LandmarkType::Art)
            } else {
                Section::Shipwrecks
            };
            // The two galleries of one museum are one find, as are the two later figures of Christ.
            let id = wreck_id(wreck.ship);
            if !self.by_id.contains_key(&id) {
                self.add(id, &wreck.name, section);
            }
        }
    }
}

fn wreck_id(ship: Ship) -> String {
    match ship.town() {
        Some(town) => format!("landmark/{town}"),
        None if matches!(ship, Ship::MusaManchones | Ship::MusaNizuc) => "sculpture/musa".into(),
        None if matches!(ship, Ship::ChristOfKeyLargo | Ship::ChristOfMolinere) => {
            "sculpture/christofthedeep".into()
        }
        None if ship.is_art() => variant_id("sculpture", ship),
        None => variant_id("wreck", ship),
    }
}

fn apart_km(a: &Entry, b: &Entry) -> f64 {
    let dir = |e: &Entry| latlon_to_geo(e.anchor[0], e.anchor[1]).0;
    dir(a).dot(dir(b)).clamp(-1.0, 1.0).acos() * EARTH_RADIUS_KM
}

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;
