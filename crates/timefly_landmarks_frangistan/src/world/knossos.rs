//! Knossos (Crete) monuments (ranks 1086–1088): the palace round its central court, from the
//! first palace to the Neopalatial rebuilding, its ruin and Evans's concrete restorations, the
//! Little Palace, and the Theatral Area at the head of the Royal Road.
use super::*;

const ASHLAR: Colour = [214, 202, 176];
const GYPSUM: Colour = [228, 222, 206];
const RUBBLE: Colour = [168, 152, 126];
const PLASTER: Colour = [222, 196, 156];
const MINOAN_RED: Colour = [150, 46, 36];
const DARK: Colour = [70, 52, 40];
const CONCRETE: Colour = [196, 188, 172];
const HILL: Colour = [170, 156, 120];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "knossos-palace" => palace(s),
        "knossos-little-palace" => little_palace(s),
        "knossos-theatral-area" => theatral_area(s),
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

/// A wing of flat-roofed rooms stepping in height: `n` blocks along its z extent.
fn wing(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4], h: f32, n: usize) {
    let step = w / n as f32;
    for i in 0..n {
        let bz = z - w * 0.5 + step * (i as f32 + 0.5);
        let bh = h - [0., 1.6, 0.8][i % 3];
        s.block(c, [x, bz, l, step - 0.8], 0.6, bh);
    }
}

/// The long, narrow storerooms of the west wing, opening off their corridor.
fn magazines(s: &mut Site, [x, z, l, w]: [f32; 4], h: f32, n: usize) {
    let step = w / n as f32;
    for i in 0..n {
        let bz = z - w * 0.5 + step * (i as f32 + 0.5);
        s.block(RUBBLE, [x, bz, l, step * 0.62], 0.6, h);
    }
}

fn palace(s: &mut Site) {
    // +x runs east, +z south; the central court lies long north to south.
    s.block(HILL, [0., 0., 200., 170.], 0., 0.6);
    // The west court and its raised walkways.
    s.block(GYPSUM, [-62., 0., 50., 3.], 0.6, 0.9);
    s.block(GYPSUM, [-62., -24., 3., 40.], 0.6, 0.9);
    match s.phase {
        Some("ruin") => ruined_palace(s),
        Some("evans") => {
            ruined_palace(s);
            // Evans's reinforced-concrete restorations of the 1920s: the North Entrance
            // bastion and its painted portico, the throne room, the Grand Staircase.
            s.block(CONCRETE, [24., -66., 18., 14.], 0.6, 6.);
            s.colonnade(MINOAN_RED, [24., -58., 16.], 6., 9., 3, 0.9);
            s.block(CONCRETE, [24., -58., 18., 3.], 9., 9.4);
            s.block(PLASTER, [0., -20., 12., 14.], 0.6, 6.);
            s.block(CONCRETE, [44., 18., 14., 18.], 0.6, 8.);
            s.colonnade(MINOAN_RED, [10., 46., 12.], 0.6, 6., 3, 0.8);
        }
        Some("old") => {
            // The First Palace: wings round the same court, lower and less regular.
            s.with_finish(Finish::Stone, |s| {
                magazines(s, [-16., 0., 26., 100.], 6., s.steps(12, 6, 3));
            });
            wing(s, PLASTER, [58., 8., 46., 90.], 8., s.steps(6, 3, 2));
            wing(s, PLASTER, [20., -46., 56., 26.], 7., 1);
            wing(s, PLASTER, [24., 46., 64., 26.], 6.5, 1);
        }
        _ => {
            // The Neopalatial palace of about 1700–1450 BCE.
            s.with_finish(Finish::Stone, |s| {
                // The ashlar west façade on the west court.
                s.block(ASHLAR, [-32., 0., 4., 110.], 0.6, 9.);
                magazines(s, [-16., 0., 26., 104.], 8., s.steps(18, 9, 4));
            });
            // The west wing's upper floor over the throne room and the shrines.
            s.block(PLASTER, [-2., -22., 14., 24.], 0.6, 10.);
            // East wing: the residential quarter terraced down the slope, Grand Staircase.
            wing(s, PLASTER, [58., 8., 46., 94.], 14., s.steps(8, 4, 2));
            wing(s, PLASTER, [20., -46., 56., 26.], 9., s.steps(3, 2, 1));
            wing(s, PLASTER, [24., 46., 64., 26.], 8., s.steps(3, 2, 1));
            // The North Entrance's pillared hall.
            s.block(PLASTER, [24., -66., 18., 14.], 0.6, 6.5);
            if s.near() {
                // Red cypress-trunk columns round the light wells and the court.
                s.colonnade(MINOAN_RED, [20., -29., 24.], 0.6, 6., 6, 0.8);
                s.colonnade(MINOAN_RED, [20., 29., 24.], 0.6, 6., 6, 0.8);
                s.block(DARK, [0., -20., 6., 8.], 10., 10.4);
            }
        }
    }
}

