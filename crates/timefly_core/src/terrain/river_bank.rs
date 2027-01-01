//! River banks: the ground beside a river as it is drawn (Tony's shot of 2026-12-24: a creek stood
//! two metres over the wood it ran through).
//!
//! The generator carves a river's channel into the height texels at least two texels wide
//! (`CHANNEL_MIN_TEXELS`, 586 m), or the bilinear ground would hide the water between them. The
//! water is drawn at the river's own width, so a creek ran along the top of a trough hundreds of
//! metres wide, with the land either side of it metres under its water. Here the ground between the
//! texels takes the river's own shape again: it shelves up to the water's edge, climbs a bank to a
//! little over the water, and lies level with the bank's top until the land itself is higher.
//!
//! ```text
//! From one field's four taps: level, half-width hw and centreline offset o as `blended_water`
//! reads them; r = hw - |o| (metres inside the water's edge, negative outside); D = level - h.
//! In the water:   h' = level - max(D · min(r / shelf, 1), -b)    shelf = min(hw / 2, D · SHELF_RUN)
//! Beside it:      h' = max(h, level + min(b, SLOPE · -r))        out to a texel, gone by two
//! b: the bank's height (`bank_rise_m`), falling to a little under the water where the drawn quad
//!    is about as wide as the river, whose water would else be hidden by a triangle from bank to bank.
//! ```
//!
//! Land that is higher anyway (a gorge's wall) stays as it is, and so do the ground where standing
//! water comes in (a mouth) and the texels themselves: the water's level, the river floors of
//! coarse vertices and the paint's light read the field as it was. Mirrored by `river_banked` in
//! `terrain_cdlod.wesl`, from the same four numbers a texel ([`BankTap`]).

use crate::ease::smoothstep_f32;
use crate::region::grid::{Field, RIBBON_NONE_M, decode_river};
use crate::region::river_joins::JoinedRiver;

use super::{CROSSING_REACH_TEXELS, DRY_BELOW_M, TapTexel, WaterSample, bilerp};

/// A bank climbs this much a metre.
pub const BANK_SLOPE: f32 = 0.2;
/// The bed falls away from the water's edge to its depth over at most this many times that depth.
pub const SHELF_RUN: f32 = 4.0;
/// A brook's bank stands this high over its water (m)...
const BROOK_RISE_M: f32 = 0.4;
/// ...and a river's higher by this share of its half-width, up to [`RISE_MORE_M`] more.
const RISE_PER_HALF_WIDTH: f32 = 0.04;
const RISE_MORE_M: f32 = 1.6;
/// The highest bank (m).
pub const BANK_RISE_MAX_M: f32 = BROOK_RISE_M + RISE_MORE_M;
/// Drawn quads from the first to the second share of the half-width take the bank down to
/// [`SUNK_M`] under the water, plus [`SUNK_PER_QUAD`] of their width.
const COARSE_QUADS: [f32; 2] = [0.5, 1.0];
const SUNK_M: f32 = 0.25;
const SUNK_PER_QUAD: f32 = 0.01;
/// The half-width a tap over standing water carries ([`BankTap::half_width_m`]); any over
/// [`RIBBON_NONE_M`] by far would do.
pub const STANDING_HALF_WIDTH_M: f32 = 1.0e6;

/// What a texel tells of the bank beside it; the inner height texture's four channels.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BankTap {
    pub h_m: f32,
    pub level_m: f32,
    /// A river's half-width; [`STANDING_HALF_WIDTH_M`] over standing water, `-RIBBON_NONE_M` on
    /// dry land.
    pub half_width_m: f32,
    pub offset_m: f32,
}

impl BankTap {
    /// Texel `i` of `field`.
    pub fn of(field: &Field, i: usize) -> Self {
        Self::from(&TapTexel {
            h_m: field.elevation_m()[i],
            level_m: field.water_level_m()[i],
            river: decode_river(field.sampled_river(i)),
            is_river: field.is_river(i),
        })
    }

    fn standing(&self) -> bool {
        self.half_width_m >= STANDING_HALF_WIDTH_M
    }
}

