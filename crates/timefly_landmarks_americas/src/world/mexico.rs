//! Historic Mexico City landmarks from Cuicuilco to Torre Latinoamericana.
use super::*;

const BASALT: Colour = [58, 56, 54];
const TEZONTLE: Colour = [132, 54, 48];
const CANTERA: Colour = [212, 200, 180];
const TLALOC_BLUE: Colour = [58, 124, 168];
const HUITZILOPOCHTLI_RED: Colour = [168, 52, 46];
const GOLD_CUPOLA: Colour = [214, 164, 58];
const ORANGE_CUPOLA: Colour = [196, 118, 44];
const BRONZE: Colour = [110, 88, 52];
const EXCAVATION: Colour = [126, 108, 86];
const PATINA: Colour = [74, 118, 104];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "cuicuilco" => cuicuilco(s),
        "templo-mayor" => templo_mayor(s),
        "mexico-city-cathedral" => mexico_city_cathedral(s),
        "palacio-nacional" => palacio_nacional(s),
        "angel-de-la-independencia" => angel_de_la_independencia(s),
        "palacio-de-bellas-artes" => palacio_de_bellas_artes(s),
        "torre-latinoamericana" => torre_latinoamericana(s),
        "basilica-de-guadalupe" => basilica_de_guadalupe(s),
        _ => return None,
    }
    Some(())
}

pub(super) fn cuicuilco(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            cuicuilco_ruin(s);
            return;
        }
        Some("restored") => {
            cuicuilco_restored(s);
            return;
        }
        _ => {}
    }
    // 4-tiered truncated circular stone pyramid (~110 m base diameter, ~20 m tall).
    s.turn(
        STONE,
        [0., 0.],
        &[
            (55., 0.),
            (52., 5.),
            (46., 5.),
            (43., 10.),
            (37., 10.),
            (34., 15.),
            (28., 15.),
            (26., 20.),
            (0., 20.),
        ],
    );
    // Eastern access ramp and summit altar platform.
    s.taper(PALE, [42., 0., 26., 12.], 0., 18., [8., 11.]);
    s.block(CANTERA, [0., 0., 18., 14.], 20., 22.5);
    s.block(RED, [0., 0., 12., 9.], 22.5, 25.);
}

pub(super) fn cuicuilco_ruin(s: &mut Site) {
    // Dark Pedregal basalt lava mantle lapping around the eroded lower tiers.
    s.turn(
        BASALT,
        [0., 0.],
        &[(58., 0.), (56., 4.), (48., 6.5), (36., 7.5), (0., 7.5)],
    );
    s.turn(
        EXCAVATION,
        [0., 0.],
        &[(40., 7.), (35., 12.), (28., 16.), (22., 18.5), (0., 18.5)],
    );
    s.block(BASALT, [18., 8., 14., 10.], 6., 9.);
}

pub(super) fn cuicuilco_restored(s: &mut Site) {
    // Excavated stone tiers framed by the dark basalt lava ring.
    s.ring(BASALT, Vec2::ZERO, [51., 58.], 0., 4.2);
    s.turn(
        STONE,
        [0., 0.],
        &[
            (51., 0.),
            (49., 5.),
            (43., 5.),
            (40., 10.),
            (34., 10.),
            (31., 15.),
            (26., 15.),
            (24., 19.5),
            (0., 19.5),
        ],
    );
    s.taper(CANTERA, [39., 0., 24., 11.], 0., 17., [7., 10.]);
    s.block(CANTERA, [0., 0., 16., 12.], 19.5, 21.5);
}

pub(super) fn templo_mayor(s: &mut Site) {
    if s.phase == Some("ruins") {
        templo_mayor_ruins(s);
        return;
    }
    // Stepped lime-plastered Aztec pyramid (~80 m base, ~45 m to twin shrines).
    s.block(PALE, [0., 0., 82., 82.], 0., 4.);
    s.taper(WHITE, [0., 0., 78., 78.], 4., 12., [72., 72.]);
    s.taper(WHITE, [0., 0., 68., 68.], 12., 20., [62., 62.]);
    s.taper(WHITE, [0., 0., 58., 58.], 20., 28., [52., 52.]);
    s.taper(WHITE, [0., 0., 48., 48.], 28., 35., [42., 42.]);
    // Twin western stairways (facing -x) with central alfarda balustrades.
    for z in [-11., 11.] {
        s.taper(PALE, [-28., z, 34., 14.], 4., 35., [8., 13.]);
        s.block(STONE, [-28., z - 7.5, 32., 1.8], 4., 16.);
        s.block(STONE, [-28., z + 7.5, 32., 1.8], 4., 16.);
    }
    // Dual summit shrines: north (Tlaloc, blue) and south (Huitzilopochtli, red).
    s.block(WHITE, [4., -10., 16., 14.], 35., 43.);
    s.block(TLALOC_BLUE, [4., -10., 17., 15.], 43., 47.);
    s.block(WHITE, [4., 10., 16., 14.], 35., 43.);
    s.block(HUITZILOPOCHTLI_RED, [4., 10., 17., 15.], 43., 47.);
    // Painted altar steps.
    s.block(TLALOC_BLUE, [-16., -10., 6., 9.], 35., 36.2);
    s.block(HUITZILOPOCHTLI_RED, [-16., 10., 6., 9.], 35., 36.2);
}

