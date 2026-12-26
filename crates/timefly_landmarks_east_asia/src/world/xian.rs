//! Historic Xi'an (Chang'an) monuments (ranks 994–1003): Banpo Neolithic Village,
//! Han Weiyang Palace (Qiandian Hall), Tang Daming Palace (Hanyuan Hall),
//! Giant Wild Goose Pagoda, Small Wild Goose Pagoda, Huaqing Palace hot springs,
//! South Gate (Yongningmen), Drum Tower, Bell Tower, and Terracotta Warriors Pit 1 Hall.
use super::*;

const RAMMED_EARTH: Colour = [168, 142, 108];
const BRICK_GREY: Colour = [122, 120, 114];
const BRICK_OCHRE: Colour = [176, 138, 92];
const TILE_DARK: Colour = [52, 58, 62];
const TILE_JADE: Colour = [56, 98, 88];
const THATCH: Colour = [154, 128, 82];
const TIMBER_RED: Colour = [148, 46, 38];
const GOLD: Colour = [196, 162, 74];
const MARBLE: Colour = [224, 218, 206];
const CONCRETE_HALL: Colour = [196, 194, 186];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "banpo-neolithic-village" => banpo(s),
        "han-weiyang-palace" => weiyang_palace(s),
        "daming-palace" => daming_palace(s),
        "giant-wild-goose-pagoda" => giant_goose_pagoda(s),
        "small-wild-goose-pagoda" => small_wild_goose_pagoda(s),
        "huaqing-palace" => huaqing_palace(s),
        "xian-south-gate" => south_gate(s),
        "xian-drum-tower" => drum_tower(s),
        "xian-bell-tower" => bell_tower(s),
        "terracotta-warriors-museum" => terracotta_museum(s),
        _ => return None,
    }
    Some(())
}

struct SquarePagodaSpec {
    storeys: usize,
    base_w: f32,
    taper: f32,
    plinth_h: f32,
    body_h: f32,
    top_h: f32,
    wall: Colour,
    eave: Colour,
}

/// Square tapering Chinese masonry pagoda with projecting brick eaves at each storey.
fn square_pagoda(s: &mut Site, spec: SquarePagodaSpec) {
    let SquarePagodaSpec {
        storeys,
        base_w,
        taper,
        plinth_h,
        body_h,
        top_h,
        wall,
        eave,
    } = spec;
    s.block(
        BRICK_GREY,
        [0., 0., base_w * 1.45, base_w * 1.45],
        0.,
        plinth_h,
    );
    s.taper(
        MARBLE,
        [0., 0., base_w * 1.38, base_w * 1.38],
        plinth_h,
        plinth_h + 1.0,
        [base_w * 1.24, base_w * 1.24],
    );
    let y_start = plinth_h + 1.0;
    let tier_h = body_h / storeys as f32;
    let mut y = y_start;
    for i in 0..storeys {
        let t = i as f32 / storeys as f32;
        let w = base_w * (1.0 - taper * t);
        let next_w = base_w * (1.0 - taper * ((i + 1) as f32 / storeys as f32));
        let y_mid = y + tier_h * 0.78;
        let y_top = y + tier_h;
        s.taper(wall, [0., 0., w, w], y, y_mid, [w * 0.96, w * 0.96]);
        let ew = w * 1.18;
        s.taper(
            eave,
            [0., 0., ew, ew],
            y_mid - 0.15,
            y_mid + 0.45,
            [ew * 0.98, ew * 0.98],
        );
        s.taper(
            wall,
            [0., 0., ew * 0.96, ew * 0.96],
            y_mid + 0.45,
            y_top,
            [next_w, next_w],
        );
        if s.near() && tier_h >= 4.0 {
            let door_h = tier_h * 0.45;
            for side in [-1.0_f32, 1.0] {
                s.block(
                    DARK,
                    [0., side * w * 0.50, 2.0, 0.5],
                    y + 0.6,
                    y + 0.6 + door_h,
                );
                s.block(
                    DARK,
                    [side * w * 0.50, 0., 0.5, 2.0],
                    y + 0.6,
                    y + 0.6 + door_h,
                );
            }
        }
        y = y_top;
    }
    let cap_w = base_w * (1.0 - taper);
    if top_h > y + 0.5 {
        s.taper(
            eave,
            [0., 0., cap_w * 1.12, cap_w * 1.12],
            y,
            y + (top_h - y) * 0.62,
            [cap_w * 0.36, cap_w * 0.36],
        );
        s.roundel(
            GOLD,
            [0., 0.],
            &[
                (cap_w * 0.22, y + (top_h - y) * 0.60),
                (cap_w * 0.10, y + (top_h - y) * 0.85),
                (0., top_h),
            ],
        );
    }
}

