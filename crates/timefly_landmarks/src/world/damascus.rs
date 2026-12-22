//! Historic Damascus monuments (upgraded `umayyad` rank 255 + ranks 988–993):
//! Temple of Hadad / Temple of Jupiter / St. John Cathedral / Umayyad Mosque,
//! Citadel of Damascus, Azem Palace, Khan As'ad Pasha, Bab Sharqi & Straight Street,
//! Tekkiye Sulaymaniyya, and Hejaz Railway Station.
use super::*;

const LIME_CREAM: Colour = [218, 204, 174];
const LIME_WARM: Colour = [194, 174, 138];
const LIME_DARK: Colour = [148, 132, 108];
const BASALT_DARK: Colour = [74, 72, 70];
const WHITE_PLASTER: Colour = [236, 230, 216];
const DOME_LEAD: Colour = [126, 136, 146];
const DOME_GOLD: Colour = [204, 168, 72];
const DOME_JADE: Colour = [96, 142, 126];
const TURQUOISE: Colour = [64, 146, 152];
const ROOF_TILE: Colour = [164, 96, 68];
const POOL_BLUE: Colour = [52, 124, 146];
const LAWN_GREEN: Colour = [78, 118, 62];
const SHADOW_ARCH: Colour = [92, 78, 62];

const PAD_Y: f32 = 0.65;

fn finish_of(c: Colour) -> Finish {
    match c {
        LIME_CREAM | LIME_WARM | LIME_DARK | BASALT_DARK => Finish::Stone,
        ROOF_TILE => Finish::Brick,
        WHITE_PLASTER => Finish::Whitewash,
        DOME_LEAD | DOME_GOLD | TURQUOISE => Finish::Matte,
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

/// Damascene alternating black basalt and cream limestone *ablaq* wall.
fn ablaq_block(s: &mut Site, rect: [f32; 4], lo: f32, hi: f32, bands: usize) {
    let n = bands.max(2);
    let step = (hi - lo) / n as f32;
    for i in 0..n {
        let c = if i.is_multiple_of(2) {
            LIME_CREAM
        } else {
            BASALT_DARK
        };
        let y0 = lo + i as f32 * step;
        block_t(s, c, rect, y0, y0 + step);
    }
}

fn ottoman_minaret(s: &mut Site, centre: [f32; 2], base_y: f32, height: f32) {
    block_t(
        s,
        LIME_CREAM,
        [centre[0], centre[1], 4.2, 4.2],
        base_y,
        base_y + 7.5,
    );
    round_t(
        s,
        WHITE_PLASTER,
        centre,
        &[
            (1.65, base_y + 7.5),
            (1.4, height - 8.5),
            (2.05, height - 8.0),
            (2.05, height - 7.1),
            (1.3, height - 7.0),
        ],
        s.steps(12, 8, 6),
    );
    round_t(
        s,
        DOME_LEAD,
        centre,
        &[(1.35, height - 7.0), (0.12, height)],
        s.steps(12, 8, 6),
    );
}

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "citadel-of-damascus" => citadel_of_damascus(s),
        "azem-palace-damascus" => azem_palace(s),
        "khan-asad-pasha" => khan_asad_pasha(s),
        "bab-sharqi-straight-street" => bab_sharqi(s),
        "tekkiye-sulaymaniyya" => tekkiye_sulaymaniyya(s),
        "hejaz-railway-station-damascus" => hejaz_station(s),
        _ => return None,
    }
    Some(())
}

/// Upgraded multi-era `umayyad` precinct (rank 255, 162 × 104 m):
/// -900 Hadad → 15 Jupiter → 391 St. John Cathedral → 715 Umayyad Mosque → 1488 Mamluk skyline (77 m).
pub(super) fn umayyad_precinct(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 158., 98.], PAD_Y, 1.4);
    match s.phase {
        Some("hadad") => umayyad_hadad(s),
        Some("jupiter") => umayyad_jupiter(s),
        Some("church") => umayyad_church(s),
        Some("mamluk") => umayyad_mosque(s, true),
        _ => umayyad_mosque(s, false),
    }
}

fn umayyad_hadad(s: &mut Site) {
    for rect in [
        [0., -44., 148., 5.],
        [0., 44., 148., 5.],
        [-72., 0., 5., 92.],
        [72., 0., 5., 92.],
    ] {
        block_t(s, LIME_WARM, rect, 1.4, 8.2);
    }
    // Aramaean sanctuary cella and twin entrance pylons.
    block_t(s, BASALT_DARK, [0., 0., 46., 34.], 1.4, 4.0);
    block_t(s, LIME_CREAM, [0., 0., 38., 26.], 4.0, 14.5);
    block_t(s, LIME_DARK, [28., -8., 10., 10.], 1.4, 15.5);
    block_t(s, LIME_DARK, [28., 8., 10., 10.], 1.4, 15.5);
}

