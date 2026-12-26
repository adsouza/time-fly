//! Historic Istanbul monuments (ranks 966–977): Hippodrome of Constantinople,
//! Valens Aqueduct, Maiden's Tower, Galata Tower, Anadolu Hisarı, Rumeli Hisarı,
//! Grand Bazaar, Fatih Mosque, Topkapı Palace, Süleymaniye Mosque,
//! Dolmabahçe Palace, and Çamlıca Tower.
use super::*;

const LEAD: Colour = [110, 118, 124];
const MARBLE: Colour = [224, 218, 206];
const CREAM: Colour = [214, 202, 178];
const LIMESTONE: Colour = [196, 184, 158];
const GRANITE_PINK: Colour = [171, 135, 109];
const BRONZE: Colour = [108, 119, 88];
const TERRACOTTA: Colour = [164, 96, 68];
const COPPER_GREEN: Colour = [102, 136, 120];
const CHARRED: Colour = [58, 52, 48];

pub(super) fn build(s: &mut Site, name: &str) -> Option<()> {
    match name {
        "hippodrome" => hippodrome(s),
        "valens-aqueduct" => valens_aqueduct(s),
        "maidens-tower" => maidens_tower(s),
        "galata-tower" => galata_tower(s),
        "anadolu-hisari" => anadolu_hisari(s),
        "rumeli-hisari" => rumeli_hisari(s),
        "grand-bazaar" => grand_bazaar(s),
        "fatih-mosque" => fatih_mosque(s),
        "topkapi-palace" => topkapi_palace(s),
        "suleymaniye-mosque" => suleymaniye_mosque(s),
        "dolmabahce-palace" => dolmabahce_palace(s),
        "camlica-tower" => camlica_tower(s),
        _ => return None,
    }
    Some(())
}

/// Ottoman pencil minaret with square plinth, cylindrical shaft, balconies (şerefe) and conical lead cap.
fn minaret(s: &mut Site, p: [f32; 2], plinth_h: f32, shaft_r: f32, top_h: f32, balconies: usize) {
    let [x, z] = p;
    let pw = shaft_r * 3.0;
    s.block(CREAM, [x, z, pw, pw], 0., plinth_h);
    let eaves = top_h - 10.;
    s.roundel(
        MARBLE,
        p,
        &[(shaft_r * 1.12, plinth_h), (shaft_r * 0.92, eaves)],
    );
    for i in 0..balconies {
        let y = plinth_h + (eaves - plinth_h) * (0.42 + 0.22 * i as f32).min(0.88);
        s.roundel(
            MARBLE,
            p,
            &[
                (shaft_r, y - 0.9),
                (shaft_r * 1.6, y),
                (shaft_r * 1.6, y + 1.0),
                (shaft_r, y + 1.2),
            ],
        );
    }
    s.roundel(LEAD, p, &[(shaft_r * 1.0, eaves), (0.12, top_h)]);
    if s.full() {
        s.roundel(GOLD, p, &[(0.18, top_h), (0.04, top_h + 0.8)]);
    }
}