/// Banpo Neolithic Village (Yangshao culture, 4800 BCE -> ruined -> 1958 museum).
fn banpo(s: &mut Site) {
    s.block(RAMMED_EARTH, [0., 0., 112., 92.], 0., 0.65);
    match s.phase {
        Some("ruined") => {
            s.ring(RAMMED_EARTH, Vec2::ZERO, [34., 38.], 0.65, 2.0);
            for (x, z, r) in [(-12., -8., 5.0), (10., -10., 4.6), (0., 10., 6.0)] {
                s.roundel(BRICK_OCHRE, [x, z], &[(r, 0.65), (r * 0.9, 1.4)]);
            }
        }
        Some("museum") => {
            // Banpo Museum protective exhibition hall over excavated settlement.
            s.block(CONCRETE_HALL, [0., 0., 84., 54.], 0.65, 9.5);
            s.taper(TILE_DARK, [0., 0., 88., 58.], 9.5, 16.5, [78., 8.]);
            s.colonnade(STONE, [0., 28.0, 74.], 0.65, 9.2, 8, 1.1);
            s.colonnade(STONE, [0., -28.0, 74.], 0.65, 9.2, 8, 1.1);
            s.block(GLASS, [0., 27.2, 72., 0.6], 1.8, 7.6);
            s.block(GLASS, [0., -27.2, 72., 0.6], 1.8, 7.6);
            s.block(TIMBER_RED, [0., 33.5, 22., 7.0], 0.65, 6.5);
            s.taper(TILE_DARK, [0., 33.5, 24., 8.5], 6.5, 9.5, [18., 1.2]);
        }
        _ => {
            // Ringed Yangshao ditch earthwork and semi-subterranean thatched huts.
            s.ring(RAMMED_EARTH, Vec2::ZERO, [36., 40.], 0.65, 2.4);
            // Central communal longhouse.
            s.block(RAMMED_EARTH, [0., 0., 18., 12.], 0.65, 3.0);
            s.taper(THATCH, [0., 0., 21., 15.], 3.0, 8.2, [10., 1.0]);
            let huts = [
                (-19., -12., 5.2),
                (-16., 11., 4.8),
                (19., -11., 5.0),
                (17., 12., 4.6),
                (0., -18., 4.4),
                (-6., 19., 4.2),
                (8., 19., 4.2),
            ];
            for (x, z, r) in huts {
                s.roundel(RAMMED_EARTH, [x, z], &[(r, 0.65), (r * 0.96, 2.3)]);
                s.roundel(THATCH, [x, z], &[(r * 1.15, 2.2), (0., 6.8)]);
            }
        }
    }
}

/// Western Han Weiyang Palace (Qiandian Hall platform, 200 BCE -> ruins).
fn weiyang_palace(s: &mut Site) {
    s.block(RAMMED_EARTH, [0., 0., 208., 168.], 0., 0.7);
    // Stepped rammed-earth terrace of Qiandian Hall.
    s.taper(RAMMED_EARTH, [0., -10., 148., 96.], 0.7, 7.5, [136., 86.]);
    s.taper(RAMMED_EARTH, [0., -12., 118., 72.], 7.5, 13.5, [108., 64.]);
    if s.phase == Some("ruins") {
        s.taper(BRICK_OCHRE, [0., -14., 88., 48.], 13.5, 15.5, [76., 40.]);
        s.block(RAMMED_EARTH, [-32., 52., 18., 38.], 0.7, 3.8);
        s.block(RAMMED_EARTH, [32., 52., 18., 38.], 0.7, 3.8);
        return;
    }
    // Twin ceremonial southern approach ramps.
    s.stairs([-32., 56., 18., 36.], 0.7, 7.5);
    s.stairs([32., 56., 18., 36.], 0.7, 7.5);
    s.stairs([0., 40., 24., 18.], 7.5, 13.5);
    // Qiandian main timber hall.
    s.pavilion([0., -14., 92., 48.], 13.5, 12.0, TILE_DARK);
    s.pavilion([0., -14., 62., 30.], 24.5, 7.0, TILE_DARK);
    // Flanking courtyard galleries.
    s.block(TIMBER_RED, [-78., 28., 16., 68.], 0.7, 7.5);
    s.taper(TILE_DARK, [-78., 28., 19., 71.], 7.5, 11.2, [1.5, 62.]);
    s.block(TIMBER_RED, [78., 28., 16., 68.], 0.7, 7.5);
    s.taper(TILE_DARK, [78., 28., 19., 71.], 7.5, 11.2, [1.5, 62.]);
    // Front twin que gate towers.
    for sign in [-1.0_f32, 1.0] {
        s.block(RAMMED_EARTH, [sign * 42., 70., 16., 14.], 0.7, 8.5);
        s.pavilion([sign * 42., 70., 18., 15.], 8.5, 5.5, TILE_DARK);
    }
}

