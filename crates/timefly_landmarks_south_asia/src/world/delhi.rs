//! Historic Delhi monuments (ranks 1002–1016): Qutb Minar, Tughlaqabad Fort,
//! Hauz Khas, Firoz Shah Kotla, Purana Qila, Lodhi Gardens, Humayun's Tomb,
//! Jantar Mantar, Safdarjung's Tomb, Gurudwara Bangla Sahib, Rashtrapati Bhavan,
//! Parliament House, India Gate, Connaught Place, and Akshardham.
use super::*;

const SANDSTONE: Colour = [174, 92, 68];
const RED_SANDSTONE: Colour = [156, 68, 52];
const BUFF: Colour = [198, 168, 128];
const QUARTZITE: Colour = [132, 122, 108];
const MARBLE: Colour = [232, 228, 220];
const CREAM: Colour = [224, 214, 196];
const COPPER: Colour = [92, 128, 114];
const PINK_STONE: Colour = [212, 152, 134];
const TERRACOTTA: Colour = [182, 88, 62];
const IRON_PILLAR: Colour = [64, 58, 54];
const TEAL_TILE: Colour = [66, 128, 138];
const GOLD: Colour = [230, 173, 53];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "delhi-qutb-minar" => qutb_minar(s),
        "delhi-tughlaqabad-fort" => tughlaqabad_fort(s),
        "delhi-hauz-khas" => hauz_khas(s),
        "delhi-firoz-shah-kotla" => firoz_shah_kotla(s),
        "delhi-purana-qila" => purana_qila(s),
        "delhi-lodhi-gardens" => lodhi_gardens(s),
        "delhi-humayuns-tomb" => humayuns_tomb(s),
        "delhi-jantar-mantar" => jantar_mantar(s),
        "delhi-safdarjung-tomb" => safdarjung_tomb(s),
        "delhi-gurudwara-bangla-sahib" => bangla_sahib(s),
        "delhi-rashtrapati-bhavan" => rashtrapati_bhavan(s),
        "delhi-parliament-house" => parliament_house(s),
        "delhi-india-gate" => india_gate(s),
        "delhi-connaught-place" => connaught_place(s),
        "delhi-akshardham" => akshardham(s),
        _ => return None,
    }
    Some(())
}

/// Onion/bulbous Mughal dome on a cylindrical drum with lotus finial.
fn onion_dome(s: &mut Site, p: [f32; 2], y0: f32, r: f32, h: f32, c: Colour) {
    let profile = [
        (r * 0.94, y0),
        (r * 0.94, y0 + h * 0.22),
        (r * 1.06, y0 + h * 0.44),
        (r * 0.92, y0 + h * 0.68),
        (r * 0.48, y0 + h * 0.88),
        (0.20, y0 + h),
    ];
    s.roundel(c, p, &profile);
    s.roundel(GOLD, p, &[(0.32, y0 + h), (0.06, y0 + h + h * 0.22)]);
}

/// Small domed chhatri kiosk on four square corner piers.
fn chhatri(s: &mut Site, p: [f32; 2], y0: f32, w: f32, h: f32, body: Colour, dome: Colour) {
    let [x, z] = p;
    let d = w * 0.36;
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            s.block(body, [x + sx * d, z + sz * d, 0.9, 0.9], y0, y0 + h * 0.55);
        }
    }
    s.block(body, [x, z, w, w], y0 + h * 0.52, y0 + h * 0.62);
    onion_dome(s, p, y0 + h * 0.62, w * 0.38, h * 0.50, dome);
}

