//! Historic Alexandria monuments (ranks 982–987):
//! Pharos Lighthouse & Citadel of Qaitbay, Mouseion & Great Library of Alexandria,
//! Caesareum & Cleopatra's Needles, Kom el-Dikka (Roman baths, theatre & fort),
//! Mosque of Abu al-Abbas al-Mursi, and Ras el-Tin Palace.
use super::*;

const LIME_WHITE: Colour = [232, 224, 206];
const LIME_CREAM: Colour = [214, 198, 166];
const LIME_WARM: Colour = [194, 174, 138];
const LIME_DARK: Colour = [154, 136, 108];
const GRANITE_RED: Colour = [170, 108, 92];
const MARBLE_PALE: Colour = [238, 234, 224];
const BRICK_ROMAN: Colour = [166, 94, 68];
const ROOF_TERRACOTTA: Colour = [168, 98, 70];
const BRONZE: Colour = [126, 104, 72];
const FIRE_GLOW: Colour = [238, 172, 68];
const DOME_LEAD: Colour = [128, 136, 144];
const DOME_CREAM: Colour = [208, 196, 166];
const DOME_GREEN: Colour = [88, 132, 118];
const SAND_MOUND: Colour = [184, 160, 122];
const LAWN_GREEN: Colour = [82, 122, 64];
const SEA_STONE: Colour = [168, 162, 148];
const SHADOW_ARCH: Colour = [96, 80, 62];
const TIMBER_DARK: Colour = [96, 68, 44];

const PAD_Y: f32 = 0.65;

fn finish_of(c: Colour) -> Finish {
    match c {
        LIME_WHITE | LIME_CREAM | LIME_WARM | LIME_DARK | MARBLE_PALE | GRANITE_RED
        | DOME_CREAM | SEA_STONE => Finish::Stone,
        BRICK_ROMAN | ROOF_TERRACOTTA => Finish::Brick,
        TIMBER_DARK => Finish::Timber,
        DOME_LEAD | BRONZE | FIRE_GLOW => Finish::Matte,
        _ => Finish::Plaster,
    }
}

fn block_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
    s.with_finish(finish_of(c), |s| s.block(c, rect, lo, hi));
}

fn taper_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
    s.with_finish(finish_of(c), |s| s.taper(c, rect, lo, hi, cap));
}

fn round_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)], sides: usize) {
    s.with_finish(finish_of(c), |s| {
        castles::round(&mut s.m, c, centre.into(), profile, sides);
    });
}

fn turn_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)]) {
    s.with_finish(finish_of(c), |s| s.turn(c, centre, profile));
}

fn colonnade_row(
    s: &mut Site,
    c: Colour,
    from: [f32; 2],
    to: [f32; 2],
    count: usize,
    y: [f32; 2],
    radius: f32,
) {
    let n = count.max(2);
    for i in 0..n {
        let t = i as f32 / (n - 1) as f32;
        let x = from[0] + (to[0] - from[0]) * t;
        let z = from[1] + (to[1] - from[1]) * t;
        round_t(
            s,
            c,
            [x, z],
            &[(radius, y[0]), (radius * 0.86, y[1])],
            s.steps(10, 6, 4),
        );
    }
}

fn obelisk(s: &mut Site, centre: [f32; 2], base_y: f32, height: f32) {
    // Bronze-crab stepped pedestal + red Aswan granite monolithic shaft + pyramidion.
    block_t(
        s,
        LIME_DARK,
        [centre[0], centre[1], 5.4, 5.4],
        base_y,
        base_y + 1.8,
    );
    block_t(
        s,
        BRONZE,
        [centre[0], centre[1], 3.8, 3.8],
        base_y + 1.8,
        base_y + 2.4,
    );
    let shaft_top = base_y + height - 2.2;
    taper_t(
        s,
        GRANITE_RED,
        [centre[0], centre[1], 2.5, 2.5],
        base_y + 2.4,
        shaft_top,
        [1.55, 1.55],
    );
    taper_t(
        s,
        GRANITE_RED,
        [centre[0], centre[1], 1.55, 1.55],
        shaft_top,
        base_y + height,
        [0.08, 0.08],
    );
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "pharos-qaitbay" => pharos_qaitbay(s),
        "royal-library-alexandria" => royal_library(s),
        "caesareum-alexandria" => caesareum(s),
        "kom-el-dikka-alexandria" => kom_el_dikka(s),
        "abu-al-abbas-al-mursi" => abu_al_abbas(s),
        "ras-el-tin-palace" => ras_el_tin(s),
        _ => return None,
    }
    Some(())
}

