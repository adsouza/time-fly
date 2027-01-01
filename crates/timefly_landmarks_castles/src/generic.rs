//! Generic castles, fortresses, palaces and ruins for Castles of the World
//! (`timefly_core::landmarks::castles`). Pure geometry, no ECS, no dates.
//!
//! Each silhouette fits inside its footprint `[length, width]` (`+x` length, `+z` width, `+y` up
//! from `0.0`), with outward-wound closed volumes and matching colliders.

use super::models::{Finish, Lod, Model};
use crate::prelude::*;
use timefly_core::landmarks::params::castle::{CastleFort, CastleMasonry, CastleStyle};
use timefly_landmarks_kit::castles::{Colour, block, round, taper};

const WINDOW: Colour = [50, 52, 58];
const TIMBER_DARK: Colour = [64, 52, 46];
const RUBBLE: Colour = [132, 126, 114];

#[derive(Clone, Copy)]
struct Palette {
    wall: (Colour, Finish),
    trim: Colour,
    roof: (Colour, Finish),
}

fn palette(m: CastleMasonry) -> Palette {
    match m {
        CastleMasonry::Grey => Palette {
            wall: ([158, 152, 140], Finish::Stone),
            trim: [188, 182, 168],
            roof: ([68, 76, 86], Finish::Matte),
        },
        CastleMasonry::Pale => Palette {
            wall: ([216, 202, 174], Finish::Stone),
            trim: [232, 222, 202],
            roof: ([174, 102, 74], Finish::RoofTile),
        },
        CastleMasonry::Brick => Palette {
            wall: ([166, 94, 72], Finish::Brick),
            trim: [204, 188, 164],
            roof: ([118, 60, 48], Finish::RoofTile),
        },
        CastleMasonry::Sandstone => Palette {
            wall: ([196, 156, 114], Finish::Plaster),
            trim: [218, 184, 142],
            roof: ([148, 116, 82], Finish::Matte),
        },
        CastleMasonry::Timber => Palette {
            wall: ([224, 220, 210], Finish::Whitewash),
            trim: TIMBER_DARK,
            roof: ([56, 62, 68], Finish::RoofTile),
        },
    }
}

fn bit(seed: u32, shift: u32) -> f32 {
    ((seed >> shift) & 7) as f32 / 7.0
}

fn with_finish(m: &mut Model, finish: Finish, f: impl FnOnce(&mut Model)) {
    let prev = m.set_finish(finish);
    f(m);
    m.set_finish(prev);
}

fn merlons(m: &mut Model, c: Colour, p: Vec2, size: Vec2, top: f32) {
    let h = 1.05;
    let t = 0.65;
    for side in [-1.0_f32, 1.0] {
        let nx = (size.x / 3.4).floor().max(2.0) as usize;
        for i in 0..nx {
            let x = ((i as f32 + 0.5) / nx as f32 - 0.5) * (size.x - 1.2);
            block(
                m,
                c,
                p + Vec2::new(x, side * (size.y - t) * 0.5),
                top,
                top + h,
                Vec2::new(1.4, t),
            );
        }
        let nz = (size.y / 3.4).floor().max(2.0) as usize;
        for i in 0..nz {
            let z = ((i as f32 + 0.5) / nz as f32 - 0.5) * (size.y - 1.2);
            block(
                m,
                c,
                p + Vec2::new(side * (size.x - t) * 0.5, z),
                top,
                top + h,
                Vec2::new(t, 1.4),
            );
        }
    }
}

fn windows(m: &mut Model, p: Vec2, size: Vec2, y0: f32, y1: f32, cols: usize, both_axes: bool) {
    for side in [-1.0_f32, 1.0] {
        for i in 0..cols {
            let x = ((i as f32 + 0.5) / cols as f32 - 0.5) * (size.x - 2.6);
            block(
                m,
                WINDOW,
                p + Vec2::new(x, side * (size.y * 0.5 + 0.08)),
                y0,
                y1,
                Vec2::new((size.x / cols as f32 * 0.36).min(1.6), 0.18),
            );
        }
        if both_axes {
            let nz = (cols * 2 / 3).max(2);
            for i in 0..nz {
                let z = ((i as f32 + 0.5) / nz as f32 - 0.5) * (size.y - 2.6);
                block(
                    m,
                    WINDOW,
                    p + Vec2::new(side * (size.x * 0.5 + 0.08), z),
                    y0,
                    y1,
                    Vec2::new(0.18, (size.y / nz as f32 * 0.36).min(1.6)),
                );
            }
        }
    }
}