fn ruined_palace(s: &mut Site) {
    // Burnt about 1375 BCE and never rebuilt; the stone socles and gypsum floors remain.
    s.with_finish(Finish::Stone, |s| {
        magazines(s, [-16., 0., 26., 104.], 2.4, s.steps(18, 9, 4));
        s.block(ASHLAR, [-32., 0., 4., 110.], 0.6, 3.);
    });
    s.with_finish(Finish::Stone, |s| {
        court_walls(s, RUBBLE, [58., 8., 46., 94.], 0.6, 3.4, 1.6);
        court_walls(s, RUBBLE, [20., -46., 56., 26.], 0.6, 2.4, 1.4);
        court_walls(s, RUBBLE, [24., 46., 64., 26.], 0.6, 2.2, 1.4);
    });
    if s.near() {
        // Storage jars (pithoi) still standing in the magazines.
        for i in 0..s.steps(8, 4, 2) {
            let z = -40. + 80. * i as f32 / s.steps(8, 4, 2) as f32;
            s.block(PLASTER, [-10., z, 1.2, 1.2], 0.6, 2.2);
        }
    }
}

fn little_palace(s: &mut Site) {
    s.block(HILL, [0., 0., 44., 36.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        court_walls(s, RUBBLE, [0., 0., 40., 32.], 0.6, 2., 1.2);
        return;
    }
    s.with_finish(Finish::Stone, |s| {
        s.block(ASHLAR, [0., 0., 40., 32.], 0.6, 7.);
    });
    s.block(PLASTER, [-8., 4., 16., 16.], 7., 8.);
    if s.near() {
        s.colonnade(MINOAN_RED, [6., -16.6, 20.], 0.6, 5., 4, 0.7);
    }
}

fn theatral_area(s: &mut Site) {
    // +x runs west-north-west along the Royal Road from the stepped theatral area.
    s.block(HILL, [0., 0., 120., 32.], 0., 0.6);
    // The paved Royal Road toward the Little Palace.
    s.with_finish(Finish::Stone, |s| {
        s.block(GYPSUM, [16., 0., 88., 3.6], 0.6, 0.8);
    });
    let ruined = matches!(s.phase, Some("ruin"));
    let rise = if ruined { 2.2 } else { 3.2 };
    // The two flights of broad steps meeting at a right angle.
    for (i, x) in [-54., -50., -46.].into_iter().enumerate() {
        let h = 0.6 + rise * (3 - i) as f32 / 3.;
        s.block(ASHLAR, [x, 4., 4., 22.], 0.6, h);
    }
    s.block(ASHLAR, [-44., -10., 12., 4.], 0.6, 0.6 + rise * 0.6);
    if !ruined && s.near() {
        s.block(RUBBLE, [-40., 10., 6., 6.], 0.6, 3.6);
    }
}