/// Hippodrome of Constantinople (330 CE – present).
/// Phases: "constantine" (330), "theodosius" (390), "walled" (940), "ruined" (1204), "spina" (1617+).
fn hippodrome(s: &mut Site) {
    let phase = s.phase.unwrap_or("spina");
    let full_stands = matches!(phase, "constantine" | "theodosius" | "walled");
    let ruined_stands = phase == "ruined";
    let has_theodosius = matches!(phase, "theodosius" | "walled" | "ruined" | "spina");
    let has_walled = matches!(phase, "walled" | "ruined" | "spina");

    // Low spina plinth & surviving monuments along the central axis.
    if full_stands || ruined_stands {
        s.block(CREAM, [0., 0., 210., 6.5], 0., 1.8);
    }
    // Serpent Column (324 CE, bronze tripod base) at x = 0.
    s.roundel(BRONZE, [0., 0.], &[(0.72, 0.), (0.64, 4.8), (0.42, 5.4)]);

    // Obelisk of Theodosius (390 CE) at x = -38.
    if has_theodosius {
        s.block(MARBLE, [-38., 0., 5.2, 5.2], 0., 3.2);
        s.taper(GRANITE_PINK, [-38., 0., 2.8, 2.8], 3.2, 23.3, [1.6, 1.6]);
        s.taper(GRANITE_PINK, [-38., 0., 1.6, 1.6], 23.3, 25.5, [0.15, 0.15]);
    }
    // Walled Obelisk of Constantine VII (940 CE) at x = +38.
    if has_walled {
        s.block(MARBLE, [38., 0., 5.8, 5.8], 0., 3.0);
        s.taper(LIMESTONE, [38., 0., 3.4, 3.4], 3.0, 29.5, [1.9, 1.9]);
        s.taper(LIMESTONE, [38., 0., 1.9, 1.9], 29.5, 32.0, [0.15, 0.15]);
    }

    if full_stands || ruined_stands {
        let h = if full_stands { 16.0 } else { 7.5 };
        // Track floor & U-shaped seating tiers opening west (negative x = carceres).
        s.block(SAND, [-15., 0., 310., 76.], 0., 0.65);
        for side in [-1.0_f32, 1.0] {
            let z = side * 48.;
            let steps = s.steps(4, 3, 2);
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let y1 = h * (t + 1. / steps as f32);
                let zs = z - side * (1. - t) * 10.;
                let len = if ruined_stands && i > 0 { 220. } else { 300. };
                s.block(LIMESTONE, [-10., zs, len, 12.], 0., y1);
            }
            if full_stands {
                // Imperial box (Kathisma) accent on the south-east flank.
                if side > 0. {
                    s.block(MARBLE, [-10., 46., 32., 18.], 0., h + 6.5);
                }
            }
        }
        // Curved southern Sphendone (at +x end).
        let arc_n = s.steps(14, 10, 6);
        let sphendone_h = if full_stands { h + 2. } else { 9.5 };
        for i in 0..arc_n {
            let a = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::PI * (i as f32 + 0.5) / arc_n as f32;
            let cx = 140. + 48. * a.cos();
            let cz = 48. * a.sin();
            s.block(LIMESTONE, [cx, cz, 14., 14.], 0., sphendone_h);
        }
        // Carceres starting gates closing the north-east end (x = -165).
        if full_stands {
            s.block(CREAM, [-165., 0., 14., 82.], 0., 12.0);
        }
    }
}

/// Valens Aqueduct (Bozdoğan Kemeri, 373 CE): double-tiered Roman masonry arcade.
fn valens_aqueduct(s: &mut Site) {
    let bays = s.steps(44, 28, 16);
    let span = 920.0;
    let bay_w = span / bays as f32;
    let half = span * 0.5;
    // Lower arcade piers (0..15 m) and upper arcade piers (15..27 m).
    for i in 0..=bays {
        let x = -half + i as f32 * bay_w;
        s.block(LIMESTONE, [x, 0., 3.8, 5.2], 0., 14.5);
        s.block(CREAM, [x, 0., 2.8, 4.4], 15.5, 26.2);
    }
    // Lower stringcourse deck and upper water-channel specus reaching 29 m.
    s.block(CREAM, [0., 0., span + 6., 5.4], 14.2, 16.0);
    s.block(LIMESTONE, [0., 0., span + 6., 4.6], 26.0, 29.0);
}

