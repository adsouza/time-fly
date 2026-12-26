//! Historic Suzhou sites (ranks 935–940): Tiger Hill's leaning Yunyan Pagoda,
//! Beisi Pagoda at Bao'en Temple, Panmen's water-and-land gate with Ruiguang Pagoda,
//! the Humble Administrator's Garden, Baodai (Precious Belt) Bridge, and Hanshan Temple.
use super::parks::grove;
use super::*;

const PLASTER: Colour = [232, 228, 218];
const SLATE: Colour = [58, 62, 68];
const BRICK_WARM: Colour = [152, 92, 62];
const TIMBER: Colour = [88, 56, 38];
const GRANITE: Colour = [182, 178, 168];
const TAIHU: Colour = [132, 130, 122];
const BRONZE: Colour = [148, 122, 68];
const OCHRE: Colour = [204, 164, 72];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "tiger-hill-pagoda" => tiger_hill_pagoda(s),
        "beisi-pagoda" => beisi_pagoda(s),
        "panmen-gate" => panmen_gate(s),
        "humble-administrators-garden" => humble_administrators_garden(s),
        "baodai-bridge" => baodai_bridge(s),
        "hanshan-temple" => hanshan_temple(s),
        _ => return None,
    }
    Some(())
}

struct PagodaSpec {
    centre: [f32; 2],
    storeys: usize,
    base_r: f32,
    taper: f32,
    plinth_h: f32,
    body_h: f32,
    top_h: f32,
    lean_per_tier: [f32; 2],
    wall: Colour,
    trim: Colour,
}

/// Octagonal Chinese brick-and-wood pagoda with optional cumulative lean and bronze spire.
fn octagonal_pagoda(s: &mut Site, spec: PagodaSpec) {
    let [cx, cz] = spec.centre;
    let plinth_r = spec.base_r * 1.28;
    castles::round(
        &mut s.m,
        GRANITE,
        Vec2::new(cx, cz),
        &[(plinth_r, 0.0), (plinth_r * 0.94, spec.plinth_h)],
        8,
    );
    let tier_h = spec.body_h / spec.storeys as f32;
    let mut top_y = spec.plinth_h;
    let mut last_x = cx;
    let mut last_z = cz;
    for i in 0..spec.storeys {
        let t = i as f32;
        let ox = cx + spec.lean_per_tier[0] * t;
        let oz = cz + spec.lean_per_tier[1] * t;
        let r = spec.base_r * (1.0 - spec.taper * (t / spec.storeys as f32));
        let y0 = spec.plinth_h + t * tier_h;
        let y1 = y0 + tier_h * 0.72;
        let y2 = y0 + tier_h;
        castles::round(
            &mut s.m,
            spec.wall,
            Vec2::new(ox, oz),
            &[(r, y0), (r * 0.98, y1)],
            8,
        );
        // Projecting octagonal tile eaves with slight upturned rim profile.
        let eave_r = r * 1.32;
        castles::round(
            &mut s.m,
            SLATE,
            Vec2::new(ox, oz),
            &[
                (eave_r * 0.9, y1 - 0.15),
                (eave_r, y1 + 0.15),
                (r * 0.92, y2),
            ],
            8,
        );
        if s.near() {
            castles::round(
                &mut s.m,
                spec.trim,
                Vec2::new(ox, oz),
                &[(r * 1.03, y0 + 0.1), (r * 1.03, y0 + tier_h * 0.18)],
                8,
            );
            let doors = s.steps(4, 2, 0);
            for j in 0..doors {
                let d = radial(j * 2, 8);
                let p = Vec2::new(ox, oz) + d * (r * 0.97);
                s.block(DARK, [p.x, p.y, 1.3, 1.3], y0 + 0.3, y0 + tier_h * 0.56);
            }
        }
        top_y = y2;
        last_x = ox;
        last_z = oz;
    }
    let spire_r = spec.base_r * (1.0 - spec.taper) * 0.52;
    let tip = spec.top_h;
    s.roundel(
        SLATE,
        [last_x, last_z],
        &[
            (spire_r * 1.35, top_y),
            (spire_r * 0.45, top_y + (tip - top_y) * 0.38),
        ],
    );
    s.roundel(
        BRONZE,
        [last_x, last_z],
        &[
            (spire_r * 0.38, top_y + (tip - top_y) * 0.36),
            (spire_r * 0.18, top_y + (tip - top_y) * 0.72),
            (0.0, tip),
        ],
    );
}

/// Courtyard hall with Jiangnan plaster walls, dark timber columns, and slate hipped roof.
fn jiangnan_hall(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, h: f32, wall: Colour) {
    s.block(wall, [x, z, l * 0.88, w * 0.82], y, y + h);
    s.block(TIMBER, [x, z, l * 0.91, w * 0.85], y + h * 0.82, y + h);
    s.taper(SLATE, [x, z, l, w], y + h, y + h * 1.58, [l * 0.68, 0.6]);
    if s.near() {
        s.colonnade(RED, [x, z + w * 0.42, l * 0.86], y, y + h * 0.9, 5, 0.48);
    }
}

