//! Globe time: the age shown, keyboard snapshot stepping and the `TimeChanged` domain event.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use timefly_core::deep_time::{StopCatalog, YearsBp};

use crate::diagnostics::DiagnosticsContext;
use crate::diagnostics::aspects::{DiagnosticsAppExt, DomainEventLevel};

/// The age the globe shows. Defaults to the present.
#[derive(Resource, Copy, Clone, Debug, PartialEq)]
pub struct GlobeTime {
    years: YearsBp,
}

impl GlobeTime {
    /// The starting age, for the app's start-up and for tests standing in for one. Change the
    /// age with [`GlobeTimeWriter::set`]: it sends the [`TimeChanged`] the session log and the
    /// readers rely on; writing a new `GlobeTime` into the resource sends none.
    pub fn at(years: YearsBp) -> Self {
        Self { years }
    }

    pub fn years(&self) -> YearsBp {
        self.years
    }
}

/// Set the first frame's age before systems run. Runtime changes go through GlobeTimeWriter.
pub(crate) fn set_starting_age(app: &mut App, age: YearsBp) {
    app.insert_resource(GlobeTime::at(age));
}

/// Applies a time change synchronously, together with its domain event.
#[derive(SystemParam)]
pub struct GlobeTimeWriter<'w> {
    time: ResMut<'w, GlobeTime>,
    changes: MessageWriter<'w, TimeChanged>,
}

impl std::ops::Deref for GlobeTimeWriter<'_> {
    type Target = GlobeTime;
    fn deref(&self) -> &GlobeTime {
        &self.time
    }
}

impl GlobeTimeWriter<'_> {
    pub fn set(&mut self, to: YearsBp, cause: TimeChangeCause) {
        let from = self.time.years;
        if to != from {
            self.time.years = to;
            self.changes.write(TimeChanged { from, to, cause });
        }
    }

    /// Ask change-detection readers to redraw the held age after a slider preview.
    pub(crate) fn refresh_display(&mut self) {
        self.time.set_changed();
    }
}

impl Default for GlobeTime {
    fn default() -> Self {
        GlobeTime {
            years: YearsBp(0.0),
        }
    }
}

/// What changed the globe time.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TimeChangeCause {
    Key,
    /// A slider drag: one change per frame.
    Slider,
    /// One discrete slider change: a click on the track or a key on the focused slider.
    SliderClick,
    /// The snapping slider (in a region) released onto a stop.
    SliderSnap,
    Bench,
    Launch,
    Restore,
    Capture,
    /// Snapped to the nearest snapshot on entering a region (M2 design §6.1).
    Snap,
    /// Held during a transition (the slider's change put back), or the held change applied
    /// once the transition ends (M3 design §9).
    Held,
}

/// Domain event: the globe time changed.
#[derive(Message, Copy, Clone, Debug, PartialEq)]
pub struct TimeChanged {
    pub from: YearsBp,
    pub to: YearsBp,
    pub cause: TimeChangeCause,
}

impl DomainEventLevel for TimeChanged {
    /// A key step logs at `info`, as does a slider click or snap. A slider drag sends one per
    /// frame: `debug` (its start and end are the `SliderDragged` domain event, at `info`). The scrub bench's scripted scrub sends one per frame
    /// for 40 s: `trace`, below even the flight recorder (its phases and result log at `info`).
    fn log_level(&self) -> bevy::log::Level {
        match self.cause {
            TimeChangeCause::Key
            | TimeChangeCause::Snap
            | TimeChangeCause::Launch
            | TimeChangeCause::Restore
            | TimeChangeCause::SliderClick
            | TimeChangeCause::SliderSnap => bevy::log::Level::INFO,
            TimeChangeCause::Slider | TimeChangeCause::Held => bevy::log::Level::DEBUG,
            TimeChangeCause::Bench | TimeChangeCause::Capture => bevy::log::Level::TRACE,
        }
    }
}

/// `[` steps to the next older stop, `]` to the next younger one.
pub const OLDER_KEY: KeyCode = KeyCode::BracketLeft;
pub const YOUNGER_KEY: KeyCode = KeyCode::BracketRight;

pub struct TimePlugin;