/// Pharos Lighthouse (-280 BCE, 112 m) → Earthquake ruin (1323 CE) → Citadel of Qaitbay (1477 CE, 26 m).
fn pharos_qaitbay(s: &mut Site) {
    // Sea bastion platform (kept inside 130 x 120 rect).
    block_t(s, SEA_STONE, [0., 0., 116., 106.], PAD_Y, 4.2);
    match s.phase {
        Some("ruin") => {
            block_t(s, LIME_DARK, [0., 0., 76., 72.], 4.2, 7.6);
            taper_t(s, LIME_WARM, [-4., 2., 34., 32.], 7.6, 22., [26., 24.]);
            block_t(s, LIME_CREAM, [16., -10., 18., 14.], 4.2, 13.5);
            block_t(s, LIME_DARK, [-24., -16., 14., 12.], 4.2, 10.5);
        }
        Some("qaitbay") => pharos_qaitbay_citadel(s),
        _ => pharos_lighthouse(s),
    }
}

fn pharos_lighthouse(s: &mut Site) {
    // Outer stone mole and courtyard plinth.
    block_t(s, LIME_DARK, [0., 0., 84., 80.], 4.2, 8.0);
    // Corner sculpted watch turrets (tritons in legend) on the bastion deck.
    for (x, z) in [(-24., -24.), (24., -24.), (-24., 24.), (24., 24.)] {
        round_t(
            s,
            LIME_WHITE,
            [x, z],
            &[(2.8, 8.0), (2.4, 15.5), (0.8, 18.0)],
            s.steps(10, 6, 4),
        );
    }
    // Lower battered square tier (~58 m above bastion → 62 m).
    taper_t(s, LIME_WHITE, [0., 0., 34., 34.], 8.0, 62.0, [25.5, 25.5]);
    block_t(s, LIME_CREAM, [0., 0., 28.0, 28.0], 61.5, 64.0);
    // Middle octagonal marble tier (~30 m → 92 m).
    round_t(
        s,
        MARBLE_PALE,
        [0., 0.],
        &[(12.2, 64.0), (10.4, 90.0), (11.2, 91.5), (10.8, 92.5)],
        8,
    );
    // Upper cylindrical colonnaded lantern (~12 m → 104 m) + beacon glow.
    round_t(
        s,
        LIME_WHITE,
        [0., 0.],
        &[(7.4, 92.5), (7.4, 94.5)],
        s.steps(16, 10, 6),
    );
    let cols = s.steps(8, 6, 4);
    for i in 0..cols {
        let a = TAU * i as f32 / cols as f32;
        let x = 6.2 * a.cos();
        let z = 6.2 * a.sin();
        round_t(s, MARBLE_PALE, [x, z], &[(0.8, 94.5), (0.75, 102.0)], 6);
    }
    round_t(s, FIRE_GLOW, [0., 0.], &[(3.2, 95.0), (2.8, 100.5)], 10);
    // Lantern dome + colossal bronze crowning statue reaching 112 m.
    round_t(
        s,
        MARBLE_PALE,
        [0., 0.],
        &[(7.0, 102.0), (5.5, 105.0), (2.2, 106.5)],
        s.steps(16, 10, 6),
    );
    round_t(
        s,
        BRONZE,
        [0., 0.],
        &[(1.6, 106.5), (1.3, 110.2), (0.8, 111.5), (0.1, 112.0)],
        8,
    );
}