/// Small white-walled enclosure perimeter along a rectangle.
fn wall_ring(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, h: f32, thick: f32, wall: Colour) {
    for sign in [-1.0, 1.0] {
        s.block(wall, [x, z + sign * (w - thick) * 0.5, l, thick], y, y + h);
        s.block(
            SLATE,
            [x, z + sign * (w - thick) * 0.5, l + 0.5, thick + 0.6],
            y + h,
            y + h + 0.55,
        );
        s.block(wall, [x + sign * (l - thick) * 0.5, z, thick, w], y, y + h);
        s.block(
            SLATE,
            [x + sign * (l - thick) * 0.5, z, thick + 0.6, w + 0.5],
            y + h,
            y + h + 0.55,
        );
    }
}

/// Tiger Hill (Yunyan Pagoda): King Helü's tomb (496 BCE), Eastern Jin monastery (327), leaning Song pagoda (961).
pub(super) fn tiger_hill_pagoda(s: &mut Site) {
    s.block(GRASS, [0.0, 0.0, 106.0, 106.0], 0.0, 0.7);
    // Sword Pond rock cut on the southern slope below the hilltop terrace.
    s.block(TAIHU, [0.0, 26.0, 48.0, 20.0], 0.7, 3.2);
    s.block(WATER, [0.0, 26.0, 38.0, 13.0], 2.5, 3.4);
    grove(
        s,
        14,
        |t| [42.0 * (TAU * t).cos(), 42.0 * (TAU * t).sin()],
        0.7,
        10.0,
    );
    if s.phase == Some("tomb") {
        s.taper(TAIHU, [0.0, -8.0, 36.0, 30.0], 0.7, 5.5, [18.0, 14.0]);
        s.block(GRANITE, [0.0, 11.0, 12.0, 6.0], 0.7, 2.2);
        return;
    }
    jiangnan_hall(s, [-26.0, 12.0, 22.0, 14.0], 0.7, 5.2, PLASTER);
    if s.phase == Some("temple") {
        octagonal_pagoda(
            s,
            PagodaSpec {
                centre: [0.0, -8.0],
                storeys: 5,
                base_r: 6.2,
                taper: 0.34,
                plinth_h: 1.8,
                body_h: 19.0,
                top_h: 26.0,
                lean_per_tier: [0.0, 0.0],
                wall: TIMBER,
                trim: RED,
            },
        );
        return;
    }
    // 961 CE Yunyan Pagoda: 47.7 m seven-storey brick pagoda leaning ~2.3 m northwest.
    octagonal_pagoda(
        s,
        PagodaSpec {
            centre: [0.0, -8.0],
            storeys: 7,
            base_r: 7.4,
            taper: 0.34,
            plinth_h: 2.2,
            body_h: 35.5,
            top_h: 48.0,
            lean_per_tier: [-0.28, -0.24],
            wall: BRICK_WARM,
            trim: TIMBER,
        },
    );
}

/// Beisi Pagoda (Bao'en Temple): Eastern Wu monastery (247), 76 m nine-storey Song pagoda (1153).
pub(super) fn beisi_pagoda(s: &mut Site) {
    s.block(GRANITE, [0.0, 0.0, 96.0, 124.0], 0.0, 0.7);
    wall_ring(s, [0.0, 0.0, 92.0, 120.0], 0.7, 4.2, 1.4, OCHRE);
    jiangnan_hall(s, [0.0, 34.0, 38.0, 20.0], 0.7, 7.5, OCHRE);
    grove(s, 10, |t| [-34.0 + 68.0 * t, 50.0], 0.7, 9.5);
    if s.phase == Some("early") {
        octagonal_pagoda(
            s,
            PagodaSpec {
                centre: [0.0, -14.0],
                storeys: 5,
                base_r: 8.5,
                taper: 0.32,
                plinth_h: 2.0,
                body_h: 28.0,
                top_h: 38.0,
                lean_per_tier: [0.0, 0.0],
                wall: TIMBER,
                trim: RED,
            },
        );
        return;
    }
    octagonal_pagoda(
        s,
        PagodaSpec {
            centre: [0.0, -14.0],
            storeys: 9,
            base_r: 12.2,
            taper: 0.42,
            plinth_h: 3.4,
            body_h: 57.5,
            top_h: 76.0,
            lean_per_tier: [0.0, 0.0],
            wall: PLASTER,
            trim: RED,
        },
    );
}

