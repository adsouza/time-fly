use super::*;
use std::collections::HashSet;

/// Saved sightings refer to these: an id must never change.
#[test]
fn saved_ids_still_name_their_kinds() {
    for (id, name) in [
        ("animal/snowleopard", "Snow leopard"),
        ("animal/fossil/smilodon", "Smilodon"),
        ("animal/ancient/browser", "Sauropod"),
        ("animal/farm/buffalo", "Water buffalo"),
        ("animal/dromedary", "Dromedary"),
        ("animal/scorpion", "Scorpion"),
        ("animal/scarletmacaw", "Scarlet macaw"),
        ("animal/pigeon", "Pigeon"),
        ("animal/crow", "Crow"),
        ("animal/hoodedcrow", "Hooded crow"),
        ("animal/housecrow", "House crow"),
        ("animal/piedcrow", "Pied crow"),
        ("animal/greysquirrel", "Grey squirrel"),
        ("animal/raccoon", "Raccoon"),
        ("animal/mallard", "Mallard"),
        ("animal/fossil/duck", "Early duck"),
        ("animal/boto", "Amazon river dolphin"),
        ("hominin/neanderthal", "Neanderthal"),
        ("hominin/denisovan", "Denisovan"),
        ("hominin/erectus", "Homo erectus"),
        ("hominin/floresiensis", "Homo floresiensis"),
        ("hominin/australopithecus", "Australopithecus"),
        ("boat/chinese-junk", "Chinese junk"),
        ("train/bullet", "Bullet train"),
        ("train/pcc", "PCC streetcar"),
        ("cable/funicular", "Funicular"),
        ("plane/b747", "Boeing 747-400"),
        ("airship/lz127", "Graf Zeppelin"),
        ("airship/gz20", "Goodyear GZ-20 blimp"),
        ("balloon/gas", "Gas balloon"),
        ("balloon/hotair", "Hot-air balloon"),
        ("warplane/huey", "Bell Huey helicopter"),
        ("warplane/mig21", "MiG-21"),
        ("tank/t54", "T-54 tank"),
        ("nature/geyser", "Erupting geyser"),
        ("landmark/stonehenge", "Stonehenge"),
        ("wreck/thistlegorm", "SS Thistlegorm"),
        ("wreck/queenannesrevenge", "Queen Anne's Revenge"),
        ("sculpture/christoftheabyss", "Christ of the Abyss"),
        ("sculpture/christofthedeep", "Christ of the Deep"),
        ("sculpture/oceanatlas", "Ocean Atlas"),
        ("sculpture/musa", "Museo Subacuático de Arte"),
    ] {
        let find = Find::by_id(id).unwrap_or_else(|| panic!("{id} is gone"));
        assert_eq!(find.kind().name, name);
        assert_eq!(find.kind().id, id);
    }
    assert_eq!(Find::by_id("animal/unicorn"), None);
}

#[test]
fn every_kind_stands_once_in_one_section_and_every_section_has_some() {
    let ids: HashSet<_> = kinds().iter().map(|k| &k.id).collect();
    assert_eq!(ids.len(), kinds().len());
    let sections: Vec<Section> = Chapter::ALL
        .into_iter()
        .flat_map(Chapter::sections)
        .collect();
    for section in &sections {
        let names: Vec<_> = kinds()
            .iter()
            .filter(|k| k.section == *section)
            .map(|k| &k.name)
            .collect();
        println!("{:4} {}", names.len(), section.name());
        assert!(!names.is_empty(), "{section:?}");
        if !matches!(section, Section::Landmarks(_)) {
            let unique: HashSet<_> = names.iter().collect();
            assert_eq!(unique.len(), names.len(), "{section:?} repeats a name");
        }
    }
    assert!(kinds().iter().all(|k| sections.contains(&k.section)));
}