/// Qutb Minar complex (400 CE Iron Pillar -> 1193 -> 1220 -> 1311 -> 1369 72.5 m).
fn qutb_minar(s: &mut Site) {
    let phase = s.phase.unwrap_or("final");
    // Raised courtyard platform and Gupta-era rustless Iron Pillar (c. 400 CE).
    s.block(BUFF, [0., 0., 110., 80.], 0., 1.2);
    s.roundel(IRON_PILLAR, [-18., 0.], &[(0.28, 1.2), (0.20, 8.4)]);
    if phase == "pillar" {
        return;
    }
    // Quwwat-ul-Islam Mosque arcades around courtyard.
    s.block(SANDSTONE, [-36., 0., 10., 56.], 1.2, 13.5);
    s.block(SANDSTONE, [-12., -28., 52., 8.], 1.2, 9.0);
    s.block(SANDSTONE, [-12., 28., 52., 8.], 1.2, 9.0);

    // Lower fluted sandstone storey (Qutb-ud-din Aibak, 1193-1199).
    let mp = [26., -10.];
    s.roundel(RED_SANDSTONE, mp, &[(7.15, 1.2), (6.0, 29.0)]);
    s.roundel(SANDSTONE, mp, &[(6.6, 28.5), (6.6, 30.0)]);
    if matches!(phase, "iltutmish" | "alai" | "final") {
        // Storeys 2, 3, and 4 (Iltutmish, c. 1220).
        s.roundel(SANDSTONE, mp, &[(5.6, 30.0), (4.6, 45.0)]);
        s.roundel(SANDSTONE, mp, &[(5.1, 44.5), (5.1, 45.8)]);
        s.roundel(RED_SANDSTONE, mp, &[(4.3, 45.8), (3.4, 57.5)]);
        s.roundel(SANDSTONE, mp, &[(3.8, 57.0), (3.8, 58.2)]);
        let s4_top = if phase == "final" { 65.5 } else { 68.0 };
        s.roundel(MARBLE, mp, &[(3.1, 58.2), (2.4, s4_top)]);
    }
    if matches!(phase, "alai" | "final") {
        // Alai Darwaza (1311): red sandstone & marble gateway south of mosque.
        s.block(RED_SANDSTONE, [-2., 34., 17., 17.], 1.2, 14.0);
        s.block(MARBLE, [-2., 34., 17.4, 17.4], 12.8, 13.8);
        s.roundel(MARBLE, [-2., 34.], &[(6.2, 14.0), (5.5, 17.8), (0.2, 19.6)]);
        // Unfinished base of Alai Minar north of mosque.
        s.roundel(QUARTZITE, [-14., -42.], &[(12.5, 1.2), (11.2, 24.5)]);
    }
    if phase == "final" {
        // Firoz Shah Tughlaq's top marble-and-sandstone storey (1369) reaching 72.5 m.
        s.roundel(MARBLE, mp, &[(2.2, 65.5), (1.35, 72.5)]);
    }
}

/// Tughlaqabad Fort & Tomb of Ghiyasuddin Tughlaq (1321 / 1325).
fn tughlaqabad_fort(s: &mut Site) {
    let phase = s.phase.unwrap_or("with_tomb");
    // Battered quartzite citadel mound and bastions.
    s.taper(QUARTZITE, [0., 0., 170., 110.], 0., 14.0, [154., 96.]);
    for [x, z] in [[-76., -48.], [76., -48.], [-76., 48.], [76., 48.]] {
        s.roundel(QUARTZITE, [x, z], &[(11.0, 0.), (9.2, 17.5)]);
    }
    // Bijai Mandal / inner citadel palace keep.
    s.block(QUARTZITE, [-24., -10., 46., 34.], 14.0, 22.5);
    s.block(SANDSTONE, [-24., -10., 18., 16.], 22.5, 26.0);
    if phase == "with_tomb" {
        // Causeway leading south to Ghiyasuddin Tughlaq's fortified pentagon tomb (1325).
        s.block(QUARTZITE, [26., 70., 12., 48.], 0., 6.0);
        s.taper(QUARTZITE, [26., 106., 48., 44.], 0., 9.0, [44., 40.]);
        s.taper(
            RED_SANDSTONE,
            [26., 106., 18.5, 18.5],
            9.0,
            19.5,
            [15.5, 15.5],
        );
        s.roundel(
            MARBLE,
            [26., 106.],
            &[(6.8, 19.5), (6.5, 22.8), (4.0, 26.0), (0.2, 27.6)],
        );
    }
}