impl From<&TapTexel> for BankTap {
    fn from(texel: &TapTexel) -> Self {
        let &TapTexel { h_m, level_m, .. } = texel;
        let (half_width_m, offset_m) = if texel.is_river {
            let [ribbon, _, _, offset] = texel.river;
            (ribbon + offset.abs(), offset)
        } else if level_m - h_m > DRY_BELOW_M {
            (STANDING_HALF_WIDTH_M, 0.0)
        } else {
            (-(RIBBON_NONE_M as f32), 0.0)
        };
        BankTap {
            h_m,
            level_m,
            half_width_m,
            offset_m,
        }
    }
}

/// How high (m) the bank of a river `half_width_m` to a side stands over its water.
pub fn bank_rise_m(half_width_m: f32) -> f32 {
    BROOK_RISE_M + (RISE_PER_HALF_WIDTH * half_width_m.max(0.0)).min(RISE_MORE_M)
}

/// How far (m) the bank's slope reaches back from the water of a river `half_width_m` to a side.
pub fn bank_width_m(half_width_m: f32) -> f32 {
    bank_rise_m(half_width_m) / BANK_SLOPE
}

/// A ribbon over this share of [`RIBBON_NONE_M`] is standing water's, not a river's.
const STANDING_RIBBON: f32 = 0.3;

/// Whether `water` ([`super::blended_water`]) is a river, or lies on this `share` of its bare
/// bank from the foot up.
pub fn on_bank(water: &WaterSample, share: f32) -> bool {
    water.ribbon_m < STANDING_RIBBON * RIBBON_NONE_M as f32
        && water.half_width_m > 0.0
        && water.ribbon_m > -share * bank_width_m(water.half_width_m)
}