#[test]
fn everything_the_game_draws_has_a_kind() {
    for &a in modern::ALL {
        Find::creature(Creature::Living(a));
    }
    for &s in cenozoic::ALL {
        Find::creature(Creature::Fossil(s));
    }
    for h in Hominin::ARCHAIC {
        assert!(Find::hominin(h).is_some(), "{h:?}");
    }
    assert_eq!(Find::hominin(Hominin::Sapiens), None);
    PERCHED.into_iter().map(Find::perched).for_each(drop);
    WireBird::ALL
        .into_iter()
        .map(Find::wire_bird)
        .for_each(drop);
    Squirrel::ALL.into_iter().map(Find::squirrel).for_each(drop);
    Find::raccoon();
    Duck::ALL.into_iter().map(Find::duck).for_each(drop);
    [Hippo::Common, Hippo::Malagasy]
        .into_iter()
        .map(Find::hippo)
        .for_each(drop);
    Monkey::ALL.into_iter().map(Find::monkey).for_each(drop);
    AT_SEA.into_iter().map(Find::at_sea).for_each(drop);
    Swimmer::ALL.into_iter().map(Find::swimmer).for_each(drop);
    Livestock::ALL
        .into_iter()
        .map(Find::livestock)
        .for_each(drop);
    PHENOMENA.into_iter().map(Find::phenomenon).for_each(drop);
    Model::ALL.into_iter().map(Find::aircraft).for_each(drop);
    AirshipClass::all().map(Find::airship).for_each(drop);
    Find::balloon(false);
    Find::balloon(true);
    Warplane::all().map(Find::warplane).for_each(drop);
    Tank::all().map(Find::tank).for_each(drop);
    [true, false]
        .into_iter()
        .map(Find::aerialway)
        .for_each(drop);
    for kind in Bus::every() {
        Find::bus(kind);
    }
    Find::container_truck();
    Find::container_crane();
    Find::tractor();
    Find::combine_harvester();
    Find::wind_turbine();
    let _ = Mill::ALL.map(Find::windmill);
    let _ = solar::Kind::ALL.map(|kind| Find::solar(Some(kind)));
    Find::solar(None);
    let _ = Pylon::ALL.map(|pylon| Find::power_line(Some(pylon)));
    Find::power_line(None);
    Find::scorpion();
    Find::camel(Camel::Bactrian);
    Find::cable_car(cable::Kind::Hyde);
    for vessel in &shipped_table().types {
        assert!(Find::boat(&vessel.id).is_some(), "{}", vessel.id);
    }
    for wreck in wrecks::shipped() {
        Find::wreck(wreck.ship);
    }
    assert_eq!(Find::wreck(Ship::Canopus).kind().id, "landmark/canopus");
    let galleries = [Ship::MusaManchones, Ship::MusaNizuc].map(Find::wreck);
    assert_eq!(galleries[0], galleries[1]);
    let art = Section::Landmarks(LandmarkType::Art);
    assert_eq!(galleries[0].kind().section, art);
    // A farm's llamas are the llamas of the Andes.
    let llama = Find::creature(Creature::Living(Animal::Llama));
    assert_eq!(Find::livestock(Livestock::Llama), llama);
}

/// Every service that runs is led by a car with a name.
#[test]
fn every_train_that_runs_has_a_kind() {
    use crate::deep_time::CalendarYear;
    use crate::transport::stock::service;
    let places = [
        (41.88, -87.63),
        (40.75, -73.98),
        (49.28, -123.12),
        (51.5, -0.1),
    ];
    for year in 1830..=2026 {
        let year = CalendarYear::from_chronology(year).unwrap();
        for class in 0..=12 {
            for (tram, freight) in [(false, false), (false, true), (true, false)] {
                for place in places {
                    let engine = service(tram, year, class, freight, place).engine();
                    assert!(Find::train(engine).is_some(), "{engine:?}");
                }
            }
        }
    }
    assert_eq!(Find::train(Car::Coach), None);
}

#[test]
fn a_part_counts_for_its_whole_and_a_moved_landmark_for_one() {
    let entry = |id: &str| {
        let mut all = table::shipped().entries.iter();
        all.find(|e| e.id == id).expect("a shipped landmark")
    };
    let find = |id: &str| Find::landmark(entry(id));
    assert_eq!(find("st-basil"), find("kremlin-dormition"));
    assert_eq!(find("abu-simbel-original"), find("abu-simbel"));
    // Two cathedrals of one name stand in two cities.
    assert_ne!(
        find("st-pauls-cathedral"),
        find("melbourne-st-pauls-cathedral")
    );
    let stadium = &crate::landmarks::stadiums::shipped().entries[0];
    assert_eq!(Find::landmark(stadium), None);
}

#[test]
fn volcanoes_and_canyons_are_landmarks_where_and_when_they_stand() {
    use crate::geo::geo_to_render;
    let at = |lat, lon, age| {
        let dir = geo_to_render(latlon_to_geo(lat, lon));
        natural_landmarks(dir, YearsBp(age))
            .map(|f| f.kind().name.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(at(35.361, 138.728, 0.0), ["Fuji"]);
    assert_eq!(at(19.493, -102.251, 0.0), ["Par\u{ed}cutin"]);
    // Par\u{ed}cutin rose from a cornfield in 1943.
    assert_eq!(at(19.493, -102.251, 500.0), [""; 0]);
    // Phantom Ranch is down in the canyon; the South Rim's village is not.
    assert_eq!(at(36.105, -112.095, 0.0), ["Grand Canyon"]);
    assert_eq!(at(36.02, -112.10, 0.0), [""; 0]);
    assert_eq!(at(36.105, -112.095, 66e6), [""; 0]);
    for b in &fine_relief::shipped().boxes {
        let unnamed = no_canyon(&b.id);
        assert_ne!(
            CANYONS.iter().any(|(id, _)| *id == b.id),
            unnamed,
            "{} has no name",
            b.id
        );
    }
    // The gorges under Olympus are cut as deep as a canyon, and are none.
    let mut deep = 0;
    for i in 0..50 {
        for j in 0..50 {
            let (lat, lon) = (40.03 + 0.0024 * f64::from(i), 22.25 + 0.0044 * f64::from(j));
            let cut = fine_relief::shipped().canyon_at(geo_to_render(latlon_to_geo(lat, lon)));
            deep += u32::from(cut.is_some());
            assert_eq!(at(lat, lon, 0.0), [""; 0], "{lat} {lon}");
        }
    }
    assert!(deep > 0);
}