/// Tang Daming Palace (Hanyuan Hall, 662 CE -> ruins -> 2010 heritage park).
fn daming_palace(s: &mut Site) {
    s.block(RAMMED_EARTH, [0., 0., 228., 178.], 0., 0.7);
    // Triple-tier platform.
    s.taper(MARBLE, [0., -20., 136., 84.], 0.7, 5.8, [126., 76.]);
    s.taper(RAMMED_EARTH, [0., -22., 108., 62.], 5.8, 10.6, [98., 56.]);
    s.taper(MARBLE, [0., -24., 84., 46.], 10.6, 14.2, [78., 42.]);
    // Twin dragon-tail wing terraces.
    for sign in [-1.0_f32, 1.0] {
        s.taper(
            RAMMED_EARTH,
            [sign * 78., 16., 24., 86.],
            0.7,
            8.5,
            [20., 80.],
        );
        s.taper(
            RAMMED_EARTH,
            [sign * 78., 62., 34., 28.],
            0.7,
            9.5,
            [30., 24.],
        );
    }
    match s.phase {
        Some("ruins") => {
            s.taper(BRICK_OCHRE, [0., -24., 66., 30.], 14.2, 15.8, [56., 24.]);
        }
        Some("park") => {
            // Heritage Park preserved earth mounds + wireframe/outline steel-and-timber display pavilions.
            s.stairs([0., 34., 24., 28.], 0.7, 5.8);
            s.colonnade(DARK, [0., -10., 68.], 14.2, 22.5, 10, 0.9);
            s.colonnade(DARK, [0., -36., 68.], 14.2, 22.5, 10, 0.9);
            s.taper(BRICK_OCHRE, [0., -24., 70., 32.], 22.5, 25.2, [58., 22.]);
            for sign in [-1.0_f32, 1.0] {
                s.colonnade(TIMBER_RED, [sign * 78., 62., 22.], 9.5, 15.5, 4, 0.8);
                s.taper(
                    TILE_DARK,
                    [sign * 78., 62., 26., 20.],
                    15.5,
                    18.8,
                    [16., 4.],
                );
            }
        }
        _ => {
            // Full Tang Hanyuan Hall with Xiang'luan & Qifeng wing pavilions.
            s.stairs([-24., 38., 18., 32.], 0.7, 5.8);
            s.stairs([24., 38., 18., 32.], 0.7, 5.8);
            s.stairs([0., 26., 28., 24.], 5.8, 10.6);
            s.pavilion([0., -24., 78., 38.], 14.2, 13.0, TILE_DARK);
            s.pavilion([0., -24., 54., 24.], 26.2, 7.5, TILE_DARK);
            for sign in [-1.0_f32, 1.0] {
                s.block(TIMBER_RED, [sign * 78., 16., 14., 72.], 8.5, 14.5);
                s.taper(
                    TILE_DARK,
                    [sign * 78., 16., 17., 76.],
                    14.5,
                    18.2,
                    [1.5, 68.],
                );
                s.pavilion([sign * 78., 62., 28., 24.], 9.5, 10.0, TILE_DARK);
            }
        }
    }
}

/// Giant Wild Goose Pagoda (652 5-storey -> 704 7-storey).
fn giant_goose_pagoda(s: &mut Site) {
    s.block(MARBLE, [0., 0., 84., 84.], 0., 0.7);
    let spec = match s.phase {
        Some("five-storey") => SquarePagodaSpec {
            storeys: 5,
            base_w: 25.0,
            taper: 0.34,
            plinth_h: 0.7,
            body_h: 45.0,
            top_h: 54.0,
            wall: BRICK_OCHRE,
            eave: BRICK_GREY,
        },
        _ => SquarePagodaSpec {
            storeys: 7,
            base_w: 25.5,
            taper: 0.44,
            plinth_h: 0.7,
            body_h: 54.5,
            top_h: 64.0,
            wall: BRICK_OCHRE,
            eave: BRICK_GREY,
        },
    };
    square_pagoda(s, spec);
}