/// Panmen Gate & Ruiguang Pagoda (footprint 380 x 140 m, +X points NE from Panmen toward Ruiguang).
pub(super) fn panmen_gate(s: &mut Site) {
    // The wall crosses this long site diagonally. Let the terrain carry the
    // lawn right up to the moat, and seat the gate and grove on it directly.

    // Join the twin openings to the 16 m painted channel (suzhou-inner-69)
    // where it turns past the gate at (-159, 31).
    let channel = [
        [-154., 10.],
        [-127., 10.],
        [-134., 24.],
        [-151., 34.],
        [-165., 29.],
        [-156., 20.],
    ];
    s.polygon([38, 57, 55], &channel.map(Vec2::from), 0., 0.55);
    let wall_col = if s.phase == Some("wu") {
        [152, 128, 92]
    } else {
        GRANITE
    };
    let wall_h = if s.phase == Some("wu") { 6.5 } else { 8.5 };
    // Panmen Gate bastion and barbican around (-148, -4).
    s.block(wall_col, [-148.0, -8.0, 44.0, 38.0], 0.0, wall_h);
    s.block(DARK, [-148.0, 10.5, 9.0, 3.0], 0.0, 5.2);
    s.block(DARK, [-132.0, 10.5, 6.0, 3.0], 0.0, 4.6);
    jiangnan_hall(s, [-148.0, -8.0, 30.0, 16.0], wall_h, 6.2, PLASTER);
    if s.phase != Some("wu") {
        // Wumen humpback stone bridge over the moat approach.
        s.block(GRANITE, [-108.0, 28.0, 24.0, 8.0], 0.0, 4.2);
        s.block(GRANITE, [-126.0, 28.0, 16.0, 7.5], 0.0, 2.8);
        s.block(GRANITE, [-90.0, 28.0, 16.0, 7.5], 0.0, 2.8);
        // Song Ruiguang Pagoda (43.2 m, 7 storeys) at the NE end (+146, 0).
        octagonal_pagoda(
            s,
            PagodaSpec {
                centre: [146.0, 0.0],
                storeys: 7,
                base_r: 6.8,
                taper: 0.34,
                plinth_h: 2.0,
                body_h: 32.0,
                top_h: 43.5,
                lean_per_tier: [0.0, 0.0],
                wall: BRICK_WARM,
                trim: TIMBER,
            },
        );
    }
    if s.phase.is_none() {
        // Surviving Yuan/Ming barbican forecourt wing curving out in front of the water-and-land gate.
        s.block(GRANITE, [-120.0, -28.0, 36.0, 10.0], 0.0, 8.2);
        s.block(GRANITE, [-168.0, -34.0, 10.0, 42.0], 0.0, 8.2);
        s.block(GRANITE, [-142.0, -52.0, 56.0, 9.0], 0.0, 8.2);
    }
    grove(
        s,
        12,
        |t| [-60.0 + 165.0 * t, -22.0 + 28.0 * (t * PI).sin()],
        0.0,
        10.0,
    );
}

/// Humble Administrator's Garden (1509–1513): whitewashed walls, lotus ponds, Taihu islets, pavilions.
pub(super) fn humble_administrators_garden(s: &mut Site) {
    s.block(GRASS, [0.0, 0.0, 214.0, 164.0], 0.0, 0.65);
    wall_ring(s, [0.0, 0.0, 212.0, 162.0], 0.65, 3.6, 1.2, PLASTER);
    // Expansive central lotus pond & eastern/western connecting pools.
    s.block(WATER, [-8.0, 2.0, 136.0, 92.0], 0.65, 1.15);
    s.block(WATER, [68.0, 14.0, 44.0, 58.0], 0.65, 1.15);
    // Central rockery islets framed in Taihu stone.
    for (x, z, l, w) in [(-24.0, -2.0, 28.0, 22.0), (16.0, 8.0, 24.0, 18.0)] {
        s.taper(TAIHU, [x, z, l, w], 0.65, 3.2, [l * 0.68, w * 0.68]);
        s.block(GRASS, [x, z, l * 0.7, w * 0.7], 3.1, 3.45);
    }
    // Zigzag stone garden bridges linking islets to banks.
    s.block(GRANITE, [-24.0, 22.0, 2.8, 30.0], 1.1, 1.85);
    s.block(GRANITE, [-4.0, 4.0, 22.0, 2.8], 1.1, 1.85);
    s.block(GRANITE, [38.0, 8.0, 24.0, 2.8], 1.1, 1.85);
    // Yuanxiang Hall (Hall of Distant Fragrance) overlooking the central pond from the south.
    jiangnan_hall(s, [-10.0, 56.0, 34.0, 14.0], 0.7, 5.2, PLASTER);
    // Lakeside pavilions & covered gallery.
    jiangnan_hall(s, [-76.0, -48.0, 24.0, 12.0], 0.7, 4.6, PLASTER);
    jiangnan_hall(s, [66.0, -48.0, 28.0, 12.0], 0.7, 4.8, PLASTER);
    for (px, pz) in [(-24.0, -2.0), (16.0, 8.0)] {
        s.block(RED, [px, pz, 5.6, 5.6], 3.4, 6.8);
        s.taper(SLATE, [px, pz, 9.2, 9.2], 6.8, 9.4, [0.4, 0.4]);
    }
    grove(
        s,
        24,
        |t| {
            let a = TAU * t;
            [92.0 * a.cos(), 66.0 * a.sin()]
        },
        0.65,
        10.5,
    );
}