/// Hauz Khas reservoir, madrasa and Tomb of Firoz Shah Tughlaq (1300 / 1354).
fn hauz_khas(s: &mut Site) {
    let phase = s.phase.unwrap_or("madrasa");
    // Alauddin Khilji's stepped royal reservoir (1300).
    s.block(QUARTZITE, [0., -20., 112., 72.], 0., 2.2);
    s.block(WATER, [0., -20., 100., 60.], 1.0, 2.0);
    if phase == "madrasa" {
        // L-shaped two-storey stone madrasa along east & south banks (1354).
        s.block(QUARTZITE, [0., 22., 96., 16.], 0., 12.5);
        s.block(QUARTZITE, [44., -6., 16., 52.], 0., 12.5);
        // Tomb of Firoz Shah Tughlaq at the corner with white lime-plaster dome.
        s.taper(BUFF, [42., 24., 16., 16.], 0., 13.5, [14.6, 14.6]);
        s.roundel(CREAM, [42., 24.], &[(5.8, 13.5), (5.2, 17.5), (0.2, 20.5)]);
        for [x, z] in [[-28., 22.], [-10., 22.], [12., 22.]] {
            chhatri(s, [x, z], 12.5, 5.2, 5.6, BUFF, CREAM);
        }
    }
}

/// Firoz Shah Kotla citadel, Jami Masjid & Ashokan Pillar pavilion (1354).
fn firoz_shah_kotla(s: &mut Site) {
    s.block(QUARTZITE, [0., 0., 140., 96.], 0., 9.0);
    // Stepped pyramid pavilion (Ashokan Pillar platform).
    s.block(QUARTZITE, [-24., -16., 32., 32.], 9.0, 14.0);
    s.block(QUARTZITE, [-24., -16., 24., 24.], 14.0, 18.5);
    s.block(QUARTZITE, [-24., -16., 15., 15.], 18.5, 22.0);
    // Mauryan sandstone Ashokan Pillar transported from Topra (3rd c. BCE, 13.1 m).
    s.roundel(BUFF, [-24., -16.], &[(0.85, 22.0), (0.55, 35.1)]);
    // Ruined Jami Masjid terrace to the south.
    s.block(QUARTZITE, [22., 18., 46., 36.], 9.0, 16.5);
    s.block(QUARTZITE, [40., 18., 10., 36.], 16.5, 21.0);
}

/// Purana Qila (Dinpanah / Shergarh, 1533 / 1541).
fn purana_qila(s: &mut Site) {
    let phase = s.phase.unwrap_or("interior");
    // Rectangular quartzite & red-sandstone fortified curtain.
    s.block(QUARTZITE, [0., 0., 170., 130.], 0., 2.0);
    for [x, z, l, w] in [
        [0., -62., 170., 8.],
        [0., 62., 170., 8.],
        [-82., 0., 8., 130.],
        [82., 0., 8., 130.],
    ] {
        s.taper(QUARTZITE, [x, z, l, w], 0., 17.5, [l - 1.5, w - 1.5]);
    }
    // Bada Darwaza (western double-bastioned gateway).
    s.block(RED_SANDSTONE, [-84., 0., 16., 28.], 0., 21.0);
    for sz in [-1., 1.] {
        s.roundel(RED_SANDSTONE, [-84., sz * 15.], &[(7.2, 0.), (6.5, 21.5)]);
        chhatri(s, [-84., sz * 15.], 21.5, 5.4, 5.5, SANDSTONE, MARBLE);
    }
    if phase == "interior" {
        // Qila-i-Kuhna Mosque (1541).
        s.block(RED_SANDSTONE, [24., -16., 16., 48.], 2.0, 15.0);
        s.block(MARBLE, [24., -16., 16.6, 16.], 2.0, 18.0);
        s.roundel(
            MARBLE,
            [24., -16.],
            &[(6.0, 18.0), (5.5, 21.8), (0.2, 23.6)],
        );
        // Sher Mandal octagonal library tower (1541).
        s.roundel(RED_SANDSTONE, [14., 26.], &[(7.5, 2.0), (7.5, 16.0)]);
        chhatri(s, [14., 26.], 16.0, 6.2, 6.2, RED_SANDSTONE, MARBLE);
    }
}

