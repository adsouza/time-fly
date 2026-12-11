//! The drawn ground (M4 plan Task 5): the CPU twin of the terrain's vertex stage, for collision
//! (Task 11), plant seating (Task 9) and boulder seating. "One ground, two copies" (design
//! §5.1): what the fly hits and what plants and rocks stand on is what is drawn.
//!
//! [`drawn_ground_m`] is LOD `lod`'s triangles, unmorphed: quads of `2^lod` finest cells from
//! the root's minimum corner, each split on its `(i, j)–(i + 1, j + 1)` diagonal as the patch
//! mesh splits it, over the corners' heights. A corner's height ([`vertex_ground_m`]) is what the
//! shader's `cdlod_vertex` gives an unmorphed vertex there: [`blended_height_m`], lowered onto
//! the vertex's river floor where its quad is wider than a texel ([`super::river_floor`]), plus
//! [`detail_relief_m`] at that LOD's quad, on the ecology field's roughness and water fade read
//! like the heights ([`detail_ecology`]). LOD 0 (0.286 m quads, every octave) is the full-detail
//! ground that collision uses.
//!
//! **Against the GPU** (`region_gpu`'s `wesl_drawn_ground_matches_rust`): the shader reads the
//! fields at texel coordinates made from whole cells, which are exact, and these corners read
//! them at the corners' exact f64 positions, so the two agree but for the GPU fusing a multiply
//! into an addition in the bilinear reads and the relief (an ulp or two of the height) and, in
//! the band where the inner field blends into the apron, the blend weight's f32 rounding.
//!
//! **At range.** A coarser LOD draws the relief without the octaves it cannot resolve, and over
//! the bilinear heights its larger triangles sag by at most millimetres (tens of metres over a
//! 293 m texel). So the ground drawn at LOD `L` sits within the dropped octaves' amplitudes of
//! LOD 0's: up to 0.33 m on rough ground by LOD 4 (the 4.58 m and 1.14 m octaves gone), 0.93 m
//! by LOD 6 and the whole relief by LOD 8, each times the remapped water fade (zero within about
//! a texel of drawn water). Something seated on LOD 0
//! may float or sink by that much when seen from far enough away for a coarser LOD to draw it.

use super::cdlod::LodSettings;
use super::detail::{FINEST_QUAD_M, detail_relief_m};
use super::river_floor::river_floor_m;
use super::strata::{strata_offset_m, zone_at};
use super::{blend_weight, blended_height_m, sample_field, terrain_gradient};
use crate::region::grid::{ECOLOGY_ROUGHNESS, ECOLOGY_WATER_FADE};
use crate::region::grid::{Field, RegionGrid};

/// The ecology field's `[roughness, water fade]` (bytes 2 and 3, each `byte / 255`) at local
/// `(x, z)`: each field's read bilinearly and clamped as [`blended_height_m`] reads heights, then
/// blended with the same weight `s` as `hi + (ha − hi) × s`. Mirrored by `blend_ecology` in
/// `terrain_cdlod.wesl`, which the vertex stage reads at the vertex's whole cells.
pub fn detail_ecology(grid: &RegionGrid, x_m: f64, z_m: f64) -> [f32; 2] {
    let s = blend_weight(grid, x_m, z_m);
    let read =
        |f: &Field, k: usize| sample_field(f, x_m, z_m, |i| f32::from(f.ecology()[i][k]) / 255.0);
    [ECOLOGY_ROUGHNESS, ECOLOGY_WATER_FADE].map(|k| {
        let hi = read(&grid.inner, k);
        let ha = read(&grid.apron, k);
        hi + (ha - hi) * s
    })
}

/// The drawn height of an unmorphed vertex of LOD `lod` at `cell` (finest cells from the root's
/// minimum corner, a multiple of `2^lod` on each axis): [`blended_height_m`] at its exact local
/// position, no higher than its [`river_floor_m`], plus [`detail_relief_m`] there with offset 0, the ecology of [`detail_ecology`] and
/// quads `FINEST_QUAD_M × 2^lod` wide, plus the rock layers' offset ([`super::strata`]) in a
/// canyon's zone.
pub fn vertex_ground_m(grid: &RegionGrid, settings: &LodSettings, cell: [u32; 2], lod: u32) -> f32 {
    debug_assert_eq!(
        settings.finest_quad_m(),
        f64::from(FINEST_QUAD_M),
        "the region's lattice"
    );
    let quad = settings.finest_quad_m();
    let root = -settings.extent_m() / 2.0;
    let (x, z) = (
        root + f64::from(cell[0]) * quad,
        root + f64::from(cell[1]) * quad,
    );
    let [roughness, water_fade] = detail_ecology(grid, x, z);
    let lod_quad = FINEST_QUAD_M * (1u32 << lod) as f32;
    let blended = blended_height_m(grid, x, z);
    // Summed as the shader sums them: the relief and the rock layers, then the ground.
    let relief = detail_relief_m(cell, [0.0, 0.0], roughness, water_fade, lod_quad)
        + vertex_strata_m(grid, x, z, blended, cell, water_fade, lod_quad);
    blended.min(river_floor_m(&grid.inner, settings, cell, lod)) + relief
}