fn umayyad_jupiter(s: &mut Site) {
    for rect in [
        [0., -45., 152., 6.],
        [0., 45., 152., 6.],
        [-73., 0., 6., 94.],
        [73., 0., 6., 94.],
    ] {
        block_t(s, LIME_CREAM, rect, 1.4, 11.5);
    }
    for (x, z) in [(-73., -43.), (73., -43.), (-73., 43.), (73., 43.)] {
        block_t(s, LIME_WARM, [x, z, 11., 11.], 1.4, 21.0);
    }
    // Roman peripteral cella & eastern Corinthian propylaea.
    block_t(s, LIME_CREAM, [-4., 0., 56., 34.], 1.4, 18.0);
    taper_t(s, ROOF_TILE, [-4., 0., 58., 36.], 18.0, 24.5, [58., 1.2]);
    block_t(s, LIME_CREAM, [58., 0., 14., 46.], 1.4, 18.5);
    taper_t(s, LIME_WARM, [58., 0., 15., 48.], 18.5, 22.8, [1.2, 48.]);
}

fn umayyad_church(s: &mut Site) {
    for rect in [
        [0., -45., 152., 6.],
        [0., 45., 152., 6.],
        [-73., 0., 6., 94.],
        [73., 0., 6., 94.],
    ] {
        block_t(s, LIME_CREAM, rect, 1.4, 11.5);
    }
    for (x, z) in [(-73., -43.), (73., -43.), (-73., 43.), (73., 43.)] {
        block_t(s, LIME_WARM, [x, z, 10., 10.], 1.4, 22.0);
    }
    // Byzantine basilica of St. John the Baptist inside the temenos.
    block_t(s, LIME_CREAM, [-2., -4., 68., 38.], 1.4, 16.0);
    taper_t(s, ROOF_TILE, [-2., -4., 70., 40.], 16.0, 23.0, [70., 1.0]);
    round_t(s, LIME_CREAM, [32., -4.], &[(10., 1.4), (10., 15.0)], 12);
}

fn umayyad_mosque(s: &mut Site, mamluk_minarets: bool) {
    // Triple-aisled gabled prayer hall with perpendicular transept & Dome of the Eagle.
    for z in [-9., -24., -39.] {
        block_t(s, LIME_WARM, [0., z, 155., 15.], 1.4, 17.);
        taper_t(s, ROOF_TILE, [0., z, 155., 15.], 17., 23., [155., 0.6]);
    }
    block_t(s, LIME_WARM, [0., -23., 23., 44.], 1.4, 26.);
    taper_t(s, LIME_CREAM, [0., -23., 24., 45.], 26., 32., [1., 45.]);
    round_t(s, LIME_DARK, [0., -22.], &[(9., 27.), (9., 34.)], 16);
    turn_t(
        s,
        DOME_LEAD,
        [0., -22.],
        &[(10., 34.), (9., 38.5), (5., 41.8), (0., 43.0)],
    );
    // Courtyard riwaq arcades & wings.
    s.with_finish(finish_of(LIME_CREAM), |s| {
        s.colonnade(LIME_CREAM, [0., 39., 144.], 1.4, 13., 26, 1.4);
    });
    block_t(s, ROOF_TILE, [0., 43., 149., 11.], 13., 15.);
    for x in [-73., 73.] {
        block_t(s, LIME_WARM, [x, 21., 11., 44.], 1.4, 14.);
    }
    // Octagonal Treasury (Qubbat al-Khazna) on eight columns in the west courtyard.
    round_t(
        s,
        LIME_CREAM,
        [-47., 19.],
        &[(3., 1.4), (3., 6.), (6., 6.1), (6., 12.)],
        8,
    );
    turn_t(
        s,
        DOME_GOLD,
        [-47., 19.],
        &[(6., 12.), (4.8, 14.8), (0., 16.0)],
    );
    if mamluk_minarets {
        // SE Minaret of Jesus (77 m), N Minaret of the Bride (37 m + cap), SW Qaytbay (58 m).
        block_t(s, LIME_CREAM, [73., -41., 8.4, 8.4], 1.4, 42.);
        round_t(
            s,
            WHITE_PLASTER,
            [73., -41.],
            &[(3.6, 42.), (3.2, 65.), (2.8, 67.), (0.2, 77.)],
            10,
        );
        block_t(s, LIME_WARM, [-73., -41., 8.6, 8.6], 1.4, 38.);
        round_t(
            s,
            LIME_CREAM,
            [-73., -41.],
            &[(3.8, 38.), (3.4, 52.), (0.6, 58.)],
            8,
        );
        block_t(s, LIME_WARM, [-10., 43., 8.4, 8.4], 1.4, 37.);
        round_t(s, DOME_JADE, [-10., 43.], &[(4.8, 37.), (0., 46.)], 10);
    } else {
        // Early Umayyad square Roman corner towers.
        for (x, z) in [(73., -41.), (-73., -41.), (73., 41.), (-73., 41.)] {
            block_t(s, LIME_WARM, [x, z, 9.2, 9.2], 1.4, 30.0);
        }
    }
}