/// Lodhi Gardens: Muhammad Shah Tomb (1444) and Bada/Shisha Gumbad (1494).
fn lodhi_gardens(s: &mut Site) {
    let phase = s.phase.unwrap_or("complete");
    s.block(GRASS, [0., 0., 140., 96.], 0., 0.6);
    // Octagonal Tomb of Muhammad Shah (1444).
    s.roundel(BUFF, [-40., 0.], &[(14.5, 0.6), (14.5, 11.5)]);
    s.roundel(
        QUARTZITE,
        [-40., 0.],
        &[(8.8, 11.5), (8.2, 18.5), (0.2, 22.0)],
    );
    if phase == "complete" {
        // Bada Gumbad (1494) & mosque.
        s.block(QUARTZITE, [30., -14., 22., 22.], 0.6, 17.0);
        s.roundel(
            QUARTZITE,
            [30., -14.],
            &[(8.0, 17.0), (7.5, 22.5), (0.2, 25.5)],
        );
        s.block(BUFF, [48., -14., 12., 34.], 0.6, 12.5);
        // Shisha Gumbad (glazed blue tile band).
        s.block(BUFF, [30., 26., 20., 20.], 0.6, 14.0);
        s.block(TEAL_TILE, [30., 26., 20.4, 20.4], 12.2, 13.4);
        s.roundel(
            QUARTZITE,
            [30., 26.],
            &[(7.2, 14.0), (6.4, 19.2), (0.2, 21.8)],
        );
    }
}

/// Humayun's Tomb (1570, UNESCO Mughal charbagh mausoleum).
fn humayuns_tomb(s: &mut Site) {
    // Charbagh garden plinth & raised red-sandstone terrace.
    s.block(GRASS, [0., 0., 180., 180.], 0., 0.6);
    s.block(SANDSTONE, [0., 0., 94., 94.], 0.6, 7.2);
    // Main chamfered square pavilion with marble inlay bands & tall central pishtaqs.
    s.block(RED_SANDSTONE, [0., 0., 48., 48.], 7.2, 20.5);
    s.block(MARBLE, [0., 0., 48.5, 48.5], 19.6, 20.8);
    for [x, z, l, w] in [
        [0., -24., 18., 6.],
        [0., 24., 18., 6.],
        [-24., 0., 6., 18.],
        [24., 0., 6., 18.],
    ] {
        s.block(RED_SANDSTONE, [x, z, l, w], 7.2, 25.0);
        s.block(MARBLE, [x, z, l + 0.4, w + 0.4], 24.0, 25.3);
    }
    // High drum & double bulbous white marble dome reaching 47 m.
    s.roundel(RED_SANDSTONE, [0., 0.], &[(10.8, 20.5), (10.8, 28.5)]);
    onion_dome(s, [0., 0.], 28.5, 10.6, 15.2, MARBLE);
    // Four corner chhatris.
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            chhatri(
                s,
                [sx * 16.5, sz * 16.5],
                20.5,
                6.8,
                8.2,
                RED_SANDSTONE,
                MARBLE,
            );
        }
    }
}

/// Jantar Mantar masonry astronomical observatory (1724).
fn jantar_mantar(s: &mut Site) {
    s.block(GRASS, [0., 0., 120., 100.], 0., 0.6);
    // Samrat Yantra: towering triangular gnomon (21 m high) with flanking marble quadrants.
    s.taper(TERRACOTTA, [-22., 0., 38., 6.], 0.6, 21.5, [12., 4.]);
    for sz in [-1., 1.] {
        s.block(CREAM, [-18., sz * 18., 22., 8.], 0.6, 10.5);
    }
    // Misra Yantra: stepped composite masonry dial.
    s.block(TERRACOTTA, [26., -16., 28., 12.], 0.6, 14.5);
    s.block(CREAM, [26., -16., 18., 13.], 5.0, 11.5);
    // Jai Prakash & Rama Yantra circular stone cylinders.
    s.roundel(TERRACOTTA, [22., 20.], &[(11.5, 0.6), (11.5, 9.2)]);
    s.roundel(CREAM, [22., 20.], &[(9.5, 8.6), (9.5, 9.4)]);
    s.roundel(TERRACOTTA, [-6., 28.], &[(8.8, 0.6), (8.8, 6.2)]);
}

