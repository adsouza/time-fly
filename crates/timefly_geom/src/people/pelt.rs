//! An animal's pelt hung round someone's shoulders, open in front.
use std::f32::consts::TAU;

use bevy_math::prelude::*;

use super::figure::FUR;
use super::paint::{Layers, Rgb};
use super::shape::Torso;

/// How thick (m) it is, and how far it stands off the tops of the arms.
const PILE_M: f32 = 0.024;
/// How far up the trunk the shoulders are.
const SHOULDERS: f32 = 0.84;
/// Its columns round the body and its rows below the shoulders.
const COLUMNS: usize = 30;
const FALLS: usize = 5;
/// How far (turns) each of its front edges is from the middle at the neck, and at the hem.
const OPEN: [f32; 2] = [0.02, 0.1];

/// How far up the trunk its hem hangs at an angle round it from the front: lowest behind, where
/// the hide of the back is longest, up over the arms, and with the forelegs hanging before.
pub(super) fn hem(turn: f32) -> f32 {
    let (side, ahead) = (TAU * turn).sin_cos();
    let hang = if ahead < 0.0 {
        0.46 - 0.44 * (-ahead).powf(1.2)
    } else {
        0.46 - 0.24 * ahead.powi(2)
    };
    // No pelt is cut straight, nor hangs so.
    let ragged = 0.045 * (TAU * 5.0 * turn + 1.0).sin() + 0.04 * (TAU * 9.0 * turn).sin();
    hang + ragged + 0.035 * side
}

/// Hangs a pelt round the shoulders of `torso` and the tops of the arms, over clothes that are
/// `bulk` stouter (m) than the trunk and with arms so `thick` (m) in them.
pub(super) fn drape(l: &mut Layers, torso: &Torso, colour: Rgb, bulk: f32, thick: f32) {
    let up = torso.neck - torso.hips;
    let tall = up.length();
    let shoulder = (torso.shoulder(1.0) - torso.hips).z;
    let over = thick + PILE_M;
    let round = over / tall;
    // The neck, over the round of the shoulders, and down.
    let top = [
        (1.0_f32.max(SHOULDERS + round), 0.35 * shoulder),
        (SHOULDERS + 0.94 * round, 0.96 * shoulder),
        (SHOULDERS + 0.6 * round, shoulder + 0.8 * over),
        (SHOULDERS, shoulder + over),
    ];
    let rows = top.len() + FALLS;
    let spot = |turn: f32, row: usize, off: f32| {
        let (share, broad) = top.get(row).copied().unwrap_or_else(|| {
            let down = (row + 1 - top.len()) as f32 / FALLS as f32;
            let share = SHOULDERS + (hem(turn) - SHOULDERS) * down;
            // It hangs in toward the hips below the arms.
            let low = ((0.5 - share) / 0.5).clamp(0.0, 1.0);
            (share, shoulder + over - 0.07 * low * shoulder / 0.17)
        });
        torso.about(share, turn, bulk + off, broad - PILE_M + off)
    };
    // Its rim is turned in to what is under it, so it is thick all round.
    let place = |across: f32, row: usize| {
        let column = across * COLUMNS as f32;
        let inner = ((column - 1.0) / (COLUMNS - 2) as f32).clamp(0.0, 1.0);
        let rim = !(0.5..COLUMNS as f32 - 0.5).contains(&column) || row == rows;
        let row = row.min(rows - 1);
        let down = row as f32 / (rows - 1) as f32;
        let open = OPEN[0] + (OPEN[1] - OPEN[0]) * down;
        // Round it from its left edge, as seen from outside.
        let turn = open + (1.0 - 2.0 * open) * inner;
        spot(turn, row, if rim { -0.004 } else { PILE_M })
    };
    l.combed((FUR, colour), [rows, COLUMNS], |across, row| {
        let down = row as f32 * tall * 0.9 / rows as f32;
        (place(across, row), Vec2::new(7.0 * across, down / 0.16))
    });
}
