//! Historic Nineveh monuments (ranks 1059–1062):
//! Southwest Palace of Sennacherib, North Palace of Ashurbanipal,
//! Nebi Yunus & Ekal Masharti Arsenal, and Nergal Gate of Nineveh.
use super::*;

const LIMESTONE: Colour = [212, 204, 186];
const MUD_BRICK: Colour = [190, 158, 116];
const MUD_DARK: Colour = [142, 112, 78];
const BAKED_BRICK: Colour = [174, 128, 88];
const CEDAR: Colour = [110, 72, 44];
const GLAZE_BLUE: Colour = [36, 88, 148];
const WHITEWASH: Colour = [234, 228, 212];
const DOME_CREAM: Colour = [222, 212, 190];
const GARDEN_GREEN: Colour = [66, 108, 58];
const SAND: Colour = [196, 172, 134];
const ASH: Colour = [96, 86, 76];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nineveh-sennacherib-palace" => sennacherib_palace(s),
        "nineveh-ashurbanipal-palace" => ashurbanipal_palace(s),
        "nineveh-nebi-yunus" => nebi_yunus(s),
        "nineveh-nergal-gate" => nergal_gate(s),
        _ => return None,
    }
    Some(())
}

fn court_walls(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, h: f32, t: f32) {
    let hl = l * 0.5 - t * 0.5;
    let hw = w * 0.5 - t * 0.5;
    s.block(c, [x, z - hw, l, t], y0, y0 + h);
    s.block(c, [x, z + hw, l, t], y0, y0 + h);
    s.block(c, [x - hl, z, t, w], y0, y0 + h);
    s.block(c, [x + hl, z, t, w], y0, y0 + h);
}

fn sennacherib_palace(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 208., 158.], 0., 1.2);
            s.taper(MUD_DARK, [0., 0., 168., 126.], 1.2, 6.8, [108., 78.]);
            s.taper(ASH, [-18., -8., 76., 52.], 5.5, 8.0, [42., 28.]);
        }
        _ => {
            // Kuyunjik terrace platform topped by the "Palace Without Rival".
            s.block(SAND, [0., 0., 212., 162.], 0., 1.0);
            s.taper(LIMESTONE, [0., 0., 198., 148.], 1.0, 7.5, [190., 140.]);
            court_walls(s, MUD_BRICK, [-32., 0., 118., 118.], 7.5, 8.5, 5.2);
            court_walls(s, MUD_BRICK, [52., 0., 68., 106.], 7.5, 8.0, 4.8);
            // Cedar-roofed throne room wing with limestone orthostat plinth.
            s.block(LIMESTONE, [-28., -26., 74., 30.], 7.5, 11.2);
            s.block(MUD_BRICK, [-28., -26., 72., 28.], 11.2, 20.4);
            s.block(CEDAR, [-28., -26., 74., 30.], 20.4, 22.0);
            // Twin lamassu portal bastions flanking the royal court facade.
            for x in [-40., -16.] {
                s.block(LIMESTONE, [x, -9.8, 7.5, 5.2], 7.5, 18.8);
            }
            if s.near() {
                s.block(GLAZE_BLUE, [-28., -10.8, 16.0, 1.0], 11.5, 17.5);
                s.block(LIMESTONE, [88., 0., 10., 22.], 1.0, 8.0);
            }
        }
    }
}

fn ashurbanipal_palace(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 158., 130.], 0., 1.0);
            s.taper(MUD_DARK, [0., 0., 124., 98.], 1.0, 5.2, [74., 54.]);
            s.taper(ASH, [10., 0., 48., 38.], 4.0, 6.0, [26., 18.]);
        }
        _ => {
            // North Palace terrace, royal library wing, and colonnaded garden pavilion.
            s.block(SAND, [0., 0., 162., 132.], 0., 0.8);
            s.taper(LIMESTONE, [0., 0., 148., 120.], 0.8, 6.5, [142., 114.]);
            court_walls(s, MUD_BRICK, [-12., 0., 106., 94.], 6.5, 7.8, 4.8);
            // Royal library and lion-hunt gallery wing.
            s.block(LIMESTONE, [-22., -18., 64., 26.], 6.5, 9.8);
            s.block(MUD_BRICK, [-22., -18., 62., 24.], 9.8, 18.6);
            s.block(CEDAR, [-22., -18., 64., 26.], 18.6, 20.0);
            // Colonnaded garden terrace pavilion at the east end.
            s.block(GARDEN_GREEN, [44., 10., 34., 42.], 6.5, 7.6);
            s.block(WHITEWASH, [44., 10., 18., 18.], 7.6, 13.5);
            if s.near() {
                s.block(GLAZE_BLUE, [-22., -5.6, 18.0, 1.0], 10.5, 16.0);
            }
        }
    }
}

