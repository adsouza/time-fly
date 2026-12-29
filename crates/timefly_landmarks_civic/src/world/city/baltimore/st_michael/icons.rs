//! Icons in the church's own manner: standing saints in bright robes with gilt haloes, drawn as
//! flat shapes on a panel a metre high, whose foot is its origin.
use super::*;

const SKIN: Colour = [222, 178, 138];
const HAIR: Colour = [74, 48, 32];
pub(super) const RED: Colour = [176, 44, 46];
pub(super) const BLUE: Colour = [40, 88, 168];
const GREEN: Colour = [44, 118, 92];
const OCHRE: Colour = [206, 146, 62];
const PURPLE: Colour = [108, 58, 116];
const WHITE: Colour = [236, 232, 220];
pub(super) const HALO: Colour = [240, 204, 98];
const BOOK: Colour = [150, 30, 40];

/// The robe and the cloak over it of each saint in turn.
const ROBES: [[Colour; 2]; 8] = [
    [RED, BLUE],
    [BLUE, RED],
    [GREEN, OCHRE],
    [WHITE, RED],
    [OCHRE, GREEN],
    [PURPLE, WHITE],
    [BLUE, OCHRE],
    [RED, GREEN],
];

fn disc(m: &mut Model, p: &Panel, colour: Colour, lift: f32, c: Vec2, r: f32) {
    p.star(m, colour, lift, c, [r; 2], 5);
}

/// The `which`th saint, a metre tall with the halo, `lift` metres off the panel. The scale of the
/// panel is the saint's height.
pub(super) fn saint(m: &mut Model, p: &Panel, which: usize, lift: f32) {
    let [robe, cloak] = ROBES[which % ROBES.len()];
    let body = [
        (-0.17, 0.),
        (0.17, 0.),
        (0.15, 0.36),
        (0.18, 0.62),
        (0.09, 0.77),
        (-0.09, 0.77),
        (-0.18, 0.62),
        (-0.15, 0.36),
    ];
    p.paint(m, robe, lift, &body.map(Vec2::from));
    let over = [
        (-0.18, 0.62),
        (-0.09, 0.77),
        (0.03, 0.77),
        (0.11, 0.4),
        (-0.02, 0.06),
        (-0.16, 0.1),
        (-0.15, 0.36),
    ];
    let step = 0.012;
    p.paint(m, cloak, lift + step, &over.map(Vec2::from));
    bust(m, p, lift + step);
    let (lo, hi) = (v2(0., 0.5), v2(0.1, 0.63));
    let held = if which.is_multiple_of(2) { BOOK } else { WHITE };
    p.fill(m, held, lift + 2. * step, lo, hi);
    disc(m, p, SKIN, lift + 2. * step, v2(-0.05, 0.6), 0.03);
}

/// A head with its halo at the top of the panel.
fn bust(m: &mut Model, p: &Panel, lift: f32) {
    let head = v2(0., 0.865);
    let step = 0.012;
    p.star(m, HALO, lift, head, [0.13; 2], 7);
    disc(m, p, HAIR, lift + step, head - v2(0., 0.01), 0.078);
    disc(m, p, SKIN, lift + 2. * step, head - v2(0., 0.015), 0.055);
}

/// An archangel: a saint between two folded wings.
pub(super) fn angel(m: &mut Model, p: &Panel, which: usize, lift: f32) {
    for side in [-1., 1.] {
        let wing = [
            (0.06, 0.72),
            (0.2, 0.86),
            (0.31, 0.74),
            (0.3, 0.4),
            (0.22, 0.12),
            (0.14, 0.4),
        ];
        let wing = wing.map(|(x, y)| v2(side * x, y));
        p.paint(m, OCHRE, lift, &wing);
    }
    saint(m, p, which, lift + 0.012);
}

/// The Mother of God with the child on her arm.
fn mother(m: &mut Model, p: &Panel, lift: f32) {
    saint(m, p, 1, lift);
    let child = p.placed(v2(0.07, 0.42), 0.36);
    saint(m, &child, 4, lift + 0.04);
}

/// Who stands in a framed icon.
#[derive(Clone, Copy)]
pub(super) enum Who {
    Saint(usize),
    Angel(usize),
    Mother,
}

/// A round-headed icon `wide` and `high` in a frame, on a ground of `ground`.
pub(super) fn icon(
    m: &mut Model,
    p: &Panel,
    [wide, high]: [f32; 2],
    [frame, ground]: [Colour; 2],
    who: Who,
) {
    p.paint(m, frame, 0.03, &arched(wide, high, 8));
    let rim = 0.09 * wide;
    let inner = p.placed(v2(0., rim), 1.);
    let field = [wide - 2. * rim, high - 2. * rim];
    inner.paint(m, ground, 0.05, &arched(field[0], field[1], 8));
    let tall = (0.94 * field[1]).min(2.2 * field[0]);
    let figure = inner.placed(v2(0., 0.02 * high), tall);
    match who {
        Who::Saint(k) => saint(m, &figure, k, 0.07),
        Who::Angel(k) => angel(m, &figure, k, 0.07),
        Who::Mother => mother(m, &figure, 0.07),
    }
}

/// The Last Supper: a row of haloed heads behind a white table, `wide` across.
pub(super) fn supper(m: &mut Model, p: &Panel, wide: f32) {
    for i in 0..9 {
        let u = (i as f32 - 4.) / 4.;
        let at = v2(0.42 * wide * u, 0.24 * wide * (1. - 0.45 * u * u) - 0.72);
        saint(m, &p.placed(at, 1.05), i * 3 + usize::from(i == 4), 0.07);
    }
    let cloth = [(-0.4, 0.), (0.4, 0.), (0.36, 0.1), (-0.36, 0.1)];
    p.paint(m, WHITE, 0.16, &cloth.map(|(x, y)| v2(x * wide, y * wide)));
}

/// Christ enthroned in a wreath of light, `r` across the panel's origin.
pub(super) fn glory(m: &mut Model, p: &Panel, r: f32, lift: f32) {
    let rings = [(RED, 1.), (HALO, 0.93), (BLUE, 0.86), (GREEN, 0.62)];
    for (k, (colour, share)) in rings.into_iter().enumerate() {
        let lift = lift + 0.015 * k as f32;
        p.star(m, colour, lift, Vec2::ZERO, [share * r; 2], 12);
    }
    saint(m, &p.placed(v2(0., -0.86 * r), 1.7 * r), 0, lift + 0.06);
}

/// A Ukrainian cross, its arms ending in trefoils, a metre tall for a `scale` of 1.
pub(super) fn cross(m: &mut Model, p: &Panel, colour: Colour, scale: f32) {
    let p = p.placed(Vec2::ZERO, scale);
    let bars = [
        [v2(-0.03, 0.), v2(0.03, 1.)],
        [v2(-0.3, 0.55), v2(0.3, 0.61)],
        [v2(-0.17, 0.78), v2(0.17, 0.84)],
    ];
    for [lo, hi] in bars {
        p.fill(m, colour, 0.03, lo, hi);
    }
    for c in [v2(0., 1.), v2(-0.3, 0.58), v2(0.3, 0.58)] {
        disc(m, &p, colour, 0.035, c, 0.06);
    }
}
