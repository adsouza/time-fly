//! The sheet of advertisements that the subway and Times Square share
//! ([`timefly_wording::ads`]). Whatever hangs any asks for a year's; the
//! settlements, which letter signs, print it.

use bevy::prelude::*;
use timefly_core::deep_time::CalendarYear;
use timefly_wording::ads::City;

#[derive(Resource, Default)]
pub struct AdSheet {
    wanted: Option<(CalendarYear, City)>,
    material: Option<Handle<StandardMaterial>>,
}

impl AdSheet {
    /// The year and the city whose ads are to be seen; `None` while none are.
    pub fn wanted(&self) -> Option<(CalendarYear, City)> {
        self.wanted
    }

    pub fn ask(&mut self, year: CalendarYear, city: City) {
        self.wanted = Some((year, city));
    }

    /// Says that no ads are to be seen any more: the region they hang in is left.
    pub fn put_away(&mut self) {
        self.wanted = None;
    }

    /// What every ad is drawn in, as bright as it is printed: plain boards until the sheet is.
    pub fn material(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        let blank = || {
            materials.add(StandardMaterial {
                unlit: true,
                ..default()
            })
        };
        self.material.get_or_insert_with(blank).clone()
    }
}