pub(super) fn templo_mayor_ruins(s: &mut Site) {
    // Sunken archaeological excavation holding nested construction phases.
    s.block(EXCAVATION, [0., 0., 86., 86.], 0., 1.2);
    s.block(STONE, [-4., 0., 68., 64.], 1.2, 4.5);
    s.block(TEZONTLE, [2., 0., 54., 50.], 4.5, 7.8);
    s.block(PALE, [6., 0., 38., 36.], 7.8, 10.6);
    // Excavated twin stairway remnants and weathered shrine bases.
    for z in [-8., 8.] {
        s.taper(STONE, [-18., z, 24., 11.], 1.2, 9.5, [6., 10.]);
    }
    s.block(TLALOC_BLUE, [6., -8., 10., 9.], 10.6, 12.2);
    s.block(HUITZILOPOCHTLI_RED, [6., 8., 10., 9.], 10.6, 12.2);
}

pub(super) fn mexico_city_cathedral_early(s: &mut Site) {
    // Unfinished colonial masonry walls and rising nave bays (1573–1666).
    s.block(CANTERA, [0., 0., 104., 54.], 0., 2.);
    s.block(STONE, [0., -24., 98., 6.], 2., 16.);
    s.block(STONE, [0., 24., 98., 6.], 2., 16.);
    s.block(STONE, [48., 0., 6., 54.], 2., 18.);
    s.block(CANTERA, [-10., 0., 68., 22.], 2., 14.);
    s.block(DARK, [0., 0., 84., 38.], 2., 3.);
}

pub(super) fn mexico_city_cathedral_mid(s: &mut Site) {
    // Completed nave, transepts, and crossing dome prior to Tolsá's bell towers (1667–1812).
    s.block(CANTERA, [0., 0., 106., 58.], 0., 2.);
    s.block(CANTERA, [2., 0., 98., 50.], 2., 20.);
    s.block(STONE, [2., 0., 100., 24.], 20., 25.);
    s.block(STONE, [-8., 0., 22., 54.], 20., 24.);
    s.block(CANTERA, [-46., 0., 10., 52.], 2., 26.);
    // Central crossing drum and dome.
    s.turn(CANTERA, [-8., 0.], &[(12., 24.), (11.5, 32.), (12.5, 33.)]);
    s.dome_on(PALE, [-8., 0.], 33., 11., 10.);
    s.turn(STONE, [-8., 0.], &[(2.5, 43.), (2.2, 48.), (0., 51.)]);
}

pub(super) fn mexico_city_cathedral(s: &mut Site) {
    match s.phase {
        Some("early") => {
            mexico_city_cathedral_early(s);
            return;
        }
        Some("mid") => {
            mexico_city_cathedral_mid(s);
            return;
        }
        _ => {}
    }
    // Full Metropolitan Cathedral (1813+): nave, crossing dome, clock pediment, twin bell towers.
    mexico_city_cathedral_mid(s);
    // Central clock pediment above the main portal (-x facade).
    s.block(CANTERA, [-47., 0., 10., 18.], 26., 33.);
    s.taper(STONE, [-47., 0., 9., 16.], 33., 37., [5., 6.]);
    // Twin bell towers flanking the southern (-x) portal with bell-shaped cupolas.
    for z in [-21., 21.] {
        s.block(CANTERA, [-47., z, 13., 13.], 2., 40.);
        s.block(PALE, [-47., z, 11.5, 11.5], 40., 50.);
        s.block(CANTERA, [-47., z, 10., 10.], 50., 57.);
        s.turn(
            STONE,
            [-47., z],
            &[
                (5.2, 57.),
                (5.8, 59.),
                (4.4, 62.),
                (3.0, 64.),
                (1.2, 65.5),
                (0., 67.),
            ],
        );
    }
}

