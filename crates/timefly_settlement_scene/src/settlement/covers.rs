//! Prints the covers of the books people hold ([`timefly_core::settlement::city::books`]): a sheet
//! of a shelf's titles in one binding, each with its picture.

mod drawings;
mod paint;

use timefly_core::settlement::city::books::{Binding, SHEET, Title, board, book};
use timefly_core::settlement::city::shopfronts::{SHOP_ATLAS_H, SHOP_ATLAS_W};
use timefly_core::settlement::city::street_signs::StreetVoice;

use super::shop_signs::SignRenderer;
use paint::{CREAM, GILT, NIGHT, Page, Rgb, bright, mix};

// The shop signs' pixels are put down in rows this wide.
const _: () = assert!(SHEET.size()[0] == SHOP_ATLAS_W && SHEET.size()[1] <= SHOP_ATLAS_H);

/// The letters' heights (texels), from the largest tried.
const TITLES: &[f32] = &[56.0, 50.0, 45.0, 41.0, 37.0, 33.0, 30.0, 27.0, 24.0, 21.0];
const AUTHORS: &[f32] = &[24.0, 22.0, 20.0, 18.0, 16.0, 14.0];
/// How far apart lines in Arabic letters are, in their heights.
const LEADING: f32 = 1.4;
/// Where the title and the author go (texels): the upper left corner, and the size.
const TITLE: [[u32; 2]; 2] = [[22, 26], [212, 116]];
const AUTHOR: [[u32; 2]; 2] = [[26, 322], [204, 38]];
/// The middle of the picture, and how far it reaches.
const PICTURE: [[f32; 2]; 2] = [[128.0, 232.0], [80.0, 80.0]];

/// How far `[x, y]` is in from the nearest edge of the cover.
fn inwards([x, y]: [f32; 2]) -> f32 {
    let [w, h] = SHEET.cell.map(|n| n as f32);
    x.min(y).min(w - x).min(h - y)
}

/// From the picture's middle.
fn from_picture([x, y]: [f32; 2]) -> [f32; 2] {
    [x - PICTURE[0][0], y - PICTURE[0][1]]
}

/// Whether one of 24 rays from the picture's middle goes there.
fn rayed(at: [f32; 2]) -> bool {
    let [x, y] = from_picture(at);
    (y.atan2(x) / std::f32::consts::TAU * 24.0).rem_euclid(2.0) < 1.0
}

/// 1 inside a ring round the picture's middle, 0 out of it.
fn disc(at: [f32; 2], r: f32) -> f32 {
    let [x, y] = from_picture(at);
    (r + 0.5 - x.hypot(y)).clamp(0.0, 1.0)
}

/// 1 on a line round the cover this far in from its edge.
fn frame(at: [f32; 2], far: f32, half: f32) -> f32 {
    (half + 0.5 - (inwards(at) - far).abs()).clamp(0.0, 1.0)
}

