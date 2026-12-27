//! Procedural `1024 × 1024` fascia signboard texture atlas for all commercial streetfronts.
//! Uses a compact built-in `5 × 7` ASCII bitmap font plus pixel badges for *Thread Bear*,
//! *Buzz Kill*, and *Crown Royal Dental*.

use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use timefly_core::settlement::city::shopfronts::{
    SHOP_ATLAS_COLS, SHOP_ATLAS_H, SHOP_ATLAS_W, SHOP_CELL_H, SHOP_CELL_W, SHOPS, SignBadge,
};

const LETTERS: [[u8; 7]; 26] = [
    [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // A
    [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E], // B
    [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E], // C
    [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C], // D
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F], // E
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10], // F
    [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F], // G
    [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11], // H
    [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E], // I
    [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C], // J
    [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11], // K
    [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F], // L
    [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11], // M
    [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11], // N
    [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // O
    [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10], // P
    [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D], // Q
    [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11], // R
    [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E], // S
    [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04], // T
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E], // U
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04], // V
    [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11], // W
    [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11], // X
    [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04], // Y
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F], // Z
];

const DIGITS: [[u8; 7]; 10] = [
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E], // 0
    [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E], // 1
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F], // 2
    [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E], // 3
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02], // 4
    [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E], // 5
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E], // 6
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08], // 7
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E], // 8
    [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C], // 9
];

const PUNCT: &[(char, [u8; 7])] = &[
    ('&', [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D]),
    ('\'', [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00]),
    ('-', [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00]),
    ('.', [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C]),
    (',', [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08]),
    ('!', [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04]),
    ('?', [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04]),
    ('+', [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00]),
    ('/', [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10]),
    ('(', [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02]),
    (')', [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08]),
    (':', [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00]),
];

