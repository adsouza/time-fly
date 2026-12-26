//! Historic Beijing monuments (ranks 948–956): Lugou (Marco Polo) Bridge,
//! Tiananmen Gate, Tiananmen Square, Drum and Bell Towers, Beihai White Dagoba,
//! Yonghe Temple (Lama Temple), Old Summer Palace (Yuanmingyuan), Zhengyangmen
//! (Qianmen), and Ming Tombs Changling.
//!
//! Coordinates follow `world/mod.rs`: `[x, z, length, width]` in metres, where
//! `+x` points along `yaw_deg` (north when `yaw_deg == 0`) and `+z` across it
//! (east when `yaw_deg == 0`).
use super::parks::grove;
use super::*;

const CRIMSON: Colour = [148, 42, 34];
const IMPERIAL_YELLOW: Colour = [214, 168, 52];
const GREEN_TILE: Colour = [68, 118, 82];
const GREY_BRICK: Colour = [116, 118, 120];
const GREY_TILE: Colour = [66, 70, 76];
const MARBLE: Colour = [226, 224, 216];
const GRANITE: Colour = [164, 160, 152];
const TIMBER: Colour = [86, 52, 36];
const GOLD: Colour = [208, 174, 78];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "lugou-bridge" => lugou_bridge(s),
        "tiananmen-gate" => tiananmen_gate(s),
        "tiananmen-square" => tiananmen_square(s),
        "beijing-drum-and-bell-towers" => drum_and_bell_towers(s),
        "beihai-white-dagoba" => beihai_white_dagoba(s),
        "yonghe-temple" => yonghe_temple(s),
        "old-summer-palace" => old_summer_palace(s),
        "zhengyangmen" => zhengyangmen(s),
        "ming-tombs-changling" => ming_tombs_changling(s),
        _ => return None,
    }
    Some(())
}

struct HallSpec {
    at: [f32; 2],
    size: [f32; 2],
    y0: f32,
    wall_h: f32,
    roof_h: f32,
    wall: Colour,
    roof: Colour,
    double_eave: bool,
}

/// A Chinese timber-and-brick hall with double or single glazed eaves.
fn palace_hall(s: &mut Site, h: HallSpec) {
    let [x, z] = h.at;
    let [l, w] = h.size;
    s.block(h.wall, [x, z, l, w], h.y0, h.y0 + h.wall_h);
    if h.double_eave {
        let mid = h.y0 + h.wall_h * 0.56;
        s.taper(h.roof, [x, z, l + 5.0, w + 5.0], mid, mid + 2.6, [1.8, 1.8]);
        s.block(
            h.wall,
            [x, z, l * 0.88, w * 0.88],
            mid + 2.0,
            h.y0 + h.wall_h,
        );
    }
    s.taper(
        h.roof,
        [x, z, l + 4.4, w + 4.4],
        h.y0 + h.wall_h,
        h.y0 + h.wall_h + h.roof_h,
        [l * 0.45, 0.8],
    );
    if s.near() {
        s.block(
            GOLD,
            [x, z, l * 0.52, 0.8],
            h.y0 + h.wall_h + h.roof_h,
            h.y0 + h.wall_h + h.roof_h + 0.7,
        );
    }
}

/// Rank 958: Lugou (Marco Polo) Bridge — 1192 Jin 11-arch stone bridge,
/// restored with imperial stele pavilions in 1698.
fn lugou_bridge(s: &mut Site) {
    let qing = s.phase == Some("qing");
    // Yongding River bed strip beneath the 11 arches.
    s.block(WATER, [0.0, 0.0, 268.0, 24.0], 0.0, 0.6);
    // Stone bridge piers and 11 low arches across the span.
    for i in 0..12 {
        let x = -121.0 + i as f32 * 22.0;
        s.block(GRANITE, [x, 0.0, 5.2, 11.2], 0.4, 6.2);
    }
    // Bridge deck & marble lion balustrades.
    s.block(GRANITE, [0.0, 0.0, 266.0, 9.4], 5.6, 7.6);
    for side in [-1.0_f32, 1.0] {
        s.block(MARBLE, [0.0, side * 4.3, 266.0, 0.7], 7.6, 8.9);
        if s.near() {
            for k in 0..18 {
                let x = -119.0 + k as f32 * 14.0;
                s.block(MARBLE, [x, side * 4.3, 0.75, 0.75], 8.9, 9.9);
            }
        }
    }
    if qing {
        for x in [-127.0_f32, 127.0] {
            s.block(MARBLE, [x, 0.0, 7.0, 7.0], 0.0, 7.6);
            s.block(CRIMSON, [x, 0.0, 5.4, 5.4], 7.6, 12.0);
            s.taper(IMPERIAL_YELLOW, [x, 0.0, 7.6, 7.6], 12.0, 15.8, [0.4, 0.4]);
        }
    }
}

