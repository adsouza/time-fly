//! Procedural `2048 × 2048` fascia signboard texture atlas for all commercial streetfronts,
//! rendered with `parley` + `swash` using embedded subset fonts (never OS system fonts) so
//! native and web builds produce identical multi-script signage (LTR and RTL).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache};
use parley::style::{
    FontFamily, FontFamilyName, OverflowWrap, StyleProperty, TextWrapMode, WordBreak,
};
use parley::{
    Alignment, AlignmentOptions, FontContext, Layout, LayoutContext, PositionedLayoutItem,
};
use swash::FontRef;
use swash::scale::{Render, ScaleContext, Source};
use swash::zeno::Format;
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_shell::scene::fonts::UI_BOLD_TTF;
use timefly_wording::shopfronts::{
    SHOP_ATLAS_COLS, SHOP_ATLAS_H, SHOP_ATLAS_W, SHOP_CELL_H, SHOP_CELL_W, SHOPS, SignBadge,
    shop_badge, shop_name,
};

const SIGN_NOTO_SANS: &[u8] = include_bytes!("../../../timefly/fonts/Sign-NotoSans.subset.ttf");
const SIGN_ARABIC: &[u8] = include_bytes!("../../../timefly/fonts/Sign-Arabic.subset.ttf");
const SIGN_DEVANAGARI: &[u8] = include_bytes!("../../../timefly/fonts/Sign-Devanagari.subset.ttf");
const SIGN_BENGALI: &[u8] = include_bytes!("../../../timefly/fonts/Sign-Bengali.subset.ttf");
const SIGN_THAI: &[u8] = include_bytes!("../../../timefly/fonts/Sign-Thai.subset.ttf");
const SIGN_SC: &[u8] = include_bytes!("../../../timefly/fonts/Sign-SC.subset.otf");
const SIGN_TC: &[u8] = include_bytes!("../../../timefly/fonts/Sign-TC.subset.otf");
const SIGN_JP: &[u8] = include_bytes!("../../../timefly/fonts/Sign-JP.subset.otf");
const SIGN_KR: &[u8] = include_bytes!("../../../timefly/fonts/Sign-KR.subset.otf");

const SINGLE_LINE_SIZES: [f32; 6] = [34.0, 30.0, 26.0, 23.0, 20.0, 18.0];
const MULTI_LINE_SIZES: [f32; 6] = [22.0, 20.0, 18.0, 16.0, 14.0, 12.0];
const BADGE_SCALE: u32 = 3;
const BADGE_W: u32 = 12 * BADGE_SCALE;
const BADGE_PAD_X: u32 = 12;
const TEXT_PAD_X: u32 = 10;
const TEXT_PAD_Y: u32 = 8;
const CLIP_MARGIN: u32 = 6;

const LATIN_FONTS: &[&[u8]] = &[UI_BOLD_TTF, SIGN_NOTO_SANS];
const NOTO_LATIN_FONTS: &[&[u8]] = &[SIGN_NOTO_SANS, UI_BOLD_TTF];
const ARABIC_FONTS: &[&[u8]] = &[SIGN_ARABIC, UI_BOLD_TTF];
const DEVANAGARI_FONTS: &[&[u8]] = &[SIGN_DEVANAGARI, UI_BOLD_TTF];
const BENGALI_FONTS: &[&[u8]] = &[SIGN_BENGALI, UI_BOLD_TTF];
const THAI_FONTS: &[&[u8]] = &[SIGN_THAI, UI_BOLD_TTF];
const SC_FONTS: &[&[u8]] = &[SIGN_SC, UI_BOLD_TTF];
const TC_FONTS: &[&[u8]] = &[SIGN_TC, UI_BOLD_TTF];
const JP_FONTS: &[&[u8]] = &[SIGN_JP, UI_BOLD_TTF];
const KR_FONTS: &[&[u8]] = &[SIGN_KR, UI_BOLD_TTF];

struct CachedGlyph {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    alpha: Vec<u8>,
}

type GlyphKey = (u64, u32, u16, u32);

