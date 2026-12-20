//! Historic Hanoi monuments (ranks 958–967):
//! Cổ Loa Citadel, Imperial Citadel of Thăng Long, Temple of Literature (Văn Miếu),
//! One Pillar Pagoda, Trấn Quốc Pagoda, Hoàn Kiếm Lake & Turtle Tower, St. Joseph's Cathedral
//! (replacing Báo Thiên Pagoda), Long Biên Bridge, Hanoi Opera House, and Ho Chi Minh Mausoleum.
use super::*;

const EARTH: Colour = [152, 128, 94];
const LATERITE: Colour = [148, 86, 64];
const BRICK_OLD: Colour = [166, 94, 72];
const TILE_TERRACOTTA: Colour = [156, 74, 52];
const YELLOW_WASH: Colour = [218, 192, 122];
const WHITE_STONE: Colour = [228, 224, 214];
const GRANITE: Colour = [138, 136, 132];
const GRANITE_DARK: Colour = [82, 82, 84];
const STEEL: Colour = [104, 102, 98];
const TIMBER: Colour = [96, 62, 42];
const VERMILION: Colour = [176, 48, 38];
const WATER: Colour = [44, 104, 122];
const GRASS: Colour = [76, 114, 58];
const SLATE: Colour = [78, 86, 96];

struct HallSpec {
    at: [f32; 2],
    size: [f32; 2],
    y0: f32,
    wall_h: f32,
    roof_h: f32,
    wall: Colour,
    roof: Colour,
}

fn viet_hall(s: &mut Site, spec: HallSpec) {
    let [x, z] = spec.at;
    let [l, w] = spec.size;
    let y1 = spec.y0 + spec.wall_h;
    s.block(spec.wall, [x, z, l, w], spec.y0, y1);
    s.taper(
        spec.roof,
        [x, z, l + 2.6, w + 2.6],
        y1,
        y1 + spec.roof_h,
        [l * 0.65, w * 0.16],
    );
}

fn flag_tower(s: &mut Site, x: f32, z: f32) {
    s.block(BRICK_OLD, [x, z, 28.0, 28.0], 0.6, 5.2);
    s.block(BRICK_OLD, [x, z, 20.0, 20.0], 5.2, 10.6);
    s.block(BRICK_OLD, [x, z, 13.0, 13.0], 10.6, 16.0);
    s.roundel(
        YELLOW_WASH,
        [x, z],
        &[(4.8, 16.0), (4.2, 26.8), (3.4, 29.0)],
    );
    s.block(SLATE, [x, z, 0.7, 0.7], 29.0, 33.4);
}

/// Rank 958: Cổ Loa Citadel — spiral triple-ring rammed-earth Âu Lạc capital (257 BCE).
fn co_loa_citadel(s: &mut Site) {
    let intact = s.phase != Some("weathered");
    let h = if intact { 12.0 } else { 7.5 };
    s.block(GRASS, [0.0, 0.0, 272.0, 272.0], 0.0, 0.6);
    for (r, thick, mul) in [
        (116.0_f32, 14.0, 0.92),
        (76.0, 12.0, 1.0),
        (38.0, 10.0, 0.85),
    ] {
        let top = h * mul;
        s.turn(WATER, [0.0, 0.0], &[(r + 12.0, 0.6), (r + 5.0, 0.72)]);
        for side in [-1.0_f32, 1.0] {
            s.block(EARTH, [side * r, 0.0, thick, r * 2.0], 0.6, top);
            s.block(EARTH, [0.0, side * r, r * 2.0, thick], 0.6, top);
        }
    }
    if intact {
        viet_hall(
            s,
            HallSpec {
                at: [0.0, 0.0],
                size: [18.0, 12.0],
                y0: 0.6,
                wall_h: 5.0,
                roof_h: 4.5,
                wall: TIMBER,
                roof: TILE_TERRACOTTA,
            },
        );
    }
}

