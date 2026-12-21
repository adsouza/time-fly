//! Historic Mari (Tell Hariri) monuments (ranks 1077–1078): the Great Royal Palace, from its
//! Early Dynastic core to Zimri-Lim's palace burnt by Hammurabi, and the Ishtar temple.
use super::*;

const MUD_BRICK: Colour = [164, 132, 96];
const MUD_DARK: Colour = [126, 100, 72];
const PLASTER: Colour = [218, 204, 178];
const BURNT: Colour = [112, 84, 62];
const TELL: Colour = [178, 154, 118];
const BITUMEN: Colour = [52, 46, 40];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "mari-royal-palace" => royal_palace(s),
        "mari-ishtar-temple" => ishtar_temple(s),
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

/// Flat-roofed room blocks filling a strip, `n` of them along its length.
fn rooms(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], h: f32, n: usize) {
    let step = l / n as f32;
    for i in 0..n {
        let rx = x - l * 0.5 + step * (i as f32 + 0.5);
        let rh = h - (i % 3) as f32 * 0.8;
        s.block(c, [rx, z, step - 1.2, w], 0.6, rh);
    }
}

fn royal_palace(s: &mut Site) {
    // +x runs south along the palace; the main gate is at the north (-x) end.
    s.block(TELL, [0., 0., 200., 130.], 0., 0.6);
    match s.phase {
        Some("ruin") => {
            // Hammurabi's men burnt and razed it in 1759 BCE; the walls stand to 4–5 m.
            court_walls(s, BURNT, [0., 0., 196., 126.], 0.6, 4.4, 4.);
            court_walls(s, MUD_DARK, [-10., 10., 52., 36.], 0.6, 3.6, 2.);
            court_walls(s, MUD_DARK, [36., -24., 30., 34.], 0.6, 3.2, 2.);
            if s.near() {
                for (x, z) in [(-60., -40.), (-60., 40.), (70., 40.), (0., -48.)] {
                    court_walls(s, MUD_DARK, [x, z, 30., 24.], 0.6, 2.4, 1.6);
                }
            }
        }
        Some("early") => {
            // The Early Dynastic palace under the later one: a smaller walled block round its
            // own court and sanctuary.
            court_walls(s, MUD_BRICK, [0., 0., 130., 96.], 0.6, 8., 3.);
            court_walls(s, MUD_DARK, [-6., 0., 40., 30.], 0.6, 6., 2.);
            rooms(s, MUD_BRICK, [0., -36., 120., 18.], 7., s.steps(8, 4, 2));
            rooms(s, MUD_BRICK, [0., 36., 120., 18.], 7., s.steps(8, 4, 2));
            s.block(PLASTER, [40., 0., 22., 18.], 0.6, 9.);
        }
        _ => {
            // Zimri-Lim's palace: some 260 rooms round Court 131 and the palm court 106,
            // the throne room 64 opening off it.
            court_walls(s, MUD_BRICK, [0., 0., 196., 126.], 0.6, 9., 4.);
            // Court 131 with its whitewashed walls, and Court 106 before the throne room.
            court_walls(s, PLASTER, [-10., 10., 52., 36.], 0.6, 8., 2.);
            court_walls(s, PLASTER, [36., -24., 30., 34.], 0.6, 8., 2.);
            s.block(PLASTER, [58., -24., 14., 34.], 0.6, 12.);
            let n = s.steps(10, 5, 2);
            rooms(s, MUD_BRICK, [-10., -40., 170., 30.], 8., n);
            rooms(s, MUD_BRICK, [-10., 46., 170., 26.], 8., n);
            rooms(s, MUD_DARK, [-70., 10., 40., 36.], 7.5, s.steps(4, 2, 1));
            rooms(s, MUD_DARK, [76., 10., 36., 36.], 7.5, s.steps(4, 2, 1));
            if s.near() {
                // The gate tower at the north entrance.
                s.block(MUD_DARK, [-96., 30., 6., 16.], 0.6, 10.);
                // Bitumen-lined drains and the dais of the audience hall.
                s.block(BITUMEN, [-10., 10., 2., 30.], 0.6, 0.9);
                s.block(MUD_DARK, [60., -24., 6., 10.], 12., 12.5);
            }
        }
    }
}

fn ishtar_temple(s: &mut Site) {
    s.block(TELL, [0., 0., 60., 40.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, MUD_DARK, [0., 0., 52., 32.], 0.6, 2.2, 1.6);
        court_walls(s, MUD_DARK, [14., 0., 18., 26.], 0.6, 2.0, 1.4);
        return;
    }
    // Entrance court at -x, the cella with its altar and benches for votive statues at +x.
    court_walls(s, MUD_BRICK, [0., 0., 52., 32.], 0.6, 5., 1.8);
    s.block(PLASTER, [14., 0., 18., 26.], 0.6, 8.);
    s.block(MUD_DARK, [-22., 0., 4., 8.], 0.6, 6.);
    if s.near() {
        s.block(MUD_DARK, [22., 0., 2., 4.], 8., 8.4);
        for z in [-9., 9.] {
            s.block(PLASTER, [-4., z, 14., 1.2], 0.6, 1.4);
        }
    }
}