fn pharos_qaitbay_citadel(s: &mut Site) {
    // Outer crenellated Mamluk sea walls & corner semicircular bastions.
    for rect in [
        [0., -40., 96., 6.],
        [0., 40., 96., 6.],
        [-45., 0., 6., 86.],
        [45., 0., 6., 86.],
    ] {
        block_t(s, LIME_WARM, rect, 4.2, 14.5);
    }
    for (x, z) in [(-45., -40.), (45., -40.), (-45., 40.), (45., 40.)] {
        round_t(
            s,
            LIME_CREAM,
            [x, z],
            &[(8.2, 4.2), (8.2, 15.8), (7.6, 16.5)],
            s.steps(14, 8, 6),
        );
    }
    // Central honey-limestone square keep (26 m total height).
    block_t(s, LIME_CREAM, [0., 0., 34., 34.], 4.2, 22.8);
    // Four round corner watchtowers with machicolation collars.
    for (x, z) in [(-16.5, -16.5), (16.5, -16.5), (-16.5, 16.5), (16.5, 16.5)] {
        round_t(
            s,
            LIME_CREAM,
            [x, z],
            &[(4.6, 4.2), (4.6, 20.5), (5.2, 21.2), (5.2, 24.4)],
            s.steps(14, 8, 6),
        );
    }
    // Keep crenellated parapet & inner mosque dome rising to 26 m.
    block_t(s, LIME_DARK, [0., 0., 35., 35.], 22.4, 23.6);
    turn_t(
        s,
        DOME_CREAM,
        [0., 0.],
        &[(5.4, 22.8), (4.8, 24.6), (2.4, 25.6), (0.0, 26.0)],
    );
    // Arched gateway recess on the southern face.
    block_t(s, SHADOW_ARCH, [0., 17.1, 6.2, 0.8], 4.2, 12.2);
}

/// Mouseion & Great Library of Alexandria (-285 BCE → 272 CE ruin → gone 642 CE).
fn royal_library(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 138., 98.], PAD_Y, 2.2);
    if s.phase == Some("ruin") {
        block_t(s, LIME_DARK, [-18., -8., 64., 42.], 2.2, 4.8);
        colonnade_row(s, LIME_WARM, [-42., 22.], [18., 22.], 7, [2.2, 9.5], 0.9);
        block_t(s, LIME_DARK, [28., 12., 22., 18.], 2.2, 6.2);
        return;
    }
    // Classical peristyle courtyard flanked by scroll halls and pedimented porticoes.
    block_t(s, MARBLE_PALE, [0., -28., 106., 28.], 2.2, 13.5);
    taper_t(
        s,
        ROOF_TERRACOTTA,
        [0., -28., 108., 30.],
        13.5,
        18.8,
        [108., 1.2],
    );
    for x in [-46., 46.] {
        block_t(s, LIME_WHITE, [x, 8., 18., 56.], 2.2, 11.2);
        taper_t(
            s,
            ROOF_TERRACOTTA,
            [x, 8., 20., 58.],
            11.2,
            14.8,
            [1.0, 58.],
        );
    }
    colonnade_row(
        s,
        MARBLE_PALE,
        [-44., -12.],
        [44., -12.],
        14,
        [2.2, 12.5],
        0.95,
    );
    colonnade_row(
        s,
        MARBLE_PALE,
        [-36., 34.],
        [36., 34.],
        12,
        [2.2, 11.0],
        0.9,
    );
    // Central garden court & circular reading exedra.
    block_t(s, LAWN_GREEN, [0., 10., 54., 32.], 2.2, 2.5);
    round_t(s, MARBLE_PALE, [0., 10.], &[(8.0, 2.2), (8.0, 3.0)], 16);
}