fn nebi_yunus(s: &mut Site) {
    match s.phase {
        Some("ruin") | Some("modern_ruin") => {
            s.block(SAND, [0., 0., 148., 120.], 0., 1.0);
            s.taper(MUD_DARK, [0., 0., 116., 92.], 1.0, 5.8, [68., 52.]);
            s.taper(ASH, [0., 0., 46., 38.], 4.8, 7.0, [24., 20.]);
        }
        Some("shrine") => {
            // Mosque of the Prophet Jonah (Nebi Yunus) crowning the tell.
            s.block(SAND, [0., 0., 150., 122.], 0., 1.0);
            s.taper(MUD_DARK, [0., 0., 122., 98.], 1.0, 7.2, [104., 82.]);
            court_walls(s, LIMESTONE, [0., 0., 84., 66.], 7.2, 6.2, 3.6);
            // Prayer hall and Seljuk fluted conical dome.
            s.block(WHITEWASH, [-14., 0., 34., 38.], 7.2, 13.8);
            s.turn(
                DOME_CREAM,
                [-14., 0.],
                &[
                    (9.0, 13.8),
                    (8.4, 16.4),
                    (5.2, 20.4),
                    (1.8, 22.8),
                    (0.0, 23.6),
                ],
            );
            // Tall cylindrical minaret rising to 24 m.
            s.turn(
                WHITEWASH,
                [18., -16.],
                &[
                    (2.8, 7.2),
                    (2.4, 18.8),
                    (2.8, 19.4),
                    (1.9, 22.0),
                    (0.0, 24.0),
                ],
            );
        }
        _ => {
            // Fortified Assyrian ekal masharti military arsenal and parade court.
            s.block(SAND, [0., 0., 152., 124.], 0., 0.8);
            s.taper(LIMESTONE, [0., 0., 140., 112.], 0.8, 5.5, [134., 106.]);
            court_walls(s, BAKED_BRICK, [0., 0., 122., 94.], 5.5, 8.2, 5.0);
            // Twin armoury and chariot storehouse wings flanking the parade court.
            s.block(MUD_BRICK, [-34., 0., 30., 74.], 5.5, 16.2);
            s.block(MUD_BRICK, [34., 0., 30., 74.], 5.5, 15.0);
            s.block(CEDAR, [-34., 0., 32., 76.], 16.2, 18.0);
        }
    }
}

fn nergal_gate(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 52., 38.], 0., 0.6);
            s.block(MUD_DARK, [-14., 0., 14., 26.], 0.6, 4.0);
            s.block(MUD_DARK, [14., 0., 14., 26.], 0.6, 3.8);
        }
        Some("reconstructed") => {
            // Reconstructed brick Nergal Gate arch and flanking towers.
            s.block(SAND, [0., 0., 52., 38.], 0., 0.6);
            s.block(BAKED_BRICK, [-15., 0., 14., 24.], 0.6, 14.0);
            s.block(BAKED_BRICK, [15., 0., 14., 24.], 0.6, 14.0);
            s.block(BAKED_BRICK, [0., 0., 16., 18.], 8.0, 12.6);
            if s.near() {
                s.block(LIMESTONE, [-8.5, 9.5, 3.0, 4.0], 0.6, 5.4);
                s.block(LIMESTONE, [8.5, 9.5, 3.0, 4.0], 0.6, 5.4);
            }
        }
        _ => {
            // Crenellated limestone-faced Assyrian double gatehouse with lamassu bastions.
            s.block(SAND, [0., 0., 54., 40.], 0., 0.6);
            for x in [-16.0, 16.0] {
                s.block(LIMESTONE, [x, 0., 15., 26.], 0.6, 4.8);
                s.block(MUD_BRICK, [x, 0., 14.5, 25.5], 4.8, 14.8);
                if s.full() {
                    for z in [-10., -4., 2., 8.] {
                        s.block(LIMESTONE, [x, z, 15.0, 2.2], 14.8, 16.0);
                    }
                } else {
                    s.block(LIMESTONE, [x, 0., 15.0, 26.0], 14.8, 16.0);
                }
            }
            // Bridge span leaving the central gateway passage open below 8.2 m.
            s.block(MUD_BRICK, [0., 0., 17., 18.], 8.2, 13.8);
            if s.near() {
                s.block(GLAZE_BLUE, [0., 9.3, 17.2, 1.0], 8.6, 10.6);
                s.block(LIMESTONE, [-8.2, 10.2, 2.8, 4.2], 0.6, 5.6);
                s.block(LIMESTONE, [8.2, 10.2, 2.8, 4.2], 0.6, 5.6);
            }
        }
    }
}
