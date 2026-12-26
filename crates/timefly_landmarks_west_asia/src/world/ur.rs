//! Historic Ur Temenos monuments (ranks 1048–1050):
//! Temenos Courtyard & E-nun-mah, Giparu & Ningal Temple, and Royal Cemetery & Ur III Mausolea.
use super::*;

const MUD_BRICK: Colour = [194, 162, 118];
const MUD_LIGHT: Colour = [212, 184, 142];
const MUD_DARK: Colour = [148, 118, 82];
const BAKED_BRICK: Colour = [176, 128, 88];
const BITUMEN: Colour = [58, 52, 46];
const SAND: Colour = [198, 174, 134];
const LAWN: Colour = [96, 124, 72];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "ur-temenos-enunmah" => temenos_enunmah(s),
        "ur-giparu" => giparu(s),
        "ur-royal-cemetery" => royal_cemetery(s),
        _ => return None,
    }
    Some(())
}

fn buttressed_wall(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, y1: f32, n: usize) {
    s.block(c, [x, z, l, w], y0, y1);
    if !s.full() {
        return;
    }
    let along_x = l >= w;
    for i in 0..n {
        let t = -0.46 + 0.92 * i as f32 / (n.saturating_sub(1).max(1) as f32);
        let rect = if along_x {
            [x + t * l, z, 2.2, w + 1.1]
        } else {
            [x, z + t * w, l + 1.1, 2.2]
        };
        s.block(MUD_DARK, rect, y0, y1 + 0.35);
    }
}

fn court_walls(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], y0: f32, h: f32, thick: f32) {
    let half_l = l * 0.5 - thick * 0.5;
    let half_w = w * 0.5 - thick * 0.5;
    buttressed_wall(s, c, [x, z - half_w, l, thick], y0, y0 + h, 7);
    buttressed_wall(s, c, [x, z + half_w, l, thick], y0, y0 + h, 7);
    buttressed_wall(s, c, [x - half_l, z, thick, w], y0, y0 + h, 5);
    buttressed_wall(s, c, [x + half_l, z, thick, w], y0, y0 + h, 5);
}

fn temenos_enunmah(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 104., 84.], 0., 1.2);
            court_walls(s, MUD_DARK, [0., 0., 94., 74.], 1.2, 2.4, 4.0);
            s.block(MUD_BRICK, [22., 0., 28., 24.], 1.2, 5.5);
            return;
        }
        Some("neobabylonian") => {
            s.block(SAND, [0., 0., 106., 86.], 0., 1.0);
            court_walls(s, BAKED_BRICK, [0., 0., 100., 80.], 1.0, 9.0, 5.0);
            court_walls(s, MUD_BRICK, [0., 0., 86., 66.], 1.0, 7.2, 3.4);
            // Monumental pylon gateway on the east side and raised E-nun-mah cella block.
            s.block(BAKED_BRICK, [-47., 0., 10., 22.], 1.0, 15.0);
            s.block(BITUMEN, [-47., 0., 10.2, 6.], 1.0, 8.2);
            s.block(MUD_LIGHT, [18., 0., 32., 28.], 1.0, 11.4);
            s.block(BAKED_BRICK, [24., 0., 14., 14.], 11.4, 14.2);
        }
        _ => {
            s.block(SAND, [0., 0., 104., 84.], 0., 0.8);
            court_walls(s, MUD_BRICK, [0., 0., 94., 74.], 0.8, 7.5, 4.0);
            s.block(BAKED_BRICK, [-44., 0., 8.5, 18.], 0.8, 13.0);
            s.block(BITUMEN, [-44., 0., 8.7, 5.], 0.8, 7.0);
            // Inner treasury storage magazines framing the Courtyard of Nanna.
            s.block(MUD_LIGHT, [18., -16., 32., 12.], 0.8, 7.8);
            s.block(MUD_LIGHT, [18., 16., 32., 12.], 0.8, 7.8);
            s.block(BAKED_BRICK, [30., 0., 14., 22.], 0.8, 10.5);
        }
    }
    if s.near() {
        s.block(LAWN, [-12., -18., 12., 8.], 1.0, 1.3);
        s.block(LAWN, [-12., 18., 12., 8.], 1.0, 1.3);
    }
}

