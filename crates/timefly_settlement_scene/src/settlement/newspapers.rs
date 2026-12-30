//! Prints the newspapers' names and headlines ([`timefly_core::settlement::city::newspapers`]): a
//! sheet for each press whose papers are in someone's hands, laid on their pages ([`NewsPage`]).

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::settlement::city::newspapers::{NAME_BAND, SHEET, name_cell, text};
use timefly_core::settlement::city::shopfronts::{SHOP_ATLAS_H, SHOP_ATLAS_W};
use timefly_core::settlement::city::street_signs::StreetVoice;
use timefly_geom::newspaper;
use timefly_shell::people::PersonMaterial;

use super::shop_signs::{SignRenderer, put_px};
use super::street_signs::with_smaller_copies;
use crate::scene::NewsPage;

// The shop signs' pixels are put down in rows this wide.
const _: () = assert!(SHEET.size()[0] == SHOP_ATLAS_W && SHEET.size()[1] <= SHOP_ATLAS_H);

/// The letters' heights (texels), from the largest tried.
const HEADLINES: &[f32] = &[
    76.0, 70.0, 64.0, 59.0, 54.0, 50.0, 46.0, 42.0, 38.0, 35.0, 32.0,
];
const NAMES: &[f32] = &[76.0, 70.0, 64.0, 58.0, 53.0, 48.0, 44.0, 40.0, 36.0];
/// The room (texels) between a cell's edges and its words, and the breadth of the rule under a
/// paper's name.
const PAD: [u32; 2] = [8, 6];
const RULE: u32 = 4;
/// How far apart lines in Arabic letters are, in their heights.
const LEADING: f32 = 1.4;

/// Where the words of a cell go in it, and the sizes to try.
fn room(cell: u8) -> ([u32; 2], [u32; 2], &'static [f32]) {
    let [w, h] = SHEET.cell;
    if cell < name_cell(false) {
        return (PAD, [w - 2 * PAD[0], h - 2 * PAD[1]], HEADLINES);
    }
    let [top, foot] = NAME_BAND.map(|share| (h as f32 * share) as u32);
    let high = foot - top - RULE - PAD[1];
    ([PAD[0], top], [w - 2 * PAD[0], high], NAMES)
}

/// `voice`'s sheet, as sRGB texels: white, for the paper lends it its colour.
fn sheet(voice: StreetVoice) -> Vec<u8> {
    let [w, h] = SHEET.size();
    let mut texels = vec![255; (w * h * 4) as usize];
    let script = voice.script();
    let mut renderer = SignRenderer::new(script).leaded(LEADING);
    for cell in 0..SHEET.cells() as u8 {
        let origin = SHEET.origin(cell);
        let (at, room, sizes) = room(cell);
        let [x, y] = [0, 1].map(|k| origin[k] + at[k]);
        let avail = room.map(|n| n as f32);
        let layout = renderer.fit_words(text(voice, cell), script, (avail[0], avail[1]), sizes);
        let lower = ((avail[1] - layout.height()) * 0.5).max(0.0);
        // The dots under a last line may reach into the edge.
        let end = [0, 1].map(|k| (origin[k] + SHEET.cell[k]) as i32);
        let clip = (origin[0] as i32, origin[1] as i32, end[0], end[1]);
        let start = (x as f32, y as f32 + lower);
        renderer.blit_layout(&mut texels, &layout, start, clip, newspaper::INK);
        if cell >= name_cell(false) {
            for (dx, dy) in (0..RULE).flat_map(|dy| (0..room[0]).map(move |dx| (dx, dy))) {
                put_px(&mut texels, x + dx, y + room[1] + dy, newspaper::INK);
            }
        }
    }
    texels
}

enum Printed {
    Yet(Task<Image>),
    Done(Handle<Image>),
}

/// The sheets of the presses whose papers were last in anyone's hands.
#[derive(Default)]
pub(super) struct Sheets(BTreeMap<StreetVoice, Printed>);

