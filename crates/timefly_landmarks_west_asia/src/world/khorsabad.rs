//! Historic Khorsabad (Dur-Sharrukin) monuments (ranks 1095–1096): Sargon II's palace on its
//! 12 m terrace straddling the city wall, with its temple quarter and ziggurat, and the
//! temple of the Sebetti by the citadel gate.
use super::*;

const MUD_BRICK: Colour = [174, 144, 106];
const MUD_DARK: Colour = [130, 106, 78];
const STONE: Colour = [196, 186, 162];
const ALABASTER: Colour = [214, 208, 190];
const TELL: Colour = [178, 156, 118];
const ZIG_WHITE: Colour = [226, 222, 210];
const ZIG_BLACK: Colour = [56, 52, 50];
const ZIG_RED: Colour = [156, 64, 50];
const ZIG_BLUE: Colour = [58, 94, 140];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "khorsabad-palace" => palace(s),
        "khorsabad-sebetti-temple" => sebetti_temple(s),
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

fn palace(s: &mut Site) {
    // +x runs north-east along the city's grid, +z south-east toward the ramp.
    s.block(TELL, [0., 0., 300., 240.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        s.taper(MUD_DARK, [0., 0., 290., 230.], 0.6, 10., [270., 210.]);
        court_walls(s, MUD_DARK, [50., -40., 160., 120.], 10., 3., 4.);
        s.taper(MUD_DARK, [-115., 70., 43., 43.], 10., 28., [16., 16.]);
        return;
    }
    // The stone-faced terrace, 12 m high, and its ramp from the south-east.
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE, [0., 0., 290., 230.], 0.6, 12.);
    });
    s.block(MUD_BRICK, [80., 105., 40., 18.], 0.6, 8.);
    // Courtyard XV (103 by 91 m) and the palace round it, the throne room to the north-east.
    court_walls(s, MUD_BRICK, [-10., 20., 103., 91.], 12., 10., 6.);
    s.block(MUD_BRICK, [95., -20., 90., 140.], 12., 24.);
    s.block(MUD_DARK, [20., -85., 160., 50.], 12., 22.);
    // The temple quarter on the south side.
    court_walls(s, MUD_DARK, [-90., 70., 70., 60.], 12., 9., 5.);
    // The ziggurat: four surviving stages of 6 m, painted white, black, red and blue.
    let stages = [
        (ZIG_WHITE, 43.),
        (ZIG_BLACK, 36.),
        (ZIG_RED, 29.),
        (ZIG_BLUE, 22.),
    ];
    for (i, (c, side)) in stages.into_iter().enumerate() {
        let y = 12. + 6. * i as f32;
        s.block(c, [-115., 70., side, side], y, y + 6.);
    }
    if s.near() {
        // The lamassu of the triple gateway.
        s.with_finish(Finish::Stone, |s| {
            for x in [-30., -14., 2.] {
                s.block(ALABASTER, [x, 68., 4.5, 1.4], 12., 16.4);
            }
        });
    }
}

fn sebetti_temple(s: &mut Site) {
    s.block(TELL, [0., 0., 44., 32.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, MUD_DARK, [0., 0., 40., 28.], 0.6, 1.8, 2.);
        return;
    }
    court_walls(s, MUD_BRICK, [0., 0., 40., 28.], 0.6, 6., 2.);
    s.block(MUD_DARK, [12., 0., 12., 20.], 0.6, 7.);
}
