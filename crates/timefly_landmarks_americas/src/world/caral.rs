//! Caral (Supe valley, Peru) monuments (ranks 1083–1085): the Pirámide Mayor with its sunken
//! circular plaza, the Amphitheatre Temple, and the Pyramid of the Gallery, built of stone
//! and shicra bags from about 2600 BCE and left by about 1800 BCE.
use super::*;

const STONE: Colour = [176, 156, 124];
const STONE_DARK: Colour = [138, 120, 94];
const PLASTER: Colour = [214, 196, 160];
const RED_PAINT: Colour = [160, 82, 62];
const DESERT: Colour = [196, 172, 132];

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "caral-piramide-mayor" => piramide_mayor(s),
        "caral-anfiteatro" => anfiteatro(s),
        "caral-galeria" => galeria(s),
        _ => return None,
    }
    Some(())
}

/// A stepped platform mound of `levels` terraces from `lo` to `hi`, shrinking by `inset`
/// (along x and z) at each terrace.
fn terraces(
    s: &mut Site,
    [x, z, l, w]: [f32; 4],
    lo: f32,
    hi: f32,
    levels: usize,
    inset: [f32; 2],
) {
    let rise = (hi - lo) / levels as f32;
    for i in 0..levels {
        let k = i as f32;
        let c = if i % 2 == 0 { STONE } else { STONE_DARK };
        s.block(
            c,
            [x, z, l - inset[0] * k, w - inset[1] * k],
            lo + rise * k,
            lo + rise * (k + 1.),
        );
    }
}

fn sunken_plaza(s: &mut Site, x: f32, z: f32, r: f32, h: f32) {
    s.ring(STONE_DARK, Vec2::new(x, z), [r - 2.4, r], 0., h);
}

fn piramide_mayor(s: &mut Site) {
    // +x runs east; the stair climbs north (-z) from the sunken circular plaza at the south.
    s.block(DESERT, [0., 0., 160., 190.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        s.taper(STONE_DARK, [0., -20., 150., 140.], 0.6, 18., [60., 50.]);
        sunken_plaza(s, 0., 72., 19., 0.8);
        return;
    }
    let levels = s.steps(6, 6, 3);
    terraces(s, [0., -20., 150., 140.], 0.6, 28., levels, [18., 16.]);
    s.stairs([0., 30., 10., 40.], 0., 28.);
    sunken_plaza(s, 0., 72., 19., 1.8);
    if s.near() {
        // The atrium with its ceremonial hearth on the summit.
        s.with_finish(Finish::Whitewash, |s| {
            s.block(PLASTER, [0., -24., 30., 2.], 28., 30.);
            s.block(PLASTER, [-14., -10., 2., 26.], 28., 30.);
            s.block(PLASTER, [14., -10., 2., 26.], 28., 30.);
        });
        s.block(RED_PAINT, [0., -14., 3., 3.], 28., 28.8);
    }
}

fn anfiteatro(s: &mut Site) {
    // The circular sunken plaza at the south (+z), the temple platform behind it.
    s.block(DESERT, [0., 0., 70., 80.], 0., 0.6);
    let ruined = matches!(s.phase, Some("ruin"));
    sunken_plaza(s, 0., 20., 18., if ruined { 1.0 } else { 2.4 });
    if ruined {
        s.taper(STONE_DARK, [0., -24., 60., 28.], 0.6, 6., [30., 12.]);
        return;
    }
    let levels = s.steps(3, 3, 2);
    terraces(s, [0., -24., 60., 28.], 0.6, 8., levels, [8., 4.]);
    s.stairs([0., -6., 8., 16.], 0., 8.);
    s.with_finish(Finish::Whitewash, |s| {
        s.block(PLASTER, [0., -26., 24., 12.], 8., 10.);
    });
    if s.near() {
        s.block(RED_PAINT, [0., -19.8, 6., 0.4], 8., 9.4);
    }
}

fn galeria(s: &mut Site) {
    s.block(DESERT, [0., 0., 80., 60.], 0., 0.6);
    if matches!(s.phase, Some("ruin")) {
        s.taper(STONE_DARK, [0., -4., 72., 48.], 0.6, 8., [40., 24.]);
        return;
    }
    let levels = s.steps(3, 3, 2);
    terraces(s, [0., -4., 72., 48.], 0.6, 10., levels, [10., 8.]);
    s.stairs([0., 24., 8., 12.], 0., 10.);
    // The gallery: a long roofed passage along the summit.
    s.with_finish(Finish::Whitewash, |s| {
        s.block(PLASTER, [0., -6., 40., 8.], 10., 12.);
    });
    if s.near() {
        s.block(STONE_DARK, [0., -6., 36., 4.], 12., 12.4);
    }
}