/// Maiden's Tower (Kız Kulesi) on its Bosphorus islet.
fn maidens_tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("baroque");
    // Rocky reef & fortified stone islet plinth.
    s.roundel(STONE, [0., 0.], &[(22., -2.), (20., 1.8), (18., 3.2)]);
    match phase {
        "byzantine" => {
            s.block(LIMESTONE, [0., 0., 18., 18.], 3.0, 7.5);
            s.block(CREAM, [0., 0., 9.5, 9.5], 7.5, 18.0);
            s.block(LIMESTONE, [0., 0., 10.6, 10.6], 18.0, 19.6);
        }
        "ottoman" => {
            s.block(CREAM, [0., 0., 20., 20.], 3.0, 7.5);
            s.block(MARBLE, [0., 0., 10., 10.], 7.5, 16.0);
            s.taper(TERRACOTTA, [0., 0., 11., 11.], 16.0, 21.0, [2.0, 2.0]);
        }
        _ => {
            // 1832 Mahmud II Baroque stone tower with cupola & copper spire (23 m).
            s.block(MARBLE, [0., 0., 22., 22.], 3.0, 7.8);
            s.roundel(MARBLE, [0., 0.], &[(5.2, 7.8), (4.6, 15.8)]);
            s.roundel(CREAM, [0., 0.], &[(5.6, 15.5), (5.6, 16.6), (4.0, 16.8)]);
            s.roundel(
                COPPER_GREEN,
                [0., 0.],
                &[(4.2, 16.8), (2.4, 20.0), (0.12, 23.0)],
            );
        }
    }
}

/// Galata Tower (Christea Turris, 1348 CE; conical Ottoman roof 1832+).
fn galata_tower(s: &mut Site) {
    let phase = s.phase.unwrap_or("ottoman");
    s.roundel(STONE, [0., 0.], &[(9.8, 0.), (9.4, 5.5)]);
    if phase == "genoese" {
        s.roundel(LIMESTONE, [0., 0.], &[(8.8, 5.5), (8.2, 41.0)]);
        s.roundel(CREAM, [0., 0.], &[(8.8, 41.0), (8.8, 44.0)]);
    } else {
        s.roundel(LIMESTONE, [0., 0.], &[(8.8, 5.5), (7.6, 40.5)]);
        // Upper observation balcony & drum.
        s.roundel(CREAM, [0., 0.], &[(8.5, 40.0), (8.5, 42.0), (7.0, 42.2)]);
        s.roundel(MARBLE, [0., 0.], &[(6.8, 42.2), (6.6, 47.0)]);
        // Tall conical lead roof reaching ~62.6 m (top_m: 63).
        s.roundel(LEAD, [0., 0.], &[(7.2, 46.8), (0.15, 62.0)]);
        s.roundel(GOLD, [0., 0.], &[(0.28, 62.0), (0.04, 63.0)]);
    }
}

/// Anadolu Hisarı (1394 CE): Bayezid I's Asian Bosphorus fortress.
fn anadolu_hisari(s: &mut Site) {
    // Outer curtain wall ring.
    s.block(LIMESTONE, [0., 26., 70., 4.5], 0., 9.0);
    s.block(LIMESTONE, [0., -26., 70., 4.5], 0., 9.0);
    s.block(LIMESTONE, [35., 0., 4.5, 52.], 0., 9.0);
    s.block(LIMESTONE, [-35., 0., 4.5, 52.], 0., 9.0);
    for (x, z) in [(-35., -26.), (35., -26.), (-35., 26.), (35., 26.)] {
        s.roundel(CREAM, [x, z], &[(5.5, 0.), (5.2, 13.5)]);
    }
    // Tall central rectangular keep (~25 m).
    s.block(CREAM, [0., 0., 20., 16.], 0., 25.0);
    s.block(LIMESTONE, [0., 0., 21., 17.], 23.8, 25.4);
}