/// Caesareum of Alexandria (-30 BCE temple → 350 CE cathedral → 912 CE lone obelisk → gone 1880).
fn caesareum(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 108., 84.], PAD_Y, 2.0);
    match s.phase {
        Some("obelisk") => {
            block_t(s, LIME_DARK, [0., -6., 66., 44.], 2.0, 3.6);
            obelisk(s, [-16., 22.], 2.0, 21.2);
            // Fallen twin obelisk lying on the harbour shore.
            block_t(s, GRANITE_RED, [20., 22., 19.0, 2.2], 2.0, 4.1);
        }
        Some("cathedral") => {
            block_t(s, LIME_WHITE, [0., -8., 74., 42.], 2.0, 15.0);
            taper_t(
                s,
                ROOF_TERRACOTTA,
                [0., -8., 76., 44.],
                15.0,
                21.5,
                [76., 1.2],
            );
            round_t(s, LIME_WHITE, [38., -8.], &[(11., 2.0), (11., 14.5)], 12);
            round_t(
                s,
                ROOF_TERRACOTTA,
                [38., -8.],
                &[(11.4, 14.5), (0.2, 19.5)],
                12,
            );
            obelisk(s, [-22., 24.], 2.0, 21.2);
            obelisk(s, [22., 24.], 2.0, 21.2);
        }
        _ => {
            block_t(s, MARBLE_PALE, [0., -10., 68., 36.], 2.0, 14.0);
            taper_t(
                s,
                ROOF_TERRACOTTA,
                [0., -10., 70., 38.],
                14.0,
                19.5,
                [70., 1.0],
            );
            colonnade_row(
                s,
                MARBLE_PALE,
                [-32., 10.],
                [32., 10.],
                12,
                [2.0, 13.0],
                0.9,
            );
            obelisk(s, [-22., 26.], 2.0, 21.2);
            obelisk(s, [22., 26.], 2.0, 21.2);
        }
    }
}

/// Kom el-Dikka (150 CE baths → 350 CE marble theatre → 700 mound → 1800 fort → 1965 excavated).
fn kom_el_dikka(s: &mut Site) {
    block_t(s, SAND_MOUND, [0., 0., 128., 98.], PAD_Y, 2.2);
    match s.phase {
        Some("mound") => {
            taper_t(s, SAND_MOUND, [0., 0., 110., 84.], 2.2, 12.5, [48., 32.]);
        }
        Some("fort") => {
            taper_t(s, SAND_MOUND, [0., 0., 112., 86.], 2.2, 11.0, [74., 56.]);
            block_t(s, LIME_WARM, [0., 0., 72., 54.], 11.0, 16.5);
            for (x, z) in [(-36., -27.), (36., -27.), (-36., 27.), (36., 27.)] {
                round_t(s, LIME_DARK, [x, z], &[(6.5, 11.0), (6.0, 17.5)], 8);
            }
        }
        Some("baths") => {
            block_t(s, BRICK_ROMAN, [16., -6., 64., 52.], 2.2, 14.2);
            round_t(
                s,
                BRICK_ROMAN,
                [16., -6.],
                &[(16., 14.2), (12., 18.5), (0., 21.0)],
                16,
            );
            block_t(s, LIME_CREAM, [-38., 4., 30., 46.], 2.2, 10.0);
        }
        _ => {
            // Excavated / Classical marble odeon-theatre + vaulted red-brick baths + granite portico.
            let tiers = s.steps(7, 5, 3);
            for i in 0..tiers {
                let r = 24.0 - i as f32 * 2.2;
                let y = 3.2 + (tiers - i) as f32 * 1.15;
                round_t(s, MARBLE_PALE, [-26., 0.], &[(r, 2.2), (r, y)], 14);
            }
            block_t(s, LIME_DARK, [-26., 0., 14., 14.], 2.2, 3.0);
            colonnade_row(
                s,
                GRANITE_RED,
                [-48., -26.],
                [-48., 26.],
                9,
                [2.2, 10.5],
                0.7,
            );
            block_t(s, BRICK_ROMAN, [28., -6., 54., 46.], 2.2, 10.8);
            if s.phase != Some("excavated") {
                round_t(
                    s,
                    BRICK_ROMAN,
                    [28., -6.],
                    &[(14., 10.8), (10., 15.2), (0., 17.5)],
                    14,
                );
            } else {
                block_t(s, LAWN_GREEN, [28., 28., 54., 16.], 2.2, 2.5);
            }
        }
    }
}