/// Safdarjung's Tomb (1754, late Mughal charbagh mausoleum).
fn safdarjung_tomb(s: &mut Site) {
    s.block(GRASS, [0., 0., 130., 130.], 0., 0.6);
    s.block(BUFF, [0., 0., 56., 56.], 0.6, 5.2);
    s.block(PINK_STONE, [0., 0., 32., 32.], 5.2, 16.5);
    s.block(MARBLE, [0., 0., 32.4, 32.4], 15.8, 16.8);
    // Corner octagonal turret towers.
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            s.roundel(PINK_STONE, [sx * 16., sz * 16.], &[(3.2, 5.2), (3.0, 18.2)]);
            chhatri(s, [sx * 16., sz * 16.], 18.2, 4.4, 5.0, BUFF, MARBLE);
        }
    }
    onion_dome(s, [0., 0.], 16.5, 8.2, 14.5, MARBLE);
}

/// Gurudwara Bangla Sahib (1783 shrine & sarovar / 1947 gilded domes).
fn bangla_sahib(s: &mut Site) {
    let phase = s.phase.unwrap_or("gilded");
    let dome_c = if phase == "gilded" { GOLD } else { MARBLE };
    // Sacred sarovar reflection pool.
    s.block(MARBLE, [24., 0., 76., 68.], 0., 1.2);
    s.block(WATER, [24., 0., 64., 56.], 0.6, 1.0);
    // Main white marble sanctuary hall.
    s.block(MARBLE, [-32., 0., 38., 44.], 0., 12.0);
    onion_dome(s, [-32., 0.], 12.0, 7.6, 12.5, dome_c);
    for [x, z] in [[-44., -15.], [-44., 15.], [-20., -15.], [-20., 15.]] {
        chhatri(s, [x, z], 12.0, 4.6, 5.5, MARBLE, dome_c);
    }
}

/// Rashtrapati Bhavan (Viceroy's House, Edwin Lutyens, 1929).
fn rashtrapati_bhavan(s: &mut Site) {
    // Broad red-and-cream sandstone plinth along Raisina Hill.
    s.block(RED_SANDSTONE, [0., 0., 185., 112.], 0., 7.0);
    s.block(CREAM, [0., 0., 178., 96.], 7.0, 21.5);
    // Projecting classical corner pavilions & front portico.
    for sx in [-1., 1.] {
        s.block(CREAM, [sx * 72., 0., 34., 104.], 7.0, 22.8);
    }
    s.block(MARBLE, [0., -48., 42., 18.], 7.0, 23.0);
    // Monumental stepped sandstone drum & Sanchi-inspired copper dome reaching 55 m.
    s.block(RED_SANDSTONE, [0., 0., 38., 38.], 21.5, 29.0);
    s.roundel(CREAM, [0., 0.], &[(16.2, 29.0), (16.2, 37.5)]);
    s.roundel(
        COPPER,
        [0., 0.],
        &[(15.8, 37.5), (14.4, 44.5), (9.5, 50.5), (0.4, 54.0)],
    );
    s.roundel(GOLD, [0., 0.], &[(0.8, 54.0), (0.12, 55.5)]);
}

