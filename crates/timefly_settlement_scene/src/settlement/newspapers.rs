//! Letters the newspapers' names and headlines ([`timefly_core::settlement::city::newspapers`]): a
//! sheet for each press.

use timefly_core::settlement::city::newspapers::{NAME_BAND, SHEET, name_cell, text};
use timefly_core::settlement::city::shopfronts::{SHOP_ATLAS_H, SHOP_ATLAS_W};
use timefly_core::settlement::city::street_signs::StreetVoice;
use timefly_geom::newspaper;

use super::shop_signs::{SignRenderer, put_px};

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
pub(super) fn sheet(voice: StreetVoice) -> Vec<u8> {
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
