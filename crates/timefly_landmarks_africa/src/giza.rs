//! The Giza pyramids and the Great Sphinx.

use crate::models::{Finish, Lod, Model, cap, jitter, ring};
use crate::parts::face;
use crate::prelude::*;
use timefly_core::landmarks::params::monuments::{
    Casing, KhufuInterior, Pyramid, Sphinx, SphinxSand,
};

/// Dressed Tura limestone, the pyramids' casing.
const CASING: [u8; 3] = [226, 214, 186];
/// The weathered core blocks.
const CORE: [u8; 3] = [184, 162, 126];
/// Aswan granite.
const GRANITE: [u8; 3] = [148, 92, 80];
/// Wind-blown sand, matched to the desert ground it drifts from as drawn in sun (the 2026-12-08
/// renders found [216, 186, 134] read paler than the ground beside it).
const SAND: [u8; 3] = [200, 163, 101];
/// The Sphinx's yellow limestone.
const SPHINX_STONE: [u8; 3] = [158, 134, 100];
/// The Sphinx's head and nemes: the harder, paler upper bed.
const SPHINX_HEAD: [u8; 3] = [190, 172, 136];
/// The paws and the lower body's casing blocks, restored in later stone.
const SPHINX_PAWS: [u8; 3] = [148, 124, 92];

/// A north-face rectangular opening `[z0, z1, y0, y1]` in model space.
pub(crate) type Opening = [f32; 4];

/// A square pyramid (Giza): `base_m`, `height_m` (as it stands at this stage), `casing` one of
/// `smooth`, `stripped` (stepped core), `cap` (casing left near the apex, Khafre) or
/// `granite_base` (Menkaure's granite lower courses); `gash` cuts the north face (Menkaure, 1196).
pub fn pyramid(p: &Pyramid, lod: Lod) -> Option<Model> {
    if let Some(interior) = p.interior {
        return Some(khufu(p, interior, lod));
    }
    let (base, height, casing) = (p.base_m, p.height_m, p.casing);
    let gash = p.gash.is_some();
    let mut m = Model::default();
    let half = base / 2.0;
    if casing == Casing::Steps {
        step_pyramid(&mut m, half, height, p.steps.map_or(4.0, |n| n as f32), lod);
        pyramid_colliders(&mut m, |y| half * (1.0 - y / height), height);
        return Some(m);
    }
    // The faces keep the built slope (Khufu about 51.8°), so a lowered top leaves a platform.
    let slope = match casing {
        Casing::Smooth | Casing::GraniteBase if !gash => half / height,
        _ => half / (height * 1.06),
    };
    let size_at = |y: f32| (half - y * slope).max(0.0);
    let granite_top = if casing == Casing::GraniteBase {
        0.17 * height
    } else {
        0.0
    };
    let cap_from = if casing == Casing::Cap {
        0.78 * height
    } else {
        height
    };
    let stepped = matches!(casing, Casing::Stripped | Casing::Cap) || gash;
    let top = size_at(height);
    if lod == Lod::Far || !stepped {
        // Smooth faces: granite below, then the casing to the apex or the platform.
        if granite_top > 0.0 {
            ring(
                m.part(GRANITE),
                0.0,
                granite_top,
                Vec2::splat(half),
                Vec2::splat(size_at(granite_top)),
            );
        }
        let colour = if stepped { CORE } else { CASING };
        let b = m.part(colour);
        ring(
            b,
            granite_top,
            height,
            Vec2::splat(size_at(granite_top)),
            Vec2::splat(top),
        );
        if top > 0.0 {
            cap(b, height, Vec2::splat(top), true);
        }
    } else {
        // Stepped core: one course a metre close up, five a step at mid range.
        let course = if lod == Lod::Full { 1.0 } else { 5.0 };
        let inset = 1.6;
        let mut y = 0.0;
        let mut i = 0u32;
        while y < cap_from - 1e-3 {
            let next = (y + course).min(cap_from);
            let s = Vec2::splat((size_at(y) - if y < granite_top { 0.0 } else { inset }).max(0.5));
            let s_next = Vec2::splat((size_at(next) - inset).max(0.5));
            let colour = if y < granite_top {
                jitter(GRANITE, i, 6)
            } else {
                jitter(CORE, i, 9)
            };
            let b = m.part(colour);
            ring(b, y, next, s, s);
            if gash && y >= 0.07 * height && next <= 0.57 * height {
                // Al-Aziz Uthman's 1196 cut: a scar down the north (-x) face, dark on each
                // course's riser and tread.
                let b = m.part([124, 102, 74]);
                let (out, back, w) = (s.x + 0.05, s_next.x.min(s.x) + 0.05, base * 0.06);
                let quad = |x0: f32, y0: f32, x1: f32, y1: f32| {
                    [
                        Vec3::new(-x0, y0, -w),
                        Vec3::new(-x0, y0, w),
                        Vec3::new(-x1, y1, w),
                        Vec3::new(-x1, y1, -w),
                    ]
                };
                let lip = next + 0.05;
                face(b, &quad(out, y, out, lip), Vec3::NEG_X);
                face(b, &quad(out, lip, back, lip), Vec3::Y);
            }
            let b = m.part(colour);
            if next < cap_from - 1e-3 || casing != Casing::Cap {
                ring(b, next, next, s, s_next.min(s));
            }
            y = next;
            i += 1;
        }
        if casing == Casing::Cap {
            let b = m.part(CASING);
            ring(
                b,
                cap_from,
                height,
                Vec2::splat(size_at(cap_from) - 0.4),
                Vec2::splat(top),
            );
            if top > 0.0 {
                cap(b, height, Vec2::splat(top), true);
            }
        } else {
            cap(
                m.part(jitter(CORE, i, 9)),
                cap_from,
                Vec2::splat((size_at(cap_from) - inset).max(0.5)),
                true,
            );
        }
    }
    cap(m.part(CORE), 0.0, Vec2::splat(half), false);
    pyramid_colliders(&mut m, size_at, height);
    Some(m)
}