/// Rank 959: Tiananmen Gate — 1420 Ming Chengtianmen, rebuilt as Qing
/// Tiananmen in 1651 over the Outer Golden Water River and marble bridges.
fn tiananmen_gate(s: &mut Site) {
    let qing = s.phase != Some("ming");
    // Plaza ground & Outer Golden Water River along the southern face (-x).
    s.block(GRANITE, [0.0, 0.0, 94.0, 136.0], 0.0, 0.6);
    s.block(WATER, [-34.0, 0.0, 15.0, 134.0], 0.6, 0.9);
    // Five white marble Golden Water Bridges.
    for z in [-44.0_f32, -22.0, 0.0, 22.0, 44.0] {
        s.block(MARBLE, [-34.0, z, 19.0, 5.2], 0.7, 2.3);
    }
    // Twin marble huabiao columns flanking the central bridge.
    if s.near() {
        for z in [-11.5_f32, 11.5] {
            s.roundel(MARBLE, [-21.0, z], &[(0.8, 0.6), (0.65, 9.6), (0.3, 10.6)]);
        }
    }
    // Crimson terraced base with five arched gateway openings.
    let base_h = if qing { 12.0 } else { 10.2 };
    let base_w = if qing { 102.0 } else { 78.0 };
    s.block(CRIMSON, [10.0, 0.0, 32.0, base_w], 0.6, base_h);
    for z in [-30.0_f32, -15.0, 0.0, 15.0, 30.0] {
        s.block(DARK, [-5.9, z, 0.8, 4.4], 0.6, 6.2);
    }
    s.block(
        MARBLE,
        [10.0, 0.0, 32.8, base_w + 1.0],
        base_h - 0.6,
        base_h + 0.6,
    );
    // Superstructure gatehouse hall.
    if qing {
        palace_hall(
            s,
            HallSpec {
                at: [10.0, 0.0],
                size: [20.0, 62.0],
                y0: base_h + 0.6,
                wall_h: 12.8,
                roof_h: 9.3,
                wall: CRIMSON,
                roof: IMPERIAL_YELLOW,
                double_eave: true,
            },
        );
    } else {
        palace_hall(
            s,
            HallSpec {
                at: [10.0, 0.0],
                size: [16.0, 46.0],
                y0: base_h + 0.6,
                wall_h: 10.2,
                roof_h: 7.4,
                wall: CRIMSON,
                roof: IMPERIAL_YELLOW,
                double_eave: false,
            },
        );
    }
}

/// Rank 960: Tiananmen Square — Monument to the People's Heroes (1958),
/// flanking Great Hall of the People & National Museum (1959), and Mao Hall (1977).
fn tiananmen_square(s: &mut Site) {
    let monument_only = s.phase == Some("monument");
    let has_mao = s.phase.is_none();
    // Vast granite-paved square.
    s.block(GRANITE, [0.0, 0.0, 336.0, 436.0], 0.0, 0.6);
    // Monument to the People's Heroes (38 m obelisk).
    s.block(MARBLE, [28.0, 0.0, 26.0, 26.0], 0.6, 4.8);
    s.block(GRANITE, [28.0, 0.0, 12.0, 12.0], 4.8, 8.6);
    s.taper(GRANITE, [28.0, 0.0, 6.2, 6.2], 8.6, 36.2, [1.8, 1.8]);
    s.taper(MARBLE, [28.0, 0.0, 4.6, 4.6], 36.2, 38.0, [0.6, 0.6]);
    if monument_only {
        return;
    }
    // Great Hall of the People (west, -z).
    s.block(PALE, [0.0, -172.0, 236.0, 74.0], 0.6, 32.0);
    s.colonnade(MARBLE, [0.0, -134.0, 96.0], 0.0, 26.0, 12, 2.2);
    s.block(IMPERIAL_YELLOW, [0.0, -172.0, 240.0, 78.0], 32.0, 35.0);
    // National Museum of China (east, +z).
    s.block(PALE, [0.0, 172.0, 236.0, 74.0], 0.6, 31.0);
    s.colonnade(MARBLE, [0.0, 134.0, 88.0], 0.0, 25.0, 11, 2.1);
    s.block(IMPERIAL_YELLOW, [0.0, 172.0, 240.0, 78.0], 31.0, 34.0);
    // Chairman Mao Memorial Hall (south, -x, added 1977).
    if has_mao {
        s.block(MARBLE, [-108.0, 0.0, 78.0, 96.0], 0.6, 6.2);
        s.block(PALE, [-108.0, 0.0, 58.0, 76.0], 6.2, 27.6);
        s.block(IMPERIAL_YELLOW, [-108.0, 0.0, 68.0, 86.0], 27.6, 33.6);
    }
}