/// The rock layers' offset ([`strata_offset_m`]) at a vertex over ground `blended` high, on
/// the terrain's gradient there ([`terrain_gradient`]); zero, with no gradient read, outside
/// every zone.
fn vertex_strata_m(
    grid: &RegionGrid,
    x: f64,
    z: f64,
    blended: f32,
    cell: [u32; 2],
    water_fade: f32,
    lod_quad: f32,
) -> f32 {
    let zones = grid.inner.strata();
    let (xf, zf) = (x as f32, z as f32);
    if zone_at(zones, xf, zf).is_none() {
        return 0.0;
    }
    let gradient = terrain_gradient(grid, x, z);
    strata_offset_m(
        zones,
        xf,
        zf,
        blended,
        gradient,
        cell,
        [0.0, 0.0],
        water_fade,
        lod_quad,
    )
}

/// The ground LOD `lod` draws at local `(x, z)` metres, unmorphed (see the module docs): the
/// triangle of its `2^lod`-cell quad that holds the point, over [`vertex_ground_m`] at the quad's
/// corners. Points outside the root square take its edge quads' planes. LOD 0 is what collision
/// uses.
pub fn drawn_ground_m(
    grid: &RegionGrid,
    settings: &LodSettings,
    x_m: f64,
    z_m: f64,
    lod: u32,
) -> f32 {
    let step = 1u32 << lod;
    let span = settings.finest_quad_m() * f64::from(step);
    let root = -settings.extent_m() / 2.0;
    let last = f64::from((settings.patch_quads << (settings.levels.max(1) - 1)) / step - 1);
    let (u, v) = ((x_m - root) / span, (z_m - root) / span);
    let (i, j) = (u.floor().clamp(0.0, last), v.floor().clamp(0.0, last));
    let (fu, fv) = ((u - i) as f32, (v - j) as f32);
    let (i, j) = (i as u32, j as u32);
    let at =
        |di: u32, dj: u32| vertex_ground_m(grid, settings, [(i + di) * step, (j + dj) * step], lod);
    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
    if fu >= fv {
        a + fu * (b - a) + fv * (d - b)
    } else {
        a + fv * (c - a) + fu * (d - c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::deep_time::YearsBp;
    use crate::geo::{geo_to_render, latlon_to_geo};
    use crate::region::grid::RegionSpec;
    use crate::region::{APRON_SIZE_M, REGION_SIZE_M};
    use crate::terrain::detail::{
        DETAIL_OCTAVE_SHIFTS, DETAIL_ROUGH_M, DETAIL_SEED, cell_octave_noise,
    };

    /// A region of rolling ground (hundreds of metres over a few texels), every texel's
    /// roughness and water fade `[roughness, fade]`.
    fn grid(roughness: u8, fade: u8) -> RegionGrid {
        let field = |res: u32, size_m: f64| {
            let n = (res * res) as usize;
            let elevation = (0..n)
                .map(|k| {
                    let (r, c) = ((k / res as usize) as f32, (k % res as usize) as f32);
                    800.0 + 300.0 * (c * 0.7).sin() * (r * 0.4).cos()
                })
                .collect();
            let mut f = Field::dry(res, size_m, elevation, vec![[6, 0, 0, 0]; n]);
            for e in f.ecology_mut().iter_mut() {
                *e = [0, 0, roughness, fade];
            }
            f
        };
        RegionGrid {
            spec: RegionSpec {
                inner_res: 33,
                apron_res: 17,
                ..RegionSpec::new(geo_to_render(latlon_to_geo(46.5, 8.0)), YearsBp(0.0), 1)
            },
            inner: field(33, REGION_SIZE_M),
            apron: field(17, APRON_SIZE_M),
            boulders: Vec::new(),
        }
    }

    fn local(settings: &LodSettings, cell: [u32; 2]) -> (f64, f64) {
        let root = -settings.extent_m() / 2.0;
        let q = settings.finest_quad_m();
        (root + f64::from(cell[0]) * q, root + f64::from(cell[1]) * q)
    }

    /// At a vertex of its LOD the drawn ground is the blended height plus the relief at that
    /// LOD's quad, exactly; the relief is engaged (it moves the ground by a good part of a metre
    /// on rough, dry ground) and absent where the water fade is zero.
    #[test]
    fn vertices_carry_the_relief_at_their_lod() {
        let s = LodSettings::region();
        let rough = grid(255, 255);
        let wet = grid(255, 0);
        let centre = s.centre_cells();
        let mut biggest = 0.0f32;
        for lod in [0, 3] {
            for k in 0..64u32 {
                let cell = [
                    (centre + k * 37) >> lod << lod,
                    (centre - k * 53 + 7) >> lod << lod,
                ];
                let (x, z) = local(&s, cell);
                let quad = FINEST_QUAD_M * (1u32 << lod) as f32;
                let want = blended_height_m(&rough, x, z)
                    + detail_relief_m(cell, [0.0; 2], 1.0, 1.0, quad);
                assert_eq!(
                    drawn_ground_m(&rough, &s, x, z, lod),
                    want,
                    "LOD {lod} at {cell:?}"
                );
                assert_eq!(vertex_ground_m(&rough, &s, cell, lod), want);
                biggest = biggest.max((want - blended_height_m(&rough, x, z)).abs());
                assert_eq!(
                    drawn_ground_m(&wet, &s, x, z, lod),
                    blended_height_m(&wet, x, z)
                );
            }
        }
        assert!(
            biggest > 0.5,
            "the relief barely moved the ground ({biggest} m)"
        );
        assert_eq!(detail_ecology(&rough, 0.0, 0.0), [1.0, 1.0]);
        assert_eq!(detail_ecology(&wet, 1234.5, -987.0), [1.0, 0.0]);
    }

    /// A 1,000 m plain cut by a meandering gorge one texel wide (33 inner texels 9,375 m apart,
    /// 2^15 cells each): its wet river texels' ground at 200 m, their water at 210 m. The apron
    /// (257 texels, the same spacing) is the plain, so the inner field is unblended within
    /// 112.5 km of the centre. Returns the grid and the river texels `(col, row)`.
    fn gorge() -> (RegionGrid, Vec<(usize, usize)>) {
        let flat = |res: u32, size_m: f64| {
            let n = (res * res) as usize;
            Field::dry(res, size_m, vec![1_000.0; n], vec![[6, 0, 0, 0]; n])
        };
        let mut inner = flat(33, REGION_SIZE_M);
        let mut river = Vec::new();
        let mut last_col: Option<usize> = None;
        for row in 3..30usize {
            let col = (16.0 + 5.0 * (row as f64 * 0.45).sin()).round() as usize;
            let from = last_col.unwrap_or(col);
            for c in from.min(col)..=from.max(col) {
                river.push((c, row));
            }
            last_col = Some(col);
        }
        for &(c, r) in &river {
            let i = r * 33 + c;
            inner.elevation_m_mut()[i] = 200.0;
            inner.water_level_m_mut()[i] = 210.0;
            inner.river_mut()[i] = crate::region::grid::encode_river(5.0, 1.0, 0.0, 0.0);
        }
        let g = RegionGrid {
            spec: RegionSpec {
                inner_res: 33,
                apron_res: 257,
                ..RegionSpec::new(geo_to_render(latlon_to_geo(36.2, -112.1)), YearsBp(0.0), 1)
            },
            inner,
            apron: flat(257, APRON_SIZE_M),
            boulders: Vec::new(),
        };
        (g, river)
    }

    /// The Grand Canyon bug shots (2026-11-28): at LODs whose quads are wider than a texel, the
    /// drawn ground at every wet river texel lies at or under its water, so no quad bridges the
    /// gorge above the river. The fixture creates the hazard: the unlowered corners (the field's
    /// own heights) bridge the gorge at most of those texels. LOD 15 (one-texel quads) needs no
    /// floor and has none.
    #[test]
    fn coarse_quads_never_bridge_a_gorge_over_its_river() {
        let s = LodSettings::region();
        let (g, river) = gorge();
        let texel = g.inner.spacing_m();
        let half = g.inner.size_m / 2.0;
        for lod in [15u32, 16, 17, 18] {
            let step = 1u32 << lod;
            let span = s.finest_quad_m() * f64::from(step);
            let root = -s.extent_m() / 2.0;
            let (mut checked, mut bridged) = (0, 0);
            for &(c, r) in &river {
                let (x, z) = (c as f64 * texel - half, r as f64 * texel - half);
                if blend_weight(&g, x, z) > 0.0 {
                    continue;
                }
                checked += 1;
                let level = g.inner.water_level_m()[r * 33 + c];
                let drawn = drawn_ground_m(&g, &s, x, z, lod);
                assert!(
                    drawn <= level,
                    "LOD {lod}: ground drawn at {drawn} m over the river's {level} m at texel ({c}, {r})"
                );
                // The same quad over the field's own corner heights.
                let (i, j) = (((x - root) / span).floor(), ((z - root) / span).floor());
                let corner = |di: f64, dj: f64| {
                    blended_height_m(&g, root + (i + di) * span, root + (j + dj) * span)
                };
                let highest = [
                    corner(0.0, 0.0),
                    corner(1.0, 0.0),
                    corner(0.0, 1.0),
                    corner(1.0, 1.0),
                ]
                .into_iter()
                .fold(f32::MIN, f32::max);
                if highest > level {
                    bridged += 1;
                }
            }
            assert!(checked > 20, "LOD {lod}: {checked} river texels checked");
            if lod >= 16 {
                assert!(
                    bridged * 2 > checked,
                    "LOD {lod}: the unlowered quads bridge only {bridged} of {checked}"
                );
            }
        }
    }

    /// Away from rivers, and at quads no wider than a texel, a vertex is the blended height plus
    /// its relief, exactly as before; near a river at a coarse LOD it is the river's ground.
    #[test]
    fn floors_lower_only_coarse_vertices_near_rivers() {
        let s = LodSettings::region();
        let (g, _) = gorge();
        let centre = s.centre_cells();
        let (mut lowered, mut kept) = (0, 0);
        for lod in [12u32, 15, 17] {
            for k in 0..40u32 {
                let cell = [
                    (centre - (1 << 19) + k * (1 << 15) * 3 / 2) >> lod << lod,
                    (centre - (1 << 19) + k * 23_456) >> lod << lod,
                ];
                let (x, z) = local(&s, cell);
                if blend_weight(&g, x, z) > 0.0 {
                    continue;
                }
                let plain = blended_height_m(&g, x, z);
                let floor = super::super::river_floor::river_floor_m(&g.inner, &s, cell, lod);
                let got = vertex_ground_m(&g, &s, cell, lod);
                if lod <= 15 || floor == super::super::river_floor::RIVER_FLOOR_NONE {
                    assert_eq!(got, plain, "LOD {lod} at {cell:?}: unchanged");
                    kept += 1;
                } else {
                    assert_eq!(got, plain.min(floor), "LOD {lod} at {cell:?}: on the floor");
                    lowered += usize::from(floor < plain);
                }
            }
        }
        assert!(lowered > 3 && kept > 30, "{lowered} lowered, {kept} kept");
    }

    /// Inside a quad the ground lies on its two triangles, split on the `(i, j)–(i+1, j+1)`
    /// diagonal, at LOD 0 and LOD 3.
    #[test]
    fn between_vertices_the_ground_is_the_drawn_triangles() {
        let s = LodSettings::region();
        let g = grid(200, 255);
        let centre = s.centre_cells();
        for lod in [0u32, 3] {
            let step = 1u32 << lod;
            for k in 0..16u32 {
                let cell = [
                    (centre + 97 * k) >> lod << lod,
                    (centre + 61 * k) >> lod << lod,
                ];
                let h = |di: u32, dj: u32| {
                    vertex_ground_m(&g, &s, [cell[0] + di * step, cell[1] + dj * step], lod)
                };
                let (a, b, c, d) = (h(0, 0), h(1, 0), h(0, 1), h(1, 1));
                let (x, z) = local(&s, cell);
                let span = s.finest_quad_m() * f64::from(step);
                let at =
                    |fu: f64, fv: f64| drawn_ground_m(&g, &s, x + fu * span, z + fv * span, lod);
                let tol = 2e-4;
                assert!((at(0.5, 0.5) - (a + d) / 2.0).abs() < tol, "the diagonal");
                let lower = a + 0.75 * (b - a) + 0.25 * (d - b);
                assert!((at(0.75, 0.25) - lower).abs() < tol, "below the diagonal");
                let upper = a + 0.75 * (c - a) + 0.25 * (d - c);
                assert!((at(0.25, 0.75) - upper).abs() < tol, "above the diagonal");
            }
        }
    }

    /// LOD 4 draws without the 4.58 m and 1.14 m octaves: at its vertices it differs from LOD 0
    /// by exactly those octaves (zero there, since a LOD 4 vertex sits on their lattices, where 2D
    /// gradient noise vanishes), and between them its triangles miss the fine octaves and
    /// straighten the coarse ones, within about the fine octaves' amplitude (the module docs'
    /// tolerance at range).
    #[test]
    fn coarser_lods_leave_out_the_fine_octaves() {
        let s = LodSettings::region();
        let g = grid(255, 255);
        let centre = s.centre_cells();
        for k in 0..200u32 {
            let cell = [(centre + 131 * k) >> 4 << 4, (centre + 17 * k) >> 4 << 4];
            let (x, z) = local(&s, cell);
            let fine: f32 = (2..4)
                .map(|o| {
                    DETAIL_ROUGH_M[o]
                        * cell_octave_noise(
                            cell,
                            [0.0; 2],
                            DETAIL_OCTAVE_SHIFTS[o],
                            DETAIL_SEED + o as u32,
                        )
                })
                .sum();
            let gap = drawn_ground_m(&g, &s, x, z, 0) - drawn_ground_m(&g, &s, x, z, 4);
            assert!(
                (gap - fine).abs() < 1e-3,
                "at a LOD 4 vertex: {gap} vs {fine}"
            );
        }
        let (mut worst, mut sum) = (0.0f32, 0.0f32);
        let n = 4_000u32;
        for k in 0..n {
            let (x, z) = local(&s, [centre + 7 * k, centre + 3 * k]);
            let (x, z) = (x + 0.123 * f64::from(k % 5), z + 0.071 * f64::from(k % 11));
            let gap = (drawn_ground_m(&g, &s, x, z, 0) - drawn_ground_m(&g, &s, x, z, 4)).abs();
            worst = worst.max(gap);
            sum += gap;
        }
        println!(
            "LOD 0 against LOD 4: mean {} m, worst {worst} m",
            sum / n as f32
        );
        assert!(worst > 0.05, "the fine octaves never show ({worst})");
        assert!(worst < 0.45, "LOD 4 strays {worst} m from LOD 0");
    }

    /// A region at the ecology field's real spacing (293 m inner texels) around water, its
    /// ecology from the real post-pass and every texel's roughness then set to full: `lake`
    /// slopes east at 1% with standing water west of x = 50 m; otherwise flat ground with a
    /// 60 m river whose centreline runs at x = 117 m, between texel centres (a sub-texel river:
    /// no texel centre lies in its water), its valley's river texels perched 1 m.
    fn water_grid(lake: bool) -> RegionGrid {
        use crate::region::grid::ECOLOGY_ROUGHNESS;
        use crate::region::grid::encode_river;
        use crate::worldgen::generate::ecology::ecology_pass;
        let res = 161u32;
        let spacing = REGION_SIZE_M / 1024.0;
        let size = spacing * f64::from(res - 1);
        let x_of = |c: u32| -size / 2.0 + f64::from(c) * spacing;
        let n = (res * res) as usize;
        let elevation = (0..n)
            .map(|k| {
                if lake {
                    100.0 + 0.01 * x_of(k as u32 % res) as f32
                } else {
                    100.0
                }
            })
            .collect();
        let mut inner = Field::dry(res, size, elevation, vec![[6, 0, 0, 0]; n]);
        for k in 0..n {
            let x = x_of(k as u32 % res);
            if lake {
                if x < 50.0 {
                    inner.water_level_m_mut()[k] = 100.5;
                }
            } else {
                let (centre, hw) = (117.0, 30.0);
                let offset = x - centre;
                if offset.abs() <= 1.5 * spacing {
                    inner.river_mut()[k] =
                        encode_river((hw - offset.abs()) as f32, 0.5, 0.0, offset as f32);
                    inner.water_level_m_mut()[k] = inner.elevation_m()[k] + 1.0;
                }
            }
        }
        ecology_pass(&mut inner);
        for e in inner.ecology_mut().iter_mut() {
            e[ECOLOGY_ROUGHNESS] = 255;
        }
        // A fine enough apron that the blend toward it starts 13 km out.
        let apron_res = 961u32;
        let apron = Field::dry(
            apron_res,
            APRON_SIZE_M,
            vec![100.0; (apron_res * apron_res) as usize],
            vec![[6, 0, 0, 0]; (apron_res * apron_res) as usize],
        );
        RegionGrid {
            spec: RegionSpec {
                inner_res: res,
                apron_res,
                ..RegionSpec::new(geo_to_render(latlon_to_geo(61.3, 28.3)), YearsBp(0.0), 1)
            },
            inner,
            apron,
            boulders: Vec::new(),
        }
    }

    /// Where the drawn water ends along `z` between `x0` and `x1` (bisection on `wet`).
    fn waterline(x0: f64, x1: f64, wet: impl Fn(f64) -> bool) -> f64 {
        let (mut a, mut b) = (x0, x1);
        assert_ne!(wet(a), wet(b), "no waterline between {a} and {b}");
        for _ in 0..60 {
            let m = 0.5 * (a + b);
            if wet(m) == wet(a) { a = m } else { b = m }
        }
        0.5 * (a + b)
    }

    /// The relief at the corners of the LOD 0 quad holding `(x, z)`: the drawn corners less the
    /// bilinear heights there.
    fn corner_relief(g: &RegionGrid, s: &LodSettings, x: f64, z: f64) -> f32 {
        let q = s.finest_quad_m();
        let root = -s.extent_m() / 2.0;
        let (i, j) = (
            ((x - root) / q).floor() as u32,
            ((z - root) / q).floor() as u32,
        );
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .iter()
            .map(|&(di, dj)| {
                let cell = [i + di, j + dj];
                let (cx, cz) = local(s, cell);
                (vertex_ground_m(g, s, cell, 0) - blended_height_m(g, cx, cz)).abs()
            })
            .fold(0.0, f32::max)
    }

    /// Ruling R5-2: no relief at a lake's drawn shoreline, though the bilinear water-fade byte
    /// there is above zero (so the fade alone would bump the shore); the relief is back at
    /// full strength a couple of texels inland.
    #[test]
    fn no_relief_at_a_drawn_shoreline() {
        let s = LodSettings::region();
        let g = water_grid(true);
        let spacing = REGION_SIZE_M / 1024.0;
        let (mut fade_seen, mut inland) = (0.0f32, 0.0f32);
        for k in 0..80 {
            let z = -2_000.0 + 51.7 * f64::from(k);
            let x = waterline(-spacing, spacing, |x| {
                crate::terrain::blended_water(&g, x, z).thickness_m > 0.0
            });
            assert!((x - 50.0).abs() < 30.0, "the shore at {x}");
            fade_seen = fade_seen.max(detail_ecology(&g, x, z)[1]);
            let r = corner_relief(&g, &s, x, z);
            assert_eq!(r, 0.0, "relief {r} m at the shoreline ({x}, {z})");
            inland = inland.max(corner_relief(&g, &s, x + 3.0 * spacing, z));
        }
        assert!(
            fade_seen > 0.02,
            "the fade byte is already zero at the shore ({fade_seen})"
        );
        assert!(inland > 0.2, "no relief inland either ({inland} m)");
    }

    /// Ruling R5-2: no relief at either bank of a river narrower than a texel, nor in its water,
    /// though its texels' water-fade bytes are above zero.
    #[test]
    fn no_relief_in_or_at_a_sub_texel_river() {
        let s = LodSettings::region();
        let g = water_grid(false);
        let spacing = REGION_SIZE_M / 1024.0;
        let drawn = |x: f64, z: f64| crate::terrain::drawn::drawn_wet(&g, x, z);
        let (mut fade_seen, mut inland) = (0.0f32, 0.0f32);
        for k in 0..80 {
            let z = -2_000.0 + 51.7 * f64::from(k);
            assert!(drawn(117.0, z) && !drawn(0.0, z) && !drawn(250.0, z));
            let west = waterline(0.0, 117.0, |x| drawn(x, z));
            let east = waterline(117.0, 250.0, |x| drawn(x, z));
            assert!((east - west - 60.0).abs() < 5.0, "banks {west}..{east}");
            for x in [west, 117.0, east] {
                fade_seen = fade_seen.max(detail_ecology(&g, x, z)[1]);
                let r = corner_relief(&g, &s, x, z);
                assert_eq!(r, 0.0, "relief {r} m at ({x}, {z})");
            }
            inland = inland.max(corner_relief(&g, &s, 117.0 + 4.0 * spacing, z));
        }
        assert!(
            fade_seen > 0.02,
            "the fade byte is already zero at the river ({fade_seen})"
        );
        assert!(inland > 0.2, "no relief inland either ({inland} m)");
    }
}
