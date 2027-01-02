//! The recorded sounds the game can play ([`Cue`]), their files and how far each carries, and a
//! [`Voice`]: a cue as one source sounds it (its pitch and level). The files are listed with
//! their sources and licences in `data/sounds/manifest.json`.

/// A recorded sound. Each has one or more files (variants), picked in turn so repeats differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cue {
    /// A small bird's song phrase.
    Songbird,
    /// A hawk's or eagle's scream.
    Raptor,
    /// A parrot's squawk.
    Parrot,
    /// An owl's hoot.
    Owl,
    /// A crow's caw.
    Crow,
    /// A pigeon's coo.
    Pigeon,
    /// A duck's quacks.
    Duck,
    /// A raccoon's chatter.
    Raccoon,
    /// A squirrel's alarm.
    Squirrel,
    /// An ape's or monkey's hoot or scream; pitched up for small monkeys and lemurs.
    Ape,
    /// A hiss: snakes, monitor lizards, tortoises.
    Hiss,
    /// A horse-like snort: zebras, rhinos, giraffes, early odd-toed grazers.
    Snort,
    /// A deer's bark or bellow.
    Deer,
    /// A pig-like grunt.
    Grunt,
    /// Cattle lowing: cattle, aurochs, bison, buffalo.
    Moo,
    /// A sheep's or goat's bleat.
    Bleat,
    /// A llama's hum (synthesised: `tools/sounds/synth_cues.py`).
    LlamaHum,
    /// A spit.
    Spit,
    /// An elephant's trumpet: elephants, mammoths, mastodons.
    Trumpet,
    /// A big cat's growl.
    Growl,
    /// A bear's growl.
    BearGrowl,
    /// Claws raking bark.
    BarkScratch,
    /// A crocodilian's closed-mouth bellow; pitched down for dinosaurs (sound plan D5).
    Bellow,
    /// A big flightless bird's low boom: ostriches, emus, terror birds (synthesised:
    /// `tools/sounds/synth_cues.py`).
    Boom,
    /// A phrase of a whale's song, heard far off under the water and a little way over it.
    Whale,
    /// A penguin colony's din (a loop).
    PenguinColony,
    /// A steam locomotive's chuffing (a loop; its rate follows the train's speed).
    SteamTrain,
    /// A diesel locomotive's engine and wheels (a loop).
    DieselTrain,
    /// An electric train's hum and wheels (a loop).
    ElectricTrain,
    /// A tram's or streetcar's motor and wheels (a loop).
    Tram,
    /// A steam whistle.
    SteamWhistle,
    /// A diesel or electric train's horn.
    TrainHorn,
    /// A tram's bell.
    TramBell,
    /// A pair of horses trotting in harness (a loop).
    HorseTeam,
    /// The creak and rumble of a cart behind oxen (a loop).
    OxCart,
    /// The putter of a three-wheeler's one cylinder (a loop).
    TukTuk,
    /// A smith's hammer on iron on the anvil.
    Anvil,
    /// A cleaver through to the block.
    Cleaver,
    /// One snip of a barber's scissors.
    Scissors,
    /// A tennis ball on a racket's strings.
    TennisHit,
    /// A tennis ball on the court.
    TennisBounce,
    /// A volleyball struck by a hand or forearm (synthesised: `tools/sounds/synth_cues.py`).
    VolleyballHit,
    /// A pitch in a catcher's glove.
    GlovePop,
    /// A ball thrown softly into a glove.
    GloveCatch,
    /// A bat swung through the air.
    BatSwish,
    /// A busy swimming pool: splashes, and children's cries (a loop).
    PoolCrowd,
    /// Someone going into deep water off a board (synthesised: `tools/sounds/synth_cues.py`).
    DiveSplash,
    /// A film song out of a minibus's loud speakers (a loop).
    FilmSong,
    /// An ambulance's siren (a loop).
    Siren,
    /// A cable car's or aerial ropeway's hum and clatter (a loop).
    CableCar,
    /// A propeller aircraft's engines (a loop).
    PropPlane,
    /// A jet aircraft's engines (a loop).
    JetEngine,
    /// A ship's engine, deep and slow (a loop).
    ShipEngine,
    /// A small motor boat (a loop).
    BoatMotor,
    /// A sailing ship's creaking timbers and rigging (a loop).
    SailCreak,
    /// A windmill's sails, shaft and stones; the wheel and rod of a pump; a turbine's blades.
    Windmill,
    WindPump,
    WindTurbine,
    /// Oars pulling through water (a loop).
    Oars,
    /// A geyser's eruption: the roar and rush of water and steam.
    GeyserErupt,
    /// Hot springs and mud pots bubbling (a loop).
    HotSpring,
    /// A restless volcano's deep rumble (a loop).
    VolcanoRumble,
    /// A volcano's belch or a lava fountain's burst: a distant boom.
    VolcanoBlast,
    /// A lava lake's gloop and crackle (a loop).
    LavaLake,
    /// A fumarole's steady hiss (a loop).
    Fumarole,
    /// A great waterfall's roar (a loop).
    Waterfall,
    /// A subway train coming into a station until it stands; an older one with squealing brakes.
    SubwayArrive,
    SubwayArriveOld,
    /// One setting off and away, its motors singing; an older one, its motors growling.
    SubwayLeave,
    SubwayLeaveOld,
    /// An express running through without a stop.
    SubwayPass,
    /// Its doors.
    SubwayDoorsOpen,
    SubwayDoorsClose,
    /// Two notes before they close (synthesised: `tools/sounds/synth_cues.py`).
    SubwayChime,
}

