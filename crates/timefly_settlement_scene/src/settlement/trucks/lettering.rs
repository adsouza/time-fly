//! The company names on the containers ([`LIVERIES`]): every side of every livery on one texture.
use bevy::prelude::*;
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_core::transport::trucks::liveries::{ATLAS, LIVERIES, Livery, SIDE, origin};
use timefly_wording::shopfronts::{SHOP_ATLAS_H, SHOP_ATLAS_W};

use crate::settlement::shop_signs::{SignRenderer, put_px};
use crate::settlement::street_signs::with_smaller_copies;

// The shop signs' pixels are put down in rows this wide.
const _: () = assert!(ATLAS[0] == SHOP_ATLAS_W && ATLAS[1] <= SHOP_ATLAS_H);

const SCRIPT: SignLanguage = SignLanguage::English;
/// The letters' heights (texels), from the largest tried.
const SIZES: &[f32] = &[
    172.0, 156.0, 142.0, 128.0, 116.0, 106.0, 96.0, 88.0, 80.0, 72.0,
];
/// The room (texels) between a side's edges and its letters: the frame of the container is there.
const PAD: [u32; 2] = [64, 26];
/// The room under the letters for a stroke, its height and half its thickness (texels).
const STROKE_ROOM: u32 = 34;
const STROKE_M: f32 = 15.0;
const STROKE_HALF: f32 = 6.0;

fn letter(renderer: &mut SignRenderer, texels: &mut [u8], livery: &Livery, [ox, oy]: [u32; 2]) {
    let [w, h] = SIDE;
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        put_px(texels, ox + x, oy + y, livery.ground);
    }
    let room = if livery.stroke.is_some() {
        STROKE_ROOM
    } else {
        0
    };
    let avail = [w - PAD[0] * 2, h - PAD[1] * 2 - room].map(|n| n as f32);
    let layout = renderer.fit_words(livery.name, SCRIPT, (avail[0], avail[1]), SIZES);
    // Its lines are in the middle of the room already.
    let down = (avail[1] - layout.height()).max(0.0) / 2.0;
    let at = ((ox + PAD[0]) as f32, (oy + PAD[1]) as f32 + down);
    let clip = [ox, oy, ox + w, oy + h].map(|n| n as i32);
    let clip = (clip[0], clip[1], clip[2], clip[3]);
    renderer.blit_layout(texels, &layout, at, clip, livery.ink);
    if let Some(stroke) = livery.stroke {
        let long = layout.width().max(300.0) * 0.8;
        let left = (w as f32 - long) / 2.0;
        let middle = (h - PAD[1] - STROKE_ROOM / 2) as f32;
        for x in 0..long as u32 {
            let height = stroke.height(x as f32 / long) * STROKE_M;
            let y = middle - height;
            for y in (y - STROKE_HALF) as u32..(y + STROKE_HALF) as u32 {
                put_px(texels, ox + left as u32 + x, oy + y, stroke.colour());
            }
        }
    }
    if livery.flipped {
        flip(texels, [ox, oy]);
    }
}

/// Turns a side upside down.
fn flip(texels: &mut [u8], [ox, oy]: [u32; 2]) {
    let [w, h] = SIDE;
    let at = |x: u32, y: u32| (((oy + y) * ATLAS[0] + ox + x) * 4) as usize;
    for (x, y) in (0..h / 2).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let (a, b) = (at(x, y), at(w - 1 - x, h - 1 - y));
        for c in 0..4 {
            texels.swap(a + c, b + c);
        }
    }
}

/// Every livery's side, as sRGB texels.
fn sheet() -> Vec<u8> {
    let mut texels = vec![255; (ATLAS[0] * ATLAS[1] * 4) as usize];
    let mut renderer = SignRenderer::new(SCRIPT);
    for (k, livery) in LIVERIES.iter().enumerate() {
        letter(&mut renderer, &mut texels, livery, origin(k));
    }
    texels
}

pub(super) fn texture() -> Image {
    with_smaller_copies(sheet(), ATLAS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use parley::PositionedLayoutItem;

    #[test]
    fn every_name_fits_its_container_and_can_be_written() {
        let mut renderer = SignRenderer::new(SCRIPT);
        let avail = (
            (SIDE[0] - PAD[0] * 2) as f32,
            (SIDE[1] - PAD[1] * 2 - STROKE_ROOM) as f32,
        );
        for livery in LIVERIES {
            let layout = renderer.fit_words(livery.name, SCRIPT, avail, SIZES);
            assert!(layout.width() <= avail.0, "{}", livery.name);
            for line in layout.lines() {
                for item in line.items() {
                    let PositionedLayoutItem::GlyphRun(run) = item else {
                        continue;
                    };
                    let boxes = run.positioned_glyphs().filter(|g| g.id == 0).count();
                    assert_eq!(boxes, 0, "{} has no glyph", livery.name);
                }
            }
        }
    }

    #[test]
    fn every_side_is_lettered_within_its_place() {
        let texels = sheet();
        let texel = |x: u32, y: u32| {
            let i = ((y * ATLAS[0] + x) * 4) as usize;
            [texels[i], texels[i + 1], texels[i + 2]]
        };
        for (k, livery) in LIVERIES.iter().enumerate() {
            let [ox, oy] = origin(k);
            let mut inked = 0;
            for (x, y) in (0..SIDE[1]).flat_map(|y| (0..SIDE[0]).map(move |x| (x, y))) {
                let colour = texel(ox + x, oy + y);
                inked += usize::from(colour == livery.ink);
                let edge = x.min(y).min(SIDE[0] - 1 - x).min(SIDE[1] - 1 - y);
                assert!(edge > 10 || colour == livery.ground, "{}", livery.name);
            }
            assert!(inked > 5_000, "{}: {inked}", livery.name);
            if let Some(stroke) = livery.stroke {
                let row = |y| (0..SIDE[0]).any(|x| texel(ox + x, oy + y) == stroke.colour());
                assert!((0..SIDE[1]).any(row), "{}", livery.name);
            }
        }
    }

    /// Writes the texture for a look: `TIMEFLY_SIGN_SHEETS=<folder>`.
    #[test]
    #[ignore = "writes a picture for a person to look at"]
    fn write_sheet() {
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        let [w, h] = ATLAS;
        let head =
            format!("P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n");
        let mut bytes = head.into_bytes();
        bytes.extend(sheet());
        std::fs::write(format!("{folder}/containers.pam"), bytes).expect("written");
    }
}