pub(super) struct SignRenderer {
    font_cx: FontContext,
    layout_cx: LayoutContext<()>,
    scale_cx: ScaleContext,
    families: Vec<FontFamilyName<'static>>,
    glyphs: HashMap<GlyphKey, Option<CachedGlyph>>,
    /// How far apart lines written from the right are, in letters' heights.
    leading: f32,
}

fn font_bytes_for(lang: SignLanguage) -> &'static [&'static [u8]] {
    match lang {
        SignLanguage::English
        | SignLanguage::Spanish
        | SignLanguage::French
        | SignLanguage::Portuguese
        | SignLanguage::German
        | SignLanguage::Italian
        | SignLanguage::Dutch
        | SignLanguage::Polish
        | SignLanguage::Turkish
        | SignLanguage::Indonesian
        | SignLanguage::Swahili
        | SignLanguage::Latin => LATIN_FONTS,
        SignLanguage::Russian | SignLanguage::Greek | SignLanguage::Vietnamese => NOTO_LATIN_FONTS,
        SignLanguage::Arabic | SignLanguage::Persian => ARABIC_FONTS,
        SignLanguage::Hindi | SignLanguage::Sanskrit => DEVANAGARI_FONTS,
        SignLanguage::Bengali => BENGALI_FONTS,
        SignLanguage::Thai => THAI_FONTS,
        SignLanguage::ChineseSimplified => SC_FONTS,
        SignLanguage::ChineseTraditional => TC_FONTS,
        SignLanguage::Japanese => JP_FONTS,
        SignLanguage::Korean => KR_FONTS,
    }
}

fn locale_for(lang: SignLanguage) -> Option<&'static str> {
    match lang {
        SignLanguage::English => Some("en"),
        SignLanguage::Spanish => Some("es"),
        SignLanguage::French => Some("fr"),
        SignLanguage::Portuguese => Some("pt"),
        SignLanguage::German => Some("de"),
        SignLanguage::Italian => Some("it"),
        SignLanguage::Dutch => Some("nl"),
        SignLanguage::Polish => Some("pl"),
        SignLanguage::Turkish => Some("tr"),
        SignLanguage::Indonesian => Some("id"),
        SignLanguage::Vietnamese => Some("vi"),
        SignLanguage::Swahili => Some("sw"),
        SignLanguage::Russian => Some("ru"),
        SignLanguage::Greek => Some("el"),
        SignLanguage::Arabic => Some("ar"),
        SignLanguage::Persian => Some("fa"),
        SignLanguage::Hindi => Some("hi"),
        SignLanguage::Bengali => Some("bn"),
        SignLanguage::ChineseSimplified => Some("zh-Hans"),
        SignLanguage::ChineseTraditional => Some("zh-Hant"),
        SignLanguage::Japanese => Some("ja"),
        SignLanguage::Korean => Some("ko"),
        SignLanguage::Thai => Some("th"),
        SignLanguage::Latin => Some("la"),
        SignLanguage::Sanskrit => Some("sa"),
    }
}

impl SignRenderer {
    pub(super) fn new(lang: SignLanguage) -> Self {
        let mut collection = Collection::new(CollectionOptions {
            shared: false,
            system_fonts: false,
        });
        let mut families = Vec::new();
        for &bytes in font_bytes_for(lang) {
            let registered = collection.register_fonts(Blob::new(Arc::new(bytes)), None);
            for (family_id, _) in registered {
                if let Some(name) = collection.family_name(family_id) {
                    let owned = name.to_string();
                    if !families
                        .iter()
                        .any(|f| matches!(f, FontFamilyName::Named(n) if n.as_ref() == owned))
                    {
                        families.push(FontFamilyName::Named(Cow::Owned(owned)));
                    }
                }
            }
        }
        Self {
            font_cx: FontContext {
                collection,
                source_cache: SourceCache::default(),
            },
            layout_cx: LayoutContext::new(),
            scale_cx: ScaleContext::new(),
            families,
            glyphs: HashMap::new(),
            leading: 1.1,
        }
    }

    /// The same with lines written from the right this far apart, so that the dots under one stay
    /// clear of the next.
    pub(super) fn leaded(self, leading: f32) -> Self {
        Self { leading, ..self }
    }

