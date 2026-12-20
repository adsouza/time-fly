//! Historic Amarna (Akhetaten) monuments (ranks 1079–1082): Akhenaten's Great and Small Aten
//! Temples, the Great Palace with its bridge to the King's House, and the North Palace. The
//! city was built from about 1346 BCE and abandoned within a generation.
use super::*;

const MUD_BRICK: Colour = [176, 148, 110];
const MUD_DARK: Colour = [138, 112, 82];
const LIMESTONE: Colour = [222, 210, 184];
const WHITEWASH: Colour = [236, 230, 214];
const PAINT_GREEN: Colour = [92, 128, 96];
const WATER: Colour = [70, 110, 128];
const DESERT: Colour = [206, 184, 146];
const GYPSUM: Colour = [232, 226, 212];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "amarna-great-aten-temple" => great_aten_temple(s),
        "amarna-small-aten-temple" => small_aten_temple(s),
        "amarna-great-palace" => great_palace(s),
        "amarna-north-palace" => north_palace(s),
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

/// A pylon gateway across the axis at `x`: two battered towers either side of the passage.
fn pylon(s: &mut Site, x: f32, z: f32, width: f32, h: f32) {
    let tower = (width - 6.) * 0.5;
    s.with_finish(Finish::Stone, |s| {
        for side in [-1., 1.] {
            s.taper(
                LIMESTONE,
                [x, z + side * (3. + tower * 0.5), 8., tower],
                0.6,
                h,
                [6., tower * 0.9],
            );
        }
    });
}

/// Rows of open-air offering tables in a court.
fn offering_tables(s: &mut Site, [x, z, l, w]: [f32; 4], rows: usize, cols: usize) {
    for i in 0..rows {
        for j in 0..cols {
            let tx = x - l * 0.5 + l * (i as f32 + 0.5) / rows as f32;
            let tz = z - w * 0.5 + w * (j as f32 + 0.5) / cols as f32;
            s.block(MUD_BRICK, [tx, tz, 1.2, 1.2], 0.6, 1.6);
        }
    }
}

fn great_aten_temple(s: &mut Site) {
    // +x runs east, from the gateway on the Royal Road to the Sanctuary at the far end.
    s.block(DESERT, [0., 0., 700., 300.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        // Pulled down for its stone after the court left; gypsum foundation beds remain.
        court_walls(s, MUD_DARK, [0., 0., 690., 290.], 0.6, 1.4, 4.);
        s.block(GYPSUM, [-230., 0., 210., 32.], 0.6, 1.0);
        s.block(GYPSUM, [240., 0., 100., 60.], 0.6, 1.0);
        return;
    }
    court_walls(s, MUD_BRICK, [0., 0., 690., 290.], 0.6, 6., 4.);
    pylon(s, -343., 0., 40., 10.);
    // The Long Temple (Per-Hai and Gem-pa-Aten): open courts stepping east behind pylons.
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, WHITEWASH, [-230., 0., 210., 32.], 0.6, 5., 1.6);
    });
    let courts = s.steps(6, 3, 1);
    for i in 0..courts {
        let x = -320. + 190. * (i as f32 + 0.5) / courts as f32 + 15.;
        pylon(s, x, 0., 32., 8.);
    }
    // The Sanctuary at the east end.
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, WHITEWASH, [240., 0., 100., 60.], 0.6, 6., 1.6);
    });
    pylon(s, 190., 0., 40., 9.);
    if s.near() {
        // The fields of brick offering tables either side of the Long Temple.
        let (rows, cols) = if s.full() { (20, 6) } else { (8, 3) };
        offering_tables(s, [-230., -70., 200., 70.], rows, cols);
        offering_tables(s, [-230., 70., 200., 70.], rows, cols);
        s.with_finish(Finish::Stone, |s| {
            s.block(LIMESTONE, [250., 0., 6., 6.], 0.6, 2.2)
        });
    }
}