/// The Great Pyramid of Khufu with its enterable interior. The exterior uses textured surface
/// finishes (`Finish::Plaster` / `Finish::Stone`) so `Dusk` only darkens the `Finish::Matte`
/// interior.
fn khufu(p: &Pyramid, interior: KhufuInterior, lod: Lod) -> Model {
    let (base, height, casing) = (p.base_m, p.height_m, p.casing);
    let half = base / 2.0;
    let stepped = casing == Casing::Stripped;
    let slope = if stepped {
        half / (height * 1.06)
    } else {
        half / height
    };
    let size_at = |y: f32| (half - y * slope).max(0.0);
    let inset = if stepped { 1.6 } else { 0.0 };
    let face_at = |y: f32| (size_at(y) - inset).max(0.5);
    let ext_finish = if stepped {
        Finish::Stone
    } else {
        Finish::Plaster
    };
    let top = size_at(height);
    let mut m = Model::default();
    m.set_finish(ext_finish);

    if lod == Lod::Far {
        let b = m.part(if stepped { CORE } else { CASING });
        ring(b, 0.0, height, Vec2::splat(half), Vec2::splat(top));
        if top > 0.0 {
            cap(b, height, Vec2::splat(top), true);
        }
        cap(b, 0.0, Vec2::splat(half), false);
        pyramid_colliders(&mut m, size_at, height);
        return m;
    }

    let openings = crate::giza_interior::openings(interior);
    if !stepped {
        let b = m.part(CASING);
        if lod == Lod::Full {
            ring_open_north(
                b,
                0.0,
                height,
                Vec2::splat(half),
                Vec2::splat(top),
                &openings,
            );
        } else {
            ring(b, 0.0, height, Vec2::splat(half), Vec2::splat(top));
        }
        if top > 0.0 {
            cap(b, height, Vec2::splat(top), true);
        }
    } else {
        let course = if lod == Lod::Full { 1.0 } else { 5.0 };
        let open_ref = if lod == Lod::Full { &openings[..] } else { &[] };
        let mut y = 0.0;
        let mut i = 0u32;
        while y < height - 1e-3 {
            let next = (y + course).min(height);
            let s = Vec2::splat((size_at(y) - inset).max(0.5));
            let s_next = Vec2::splat((size_at(next) - inset).max(0.5));
            let colour = jitter(CORE, i, 9);
            let b = m.part(colour);
            ring_open_north(b, y, next, s, s, open_ref);
            ring_open_north(b, next, next, s, s_next.min(s), open_ref);
            y = next;
            i += 1;
        }
        cap(
            m.part(jitter(CORE, i, 9)),
            height,
            Vec2::splat((size_at(height) - inset).max(0.5)),
            true,
        );
    }
    if lod == Lod::Mid {
        cap(m.part(CORE), 0.0, Vec2::splat(half), false);
        // Dark portal markers on the north (+x) face so entrances read from mid distance.
        let b = m.finished_part(Finish::Matte, [28, 22, 18]);
        for &[z0, z1, y0, y1] in &openings {
            let x0 = face_at(y0) + 0.08;
            let x1 = face_at(y1) + 0.08;
            let pts = [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x1, y1, z0),
            ];
            face(b, &pts, Vec3::X);
        }
        pyramid_colliders(&mut m, size_at, height);
        return m;
    }

    khufu_shell_colliders(&mut m, &face_at, height, &openings);
    m.set_finish(Finish::Matte);
    crate::giza_interior::build(&mut m, p, interior, ext_finish, &size_at);
    m
}