pub(super) fn palacio_nacional_early(s: &mut Site) {
    // Two-story colonial tezontle courtyard palace on the east side of the Zócalo (1522–1925).
    s.block(STONE, [0., 0., 200., 106.], 0., 1.8);
    // Outer perimeter wings around two inner courtyards.
    s.block(TEZONTLE, [0., -44., 196., 18.], 1.8, 15.5);
    s.block(TEZONTLE, [0., 44., 196., 18.], 1.8, 15.5);
    s.block(TEZONTLE, [-89., 0., 18., 106.], 1.8, 15.5);
    s.block(TEZONTLE, [89., 0., 18., 106.], 1.8, 15.5);
    s.block(TEZONTLE, [0., 0., 16., 88.], 1.8, 14.5);
    // Pale chiluca stone cornice trim and central entrance bay.
    s.block(CANTERA, [0., -44., 198., 20.], 14.8, 16.4);
    s.block(CANTERA, [0., 44., 198., 20.], 14.8, 16.4);
    s.block(CANTERA, [0., -44., 22., 21.], 1.8, 19.);
}

pub(super) fn palacio_nacional(s: &mut Site) {
    if s.phase == Some("early") {
        palacio_nacional_early(s);
        return;
    }
    // Expanded three-story tezontle palace with elevated central bell parapet (1926+).
    s.block(STONE, [0., 0., 202., 108.], 0., 1.8);
    s.block(TEZONTLE, [0., -45., 198., 18.], 1.8, 21.5);
    s.block(TEZONTLE, [0., 45., 198., 18.], 1.8, 21.5);
    s.block(TEZONTLE, [-90., 0., 18., 108.], 1.8, 21.5);
    s.block(TEZONTLE, [90., 0., 18., 108.], 1.8, 21.5);
    s.block(TEZONTLE, [0., 0., 16., 90.], 1.8, 19.5);
    // Chiluca trim band, corner turrets, and central bell pediment.
    s.block(CANTERA, [0., -45., 200., 20.], 20.5, 22.3);
    s.block(CANTERA, [0., 45., 200., 20.], 20.5, 22.3);
    s.block(CANTERA, [-90., 0., 20., 110.], 20.5, 22.3);
    s.block(CANTERA, [90., 0., 20., 110.], 20.5, 22.3);
    for x in [-90., 90.] {
        s.block(CANTERA, [x, -45., 18., 18.], 22.3, 25.5);
    }
    s.block(CANTERA, [0., -45., 24., 21.], 1.8, 25.5);
    s.block(CANTERA, [0., -45., 10., 14.], 25.5, 29.5);
}

pub(super) fn angel_de_la_independencia(s: &mut Site) {
    // Circular glorieta plaza, stepped granite pedestal, Corinthian column, gilded Winged Victory.
    s.turn(PALE, [0., 0.], &[(32., 0.), (32., 0.8), (0., 0.8)]);
    s.turn(
        STONE,
        [0., 0.],
        &[
            (18., 0.8),
            (18., 1.8),
            (15., 1.8),
            (15., 2.8),
            (12., 2.8),
            (12., 3.8),
            (0., 3.8),
        ],
    );
    s.block(CANTERA, [0., 0., 10., 10.], 3.8, 11.5);
    for [x, z] in [[-4.8, -4.8], [4.8, -4.8], [-4.8, 4.8], [4.8, 4.8]] {
        s.block(BRONZE, [x, z, 2.2, 2.2], 8., 12.2);
    }
    s.block(PALE, [0., 0., 7.6, 7.6], 11.5, 16.5);
    // 36 m shaft & capital reaching ~45 m total height with gilded statue.
    s.turn(
        WHITE,
        [0., 0.],
        &[(2.8, 16.5), (2.4, 20.), (2.1, 38.), (3.1, 40.5), (0., 40.5)],
    );
    s.turn(
        GOLD_CUPOLA,
        [0., 0.],
        &[
            (1.1, 40.5),
            (1.3, 43.2),
            (1.8, 44.5),
            (0.6, 46.5),
            (0., 47.2),
        ],
    );
}

pub(super) fn palacio_de_bellas_artes(s: &mut Site) {
    // White Carrara marble Beaux-Arts/Art Deco palace with stepped yellow-orange cupola.
    s.block(PALE, [0., 0., 100., 72.], 0., 2.5);
    s.block(WHITE, [0., 0., 90., 62.], 2.5, 19.);
    // Side pavilions and projecting south portico.
    for x in [-34., 34.] {
        s.block(WHITE, [x, 0., 24., 66.], 2.5, 22.);
        s.taper(METAL, [x, 0., 22., 58.], 22., 26., [16., 44.]);
    }
    s.block(WHITE, [0., -31., 38., 10.], 2.5, 21.);
    s.colonnade(WHITE, [0., -35., 34.], 2.5, 19., 6, 1.4);
    // Broad marble portico steps.
    s.stairs([0., -38., 36., 7.], 0., 2.5);
    // Stepped polychrome cupola (orange/gold glazed tiles).
    s.turn(
        WHITE,
        [0., -4.],
        &[(17., 19.), (16., 26.), (17., 27.), (0., 27.)],
    );
    s.turn(
        ORANGE_CUPOLA,
        [0., -4.],
        &[
            (15.5, 27.),
            (14.6, 33.),
            (12., 39.),
            (8., 44.),
            (3.5, 47.),
            (0., 47.),
        ],
    );
    s.turn(
        GOLD_CUPOLA,
        [0., -4.],
        &[(3.8, 47.), (3.2, 50.), (1.4, 52.), (0., 53.5)],
    );
}

