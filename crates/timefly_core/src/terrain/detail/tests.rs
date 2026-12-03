use super::*;

/// SplitMix64: a small deterministic generator.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// A cell anywhere in the region's root square (2^23 cells a side).
    fn cell(&mut self) -> [u32; 2] {
        [
            (self.next() % (1 << 23)) as u32,
            (self.next() % (1 << 23)) as u32,
        ]
    }
}

/// LOD `lod`'s quad (m).
fn lod_quad(lod: u32) -> f32 {
    FINEST_QUAD_M * (1u32 << lod) as f32
}

#[test]
fn the_finest_quad_is_the_regions() {
    let s = crate::terrain::LodSettings::region();
    assert_eq!(FINEST_QUAD_M, s.finest_quad_m() as f32);
    assert_eq!(f64::from(FINEST_QUAD_M), s.finest_quad_m());
    let sum: f32 = DETAIL_ROUGH_M.iter().sum();
    assert!((sum - DETAIL_MAX_AMPLITUDE_M).abs() < 1e-6, "{sum}");
}

/// Ruling R5-2: the water fade below one half (within about a texel of drawn water) draws no
/// relief; from there it ramps to full at 1.
#[test]
fn half_a_fade_or_less_draws_no_relief() {
    let mut rng = Rng(9);
    let mut moved = 0;
    for _ in 0..2_000 {
        let (cell, offset) = (rng.cell(), [rng.unit(), rng.unit()]);
        let fade = rng.unit();
        let d = detail_relief_m(cell, offset, 1.0, fade, lod_quad(0));
        if fade <= 0.5 {
            assert_eq!(d, 0.0, "fade {fade}");
        } else {
            moved += usize::from(d.abs() > 1e-3);
        }
    }
    assert!(
        moved > 800,
        "the relief stays flat above half a fade ({moved})"
    );
    let full = detail_relief_m([1234, 5678], [0.3, 0.6], 1.0, 1.0, lod_quad(0));
    let three_quarters = detail_relief_m([1234, 5678], [0.3, 0.6], 1.0, 0.75, lod_quad(0));
    assert!(
        (three_quarters - 0.5 * full).abs() < 1e-6,
        "{three_quarters} vs {full}"
    );
}

#[test]
fn detail_is_zero_in_water() {
    let mut rng = Rng(1);
    for _ in 0..2_000 {
        let lod = (rng.next() % 6) as u32;
        let d = detail_relief_m(
            rng.cell(),
            [rng.unit() - 0.5, rng.unit() - 0.5],
            rng.unit(),
            0.0,
            lod_quad(lod),
        );
        assert_eq!(d, 0.0);
    }
}

/// Over 10,000 random cells at LOD 0 the relief stays within the amplitudes' sum: 2.43 m when
/// rough, 1.23 m when soft (the brief's "range": the patch bounds grow by 2.43 m each side).
/// Its spread follows the roughness, and the samples come near the bound, so the bound is not
/// met by a flat field.
#[test]
fn detail_amplitude_follows_roughness() {
    let sample = |roughness: f32| -> Vec<f32> {
        let mut rng = Rng(7);
        (0..10_000)
            .map(|_| {
                detail_relief_m(
                    rng.cell(),
                    [rng.unit(), rng.unit()],
                    roughness,
                    1.0,
                    lod_quad(0),
                )
            })
            .collect()
    };
    let stats = |v: &[f32]| {
        let n = v.len() as f32;
        let mean = v.iter().sum::<f32>() / n;
        let sd = (v.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / n).sqrt();
        let peak = v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        (mean, sd, peak)
    };
    let (rough_mean, rough_sd, rough_peak) = stats(&sample(1.0));
    let (soft_mean, soft_sd, soft_peak) = stats(&sample(0.0));
    let soft_sum: f32 = DETAIL_SOFT_M.iter().sum();
    assert!((soft_sum - 1.23).abs() < 1e-6);
    assert!(rough_peak <= 2.43, "rough peak {rough_peak}");
    assert!(soft_peak <= 1.23, "soft peak {soft_peak}");
    // The noise peaks near ±0.84 of its amplitude; four octaves rarely align, but 10,000 samples
    // reach well past half the bound.
    assert!(rough_peak > 1.0, "rough relief barely moves: {rough_peak}");
    assert!(soft_peak > 0.5, "soft relief barely moves: {soft_peak}");
    // The spread scales with the amplitudes (the coarse octave dominates: 1.5 against 0.8).
    let ratio = rough_sd / soft_sd;
    assert!((1.6..2.2).contains(&ratio), "sd {rough_sd} vs {soft_sd}");
    assert!(rough_mean.abs() < 0.1 && soft_mean.abs() < 0.05);
    println!("rough: sd {rough_sd}, peak {rough_peak}; soft: sd {soft_sd}, peak {soft_peak}");
}