/// Rank 961: Beijing Drum and Bell Towers — Yuan Qizhenglou (1272), Ming twin
/// towers (1420), and Qing Qianlong fireproof masonry Bell Tower (1747).
fn drum_and_bell_towers(s: &mut Site) {
    let yuan = s.phase == Some("yuan");
    let qing = s.phase.is_none();
    s.block(GRANITE, [0.0, 0.0, 176.0, 86.0], 0.0, 0.6);
    // Drum Tower (south, -x).
    let d_h = if yuan { 18.0 } else { 22.0 };
    s.block(CRIMSON, [-48.0, 0.0, 34.0, 54.0], 0.6, d_h);
    s.block(MARBLE, [-48.0, 0.0, 35.0, 55.0], d_h - 0.6, d_h + 0.6);
    palace_hall(
        s,
        HallSpec {
            at: [-48.0, 0.0],
            size: [24.0, 44.0],
            y0: d_h + 0.6,
            wall_h: 14.0,
            roof_h: if yuan { 8.0 } else { 10.1 },
            wall: CRIMSON,
            roof: GREY_TILE,
            double_eave: !yuan,
        },
    );
    if yuan {
        return;
    }
    // Bell Tower (north, +x).
    let (wall, roof, h_top) = if qing {
        (GREY_BRICK, GREEN_TILE, 12.1)
    } else {
        (TIMBER, GREY_TILE, 9.6)
    };
    s.block(wall, [48.0, 0.0, 28.0, 34.0], 0.6, 22.0);
    s.block(DARK, [33.9, 0.0, 0.8, 4.8], 0.6, 8.2);
    palace_hall(
        s,
        HallSpec {
            at: [48.0, 0.0],
            size: [22.0, 26.0],
            y0: 22.0,
            wall_h: 13.2,
            roof_h: h_top,
            wall,
            roof,
            double_eave: true,
        },
    );
}

/// Rank 962: Beihai Park White Dagoba — Jin Taiye Lake / Qionghua Island (1179)
/// crowned by the 35.9 m Tibetan-style White Dagoba (*Baita*) since 1651.
fn beihai_white_dagoba(s: &mut Site) {
    let jin = s.phase == Some("jin");
    s.block(WATER, [0.0, 0.0, 218.0, 218.0], 0.0, 0.6);
    // Qionghua (Jade Flower) Island hill rising above the lake.
    s.turn(
        GRASS,
        [0.0, 0.0],
        &[(78.0, 0.4), (58.0, 12.0), (34.0, 22.0)],
    );
    // Stone bridge connecting the island to the south shore.
    s.block(MARBLE, [-78.0, 0.0, 62.0, 8.0], 0.5, 2.2);
    grove(
        s,
        16,
        |t| {
            let d = Vec2::from_angle(TAU * t) * 48.0;
            [d.x, d.y]
        },
        10.0,
        14.0,
    );
    // Southern slope temple hall (Yong'an Temple).
    palace_hall(
        s,
        HallSpec {
            at: [-28.0, 0.0],
            size: [14.0, 26.0],
            y0: 14.0,
            wall_h: 7.5,
            roof_h: 4.5,
            wall: CRIMSON,
            roof: IMPERIAL_YELLOW,
            double_eave: false,
        },
    );
    if jin {
        palace_hall(
            s,
            HallSpec {
                at: [0.0, 0.0],
                size: [18.0, 22.0],
                y0: 22.0,
                wall_h: 8.5,
                roof_h: 5.5,
                wall: CRIMSON,
                roof: IMPERIAL_YELLOW,
                double_eave: false,
            },
        );
        return;
    }
    // 1651 Tibetan-style White Dagoba (Baita) on the summit (22 + 35.9 = 57.9 m).
    s.block(MARBLE, [0.0, 0.0, 24.0, 24.0], 22.0, 27.0);
    s.roundel(
        WHITE,
        [0.0, 0.0],
        &[
            (9.2, 27.0),
            (10.0, 34.0),
            (9.4, 41.0),
            (5.2, 46.5),
            (3.6, 51.0),
        ],
    );
    s.roundel(GOLD, [0.0, 0.0], &[(2.4, 51.0), (1.4, 55.2), (0.3, 57.9)]);
}

