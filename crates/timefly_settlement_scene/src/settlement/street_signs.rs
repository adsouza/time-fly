//! The lettering of the street and highway signs: a texture for each voice and paint
//! ([`Lettering`]), drawn as the shops' signs are ([`super::shop_signs`]) when a sign with it
//! first comes near.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_core::settlement::city::shopfronts::SHOP_ATLAS_W;
use timefly_core::settlement::city::street_signs::{
    Atlas, HIGHWAY_ATLAS, STREET_ATLAS, StreetVoice, highway_text, street_text,
};
use timefly_settlement::street_signs::faces::Lettering;

use super::shop_signs::{SignRenderer, put_px};

// The shop signs' pixels are put down in rows this wide.
const _: () = assert!(STREET_ATLAS.size()[0] == SHOP_ATLAS_W);
const _: () = assert!(HIGHWAY_ATLAS.size()[0] == SHOP_ATLAS_W);

/// The letters' heights (texels), from the largest tried.
const STREET_SIZES: &[f32] = &[
    40.0, 36.0, 32.0, 28.0, 25.0, 23.0, 21.0, 19.0, 17.0, 15.0, 13.0,
];
const HIGHWAY_SIZES: &[f32] = &[76.0, 68.0, 60.0, 54.0, 48.0, 43.0, 38.0, 34.0, 30.0, 26.0];
/// Each half the size of the one before, so far signs do not flicker.
const MIPS: u32 = 5;

/// How a kind of sign is lettered.
struct Style {
    atlas: Atlas,
    colours: [[u8; 3]; 3],
    /// The frame's distance from the edge and its width (texels).
    frame: [u32; 2],
    /// The room (texels) between the edges and the letters.
    pad: [u32; 2],
    sizes: &'static [f32],
}

fn style(lettering: Lettering) -> Style {
    match lettering {
        Lettering::Street(_, paint) => Style {
            atlas: STREET_ATLAS,
            colours: paint.colours(),
            frame: [2, 3],
            pad: [11, 7],
            sizes: STREET_SIZES,
        },
        Lettering::Highway(_, paint) => Style {
            atlas: HIGHWAY_ATLAS,
            colours: paint.colours(),
            frame: [6, 6],
            pad: [26, 20],
            sizes: HIGHWAY_SIZES,
        },
    }
}

fn voice(lettering: Lettering) -> StreetVoice {
    match lettering {
        Lettering::Street(voice, _) | Lettering::Highway(voice, _) => voice,
    }
}

fn text(lettering: Lettering, cell: u8) -> &'static str {
    match lettering {
        Lettering::Street(voice, _) => street_text(voice, cell),
        Lettering::Highway(voice, _) => highway_text(voice, cell),
    }
}

/// Every sign face of `lettering`, as sRGB texels.
fn letter(lettering: Lettering) -> Vec<u8> {
    let look = style(lettering);
    let [w, h] = look.atlas.size();
    let mut texels = vec![0; (w * h * 4) as usize];
    let script = voice(lettering).script();
    let mut renderer = SignRenderer::new(script);
    let [ground, ink, frame] = look.colours;
    let [cw, ch] = look.atlas.cell;
    for cell in 0..look.atlas.cells() as u8 {
        let [ox, oy] = look.atlas.origin(cell);
        for (x, y) in (0..ch).flat_map(|y| (0..cw).map(move |x| (x, y))) {
            let edge = x.min(y).min(cw - 1 - x).min(ch - 1 - y);
            let framed = (look.frame[0]..look.frame[0] + look.frame[1]).contains(&edge);
            put_px(
                &mut texels,
                ox + x,
                oy + y,
                if framed { frame } else { ground },
            );
        }
        let avail = [cw - look.pad[0] * 2, ch - look.pad[1] * 2].map(|n| n as f32);
        let words = text(lettering, cell);
        let layout = renderer.fit_words(words, script, (avail[0], avail[1]), look.sizes);
        let top = (oy + look.pad[1]) as f32 + ((avail[1] - layout.height()) * 0.5).max(0.0);
        let inside = (look.frame[0] + look.frame[1]) as i32;
        let clip = (
            ox as i32 + inside,
            oy as i32 + inside,
            (ox + cw) as i32 - inside,
            (oy + ch) as i32 - inside,
        );
        let left = (ox + look.pad[0]) as f32;
        renderer.blit_layout(&mut texels, &layout, (left, top), clip, ink);
    }
    texels
}

/// `texels` (`w` by `h`) at half the size, each the mean of four.
fn halved(texels: &[u8], [w, h]: [u32; 2]) -> Vec<u8> {
    let at = |x: u32, y: u32, c: u32| u32::from(texels[((y * w + x) * 4 + c) as usize]);
    let mut out = Vec::with_capacity(texels.len() / 4);
    for (x, y) in (0..h / 2).flat_map(|y| (0..w / 2).map(move |x| (x * 2, y * 2))) {
        for c in 0..4 {
            let sum = at(x, y, c) + at(x + 1, y, c) + at(x, y + 1, c) + at(x + 1, y + 1, c);
            out.push(((sum + 2) / 4) as u8);
        }
    }
    out
}