/// Small Wild Goose Pagoda (709 15-storey -> 1556 earthquake truncated 13-storey).
fn small_wild_goose_pagoda(s: &mut Site) {
    s.block(MARBLE, [0., 0., 62., 62.], 0., 0.7);
    let spec = match s.phase {
        Some("damaged") => SquarePagodaSpec {
            storeys: 13,
            base_w: 12.2,
            taper: 0.30,
            plinth_h: 0.7,
            body_h: 41.2,
            top_h: 43.0,
            wall: BRICK_GREY,
            eave: BRICK_OCHRE,
        },
        _ => SquarePagodaSpec {
            storeys: 15,
            base_w: 12.2,
            taper: 0.36,
            plinth_h: 0.7,
            body_h: 38.0,
            top_h: 45.0,
            wall: BRICK_GREY,
            eave: BRICK_OCHRE,
        },
    };
    square_pagoda(s, spec);
}

/// Huaqing Palace hot spring pools and pavilions (747 Tang -> 1956 restored).
fn huaqing_palace(s: &mut Site) {
    s.block(STONE, [0., 0., 132., 112.], 0., 0.65);
    // Low perimeter enclosure wall.
    for z in [-52., 52.] {
        s.block(BRICK_GREY, [0., z, 128., 3.0], 0.65, 4.8);
    }
    for x in [-62.5, 62.5] {
        s.block(BRICK_GREY, [x, 0., 3.0, 107.], 0.65, 4.8);
    }
    // Lotus and Begonia imperial thermal pools (top >= 0.65 m).
    s.block(WATER, [-16., 8., 30., 22.], 0.65, 0.85);
    s.block(WATER, [22., 8., 22., 16.], 0.65, 0.85);
    s.block(MARBLE, [-16., -3.5, 32., 1.8], 0.65, 1.35);
    s.block(MARBLE, [-16., 19.5, 32., 1.8], 0.65, 1.35);
    let tile = if s.phase == Some("restored") {
        TILE_DARK
    } else {
        TILE_JADE
    };
    s.pavilion([0., -28., 54., 22.], 0.65, 9.0, tile);
    s.pavilion([-44., 10., 20., 30.], 0.65, 7.0, tile);
    s.pavilion([46., 10., 18., 26.], 0.65, 6.8, tile);
    s.pavilion([0., 40., 34., 16.], 0.65, 6.5, tile);
}

/// Xi'an South Gate / Yongningmen (1374 Ming barbican -> 1914/modern restored).
fn south_gate(s: &mut Site) {
    s.block(STONE, [0., 0., 132., 102.], 0., 0.65);
    // Main east-west rampart flanking the gate archway.
    s.taper(BRICK_GREY, [-44., -24., 42., 18.], 0.65, 12.6, [42., 15.]);
    s.taper(BRICK_GREY, [44., -24., 42., 18.], 0.65, 12.6, [42., 15.]);
    // Gate bridge span over central arch opening.
    s.block(BRICK_GREY, [0., -24., 48., 15.], 7.5, 12.6);
    s.block(BRICK_GREY, [-20., -24., 8., 15.], 0.65, 7.5);
    s.block(BRICK_GREY, [20., -24., 8., 15.], 0.65, 7.5);
    // Main gate watchtower (Zhenlou).
    s.pavilion([0., -24., 46., 18.], 12.6, 11.5, TILE_DARK);
    // Outer barbican (wengcheng) enclosure walls.
    s.block(BRICK_GREY, [-32., 10., 6., 52.], 0.65, 12.0);
    s.block(BRICK_GREY, [32., 10., 6., 52.], 0.65, 12.0);
    s.block(BRICK_GREY, [-18., 34., 26., 6.], 0.65, 12.0);
    s.block(BRICK_GREY, [18., 34., 26., 6.], 0.65, 12.0);
    s.block(BRICK_GREY, [0., 34., 16., 6.], 6.5, 12.0);
    // Arrow tower (Jianlou) standing on the southern barbican edge.
    if s.phase == Some("restored") {
        s.pavilion([0., 34., 40., 16.], 12.0, 12.0, TILE_DARK);
    } else {
        s.pavilion([0., 34., 36., 14.], 12.0, 9.5, TILE_DARK);
    }
}