/// Draws a square pyramid ring from `(y0, s0)` to `(y1, s1)` with the `+x` (north) face cut out
/// around any overlapping rectangles `[z0, z1, oy0, oy1]` in `openings`.
fn ring_open_north(
    b: &mut crate::geometry::Builder,
    y0: f32,
    y1: f32,
    s0: Vec2,
    s1: Vec2,
    openings: &[Opening],
) {
    let corners = |y: f32, s: Vec2| {
        [
            Vec3::new(-s.x, y, -s.y),
            Vec3::new(s.x, y, -s.y),
            Vec3::new(s.x, y, s.y),
            Vec3::new(-s.x, y, s.y),
        ]
    };
    let (lo, hi) = (corners(y0, s0), corners(y1, s1));
    // Faces other than +x (k == 1 is the edge from (s.x, -s.y) to (s.x, s.y)).
    for k in [0usize, 2, 3] {
        let j = (k + 1) % 4;
        b.add(&[lo[k], lo[j], hi[j], hi[k]], &[[0, 2, 1], [0, 3, 2]]);
    }

    // Horizontal tread (y0 == y1): split in z only where an opening spans across y0.
    let flat = (y1 - y0).abs() < 1e-4;
    let active: Vec<Opening> = openings
        .iter()
        .copied()
        .filter(|&[_, _, oy0, oy1]| {
            if flat {
                oy0 < y0 - 1e-3 && y0 < oy1 - 1e-3
            } else {
                oy1 > y0 + 1e-3 && oy0 < y1 - 1e-3
            }
        })
        .collect();
    if active.is_empty() {
        b.add(&[lo[1], lo[2], hi[2], hi[1]], &[[0, 2, 1], [0, 3, 2]]);
        return;
    }

    let z_min = -s0.y.max(s1.y);
    let z_max = s0.y.max(s1.y);
    let (ys, zs) = north_cut_grid(y0, y1, z_min, z_max, flat, &active);

    let x_at = |t: f32| s0.x + (s1.x - s0.x) * t;
    let z_half_at = |t: f32| s0.y + (s1.y - s0.y) * t;
    let y_spans: Vec<(f32, f32, f32, f32)> = if flat {
        vec![(y0, y1, 0.0, 1.0)]
    } else {
        ys.windows(2)
            .map(|w| (w[0], w[1], (w[0] - y0) / (y1 - y0), (w[1] - y0) / (y1 - y0)))
            .collect()
    };
    for (ya, yb, ta, tb) in y_spans {
        let (xa, xb) = (x_at(ta), x_at(tb));
        let (ha, hb) = (z_half_at(ta), z_half_at(tb));
        let ym = 0.5 * (ya + yb);
        for zw in zs.windows(2) {
            let (za, zb) = (zw[0], zw[1]);
            if cell_in_opening(ym, 0.5 * (za + zb), flat, &active) {
                continue;
            }
            let (za0, zb0) = (za.clamp(-ha, ha), zb.clamp(-ha, ha));
            let (za1, zb1) = (za.clamp(-hb, hb), zb.clamp(-hb, hb));
            if (zb0 - za0).abs() < 1e-4 && (zb1 - za1).abs() < 1e-4 {
                continue;
            }
            let p0 = Vec3::new(xa, ya, za0);
            let p1 = Vec3::new(xa, ya, zb0);
            let p2 = Vec3::new(xb, yb, zb1);
            let p3 = Vec3::new(xb, yb, za1);
            let out = if flat { Vec3::Y } else { Vec3::X };
            face(b, &[p0, p1, p2, p3], out);
        }
    }
}