/// Rumeli Hisarı (1452 CE): Mehmed II's European Bosphorus fortress with three great towers.
fn rumeli_hisari(s: &mut Site) {
    // Stepped perimeter curtain walls.
    s.block(LIMESTONE, [0., 48., 220., 6.], 0., 13.0);
    s.block(LIMESTONE, [0., -48., 220., 6.], 0., 13.0);
    s.block(LIMESTONE, [-110., 0., 6., 96.], 0., 14.0);
    s.block(LIMESTONE, [110., 0., 6., 96.], 0., 14.0);
    // Three iconic giant cylindrical towers: Saruca Pasha (NW), Halil Pasha (NE/sea), Zağanos Pasha (SW).
    for (x, z, r, h) in [
        (-86., -38., 12.5, 32.0),
        (92., 0., 13.0, 29.0),
        (-64., 42., 11.5, 28.0),
    ] {
        s.roundel(CREAM, [x, z], &[(r, 0.), (r * 0.94, h)]);
        s.roundel(LEAD, [x, z], &[(r * 0.98, h), (0.2, h + 11.0)]);
    }
    // Smaller wall watchtowers.
    if s.near() {
        for (x, z) in [(0., -48.), (48., -48.), (0., 48.), (54., 48.)] {
            s.roundel(LIMESTONE, [x, z], &[(5.5, 0.), (5.2, 18.0)]);
        }
    }
}

/// Grand Bazaar (Kapalıçarşı): Cevahir Bedesten (1461) expanding into the covered market (1550+).
fn grand_bazaar(s: &mut Site) {
    let expanded = s.phase == Some("expanded");
    // Cevahir Bedesten core (thick stone hall with 15 domes).
    s.block(CREAM, [0., 0., 56., 40.], 0., 11.0);
    for ix in -2..=2 {
        for iz in -1..=1 {
            s.dome_on(LEAD, [ix as f32 * 10.5, iz as f32 * 12.], 11.0, 4.4, 3.2);
        }
    }
    if expanded {
        // Vaulted bazaar grid surrounding the Bedesten.
        for (x, z, w, d) in [
            (0., 48., 190., 36.),
            (0., -48., 190., 36.),
            (-68., 0., 54., 92.),
            (68., 0., 54., 92.),
        ] {
            s.block(LIMESTONE, [x, z, w, d], 0., 8.5);
            s.block(TERRACOTTA, [x, z, w - 2., d - 2.], 8.5, 9.6);
        }
        // Row of small market domes along the main vaulted avenues.
        let count = s.steps(7, 5, 3);
        for side in [-1.0_f32, 1.0] {
            for i in 0..count {
                let x = -78. + 156. * i as f32 / (count - 1).max(1) as f32;
                s.dome_on(LEAD, [x, side * 48.], 9.5, 4.2, 2.8);
            }
        }
    }
}

/// Fatih Mosque (1470 original, 1766 earthquake ruin, 1771 Mustafa III rebuild).
fn fatih_mosque(s: &mut Site) {
    match s.phase.unwrap_or("rebuilt") {
        "ruined" => {
            s.block(CREAM, [20., 0., 58., 54.], 0., 5.5);
            s.block(CHARRED, [20., 0., 42., 38.], 5.5, 7.2);
            s.block(MARBLE, [-38., 0., 52., 52.], 0., 4.0);
            for z in [-26., 26.] {
                s.roundel(CREAM, [-12., z], &[(2.5, 0.), (2.0, 14.0)]);
            }
        }
        "original" => {
            s.block(MARBLE, [-36., 0., 52., 52.], 0., 0.8);
            for z in [-25., 25.] {
                s.block(CREAM, [-36., z, 52., 5.], 0., 7.0);
            }
            s.block(CREAM, [-60., 0., 5., 52.], 0., 7.0);
            s.block(CREAM, [24., 0., 54., 54.], 0., 16.0);
            s.dome_on(LEAD, [24., 0.], 16.0, 13.0, 13.0);
            s.dome_on(LEAD, [42., 0.], 15.0, 10.5, 9.0);
            for z in [-26., 26.] {
                minaret(s, [-4., z], 11.0, 1.45, 48.0, 1);
            }
        }
        _ => {
            // 1771 Baroque rebuild with central dome, 4 half-domes & twin 2-balcony minarets.
            s.block(MARBLE, [-38., 0., 54., 54.], 0., 0.8);
            for z in [-26., 26.] {
                s.block(CREAM, [-38., z, 54., 5.5], 0., 7.5);
            }
            s.block(CREAM, [-63., 0., 5.5, 54.], 0., 7.5);
            s.block(CREAM, [26., 0., 62., 62.], 0., 16.5);
            s.block(MARBLE, [26., 0., 36., 36.], 16.5, 24.5);
            s.dome_on(LEAD, [26., 0.], 24.5, 11.5, 12.0);
            for (dx, dz) in [(16., 0.), (-16., 0.), (0., 16.), (0., -16.)] {
                s.dome_on(LEAD, [26. + dx, dz], 16.5, 9.5, 7.5);
            }
            for z in [-30., 30.] {
                minaret(s, [-6., z], 12.0, 1.65, 58.0, 2);
            }
        }
    }
}

