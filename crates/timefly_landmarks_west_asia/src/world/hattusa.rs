//! Historic Hattusa monuments (ranks 1063–1067): Büyükkale royal citadel, the Great Temple
//! of the Lower City, the Lion Gate, the Yerkapı rampart with the Sphinx Gate, and the
//! temple quarter of the Upper City.
use super::*;

const LIMESTONE: Colour = [190, 180, 160];
const STONE_GREY: Colour = [146, 138, 122];
const MUD_BRICK: Colour = [176, 148, 110];
const MUD_DARK: Colour = [134, 110, 80];
const TIMBER: Colour = [108, 80, 54];
const STEPPE: Colour = [158, 150, 104];
const PAVING: Colour = [176, 166, 146];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "hattusa-buyukkale" => buyukkale(s),
        "hattusa-great-temple" => great_temple(s),
        "hattusa-lion-gate" => lion_gate(s),
        "hattusa-yerkapi" => yerkapi(s),
        "hattusa-upper-city-temples" => upper_city_temples(s),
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

/// A Hittite casemate wall: a stone socle under a mud-brick curtain, with towers every few
/// tens of metres at close range.
fn casemate(s: &mut Site, [x, z, l, t]: [f32; 4], y0: f32, h: f32, towers: usize) {
    let along_x = l >= t;
    s.with_finish(Finish::Stone, |s| {
        s.block(LIMESTONE, [x, z, l, t], y0, y0 + 2.5)
    });
    let inset = if along_x { [l, t * 0.9] } else { [l * 0.9, t] };
    s.block(MUD_BRICK, [x, z, inset[0], inset[1]], y0 + 2.5, y0 + h);
    if !s.near() {
        return;
    }
    let (span, thick) = (l.max(t), l.min(t));
    for i in 0..towers {
        let u = -0.5 + (i as f32 + 0.5) / towers as f32;
        let rect = if along_x {
            [x + u * span, z, 6.0, thick + 3.0]
        } else {
            [x, z + u * span, thick + 3.0, 6.0]
        };
        s.block(MUD_DARK, rect, y0, y0 + h + 1.5);
    }
}

fn buyukkale(s: &mut Site) {
    // The citadel crowns a rock ridge above the gorge; its terraces carry the palace halls.
    s.with_finish(Finish::Stone, |s| {
        s.taper(STONE_GREY, [0., 0., 250., 150.], 0., 4., [236., 136.])
    });
    match s.phase {
        Some("ruin") => {
            s.with_finish(Finish::Stone, |s| {
                court_walls(s, LIMESTONE, [0., 0., 230., 130.], 4., 2.0, 4.);
                for (x, z, l, w) in [
                    (-60., 0., 56., 44.),
                    (40., -30., 46., 36.),
                    (62., 36., 36., 28.),
                ] {
                    court_walls(s, STONE_GREY, [x, z, l, w], 4., 1.4, 2.);
                }
            });
        }
        Some("empire") => {
            casemate(s, [0., -62., 230., 5.], 4., 9., 8);
            casemate(s, [0., 62., 230., 5.], 4., 9., 8);
            casemate(s, [-113., 0., 5., 120.], 4., 9., 4);
            casemate(s, [113., 0., 5., 120.], 4., 9., 4);
            // Building D, the pillared audience hall, and Building A with its tablet archive.
            s.block(MUD_BRICK, [-60., 0., 56., 44.], 4., 14.5);
            s.block(TIMBER, [-60., 0., 58., 46.], 14.5, 16.);
            s.block(MUD_BRICK, [40., -30., 46., 36.], 4., 12.5);
            s.block(MUD_BRICK, [62., 36., 36., 28.], 4., 11.5);
            // Lower, middle and upper courts divided by colonnaded gate buildings.
            s.block(MUD_DARK, [-18., 0., 8., 70.], 4., 10.);
            s.block(MUD_DARK, [18., 0., 8., 70.], 4., 10.);
            if s.near() {
                s.colonnade(TIMBER, [-60., 23.5, 50.], 4., 12., 8, 0.9);
            }
        }
        _ => {
            casemate(s, [0., -62., 230., 5.], 4., 8., 6);
            casemate(s, [0., 62., 230., 5.], 4., 8., 6);
            casemate(s, [-113., 0., 5., 120.], 4., 8., 3);
            casemate(s, [113., 0., 5., 120.], 4., 8., 3);
            s.block(MUD_BRICK, [-50., 0., 50., 40.], 4., 13.);
            s.block(MUD_BRICK, [40., -20., 40., 32.], 4., 11.);
            s.block(TIMBER, [-50., 0., 52., 42.], 13., 14.);
        }
    }
}