/// Rank 959: Imperial Citadel of Thăng Long — Đoan Môn, Kính Thiên Palace, Flag Tower & Cửa Bắc.
fn thang_long_imperial_citadel(s: &mut Site) {
    let ly = s.phase == Some("ly");
    let nguyen = s.phase == Some("nguyen");
    s.block(GRASS, [0.0, 0.0, 214.0, 174.0], 0.0, 0.6);
    // Đoan Môn (south gate) surviving across all stages.
    s.block(YELLOW_WASH, [-58.0, 0.0, 16.0, 56.0], 0.6, 8.6);
    viet_hall(
        s,
        HallSpec {
            at: [-58.0, 0.0],
            size: [12.0, 34.0],
            y0: 8.6,
            wall_h: 5.4,
            roof_h: 5.2,
            wall: YELLOW_WASH,
            roof: TILE_TERRACOTTA,
        },
    );
    if ly || nguyen {
        // Kính Thiên main palace hall on stone dragon terrace.
        s.block(WHITE_STONE, [14.0, 0.0, 36.0, 52.0], 0.6, 3.2);
        viet_hall(
            s,
            HallSpec {
                at: [14.0, 0.0],
                size: [28.0, 44.0],
                y0: 3.2,
                wall_h: 8.5,
                roof_h: 7.8,
                wall: BRICK_OLD,
                roof: TILE_TERRACOTTA,
            },
        );
    } else {
        // Surviving dragon steps & terrace after 1894 French demolition.
        s.block(WHITE_STONE, [14.0, 0.0, 36.0, 52.0], 0.6, 3.2);
    }
    if !ly {
        // 1812 Nguyễn Flag Tower (Cột Cờ, 33.4 m) and Cửa Bắc north gate.
        flag_tower(s, -86.0, -52.0);
        s.block(BRICK_OLD, [78.0, 0.0, 16.0, 44.0], 0.6, 9.2);
        viet_hall(
            s,
            HallSpec {
                at: [78.0, 0.0],
                size: [11.0, 20.0],
                y0: 9.2,
                wall_h: 4.6,
                roof_h: 4.0,
                wall: YELLOW_WASH,
                roof: TILE_TERRACOTTA,
            },
        );
    }
}

/// Rank 960: Temple of Literature (Văn Miếu – Quốc Tử Giám) — 5 courtyards & Khuê Văn Các.
fn temple_of_literature(s: &mut Site) {
    let nguyen = s.phase != Some("ly");
    s.block(GRANITE, [0.0, 0.0, 214.0, 84.0], 0.0, 0.6);
    for z in [-40.0_f32, 40.0] {
        s.block(LATERITE, [0.0, z, 210.0, 2.0], 0.6, 3.8);
    }
    for x in [-104.0_f32, 104.0] {
        s.block(LATERITE, [x, 0.0, 2.0, 82.0], 0.6, 3.8);
    }
    // Well of Heavenly Clarity (Thiên Quang Tinh).
    s.block(WATER, [4.0, 0.0, 32.0, 32.0], 0.6, 0.9);
    // Đại Thành main sanctuary hall.
    viet_hall(
        s,
        HallSpec {
            at: [58.0, 0.0],
            size: [22.0, 42.0],
            y0: 0.6,
            wall_h: 6.4,
            roof_h: 5.5,
            wall: TIMBER,
            roof: TILE_TERRACOTTA,
        },
    );
    // Entrance gate (Văn Miếu Môn).
    viet_hall(
        s,
        HallSpec {
            at: [-90.0, 0.0],
            size: [10.0, 24.0],
            y0: 0.6,
            wall_h: 5.2,
            roof_h: 4.0,
            wall: YELLOW_WASH,
            roof: TILE_TERRACOTTA,
        },
    );
    // 1805 Khuê Văn Các pavilion.
    if nguyen {
        s.block(WHITE_STONE, [-26.0, 0.0, 10.0, 10.0], 0.6, 5.4);
        viet_hall(
            s,
            HallSpec {
                at: [-26.0, 0.0],
                size: [8.4, 8.4],
                y0: 5.4,
                wall_h: 4.4,
                roof_h: 4.2,
                wall: VERMILION,
                roof: TILE_TERRACOTTA,
            },
        );
    }
}

/// Rank 961: One Pillar Pagoda (Chùa Một Cột) — lotus shrine over square pond.
fn one_pillar_pagoda(s: &mut Site) {
    let ruined = s.phase == Some("ruined");
    s.block(WATER, [0.0, 0.0, 34.0, 34.0], 0.0, 0.6);
    s.block(
        WHITE_STONE,
        [0.0, 0.0, 2.6, 2.6],
        0.6,
        if ruined { 2.5 } else { 5.0 },
    );
    if !ruined {
        s.block(TIMBER, [0.0, 0.0, 7.6, 7.6], 5.0, 8.0);
        s.taper(TILE_TERRACOTTA, [0.0, 0.0, 9.6, 9.6], 8.0, 10.5, [2.0, 2.0]);
    }
}