    /// `text` at `font_size`, in one line or broken to `wrap_width`: inside a word too, where
    /// `overflow` lets it.
    fn build_layout(
        &mut self,
        text: &str,
        lang: SignLanguage,
        font_size: f32,
        wrap_width: Option<f32>,
        overflow: OverflowWrap,
    ) -> Layout<()> {
        let mut builder = self
            .layout_cx
            .ranged_builder(&mut self.font_cx, text, 1.0, true);
        builder.push_default(StyleProperty::FontFamily(FontFamily::from(
            self.families.as_slice(),
        )));
        builder.push_default(StyleProperty::FontSize(font_size));
        if lang.is_rtl() {
            builder.push_default(StyleProperty::LineHeight(
                parley::style::LineHeight::FontSizeRelative(self.leading),
            ));
        }
        if let Some(locale) = locale_for(lang).and_then(|tag| tag.parse().ok()) {
            builder.push_default(StyleProperty::Locale(Some(locale)));
        }
        // Korean has spaces between its words, so a line ends at one of them.
        if lang == SignLanguage::Korean {
            builder.push_default(StyleProperty::WordBreak(WordBreak::KeepAll));
        }
        if wrap_width.is_some() {
            builder.push_default(StyleProperty::OverflowWrap(overflow));
        } else {
            builder.push_default(StyleProperty::TextWrapMode(TextWrapMode::NoWrap));
        }
        let mut layout = builder.build(text);
        layout.break_all_lines(wrap_width);
        layout
    }

    fn fit_layout(&mut self, text: &str, lang: SignLanguage, avail: (f32, f32)) -> Layout<()> {
        let (avail_w, avail_h) = avail;
        for size in SINGLE_LINE_SIZES {
            let mut layout = self.build_layout(text, lang, size, None, OverflowWrap::Anywhere);
            if layout.width() <= avail_w && layout.height() <= avail_h {
                layout.break_all_lines(Some(avail_w));
                layout.align(Alignment::Center, AlignmentOptions::default());
                return layout;
            }
        }
        for size in MULTI_LINE_SIZES {
            let mut layout =
                self.build_layout(text, lang, size, Some(avail_w), OverflowWrap::Anywhere);
            if layout.width() <= avail_w && layout.height() <= avail_h {
                layout.align(Alignment::Center, AlignmentOptions::default());
                return layout;
            }
        }
        let mut layout = self.build_layout(
            text,
            lang,
            *MULTI_LINE_SIZES.last().unwrap(),
            Some(avail_w),
            OverflowWrap::Anywhere,
        );
        layout.align(Alignment::Center, AlignmentOptions::default());
        layout
    }

    /// `text` in the largest of `sizes` (from large to small) that fits `avail` with no word
    /// broken; in the smallest, broken anywhere, if none does.
    pub(super) fn fit_words(
        &mut self,
        text: &str,
        lang: SignLanguage,
        avail: (f32, f32),
        sizes: &[f32],
    ) -> Layout<()> {
        let mut found = None;
        for &size in sizes {
            let layout = self.build_layout(text, lang, size, Some(avail.0), OverflowWrap::Normal);
            if layout.width() <= avail.0 && layout.height() <= avail.1 {
                found = Some(layout);
                break;
            }
        }
        let smallest = sizes.last().copied().unwrap_or(12.0);
        let mut layout = found.unwrap_or_else(|| {
            self.build_layout(text, lang, smallest, Some(avail.0), OverflowWrap::Anywhere)
        });
        layout.align(Alignment::Center, AlignmentOptions::default());
        layout
    }