/// Citadel of Damascus (1076 Seljuq → 1203 Al-Adil Ayyubid ashlar fortress with 12 bastions).
fn citadel_of_damascus(s: &mut Site) {
    block_t(s, LIME_DARK, [0., 0., 220., 148.], PAD_Y, 2.2);
    let wall_h = if s.phase == Some("seljuq") {
        13.5
    } else {
        18.2
    };
    for rect in [
        [0., -60., 196., 10.],
        [0., 60., 196., 10.],
        [-94., 0., 10., 126.],
        [94., 0., 10., 126.],
    ] {
        block_t(s, LIME_WARM, rect, 2.2, wall_h);
    }
    if s.phase != Some("seljuq") {
        // Twelve projecting Ayyubid square bastions around the perimeter.
        for x in [-94., -32., 32., 94.] {
            for z in [-64.4, 64.4] {
                block_t(s, LIME_CREAM, [x, z, 18., 18.], 2.2, wall_h + 3.2);
            }
        }
        for z in [-20., 20.] {
            for x in [-98.4, 98.4] {
                block_t(s, LIME_CREAM, [x, z, 18., 18.], 2.2, wall_h + 3.2);
            }
        }
    }
    // Inner Ayyubid royal palace halls and courtyard.
    block_t(s, LIME_CREAM, [-28., -18., 64., 32.], 2.2, 13.5);
    block_t(s, LIME_CREAM, [42., 10., 52., 38.], 2.2, 12.2);
}

/// Azem Palace (1749 CE): striped *ablaq* Damascene courtyard palace with fountains and citrus beds.
fn azem_palace(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 76., 60.], PAD_Y, 1.4);
    for rect in [
        [0., -24., 68., 10.],
        [0., 24., 68., 10.],
        [-29., 0., 10., 54.],
        [29., 0., 10., 54.],
    ] {
        ablaq_block(s, rect, 1.4, 10.6, 6);
    }
    // Grand north & south open reception iwans.
    block_t(s, SHADOW_ARCH, [0., -18.8, 12., 1.2], 1.4, 8.8);
    block_t(s, SHADOW_ARCH, [0., 18.8, 12., 1.2], 1.4, 8.8);
    // Central marble courtyard reflecting pools & citrus planters.
    block_t(s, POOL_BLUE, [-10., 0., 12., 8.], 1.4, 1.85);
    block_t(s, POOL_BLUE, [12., 0., 10., 8.], 1.4, 1.85);
    block_t(s, LAWN_GREEN, [0., -10., 34., 6.], 1.4, 1.9);
    block_t(s, LAWN_GREEN, [0., 10., 34., 6.], 1.4, 1.9);
    // Multi-domed bath wing (hammam).
    for (x, z) in [(22., -12.), (22., -2.)] {
        turn_t(
            s,
            DOME_LEAD,
            [x, z],
            &[(3.2, 10.6), (2.5, 12.6), (0., 13.8)],
        );
    }
}

/// Khan As'ad Pasha (1752 CE): black-and-white *ablaq* caravanserai crowned by nine lead domes.
fn khan_asad_pasha(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 52., 52.], PAD_Y, 1.4);
    ablaq_block(s, [0., 0., 48., 48.], 1.4, 15.2, 8);
    // Eight perimeter lead domes + raised central skylight dome.
    for (x, z) in [
        (-15., -15.),
        (0., -15.),
        (15., -15.),
        (-15., 0.),
        (15., 0.),
        (-15., 15.),
        (0., 15.),
        (15., 15.),
    ] {
        turn_t(
            s,
            DOME_LEAD,
            [x, z],
            &[(5.8, 15.2), (4.5, 18.8), (0., 20.6)],
        );
    }
    round_t(s, LIME_CREAM, [0., 0.], &[(8.5, 15.2), (8.5, 19.2)], 12);
    turn_t(
        s,
        DOME_LEAD,
        [0., 0.],
        &[(8.2, 19.2), (6.4, 23.4), (0., 25.8)],
    );
}