/// Xi'an Drum Tower (1380 Ming).
fn drum_tower(s: &mut Site) {
    s.block(STONE, [0., 0., 80., 56.], 0., 0.65);
    // Brick base terrace with central south-north arched passage.
    s.block(BRICK_GREY, [-18., 0., 22., 34.], 0.65, 8.6);
    s.block(BRICK_GREY, [18., 0., 22., 34.], 0.65, 8.6);
    s.block(BRICK_GREY, [0., 0., 14., 34.], 5.4, 8.6);
    s.block(BRICK_GREY, [0., 0., 56., 34.], 8.0, 9.0);
    // Two-storey triple-eave Ming timber pavilion.
    s.block(TIMBER_RED, [0., 0., 44., 24.], 9.0, 17.5);
    s.taper(TILE_DARK, [0., 0., 52., 32.], 17.5, 20.6, [40., 20.]);
    s.block(TIMBER_RED, [0., 0., 34., 18.], 20.6, 26.2);
    s.taper(TILE_DARK, [0., 0., 42., 26.], 26.2, 29.0, [28., 12.]);
    s.taper(TILE_DARK, [0., 0., 32., 16.], 29.0, 34.0, [18., 1.2]);
}

/// Xi'an Bell Tower (1384 original -> 1582 relocated & taller Ming tower).
fn bell_tower(s: &mut Site) {
    s.block(STONE, [0., 0., 66., 66.], 0., 0.65);
    let (base_h, top_h, tile) = if s.phase == Some("original") {
        (7.2, 30.0, TILE_DARK)
    } else {
        (8.6, 36.0, TILE_JADE)
    };
    // Square arched brick plinth (4 intersecting vaults).
    for sx in [-1.0_f32, 1.0] {
        for sz in [-1.0_f32, 1.0] {
            s.block(BRICK_GREY, [sx * 12., sz * 12., 12., 12.], 0.65, base_h);
        }
    }
    s.block(BRICK_GREY, [0., 0., 36., 36.], base_h - 3.2, base_h);
    // Double-storey square timber tower with triple glazed eaves.
    let eave1 = base_h + 7.4;
    let eave2 = eave1 + 6.8;
    let roof_top = top_h - 3.0;
    s.block(TIMBER_RED, [0., 0., 26., 26.], base_h, eave1);
    s.taper(tile, [0., 0., 33., 33.], eave1, eave1 + 2.8, [22., 22.]);
    s.block(TIMBER_RED, [0., 0., 20., 20.], eave1 + 2.8, eave2);
    s.taper(tile, [0., 0., 27., 27.], eave2, eave2 + 2.6, [15., 15.]);
    s.taper(tile, [0., 0., 18., 18.], eave2 + 2.6, roof_top, [2.0, 2.0]);
    s.roundel(
        GOLD,
        [0., 0.],
        &[(1.4, roof_top - 0.3), (0.6, roof_top + 1.8), (0., top_h)],
    );
}

/// Terracotta Warriors Pit 1 (-210 BCE buried vault mound -> 1979 arched hangar).
fn terracotta_museum(s: &mut Site) {
    s.block(STONE, [0., 0., 212., 132.], 0., 0.65);
    if s.phase == Some("buried") {
        s.taper(RAMMED_EARTH, [0., 0., 196., 68.], 0.65, 6.2, [176., 48.]);
        return;
    }
    // Modern Pit 1 vaulted steel-arch exhibition hall.
    s.block(CONCRETE_HALL, [0., 0., 196., 84.], 0.65, 11.0);
    s.colonnade(STONE, [0., 43.0, 184.], 0.65, 10.6, 14, 1.4);
    s.colonnade(STONE, [0., -43.0, 184.], 0.65, 10.6, 14, 1.4);
    // Segmented curved roof vault peaking at 22 m.
    let n = s.steps(12, 6, 4);
    for i in 0..n {
        let u0 = i as f32 / n as f32;
        let u1 = (i + 1) as f32 / n as f32;
        let z0 = (u0 - 0.5) * 86.0;
        let z1 = (u1 - 0.5) * 86.0;
        let y0 = 11.0 + 11.0 * (1.0 - (2.0 * u0 - 1.0).powi(2));
        let y1 = 11.0 + 11.0 * (1.0 - (2.0 * u1 - 1.0).powi(2));
        let mid_z = (z0 + z1) * 0.5;
        let mid_y = (y0 + y1) * 0.5;
        let span_z = (z1 - z0).max(1.0);
        s.block(
            TILE_DARK,
            [0., mid_z, 198., span_z],
            mid_y.min(y0).min(y1) - 0.6,
            y0.max(y1),
        );
    }
    // Front entrance glass lobby.
    s.block(GLASS, [0., 46.5, 42., 8.0], 0.65, 8.8);
    s.block(CONCRETE_HALL, [0., 46.5, 46., 10.0], 8.8, 10.2);
}