fn castle(p: &CastleFort, pal: Palette, lod: Lod) -> Model {
    let mut m = Model::default();
    let [len, wid] = p.size_m;
    let margin = 4.2_f32;
    let cw = (len - margin * 2.0).max(16.0);
    let cd = (wid - margin * 2.0).max(14.0);
    let wall_t = 2.6;
    let wall_h = 8.5 + 2.5 * bit(p.seed, 2);
    let keep_h = 18.0 + 7.0 * bit(p.seed, 6);
    let keep_x = -cw * 0.16 * (if p.seed & 1 == 0 { 1.0 } else { -1.0 });
    let keep_size = Vec2::new((cw * 0.38).clamp(10.0, 18.0), (cd * 0.44).clamp(9.0, 16.0));
    let round_towers = p.seed & 2 != 0 && p.masonry != CastleMasonry::Timber;
    let tw_r = (3.0 + 1.0 * bit(p.seed, 10)).min(margin - 0.2);
    let tw_h = wall_h + 4.0 + 2.5 * bit(p.seed, 13);

    with_finish(&mut m, pal.wall.1, |m| {
        // Curtain walls.
        for side in [-1.0_f32, 1.0] {
            block(
                m,
                pal.wall.0,
                Vec2::new(0.0, side * (cd - wall_t) * 0.5),
                0.0,
                wall_h,
                Vec2::new(cw, wall_t),
            );
            block(
                m,
                pal.wall.0,
                Vec2::new(side * (cw - wall_t) * 0.5, 0.0),
                0.0,
                wall_h,
                Vec2::new(wall_t, cd - wall_t * 2.0),
            );
        }
        // Central keep.
        let keep_p = Vec2::new(keep_x, 0.0);
        block(m, pal.wall.0, keep_p, 0.0, keep_h, keep_size);
        if lod == Lod::Full {
            merlons(m, pal.trim, keep_p, keep_size, keep_h);
            // Gatehouse opposite the keep.
            let gate_x = -keep_x.signum() * (cw * 0.5 - 1.5);
            let gate_size = Vec2::new(5.2, 8.2);
            block(
                m,
                pal.trim,
                Vec2::new(gate_x, 0.0),
                0.0,
                wall_h + 3.2,
                gate_size,
            );
        }
        // Corner towers.
        let sides = match lod {
            Lod::Full => 10,
            Lod::Mid => 8,
            Lod::Far => 6,
        };
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let corner = Vec2::new(sx * cw * 0.5, sz * cd * 0.5);
                if round_towers {
                    round(
                        m,
                        pal.wall.0,
                        corner,
                        &[(tw_r, 0.0), (tw_r * 0.94, tw_h)],
                        sides,
                    );
                } else {
                    let s = Vec2::splat(tw_r * 1.75);
                    block(m, pal.wall.0, corner, 0.0, tw_h, s);
                }
            }
        }
    });

    // Roofs on keep and corner towers.
    with_finish(&mut m, pal.roof.1, |m| {
        let keep_p = Vec2::new(keep_x, 0.0);
        if p.masonry == CastleMasonry::Timber || p.seed & 4 != 0 {
            let over = keep_size + Vec2::splat(1.2);
            taper(
                m,
                pal.roof.0,
                keep_p,
                keep_h - 0.1,
                keep_h + 5.0,
                over,
                Vec2::new(over.x * 0.5, 0.6),
            );
        }
        if lod != Lod::Far && round_towers {
            for sx in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let corner = Vec2::new(sx * cw * 0.5, sz * cd * 0.5);
                    round(
                        m,
                        pal.roof.0,
                        corner,
                        &[(tw_r + 0.35, tw_h - 0.1), (0.15, tw_h + 4.8)],
                        if lod == Lod::Full { 10 } else { 6 },
                    );
                }
            }
        }
    });

    if lod == Lod::Full {
        let keep_p = Vec2::new(keep_x, 0.0);
        with_finish(&mut m, Finish::Matte, |m| {
            windows(m, keep_p, keep_size, keep_h * 0.52, keep_h * 0.66, 3, true);
        });
    }
    m
}