/// Rank 963: Yonghe Temple (Lama Temple) — Prince Yong's mansion (1694)
/// converted to an imperial yellow-roofed Tibetan Buddhist lamasery (1744).
fn yonghe_temple(s: &mut Site) {
    let mansion = s.phase == Some("mansion");
    let roof = if mansion { GREEN_TILE } else { IMPERIAL_YELLOW };
    s.block(GRANITE, [0.0, 0.0, 276.0, 96.0], 0.0, 0.6);
    for x in [-132.0_f32, 132.0] {
        s.block(CRIMSON, [x, 0.0, 2.2, 92.0], 0.6, 5.2);
    }
    for z in [-46.0_f32, 46.0] {
        s.block(CRIMSON, [0.0, z, 266.0, 2.2], 0.6, 5.2);
    }
    // Axial halls descending north (+x) to south (-x).
    for (x, l, w, wh, rh, dbl) in [
        (-96.0_f32, 16.0, 38.0, 7.2, 4.5, false),
        (-42.0, 20.0, 44.0, 8.8, 5.6, false),
        (18.0, 24.0, 48.0, 10.6, 6.8, true),
        (82.0, 22.0, 42.0, 15.0, 10.4, true),
    ] {
        palace_hall(
            s,
            HallSpec {
                at: [x, 0.0],
                size: [l, w],
                y0: 0.6,
                wall_h: wh,
                roof_h: rh,
                wall: CRIMSON,
                roof,
                double_eave: dbl,
            },
        );
    }
    // Flanking Drum and Bell pavilions.
    if !mansion {
        for z in [-28.0_f32, 28.0] {
            palace_hall(
                s,
                HallSpec {
                    at: [-12.0, z],
                    size: [10.0, 10.0],
                    y0: 0.6,
                    wall_h: 7.2,
                    roof_h: 4.2,
                    wall: CRIMSON,
                    roof: IMPERIAL_YELLOW,
                    double_eave: false,
                },
            );
        }
    }
}

/// Rank 964: Old Summer Palace (Yuanmingyuan) — Qing garden (1709), Baroque
/// Xiyanglou palaces (1759), and burned Dashuifa marble ruins (1860).
fn old_summer_palace(s: &mut Site) {
    let garden = s.phase == Some("garden");
    let ruined = s.phase == Some("ruined");
    s.block(GRASS, [0.0, 0.0, 136.0, 216.0], 0.0, 0.6);
    s.block(WATER, [-16.0, 0.0, 48.0, 168.0], 0.6, 0.9);
    if garden {
        palace_hall(
            s,
            HallSpec {
                at: [36.0, 0.0],
                size: [18.0, 42.0],
                y0: 0.6,
                wall_h: 8.0,
                roof_h: 5.2,
                wall: CRIMSON,
                roof: IMPERIAL_YELLOW,
                double_eave: false,
            },
        );
        grove(
            s,
            14,
            |t| [18.0 + (t * 5.0).sin() * 20.0, -90.0 + t * 180.0],
            0.6,
            12.0,
        );
        return;
    }
    if ruined {
        // Standing broken Baroque marble archway of Dashuifa & fallen columns.
        for z in [-14.0_f32, 14.0] {
            s.block(MARBLE, [34.0, z, 5.2, 14.0], 0.6, 14.5);
        }
        s.block(MARBLE, [34.0, 0.0, 5.2, 16.0], 11.2, 15.8);
        s.block(MARBLE, [34.0, -48.0, 16.0, 32.0], 0.6, 4.2);
        s.block(MARBLE, [34.0, 52.0, 18.0, 34.0], 0.6, 3.6);
        for (x, z, h) in [(22.0_f32, -26.0, 5.4), (20.0, 28.0, 6.8), (44.0, 22.0, 7.6)] {
            s.block(MARBLE, [x, z, 2.0, 2.0], 0.6, h);
        }
        return;
    }
    // Intact Xiyanglou Baroque marble palace & fountain basin.
    s.block(MARBLE, [36.0, 0.0, 28.0, 86.0], 0.6, 16.5);
    s.colonnade(WHITE, [21.5, 0.0, 64.0], 0.0, 13.5, 10, 1.4);
    s.block(GREY_TILE, [36.0, 0.0, 31.0, 89.0], 16.5, 20.4);
    s.roundel(WHITE, [36.0, 0.0], &[(9.0, 20.4), (7.5, 25.0), (1.0, 28.5)]);
}