impl Plugin for TimePlugin {
    #[tracing::instrument(name = "TimePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<GlobeTime>()
            .add_leveled_domain_event::<TimeChanged>()
            .add_systems(Update, step_time_on_keys)
            .add_systems(
                PostUpdate,
                publish_time_context.run_if(resource_changed::<GlobeTime>),
            );
    }
}

/// The age after a key step through the stop catalog, or `None` when the step changes nothing
/// (no key, both keys, or already at the end of the catalog).
pub fn key_step(current: YearsBp, older: bool, younger: bool) -> Option<YearsBp> {
    let catalog = StopCatalog::shipped();
    let next = match (older, younger) {
        (true, false) => catalog.next(current),
        (false, true) => catalog.prev(current),
        _ => return None,
    };
    (next != current).then_some(next)
}

/// The stop nearest `age` in slider position (parent spec §6.2, §11.2), the younger one on a
/// tie: a standard snapshot or a cultural stop (M5 D4).
pub fn nearest_stop(age: YearsBp) -> YearsBp {
    StopCatalog::shipped().nearest(age)
}

/// The stop nearest `age`; renamed [`nearest_stop`] now that cultural stops sit between the
/// snapshots.
#[deprecated(note = "use nearest_stop")]
pub fn nearest_snapshot(age: YearsBp) -> YearsBp {
    nearest_stop(age)
}

fn step_time_on_keys(keys: Option<Res<ButtonInput<KeyCode>>>, mut time: GlobeTimeWriter) {
    let Some(keys) = keys else { return };
    let from = time.years;
    if let Some(to) = key_step(
        from,
        keys.just_pressed(OLDER_KEY),
        keys.just_pressed(YOUNGER_KEY),
    ) {
        time.set(to, TimeChangeCause::Key);
    }
}