/// Sorted, deduplicated `(ys, zs)` grid lines splitting the north face around `active` openings.
fn north_cut_grid(
    y0: f32,
    y1: f32,
    z_min: f32,
    z_max: f32,
    flat: bool,
    active: &[Opening],
) -> (Vec<f32>, Vec<f32>) {
    let mut ys = vec![y0, y1];
    let mut zs = vec![z_min, z_max];
    for &[oz0, oz1, oy0, oy1] in active {
        if !flat {
            if oy0 > y0 + 1e-3 && oy0 < y1 - 1e-3 {
                ys.push(oy0);
            }
            if oy1 > y0 + 1e-3 && oy1 < y1 - 1e-3 {
                ys.push(oy1);
            }
        }
        if oz0 > z_min + 1e-3 && oz0 < z_max - 1e-3 {
            zs.push(oz0);
        }
        if oz1 > z_min + 1e-3 && oz1 < z_max - 1e-3 {
            zs.push(oz1);
        }
    }
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    zs.sort_by(f32::total_cmp);
    zs.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    (ys, zs)
}

/// Whether the grid cell midpoint `(ym, zm)` lies inside any opening in `active`.
fn cell_in_opening(ym: f32, zm: f32, flat: bool, active: &[Opening]) -> bool {
    active.iter().any(|&[oz0, oz1, oy0, oy1]| {
        zm > oz0
            && zm < oz1
            && if flat {
                ym > oy0 && ym < oy1 - 1e-3
            } else {
                ym > oy0 && ym < oy1
            }
    })
}

