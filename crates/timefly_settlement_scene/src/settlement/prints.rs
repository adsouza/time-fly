//! Prints what people hold to read and bookshops lay out, a sheet for each newspaper press and
//! each shelf of books in sight ([`Print`]), and lays it on their pages ([`PrintedPage`]).

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::settlement::city::books::Print;
use timefly_core::settlement::city::{books, newspapers as papers};
use timefly_materials::settlement::ShopWindowMaterial;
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

/// The paints that pages are drawn with: those in people's hands at home, those in a train, and
/// those behind a shop's window.
type Paints<'a> = (
    Option<&'a MeshMaterial3d<PersonMaterial>>,
    Option<&'a MeshMaterial3d<StandardMaterial>>,
    Option<&'a MeshMaterial3d<ShopWindowMaterial>>,
);

/// Lays `sheet` on what is painted with `paint`, whose texture `on` finds.
fn lay_on<M: Material>(
    paint: Option<&MeshMaterial3d<M>>,
    paints: &mut Assets<M>,
    sheet: &Handle<Image>,
    on: fn(&mut M) -> &mut StandardMaterial,
    of: fn(&M) -> &StandardMaterial,
) {
    if let Some(id) = paint
        && (paints.get(id)).is_some_and(|m| of(m).base_color_texture.as_ref() != Some(sheet))
        && let Some(mut paint) = paints.get_mut(id)
    {
        on(&mut paint).base_color_texture = Some(sheet.clone());
    }
}

/// Lays every page's sheet on it once it is printed.
pub(super) fn lay(
    pages: Query<(&PrintedPage, Paints)>,
    mut images: ResMut<Assets<Image>>,
    mut people: ResMut<Assets<PersonMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut windows: ResMut<Assets<ShopWindowMaterial>>,
    mut sheets: Local<Sheets>,
) {
    let mut held: Vec<Print> = pages.iter().map(|page| page.0.0).collect();
    held.sort_unstable();
    held.dedup();
    for &print in &held {
        let Some(sheet) = sheets.sheet(print, &held, &mut images) else {
            continue;
        };
        for (_, (person, other, window)) in pages.iter().filter(|page| page.0.0 == print) {
            lay_on(person, &mut people, &sheet, |m| &mut m.base, |m| &m.base);
            lay_on(other, &mut plain, &sheet, |m| m, |m| m);
            lay_on(window, &mut windows, &sheet, |m| &mut m.base, |m| &m.base);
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
            .init_asset::<ShopWindowMaterial>()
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
    /// What lies behind a shop's window has its sheet too.
    #[test]
    fn books_in_a_shop_have_their_covers() {
        let mut app = app();
        let (_, held) = hold(&mut app, COVERS);
        let mut windows = (app.world_mut()).resource_mut::<Assets<ShopWindowMaterial>>();
        let paint = windows.add(ShopWindowMaterial {
            base: StandardMaterial::default(),
            extension: Default::default(),
        });
        let page = (PrintedPage(COVERS), MeshMaterial3d(paint.clone()));
        app.world_mut().spawn(page);
        let sheet = printed(&mut app, &held);
        let windows = app.world().resource::<Assets<ShopWindowMaterial>>();
        let shown = windows.get(&paint).unwrap();
        assert_eq!(shown.base.base_color_texture, Some(sheet));
    }
}