    fn rasterize_glyph(
        &mut self,
        data: &[u8],
        font_id: u64,
        font_index: u32,
        glyph_id: u16,
        font_size: f32,
    ) -> Option<&CachedGlyph> {
        let key = (font_id, font_index, glyph_id, font_size.to_bits());
        if !self.glyphs.contains_key(&key) {
            let rendered = FontRef::from_index(data, font_index as usize).and_then(|font_ref| {
                let mut scaler = self
                    .scale_cx
                    .builder_with_id(font_ref, [font_id, u64::from(font_index)])
                    .size(font_size)
                    .hint(false)
                    .build();
                let img = Render::new(&[Source::Outline])
                    .format(Format::Alpha)
                    .render(&mut scaler, glyph_id)?;
                Some(CachedGlyph {
                    left: img.placement.left,
                    top: img.placement.top,
                    width: img.placement.width,
                    height: img.placement.height,
                    alpha: img.data,
                })
            });
            self.glyphs.insert(key, rendered);
        }
        self.glyphs.get(&key).and_then(Option::as_ref)
    }

    fn draw_cell(&mut self, buf: &mut [u8], id: u16, lang: SignLanguage) {
        let text = shop_name(id, lang);
        if text.is_empty() {
            return;
        }
        let entry = &SHOPS[usize::from(id) % SHOPS.len()];
        let ox = (u32::from(id) % SHOP_ATLAS_COLS) * SHOP_CELL_W;
        let oy = (u32::from(id) / SHOP_ATLAS_COLS) * SHOP_CELL_H;
        fill_cell(buf, ox, oy, entry.sign_bg, entry.sign_fg);
        let badge_pad = draw_badge(buf, ox, oy, shop_badge(id, lang), lang.is_rtl());
        let text_x0 = ox + TEXT_PAD_X + if lang.is_rtl() { 0 } else { badge_pad };
        let avail_w = SHOP_CELL_W.saturating_sub(TEXT_PAD_X * 2 + badge_pad);
        let avail_h = SHOP_CELL_H - TEXT_PAD_Y * 2;
        let layout = self.fit_layout(text, lang, (avail_w as f32, avail_h as f32));
        let y_off =
            oy as f32 + TEXT_PAD_Y as f32 + ((avail_h as f32 - layout.height()) * 0.5).max(0.0);
        let clip = (
            (ox + CLIP_MARGIN) as i32,
            (oy + CLIP_MARGIN) as i32,
            (ox + SHOP_CELL_W - CLIP_MARGIN) as i32,
            (oy + SHOP_CELL_H - CLIP_MARGIN) as i32,
        );
        self.blit_layout(buf, &layout, (text_x0 as f32, y_off), clip, entry.sign_fg);
    }

    pub(super) fn blit_layout(
        &mut self,
        buf: &mut [u8],
        layout: &Layout<()>,
        origin: (f32, f32),
        clip: (i32, i32, i32, i32),
        fg: [u8; 3],
    ) {
        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyph_run) = item else {
                    continue;
                };
                let run = glyph_run.run();
                let font = run.font();
                let font_size = run.font_size();
                let font_data = font.data.as_ref();
                let font_id = font.data.id();
                let font_index = font.index;
                for glyph in glyph_run.positioned_glyphs() {
                    let Ok(glyph_id) = u16::try_from(glyph.id) else {
                        continue;
                    };
                    let Some(cached) =
                        self.rasterize_glyph(font_data, font_id, font_index, glyph_id, font_size)
                    else {
                        continue;
                    };
                    let dst_x = (origin.0 + glyph.x).round() as i32 + cached.left;
                    let dst_y = (origin.1 + glyph.y).round() as i32 - cached.top;
                    blit_mask(buf, cached, (dst_x, dst_y), clip, fg);
                }
            }
        }
    }
}

fn badge_bitmap(badge: SignBadge) -> Option<(&'static [u16], [u8; 3])> {
    const BEAR: &[u16] = &[
        0b011000000110,
        0b111100001111,
        0b111111111111,
        0b011111111110,
        0b011011110110,
        0b011111111110,
        0b011100001110,
        0b011111111110,
        0b001111111100,
        0b000111111000,
    ];
    const FLY: &[u16] = &[
        0b001110011100,
        0b011111111110,
        0b011101101110,
        0b001011110100,
        0b110111111011,
        0b001011110100,
        0b000011110000,
        0b001001100100,
        0b010000000010,
        0b000000000000,
    ];
    const CROWN: &[u16] = &[
        0b000001100000,
        0b100001100001,
        0b110011110011,
        0b111111111111,
        0b111111111111,
        0b111111111111,
        0b011111111110,
        0b011111111110,
        0b000000000000,
        0b000000000000,
    ];
    match badge {
        SignBadge::Bear => Some((BEAR, [202, 138, 72])),
        SignBadge::Fly => Some((FLY, [238, 224, 180])),
        SignBadge::GoldCrown => Some((CROWN, [242, 206, 72])),
        _ => None,
    }
}