/// Rank 965: Zhengyangmen (Qianmen) — Ming Inner City main south gate with
/// gatehouse tower, semicircular barbican, and archery tower; damaged 1900;
/// barbican removed 1915.
fn zhengyangmen(s: &mut Site) {
    let ruined = s.phase == Some("ruined");
    let modern = s.phase.is_none();
    s.block(GRANITE, [0.0, 0.0, 136.0, 86.0], 0.0, 0.6);
    // Main northern gatehouse platform (+x).
    s.block(GREY_BRICK, [42.0, 0.0, 24.0, 52.0], 0.6, 14.5);
    // Southern Archery Tower platform (-x).
    s.block(GREY_BRICK, [-42.0, 0.0, 20.0, 48.0], 0.6, 13.5);
    if !ruined {
        palace_hall(
            s,
            HallSpec {
                at: [42.0, 0.0],
                size: [18.0, 40.0],
                y0: 14.5,
                wall_h: 15.5,
                roof_h: 12.0,
                wall: CRIMSON,
                roof: GREY_TILE,
                double_eave: true,
            },
        );
        palace_hall(
            s,
            HallSpec {
                at: [-42.0, 0.0],
                size: [15.0, 38.0],
                y0: 13.5,
                wall_h: 14.0,
                roof_h: 10.5,
                wall: GREY_BRICK,
                roof: GREY_TILE,
                double_eave: true,
            },
        );
    }
    // Semicircular barbican (wengcheng) existed 1420–1915.
    if !modern {
        for z in [-28.0_f32, 28.0] {
            s.block(GREY_BRICK, [0.0, z, 68.0, 7.5], 0.6, 13.5);
        }
    }
}

/// Rank 966: Ming Tombs Changling — Yongle Emperor's mausoleum (1424) with
/// Ling'en Hall on a three-tier marble terrace, Soul Tower, and wooded tumulus.
fn ming_tombs_changling(s: &mut Site) {
    s.block(GRANITE, [0.0, 0.0, 316.0, 156.0], 0.0, 0.6);
    // Crimson enclosure wall.
    for x in [-154.0_f32, 154.0] {
        s.block(CRIMSON, [x, 0.0, 2.4, 148.0], 0.6, 5.8);
    }
    for z in [-74.0_f32, 74.0] {
        s.block(CRIMSON, [0.0, z, 310.0, 2.4], 0.6, 5.8);
    }
    // Ling'en Gate (south, -x).
    palace_hall(
        s,
        HallSpec {
            at: [-118.0, 0.0],
            size: [14.0, 42.0],
            y0: 0.6,
            wall_h: 7.5,
            roof_h: 5.0,
            wall: CRIMSON,
            roof: IMPERIAL_YELLOW,
            double_eave: false,
        },
    );
    // Three-tier white marble terrace & Ling'en Hall.
    for i in 0..3 {
        let inset = i as f32 * 4.5;
        let y = 0.6 + i as f32 * 1.4;
        s.block(MARBLE, [-42.0, 0.0, 44.0 - inset, 82.0 - inset], y, y + 1.4);
    }
    palace_hall(
        s,
        HallSpec {
            at: [-42.0, 0.0],
            size: [28.0, 66.0],
            y0: 4.8,
            wall_h: 12.2,
            roof_h: 10.5,
            wall: CRIMSON,
            roof: IMPERIAL_YELLOW,
            double_eave: true,
        },
    );
    // Soul Tower (Minglou) and wooded circular tumulus (Baocheng).
    s.block(CRIMSON, [36.0, 0.0, 22.0, 24.0], 0.6, 12.0);
    palace_hall(
        s,
        HallSpec {
            at: [36.0, 0.0],
            size: [15.0, 15.0],
            y0: 12.0,
            wall_h: 7.0,
            roof_h: 6.2,
            wall: CRIMSON,
            roof: IMPERIAL_YELLOW,
            double_eave: true,
        },
    );
    s.turn(
        GRASS,
        [96.0, 0.0],
        &[(48.0, 0.6), (42.0, 14.0), (24.0, 24.0)],
    );
}