/// Bab Sharqi & Straight Street (200 CE Roman triple arch → 1200 CE Ayyubid fortified gate & minaret).
fn bab_sharqi(s: &mut Site) {
    block_t(s, LIME_WARM, [0., 0., 76., 46.], PAD_Y, 1.4);
    // Roman triple-arched limestone gate facing Straight Street.
    block_t(s, LIME_CREAM, [0., 0., 44., 14.], 1.4, 13.8);
    block_t(s, SHADOW_ARCH, [0., 0., 9.0, 14.6], 1.4, 10.6);
    block_t(s, SHADOW_ARCH, [-13., 0., 4.6, 14.6], 1.4, 7.2);
    block_t(s, SHADOW_ARCH, [13., 0., 4.6, 14.6], 1.4, 7.2);
    // Flanking curtain stubs.
    block_t(s, LIME_WARM, [-31., 0., 18., 8.], 1.4, 11.2);
    block_t(s, LIME_WARM, [31., 0., 18., 8.], 1.4, 11.2);
    if s.phase == Some("ayyubid") {
        // Fortified Ayyubid tower & minaret added atop the south bastion.
        block_t(s, LIME_WARM, [20., 12., 12., 12.], 1.4, 17.5);
        block_t(s, LIME_CREAM, [-18., -12., 5.2, 5.2], 1.4, 24.5);
        round_t(s, DOME_LEAD, [-18., -12.], &[(2.6, 24.5), (0.2, 29.0)], 8);
    }
}

/// Tekkiye Sulaymaniyya (1559 Mimar Sinan Ottoman mosque & hospice, 44 m → 1566 Selim madrasa).
fn tekkiye_sulaymaniyya(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 138., 118.], PAD_Y, 1.4);
    // Striped ablaq prayer hall with grand lead central dome & portico.
    ablaq_block(s, [-18., -18., 46., 38.], 1.4, 16.5, 6);
    round_t(
        s,
        LIME_CREAM,
        [-18., -18.],
        &[(12.5, 16.5), (12.0, 21.0)],
        16,
    );
    turn_t(
        s,
        DOME_LEAD,
        [-18., -18.],
        &[(12.0, 21.0), (10.2, 27.5), (4.8, 32.0), (0., 33.8)],
    );
    // Twin slender Ottoman pencil minarets rising to 44 m.
    ottoman_minaret(s, [-42., -4.], 1.4, 44.0);
    ottoman_minaret(s, [6., -4.], 1.4, 44.0);
    // Courtyard reflecting pool & domed pilgrims' hospice arcades.
    block_t(s, POOL_BLUE, [-18., 22., 34., 18.], 1.4, 1.9);
    for (x, z, w, d) in [(-52., 22., 12., 56.), (16., 22., 12., 56.)] {
        block_t(s, LIME_CREAM, [x, z, w, d], 1.4, 8.2);
        for k in -2..=2 {
            turn_t(
                s,
                DOME_LEAD,
                [x, z + k as f32 * 10.5],
                &[(3.8, 8.2), (2.8, 10.6), (0., 11.8)],
            );
        }
    }
    if s.phase == Some("madrasa") {
        // Adjacent Sultan Selim madrasa wing to the east.
        ablaq_block(s, [48., 12., 30., 68.], 1.4, 9.5, 5);
        block_t(s, LAWN_GREEN, [48., 12., 16., 40.], 1.4, 1.8);
    }
}

/// Hejaz Railway Station (1913 CE): Fernando de Aranda's Neo-Mamluk terminus.
fn hejaz_station(s: &mut Site) {
    block_t(s, LIME_CREAM, [0., 0., 84., 60.], PAD_Y, 1.4);
    // Pale limestone headhouse with crenelated central pavilion & corner turrets.
    block_t(s, WHITE_PLASTER, [0., 10., 64., 22.], 1.4, 14.5);
    block_t(s, LIME_CREAM, [0., 10., 22., 24.], 1.4, 19.2);
    block_t(s, TURQUOISE, [0., 22.1, 14., 0.8], 13.5, 16.5);
    block_t(s, SHADOW_ARCH, [0., 22.1, 9.0, 0.8], 1.4, 11.5);
    for x in [-30., 30.] {
        block_t(s, LIME_WARM, [x, 10., 8., 24.], 1.4, 17.5);
        block_t(s, TURQUOISE, [x, 10., 8.4, 24.4], 15.6, 16.4);
    }
    // Rear vaulted steel/lead train shed.
    block_t(s, LIME_DARK, [0., -14., 68., 24.], 1.4, 11.2);
    taper_t(s, DOME_LEAD, [0., -14., 68., 24.], 11.2, 16.4, [68., 8.0]);
}