/// Topkapı Palace (1478 Mehmed II; 1640+ Imperial Harem & Fourth Court kiosks).
fn topkapi_palace(s: &mut Site) {
    let imperial = s.phase == Some("imperial");
    // Second Court paved plaza & arcade wings.
    s.block(SAND, [-65., 0., 110., 110.], 0., 0.65);
    s.block(CREAM, [-120., 0., 14., 106.], 0., 9.0);
    // Middle Gate (Bab-üs Selam) twin conical towers.
    for z in [-14., 14.] {
        s.roundel(LIMESTONE, [-124., z], &[(5.2, 0.), (4.8, 17.0)]);
        s.roundel(LEAD, [-124., z], &[(5.3, 17.0), (0.15, 27.0)]);
    }
    // Tower of Justice (Adalet Kulesi) rising over the Divan.
    s.block(MARBLE, [-45., -56., 10., 10.], 0., 32.0);
    s.roundel(LEAD, [-45., -56.], &[(5.8, 32.0), (0.15, 42.0)]);
    // Third Court & Gate of Felicity.
    s.block(CREAM, [-10., 0., 8., 96.], 0., 8.5);
    s.block(SAND, [40., 0., 90., 96.], 0., 0.65);
    s.block(MARBLE, [32., 0., 28., 22.], 0., 9.0);
    s.taper(TERRACOTTA, [32., 0., 31., 25.], 9.0, 13.5, [18., 1.5]);
    // Fatih Pavilion overlooking the Bosphorus.
    s.block(CREAM, [76., 38., 34., 26.], 0., 12.0);
    s.taper(LEAD, [76., 38., 36., 28.], 12.0, 16.5, [18., 2.0]);
    if imperial {
        // Harem complex domes along the north-west flank.
        s.block(LIMESTONE, [10., -68., 96., 44.], 0., 11.5);
        for ix in -2..=2 {
            s.dome_on(LEAD, [10. + ix as f32 * 18., -68.], 11.5, 6.2, 4.5);
        }
        // Fourth Court: Baghdad and Revan Kiosks.
        for (x, z) in [(122., -18.), (128., 24.)] {
            s.block(MARBLE, [x, z, 18., 18.], 0., 9.5);
            s.dome_on(LEAD, [x, z], 9.5, 6.5, 5.2);
        }
    }
}

