//! The drawn ground (M4 plan Task 5): the CPU twin of the terrain's vertex stage, for collision
//! (Task 11), plant seating (Task 9) and boulder seating. "One ground, two copies" (design
//! §5.1): what the fly hits and what plants and rocks stand on is what is drawn.
//!
//! [`drawn_ground_m`] is LOD `lod`'s triangles, unmorphed: quads of `2^lod` finest cells from
//! the root's minimum corner, each split on its `(i, j)–(i + 1, j + 1)` diagonal as the patch
//! mesh splits it, over the corners' heights. A corner's height ([`vertex_ground_m`]) is what the
//! shader's `cdlod_vertex` gives an unmorphed vertex there: [`blended_height_m`] plus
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
//! by LOD 6 and the whole relief by LOD 8, each times the water fade. Something seated on LOD 0
//! may float or sink by that much when seen from far enough away for a coarser LOD to draw it.

use super::cdlod::LodSettings;
use super::detail::{FINEST_QUAD_M, detail_relief_m};
use super::{blend_weight, blended_height_m, sample_field};
use crate::worldgen::generate::ecology::{ECOLOGY_ROUGHNESS, ECOLOGY_WATER_FADE};
use crate::worldgen::generate::{Field, RegionGrid};

/// The ecology field's `[roughness, water fade]` (bytes 2 and 3, each `byte / 255`) at local
/// `(x, z)`: each field's read bilinearly and clamped as [`blended_height_m`] reads heights, then
/// blended with the same weight `s` as `hi + (ha − hi) × s`. Mirrored by `blend_ecology` in
/// `terrain_cdlod.wesl`, which the vertex stage reads at the vertex's whole cells.
pub fn detail_ecology(grid: &RegionGrid, x_m: f64, z_m: f64) -> [f32; 2] {
    let s = blend_weight(grid, x_m, z_m);
    let read =
        |f: &Field, k: usize| sample_field(f, x_m, z_m, |i| f32::from(f.ecology[i][k]) / 255.0);
    [ECOLOGY_ROUGHNESS, ECOLOGY_WATER_FADE].map(|k| {
        let hi = read(&grid.inner, k);
        let ha = read(&grid.apron, k);
        hi + (ha - hi) * s
    })
}

/// The drawn height of an unmorphed vertex of LOD `lod` at `cell` (finest cells from the root's
/// minimum corner, a multiple of `2^lod` on each axis): [`blended_height_m`] at its exact local
/// position plus [`detail_relief_m`] there with offset 0, the ecology of [`detail_ecology`] and
/// quads `FINEST_QUAD_M × 2^lod` wide.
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
    blended_height_m(grid, x, z)
        + detail_relief_m(cell, [0.0, 0.0], roughness, water_fade, lod_quad)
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
    use crate::terrain::detail::{
        DETAIL_OCTAVE_SHIFTS, DETAIL_ROUGH_M, DETAIL_SEED, cell_octave_noise,
    };
    use crate::worldgen::generate::RegionSpec;
    use crate::worldgen::{APRON_SIZE_M, REGION_SIZE_M};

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
            for e in f.ecology.iter_mut() {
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
    /// by exactly those octaves (the relief is a slice of 3D noise at `z = 0.37`, so they do not
    /// vanish on their own lattices), and between them its triangles also straighten the coarse
    /// ones, within about the fine octaves' amplitude (the module docs' tolerance at range).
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
}