fn giparu(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 84., 74.], 0., 1.0);
            court_walls(s, MUD_DARK, [0., 0., 76., 66.], 1.0, 2.2, 3.2);
            s.block(MUD_BRICK, [-16., 0., 22., 18.], 1.0, 4.5);
        }
        Some("akkadian") => {
            s.block(SAND, [0., 0., 80., 70.], 0., 0.7);
            court_walls(s, MUD_BRICK, [0., 0., 68., 58.], 0.7, 5.8, 3.0);
            s.block(MUD_LIGHT, [-14., 0., 24., 22.], 0.7, 9.0);
        }
        Some("neobabylonian") => {
            s.block(SAND, [0., 0., 86., 76.], 0., 0.9);
            court_walls(s, BAKED_BRICK, [0., 0., 78., 68.], 0.9, 6.8, 3.4);
            // West Ningal sanctuary and east Ennigaldi-Nanna school/museum gallery.
            s.block(MUD_LIGHT, [-20., 0., 26., 42.], 0.9, 11.0);
            s.block(BAKED_BRICK, [20., -14., 22., 16.], 0.9, 8.6);
            s.block(MUD_BRICK, [20., 14., 22., 16.], 0.9, 7.6);
        }
        _ => {
            s.block(SAND, [0., 0., 86., 76.], 0., 0.9);
            court_walls(s, MUD_BRICK, [0., 0., 78., 68.], 0.9, 7.2, 3.6);
            // Twin courts divided by axial wall; Ningal shrine tower on the south side.
            buttressed_wall(s, BAKED_BRICK, [0., 0., 3.2, 62.], 0.9, 7.4, 5);
            s.block(BAKED_BRICK, [-20., 12., 26., 22.], 0.9, 12.0);
            s.block(MUD_LIGHT, [20., 0., 22., 48.], 0.9, 8.2);
        }
    }
}

fn royal_cemetery(s: &mut Site) {
    match s.phase {
        Some("ruin") => {
            s.block(SAND, [0., 0., 90., 70.], 0., 1.1);
            s.block(MUD_DARK, [-18., -8., 22., 18.], 1.1, 4.0);
            s.block(MUD_DARK, [16., 10., 26., 18.], 1.1, 3.4);
        }
        Some("ed") => {
            s.block(SAND, [0., 0., 88., 68.], 0., 0.8);
            court_walls(s, MUD_DARK, [0., 0., 82., 62.], 0.8, 3.4, 2.4);
            for (x, z, h) in [(-20., -10., 5.2), (0., 6., 6.0), (22., -8., 4.8)] {
                s.taper(MUD_BRICK, [x, z, 18., 14.], 0.8, h, [11., 9.]);
            }
        }
        _ => {
            // Ur III royal mausolea of Shulgi and Amar-Sin (baked brick vaulted chapels).
            s.block(SAND, [0., 0., 90., 70.], 0., 0.9);
            court_walls(s, BAKED_BRICK, [0., 0., 84., 64.], 0.9, 6.2, 3.2);
            s.block(BAKED_BRICK, [-18., 0., 30., 26.], 0.9, 12.0);
            s.taper(MUD_LIGHT, [-18., 0., 22., 18.], 10.0, 12.0, [14., 12.]);
            s.block(BAKED_BRICK, [18., -6., 28., 24.], 0.9, 10.6);
            if s.near() {
                s.block(BITUMEN, [-18., 13.1, 5.5, 1.0], 0.9, 5.8);
                s.block(BITUMEN, [18., 6.1, 5.0, 1.0], 0.9, 5.2);
            }
        }
    }
}