fn great_temple(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        s.block(PAVING, [0., 0., 166., 136.], 0., 0.6)
    });
    match s.phase {
        Some("ruin") => {
            // The excavated socles: storerooms in rows round the stone-founded temple.
            s.with_finish(Finish::Stone, |s| {
                court_walls(s, STONE_GREY, [0., 0., 160., 130.], 0.6, 1.4, 12.);
                court_walls(s, LIMESTONE, [12., 0., 64., 44.], 0.6, 2.2, 3.);
                s.block(LIMESTONE, [34., 0., 18., 30.], 0.6, 2.6);
            });
            if s.near() {
                s.with_finish(Finish::Stone, |s| {
                    for i in 0..6 {
                        let x = -60. + 24. * i as f32;
                        s.block(STONE_GREY, [x, -47., 1.4, 22.], 0.6, 1.6);
                        s.block(STONE_GREY, [x, 47., 1.4, 22.], 0.6, 1.6);
                    }
                });
            }
        }
        _ => {
            // Ring of two-storey storerooms round the temenos of the Storm God and the Sun
            // Goddess of Arinna.
            court_walls(s, MUD_BRICK, [0., 0., 160., 130.], 0.6, 8., 12.);
            s.block(MUD_DARK, [-74., 0., 14., 28.], 0.6, 10.);
            s.with_finish(Finish::Stone, |s| {
                s.block(LIMESTONE, [12., 0., 64., 44.], 0.6, 3.2)
            });
            s.block(MUD_BRICK, [12., 0., 62., 42.], 3.2, 10.);
            // Twin cellae at the back of the court.
            s.block(MUD_BRICK, [36., -9., 16., 15.], 3.2, 12.5);
            s.block(MUD_BRICK, [36., 9., 16., 15.], 3.2, 12.5);
            s.block(TIMBER, [12., 0., 64., 44.], 10., 10.8);
            if s.near() {
                s.with_finish(Finish::Stone, |s| {
                    s.block(PAVING, [4., 0., 24., 22.], 3.2, 3.5)
                });
                for z in [-50., 50.] {
                    for i in 0..6 {
                        s.block(MUD_DARK, [-55. + 22. * i as f32, z, 1.2, 20.], 0.6, 8.4);
                    }
                }
            }
        }
    }
}