impl Cue {
    /// Every cue, for preloading and the tests.
    pub const ALL: [Cue; 74] = [
        Cue::Songbird,
        Cue::Raptor,
        Cue::Parrot,
        Cue::Owl,
        Cue::Crow,
        Cue::Pigeon,
        Cue::Duck,
        Cue::Raccoon,
        Cue::Squirrel,
        Cue::Ape,
        Cue::Hiss,
        Cue::Snort,
        Cue::Deer,
        Cue::Grunt,
        Cue::Moo,
        Cue::Bleat,
        Cue::LlamaHum,
        Cue::Spit,
        Cue::Trumpet,
        Cue::Growl,
        Cue::BearGrowl,
        Cue::BarkScratch,
        Cue::Bellow,
        Cue::Boom,
        Cue::Whale,
        Cue::PenguinColony,
        Cue::SteamTrain,
        Cue::DieselTrain,
        Cue::ElectricTrain,
        Cue::Tram,
        Cue::SteamWhistle,
        Cue::TrainHorn,
        Cue::TramBell,
        Cue::HorseTeam,
        Cue::OxCart,
        Cue::TukTuk,
        Cue::Anvil,
        Cue::Cleaver,
        Cue::Scissors,
        Cue::TennisHit,
        Cue::TennisBounce,
        Cue::VolleyballHit,
        Cue::GlovePop,
        Cue::GloveCatch,
        Cue::BatSwish,
        Cue::PoolCrowd,
        Cue::DiveSplash,
        Cue::FilmSong,
        Cue::Siren,
        Cue::CableCar,
        Cue::PropPlane,
        Cue::JetEngine,
        Cue::ShipEngine,
        Cue::BoatMotor,
        Cue::SailCreak,
        Cue::Windmill,
        Cue::WindPump,
        Cue::WindTurbine,
        Cue::Oars,
        Cue::GeyserErupt,
        Cue::HotSpring,
        Cue::VolcanoRumble,
        Cue::VolcanoBlast,
        Cue::LavaLake,
        Cue::Fumarole,
        Cue::Waterfall,
        Cue::SubwayArrive,
        Cue::SubwayArriveOld,
        Cue::SubwayLeave,
        Cue::SubwayLeaveOld,
        Cue::SubwayPass,
        Cue::SubwayDoorsOpen,
        Cue::SubwayDoorsClose,
        Cue::SubwayChime,
    ];

    /// Whether it is only heard in one city's subway, so that its file is not fetched until the
    /// fly is there.
    pub fn is_subway(self) -> bool {
        use Cue::*;
        matches!(
            self,
            SubwayArrive
                | SubwayArriveOld
                | SubwayLeave
                | SubwayLeaveOld
                | SubwayPass
                | SubwayDoorsOpen
                | SubwayDoorsClose
                | SubwayChime
        )
    }

