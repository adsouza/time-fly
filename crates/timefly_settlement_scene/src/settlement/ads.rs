//! Prints the year's sheet of advertisements ([`ads`]) for the subway and Times Square
//! ([`AdSheet`]): each in its firm's own colours, with a little picture and what it says.

pub(super) mod billboards;
pub(super) mod pictures;

use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::prelude::*;
use bevy::tasks::{AsyncComputeTaskPool, Task, block_on, poll_once};
use timefly_core::deep_time::CalendarYear;
use timefly_wording::ads::{self, Ad, CELL, City, SHEET};
use timefly_wording::shopfronts::{SHOP_ATLAS_H, SHOP_ATLAS_W};

use super::shop_signs::{SignRenderer, put_px};
use super::street_signs::with_smaller_copies;
use crate::scene::AdSheet;

// The shop signs' pixels are put down in rows this wide.
const _: () = assert!(SHEET[0] == SHOP_ATLAS_W && SHEET[1] <= SHOP_ATLAS_H);

/// The letters' heights (texels), from the largest tried.
const NAMES: &[f32] = &[76.0, 68.0, 60.0, 54.0, 48.0, 42.0, 37.0, 33.0, 29.0];
const LINES: &[f32] = &[40.0, 36.0, 32.0, 29.0, 26.0, 23.0, 21.0];
/// The rim (texels) that nothing is printed on.
const PAD: u32 = 18;
/// The height of the strip under an ad that has its line, and the side of one dot of its picture.
const STRIP: u32 = 84;
const DOT: u32 = 8;

type Rgb = [u8; 3];

fn mix(a: Rgb, b: Rgb, by: f32) -> Rgb {
    [0, 1, 2].map(|i| (f32::from(a[i]) * (1.0 - by) + f32::from(b[i]) * by).round() as u8)
}

/// What is behind an ad's name: one of four patterns, faint enough to read it on.
fn backdrop(style: usize, [x, y]: [u32; 2], [ground, ink]: [Rgb; 2]) -> Rgb {
    const FAINT: f32 = 0.13;
    let middle = (PAD + DOT * pictures::DOTS / 2) as f32;
    let (dx, dy) = (x as f32 - middle, y as f32 - middle);
    let marked = match style % 4 {
        // Rays from the picture.
        0 => (dy.atan2(dx) / std::f32::consts::TAU * 24.0).rem_euclid(2.0) < 1.0,
        // Rings round it.
        1 => (dx.hypot(dy) / 34.0).rem_euclid(2.0) < 1.0,
        // Slanting stripes.
        2 => (x + y) / 26 % 2 == 0,
        // A frame.
        _ => {
            let edge = x.min(y).min(CELL[0] - 1 - x);
            (7..11).contains(&edge)
        }
    };
    mix(ground, ink, if marked { FAINT } else { 0.0 })
}

fn print(renderer: &mut SignRenderer, texels: &mut [u8], (ad, city): (&Ad, City), place: usize) {
    let [ox, oy] = ads::origin(place);
    let [w, h] = CELL;
    let [ground, ink] = ad.colours();
    let top = h - STRIP;
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let colour = if y < top {
            backdrop(ad.line.len(), [x, y], [ground, ink])
        } else {
            ink
        };
        put_px(texels, ox + x, oy + y, colour);
    }
    let rows = pictures::dots(ad.picture);
    let side = DOT * pictures::DOTS;
    let down = (top - side) / 2;
    for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
        let bit = pictures::DOTS - 1 - x / DOT;
        if rows[(y / DOT) as usize] >> bit & 1 == 1 {
            put_px(texels, ox + PAD + x, oy + down + y, ink);
        }
    }
    let mut write = |text: &str, [x, y]: [u32; 2], room: [u32; 2], sizes: &[f32], colour: Rgb| {
        let avail = room.map(|n| n as f32);
        let layout = renderer.fit_words(text, ads::language(city), (avail[0], avail[1]), sizes);
        let lower = (avail[1] - layout.height()).max(0.0) / 2.0;
        let at = ((ox + x) as f32, (oy + y) as f32 + lower);
        let clip = [ox + x, oy + y, ox + x + room[0], oy + y + room[1]].map(|n| n as i32);
        let clip = (clip[0], clip[1], clip[2], clip[3]);
        renderer.blit_layout(texels, &layout, at, clip, colour);
    };
    let left = PAD + side + PAD;
    let name = [w - left - PAD, top - 2 * PAD];
    let [firm, says] = ad.words(city);
    write(firm, [left, PAD], name, NAMES, ink);
    let line = [w - 2 * PAD, STRIP - 12];
    write(says, [PAD, top + 6], line, LINES, ground);
}

/// The ads of `year` in `city`, as sRGB texels.
fn sheet(year: CalendarYear, city: City) -> Vec<u8> {
    let mut texels = vec![255; (SHEET[0] * SHEET[1] * 4) as usize];
    let mut renderer = SignRenderer::new(ads::language(city));
    let ads = ads::sheet(year, city);
    for (place, ad) in ads.into_iter().enumerate() {
        print(&mut renderer, &mut texels, (ad, city), place);
    }
    texels
}

/// Which sheet is up, and the next one on its way.
#[derive(Default)]
pub(super) struct Printing {
    up: Option<(CalendarYear, City)>,
    next: Option<((CalendarYear, City), Task<Image>)>,
}

