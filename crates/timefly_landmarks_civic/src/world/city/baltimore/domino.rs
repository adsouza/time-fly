//! The Domino Sugars refinery at Locust Point, and the red neon sign over the harbour.
//!
//! Local `+x` runs along the water, west-south-west (bearing 245.4°), and `+z` out over the harbour,
//! which the front faces. Plans are read off the orthophoto of 2023; the heights, apart from the
//! main building's nine storeys, are estimates.
use super::letters::Lettering;
use super::*;

const SOOT: Colour = [116, 72, 60];
const PALE_ROOF: Colour = [210, 208, 200];
const NEON: Colour = [255, 74, 34];
const TUBE: Colour = [198, 200, 196];
/// The roof that carries the sign.
const ROOF: f32 = 39.;

pub(super) fn draw(s: &mut Site) -> Option<()> {
    let lit = match s.phase? {
        "refinery" => false,
        "neon" | "relit" => true,
        _ => return None,
    };
    // Each building: `[x, z, l, w]`, its colour and its roof.
    for (plan, colour, top) in [
        ([66.5, 5., 73., 44.], SOOT, ROOF),
        ([12.5, 21., 33., 20.], SOOT, 34.),
        ([-3., -10., 32., 40.], TOWN_BRICK, 31.),
        ([-44., -4., 42., 52.], SOOT, 35.),
        ([-73., 28., 30., 16.], TOWN_BRICK, 28.),
        ([-94., -4., 26., 36.], TOWN_BRICK, 20.),
        ([-51., -46., 17., 30.], TOWN_BRICK, 17.),
        ([103., -20., 26., 26.], TOWN_BRICK, 24.),
        ([54., -40., 66., 42.], SOOT, 13.),
        ([22., 46., 60., 24.], PALE_ROOF, 21.),
    ] {
        s.masonry(colour, plan, 0., top);
    }
    // The long shed on the wharf, where the raw sugar ships unload.
    s.block(PALE_ROOF, [-68., 54.5, 114., 24.], 0., 11.);
    if s.near() {
        for i in 0..14 {
            let x = -120. + 8. * i as f32;
            s.block(SLATE, [x, 66.55, 5., 0.12], 1.2, 7.);
        }
    }
    // Sugar silos, and the boiler house's stack.
    for p in [[115.5, -40.], [103.5, -40.], [115.5, -52.], [103.5, -52.]] {
        s.turn(PALE_ROOF, p, &[(5.8, 0.), (5.8, 32.), (0.6, 34.)]);
    }
    s.turn(
        TUBE,
        [-111., -28.],
        &[(3.2, 0.), (2.1, 76.), (2.1, 76.4), (1.7, 76.4)],
    );
    for (x, z) in [(-36., 8.), (-50., -12.)] {
        s.roundel(SOOT, [x, z], &[(1.5, 35.), (1.3, 47.)]);
    }
    // A water tank stood on most such roofs.
    s.roundel(
        TUBE,
        [86., -8.],
        &[(2.6, ROOF + 4.), (2.6, ROOF + 9.), (0., ROOF + 10.6)],
    );
    s.block(DARK, [86., -8., 3.2, 3.2], ROOF, ROOF + 4.);
    if lit {
        // It looks west-north-west, toward the Inner Harbor.
        s.set_down([47.3, 5.], -35f32.to_radians(), sign);
    }
    Some(())
}

/// The sign, 120 feet by 70: an open frame on struts, the two words, and a rim of tubes.
fn sign(s: &mut Site) {
    const HALF: f32 = 18.3;
    let (foot, head) = (ROOF + 2., ROOF + 23.3);
    let bays = s.steps(10, 5, 2);
    for i in 0..=bays {
        let x = HALF * (2. * i as f32 / bays as f32 - 1.);
        s.beam(
            DARK,
            Vec3::new(x, ROOF, -0.7),
            Vec3::new(x, head, -0.7),
            0.17,
        );
        if s.near() {
            let high = Vec3::new(x, ROOF + 15., -0.7);
            s.beam(DARK, Vec3::new(x, ROOF, -9.), high, 0.17);
        }
    }
    let rows = s.steps(6, 3, 1);
    for i in 0..=rows {
        let y = foot + (head - foot) * i as f32 / rows as f32;
        s.beam(
            DARK,
            Vec3::new(-HALF, y, -0.7),
            Vec3::new(HALF, y, -0.7),
            0.13,
        );
    }
    for (word, size, pitch, y, stroke) in [
        ("DOMINO", [4.3, 9.6], 5.75, foot + 9.9, 0.62),
        ("SUGARS", [3.7, 6.4], 5.2, foot + 1.6, 0.5),
    ] {
        let mut lettering = Lettering {
            colour: PALE_ROOF,
            size,
            pitch,
            stroke,
        };
        lettering.spell(s, word, [0., y, 0.], true);
        // The neon runs down the middle of each letter.
        lettering.colour = NEON;
        lettering.stroke = stroke * 0.55;
        lettering.spell(s, word, [0., y, stroke * 0.75], false);
    }
}