fn lion_gate(s: &mut Site) {
    // The wall runs along the length; the passage crosses it.
    s.taper(STEPPE, [0., 0., 44., 28.], 0., 2.5, [44., 18.]);
    match s.phase {
        Some("ruin") => {
            s.with_finish(Finish::Stone, |s| {
                s.block(STONE_GREY, [-13., 0., 14., 13.], 2.5, 4.);
                s.block(STONE_GREY, [13., 0., 14., 13.], 2.5, 4.);
                // The lion-carved jambs still stand at the outer face.
                s.block(LIMESTONE, [-5., -5.5, 2.4, 2.2], 2.5, 6.6);
                s.block(LIMESTONE, [5., -5.5, 2.4, 2.2], 2.5, 6.6);
            });
        }
        _ => {
            s.with_finish(Finish::Stone, |s| {
                s.block(LIMESTONE, [-13., 0., 14., 13.], 2.5, 6.);
                s.block(LIMESTONE, [13., 0., 14., 13.], 2.5, 6.);
                s.block(LIMESTONE, [-5., -5.5, 2.4, 2.2], 2.5, 6.6);
                s.block(LIMESTONE, [5., -5.5, 2.4, 2.2], 2.5, 6.6);
            });
            s.block(MUD_BRICK, [-13., 0., 14., 12.], 6., 13.);
            s.block(MUD_BRICK, [13., 0., 14., 12.], 6., 13.);
            // The parabolic stone arch over the passage, closed by a mud-brick parapet.
            s.with_finish(Finish::Stone, |s| {
                s.block(LIMESTONE, [0., -5., 8., 2.], 6.6, 9.)
            });
            s.block(MUD_BRICK, [0., 0., 8., 10.], 9., 11.5);
            if s.near() {
                s.block(MUD_DARK, [-19., 0., 2., 13.], 13., 14.);
                s.block(MUD_DARK, [19., 0., 2., 13.], 13., 14.);
            }
        }
    }
}

fn yerkapi(s: &mut Site) {
    // The stone-faced glacis of the artificial rampart at the city's highest point.
    s.with_finish(Finish::Stone, |s| {
        s.taper(LIMESTONE, [0., 0., 250., 80.], 0., 18., [210., 26.])
    });
    match s.phase {
        Some("ruin") => {
            s.block(MUD_DARK, [0., 0., 200., 6.], 18., 20.);
            s.with_finish(Finish::Stone, |s| {
                s.block(STONE_GREY, [-10., 0., 10., 12.], 18., 21.);
                s.block(STONE_GREY, [10., 0., 10., 12.], 18., 21.);
            });
        }
        _ => {
            casemate(s, [0., 0., 206., 7.], 18., 8., 10);
            // The Sphinx Gate on the crest, its sphinxes facing out of the city.
            s.with_finish(Finish::Stone, |s| {
                s.block(LIMESTONE, [-10., 0., 11., 13.], 18., 21.);
                s.block(LIMESTONE, [10., 0., 11., 13.], 18., 21.);
            });
            s.block(MUD_BRICK, [-10., 0., 11., 12.], 21., 28.);
            s.block(MUD_BRICK, [10., 0., 11., 12.], 21., 28.);
            // Stairs climbing both flanks of the glacis, and the postern tunnel's mouth.
            s.stairs([-112., 24., 8., 28.], 0., 16.);
            s.stairs([112., 24., 8., 28.], 0., 16.);
            if s.near() {
                s.block(DARK, [0., 36., 4., 6.], 0., 3.2);
            }
        }
    }
}

fn upper_city_temples(s: &mut Site) {
    s.block(STEPPE, [0., 0., 236., 196.], 0., 0.6);
    // Courtyard temples of the Upper City, each a cella behind a pillared court.
    let temples: [(f32, f32, f32, f32); 8] = [
        (-80., -60., 46., 40.),
        (-20., -66., 40., 34.),
        (44., -60., 50., 42.),
        (-84., 8., 40., 36.),
        (-12., 10., 56., 48.),
        (60., 6., 44., 38.),
        (-46., 70., 46., 38.),
        (40., 68., 52., 40.),
    ];
    let n = s.steps(8, 5, 3);
    for &(x, z, l, w) in temples.iter().take(n) {
        match s.phase {
            Some("ruin") => {
                s.with_finish(Finish::Stone, |s| {
                    court_walls(s, STONE_GREY, [x, z, l, w], 0.4, 1.6, 2.4)
                });
            }
            _ => {
                s.with_finish(Finish::Stone, |s| {
                    court_walls(s, LIMESTONE, [x, z, l, w], 0.4, 1.8, 2.6)
                });
                court_walls(s, MUD_BRICK, [x, z, l, w], 2.2, 4.8, 2.4);
                s.block(MUD_BRICK, [x + l * 0.3, z, l * 0.3, w * 0.5], 0.4, 9.);
            }
        }
    }
}