/// Rank 962: Trấn Quốc Pagoda — West Lake islet and 11-tier terracotta stupa (1615).
fn tran_quoc_pagoda(s: &mut Site) {
    s.block(WATER, [0.0, 0.0, 80.0, 48.0], 0.0, 0.6);
    s.block(GRANITE, [6.0, 0.0, 52.0, 34.0], 0.6, 1.4);
    s.block(GRANITE, [-28.0, 0.0, 22.0, 5.0], 0.6, 1.4);
    viet_hall(
        s,
        HallSpec {
            at: [18.0, 0.0],
            size: [14.0, 22.0],
            y0: 1.4,
            wall_h: 5.0,
            roof_h: 3.8,
            wall: YELLOW_WASH,
            roof: TILE_TERRACOTTA,
        },
    );
    // 11-tier hexagonal brick stupa rising to 16.0 m.
    for tier in 0..11 {
        let t = tier as f32;
        let w = 5.4 - t * 0.28;
        let y0 = 1.4 + t * 1.24;
        s.block(BRICK_OLD, [-6.0, 0.0, w, w], y0, y0 + 1.24);
    }
    s.roundel(WHITE_STONE, [-6.0, 0.0], &[(0.8, 15.04), (0.2, 16.0)]);
}

/// Rank 963: Hoàn Kiếm Lake islets — Ngọc Sơn Temple, Thê Húc Bridge, and Turtle Tower.
fn hoan_kiem_turtle_tower(s: &mut Site) {
    let early = s.phase == Some("early");
    let has_tower = s.phase == Some("tower");
    s.block(WATER, [0.0, 0.0, 156.0, 76.0], 0.0, 0.6);
    // South islet (Tháp Rùa) and north islet (Ngọc Sơn).
    s.turn(GRASS, [-40.0, 0.0], &[(16.0, 0.6), (12.0, 1.6)]);
    s.turn(GRASS, [44.0, 0.0], &[(22.0, 0.6), (16.0, 1.8)]);
    if !early {
        // 1865 Thê Húc red wooden arched bridge & Ngọc Sơn Temple.
        s.block(VERMILION, [44.0, -24.0, 5.2, 24.0], 1.2, 3.0);
        viet_hall(
            s,
            HallSpec {
                at: [44.0, 0.0],
                size: [14.0, 18.0],
                y0: 1.8,
                wall_h: 5.2,
                roof_h: 4.5,
                wall: YELLOW_WASH,
                roof: TILE_TERRACOTTA,
            },
        );
    } else {
        s.block(GRASS, [44.0, 0.0, 10.0, 10.0], 1.8, 8.5);
    }
    if has_tower {
        // 1886 3-tier Turtle Tower (Tháp Rùa, 12.0 m).
        s.block(WHITE_STONE, [-40.0, 0.0, 8.8, 6.2], 1.6, 5.2);
        s.block(WHITE_STONE, [-40.0, 0.0, 6.8, 4.8], 5.2, 8.4);
        s.block(WHITE_STONE, [-40.0, 0.0, 4.8, 3.6], 8.4, 10.6);
        s.taper(
            TILE_TERRACOTTA,
            [-40.0, 0.0, 5.6, 4.2],
            10.6,
            12.0,
            [2.0, 1.0],
        );
    }
}

/// Rank 964: St. Joseph's Cathedral (1886) replacing the Lý Báo Thiên Pagoda (1057–1883).
fn st_josephs_cathedral(s: &mut Site) {
    if s.phase == Some("pagoda") {
        s.block(GRANITE, [0.0, 0.0, 40.0, 40.0], 0.0, 0.6);
        for tier in 0..10 {
            let t = tier as f32;
            let w = 11.0 - t * 0.72;
            let y0 = 0.6 + t * 2.5;
            s.block(BRICK_OLD, [0.0, 0.0, w, w], y0, y0 + 2.5);
        }
        s.roundel(YELLOW_WASH, [0.0, 0.0], &[(1.6, 25.6), (0.3, 28.0)]);
        return;
    }
    // Twin-tower Neo-Gothic granite cathedral (31.5 m).
    s.block(GRANITE, [0.0, 0.0, 66.0, 38.0], 0.0, 0.6);
    s.block(GRANITE, [-4.0, 0.0, 48.0, 22.0], 0.6, 17.5);
    s.taper(SLATE, [-4.0, 0.0, 49.0, 23.0], 17.5, 22.0, [48.0, 1.2]);
    for z in [-8.4_f32, 8.4] {
        s.block(GRANITE, [22.0, z, 8.0, 8.0], 0.6, 29.0);
        s.taper(SLATE, [22.0, z, 8.4, 8.4], 29.0, 31.5, [0.6, 0.6]);
    }
}