fn fortress(p: &CastleFort, pal: Palette, lod: Lod) -> Model {
    let mut m = Model::default();
    let [len, wid] = p.size_m;
    let margin = 4.6_f32;
    let cw = (len - margin * 2.0).max(20.0);
    let cd = (wid - margin * 2.0).max(16.0);
    let wall_h = 7.2 + 1.8 * bit(p.seed, 3);
    let bastion_h = wall_h + 1.2;
    let b_sz = (margin * 1.9).clamp(6.8, 9.0);

    with_finish(&mut m, pal.wall.1, |m| {
        // Thick battered ramparts.
        for side in [-1.0_f32, 1.0] {
            taper(
                m,
                pal.wall.0,
                Vec2::new(0.0, side * (cd * 0.5 - 2.2)),
                0.0,
                wall_h,
                Vec2::new(cw, 4.8),
                Vec2::new(cw - 1.0, 3.6),
            );
            taper(
                m,
                pal.wall.0,
                Vec2::new(side * (cw * 0.5 - 2.2), 0.0),
                0.0,
                wall_h,
                Vec2::new(4.8, cd - 2.0),
                Vec2::new(3.6, cd - 3.0),
            );
        }
        // Corner bastions.
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let corner = Vec2::new(sx * cw * 0.5, sz * cd * 0.5);
                taper(
                    m,
                    pal.trim,
                    corner,
                    0.0,
                    bastion_h,
                    Vec2::splat(b_sz),
                    Vec2::splat(b_sz * 0.84),
                );
            }
        }
        // Low central citadel barracks.
        let hall = Vec2::new((cw * 0.44).max(10.0), (cd * 0.34).max(8.0));
        block(m, pal.trim, Vec2::ZERO, 0.0, wall_h + 2.4, hall);
    });

    with_finish(&mut m, pal.roof.1, |m| {
        let hall = Vec2::new((cw * 0.44).max(10.0), (cd * 0.34).max(8.0));
        taper(
            m,
            pal.roof.0,
            Vec2::ZERO,
            wall_h + 2.3,
            wall_h + 5.2,
            hall + Vec2::splat(0.8),
            Vec2::new(hall.x * 0.65, 0.6),
        );
    });

    if lod == Lod::Full {
        let hall = Vec2::new((cw * 0.44).max(10.0), (cd * 0.34).max(8.0));
        with_finish(&mut m, Finish::Matte, |m| {
            windows(m, Vec2::ZERO, hall, 3.0, 5.0, 4, true);
        });
    }
    m
}

fn palace(p: &CastleFort, pal: Palette, lod: Lod) -> Model {
    let mut m = Model::default();
    let [len, wid] = p.size_m;
    let body_l = (len - 4.0).max(20.0);
    let body_w = (wid - 4.0).max(16.0);
    let wing_d = (body_w * 0.28).clamp(6.5, 11.5);
    let wing_w = (body_l * 0.20).clamp(6.5, 11.0);
    let main_h = 11.5 + 3.5 * bit(p.seed, 4);
    let side_h = main_h - 1.5;

    let main_p = Vec2::new(0.0, -(body_w - wing_d) * 0.5);
    let main_sz = Vec2::new(body_l, wing_d);
    let side_len = (body_w - wing_d + 0.5).max(8.0);
    let side_z = (body_w - side_len) * 0.5;

    with_finish(&mut m, pal.wall.1, |m| {
        block(m, pal.wall.0, main_p, 0.0, main_h, main_sz);
        for sx in [-1.0_f32, 1.0] {
            let sp = Vec2::new(sx * (body_l - wing_w) * 0.5, side_z);
            block(m, pal.wall.0, sp, 0.0, side_h, Vec2::new(wing_w, side_len));
        }
        // Central pavilion.
        let pav = Vec2::new((body_l * 0.26).clamp(8.0, 14.0), wing_d + 1.8);
        block(m, pal.trim, main_p, 0.0, main_h + 2.2, pav);
        // Low forecourt wall along the open side.
        if lod != Lod::Far {
            block(
                m,
                pal.trim,
                Vec2::new(0.0, body_w * 0.5 - 0.6),
                0.0,
                1.6,
                Vec2::new(body_l - wing_w * 2.0, 0.9),
            );
        }
    });

    with_finish(&mut m, pal.roof.1, |m| {
        taper(
            m,
            pal.roof.0,
            main_p,
            main_h - 0.1,
            main_h + 3.6,
            main_sz + Vec2::splat(1.0),
            Vec2::new(main_sz.x * 0.72, 0.8),
        );
        for sx in [-1.0_f32, 1.0] {
            let sp = Vec2::new(sx * (body_l - wing_w) * 0.5, side_z);
            taper(
                m,
                pal.roof.0,
                sp,
                side_h - 0.1,
                side_h + 3.0,
                Vec2::new(wing_w + 0.9, side_len + 0.9),
                Vec2::new(0.8, side_len * 0.7),
            );
        }
        let pav = Vec2::new((body_l * 0.26).clamp(8.0, 14.0), wing_d + 1.8);
        taper(
            m,
            pal.roof.0,
            main_p,
            main_h + 2.1,
            main_h + 5.8,
            pav + Vec2::splat(0.8),
            Vec2::new(pav.x * 0.45, pav.y * 0.45),
        );
    });

    if lod == Lod::Full {
        with_finish(&mut m, Finish::Matte, |m| {
            windows(m, main_p, main_sz, 2.2, 4.4, 7, false);
            windows(m, main_p, main_sz, 6.2, 8.6, 7, false);
        });
    }
    m
}

