//! Says why the nymph stops, or the fly doesn't dive, where nothing drawn shows it ([`Barred`]), or
//! the player takes it for the end of the world or a fault. The note is the bug shot's toast.

use bevy::prelude::*;

use super::bug_shot::ShotToast;
use crate::application::dive::{Barred, DiveState};

/// The way has been barred this long (s) before the note shows: brushing past says nothing.
const TELL_AFTER_S: f32 = 0.4;
/// The way has been free this long (s) before the same note shows again.
const FORGET_AFTER_S: f32 = 2.0;

/// What the note says; nothing at a shore, where the nymph comes up by itself.
pub(super) const fn note(barred: Barred) -> Option<&'static str> {
    match barred {
        Barred::Shore => None,
        Barred::Shallow => Some("Too shallow to dive here"),
        Barred::Ebb => Some("Too shallow to dive here when the waves draw back"),
        Barred::Fall => Some("The water level changes here: surface to go on"),
        Barred::Ice => Some("Sea ice ahead: surface to go on"),
    }
}

pub(super) struct SwimNotePlugin;

impl Plugin for SwimNotePlugin {
    #[tracing::instrument(name = "SwimNotePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, tell.run_if(resource_exists::<DiveState>));
    }
}

/// What bars the nymph, for how long, and whether the player has been told.
#[derive(Clone, Copy, Debug, Default)]
struct Telling {
    barred: Option<Barred>,
    held_s: f32,
    free_s: f32,
    told: bool,
}

impl Telling {
    /// A frame of `dt_s` later: what to say now.
    fn step(&mut self, barred: Option<Barred>, dt_s: f32) -> Option<Barred> {
        let Some(now) = barred else {
            self.held_s = 0.0;
            self.free_s += dt_s;
            if self.free_s >= FORGET_AFTER_S {
                *self = Telling::default();
            }
            return None;
        };
        if self.barred != barred {
            *self = Telling {
                barred,
                ..Telling::default()
            };
        }
        self.free_s = 0.0;
        self.held_s += dt_s;
        if self.told || self.held_s < TELL_AFTER_S {
            return None;
        }
        self.told = true;
        Some(now)
    }
}

fn tell(
    dive: Res<DiveState>,
    time: Res<Time<Real>>,
    mut telling: Local<Telling>,
    mut toast: ResMut<ShotToast>,
) {
    if let Some(text) = telling.step(dive.barred, time.delta_secs()).and_then(note) {
        toast.show(text.to_owned(), time.elapsed_secs_f64());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is said over `seconds` of `barred`, at 60 frames a second.
    fn said(telling: &mut Telling, barred: Option<Barred>, seconds: f32) -> Vec<Barred> {
        (0..(seconds * 60.0) as u32)
            .filter_map(|_| telling.step(barred, 1.0 / 60.0))
            .collect()
    }

    #[test]
    fn the_note_shows_once_for_each_time_the_nymph_is_stopped() {
        let mut t = Telling::default();
        let fall = Some(Barred::Fall);
        assert_eq!(said(&mut t, fall, 0.2), [], "brushed past");
        assert_eq!(said(&mut t, None, 0.1), []);
        assert_eq!(said(&mut t, fall, 10.0), [Barred::Fall]);
        assert_eq!(said(&mut t, None, 0.5), []);
        assert_eq!(said(&mut t, fall, 5.0), [], "still the same fall");
        assert_eq!(said(&mut t, Some(Barred::Ice), 5.0), [Barred::Ice]);
        assert_eq!(said(&mut t, None, 3.0), []);
        assert_eq!(said(&mut t, fall, 5.0), [Barred::Fall], "back again");
    }
}
