//! Historic Nimrud (Kalhu) monuments (ranks 1093–1094): Ashurnasirpal II's Northwest Palace,
//! sacked in 612 BCE and blown up in 2015, and the Ezida temple of Nabu.
use super::*;

const MUD_BRICK: Colour = [170, 140, 102];
const MUD_DARK: Colour = [128, 104, 76];
const ALABASTER: Colour = [210, 204, 186];
const GLAZE_BLUE: Colour = [58, 96, 140];
const TELL: Colour = [176, 154, 116];
const RUBBLE: Colour = [150, 132, 104];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "nimrud-northwest-palace" => northwest_palace(s),
        "nimrud-nabu-temple" => nabu_temple(s),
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

fn northwest_palace(s: &mut Site) {
    // +x runs north: the outer court (babanu), the throne room, the inner court (bitanu)
    // and the residential wing at the south.
    s.block(TELL, [0., 0., 200., 120.], 0., 0.6);
    match s.phase {
        Some("destroyed") => {
            // Blown up in 2015: rubble over the excavated rooms.
            s.block(RUBBLE, [30., 0., 14., 50.], 0.6, 2.);
            s.block(RUBBLE, [-20., 10., 60., 50.], 0.6, 1.4);
        }
        Some("ruin") => {
            // The excavated rooms with their carved alabaster orthostats.
            court_walls(s, MUD_DARK, [0., 0., 196., 116.], 0.6, 3., 3.);
            s.with_finish(Finish::Stone, |s| {
                court_walls(s, ALABASTER, [30., 0., 10., 46.], 0.6, 3.4, 1.2);
                court_walls(s, ALABASTER, [-10., 0., 40., 36.], 0.6, 2.8, 1.);
            });
        }
        _ => {
            court_walls(s, MUD_BRICK, [0., 0., 196., 116.], 0.6, 10., 3.);
            // Throne room B, 45 m long, its doorways guarded by lamassu.
            s.block(MUD_BRICK, [30., 0., 12., 48.], 0.6, 13.);
            s.with_finish(Finish::Stone, |s| {
                for z in [-12., 12.] {
                    s.block(ALABASTER, [36.6, z, 1.2, 4.], 0.6, 4.6);
                }
            });
            // Inner court and its state apartments, the residential wing to the south.
            court_walls(s, MUD_BRICK, [-10., 0., 40., 36.], 0.6, 10., 8.);
            let n = s.steps(6, 3, 1);
            for i in 0..n {
                let z = -50. + 100. * (i as f32 + 0.5) / n as f32;
                s.block(MUD_DARK, [-70., z, 46., 100. / n as f32 - 2.], 0.6, 8.);
            }
            s.block(MUD_DARK, [70., -48., 50., 16.], 0.6, 9.);
            if s.near() {
                s.block(GLAZE_BLUE, [36.8, 0., 0.6, 8.], 9., 10.);
            }
        }
    }
}

fn nabu_temple(s: &mut Site) {
    s.block(TELL, [0., 0., 90., 80.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, MUD_DARK, [0., 0., 86., 76.], 0.6, 2.6, 3.);
        court_walls(s, MUD_DARK, [20., 0., 30., 40.], 0.6, 2.2, 2.);
        return;
    }
    // The Ezida: outer court, then the twin cellae of Nabu and his consort Tashmetu.
    court_walls(s, MUD_BRICK, [0., 0., 86., 76.], 0.6, 9., 3.);
    s.block(MUD_DARK, [20., -11., 30., 18.], 0.6, 12.);
    s.block(MUD_DARK, [20., 11., 30., 18.], 0.6, 11.);
    s.block(MUD_BRICK, [-43., 0., 4., 14.], 0.6, 11.);
}