/// Hollow perimeter shell colliders below `y = 74 m` (split around north-face openings) and
/// solid horizontal slabs from `y = 74 m` to the top.
fn khufu_shell_colliders(
    m: &mut Model,
    face_at: &impl Fn(f32) -> f32,
    height: f32,
    openings: &[Opening],
) {
    let mut bands = vec![
        0.0, 7.25, 9.65, 17.0, 19.4, 23.6, 30.0, 38.0, 50.0, 62.0, 74.0, 86.0, 98.0, 110.0, 122.0,
        132.0, height,
    ];
    bands.retain(|&y| y <= height + 1e-3);
    if bands
        .last()
        .is_none_or(|&last| (last - height).abs() > 1e-2)
    {
        bands.push(height);
    }
    for w in bands.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let (ym, h) = (0.5 * (y0 + y1), y1 - y0);
        if h < 1e-3 {
            continue;
        }
        let outer = face_at(ym);
        if y0 >= 74.0 - 1e-3 {
            m.collide(
                Vec3::new(0.0, ym, 0.0),
                Vec3::new(2.0 * outer, h, 2.0 * outer),
            );
            continue;
        }
        let wall_t = if y0 >= 19.4 - 1e-3 && y1 <= 23.6 + 1e-3 {
            1.5
        } else {
            4.0
        };
        let inner = (outer - wall_t).max(0.0);
        let thick = outer - inner;
        let x_mid = 0.5 * (inner + outer);
        // South (-x), west (-z), east (+z) full walls.
        m.collide(Vec3::new(-x_mid, ym, 0.0), Vec3::new(thick, h, 2.0 * outer));
        m.collide(Vec3::new(0.0, ym, -x_mid), Vec3::new(2.0 * inner, h, thick));
        m.collide(Vec3::new(0.0, ym, x_mid), Vec3::new(2.0 * inner, h, thick));

        // North (+x) wall split around any opening spanning this band.
        let mut gaps: Vec<[f32; 2]> = openings
            .iter()
            .filter(|&&[_, _, oy0, oy1]| oy1 > y0 + 1e-3 && oy0 < y1 - 1e-3)
            .map(|&[z0, z1, _, _]| [z0.max(-outer), z1.min(outer)])
            .filter(|g| g[1] > g[0])
            .collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut at = -outer;
        for [z0, z1] in gaps {
            if z0 - at > 0.05 {
                m.collide(
                    Vec3::new(x_mid, ym, 0.5 * (at + z0)),
                    Vec3::new(thick, h, z0 - at),
                );
            }
            at = z1;
        }
        if outer - at > 0.05 {
            m.collide(
                Vec3::new(x_mid, ym, 0.5 * (at + outer)),
                Vec3::new(thick, h, outer - at),
            );
        }
    }
}

/// A step pyramid of `steps` platforms (Giza's G3-b and G3-c), each a vertical tier whose outer
/// edge follows the line from the base to the apex; smooth faces in the far tier.
fn step_pyramid(m: &mut Model, half: f32, height: f32, steps: f32, lod: Lod) {
    let n = steps.round().max(1.0) as u32;
    let b = m.part(CORE);
    if lod == Lod::Far {
        ring(b, 0.0, height, Vec2::splat(half), Vec2::ZERO);
        cap(b, 0.0, Vec2::splat(half), false);
        return;
    }
    let rise = height / n as f32;
    for k in 0..n {
        let (y0, y1) = (k as f32 * rise, (k + 1) as f32 * rise);
        // Tier k stands at the slope line's width halfway up it.
        let s = Vec2::splat(half * (1.0 - (k as f32 + 0.5) / n as f32));
        let above = Vec2::splat(half * (1.0 - (k as f32 + 1.5) / n as f32)).max(Vec2::ZERO);
        ring(b, y0, y1, s, s);
        if k + 1 < n {
            ring(b, y1, y1, s, above);
        } else {
            cap(b, y1, s, true);
        }
    }
    // The ground course out to the full base, and the underside.
    ring(
        b,
        0.0,
        0.0,
        Vec2::splat(half),
        Vec2::splat(half * (1.0 - 0.5 / n as f32)),
    );
    cap(b, 0.0, Vec2::splat(half), false);
}

/// Colliders for a pyramid whose half-size at height `y` is `half_at(y)`: horizontal slices, so
/// the fly climbs the faces step by step.
fn pyramid_colliders(m: &mut Model, half_at: impl Fn(f32) -> f32, height: f32) {
    let slices = 16;
    for k in 0..slices {
        let (y0, y1) = (
            height * k as f32 / slices as f32,
            height * (k + 1) as f32 / slices as f32,
        );
        let s = 2.0 * half_at(0.5 * (y0 + y1));
        m.collide(
            Vec3::new(0.0, 0.5 * (y0 + y1), 0.0),
            Vec3::new(s, y1 - y0, s),
        );
    }
}