    /// The cue's files under `assets/sounds/`.
    pub fn files(self) -> &'static [&'static str] {
        self.files_part_1()
            .or_else(|| self.files_part_2())
            .or_else(|| self.files_part_3())
            .expect("every Cue variant has audio files")
    }

    fn files_part_1(self) -> Option<&'static [&'static str]> {
        use Cue::*;
        Some(match self {
            Songbird => &[
                "animals/songbird_1.ogg",
                "animals/songbird_2.ogg",
                "animals/songbird_3.ogg",
            ],
            Raptor => &["animals/raptor_1.ogg", "animals/raptor_2.ogg"],
            Parrot => &["animals/parrot_1.ogg", "animals/parrot_2.ogg"],
            Owl => &["animals/owl_1.ogg", "animals/owl_2.ogg"],
            Crow => &["animals/crow_1.ogg", "animals/crow_2.ogg"],
            Pigeon => &["animals/pigeon_1.ogg", "animals/pigeon_2.ogg"],
            Duck => &[
                "animals/duck_1.ogg",
                "animals/duck_2.ogg",
                "animals/duck_3.ogg",
            ],
            Raccoon => &["animals/raccoon_1.ogg", "animals/raccoon_2.ogg"],
            Squirrel => &["animals/squirrel_1.ogg", "animals/squirrel_2.ogg"],
            Ape => &["animals/ape_1.ogg", "animals/ape_2.ogg"],
            Hiss => &["animals/hiss_1.ogg", "animals/hiss_2.ogg"],
            Snort => &["animals/snort_1.ogg", "animals/snort_2.ogg"],
            Deer => &["animals/deer_1.ogg", "animals/deer_2.ogg"],
            Grunt => &["animals/grunt_1.ogg", "animals/grunt_2.ogg"],
            _ => return None,
        })
    }

    fn files_part_2(self) -> Option<&'static [&'static str]> {
        use Cue::*;
        Some(match self {
            Moo => &["animals/moo_1.ogg", "animals/moo_2.ogg"],
            Bleat => &["animals/bleat_1.ogg", "animals/bleat_2.ogg"],
            LlamaHum => &["animals/llama_hum_1.ogg"],
            Spit => &["animals/spit_1.ogg"],
            Trumpet => &["animals/trumpet_1.ogg", "animals/trumpet_2.ogg"],
            Growl => &["animals/growl_1.ogg", "animals/growl_2.ogg"],
            BearGrowl => &["animals/bear_growl_1.ogg", "animals/bear_growl_2.ogg"],
            BarkScratch => &["animals/bark_scratch_1.ogg"],
            Bellow => &["animals/bellow_1.ogg", "animals/bellow_2.ogg"],
            Boom => &["animals/boom_1.ogg"],
            Whale => &[
                "animals/whale_1.ogg",
                "animals/whale_2.ogg",
                "animals/whale_3.ogg",
                "animals/whale_4.ogg",
            ],
            PenguinColony => &["animals/penguin_colony.ogg"],
            GeyserErupt => &["earth/geyser_1.ogg", "earth/geyser_2.ogg"],
            HotSpring => &["earth/hot_spring.ogg"],
            _ => return None,
        })
    }

    fn files_part_3(self) -> Option<&'static [&'static str]> {
        use Cue::*;
        Some(match self {
            PoolCrowd => &["people/pool_crowd.ogg"],
            VolcanoRumble => &["earth/volcano_rumble.ogg"],
            VolcanoBlast => &["earth/volcano_blast_1.ogg", "earth/volcano_blast_2.ogg"],
            LavaLake => &["earth/lava_lake.ogg"],
            Fumarole => &["earth/fumarole.ogg"],
            Waterfall => &["earth/waterfall.ogg"],
            _ => self.vehicle_files(),
        })
    }

    /// [`Cue::files`] of what carries people and goods. None for any other cue.
    fn vehicle_files(self) -> &'static [&'static str] {
        use Cue::*;
        match self {
            SteamTrain => &["vehicles/steam_train.ogg"],
            DieselTrain => &["vehicles/diesel_train.ogg"],
            ElectricTrain => &["vehicles/electric_train.ogg"],
            Tram => &["vehicles/tram.ogg"],
            SteamWhistle => &[
                "vehicles/steam_whistle_1.ogg",
                "vehicles/steam_whistle_2.ogg",
            ],
            TrainHorn => &["vehicles/train_horn_1.ogg", "vehicles/train_horn_2.ogg"],
            TramBell => &["vehicles/tram_bell_1.ogg"],
            HorseTeam => &["ambient/hooves.ogg"],
            OxCart => &["vehicles/ox_cart.ogg"],
            TukTuk => &["vehicles/tuk_tuk.ogg"],
            FilmSong => &["vehicles/minibus_song_1.ogg", "vehicles/minibus_song_2.ogg"],
            Siren => &["vehicles/siren_1.ogg", "vehicles/siren_2.ogg"],
            CableCar => &["vehicles/cable_car.ogg"],
            PropPlane => &["vehicles/prop_plane.ogg"],
            JetEngine => &["vehicles/jet_engine.ogg"],
            ShipEngine => &["vehicles/ship_engine.ogg"],
            BoatMotor => &["vehicles/boat_motor.ogg"],
            SailCreak => &["vehicles/sail_creak.ogg"],
            Oars => &["vehicles/oars.ogg"],
            Windmill => &["wind/windmill.ogg"],
            WindPump => &["wind/wind_pump.ogg"],
            WindTurbine => &["wind/wind_turbine.ogg"],
            _ => self.subway_files(),
        }
    }

    fn subway_files(self) -> &'static [&'static str] {
        use Cue::*;
        match self {
            SubwayArrive => &["vehicles/subway_arrive_1.ogg"],
            SubwayArriveOld => &["vehicles/subway_arrive_2.ogg"],
            SubwayLeave => &["vehicles/subway_leave_1.ogg"],
            SubwayLeaveOld => &["vehicles/subway_leave_2.ogg"],
            SubwayPass => &["vehicles/subway_pass.ogg"],
            SubwayDoorsOpen => &["vehicles/subway_doors_open.ogg"],
            SubwayDoorsClose => &["vehicles/subway_doors_close.ogg"],
            SubwayChime => &["vehicles/subway_chime.ogg"],
            _ => self.workshop_files(),
        }
    }

    /// [`Cue::files`] of what people do at their work and their games.
    fn workshop_files(self) -> &'static [&'static str] {
        match self {
            Cue::Anvil => &["people/anvil_1.ogg", "people/anvil_2.ogg"],
            Cue::Cleaver => &["people/cleaver_1.ogg", "people/cleaver_2.ogg"],
            Cue::Scissors => &["people/scissors_1.ogg", "people/scissors_2.ogg"],
            Cue::TennisHit => &[
                "people/tennis_hit_1.ogg",
                "people/tennis_hit_2.ogg",
                "people/tennis_hit_3.ogg",
            ],
            Cue::TennisBounce => &["people/tennis_bounce_1.ogg", "people/tennis_bounce_2.ogg"],
            Cue::VolleyballHit => &[
                "people/volleyball_hit_1.ogg",
                "people/volleyball_hit_2.ogg",
                "people/volleyball_hit_3.ogg",
            ],
            Cue::GlovePop => &[
                "people/glove_pop_1.ogg",
                "people/glove_pop_2.ogg",
                "people/glove_pop_3.ogg",
            ],
            Cue::GloveCatch => &["people/glove_catch_1.ogg", "people/glove_catch_2.ogg"],
            Cue::DiveSplash => &["people/dive_splash_1.ogg", "people/dive_splash_2.ogg"],
            Cue::BatSwish => &["people/bat_swish_1.ogg", "people/bat_swish_2.ogg"],
            _ => &[],
        }
    }

    /// The distance (m) beyond which the cue is not heard at all.
    pub fn reach_m(self) -> f32 {
        use Cue::*;
        match self {
            Spit | BarkScratch | Scissors => 25.0,
            Cleaver | TennisBounce | GloveCatch | BatSwish => 45.0,
            Songbird | Pigeon | Duck | Raccoon | Squirrel | Hiss | Bleat | LlamaHum | Grunt => 60.0,
            Parrot | Snort | Owl | Deer | Moo => 120.0,
            PoolCrowd => 160.0,
            Raptor | Crow | Ape | Growl | BearGrowl | Boom => 180.0,
            Trumpet | Bellow => 300.0,
            PenguinColony | Whale => 400.0,
            SailCreak | Oars | HotSpring => 60.0,
            Windmill | WindPump | Anvil | TennisHit | VolleyballHit | GlovePop | DiveSplash => 90.0,
            WindTurbine => 350.0,
            Fumarole => 250.0,
            LavaLake => 500.0,
            GeyserErupt => 900.0,
            VolcanoRumble => 4000.0,
            Waterfall => 5000.0,
            VolcanoBlast => 8000.0,
            CableCar | TramBell | HorseTeam | OxCart | TukTuk => 150.0,
            Tram | BoatMotor | FilmSong => 250.0,
            DieselTrain | ElectricTrain | ShipEngine | Siren => 500.0,
            SteamTrain => 700.0,
            PropPlane | SteamWhistle | TrainHorn => 1500.0,
            JetEngine => 2500.0,
            SubwayDoorsOpen | SubwayDoorsClose | SubwayChime => 70.0,
            SubwayArrive | SubwayArriveOld | SubwayLeave | SubwayLeaveOld | SubwayPass => 220.0,
        }
    }

    /// How far (m) the cue carries through the water to the nymph, for a call made in the water;
    /// `None` for a sound of the air, which reaches it muffled.
    pub fn reach_in_water_m(self) -> Option<f32> {
        (self == Cue::Whale).then_some(1400.0)
    }

    /// The fewest seconds between two plays of the cue, so that a herd that notices the fly
    /// together doesn't sound as one loud chord. Each ball is struck or caught in its own time, and
    /// all are heard.
    pub fn gap_s(self) -> f64 {
        match self {
            Cue::TennisHit | Cue::TennisBounce | Cue::VolleyballHit => 0.03,
            Cue::GlovePop | Cue::GloveCatch | Cue::BatSwish | Cue::DiveSplash => 0.03,
            _ => 0.6,
        }
    }

    /// Whether the cue loops while its source is near, rather than playing once.
    pub fn loops(self) -> bool {
        use Cue::*;
        matches!(
            self,
            PenguinColony
                | SteamTrain
                | DieselTrain
                | ElectricTrain
                | Tram
                | HorseTeam
                | OxCart
                | TukTuk
                | FilmSong
                | Siren
                | CableCar
                | PropPlane
                | JetEngine
                | ShipEngine
                | BoatMotor
                | SailCreak
                | Windmill
                | WindPump
                | WindTurbine
                | Oars
                | HotSpring
                | PoolCrowd
                | VolcanoRumble
                | LavaLake
                | Fumarole
                | Waterfall
        )
    }
}