/// Returns the 7-row `5`-bit glyph mask for printable ASCII characters (0x20..=0x7E).
fn glyph(ch: char) -> [u8; 7] {
    let up = ch.to_ascii_uppercase();
    if up.is_ascii_uppercase() {
        return LETTERS[(up as u8 - b'A') as usize];
    }
    if up.is_ascii_digit() {
        return DIGITS[(up as u8 - b'0') as usize];
    }
    PUNCT
        .iter()
        .find(|&&(c, _)| c == up)
        .map_or([0x00; 7], |&(_, rows)| rows)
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

fn put_px(buf: &mut [u8], x: u32, y: u32, rgb: [u8; 3]) {
    if x >= SHOP_ATLAS_W || y >= SHOP_ATLAS_H {
        return;
    }
    let idx = ((y * SHOP_ATLAS_W + x) * 4) as usize;
    buf[idx] = rgb[0];
    buf[idx + 1] = rgb[1];
    buf[idx + 2] = rgb[2];
    buf[idx + 3] = 255;
}

fn fill_cell(buf: &mut [u8], ox: u32, oy: u32, bg: [u8; 3], fg: [u8; 3]) {
    for y in 0..SHOP_CELL_H {
        for x in 0..SHOP_CELL_W {
            let border = x == 2 || x == SHOP_CELL_W - 3 || y == 2 || y == SHOP_CELL_H - 3;
            let c = if border { fg } else { bg };
            put_px(buf, ox + x, oy + y, c);
        }
    }
}

fn draw_badge(buf: &mut [u8], ox: u32, oy: u32, badge: SignBadge) -> u32 {
    let Some((rows, colour)) = badge_bitmap(badge) else {
        return 0;
    };
    let bx = ox + 7;
    let by = oy + 6;
    for (ry, &mask) in rows.iter().enumerate() {
        for rx in 0..12u32 {
            if (mask >> (11 - rx)) & 1 != 0 {
                for dy in 0..2 {
                    for dx in 0..2 {
                        put_px(buf, bx + rx * 2 + dx, by + ry as u32 * 2 + dy, colour);
                    }
                }
            }
        }
    }
    24
}

fn draw_text_line(
    buf: &mut [u8],
    (x0, y0): (u32, u32),
    (sx, sy): (u32, u32),
    text: &str,
    fg: [u8; 3],
) {
    let mut cx = x0;
    for ch in text.chars() {
        let mask = glyph(ch);
        for (ry, &bits) in mask.iter().enumerate() {
            for rx in 0..5u32 {
                if (bits >> (4 - rx)) & 1 != 0 {
                    for dy in 0..sy {
                        for dx in 0..sx {
                            put_px(buf, cx + rx * sx + dx, y0 + ry as u32 * sy + dy, fg);
                        }
                    }
                }
            }
        }
        cx += 6 * sx;
    }
}

fn split_two_lines(name: &str) -> (&str, &str) {
    let mid = name.len() / 2;
    let mut best = mid;
    let mut best_dist = usize::MAX;
    for (i, ch) in name.char_indices() {
        if ch == ' ' {
            let d = i.abs_diff(mid);
            if d < best_dist {
                best_dist = d;
                best = i;
            }
        }
    }
    if best_dist == usize::MAX {
        return (name, "");
    }
    (&name[..best], &name[best + 1..])
}

/// Builds the shared `1024 × 1024` sRGB signboard texture atlas for all entries in `SHOPS`.
pub fn build_sign_atlas() -> Image {
    let mut data = vec![0u8; (SHOP_ATLAS_W * SHOP_ATLAS_H * 4) as usize];
    for (id, entry) in SHOPS.iter().enumerate() {
        let col = id as u32 % SHOP_ATLAS_COLS;
        let row = id as u32 / SHOP_ATLAS_COLS;
        let ox = col * SHOP_CELL_W;
        let oy = row * SHOP_CELL_H;
        fill_cell(&mut data, ox, oy, entry.sign_bg, entry.sign_fg);
        let pad = draw_badge(&mut data, ox, oy, entry.badge);
        let avail_w = SHOP_CELL_W - 8 - pad;
        let len = entry.name.len() as u32;
        if len <= 9 {
            let tw = len * 12;
            let x0 = ox + 4 + pad + avail_w.saturating_sub(tw) / 2;
            draw_text_line(&mut data, (x0, oy + 9), (2, 2), entry.name, entry.sign_fg);
        } else if len <= 19 {
            let tw = len * 6;
            let x0 = ox + 4 + pad + avail_w.saturating_sub(tw) / 2;
            draw_text_line(&mut data, (x0, oy + 9), (1, 2), entry.name, entry.sign_fg);
        } else {
            let (top, bot) = split_two_lines(entry.name);
            let x0 = ox + 4 + pad + avail_w.saturating_sub(top.len() as u32 * 6) / 2;
            let x1 = ox + 4 + pad + avail_w.saturating_sub(bot.len() as u32 * 6) / 2;
            draw_text_line(&mut data, (x0, oy + 7), (1, 1), top, entry.sign_fg);
            draw_text_line(&mut data, (x1, oy + 17), (1, 1), bot, entry.sign_fg);
        }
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

    #[test]
    fn sign_atlas_renders_every_shop_cell_and_badges() {
        let img = build_sign_atlas();
        let data = img.data.as_ref().expect("atlas data");
        assert_eq!(data.len(), (SHOP_ATLAS_W * SHOP_ATLAS_H * 4) as usize);
        for (id, entry) in SHOPS.iter().enumerate() {
            let ox = (id as u32 % SHOP_ATLAS_COLS) * SHOP_CELL_W;
            let oy = (id as u32 / SHOP_ATLAS_COLS) * SHOP_CELL_H;
            let mut fg_pixels = 0usize;
            for y in 4..(SHOP_CELL_H - 4) {
                for x in 4..(SHOP_CELL_W - 4) {
                    let i = (((oy + y) * SHOP_ATLAS_W + (ox + x)) * 4) as usize;
                    if [data[i], data[i + 1], data[i + 2]] != entry.sign_bg {
                        fg_pixels += 1;
                    }
                }
            }
            assert!(fg_pixels > 10, "shop {:?} rendered blank", entry.name);
        }
        // Check badge cells draw distinct icon pixels in the left band
        for name in ["Thread Bear", "Buzz Kill", "Crown Royal Dental"] {
            let id = SHOPS.iter().position(|s| s.name == name).unwrap();
            let entry = &SHOPS[id];
            let ox = (id as u32 % SHOP_ATLAS_COLS) * SHOP_CELL_W;
            let oy = (id as u32 / SHOP_ATLAS_COLS) * SHOP_CELL_H;
            let mut badge_px = 0usize;
            for y in 6..26 {
                for x in 7..31 {
                    let i = (((oy + y) * SHOP_ATLAS_W + (ox + x)) * 4) as usize;
                    if [data[i], data[i + 1], data[i + 2]] != entry.sign_bg {
                        badge_px += 1;
                    }
                }
            }
            assert!(badge_px > 20, "badge missing for {name}");
        }
    }
}