/// The texture of `lettering`.
pub(super) fn build_atlas(lettering: Lettering) -> Image {
    with_smaller_copies(letter(lettering), style(lettering).atlas.size())
}

/// A texture of the sRGB `texels` (`size` across and down), with its smaller copies.
pub(super) fn with_smaller_copies(texels: Vec<u8>, size: [u32; 2]) -> Image {
    let mut level = texels.clone();
    let mut data = texels;
    for k in 1..MIPS {
        level = halved(&level, size.map(|n| n >> (k - 1)));
        data.extend_from_slice(&level);
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = MIPS;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use parley::PositionedLayoutItem;
    use timefly_core::settlement::city::street_signs::{HighwayPaint, StreetPaint};

    /// A few voices at a time, so the tests share the work.
    fn check(part: usize) {
        for voice in StreetVoice::all().skip(part).step_by(4) {
            for lettering in [
                Lettering::Street(voice, StreetPaint::Green),
                Lettering::Highway(voice, HighwayPaint::Blue),
            ] {
                check_lettering(lettering);
            }
        }
    }

    fn check_lettering(lettering: Lettering) {
        let look = style(lettering);
        let script = voice(lettering).script();
        let mut renderer = SignRenderer::new(script);
        let [cw, ch] = look.atlas.cell;
        let avail = [cw - look.pad[0] * 2, ch - look.pad[1] * 2].map(|n| n as f32);
        for cell in 0..look.atlas.cells() as u8 {
            let words = text(lettering, cell);
            let layout = renderer.fit_words(words, script, (avail[0], avail[1]), look.sizes);
            let fits = layout.width() <= avail[0] && layout.height() <= avail[1];
            assert!(fits, "{lettering:?} {words:?} is too long");
            for line in layout.lines() {
                for item in line.items() {
                    let PositionedLayoutItem::GlyphRun(run) = item else {
                        continue;
                    };
                    let boxes = run.positioned_glyphs().filter(|g| g.id == 0).count();
                    assert_eq!(boxes, 0, "{lettering:?} {words:?} has no glyph");
                }
            }
        }
    }

    #[test]
    fn every_voice_fits_its_signs_1() {
        check(0);
    }

    #[test]
    fn every_voice_fits_its_signs_2() {
        check(1);
    }

    #[test]
    fn every_voice_fits_its_signs_3() {
        check(2);
    }

    #[test]
    fn every_voice_fits_its_signs_4() {
        check(3);
    }

    #[test]
    fn an_atlas_holds_lettered_cells_and_its_smaller_copies() {
        let lettering = Lettering::Street(StreetVoice::EuropeanFrench, StreetPaint::Paris);
        let image = build_atlas(lettering);
        let [w, h] = STREET_ATLAS.size();
        let texels: u32 = (0..MIPS).map(|k| (w >> k) * (h >> k)).sum();
        let data = image.data.expect("texels");
        assert_eq!(data.len(), texels as usize * 4);
        let [ground, ink, frame] = StreetPaint::Paris.colours();
        for cell in 0..STREET_ATLAS.cells() as u8 {
            let [ox, oy] = STREET_ATLAS.origin(cell);
            let at = |x: u32, y: u32| {
                let i = (((oy + y) * w + ox + x) * 4) as usize;
                [data[i], data[i + 1], data[i + 2]]
            };
            assert_eq!(at(3, 30), frame);
            assert_eq!(at(8, 8), ground);
            let inked = (8..248).flat_map(|x| (8..56).map(move |y| (x, y)));
            let inked = inked.filter(|&(x, y)| at(x, y) == ink).count();
            assert!(
                inked > 100,
                "{:?}",
                street_text(StreetVoice::EuropeanFrench, cell)
            );
        }
    }

    /// Writes the textures of a few places for a look: `TIMEFLY_SIGN_SHEETS=<folder>`.
    #[test]
    #[ignore = "writes pictures for a person to look at"]
    fn write_sheets() {
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        for voice in StreetVoice::all() {
            for (name, lettering) in [
                ("street", Lettering::Street(voice, StreetPaint::Blue)),
                ("highway", Lettering::Highway(voice, HighwayPaint::Green)),
            ] {
                let [w, h] = style(lettering).atlas.size();
                let head = format!(
                    "P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
                );
                let mut bytes = head.into_bytes();
                bytes.extend(letter(lettering));
                std::fs::write(format!("{folder}/{voice:?}-{name}.pam"), bytes).expect("written");
            }
        }
    }
}