impl Sheets {
    /// Asks for `voice`'s sheet; those that nobody holds any more make way for it.
    fn sheet(
        &mut self,
        voice: StreetVoice,
        held: &[StreetVoice],
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        if !self.0.contains_key(&voice) {
            self.0.retain(|other, _| held.contains(other));
            let print = async move { with_smaller_copies(sheet(voice), SHEET.size()) };
            let task = AsyncComputeTaskPool::get().spawn(print);
            self.0.insert(voice, Printed::Yet(task));
        }
        let printed = self.0.get_mut(&voice)?;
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
pub(super) fn print(
    pages: Query<(&NewsPage, Paint<PersonMaterial>, Paint<StandardMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut people: ResMut<Assets<PersonMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut sheets: Local<Sheets>,
) {
    let mut held: Vec<StreetVoice> = pages.iter().map(|page| page.0.0).collect();
    held.sort_unstable();
    held.dedup();
    for &voice in &held {
        let Some(sheet) = sheets.sheet(voice, &held, &mut images) else {
            continue;
        };
        let sheet = Some(sheet);
        for (_, person, other) in pages.iter().filter(|page| page.0.0 == voice) {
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
    use parley::PositionedLayoutItem;

    /// A few presses at a time, so the tests share the work.
    fn check(part: usize) {
        for voice in StreetVoice::all().skip(part).step_by(4) {
            let script = voice.script();
            let mut renderer = SignRenderer::new(script).leaded(LEADING);
            for cell in 0..SHEET.cells() as u8 {
                let (_, room, sizes) = room(cell);
                let avail = room.map(|n| n as f32);
                let words = text(voice, cell);
                let layout = renderer.fit_words(words, script, (avail[0], avail[1]), sizes);
                let fits = layout.width() <= avail[0] && layout.height() <= avail[1];
                assert!(fits, "{voice:?} {words:?} is too long");
                for item in layout.lines().flat_map(|line| line.items()) {
                    let PositionedLayoutItem::GlyphRun(run) = item else {
                        continue;
                    };
                    let boxes = run.positioned_glyphs().filter(|g| g.id == 0).count();
                    assert_eq!(boxes, 0, "{voice:?} {words:?} has no glyph");
                }
            }
        }
    }

    #[test]
    fn every_headline_fits_its_page_1() {
        check(0);
    }

    #[test]
    fn every_headline_fits_its_page_2() {
        check(1);
    }

    #[test]
    fn every_headline_fits_its_page_3() {
        check(2);
    }

    #[test]
    fn every_headline_fits_its_page_4() {
        check(3);
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PersonMaterial>()
            .add_systems(Update, print);
        app
    }

    fn hold(app: &mut App, voice: StreetVoice) -> (Entity, Handle<StandardMaterial>) {
        let mut plain = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
        let paint = plain.add(StandardMaterial::default());
        let page = (NewsPage(voice), MeshMaterial3d(paint.clone()));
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
    fn papers_of_a_press_share_its_sheet_until_another_is_read() {
        let mut app = app();
        let (first, paint) = hold(&mut app, StreetVoice::Swahili);
        let sheet = printed(&mut app, &paint);
        // Laid down, and another of the same press taken up.
        app.world_mut().despawn(first);
        app.update();
        let (second, paint) = hold(&mut app, StreetVoice::Swahili);
        assert_eq!(printed(&mut app, &paint), sheet);
        // Another press's takes its place.
        app.world_mut().despawn(second);
        let (_, other) = hold(&mut app, StreetVoice::Finnish);
        assert_ne!(printed(&mut app, &other), sheet);
        let (_, again) = hold(&mut app, StreetVoice::Swahili);
        assert_ne!(printed(&mut app, &again), sheet);
    }

    /// Writes the sheets for a look: `TIMEFLY_SIGN_SHEETS=<folder>`.
    #[test]
    #[ignore = "writes pictures for a person to look at"]
    fn write_news_sheets() {
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        let [w, h] = SHEET.size();
        for voice in StreetVoice::all() {
            let head = format!(
                "P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
            );
            let mut bytes = head.into_bytes();
            bytes.extend(sheet(voice));
            std::fs::write(format!("{folder}/news-{voice:?}.pam"), bytes).expect("written");
        }
    }
}