/// The boards and all that decorates them under the picture; returns the letters' colours, the
/// title's first.
fn bind(page: &mut Page, look: usize, binding: Binding, board: Rgb) -> [Rgb; 2] {
    match binding {
        Binding::Leather => {
            page.fill(|[x, y]| {
                // Grained, and dark with use round the edge.
                let grain = ((x * 0.9 + (y * 0.37).sin() * 2.0).sin() * (y * 0.8).sin()).abs();
                let worn = (1.0 - inwards([x, y]) / 26.0).clamp(0.0, 1.0);
                Some((mix(board, NIGHT, grain * 0.16 + worn * 0.4), 1.0))
            });
            page.fill(|at| Some((GILT, frame(at, 10.0, 1.4).max(frame(at, 16.0, 0.7)))));
            // A rule under the title, with a lozenge.
            page.fill(|[x, y]| {
                let (dx, dy) = ((x - 128.0).abs(), (y - 147.0).abs());
                let lozenge = 7.0 - dx * 0.6 - dy;
                let rule = if (12.0..70.0).contains(&dx) {
                    1.4 - dy
                } else {
                    0.0
                };
                Some((GILT, lozenge.max(rule).clamp(0.0, 1.0)))
            });
            [GILT; 2]
        }
        Binding::Cloth => {
            page.fill(|[x, y]| {
                let thread = (x as u32 + y as u32 % 2 * 2) % 4 < 2;
                Some((mix(board, NIGHT, if thread { 0.1 } else { 0.0 }), 1.0))
            });
            // Pressed in without gold.
            let pressed = mix(board, NIGHT, 0.45);
            page.fill(|at| Some((pressed, frame(at, 9.0, 4.0))));
            page.fill(|at| Some((GILT, frame(at, 18.0, 0.8))));
            if look.is_multiple_of(2) {
                page.fill(|at| Some((pressed, disc(at, 90.0) * 0.6)));
                page.fill(|at| Some((GILT, disc(at, 91.5) - disc(at, 89.5))));
            }
            [GILT; 2]
        }
        Binding::Jacket => {
            page.fill(|_| Some((board, 1.0)));
            let pale = mix(board, CREAM, 0.45);
            match look % 3 {
                0 => page.fill(|at| rayed(at).then_some((pale, 1.0))),
                1 => page.fill(|at| Some((pale, disc(at, 92.0)))),
                _ => page.fill(|[_, y]| {
                    ((y as u32 / 8).is_multiple_of(2) && y > 150.0).then_some((pale, 1.0))
                }),
            }
            // The title and the author are on bands.
            page.fill(|[_, y]| ((14.0..146.0).contains(&y) || y > 316.0).then_some((NIGHT, 1.0)));
            page.fill(|[_, y]| ((17.0..143.0).contains(&y)).then_some((CREAM, 1.0)));
            [NIGHT, CREAM]
        }
        Binding::Colour => {
            page.fill(|_| Some((board, 1.0)));
            let pale = mix(board, [255; 3], 0.72);
            match look % 4 {
                0 => page.fill(|at| Some((pale, disc(at, 94.0)))),
                1 => page.fill(|at| Some((pale, if rayed(at) { 0.95 } else { 0.7 }))),
                2 => page.fill(|[_, y]| (y > 146.0 && y < 316.0).then_some((pale, 1.0))),
                _ => page.fill(|at| Some((pale, frame(at, 0.0, 400.0) - frame(at, 0.0, 10.0)))),
            }
            let light = if look % 4 % 2 == 1 { pale } else { board };
            let letters = if bright(light) > 0.55 {
                NIGHT
            } else {
                [255; 3]
            };
            [letters; 2]
        }
    }
}

/// Puts `text` in the middle of its `room`.
fn letter(
    texels: &mut [u8],
    (renderer, voice): (&mut SignRenderer, StreetVoice),
    text: &str,
    [at, room]: [[u32; 2]; 2],
    (sizes, colour): (&[f32], Rgb),
) {
    let avail = room.map(|n| n as f32);
    let layout = renderer.fit_words(text, voice.script(), (avail[0], avail[1]), sizes);
    let lower = ((avail[1] - layout.height()) * 0.5).max(0.0);
    let start = (at[0] as f32, at[1] as f32 + lower);
    // The dots under a last line may reach out of its room.
    let edge = 8;
    let [left, top] = at.map(|n| n.saturating_sub(edge) as i32);
    let end = [0, 1].map(|k| (at[k] + room[k] + edge) as i32);
    renderer.blit_layout(texels, &layout, start, (left, top, end[0], end[1]), colour);
}

/// The covers of `voice`'s shelf in `binding`, as sRGB texels.
pub(super) fn sheet(voice: StreetVoice, binding: Binding) -> Vec<u8> {
    let [width, high] = SHEET.size();
    let mut texels = vec![255; (width * high * 4) as usize];
    let mut renderer = SignRenderer::new(voice.script()).leaded(LEADING);
    let books = (0..SHEET.cells() as u8).filter_map(|cell| Some((cell, book(voice, cell)?)));
    for (
        cell,
        Title {
            title, author, art, ..
        },
    ) in books
    {
        let at = SHEET.origin(cell);
        let board = board(voice, cell, binding);
        let mut page = Page {
            texels: &mut texels,
            width,
            at,
            size: SHEET.cell,
        };
        let look = usize::from(cell) + voice as usize;
        let [first, second] = bind(&mut page, look, binding, board);
        page.draw(drawings::parts(*art), PICTURE, (binding, board));
        let mut write = |text, [corner, room]: [[u32; 2]; 2], look| {
            let corner = [at[0] + corner[0], at[1] + corner[1]];
            letter(
                &mut texels,
                (&mut renderer, voice),
                text,
                [corner, room],
                look,
            );
        };
        write(title, TITLE, (TITLES, first));
        write(author, AUTHOR, (AUTHORS, second));
    }
    texels
}

