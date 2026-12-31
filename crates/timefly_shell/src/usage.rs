//! Notices when the player dives, which years they fly in and which animals, vehicles, natural
//! phenomena and landmarks they come across, for the count of how the game is played: the web page
//! sends it (`packaging/web/usage.js`), the desktop packages do so themselves ([`native`]). Only
//! that: never the fly's position.
use bevy::prelude::*;
use timefly_core::deep_time::{CULTURAL_STOP_MAX_AGE, YearsBp, format_years_bp};
use timefly_core::discoveries::{Find, Kind};

use crate::diagnostics::aspects::DiagnosticsAppExt;
use crate::discoveries::Sighted;
use crate::navigation::{DescentTo, ResumeDescent};
use crate::region::{RegionEntered, RegionLeft, RegionSnapshotChanged};

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

/// Something that happened, to be counted the first time it does in this launch or page load.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Count {
    /// Its path in GoatCounter.
    pub id: String,
    /// What GoatCounter shows beside it.
    pub name: String,
}

impl Count {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Count {
            id: id.into(),
            name: name.into(),
        }
    }

    fn log(&self) {
        debug!(id = self.id, "usage: noticed");
    }
}

/// Notices dives, years and sightings. On the web the page counts them; the desktop
/// packages add [`native::NativeUsagePlugin`].
pub struct UsagePlugin;

impl Plugin for UsagePlugin {
    #[tracing::instrument(name = "UsagePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        // Before a flight that is resumed can land, which ends its `ResumeDescent`.
        app.add_structured_domain_event(Count::log).add_systems(
            Update,
            (|mut counts: MessageWriter<Count>| {
                counts.write(Count::new("dived", "Dived into a region"));
            })
            .run_if(dived)
            .after(crate::region::RegionSystems)
            .before(crate::application::schedule::NavigationSystems),
        );
        app.add_systems(
            Last,
            (
                years_flown_in.pipe(
                    |In(years): In<Vec<YearsBp>>, mut counts: MessageWriter<Count>| {
                        counts.write_batch(
                            years
                                .into_iter()
                                .map(year_name)
                                .map(|year| Count::new(format!("year/{year}"), year)),
                        );
                    },
                ),
                |mut sighted: MessageReader<Sighted>, mut counts: MessageWriter<Count>| {
                    counts.write_batch(
                        sighted
                            .read()
                            .filter_map(kind_sighted)
                            .map(|kind| Count::new(&*kind.id, &*kind.name)),
                    );
                },
            )
                .in_set(Noticing),
        );
        #[cfg(target_arch = "wasm32")]
        app.add_systems(
            Last,
            (|mut counts: MessageReader<Count>| {
                for Count { id, name } in counts.read() {
                    crate::web_startup::count_usage(id, name);
                }
            })
            .after(Noticing),
        );
    }
}

/// The systems that notice what to count; what sends the counts runs after them.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Noticing;

/// Whether the player has just dived: entered a region from the globe because they wanted to. A hop
/// comes from another region, and the game itself takes them to a saved or shared place.
pub fn dived(
    mut left: MessageReader<RegionLeft>,
    mut entered: MessageReader<RegionEntered>,
    resuming: Option<Res<ResumeDescent>>,
    mut in_region: Local<bool>,
) -> bool {
    if left.read().count() > 0 {
        *in_region = false;
    }
    if entered.read().count() == 0 {
        return false;
    }
    let asked = resuming.is_none_or(|r| r.to_what == DescentTo::OwnPlace);
    !std::mem::replace(&mut *in_region, true) && asked
}

/// The dates of the regions the fly has come to, from the globe, a neighbour or another date. The
/// slider passes many more over the globe, which nobody visits.
pub fn years_flown_in(
    mut entered: MessageReader<RegionEntered>,
    mut changed: MessageReader<RegionSnapshotChanged>,
) -> Vec<YearsBp> {
    let entered = entered.read().map(|region| region.spec.snapshot);
    let changed = changed.read().map(|change| change.to);
    entered.chain(changed).collect()
}

/// A stop's name in the count: its year where people date things by one, its age before that.
pub fn year_name(age: YearsBp) -> String {
    let year = age.year().chronology();
    if age.0 < 0.5 || age.0 > CULTURAL_STOP_MAX_AGE {
        format_years_bp(age)
    } else if year < 0 {
        format!("{} BCE", -year)
    } else {
        format!("{year} CE")
    }
}