/// Rank 965: Long Biên Bridge (1902) — historic French steel cantilever crossing over the Red River.
fn long_bien_bridge(s: &mut Site) {
    let damaged = s.phase == Some("damaged");
    s.block(STEEL, [0.0, 0.0, 632.0, 10.5], 8.2, 9.6);
    for i in 0..9 {
        let x = -280.0 + i as f32 * 70.0;
        s.block(GRANITE, [x, 0.0, 6.0, 14.0], 0.0, 8.8);
        if !(damaged && i == 4) {
            for z in [-4.4_f32, 4.4] {
                s.taper(STEEL, [x, z, 52.0, 0.9], 9.6, 22.0, [14.0, 0.9]);
            }
        }
    }
}

/// Rank 966: Hanoi Opera House (1911) — French Quarter Beaux-Arts landmark.
fn hanoi_opera_house(s: &mut Site) {
    s.block(GRANITE, [0.0, 0.0, 88.0, 60.0], 0.0, 0.8);
    s.block(YELLOW_WASH, [0.0, 0.0, 74.0, 44.0], 0.8, 19.5);
    s.colonnade(WHITE_STONE, [0.0, 23.0, 52.0], 0.8, 13.0, 8, 1.2);
    s.taper(SLATE, [0.0, 0.0, 76.0, 46.0], 19.5, 25.5, [54.0, 26.0]);
    s.roundel(SLATE, [4.0, 0.0], &[(11.5, 25.5), (9.5, 30.5), (1.0, 34.0)]);
}

/// Rank 967: Ho Chi Minh Mausoleum & Ba Đình Square (1945 square → 1975 granite mausoleum).
fn ho_chi_minh_mausoleum(s: &mut Site) {
    s.block(GRANITE, [0.0, 0.0, 86.0, 86.0], 0.0, 0.6);
    if s.phase == Some("square") {
        // 1945 Ba Đình Square review rostrum.
        s.block(WHITE_STONE, [0.0, 0.0, 12.0, 22.0], 0.6, 6.0);
        return;
    }
    // 1975 stepped grey granite mausoleum (21.6 m).
    s.block(GRANITE_DARK, [0.0, 0.0, 46.0, 46.0], 0.6, 4.2);
    s.block(GRANITE, [0.0, 0.0, 38.0, 38.0], 4.2, 6.0);
    s.colonnade(GRANITE, [0.0, 17.0, 32.0], 6.0, 15.6, 6, 1.4);
    s.colonnade(GRANITE, [0.0, -17.0, 32.0], 6.0, 15.6, 6, 1.4);
    s.block(GRANITE_DARK, [0.0, 0.0, 30.0, 30.0], 6.0, 16.0);
    s.block(GRANITE, [0.0, 0.0, 39.0, 39.0], 16.0, 19.2);
    s.taper(
        GRANITE_DARK,
        [0.0, 0.0, 36.0, 36.0],
        19.2,
        21.6,
        [24.0, 24.0],
    );
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "co-loa-citadel" => co_loa_citadel(s),
        "thang-long-imperial-citadel" => thang_long_imperial_citadel(s),
        "temple-of-literature-hanoi" => temple_of_literature(s),
        "one-pillar-pagoda" => one_pillar_pagoda(s),
        "tran-quoc-pagoda" => tran_quoc_pagoda(s),
        "hoan-kiem-turtle-tower" => hoan_kiem_turtle_tower(s),
        "st-josephs-cathedral-hanoi" => st_josephs_cathedral(s),
        "long-bien-bridge" => long_bien_bridge(s),
        "hanoi-opera-house" => hanoi_opera_house(s),
        "ho-chi-minh-mausoleum" => ho_chi_minh_mausoleum(s),
        _ => return None,
    }
    Some(())
}