fn ruin(p: &CastleFort, pal: Palette, lod: Lod) -> Model {
    let mut m = Model::default();
    let [len, wid] = p.size_m;
    let cw = (len - 5.0).max(16.0);
    let cd = (wid - 5.0).max(14.0);
    let wall_t = 2.2;
    let h_lo = 2.4 + 1.6 * bit(p.seed, 1);
    let h_hi = 5.4 + 2.8 * bit(p.seed, 5);
    let tower_h = h_hi + 3.5 + 3.5 * bit(p.seed, 9);

    with_finish(&mut m, pal.wall.1, |m| {
        // Broken perimeter wall segments with open gaps.
        block(
            m,
            pal.wall.0,
            Vec2::new(-cw * 0.16, -(cd - wall_t) * 0.5),
            0.0,
            h_hi,
            Vec2::new(cw * 0.62, wall_t),
        );
        block(
            m,
            pal.wall.0,
            Vec2::new(cw * 0.24, (cd - wall_t) * 0.5),
            0.0,
            h_lo + 1.2,
            Vec2::new(cw * 0.44, wall_t),
        );
        block(
            m,
            pal.wall.0,
            Vec2::new(-(cw - wall_t) * 0.5, -cd * 0.08),
            0.0,
            h_hi * 0.85,
            Vec2::new(wall_t, cd * 0.72),
        );
        block(
            m,
            pal.wall.0,
            Vec2::new((cw - wall_t) * 0.5, cd * 0.18),
            0.0,
            h_lo,
            Vec2::new(wall_t, cd * 0.45),
        );
        // One standing corner tower stub.
        let stub = Vec2::new(-cw * 0.5, -cd * 0.5);
        if p.seed & 1 == 0 {
            round(
                m,
                pal.wall.0,
                stub,
                &[(2.8, 0.0), (2.6, tower_h)],
                if lod == Lod::Far { 6 } else { 8 },
            );
        } else {
            block(m, pal.wall.0, stub, 0.0, tower_h, Vec2::splat(4.9));
        }
        // Inner foundation stub and scattered rubble.
        if lod != Lod::Far {
            block(
                m,
                RUBBLE,
                Vec2::new(-cw * 0.05, 0.0),
                0.0,
                1.4 + 0.9 * bit(p.seed, 12),
                Vec2::new(cw * 0.26, wall_t * 0.9),
            );
            block(
                m,
                RUBBLE,
                Vec2::new(cw * 0.16, -cd * 0.14),
                0.0,
                1.1 + 0.8 * bit(p.seed, 15),
                Vec2::new(3.2, 2.4),
            );
            block(
                m,
                RUBBLE,
                Vec2::new(-cw * 0.22, cd * 0.26),
                0.0,
                1.0,
                Vec2::new(2.8, 2.2),
            );
        }
    });
    m
}

/// Builds a schematic castle, fortress, palace or ruin model at `lod`.
pub fn build(p: &CastleFort, lod: Lod) -> Model {
    let pal = palette(p.masonry);
    match p.style {
        CastleStyle::Castle => castle(p, pal, lod),
        CastleStyle::Fortress => fortress(p, pal, lod),
        CastleStyle::Palace => palace(p, pal, lod),
        CastleStyle::Ruin => ruin(p, pal, lod),
    }
}

#[cfg(test)]
#[path = "generic_tests.rs"]
mod tests;