/// Baodai (Precious Belt) Bridge: 316.8 m granite 53-arch bridge separating Grand Canal & Tantai Lake.
pub(super) fn baodai_bridge(s: &mut Site) {
    let ming = s.phase != Some("tang");
    let total_l = 316.8_f32;
    let width = if ming { 5.4_f32 } else { 4.2_f32 };
    let arches = s.steps(53, 27, 13);
    let span = total_l / arches as f32;
    let deck_low = if ming { 3.2_f32 } else { 2.4_f32 };
    let hump = if ming { 3.6_f32 } else { 1.4_f32 };
    for i in 0..arches {
        let x = -total_l * 0.5 + (i as f32 + 0.5) * span;
        let dist_mid = (x / 22.0).abs();
        let arch_rise = if dist_mid < 1.2 {
            hump * (1.0 - (dist_mid / 1.2).powi(2)).max(0.0)
        } else {
            0.0
        };
        let deck_y = deck_low + arch_rise;
        // Pier resting at datum leaving open water archways beneath the deck.
        s.block(GRANITE, [x - span * 0.46, 0.0, 0.95, width], 0.0, deck_y);
        s.block(GRANITE, [x, 0.0, span, width], deck_y - 0.85, deck_y);
        if s.near() {
            for sign in [-1.0, 1.0] {
                s.block(
                    GRANITE,
                    [x, sign * (width * 0.5 - 0.25), span, 0.45],
                    deck_y,
                    deck_y + 0.85,
                );
            }
        }
    }
    s.block(
        GRANITE,
        [total_l * 0.5 - 0.5, 0.0, 1.0, width],
        0.0,
        deck_low,
    );
    if ming {
        // North-end stone pavilion and commemorative stele base.
        s.block(GRANITE, [-total_l * 0.46, -6.5, 7.0, 7.0], 0.0, 3.0);
        s.taper(
            SLATE,
            [-total_l * 0.46, -6.5, 8.2, 8.2],
            6.4,
            9.0,
            [0.4, 0.4],
        );
    }
}

/// Hanshan Temple & Maple Bridge: Liang founding (519), Qing rebuild (1906), Puming Pagoda (1995).
pub(super) fn hanshan_temple(s: &mut Site) {
    s.block(GRASS, [0.0, 0.0, 144.0, 104.0], 0.0, 0.65);
    let wall = if s.phase == Some("early") {
        PLASTER
    } else {
        OCHRE
    };
    wall_ring(s, [4.0, 0.0, 126.0, 92.0], 0.65, 3.8, 1.3, wall);
    jiangnan_hall(s, [-6.0, 4.0, 36.0, 18.0], 0.65, 7.2, wall);
    jiangnan_hall(s, [-6.0, 32.0, 22.0, 12.0], 0.65, 5.2, wall);
    // Bell pavilion inside the southern courtyard.
    s.block(RED, [26.0, 22.0, 9.0, 9.0], 0.65, 6.2);
    s.taper(SLATE, [26.0, 22.0, 13.0, 13.0], 6.2, 9.8, [0.5, 0.5]);
    // Single-arch stone Maple Bridge outline at the western gate edge.
    s.block(GRANITE, [-66.0, 10.0, 12.0, 6.0], 0.65, 3.2);
    grove(s, 14, |t| [-48.0 + 104.0 * t, -34.0], 0.65, 9.5);
    if s.phase.is_none() {
        // 1995 five-storey square wooden-style Puming Pagoda (42 m).
        let px = 42.0;
        let pz = -6.0;
        s.block(GRANITE, [px, pz, 16.0, 16.0], 0.65, 3.0);
        for i in 0..5 {
            let t = i as f32;
            let w = 11.4 - t * 1.15;
            let y0 = 3.0 + t * 6.2;
            s.block(PLASTER, [px, pz, w, w], y0, y0 + 4.4);
            s.taper(
                SLATE,
                [px, pz, w * 1.34, w * 1.34],
                y0 + 4.4,
                y0 + 6.2,
                [w * 0.72, w * 0.72],
            );
        }
        s.roundel(BRONZE, [px, pz], &[(1.6, 34.0), (0.6, 38.5), (0.0, 42.0)]);
    }
}