fn small_aten_temple(s: &mut Site) {
    s.block(DESERT, [0., 0., 200., 120.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, MUD_DARK, [0., 0., 190., 110.], 0.6, 1.6, 4.);
        s.block(GYPSUM, [60., 0., 40., 30.], 0.6, 1.2);
        return;
    }
    // The enclosure's buttressed wall, three pylon gateways along the axis, the sanctuary.
    court_walls(s, MUD_BRICK, [0., 0., 190., 110.], 0.6, 6., 4.);
    pylon(s, -94., 0., 36., 9.);
    if s.near() {
        pylon(s, -40., 0., 30., 8.);
    }
    pylon(s, 20., 0., 30., 8.);
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, WHITEWASH, [60., 0., 40., 30.], 0.6, 6.5, 1.4);
    });
    if s.near() {
        offering_tables(s, [60., 0., 30., 20.], 4, 3);
        s.block(MUD_DARK, [-70., 45., 14., 10.], 0.6, 3.5);
    }
}

fn great_palace(s: &mut Site) {
    // +x runs north-north-east along the Royal Road; the Great Palace lies west of the road
    // (-z), the King's House east of it (+z), the bridge spanning the road between them.
    s.block(DESERT, [0., 0., 440., 280.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    // The Royal Road.
    s.block(MUD_DARK, [0., 30., 440., 14.], 0.6, 0.8);
    if ruined {
        court_walls(s, MUD_DARK, [0., -70., 420., 120.], 0.6, 1.2, 3.);
        court_walls(s, MUD_DARK, [-150., -70., 120., 110.], 0.6, 1.0, 2.);
        court_walls(s, MUD_DARK, [10., 100., 70., 56.], 0.6, 1.4, 2.);
        return;
    }
    // The Great Palace: its river front, state courts with colossal statues and the vast
    // pillared hall at the south end.
    court_walls(s, MUD_BRICK, [0., -70., 420., 120.], 0.6, 7., 3.);
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITEWASH, [-150., -70., 110., 100.], 0.6, 8.);
        s.block(WHITEWASH, [40., -100., 120., 50.], 0.6, 6.5);
    });
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, LIMESTONE, [40., -50., 100., 40.], 0.6, 6., 1.6);
        if s.near() {
            for i in 0..s.steps(8, 4, 2) {
                let x = 0. + 80. * (i as f32 + 0.5) / s.steps(8, 4, 2) as f32;
                s.block(LIMESTONE, [x, -50., 2., 2.], 0.6, 7.);
            }
        }
    });
    // The bridge over the Royal Road, with the Window of Appearances.
    s.block(MUD_BRICK, [10., 30., 10., 30.], 6., 10.);
    for z in [13., 47.] {
        s.block(MUD_BRICK, [10., z, 10., 4.], 0.6, 6.);
    }
    // The King's House east of the road, with its garden and storerooms.
    court_walls(s, MUD_BRICK, [10., 100., 70., 56.], 0.6, 5., 2.);
    s.with_finish(Finish::Whitewash, |s| {
        s.block(WHITEWASH, [10., 92., 40., 30.], 0.6, 6.)
    });
    if s.near() {
        s.block(PAINT_GREEN, [10., 118., 40., 10.], 0.6, 1.2);
        s.block(MUD_DARK, [-60., 100., 40., 50.], 0.6, 4.);
    }
}

fn north_palace(s: &mut Site) {
    // +x runs east from the gate on the Royal Road to the throne room.
    s.block(DESERT, [0., 0., 150., 120.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, MUD_DARK, [0., 0., 142., 112.], 0.6, 1.8, 3.);
        court_walls(s, MUD_DARK, [0., 0., 60., 50.], 0.6, 1.2, 1.4);
        return;
    }
    court_walls(s, MUD_BRICK, [0., 0., 142., 112.], 0.6, 6., 3.);
    // The sunk garden court and its pool, birds and plants painted on the walls round it.
    s.block(WATER, [-10., 0., 30., 20.], 0.6, 0.7);
    court_walls(s, WHITEWASH, [0., 0., 60., 50.], 0.6, 5., 1.4);
    s.block(WHITEWASH, [52., 0., 28., 40.], 0.6, 7.);
    s.block(MUD_BRICK, [0., -44., 120., 16.], 0.6, 5.);
    s.block(MUD_BRICK, [0., 44., 120., 16.], 0.6, 5.);
    if s.near() {
        s.block(PAINT_GREEN, [0., 0., 40., 1.], 5., 5.4);
        pylon(s, -68., 0., 24., 6.5);
    }
}