pub(super) fn put_px(buf: &mut [u8], x: u32, y: u32, rgb: [u8; 3]) {
    if x >= SHOP_ATLAS_W || y >= SHOP_ATLAS_H {
        return;
    }
    let idx = ((y * SHOP_ATLAS_W + x) * 4) as usize;
    buf[idx] = rgb[0];
    buf[idx + 1] = rgb[1];
    buf[idx + 2] = rgb[2];
    buf[idx + 3] = 255;
}

fn blend_px(buf: &mut [u8], x: i32, y: i32, fg: [u8; 3], alpha: u8) {
    if alpha == 0 {
        return;
    }
    let idx = ((y as u32 * SHOP_ATLAS_W + x as u32) * 4) as usize;
    let a = u16::from(alpha);
    let inv = 255 - a;
    for c in 0..3 {
        buf[idx + c] = ((u16::from(fg[c]) * a + u16::from(buf[idx + c]) * inv + 127) / 255) as u8;
    }
    buf[idx + 3] = 255;
}

fn blit_mask(
    buf: &mut [u8],
    glyph: &CachedGlyph,
    (dst_x, dst_y): (i32, i32),
    (cx0, cy0, cx1, cy1): (i32, i32, i32, i32),
    fg: [u8; 3],
) {
    for gy in 0..glyph.height {
        let y = dst_y + gy as i32;
        if y < cy0 || y >= cy1 {
            continue;
        }
        for gx in 0..glyph.width {
            let x = dst_x + gx as i32;
            if x < cx0 || x >= cx1 {
                continue;
            }
            let alpha = glyph.alpha[(gy * glyph.width + gx) as usize];
            blend_px(buf, x, y, fg, alpha);
        }
    }
}

fn fill_cell(buf: &mut [u8], ox: u32, oy: u32, bg: [u8; 3], fg: [u8; 3]) {
    for y in 0..SHOP_CELL_H {
        for x in 0..SHOP_CELL_W {
            let border = (3..=4).contains(&x)
                || (SHOP_CELL_W - 5..=SHOP_CELL_W - 4).contains(&x)
                || (3..=4).contains(&y)
                || (SHOP_CELL_H - 5..=SHOP_CELL_H - 4).contains(&y);
            put_px(buf, ox + x, oy + y, if border { fg } else { bg });
        }
    }
}

fn draw_badge(buf: &mut [u8], ox: u32, oy: u32, badge: SignBadge, rtl: bool) -> u32 {
    let Some((rows, colour)) = badge_bitmap(badge) else {
        return 0;
    };
    let bx = if rtl {
        ox + SHOP_CELL_W - BADGE_PAD_X - BADGE_W
    } else {
        ox + BADGE_PAD_X
    };
    let by = oy + (SHOP_CELL_H - rows.len() as u32 * BADGE_SCALE) / 2;
    for (ry, &mask) in rows.iter().enumerate() {
        for rx in 0..12u32 {
            if (mask >> (11 - rx)) & 1 != 0 {
                for dy in 0..BADGE_SCALE {
                    for dx in 0..BADGE_SCALE {
                        put_px(
                            buf,
                            bx + rx * BADGE_SCALE + dx,
                            by + ry as u32 * BADGE_SCALE + dy,
                            colour,
                        );
                    }
                }
            }
        }
    }
    BADGE_W + 6
}