fn publish_time_context(time: Res<GlobeTime>, context: Option<ResMut<DiagnosticsContext>>) {
    if let Some(mut context) = context {
        context.game_age_years = Some(time.years.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuous_time_changes_log_below_info() {
        use crate::diagnostics::aspects::DomainEventLevel;
        use bevy::log::Level;
        let change = |cause| TimeChanged {
            from: YearsBp(0.0),
            to: YearsBp(97.0),
            cause,
        };
        // A key press is one step: info.
        assert_eq!(change(TimeChangeCause::Key).log_level(), Level::INFO);
        // A drag changes the time every frame: debug (the slider logs its start and end at
        // info). The scrub bench's scripted scrub (~2,400 frames) would evict the whole flight
        // recorder even at debug: trace (its phases and result block log at info).
        assert_eq!(change(TimeChangeCause::Slider).log_level(), Level::DEBUG);
        assert_eq!(change(TimeChangeCause::Bench).log_level(), Level::TRACE);
    }

    #[test]
    fn nearest_stop_by_slider_position() {
        use timefly_core::deep_time::{STANDARD_SNAPSHOTS, years_to_slider};
        let at = |y: f64| years_to_slider(YearsBp(y));
        // 30 ka lies between 21 ka and 50 ka; 21 ka is nearer on the slider.
        let (to_21, to_50) = (at(30e3) - at(21e3), at(50e3) - at(30e3));
        assert!((to_21 - 0.02198).abs() < 5e-5, "{to_21}");
        assert!((to_50 - 0.03150).abs() < 5e-5, "{to_50}");
        assert_eq!(nearest_stop(YearsBp(30e3)), YearsBp(21e3));
        // 400 ka: nearer 100 ka in years but nearer 1 Ma on the (log) slider.
        assert!(at(1e6) - at(400e3) < at(400e3) - at(100e3));
        assert_eq!(nearest_stop(YearsBp(400e3)), YearsBp(1e6));
        // Snapshots map to themselves; the ends hold.
        for s in STANDARD_SNAPSHOTS {
            assert_eq!(nearest_stop(YearsBp(s)), YearsBp(s));
        }
        assert_eq!(nearest_stop(YearsBp(10.0)), YearsBp(0.0));
        assert_eq!(nearest_stop(YearsBp(600e6)), YearsBp(540e6));
        // Cultural stops: 1555 BCE (3,580 years) snaps to the 1620 BCE stop.
        assert_eq!(nearest_stop(YearsBp(3580.0)), YearsBp(3645.0));
        #[allow(deprecated)]
        let wrapped = nearest_snapshot(YearsBp(3580.0));
        assert_eq!(wrapped, YearsBp(3645.0));
    }

    #[test]
    fn key_step_uses_the_stop_catalog() {
        assert_eq!(key_step(YearsBp(0.0), true, false), Some(YearsBp(35.0)));
        assert_eq!(key_step(YearsBp(150.0), false, true), Some(YearsBp(97.0)));
        assert_eq!(key_step(YearsBp(0.0), false, true), None);
        assert_eq!(key_step(YearsBp(540.0e6), true, false), None);
        assert_eq!(key_step(YearsBp(97.0), true, true), None);
        assert_eq!(key_step(YearsBp(97.0), false, false), None);
        // 1 ka steps to 940 CE, then 850 CE.
        assert_eq!(key_step(YearsBp(1e3), true, false), Some(YearsBp(1086.0)));
        assert_eq!(
            key_step(YearsBp(1086.0), true, false),
            Some(YearsBp(1176.0))
        );
    }

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(TimePlugin);
        app.update();
        app
    }

    /// Presses `key` for one update and returns the `TimeChanged` events of that update.
    fn tap(app: &mut App, key: KeyCode) -> Vec<TimeChanged> {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.release(key);
        input.clear();
        app.world()
            .resource::<Messages<TimeChanged>>()
            .iter_current_update_messages()
            .copied()
            .collect()
    }

    fn years(app: &App) -> f64 {
        app.world().resource::<GlobeTime>().years.0
    }

    #[test]
    fn writes_are_visible_immediately_and_only_changes_emit() {
        let mut app = app();
        let mut cursor = app
            .world()
            .resource::<Messages<TimeChanged>>()
            .get_cursor_current();
        app.world_mut()
            .run_system_cached(|mut time: GlobeTimeWriter| {
                time.set(YearsBp(97.0), TimeChangeCause::Launch);
                assert_eq!(time.years(), YearsBp(97.0));
                time.set(YearsBp(97.0), TimeChangeCause::Restore);
                time.set(YearsBp(500.0), TimeChangeCause::Capture);
            })
            .unwrap();
        assert_eq!(years(&app), 500.0);
        assert_eq!(
            cursor
                .read(app.world().resource::<Messages<TimeChanged>>())
                .copied()
                .collect::<Vec<_>>(),
            [
                TimeChanged {
                    from: YearsBp(0.0),
                    to: YearsBp(97.0),
                    cause: TimeChangeCause::Launch
                },
                TimeChanged {
                    from: YearsBp(97.0),
                    to: YearsBp(500.0),
                    cause: TimeChangeCause::Capture
                },
            ]
        );
    }

    #[test]
    fn keys_step_globe_time() {
        let mut app = app();
        assert_eq!(years(&app), 0.0);

        let events = tap(&mut app, OLDER_KEY);
        assert_eq!(years(&app), 35.0);
        assert_eq!(
            events,
            vec![TimeChanged {
                from: YearsBp(0.0),
                to: YearsBp(35.0),
                cause: TimeChangeCause::Key,
            }]
        );

        tap(&mut app, OLDER_KEY);
        assert_eq!(years(&app), 76.0);

        let events = tap(&mut app, YOUNGER_KEY);
        assert_eq!(years(&app), 35.0);
        assert_eq!(events[0].from, YearsBp(76.0));

        tap(&mut app, YOUNGER_KEY);
        assert_eq!(years(&app), 0.0);
        // At the present, `]` changes nothing and emits nothing.
        assert!(tap(&mut app, YOUNGER_KEY).is_empty());
        assert_eq!(years(&app), 0.0);
    }

    #[test]
    fn time_is_published_to_diagnostics() {
        let mut app = app();
        app.init_resource::<DiagnosticsContext>();
        tap(&mut app, OLDER_KEY);
        assert_eq!(
            app.world().resource::<DiagnosticsContext>().game_age_years,
            Some(35.0)
        );
    }
}