/// Parliament House (circular Sansad Bhavan 1927 + triangular New Parliament 2023).
fn parliament_house(s: &mut Site) {
    let phase = s.phase.unwrap_or("old");
    // Circular colonnaded Sansad Bhavan (1927, radius ~85 m, height ~27 m).
    s.roundel(RED_SANDSTONE, [-30., 0.], &[(78.0, 0.), (78.0, 4.5)]);
    s.roundel(CREAM, [-30., 0.], &[(74.0, 4.5), (74.0, 21.5)]);
    s.roundel(MARBLE, [-30., 0.], &[(32.0, 21.5), (30.5, 27.0)]);
    if s.full() {
        let cols = 28;
        for i in 0..cols {
            let a = TAU * i as f32 / cols as f32;
            s.roundel(
                CREAM,
                [-30. + a.cos() * 75.2, a.sin() * 75.2],
                &[(1.1, 4.5), (1.0, 21.0)],
            );
        }
    }
    if phase == "with_new" {
        // Triangular New Parliament (2023) adjacent to the east.
        let pts = [
            Vec2::new(62., -46.),
            Vec2::new(138., 0.),
            Vec2::new(62., 46.),
        ];
        let b = s.m.part(RED_SANDSTONE);
        prism(b, &pts, 0., 21.0, true);
        let b = s.m.part(BUFF);
        prism(b, &pts, 21.0, 22.0, false);
        prism_colliders(&mut s.m, &pts, 0., 22.0);
        s.roundel(GOLD, [88., 0.], &[(8.0, 22.0), (6.5, 26.5)]);
    }
}

/// India Gate (1931) and George V Canopy (1936).
fn india_gate(s: &mut Site) {
    let phase = s.phase.unwrap_or("with_canopy");
    // Twin piers supporting a 42 m triumphal arch spanning Kartavya Path.
    s.block(BUFF, [0., 0., 28., 11.], 0., 1.8);
    s.block(BUFF, [-9.5, 0., 8.5, 10.2], 1.8, 28.0);
    s.block(BUFF, [9.5, 0., 8.5, 10.2], 1.8, 28.0);
    // Arch lintel, deep cornice and stepped attic dome.
    s.block(BUFF, [0., 0., 27.5, 10.2], 25.0, 34.5);
    s.block(SANDSTONE, [0., 0., 29.0, 11.4], 34.5, 36.2);
    s.block(BUFF, [0., 0., 22.0, 8.8], 36.2, 41.2);
    s.block(SANDSTONE, [0., 0., 18.0, 7.6], 41.2, 42.2);
    if phase == "with_canopy" {
        // Sandstone canopy 150 m east of the arch (shifted in to fit 220 m pad).
        chhatri(s, [62., 0.], 0., 10.5, 18.5, BUFF, BUFF);
    }
}

/// Connaught Place (1933): concentric Georgian white-colonnaded rings.
fn connaught_place(s: &mut Site) {
    s.block(GRASS, [0., 0., 190., 190.], 0., 0.6);
    // Central Park mound & colonnade rings.
    s.roundel(GRASS, [0., 0.], &[(42., 0.6), (40., 2.2)]);
    let segs = s.steps(16, 12, 8);
    for (r, h, d) in [(58., 12.5, 16.), (84., 13.5, 14.)] {
        for i in 0..segs {
            let a = TAU * i as f32 / segs as f32;
            let x = a.cos() * r;
            let z = a.sin() * r;
            s.block(MARBLE, [x, z, d, 16.], 0.6, h);
        }
    }
}

/// Swaminarayan Akshardham (2005): carved pink sandstone & white marble temple.
fn akshardham(s: &mut Site) {
    s.block(PINK_STONE, [0., 0., 135., 105.], 0., 3.2);
    // Main Mandir base and hall.
    s.block(PINK_STONE, [0., 0., 76., 64.], 3.2, 18.0);
    s.block(MARBLE, [0., 0., 68., 56.], 18.0, 22.0);
    // Central 43 m ribbed dome & flanking corner domes.
    onion_dome(s, [0., 0.], 22.0, 12.5, 17.5, PINK_STONE);
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            onion_dome(s, [sx * 24., sz * 18.], 22.0, 6.2, 11.0, PINK_STONE);
        }
    }
}