pub(super) fn torre_latinoamericana(s: &mut Site) {
    // 182 m stepped mid-century steel-and-glass tower (1956).
    s.block(CANTERA, [0., 0., 36., 32.], 0., 14.);
    s.block(GLASS, [0., 0., 34., 30.], 14., 54.);
    s.block(METAL, [0., 0., 34.8, 30.8], 54., 56.);
    // First dramatic setback.
    s.block(GLASS, [0., 0., 26., 24.], 56., 118.);
    s.block(METAL, [0., 0., 26.8, 24.8], 118., 120.);
    // Second setback and upper observation deck.
    s.block(GLASS, [0., 0., 18., 17.], 120., 138.);
    s.block(METAL, [0., 0., 16., 15.], 138., 144.);
    s.block(GLASS, [0., 0., 11., 10.], 144., 150.);
    // Slender broadcast mast to ~182 m.
    s.beam(
        METAL,
        Vec3::new(0., 150., 0.),
        Vec3::new(0., 182., 0.),
        0.65,
    );
}

pub(super) fn basilica_de_guadalupe(s: &mut Site) {
    if let Some("old") = s.phase {
        basilica_guadalupe_old(s);
        return;
    }
    // Modern Basilica (Pedro Ramírez Vázquez, 1976): circular sweeping tent roof
    // over a glazed perimeter curtain wall, crowned by a central oculus spire and cross.
    s.turn(STONE, [0., 0.], &[(52., 0.), (52., 1.2), (0., 1.2)]);
    s.turn(GLASS, [0., 0.], &[(46., 1.2), (46., 8.), (0., 8.)]);
    s.turn(
        PATINA,
        [0., 0.],
        &[
            (49., 8.),
            (44., 12.),
            (36., 16.5),
            (26., 21.5),
            (16., 26.5),
            (9., 30.),
            (6., 32.),
            (0., 32.),
        ],
    );
    // Central oculus lantern, spire, and cross reaching 42 m.
    s.turn(
        BRONZE,
        [0., 0.],
        &[(6.5, 31.5), (5.5, 34.5), (2.2, 36.5), (0.8, 39.), (0., 39.)],
    );
    s.beam(
        GOLD_CUPOLA,
        Vec3::new(0., 38.5, 0.),
        Vec3::new(0., 42., 0.),
        0.35,
    );
    s.beam(
        GOLD_CUPOLA,
        Vec3::new(-1.4, 40.5, 0.),
        Vec3::new(1.4, 40.5, 0.),
        0.25,
    );
}

fn basilica_guadalupe_old(s: &mut Site) {
    // Baroque Old Basilica (Pedro de Arrieta, 1709): tezontle and cantera nave,
    // four corner bell towers with tiled cupolas, and central octagonal dome (38 m).
    s.block(CANTERA, [0., 0., 76., 58.], 0., 1.5);
    s.block(TEZONTLE, [0., 0., 68., 50.], 1.5, 16.);
    // Cantera cornice and projecting south entrance portal.
    s.block(CANTERA, [0., 0., 69.5, 51.5], 15.5, 17.);
    s.block(CANTERA, [0., -26., 22., 4.], 1.5, 19.);
    s.taper(CANTERA, [0., -26., 20., 3.5], 19., 22., [12., 2.5]);
    // Four corner bell towers with golden-tiled cupolas.
    for x in [-30., 30.] {
        for z in [-21., 21.] {
            s.block(CANTERA, [x, z, 8.5, 8.5], 16., 23.);
            s.turn(
                GOLD_CUPOLA,
                [x, z],
                &[(3.8, 23.), (3.4, 25.5), (2.0, 27.2), (0., 28.2)],
            );
        }
    }
    // Central octagonal drum, gilded cupola, and lantern reaching 38 m.
    s.turn(
        CANTERA,
        [0., 0.],
        &[(12., 16.), (11.5, 24.), (12.2, 24.8), (0., 24.8)],
    );
    s.turn(
        ORANGE_CUPOLA,
        [0., 0.],
        &[
            (11.2, 24.8),
            (10.5, 29.),
            (8.2, 32.5),
            (4.5, 34.8),
            (0., 35.2),
        ],
    );
    s.turn(
        GOLD_CUPOLA,
        [0., 0.],
        &[(2.2, 35.), (1.8, 36.8), (0.6, 37.8), (0., 38.0)],
    );
}