/// Mosque of Abu al-Abbas al-Mursi (1307 Mamluk shrine → 1775 Ottoman → 1943 Mario Rossi Neo-Mamluk, 73 m).
fn abu_al_abbas(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 80., 74.], PAD_Y, 1.8);
    match s.phase {
        Some("shrine") => {
            block_t(s, LIME_WHITE, [0., 0., 28., 26.], 1.8, 9.5);
            turn_t(
                s,
                LIME_WHITE,
                [0., 0.],
                &[(6.5, 9.5), (5.8, 13.5), (2.4, 16.5), (0., 18.0)],
            );
            block_t(s, LIME_WHITE, [11., -10., 4.2, 4.2], 1.8, 19.0);
        }
        Some("ottoman") => {
            block_t(s, LIME_CREAM, [0., 0., 48., 44.], 1.8, 11.2);
            for (x, z) in [(-12., -10.), (12., -10.), (-12., 10.), (12., 10.)] {
                turn_t(
                    s,
                    DOME_CREAM,
                    [x, z],
                    &[(6.2, 11.2), (5.2, 14.5), (0., 16.8)],
                );
            }
            round_t(
                s,
                LIME_WHITE,
                [20., -18.],
                &[(2.8, 1.8), (2.4, 28.0), (0.2, 34.0)],
                10,
            );
        }
        _ => {
            // Mario Rossi's octagonal cream-stone Neo-Mamluk mosque + four high ribbed domes + 73 m minaret.
            round_t(s, LIME_WHITE, [0., 4.], &[(32., 1.8), (32., 19.5)], 8);
            round_t(s, LIME_CREAM, [0., 4.], &[(33.2, 18.8), (33.2, 21.0)], 8);
            for (x, z, r, h) in [
                (-12., -8., 8.5, 36.0),
                (12., -8., 8.5, 36.0),
                (-12., 16., 8.5, 36.0),
                (12., 16., 8.5, 36.0),
                (0., 4., 10.5, 42.0),
            ] {
                turn_t(
                    s,
                    DOME_CREAM,
                    [x, z],
                    &[(r, 20.5), (r * 0.92, h - 8.), (r * 0.52, h - 2.), (0., h)],
                );
            }
            // Iconic 73 m slender Andalusian-Mamluk minaret on the southern flank.
            block_t(s, LIME_WHITE, [22., -24., 6.6, 6.6], 1.8, 36.0);
            round_t(
                s,
                LIME_CREAM,
                [22., -24.],
                &[(3.4, 36.0), (3.1, 56.0), (2.5, 62.0), (1.8, 69.0)],
                8,
            );
            round_t(
                s,
                DOME_GREEN,
                [22., -24.],
                &[(1.9, 69.0), (1.2, 71.5), (0.15, 73.0)],
                10,
            );
        }
    }
}

/// Ras el-Tin Palace (1847 Muhammad Ali Ottoman-Italianate → 1925 King Fuad Neo-Renaissance).
fn ras_el_tin(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 138., 88.], PAD_Y, 2.0);
    block_t(s, LAWN_GREEN, [0., 28., 120., 22.], 2.0, 2.4);
    let wall = if s.phase == Some("fuad") {
        LIME_WHITE
    } else {
        LIME_CREAM
    };
    // Central main wing + flanking horseshoe pavilions overlooking the harbour.
    block_t(s, wall, [0., -14., 118., 28.], 2.0, 17.5);
    block_t(s, wall, [-46., 8., 26., 34.], 2.0, 15.8);
    block_t(s, wall, [46., 8., 26., 34.], 2.0, 15.8);
    block_t(s, LIME_DARK, [0., -14., 120., 30.], 17.0, 18.4);
    if s.phase == Some("fuad") {
        // Grand Neo-Renaissance pedimented central portico and raised belvedere dome.
        block_t(s, MARBLE_PALE, [0., 2., 34., 10.], 2.0, 16.5);
        colonnade_row(s, MARBLE_PALE, [-14., 6.], [14., 6.], 6, [2.0, 14.5], 0.75);
        turn_t(
            s,
            DOME_LEAD,
            [0., -14.],
            &[(9.0, 18.4), (7.8, 22.8), (3.5, 25.4), (0., 26.5)],
        );
    } else {
        taper_t(
            s,
            ROOF_TERRACOTTA,
            [0., -14., 120., 30.],
            18.4,
            22.2,
            [110., 18.],
        );
    }
}
