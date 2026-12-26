//! Historic Uruk monuments (ranks 1051–1053):
//! Anu Ziggurat & White Temple / Bit Resh, Eanna Precinct & Ziggurat, and Irigal Sanctuary.
use super::*;

const MUD_BRICK: Colour = [192, 160, 116];
const MUD_DARK: Colour = [146, 116, 80];
const WHITEWASH: Colour = [232, 224, 206];
const BAKED_BRICK: Colour = [174, 126, 86];
const LIMESTONE: Colour = [214, 206, 188];
const CONE_MOSAIC: Colour = [168, 146, 118];
const GLAZE_BLUE: Colour = [46, 92, 146];
const SAND: Colour = [198, 174, 134];
const BITUMEN: Colour = [56, 50, 44];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "uruk-anu-ziggurat" => anu_ziggurat(s),
        "uruk-eanna-precinct" => eanna_precinct(s),
        "uruk-irigal-sanctuary" => irigal_sanctuary(s),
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

fn anu_ziggurat(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 148., 128.], 0., 1.2);
            s.taper(MUD_DARK, [0., 0., 96., 82.], 1.2, 9.5, [48., 40.]);
            s.taper(MUD_BRICK, [-4., 0., 44., 36.], 8.0, 12.0, [24., 18.]);
        }
        Some("seleucid") => {
            s.block(SAND, [0., 0., 152., 132.], 0., 1.0);
            court_walls(s, BAKED_BRICK, [0., 0., 144., 124.], 1.0, 9.5, 5.5);
            // Battered Bit Resh grand terrace & twin sanctuary hall.
            s.taper(MUD_BRICK, [-18., 0., 84., 78.], 1.0, 13.5, [68., 62.]);
            s.block(WHITEWASH, [-18., 0., 46., 38.], 13.5, 22.0);
            s.block(BAKED_BRICK, [46., 0., 36., 58.], 1.0, 12.5);
            if s.near() {
                s.block(GLAZE_BLUE, [28., 0., 1.8, 22.], 1.0, 10.0);
                s.block(BITUMEN, [-18., 19.2, 6., 1.0], 13.5, 19.5);
            }
        }
        _ => {
            // Uruk IV Anu Terrace topped by the lime-plastered White Temple.
            s.block(SAND, [0., 0., 140., 120.], 0., 0.8);
            s.taper(MUD_BRICK, [0., 0., 90., 76.], 0.8, 12.8, [64., 54.]);
            // Broad ramp ascending from the north-east flank.
            s.block(MUD_DARK, [48., 16., 34., 12.], 0.8, 9.8);
            s.block(WHITEWASH, [-4., 0., 28., 22.], 12.8, 19.0);
            if s.full() {
                for i in -2..=2 {
                    s.block(
                        LIMESTONE,
                        [-4. + i as f32 * 5.2, 11.2, 2.0, 1.0],
                        12.8,
                        18.9,
                    );
                    s.block(
                        LIMESTONE,
                        [-4. + i as f32 * 5.2, -11.2, 2.0, 1.0],
                        12.8,
                        18.9,
                    );
                }
            }
        }
    }
}

fn eanna_precinct(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 208., 188.], 0., 1.2);
            court_walls(s, MUD_DARK, [0., 0., 196., 176.], 1.2, 3.0, 5.5);
            s.taper(MUD_DARK, [-24., -10., 84., 74.], 1.2, 11.5, [38., 32.]);
            s.taper(MUD_BRICK, [-24., -10., 34., 28.], 10.0, 14.0, [18., 14.]);
        }
        Some("ur3") => {
            s.block(SAND, [0., 0., 210., 190.], 0., 1.0);
            court_walls(s, BAKED_BRICK, [0., 0., 198., 178.], 1.0, 8.5, 5.5);
            // Three-tier Eanna Ziggurat of Ur-Nammu.
            s.taper(BAKED_BRICK, [-26., -8., 90., 76.], 1.0, 11.5, [76., 64.]);
            s.taper(MUD_BRICK, [-26., -8., 62., 52.], 11.5, 19.0, [52., 42.]);
            s.taper(MUD_BRICK, [-26., -8., 34., 28.], 19.0, 23.5, [28., 22.]);
            s.block(WHITEWASH, [-26., -8., 18., 14.], 23.5, 26.0);
            // Axial staircase and Great Courtyard flanking halls.
            s.block(BAKED_BRICK, [26., -8., 28., 11.], 1.0, 11.2);
            s.block(MUD_BRICK, [58., 0., 34., 112.], 1.0, 9.0);
        }
        _ => {
            // Uruk IV Limestone Temple and stone-cone mosaic court.
            s.block(SAND, [0., 0., 204., 184.], 0., 0.8);
            court_walls(s, MUD_BRICK, [0., 0., 190., 170.], 0.8, 6.2, 4.5);
            s.block(LIMESTONE, [-28., 0., 76., 32.], 0.8, 11.0);
            s.block(CONE_MOSAIC, [36., 0., 56., 44.], 0.8, 6.8);
            if s.near() {
                for x in [18., 30., 42., 54.] {
                    s.block(WHITEWASH, [x, 22.2, 3.2, 3.2], 0.8, 6.8);
                    s.block(WHITEWASH, [x, -22.2, 3.2, 3.2], 0.8, 6.8);
                }
            }
        }
    }
}

fn irigal_sanctuary(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 122., 112.], 0., 1.0);
            s.taper(MUD_DARK, [0., 0., 84., 74.], 1.0, 4.5, [52., 44.]);
        }
        _ => {
            s.block(SAND, [0., 0., 124., 114.], 0., 1.0);
            court_walls(s, BAKED_BRICK, [0., 0., 116., 106.], 1.0, 9.0, 4.8);
            s.block(MUD_BRICK, [-20., 0., 46., 64.], 1.0, 14.0);
            if s.near() {
                s.block(GLAZE_BLUE, [4., 0., 2.0, 32.], 1.0, 11.5);
                s.block(BITUMEN, [58.1, 0., 1.0, 12.], 1.0, 7.2);
            }
        }
    }
}