/// The kind of thing that was sighted, whichever chapter of the tally it stands in (owner,
/// 2026-12-31).
pub fn kind_sighted(Sighted(sighting): &Sighted) -> Option<&'static Kind> {
    Some(Find::by_id(&sighting.find)?.kind())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use timefly_core::deep_time::{StopCatalog, bce_age};
    use timefly_core::discoveries::{Chapter, Sighting, kinds};
    use timefly_core::geo::RenderDir;
    use timefly_core::region::grid::RegionSpec;

    use super::*;
    use crate::application::placement::Arrival;
    use crate::globe_flight::opening_globe_flight;

    fn enter(world: &mut World) -> bool {
        world.write_message(RegionEntered {
            spec: RegionSpec::new(RenderDir(bevy::math::DVec3::Y), YearsBp(0.0), 0),
            fallback: false,
        });
        world.run_system_cached(dived).unwrap()
    }

    fn descend_to(world: &mut World, to_what: DescentTo) {
        let over = opening_globe_flight().0.0;
        world.insert_resource(ResumeDescent {
            from: over,
            to: over,
            progress: 0.0,
            hold: 0.5,
            loaded_at: None,
            elapsed_s: 0.0,
            arrival: Arrival::At(default()),
            to_what,
        });
    }

    #[test]
    fn a_dive_is_counted_but_no_hop_or_resumed_flight() {
        let mut world = World::new();
        world.init_resource::<Messages<RegionEntered>>();
        world.init_resource::<Messages<RegionLeft>>();
        descend_to(&mut world, DescentTo::LastFlight);
        assert!(!enter(&mut world), "the game took the player there");
        world.remove_resource::<ResumeDescent>();
        assert!(!enter(&mut world), "a hop");
        world.write_message(RegionLeft);
        assert!(!world.run_system_cached(dived).unwrap(), "over the globe");
        assert!(enter(&mut world));
        assert!(!enter(&mut world), "a hop");

        world.write_message(RegionLeft);
        descend_to(&mut world, DescentTo::OwnPlace);
        assert!(enter(&mut world), "the player asked to go there");
        world.write_message(RegionLeft);
        descend_to(&mut world, DescentTo::SharedView);
        assert!(!enter(&mut world));
    }

    #[test]
    fn years_are_counted_by_the_regions_flown_in() {
        let mut world = World::new();
        world.init_resource::<Messages<RegionEntered>>();
        world.init_resource::<Messages<RegionSnapshotChanged>>();
        let flown_in = |world: &mut World| world.run_system_cached(years_flown_in).unwrap();
        assert!(flown_in(&mut world).is_empty());
        let spec = |age| RegionSpec::new(RenderDir(bevy::math::DVec3::Y), age, 0);
        let (now, then) = (YearsBp(0.0), YearsBp::of_year(1929));
        world.write_message(RegionEntered {
            spec: spec(now),
            fallback: false,
        });
        world.write_message(RegionSnapshotChanged {
            from: now,
            to: then,
            spec: spec(then),
        });
        assert_eq!(flown_in(&mut world), [now, then]);
        assert!(flown_in(&mut world).is_empty());
    }

    #[test]
    fn stops_are_named_by_year_and_deep_time_by_age() {
        assert_eq!(year_name(YearsBp(0.0)), "Present");
        assert_eq!(year_name(YearsBp::of_year(1929)), "1929 CE");
        assert_eq!(year_name(bce_age(2610.0)), "2610 BCE");
        assert_eq!(year_name(YearsBp(6.6e7)), "66 million years ago");
        let stops = StopCatalog::shipped().stops();
        let names: HashSet<String> = stops.iter().map(|stop| year_name(stop.age)).collect();
        assert_eq!(names.len(), stops.len(), "no two stops share a name");
    }

    #[test]
    fn sightings_of_every_chapter_are_counted_under_their_own_ids() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Sighted>()
            .add_message::<RegionEntered>()
            .add_message::<RegionLeft>()
            .add_message::<RegionSnapshotChanged>()
            .add_plugins(UsagePlugin);
        let seen = Chapter::ALL.map(|chapter| {
            let sections = chapter.sections();
            let mut kinds = kinds().iter();
            kinds.find(|kind| sections.contains(&kind.section)).unwrap()
        });
        let unknown = "boat/of-a-later-build";
        for find in seen.iter().map(|kind| &*kind.id).chain([unknown]) {
            app.world_mut().write_message(Sighted(Sighting {
                find: find.into(),
                at: String::new(),
                lat: 0.0,
                lon: 0.0,
                altitude_m: 0.0,
                age: YearsBp(0.0),
                entered: None,
                times: 1,
            }));
        }
        app.update();
        let mut counts = app.world_mut().resource_mut::<Messages<Count>>();
        let counted: Vec<Count> = counts.drain().collect();
        assert_eq!(counted, seen.map(|kind| Count::new(&*kind.id, &*kind.name)));
    }
}
