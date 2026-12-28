use super::*;
use timefly_core::deep_time::CalendarYear;
use timefly_core::transport::subway::stations;

#[test]
fn an_arrival_ends_as_the_train_stands() {
    for stock in Stock::ALL {
        let at = |stage| heard(stock, stage).expect("a recording");
        let (coming, since) = at(Stage::Coming(0.0));
        let (standing, then) = at(Stage::Standing(0.0));
        assert_eq!((coming, since), (standing, then));
        // The brakes' end goes on into the stop, then the departure begins at its beginning.
        assert_ne!(at(Stage::Leaving(0.0)).0, standing);
        assert_eq!(at(Stage::Leaving(1.5)).1, 1.5);
        assert!(at(Stage::Through(-2.0)).1 > at(Stage::Through(2.0)).1);
    }
    let cue = |stock| heard(stock, Stage::Leaving(0.0)).unwrap().0.cue;
    assert_eq!(cue(Stock::R142), Cue::SubwayLeave);
    assert_eq!(cue(Stock::Redbird), Cue::SubwayLeaveOld);
}

#[test]
fn a_car_brightens_as_it_comes_out() {
    assert_eq!((step_of(0.0), step_of(1.0)), (0, STEPS - 1));
    assert!((1..STEPS - 1).contains(&step_of(0.5)));
}

#[test]
fn the_recordings_are_as_long_as_the_trains_are_timed_by() {
    use bevy_kira_audio::prelude::StaticSoundData;
    let length = |cue: Cue| {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../timefly/assets/sounds")
            .join(cue.files()[0]);
        let sound = StaticSoundData::from_file(file).expect("a sound");
        sound.duration().as_secs_f64()
    };
    assert!((length(Cue::SubwayArrive) - takes::ARRIVE_S).abs() < 0.1);
    assert!((length(Cue::SubwayArriveOld) - takes::ARRIVE_OLD_S).abs() < 0.1);
    assert!(length(Cue::SubwayPass) > takes::PASS_AT_S + 5.0);
}

/// Every station's trains stay in their halls' tracks, clear of the platforms.
#[test]
fn cars_keep_off_the_platforms() {
    for station in stations() {
        for service in services(station, CalendarYear::PRESENT) {
            let hall = &station.halls[service.hall];
            let track = hall.tracks[service.track];
            let half = service.stock.half_width_m();
            for edge in hall.platforms.iter().flatten() {
                let gap = (edge - track).abs() - half;
                assert!(gap > 0.1, "{} {track}: {gap}", station.name);
            }
        }
    }
}