/// The ground `h` at a point of a field with its bank (module docs), drawn with quads `quad_m`
/// wide: from the point's four taps `t` (in [`super::taps`]' order), its bilinear weights and the
/// texels' spacing. Where rivers meet, `join` has their own courses
/// ([`crate::region::river_joins`]).
pub fn banked_m(
    h: f32,
    t: &[BankTap; 4],
    fu: f32,
    fv: f32,
    spacing_m: f32,
    quad_m: f32,
    join: Option<JoinedRiver>,
) -> f32 {
    let none = RIBBON_NONE_M as f32;
    let river = |x: &BankTap| !x.standing() && x.half_width_m > -none;
    if !t.iter().any(river) {
        return h;
    }
    let standing = bilerp(t.map(|x| f32::from(x.standing())), fu, fv);
    let keep = 1.0 - smoothstep_f32(0.0, 0.5, standing);
    if keep <= 0.0 {
        return h;
    }
    let level = bilerp(t.map(|x| x.level_m), fu, fv);
    let widths = t.map(|x| x.half_width_m.min(none));
    let offsets = t.map(|x| x.offset_m);
    let (lo, hi) = offsets
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &o| (lo.min(o), hi.max(o)));
    // Two rivers, not one seen from both banks (`field_water`).
    let crossing = lo < 0.0 && hi > 0.0 && hi - lo > CROSSING_REACH_TEXELS * spacing_m;
    let (half_width, offset) = if crossing {
        let ribbon = bilerp([0, 1, 2, 3].map(|k| widths[k] - offsets[k].abs()), fu, fv);
        (ribbon, 0.0)
    } else {
        (bilerp(widths, fu, fv), bilerp(offsets, fu, fv))
    };
    let [half_width, offset] = match join {
        Some(join) => join.over(half_width, offset),
        None => [half_width, offset],
    };
    let inside = half_width - offset.abs();
    let half_width = half_width.max(0.01);
    let coarse = smoothstep_f32(COARSE_QUADS[0], COARSE_QUADS[1], quad_m / half_width);
    let sunk = SUNK_M + SUNK_PER_QUAD * quad_m;
    let rise = bank_rise_m(half_width);
    let rise = rise - (rise + sunk) * coarse;
    let depth = level - h;
    let shaped = if inside >= 0.0 {
        if depth <= 0.0 {
            return h;
        }
        let shelf = (0.5 * half_width).min(SHELF_RUN * depth).max(0.01);
        level - (depth * (inside / shelf).min(1.0)).max((-rise).min(depth))
    } else {
        let bank = level + rise.min(-BANK_SLOPE * inside);
        let far = 1.0 - smoothstep_f32(spacing_m, 2.0 * spacing_m, -inside);
        h + (h.max(bank) - h) * far
    };
    h + (shaped - h) * keep
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: f32 = 293.0;
    const FINE: f32 = 0.286;

    /// A river along z whose centreline lies `at` of the way from the left taps to the right ones,
    /// its trough's texels `depth` and 0.3 m under its water at 10 m.
    fn taps(half_width_m: f32, at: f32) -> [BankTap; 4] {
        let tap = |offset_m: f32, h_m: f32| BankTap {
            h_m,
            level_m: 10.0,
            half_width_m,
            offset_m,
        };
        let (l, r) = (tap(at * T, 8.0), tap((at - 1.0) * T, 7.5));
        [l, r, l, r]
    }

    /// The ground `across` metres right of the centreline.
    fn ground(half_width_m: f32, across: f32, quad: f32) -> (f32, f32) {
        let fu = 0.5 + across / T;
        let h = 8.0 - 0.5 * fu;
        let t = taps(half_width_m, 0.5);
        (h, banked_m(h, &t, fu, 0.5, T, quad, None))
    }

    #[test]
    fn the_land_beside_a_river_stands_over_its_water() {
        for half_width in [1.0, 6.0, 30.0, 90.0] {
            let rise = bank_rise_m(half_width);
            for side in [-1.0, 1.0] {
                let (_, edge) = ground(half_width, side * half_width, FINE);
                assert!((edge - 10.0).abs() < 0.02, "{half_width}: {edge}");
                let (_, half_up) = ground(half_width, side * (half_width + 1.0), FINE);
                assert!(
                    (half_up - 10.0 - BANK_SLOPE).abs() < 0.02,
                    "{half_width}: {half_up}"
                );
                for past in [0.0, 5.0, 20.0] {
                    let x = half_width + bank_width_m(half_width) + past;
                    if x > 0.49 * T {
                        continue;
                    }
                    let (was, top) = ground(half_width, side * x, FINE);
                    assert!((top - 10.0 - rise).abs() < 0.02, "{half_width} {x}: {top}");
                    assert!(was < 8.1);
                }
            }
        }
    }

    #[test]
    fn its_bed_shelves_down_from_the_edge_to_where_it_was() {
        for half_width in [1.0f32, 6.0, 30.0] {
            let mut last = 0.0;
            for k in 0..=20 {
                let inside = half_width * k as f32 / 20.0;
                let (was, bed) = ground(half_width, half_width - inside, FINE);
                assert!(
                    bed <= 10.01 && bed >= was - 1e-3,
                    "{half_width} {inside}: {bed}"
                );
                assert!(10.0 - bed >= last - 0.03, "{half_width} {inside}: {bed}");
                last = 10.0 - bed;
            }
            let (was, bed) = ground(half_width, 0.0, FINE);
            assert!((was - bed).abs() < 1e-3, "{half_width}: {was} {bed}");
        }
    }

    #[test]
    fn it_never_jumps() {
        for quad in [FINE, 2.0, 9.0, 40.0] {
            for half_width in [1.0, 8.0, 60.0] {
                let mut last = ground(half_width, -140.0, quad).1;
                for k in 1..5600 {
                    let g = ground(half_width, -140.0 + 0.05 * k as f32, quad).1;
                    // The steepest it gets: a brook's bed, two metres down over half a metre.
                    assert!((g - last).abs() < 0.25, "{half_width} {k}: {last} {g}");
                    last = g;
                }
            }
        }
    }

    #[test]
    fn coarse_quads_leave_the_water_in_sight() {
        for half_width in [1.0f32, 8.0, 60.0] {
            for across in [0.0, 0.5, 0.99, 1.01, 1.5, 3.0] {
                let (_, g) = ground(half_width, across * half_width, 1.2 * half_width);
                assert!(g < 9.8, "{half_width} {across}: {g}");
            }
        }
    }

    #[test]
    fn higher_land_and_land_without_a_river_stay() {
        let mut t = taps(10.0, 0.5);
        assert_eq!(banked_m(30.0, &t, 0.7, 0.5, T, FINE, None), 30.0);
        for x in &mut t {
            x.half_width_m = -(RIBBON_NONE_M as f32);
        }
        assert_eq!(banked_m(3.0, &t, 0.7, 0.5, T, FINE, None), 3.0);
        // Where a lake or the sea comes in, the shore is its own.
        let mut t = taps(10.0, 0.5);
        for x in &mut t[..2] {
            (x.half_width_m, x.offset_m) = (STANDING_HALF_WIDTH_M, 0.0);
        }
        assert_eq!(banked_m(3.0, &t, 0.7, 0.3, T, FINE, None), 3.0);
    }
}