/// At LOD 4 (4.578 m quads) the 4.58 m and 1.14 m octaves have no weight and the coarse two
/// full weight, so the relief is exactly the coarse octaves' sum; at LOD 0 every octave counts.
#[test]
fn coarse_lods_fade_the_fine_octaves() {
    let q4 = lod_quad(4);
    assert_eq!(q4, 4.577_636_7);
    assert_eq!(
        [0, 1, 2, 3].map(|k| octave_weight(k, q4)),
        [1.0, 1.0, 0.0, 0.0]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|k| octave_weight(k, lod_quad(0))),
        [1.0; 4]
    );
    // Each octave is gone at the LOD whose quad is half its cell, and fades over the LOD before.
    for (k, &shift) in DETAIL_OCTAVE_SHIFTS.iter().enumerate() {
        assert_eq!(octave_weight(k, lod_quad(shift - 2)), 1.0, "octave {k}");
        assert_eq!(octave_weight(k, lod_quad(shift - 1)), 0.0, "octave {k}");
        let mid = octave_weight(k, lod_quad(shift - 2) * 1.5);
        assert!(mid > 0.0 && mid < 1.0, "octave {k}: {mid}");
    }
    let mut rng = Rng(3);
    let mut moved = 0;
    for _ in 0..500 {
        let (cell, offset) = (rng.cell(), [rng.unit(), rng.unit()]);
        // Fades above one half, where the relief is drawn.
        let (r, f) = (rng.unit(), 0.5 + 0.5 * rng.unit());
        let coarse: f32 = (0..2)
            .map(|k| {
                let soft = DETAIL_SOFT_M[k];
                (soft + (DETAIL_ROUGH_M[k] - soft) * r)
                    * smoothstep_f32(DETAIL_FADE_EDGE[0], DETAIL_FADE_EDGE[1], f)
                    * cell_octave_noise(
                        cell,
                        offset,
                        DETAIL_OCTAVE_SHIFTS[k],
                        DETAIL_SEED + k as u32,
                    )
            })
            .fold(0.0, |a, b| a + b);
        assert_eq!(detail_relief_m(cell, offset, r, f, q4), coarse);
        if (detail_relief_m(cell, offset, r, f, lod_quad(0)) - coarse).abs() > 1e-3 {
            moved += 1;
        }
    }
    assert!(
        moved > 400,
        "the fine octaves add nothing at LOD 0 ({moved})"
    );
}

/// The relief is continuous across every octave's cell boundaries, approached from both sides
/// by whole cells plus an offset (as a fragment and a morphed vertex reach them), and along
/// lines crossing many boundaries in small steps.
#[test]
fn detail_is_continuous_across_octave_cells() {
    let mut rng = Rng(11);
    for &shift in &DETAIL_OCTAVE_SHIFTS {
        for _ in 0..200 {
            let base = rng.cell().map(|c| (c >> shift << shift).max(1 << shift));
            let along = rng.unit();
            let (r, f) = (rng.unit(), 1.0);
            // A boundary in x: the last cell before it at offset 1, the first after it at 0.
            let before = detail_relief_m([base[0] - 1, base[1]], [1.0, along], r, f, lod_quad(0));
            let after = detail_relief_m(base, [0.0, along], r, f, lod_quad(0));
            assert!(
                (before - after).abs() < 2e-6,
                "x at {base:?}: {before} vs {after}"
            );
            // And in z, reached from the far side by a negative offset (a morph's slide).
            let before = detail_relief_m(base, [along, 0.0], r, f, lod_quad(0));
            let after = detail_relief_m([base[0], base[1] + 1], [along, -1.0], r, f, lod_quad(0));
            assert!(
                (before - after).abs() < 2e-6,
                "z at {base:?}: {before} vs {after}"
            );
        }
    }
    // Lines of 1/64-cell steps across 300 cells: no jump bigger than the steepest slope allows.
    let step = 1.0 / 64.0;
    let mut worst = 0.0f32;
    for _ in 0..20 {
        let start = rng.cell();
        let mut last = detail_relief_m(start, [0.0, 0.3], 1.0, 1.0, lod_quad(0));
        for i in 1..(300 * 64) {
            let t = i as f32 * step;
            let whole = t.floor();
            let cell = [start[0] + whole as u32, start[1]];
            let d = detail_relief_m(cell, [t - whole, 0.3], 1.0, 1.0, lod_quad(0));
            worst = worst.max((d - last).abs());
            last = d;
        }
    }
    // The relief's slope is under the octaves' amplitude over their cells times the noise's
    // steepest slope (under 3 per cell): 0.08/4 + 0.25/16 + 0.6/64 + 1.5/256 ≈ 0.051, times 3,
    // about 0.15 m per finest cell, so a 1/64-cell step moves it under 2.5 mm.
    assert!(worst < 2.5e-3, "a jump of {worst} m in a 1/64-cell step");
}

