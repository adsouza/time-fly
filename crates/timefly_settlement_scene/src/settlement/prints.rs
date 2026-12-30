//! Prints what people hold to read, a sheet for each newspaper press and each shelf of books in
//! someone's hands ([`Print`]), and lays it on their pages ([`PrintedPage`]).

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::settlement::city::books::Print;
use timefly_core::settlement::city::{books, newspapers as papers};
use timefly_shell::people::PersonMaterial;

use super::street_signs::with_smaller_copies;
use super::{covers, newspapers};
use crate::scene::PrintedPage;

/// The sheet of `print` as sRGB texels, and its size.
fn lettered(print: Print) -> (Vec<u8>, [u32; 2]) {
    match print {
        Print::News(voice) => (newspapers::sheet(voice), papers::SHEET.size()),
        Print::Covers(voice, binding) => (covers::sheet(voice, binding), books::SHEET.size()),
    }
}

enum Printed {
    Yet(Task<Image>),
    Done(Handle<Image>),
}

/// The sheets of what was last in anyone's hands.
#[derive(Default)]
pub(super) struct Sheets(BTreeMap<Print, Printed>);

impl Sheets {
    /// Asks for the sheet of `print`; those that nobody holds any more make way for it.
    fn sheet(
        &mut self,
        print: Print,
        held: &[Print],
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        if !self.0.contains_key(&print) {
            self.0.retain(|other, _| held.contains(other));
            let work = async move {
                let (texels, size) = lettered(print);
                with_smaller_copies(texels, size)
            };
            let task = AsyncComputeTaskPool::get().spawn(work);
            self.0.insert(print, Printed::Yet(task));
        }
        let printed = self.0.get_mut(&print)?;
        if let Printed::Yet(task) = printed {
            *printed = Printed::Done(images.add(block_on(poll_once(task))?));
        }
        match printed {
            Printed::Done(image) => Some(image.clone()),
            Printed::Yet(_) => None,
        }
    }
}

type Paint<'a, M> = Option<&'a MeshMaterial3d<M>>;

/// Lays every page's sheet on it once it is printed.
pub(super) fn lay(
    pages: Query<(&PrintedPage, Paint<PersonMaterial>, Paint<StandardMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut people: ResMut<Assets<PersonMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut sheets: Local<Sheets>,
) {
    let mut held: Vec<Print> = pages.iter().map(|page| page.0.0).collect();
    held.sort_unstable();
    held.dedup();
    for &print in &held {
        let Some(sheet) = sheets.sheet(print, &held, &mut images) else {
            continue;
        };
        let sheet = Some(sheet);
        for (_, person, other) in pages.iter().filter(|page| page.0.0 == print) {
            if let Some(id) = person
                && (people.get(id)).is_some_and(|m| m.base.base_color_texture != sheet)
                && let Some(mut paint) = people.get_mut(id)
            {
                paint.base.base_color_texture.clone_from(&sheet);
            }
            if let Some(id) = other
                && (plain.get(id)).is_some_and(|m| m.base_color_texture != sheet)
                && let Some(mut paint) = plain.get_mut(id)
            {
                paint.base_color_texture.clone_from(&sheet);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::books::Binding;
    use timefly_core::settlement::city::street_signs::StreetVoice;

    const NEWS: Print = Print::News(StreetVoice::Swahili);
    const COVERS: Print = Print::Covers(StreetVoice::Swahili, Binding::Cloth);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PersonMaterial>()
            .add_systems(Update, lay);
        app
    }

    fn hold(app: &mut App, print: Print) -> (Entity, Handle<StandardMaterial>) {
        let mut plain = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let paint = plain.add(StandardMaterial::default());
        let page = (PrintedPage(print), MeshMaterial3d(paint.clone()));
        (app.world_mut().spawn(page).id(), paint)
    }

    /// The sheet on a page, once it is there.
    fn printed(app: &mut App, paint: &Handle<StandardMaterial>) -> Handle<Image> {
        let start = std::time::Instant::now();
        loop {
            app.update();
            let plain = app.world().resource::<Assets<StandardMaterial>>();
            if let Some(sheet) = plain.get(paint).and_then(|m| m.base_color_texture.clone()) {
                return sheet;
            }
            assert!(start.elapsed().as_secs() < 60);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn papers_of_a_press_share_its_sheet_until_something_else_is_read() {
        let mut app = app();
        let (first, paint) = hold(&mut app, NEWS);
        let sheet = printed(&mut app, &paint);
        // Laid down, and another of the same press taken up.
        app.world_mut().despawn(first);
        app.update();
        let (second, paint) = hold(&mut app, NEWS);
        assert_eq!(printed(&mut app, &paint), sheet);
        // A book takes its place.
        app.world_mut().despawn(second);
        let (_, other) = hold(&mut app, COVERS);
        assert_ne!(printed(&mut app, &other), sheet);
        let (_, again) = hold(&mut app, NEWS);
        assert_ne!(printed(&mut app, &again), sheet);
    }
}