/// Süleymaniye Mosque (1550 foundation, 1557 completed by Mimar Sinan).
fn suleymaniye_mosque(s: &mut Site) {
    let built = s.phase != Some("foundation");
    let wall_h = if built { 16.0 } else { 5.0 };
    s.block(CREAM, [28., 0., 62., 66.], 0., wall_h);
    s.block(MARBLE, [-38., 0., 64., 62.], 0., 0.8);
    if !built {
        for (x, z) in [(-4., -32.), (-4., 32.), (-68., -29.), (-68., 29.)] {
            s.roundel(CREAM, [x, z], &[(2.5, 0.), (2.0, 6.5)]);
        }
        return;
    }
    // Central dome (53 m crown) & east/west half-domes.
    s.block(MARBLE, [28., 0., 36., 36.], wall_h, 30.0);
    s.dome_on(LEAD, [28., 0.], 30.0, 14.2, 23.0);
    for dx in [-20., 20.] {
        s.dome_on(LEAD, [28. + dx, 0.], wall_h, 13.0, 13.5);
    }
    for z in [-25., 25.] {
        for dx in [-14., 0., 14.] {
            s.dome_on(LEAD, [28. + dx, z], wall_h, 6.8, 5.5);
        }
    }
    // Arcaded courtyard (revak) with small lead domes.
    for z in [-29., 29.] {
        s.block(CREAM, [-38., z, 64., 5.5], 0., 7.8);
    }
    s.block(CREAM, [-68., 0., 5.5, 62.], 0., 7.8);
    // Four minarets: two 74 m (3 balconies) at prayer-hall corners, two 56 m (2 balconies) at courtyard corners.
    for z in [-32., 32.] {
        minaret(s, [-4., z], 14.0, 1.9, 74.0, 3);
    }
    for z in [-29., 29.] {
        minaret(s, [-68., z], 11.0, 1.65, 56.0, 2);
    }
}

/// Dolmabahçe Palace (1856 waterfront palace, 1895 Neo-Baroque clock tower).
fn dolmabahce_palace(s: &mut Site) {
    let clock_tower = s.phase == Some("clocktower");
    // Neo-baroque waterfront Selamlık & Harem wings flanking the domed Ceremonial Hall.
    s.block(MARBLE, [0., 0., 250., 34.], 0., 15.5);
    s.block(CREAM, [0., 0., 252., 36.], 14.5, 16.2);
    s.block(MARBLE, [0., 0., 54., 46.], 0., 22.0);
    s.dome_on(LEAD, [0., 0.], 22.0, 14.5, 14.0);
    // Bosphorus quay promenade and arched gates.
    s.block(SAND, [0., 30., 280., 16.], 0., 0.8);
    for x in [-90., 0., 90.] {
        s.block(CREAM, [x, 38., 10., 4.], 0., 8.5);
    }
    if s.near() {
        s.facade(DARK, [0., 0., 250., 34.], 1.0, 14.5, false);
    }
    if clock_tower {
        // 27 m Neo-Baroque Dolmabahçe Clock Tower on the south plaza.
        s.block(MARBLE, [-138., 22., 9.0, 9.0], 0., 9.0);
        s.block(CREAM, [-138., 22., 7.0, 7.0], 9.0, 21.0);
        s.block(MARBLE, [-138., 22., 5.2, 5.2], 21.0, 25.0);
        s.roundel(LEAD, [-138., 22.], &[(2.6, 25.0), (0.15, 27.0)]);
        clock(s, -138., 25.8, 22.5, 1.4);
    }
}

/// Küçük Çamlıca TV & Radio Tower (2021): 369 m tulip-profile tower and broadcast spire.
fn camlica_tower(s: &mut Site) {
    // Landscaped podium.
    s.roundel(STONE, [0., 0.], &[(24., 0.), (22., 5.0)]);
    // Sculpted tulip-curved concrete shaft (0..220 m).
    s.roundel(
        WHITE,
        [0., 0.],
        &[
            (11.5, 5.0),
            (7.5, 55.0),
            (6.2, 115.0),
            (8.0, 148.0),
            (13.5, 168.0),
            (11.0, 185.0),
            (5.5, 205.0),
            (4.0, 221.0),
        ],
    );
    // Glazed observation pods ring around 155–175 m.
    if s.near() {
        s.roundel(GLASS, [0., 0.], &[(13.8, 162.0), (13.8, 174.0)]);
    }
    // Steel broadcast antenna mast rising to 369 m.
    s.roundel(
        METAL,
        [0., 0.],
        &[(2.6, 221.0), (1.1, 310.0), (0.25, 369.0)],
    );
}