/// Builds the shared `2048 × 2048` sRGB signboard texture atlas for all entries in `SHOPS`
/// rendered in `lang`.
pub fn build_sign_atlas(lang: SignLanguage) -> Image {
    let mut data = vec![0u8; (SHOP_ATLAS_W * SHOP_ATLAS_H * 4) as usize];
    let mut renderer = SignRenderer::new(lang);
    for id in 0..SHOPS.len() as u16 {
        renderer.draw_cell(&mut data, id, lang);
    }
    let mut image = Image::new(
        Extent3d {
            width: SHOP_ATLAS_W,
            height: SHOP_ATLAS_H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_wording::shopfronts::{ANCIENT_SHOP_END, ANCIENT_SHOP_START};

    #[test]
    fn sign_atlas_renders_every_language_without_notdef_and_with_badges() {
        let badge_ids: Vec<(&str, usize)> = ["Thread Bear", "Buzz Kill", "Crown Royal Dental"]
            .into_iter()
            .map(|name| (name, SHOPS.iter().position(|s| s.name == name).unwrap()))
            .collect();
        for lang in SignLanguage::ALL {
            let mut renderer = SignRenderer::new(lang);
            let mut data = vec![0u8; (SHOP_ATLAS_W * SHOP_ATLAS_H * 4) as usize];
            let (start, end) = if lang.is_classical() {
                (ANCIENT_SHOP_START as u16, ANCIENT_SHOP_END as u16)
            } else {
                (0, SHOPS.len() as u16)
            };
            for id in start..end {
                let text = shop_name(id, lang);
                let layout = renderer.fit_layout(text, lang, (220.0, 48.0));
                for line in layout.lines() {
                    for item in line.items() {
                        if let PositionedLayoutItem::GlyphRun(run) = item {
                            for g in run.positioned_glyphs() {
                                assert_ne!(
                                    g.id, 0,
                                    "missing glyph (.notdef) for {lang:?}[{id}] = {text:?}"
                                );
                            }
                        }
                    }
                }
                renderer.draw_cell(&mut data, id, lang);
                let entry = &SHOPS[usize::from(id)];
                let ox = (u32::from(id) % SHOP_ATLAS_COLS) * SHOP_CELL_W;
                let oy = (u32::from(id) / SHOP_ATLAS_COLS) * SHOP_CELL_H;
                let mut fg_pixels = 0usize;
                for y in 6..(SHOP_CELL_H - 6) {
                    for x in 6..(SHOP_CELL_W - 6) {
                        let i = (((oy + y) * SHOP_ATLAS_W + (ox + x)) * 4) as usize;
                        if [data[i], data[i + 1], data[i + 2]] != entry.sign_bg {
                            fg_pixels += 1;
                        }
                    }
                }
                assert!(
                    fg_pixels > 20,
                    "shop {lang:?}[{id}] ({text:?}) rendered blank ({fg_pixels})"
                );
            }
            if lang.is_classical() {
                continue;
            }
            for &(name, id) in &badge_ids {
                let entry = &SHOPS[id];
                let active_badge = shop_badge(id as u16, lang);
                if active_badge == SignBadge::None {
                    assert_ne!(lang, SignLanguage::English);
                    assert!(
                        name == "Thread Bear" || name == "Buzz Kill",
                        "unexpected suppressed badge for {name} in {lang:?}"
                    );
                    continue;
                }
                let ox = (id as u32 % SHOP_ATLAS_COLS) * SHOP_CELL_W;
                let oy = (id as u32 / SHOP_ATLAS_COLS) * SHOP_CELL_H;
                let x_range = if lang.is_rtl() {
                    (SHOP_CELL_W - BADGE_PAD_X - BADGE_W)..(SHOP_CELL_W - BADGE_PAD_X)
                } else {
                    BADGE_PAD_X..(BADGE_PAD_X + BADGE_W)
                };
                let mut badge_px = 0usize;
                for y in 17..47 {
                    for x in x_range.clone() {
                        let i = (((oy + y) * SHOP_ATLAS_W + (ox + x)) * 4) as usize;
                        if [data[i], data[i + 1], data[i + 2]] != entry.sign_bg {
                            badge_px += 1;
                        }
                    }
                }
                assert!(
                    badge_px > 40,
                    "badge missing for {name} in {lang:?} ({badge_px})"
                );
            }
        }
    }
}