#[cfg(test)]
mod tests {
    use super::*;
    use parley::PositionedLayoutItem;

    /// A few shelves at a time, so the tests share the work.
    fn check(part: usize) {
        for voice in StreetVoice::all().skip(part).step_by(3) {
            let script = voice.script();
            let mut renderer = SignRenderer::new(script).leaded(LEADING);
            for book in (0..8).filter_map(|cell| book(voice, cell)) {
                let title = (book.title, TITLE[1], TITLES);
                for (words, room, sizes) in [title, (book.author, AUTHOR[1], AUTHORS)] {
                    let avail = room.map(|n| n as f32);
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
    }

    #[test]
    fn every_title_fits_its_cover_1() {
        check(0);
    }

    #[test]
    fn every_title_fits_its_cover_2() {
        check(1);
    }

    #[test]
    fn every_title_fits_its_cover_3() {
        check(2);
    }

    /// The colours on the picture of a cover, but for its boards'.
    fn inks(texels: &[u8], cell: u8) -> std::collections::BTreeSet<[u8; 3]> {
        let [x0, y0] = SHEET.origin(cell);
        let spots = (170..290).flat_map(|y| (60..196).map(move |x| (x0 + x, y0 + y)));
        let texel = |(x, y): (u32, u32)| {
            let k = ((y * SHEET.size()[0] + x) * 4) as usize;
            [texels[k], texels[k + 1], texels[k + 2]]
        };
        spots.map(texel).collect()
    }

    /// Old books are gold on one colour, and later ones have every colour.
    #[test]
    fn a_cover_has_the_inks_of_its_binding() {
        let voice = StreetVoice::AmericanEnglish;
        let shelf = Binding::ALL.map(|binding| sheet(voice, binding));
        // The lizard's green, which isn't its board's.
        let green = |inks: &std::collections::BTreeSet<[u8; 3]>| {
            inks.iter()
                .any(|[r, g, b]| *g > 150 && g.saturating_sub(*r.max(b)) > 40)
        };
        let lizard = shelf.each_ref().map(|texels| green(&inks(texels, 4)));
        assert_eq!(lizard, [false, false, false, true]);
        // The boards of a jacket show between its bands.
        for cell in 0..8 {
            let boards = board(voice, cell, Binding::Jacket);
            let [x, y] = SHEET.origin(cell);
            let k = ((y + 160) * SHEET.size()[0] + x + 1) as usize * 4;
            let seen: [u8; 3] = std::array::from_fn(|i| shelf[2][k + i]);
            let off = (0..3).map(|i| boards[i].abs_diff(seen[i])).max();
            assert!(off < Some(110), "{cell}: {seen:?} on {boards:?}");
        }
        let gold = shelf
            .each_ref()
            .map(|texels| inks(texels, 4).contains(&GILT));
        assert_eq!(gold, [true, true, false, false]);
    }

    /// Writes the sheets for a look: `TIMEFLY_SIGN_SHEETS=<folder>`.
    #[test]
    #[ignore = "writes pictures for a person to look at"]
    fn write_cover_sheets() {
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        let [w, h] = SHEET.size();
        for (k, voice) in StreetVoice::all().enumerate() {
            // Full colour for all, and the older ones by turns.
            for binding in [Binding::Colour, Binding::ALL[k % 3]] {
                let mut bytes = format!("P6 {w} {h} 255\n").into_bytes();
                let texels = sheet(voice, binding);
                bytes.extend(texels.chunks(4).flat_map(|p| [p[0], p[1], p[2]]));
                std::fs::write(format!("{folder}/{k:02}-{voice:?}-{binding:?}.ppm"), bytes)
                    .expect("written");
            }
        }
    }
}