/// The Great Sphinx, generated in code (plan B4; no openly licensed scan is used yet): a
/// crouching lion `length_m` long (head towards `+x`), `height_m` to the top of the head,
/// `width_m` across the haunches; `sand` one of `clear`, `front` (paws dug out), `shoulders`;
/// `nose` whether it still has one; `roman_stair` the stair before the paws.
pub fn sphinx(p: &Sphinx, lod: Lod) -> Option<Model> {
    let (length, height, width) = (p.length_m, p.height_m, p.width_m);
    let mut m = Model::default();
    let x0 = -length / 2.0;
    let at = |t: f32| x0 + t * length;
    let w = 0.5 * width;
    // The lion's body, rump to chest: elliptical sections sunk a third below the ground, so the
    // flanks stand near vertical where they meet it. The rounded haunch at the rear, a waist
    // drawn in behind the ribs, and the deeper chest and shoulders under the head give the
    // lion's line from the side. `[t along, top / height, half-width / w]`.
    let body: [[f32; 3]; 11] = [
        [0.0, 0.16, 0.36],
        [0.015, 0.34, 0.74],
        [0.045, 0.47, 0.92],
        [0.11, 0.54, 1.0],
        [0.2, 0.5, 0.94],
        [0.33, 0.43, 0.74],
        [0.46, 0.45, 0.76],
        [0.58, 0.55, 0.9],
        [0.68, 0.63, 0.98],
        [0.76, 0.6, 0.88],
        [0.8, 0.46, 0.7],
    ];
    let sections: Vec<[f32; 4]> = body
        .iter()
        .map(|&[t, top, half]| {
            let top = top * height;
            [at(t), 0.35 * top, 0.65 * top, half * w]
        })
        .collect();
    let sections = if lod == Lod::Far {
        vec![
            sections[0],
            sections[3],
            sections[5],
            sections[8],
            sections[10],
        ]
    } else {
        sections
    };
    crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, 0.0);
    if lod != Lod::Far {
        // The hind legs folded along the lower flanks: the thigh swelling out of the haunch, and
        // the shin and paw lying forward along the ground beside the waist, so the haunch reads
        // from the side. `[t along, centre / height, vertical radius / height, half-thickness / w]`.
        let thigh = [
            [0.02, 0.16, 0.08, 0.08],
            [0.07, 0.2, 0.24, 0.17],
            [0.15, 0.19, 0.26, 0.19],
            [0.23, 0.12, 0.15, 0.14],
            [0.3, 0.05, 0.06, 0.08],
        ];
        let shin = [
            [0.2, 0.04, 0.05, 0.09],
            [0.3, 0.045, 0.06, 0.1],
            [0.4, 0.035, 0.05, 0.09],
            [0.44, 0.02, 0.02, 0.05],
        ];
        for side in [-1.0, 1.0] {
            for (limb, z) in [(&thigh[..], 0.97), (&shin[..], 0.86)] {
                let sections: Vec<[f32; 4]> = limb
                    .iter()
                    .map(|&[t, y, r, half]| [at(t), y * height, r * height, half * w])
                    .collect();
                crate::geometry::profile(m.smooth_part(SPHINX_STONE), &sections, side * z * w);
            }
        }
    }
    // The head under the nemes, and the neck below it: the harder, paler bed (Member III).
    let head_x = at(0.76);
    {
        let b = m.part(SPHINX_HEAD);
        // The neck, and the nemes flaring out over the shoulders behind the head.
        b.cuboid(
            Vec3::new(head_x, 0.62 * height, 0.0),
            Vec3::new(0.08 * length, 0.24 * height, 0.28 * width),
            Quat::IDENTITY,
        );
        crate::geometry::profile(
            b,
            &[
                [
                    head_x - 0.06 * length,
                    0.66 * height,
                    0.06 * height,
                    0.24 * width,
                ],
                [
                    head_x - 0.035 * length,
                    0.78 * height,
                    0.16 * height,
                    0.24 * width,
                ],
                [
                    head_x + 0.01 * length,
                    0.83 * height,
                    0.17 * height,
                    0.22 * width,
                ],
                [
                    head_x + 0.045 * length,
                    0.81 * height,
                    0.15 * height,
                    0.17 * width,
                ],
            ],
            0.0,
        );
    }
    if lod != Lod::Far {
        // Forelegs and paws, stretched forward (refaced in later stone, a shade darker).
        let b = m.part(SPHINX_PAWS);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(at(0.9), 0.1 * height, side * 0.24 * width),
                Vec3::new(0.24 * length, 0.2 * height, 0.2 * width),
                Quat::IDENTITY,
            );
        }
        // The nemes' lappets either side of the face.
        let b = m.part(SPHINX_HEAD);
        for side in [-1.0, 1.0] {
            b.cuboid(
                Vec3::new(head_x + 0.035 * length, 0.66 * height, side * 0.19 * width),
                Vec3::new(0.03 * length, 0.26 * height, 0.06 * width),
                Quat::IDENTITY,
            );
        }
        // The face, and the nose where it survives.
        let face_x = head_x + 0.055 * length;
        b.cuboid(
            Vec3::new(face_x, 0.78 * height, 0.0),
            Vec3::new(0.012 * length, 0.2 * height, 0.2 * width),
            Quat::IDENTITY,
        );
        if p.nose {
            b.cuboid(
                Vec3::new(face_x + 0.012 * length, 0.76 * height, 0.0),
                Vec3::new(0.015 * length, 0.06 * height, 0.05 * width),
                Quat::IDENTITY,
            );
        }
        if p.roman_stair {
            let s = m.part([186, 160, 120]);
            for k in 0..6 {
                s.cuboid(
                    Vec3::new(
                        length / 2.0 + 6.0 + k as f32 * 1.5,
                        0.25 + k as f32 * 0.5,
                        0.0,
                    ),
                    Vec3::new(1.5, 0.5 + k as f32 * 1.0, 12.0),
                    Quat::IDENTITY,
                );
            }
        }
    }
    let body_h = 0.5 * height;
    // Sand banked against it: to the shoulders over the whole body, or the rear only once the
    // front was dug out.
    match p.sand {
        SphinxSand::Shoulders => sand(&mut m, x0 - 8.0, length / 2.0 + 8.0, 0.75 * height, width),
        SphinxSand::Front => sand(&mut m, x0 - 8.0, x0 + 0.62 * length, 0.75 * height, width),
        SphinxSand::Clear => {}
    }
    m.collide(
        Vec3::new(x0 + 0.4 * length, 0.4 * body_h, 0.0),
        Vec3::new(0.8 * length, 0.8 * body_h, width),
    );
    m.collide(
        Vec3::new(x0 + 0.74 * length, 0.5 * (body_h + height), 0.0),
        Vec3::new(0.14 * length, height - body_h, 0.45 * width),
    );
    m.collide(
        Vec3::new(x0 + 0.9 * length, 0.12 * height, 0.0),
        Vec3::new(0.24 * length, 0.24 * height, 0.7 * width),
    );
    Some(m)
}

/// A drift of sand from `x0` to `x1`, `depth` deep at the body, sloping out on every side.
fn sand(m: &mut Model, x0: f32, x1: f32, depth: f32, width: f32) {
    // A rounded drift: elliptical sections sunk well below the ground, so the top is a low dome
    // and the flanks run out into the desert; the ends taper over `spread`.
    let spread = 1.6 * depth;
    let half = 0.5 * width + 6.0 + spread;
    let (sink, radius) = (0.9 * depth, 1.9 * depth);
    let section = |x: f32, share: f32| [x, -sink * share, radius * share, half * share.sqrt()];
    let sections = [
        section(x0 - spread, 0.2),
        section(x0, 0.85),
        section(x0 + 0.25 * (x1 - x0), 1.0),
        section(x1 - 0.25 * (x1 - x0), 1.0),
        section(x1, 0.85),
        section(x1 + spread, 0.2),
    ];
    crate::geometry::profile(m.smooth_part(SAND), &sections, 0.0);
    let mid = Vec3::new(0.5 * (x0 + x1), 0.0, 0.0);
    m.collide(
        mid + Vec3::Y * depth / 2.0,
        Vec3::new(x1 - x0, depth, width + 12.0),
    );
}