/// A cue as one source sounds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    pub cue: Cue,
    /// Playback rate: below 1 sounds bigger and lower (a dinosaur's bellow is a crocodile's,
    /// slowed), above 1 smaller.
    pub rate: f32,
    /// Level relative to the cue's own (dB).
    pub level_db: f32,
}

impl Voice {
    pub const fn of(cue: Cue) -> Self {
        Self {
            cue,
            rate: 1.0,
            level_db: 0.0,
        }
    }
    pub const fn pitched(cue: Cue, rate: f32) -> Self {
        Self {
            cue,
            rate,
            level_db: 0.0,
        }
    }
    pub const fn at(self, level_db: f32) -> Self {
        Self { level_db, ..self }
    }
    /// How far this voice carries: a slowed (bigger) voice carries further.
    pub fn reach_m(self) -> f32 {
        self.cue.reach_m() / self.rate.clamp(0.5, 2.0).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_cue_is_listed_once_and_its_files_exist() {
        let mut seen = std::collections::BTreeSet::new();
        for cue in Cue::ALL {
            assert!(seen.insert(cue), "{cue:?} listed twice");
            assert!(!cue.files().is_empty(), "{cue:?}");
            for file in cue.files() {
                let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../timefly/assets/sounds")
                    .join(file);
                assert!(path.is_file(), "{cue:?}: {file} is missing");
            }
        }
    }

    #[test]
    fn bigger_voices_carry_further() {
        let croc = Voice::of(Cue::Bellow);
        let dinosaur = Voice::pitched(Cue::Bellow, 0.6);
        assert!(dinosaur.reach_m() > croc.reach_m());
    }

    #[test]
    fn every_cue_carries_as_far_as_its_kind_of_source() {
        for cue in Cue::ALL {
            let reach = cue.reach_m();
            assert!((25.0..=8000.0).contains(&reach), "{cue:?}: {reach} m");
        }
        // A bird's song is close; an engine carries; an eruption most of all.
        assert!(Cue::Songbird.reach_m() < Cue::Trumpet.reach_m());
        assert!(Cue::Trumpet.reach_m() < Cue::JetEngine.reach_m());
        assert!(Cue::JetEngine.reach_m() < Cue::VolcanoBlast.reach_m());
        assert_eq!(Cue::Spit.reach_m(), 25.0);
        assert_eq!(Cue::SteamTrain.reach_m(), 700.0);
    }

    #[test]
    fn only_a_whale_calls_in_the_water_and_there_it_carries_farther() {
        for cue in Cue::ALL {
            let in_water = cue.reach_in_water_m();
            assert_eq!(in_water.is_some(), cue == Cue::Whale, "{cue:?}");
            assert!(in_water.is_none_or(|reach| reach > 2.0 * cue.reach_m()));
        }
    }
}