/// Prints the sheet that is asked for, and takes it down once none is.
pub(super) fn print_sheet(
    sheets: Option<ResMut<AdSheet>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut printing: Local<Printing>,
) {
    let Some(mut sheets) = sheets else {
        return;
    };
    let wanted = sheets.wanted();
    let Printing { up, next } = &mut *printing;
    if next
        .as_ref()
        .is_some_and(|(sheet, _)| Some(*sheet) != wanted)
    {
        *next = None;
    }
    if *up == wanted {
        return;
    }
    let texture = match (wanted, next.as_mut()) {
        (None, _) => None,
        (Some((year, city)), None) => {
            let task = async move {
                let mut image = with_smaller_copies(sheet(year, city), SHEET);
                // The billboards go round and round it.
                if let ImageSampler::Descriptor(sampler) = &mut image.sampler {
                    sampler.address_mode_u = ImageAddressMode::Repeat;
                    sampler.address_mode_v = ImageAddressMode::Repeat;
                }
                image
            };
            *next = Some(((year, city), AsyncComputeTaskPool::get().spawn(task)));
            return;
        }
        (Some(_), Some((_, task))) => {
            let Some(image) = block_on(poll_once(task)) else {
                return;
            };
            Some(images.add(image))
        }
    };
    *next = None;
    *up = wanted;
    let material = sheets.bypass_change_detection().material(&mut materials);
    if let Some(mut material) = materials.get_mut(&material) {
        material.base_color_texture = texture;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use parley::PositionedLayoutItem;
    use timefly_wording::ads::ADS;

    #[test]
    fn every_ad_fits_and_can_be_written() {
        let cities = City::ALL;
        let mut renderers = cities.map(|city| SignRenderer::new(ads::language(city)));
        let side = DOT * pictures::DOTS;
        let name = [CELL[0] - side - 3 * PAD, CELL[1] - STRIP - 2 * PAD];
        let line = [CELL[0] - 2 * PAD, STRIP - 12];
        for (ad, k) in ADS
            .iter()
            .flat_map(|ad| (0..cities.len()).map(move |k| (ad, k)))
        {
            let (renderer, city) = (&mut renderers[k], cities[k]);
            let [firm, says] = ad.words(city);
            for (text, room, sizes) in [(firm, name, NAMES), (says, line, LINES)] {
                let avail = room.map(|n| n as f32);
                let layout =
                    renderer.fit_words(text, ads::language(city), (avail[0], avail[1]), sizes);
                assert!(layout.width() <= avail[0], "{text}");
                assert!(layout.height() <= avail[1], "{text}: {}", layout.height());
                for line in layout.lines() {
                    for item in line.items() {
                        let PositionedLayoutItem::GlyphRun(run) = item else {
                            continue;
                        };
                        let boxes = run.positioned_glyphs().filter(|g| g.id == 0).count();
                        assert_eq!(boxes, 0, "{text} has no glyph");
                    }
                }
            }
        }
    }

    #[test]
    fn a_korean_word_stays_on_one_line() {
        let mut renderer = SignRenderer::new(ads::language(City::Seoul));
        let side = DOT * pictures::DOTS;
        let name = [CELL[0] - side - 3 * PAD, CELL[1] - STRIP - 2 * PAD];
        let line = [CELL[0] - 2 * PAD, STRIP - 12];
        for ad in &ADS {
            let [firm, says] = ad.words(City::Seoul);
            for (text, room, sizes) in [(firm, name, NAMES), (says, line, LINES)] {
                let avail = (room[0] as f32, room[1] as f32);
                let layout = renderer.fit_words(text, ads::language(City::Seoul), avail, sizes);
                for line in layout.lines() {
                    let end = line.text_range().end;
                    let whole = end == text.len() || text[..end].ends_with(char::is_whitespace);
                    assert!(whole, "{text} breaks after {}", &text[..end]);
                }
            }
        }
    }

    #[test]
    fn a_name_stands_out_from_its_ground() {
        for ad in &ADS {
            let light = |c: Rgb| c.iter().map(|&v| i32::from(v)).sum::<i32>();
            let [ground, ink] = ad.colours();
            assert!((light(ground) - light(ink)).abs() > 150, "{}", ad.name());
        }
    }

    #[test]
    fn the_sheet_is_printed_when_it_is_asked_for_and_taken_down_after() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<StandardMaterial>()
            .init_resource::<AdSheet>()
            .add_systems(Update, print_sheet);
        let printed = |app: &mut App| {
            app.world_mut()
                .resource_scope(|world, mut sheet: Mut<AdSheet>| {
                    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                    let material = sheet.material(&mut materials);
                    materials
                        .get(&material)
                        .is_some_and(|m| m.base_color_texture.is_some())
                })
        };
        app.update();
        assert!(!printed(&mut app));
        app.world_mut()
            .resource_mut::<AdSheet>()
            .ask(CalendarYear(1929), City::NewYork);
        let start = std::time::Instant::now();
        while !printed(&mut app) {
            assert!(start.elapsed().as_secs() < 60);
            app.update();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        app.world_mut().resource_mut::<AdSheet>().put_away();
        app.update();
        assert!(!printed(&mut app));
    }

    /// Writes the sheets for a look: `TIMEFLY_SIGN_SHEETS=<folder>`.
    #[test]
    #[ignore = "writes a picture for a person to look at"]
    fn write_ad_sheets() {
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        let [w, h] = SHEET;
        let years = [1929, 1950, 1991, 2026].map(|year| (year, City::NewYork));
        let beijings = [1991, 2026].map(|year| (year, City::Beijing));
        let paris = [1900, 1974, 2026].map(|year| (year, City::Paris));
        let seoul = [1974, 1991, 2026].map(|year| (year, City::Seoul));
        let away = beijings.into_iter().chain(paris).chain(seoul);
        for (year, city) in years.into_iter().chain(away) {
            let head = format!(
                "P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
            );
            let mut bytes = head.into_bytes();
            bytes.extend(sheet(CalendarYear(year), city));
            std::fs::write(format!("{folder}/ads-{city:?}-{year}.pam"), bytes).expect("written");
        }
    }
}