/// The close-range colour keeps a texel's mean: its factor, averaged over 64 × 64 samples
/// spread over a 1,024-cell texel (stratified: one at a random point in each 16-cell square), is
/// within 1% of 1 on every channel, with every term at full weight. The factor does
/// vary (so the mean is not met by a constant), and it is exactly 1 beyond its footprint.
#[test]
fn the_close_range_colour_keeps_the_texel_mean() {
    let mut rng = Rng(5);
    for texel in 0..6 {
        let origin = rng.cell().map(|c| c >> 10 << 10);
        let (mut sum, mut sum_sq) = ([0.0f64; 3], 0.0f64);
        let n = 64;
        for i in 0..n {
            for j in 0..n {
                let at = [
                    (i as f32 + rng.unit()) * 16.0,
                    (j as f32 + rng.unit()) * 16.0,
                ];
                let cell = [origin[0] + at[0] as u32, origin[1] + at[1] as u32];
                let offset = [at[0].fract(), at[1].fract()];
                let c = close_range_tint(cell, offset, 0.05, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0);
                for ch in 0..3 {
                    sum[ch] += f64::from(c.factor[ch]);
                }
                sum_sq += f64::from(c.factor[0] - 1.0).powi(2);
            }
        }
        let count = f64::from(n * n);
        for (ch, s) in sum.iter().enumerate() {
            let mean = s / count;
            assert!(
                (mean - 1.0).abs() < 0.01,
                "texel {texel}, channel {ch}: mean {mean}"
            );
        }
        let sd = (sum_sq / count).sqrt();
        assert!(sd > 0.05, "texel {texel}: the factor barely varies ({sd})");
    }
    let far = close_range_tint([1000, 2000], [0.5, 0.5], 2.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0);
    assert_eq!(far.factor, [1.0; 3]);
    assert_eq!(far.shade, 0.0);
    // Nor where the relief is no longer drawn (a coarse LOD), however close the pixel.
    let coarse = close_range_tint([1000, 2000], [0.5, 0.5], 0.05, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0);
    assert_eq!(coarse.factor, [1.0; 3]);
    // The canopy floor: a quarter darker under full cover close up, none in the open or once the
    // relief has faded.
    let shade = |cover: f32, relief: f32| {
        close_range_tint(
            [1000, 2000],
            [0.5, 0.5],
            0.05,
            cover,
            0.0,
            0.0,
            0.0,
            relief,
            1.0,
        )
        .shade
    };
    assert_eq!(shade(1.0, 1.0), CANOPY_FLOOR_SHADE);
    // Only where the plants are drawn (ruling R5-6): past the range's band the shade is gone, and
    // the colour variation stays.
    let fade = |d: f32| canopy_floor_fade(d, 250.0, 12.0);
    assert_eq!(
        (fade(0.0), fade(244.0), fade(256.0), fade(400.0)),
        (1.0, 1.0, 0.0, 0.0)
    );
    assert!(fade(250.0) > 0.4 && fade(250.0) < 0.6);
    let beyond = close_range_tint(
        [1000, 2000],
        [0.3, 0.7],
        0.5,
        1.0,
        0.0,
        0.0,
        0.0,
        1.0,
        fade(300.0),
    );
    assert_eq!(beyond.shade, 0.0);
    assert_ne!(beyond.factor, [1.0; 3]);
    let within = close_range_tint(
        [1000, 2000],
        [0.3, 0.7],
        0.5,
        1.0,
        0.0,
        0.0,
        0.0,
        1.0,
        fade(200.0),
    );
    assert_eq!(within.shade, CANOPY_FLOOR_SHADE);
    // No footprint gate of its own: a 0.9 m pixel (a camera a few hundred metres up) within the
    // range keeps the full shade, where ruling R5-5's 0.25–0.5 m gate dropped it.
    assert_eq!(
        close_range_tint([1000, 2000], [0.3, 0.7], 0.9, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0).shade,
        CANOPY_FLOOR_SHADE
    );
    assert_eq!(shade(0.0, 1.0), 0.0);
    assert_eq!(shade(1.0, 0.0), 0.0);
    // Forest only: open country's cover leaves the ground as it is, as on the open sand of the
    // 2026-12-03 bug shot (cover about 0.4, a disc 11% darker round the camera), and the shade
    // comes in with the forest-stand gate, rising with the cover.
    for cover in [0.2, 0.4, CANOPY_FLOOR_FOREST[0]] {
        assert_eq!(shade(cover, 1.0), 0.0, "cover {cover}");
    }
    assert_eq!(
        shade(CANOPY_FLOOR_FOREST[1], 1.0),
        CANOPY_FLOOR_SHADE * CANOPY_FLOOR_FOREST[1]
    );
    let mut last = 0.0;
    for i in 0..=40 {
        let s = shade(CANOPY_FLOOR_FOREST[0] + 0.01 * i as f32, 1.0);
        assert!(s >= last, "the shade falls as the cover rises");
        last = s;
    }
}
