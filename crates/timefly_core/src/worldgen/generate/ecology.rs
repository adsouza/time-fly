//! The ecology field (M4 design §5.2, plan Task 3): per texel, `[riparian, continent, roughness,
//! water_fade]`, each 0..=255. It feeds the terrain shader's green river banks in dry land (G10),
//! Task 5's detail relief and Task 9's plant placement.
//!
//! - **Continent** (byte 1) is set at texel time, from the texel's lattice key
//!   ([`continent_of_key`](crate::vegetation::continent::continent_of_key)): a function of the
//!   direction, so overlapping regions agree bit for bit.
//! - The other three come from [`EcologyPass`], a post-pass over an assembled field:
//!   - a two-pass chamfer distance transform (steps of one texel and √2 texels, in whole
//!     centimetres, so it is exact integer arithmetic) from the water sources, each carrying its
//!     river's half-width (0 for lakes and the sea). A source is a texel with drawn water
//!     (`water_level_m > elevation_m`), at distance 0, or a river texel
//!     ([`Field::is_river`]), at `max(0, −ribbon)`: its own distance to the water's edge, so a
//!     river narrower than a texel, whose water covers no texel centre, still counts. Ties go to
//!     the wider river;
//!   - `riparian = round(255 · dryness(biome) · era_vegetation(era) · (1 − smoothstep(0, band,
//!     d)))`, with `band = clamp(RIPARIAN_BAND_PER_WIDTH · width, RIPARIAN_MIN_BAND_M,
//!     RIPARIAN_MAX_BAND_M)` and `width` twice the nearest source's half-width;
//!   - `water_fade = round(255 · smoothstep(0, DETAIL_WATER_MARGIN_M, d))`;
//!   - `roughness = round(255 · (0.6 · rock_exposure(era, biome) + 0.4 · smoothstep(0.1, 0.6,
//!     slope)) · mix(1, 0.2, ice))`, the slope from central differences of `elevation_m`
//!     (one-sided at the field's edge).
//!
//!   The biome, era and ice are the texel's surface bytes. A field with no water source gives
//!   `d = ∞`: no riparian tint and full water fade.
//!
//! The pass runs in row strips ([`EcologyPass::step`]), so the web's time-boxed generation
//! never spends more than a strip of rows in one step. Distances come from each region's own
//! field, so overlapping regions agree on the distance-derived bytes only where the nearest
//! water lies inside both (`the_ecology_field_agrees_between_overlapping_regions`).

use super::Field;
use super::detail::smoothstep;
use super::water::decode_river;
use crate::terrain::detail::DETAIL_WATER_MARGIN_M;
use crate::worldgen::biome::{BiomeClass, VegetationEra, dryness, era_vegetation, rock_exposure};

/// The riparian band is this many river widths wide (M4 Global Constraints).
pub const RIPARIAN_BAND_PER_WIDTH: f64 = 20.0;
/// The narrowest riparian band (m): lakes, the sea and small rivers.
pub const RIPARIAN_MIN_BAND_M: f64 = 300.0;
/// The widest riparian band (m).
pub const RIPARIAN_MAX_BAND_M: f64 = 3_000.0;

/// The ecology bytes' positions in a texel.
pub const ECOLOGY_RIPARIAN: usize = 0;
pub const ECOLOGY_CONTINENT: usize = 1;
pub const ECOLOGY_ROUGHNESS: usize = 2;
pub const ECOLOGY_WATER_FADE: usize = 3;

/// Distances are whole centimetres.
const UNITS_PER_M: f64 = 100.0;
/// No source reached the texel.
const FAR: u32 = u32::MAX;

/// Where an [`EcologyPass`] is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Phase {
    /// The chamfer's forward sweep (north-west to south-east), seeding each row's sources as it
    /// reaches them.
    Forward,
    /// The backward sweep (south-east to north-west).
    Backward,
    /// The bytes, row by row.
    Bytes,
    Done,
}

/// The ecology post-pass over one field, in row strips: each [`step`](Self::step) sweeps at most
/// `max_rows` rows of the chamfer's two passes and the bytes (three sweeps a field in all). The
/// result does not depend on the strip sizes.
pub struct EcologyPass {
    phase: Phase,
    /// The next row of the current phase (counting down in the backward sweep).
    row: u32,
    res: u32,
    /// One texel's step and a diagonal's, in centimetres.
    straight: u32,
    diagonal: u32,
    /// The distance (cm) to the nearest source so far, and that source's half-width (m).
    dist: Vec<u32>,
    half_width_m: Vec<f32>,
}

impl EcologyPass {
    /// A pass over `field` (its resolution and spacing); no work yet.
    pub fn new(field: &Field) -> EcologyPass {
        let n = field.elevation_m.len();
        let res = if field.res >= 2 { field.res } else { 0 };
        let spacing = if res >= 2 { field.spacing_m() } else { 0.0 };
        EcologyPass {
            phase: if res == 0 {
                Phase::Done
            } else {
                Phase::Forward
            },
            row: 0,
            res,
            straight: (spacing * UNITS_PER_M).round() as u32,
            diagonal: (spacing * std::f64::consts::SQRT_2 * UNITS_PER_M).round() as u32,
            dist: vec![FAR; n],
            half_width_m: vec![0.0; n],
        }
    }

    /// Sweeps up to `max_rows` rows (at least one); true once the field's bytes are written.
    pub fn step(&mut self, field: &mut Field, max_rows: u32) -> bool {
        let mut budget = max_rows.max(1);
        while budget > 0 && self.phase != Phase::Done {
            let r = self.row;
            match self.phase {
                Phase::Forward => {
                    self.forward(field, r);
                    self.advance(Phase::Backward, self.res - 1);
                }
                Phase::Backward => {
                    self.backward(r);
                    if r == 0 {
                        self.phase = Phase::Bytes;
                    } else {
                        self.row -= 1;
                    }
                }
                Phase::Bytes => {
                    self.bytes(field, r);
                    if r + 1 == self.res {
                        self.phase = Phase::Done;
                        // The distances are only the pass's scratch.
                        self.dist = Vec::new();
                        self.half_width_m = Vec::new();
                    } else {
                        self.row += 1;
                    }
                }
                Phase::Done => {}
            }
            budget -= 1;
        }
        self.done()
    }

    /// The next forward row, or the first row of `next` (at `row`) after the last.
    fn advance(&mut self, next: Phase, row: u32) {
        if self.row + 1 == self.res {
            self.phase = next;
            self.row = row;
        } else {
            self.row += 1;
        }
    }

    /// Takes `(d, half-width)` at texel `i` where it is nearer, or as near and from a wider
    /// river (so the result does not depend on the order sources arrive in).
    fn relax(&mut self, i: usize, d: u32, half_width_m: f32) {
        if d < self.dist[i] || (d == self.dist[i] && half_width_m > self.half_width_m[i]) {
            self.dist[i] = d;
            self.half_width_m[i] = half_width_m;
        }
    }

    /// Relaxes texel `i` from its neighbour `j`, a step of `w` away.
    fn relax_from(&mut self, i: usize, j: usize, w: u32) {
        if self.dist[j] != FAR {
            self.relax(i, self.dist[j].saturating_add(w), self.half_width_m[j]);
        }
    }

    /// Row `r` of the forward sweep: its sources first, then each texel from its north-west,
    /// north, north-east and west neighbours.
    fn forward(&mut self, field: &Field, r: u32) {
        let n = self.res as usize;
        let (r, (a, b)) = (r as usize, (self.straight, self.diagonal));
        for c in 0..n {
            let i = r * n + c;
            if let Some((d0_m, half_width_m)) = source(field, i) {
                self.relax(i, (d0_m * UNITS_PER_M).round() as u32, half_width_m);
            }
        }
        for c in 0..n {
            let i = r * n + c;
            if r > 0 {
                if c > 0 {
                    self.relax_from(i, i - n - 1, b);
                }
                self.relax_from(i, i - n, a);
                if c + 1 < n {
                    self.relax_from(i, i - n + 1, b);
                }
            }
            if c > 0 {
                self.relax_from(i, i - 1, a);
            }
        }
    }

    /// Row `r` of the backward sweep: each texel, east to west, from its south-east, south,
    /// south-west and east neighbours.
    fn backward(&mut self, r: u32) {
        let n = self.res as usize;
        let (r, (a, b)) = (r as usize, (self.straight, self.diagonal));
        for c in (0..n).rev() {
            let i = r * n + c;
            if r + 1 < n {
                if c + 1 < n {
                    self.relax_from(i, i + n + 1, b);
                }
                self.relax_from(i, i + n, a);
                if c > 0 {
                    self.relax_from(i, i + n - 1, b);
                }
            }
            if c + 1 < n {
                self.relax_from(i, i + 1, a);
            }
        }
    }

    /// Row `r`'s riparian, roughness and water-fade bytes (the continent byte is kept).
    fn bytes(&self, field: &mut Field, r: u32) {
        let n = self.res as usize;
        let r = r as usize;
        let spacing = field.spacing_m();
        let h = |row: usize, col: usize| f64::from(field.elevation_m[row * n + col]);
        // Central differences, one-sided at the field's edge.
        let diff = |lo: usize, hi: usize, at: &dyn Fn(usize) -> f64| {
            (at(hi) - at(lo)) / (spacing * (hi - lo) as f64)
        };
        let mut out = Vec::with_capacity(n);
        for c in 0..n {
            let i = r * n + c;
            let gx = diff(c.saturating_sub(1), (c + 1).min(n - 1), &|k| h(r, k));
            let gz = diff(r.saturating_sub(1), (r + 1).min(n - 1), &|k| h(k, c));
            let d_m = match self.dist[i] {
                FAR => f64::INFINITY,
                d => f64::from(d) / UNITS_PER_M,
            };
            let width_m = 2.0 * f64::from(self.half_width_m[i]);
            out.push(texel_bytes(
                field.surface[i],
                field.ecology[i][ECOLOGY_CONTINENT],
                d_m,
                width_m,
                gx.hypot(gz),
            ));
        }
        field.ecology[r * n..(r + 1) * n].copy_from_slice(&out);
    }

    /// Whether the bytes are written.
    pub fn done(&self) -> bool {
        self.phase == Phase::Done
    }
}

/// Runs the whole [`EcologyPass`] over `field` at once.
pub fn ecology_pass(field: &mut Field) {
    let mut pass = EcologyPass::new(field);
    while !pass.step(field, u32::MAX) {}
}

/// Each texel's chamfer distance (m) to the nearest water source, ∞ where there is none: the
/// pass's two sweeps alone.
#[cfg(test)]
pub(crate) fn water_distances_m(field: &Field) -> Vec<f64> {
    let mut f = field.clone();
    let mut pass = EcologyPass::new(&f);
    while pass.phase != Phase::Bytes && !pass.done() {
        pass.step(&mut f, 1);
    }
    pass.dist
        .iter()
        .map(|&d| match d {
            FAR => f64::INFINITY,
            d => f64::from(d) / UNITS_PER_M,
        })
        .collect()
}

/// Texel `i`'s water source, if it is one: its distance (m) to the water's edge and its river's
/// half-width (m; 0 for standing water).
fn source(field: &Field, i: usize) -> Option<(f64, f32)> {
    let drawn = field.water_level_m[i] > field.elevation_m[i];
    if field.is_river(i) {
        let [ribbon, _, _, offset] = decode_river(field.sampled_river(i));
        let half_width_m = (ribbon + offset.abs()).max(0.0);
        let d0_m = if drawn {
            0.0
        } else {
            f64::from(-ribbon).max(0.0)
        };
        return (d0_m.is_finite() && half_width_m.is_finite()).then_some((d0_m, half_width_m));
    }
    drawn.then_some((0.0, 0.0))
}

/// The ecology bytes of a texel with surface bytes `surface` and continent byte `continent`, at
/// `d_m` from the nearest water, whose river is `width_m` wide, on ground of slope `slope`
/// (rise over run): the module's rules.
fn texel_bytes(surface: [u8; 4], continent: u8, d_m: f64, width_m: f64, slope: f64) -> [u8; 4] {
    let biome = BiomeClass::from_u8(surface[0]);
    let era = VegetationEra::from_u8(surface[1]);
    let ice = f64::from(surface[2]) / 255.0;
    let green = match (biome, era) {
        (Some(b), Some(e)) => f64::from(dryness(b)) * f64::from(era_vegetation(e).0),
        _ => 0.0,
    };
    let band = (RIPARIAN_BAND_PER_WIDTH * width_m).clamp(RIPARIAN_MIN_BAND_M, RIPARIAN_MAX_BAND_M);
    let riparian = green * (1.0 - smoothstep(0.0, band, d_m));
    let water_fade = smoothstep(0.0, DETAIL_WATER_MARGIN_M, d_m);
    let rock = match (biome, era) {
        (Some(b), Some(e)) => f64::from(rock_exposure(e, b)),
        _ => 0.0,
    };
    let roughness = (0.6 * rock + 0.4 * smoothstep(0.1, 0.6, slope)) * (1.0 + (0.2 - 1.0) * ice);
    let mut out = [0; 4];
    out[ECOLOGY_RIPARIAN] = byte(riparian);
    out[ECOLOGY_CONTINENT] = continent;
    out[ECOLOGY_ROUGHNESS] = byte(roughness);
    out[ECOLOGY_WATER_FADE] = byte(water_fade);
    out
}

/// A value in 0..=1 as a byte.
fn byte(x: f64) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::generate::water::encode_river;

    const SPACING_M: f64 = 50.0;
    const RES: u32 = 161;

    /// A flat field, 50 m texels, every texel `[biome, era, ice, 0]`.
    fn flat(biome: BiomeClass, era: VegetationEra, ice: u8) -> Field {
        let n = (RES * RES) as usize;
        Field::dry(
            RES,
            SPACING_M * f64::from(RES - 1),
            vec![100.0; n],
            vec![[biome as u8, era as u8, ice, 0]; n],
        )
    }

    /// The local x (m) of column `c`.
    fn x_of(c: u32) -> f64 {
        (f64::from(c) - f64::from(RES - 1) / 2.0) * SPACING_M
    }

    /// [`flat`] with a straight river `width_m` wide down the centre column, its valley's river
    /// texels out to four widths each side (as the generator writes them: the ribbon
    /// `w/2 − |x|`, the offset `x`), drawn water where the ribbon is positive.
    fn river_field(biome: BiomeClass, era: VegetationEra, width_m: f64) -> Field {
        let mut f = flat(biome, era, 0);
        let hw = width_m / 2.0;
        for r in 0..RES {
            for c in 0..RES {
                let x = x_of(c);
                if x.abs() > 4.0 * width_m {
                    continue;
                }
                let i = (r * RES + c) as usize;
                let ribbon = (hw - x.abs()) as f32;
                f.river[i] = encode_river(ribbon, 0.5, 0.0, x as f32);
                if ribbon > 0.0 {
                    f.water_level_m[i] = f.elevation_m[i] + 1.0;
                }
            }
        }
        f
    }

    /// Each column's byte `k` along the middle row, with the column's distance (m) from the
    /// water's edge at half-width `hw`.
    fn across(f: &Field, k: usize, hw: f64) -> Vec<(f64, u8)> {
        let r = RES / 2;
        (0..RES)
            .map(|c| (x_of(c).abs() - hw, f.ecology[(r * RES + c) as usize][k]))
            .collect()
    }

    #[test]
    fn a_desert_river_gets_a_riparian_band() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 100.0);
        ecology_pass(&mut f);
        // band = clamp(20 × 100, 300, 3000) = 2,000 m.
        let profile = across(&f, ECOLOGY_RIPARIAN, 50.0);
        let mut seen = [0; 3];
        for &(d, v) in &profile {
            if d <= 0.0 {
                assert_eq!(v, 255, "in the water at {d} m");
                seen[0] += 1;
            } else if d <= 300.0 {
                assert!(v >= 200, "{v} at {d} m");
                seen[1] += 1;
            } else if d >= 2000.0 {
                assert_eq!(v, 0, "{d} m");
                seen[2] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "{seen:?}");
        // Falling all the way, never rising, with the distance.
        let mut by_d = profile.clone();
        by_d.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(by_d.windows(2).all(|w| w[1].1 <= w[0].1), "{by_d:?}");
        // The exact rule at one texel, 450 m from the bank.
        let at = profile.iter().find(|p| p.0 == 450.0).unwrap().1;
        let s = smoothstep(0.0, 2000.0, 450.0);
        assert_eq!(at, (255.0 * (1.0 - s)).round() as u8);
        // Every row alike: the river runs straight down the field.
        let row0: Vec<u8> = (0..RES as usize).map(|c| f.ecology[c][0]).collect();
        assert_eq!(row0, profile.iter().map(|p| p.1).collect::<Vec<_>>());
    }

    /// A river narrower than a texel draws no water over any texel centre, and still gets its
    /// band (its river texels carry their distance to the edge).
    #[test]
    fn a_sub_texel_river_still_gets_its_band() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 20.0);
        for i in 0..f.water_level_m.len() {
            f.water_level_m[i] = f.elevation_m[i] - 64.0;
        }
        ecology_pass(&mut f);
        // band = clamp(20 × 20, 300, 3000) = 400 m; the centre texel is in the water.
        let profile = across(&f, ECOLOGY_RIPARIAN, 10.0);
        let centre = profile[(RES / 2) as usize];
        assert_eq!(centre, (-10.0, 255));
        let next = profile[(RES / 2 + 1) as usize];
        let want = 255.0 * (1.0 - smoothstep(0.0, 400.0, 40.0));
        assert_eq!(next, (40.0, want.round() as u8));
        assert!(profile.iter().all(|&(d, v)| d < 400.0 || v == 0));
    }

    /// A lake (standing water, no river) carries no width: the narrowest band.
    #[test]
    fn a_lake_gets_the_narrowest_band() {
        let mut f = flat(BiomeClass::Steppe, VegetationEra::Modern, 0);
        let r0 = f64::from(RES / 2);
        let radius_m = 1000.0;
        for r in 0..RES {
            for c in 0..RES {
                let d = (f64::from(r) - r0).hypot(f64::from(c) - r0) * SPACING_M;
                if d <= radius_m {
                    let i = (r * RES + c) as usize;
                    f.water_level_m[i] = f.elevation_m[i] + 5.0;
                }
            }
        }
        ecology_pass(&mut f);
        let profile = across(&f, ECOLOGY_RIPARIAN, radius_m);
        for (d, v) in profile {
            let want = 255.0 * 0.8 * (1.0 - smoothstep(0.0, RIPARIAN_MIN_BAND_M, d.max(0.0)));
            assert_eq!(v, want.round() as u8, "{d} m");
        }
    }

    #[test]
    fn wet_biomes_get_no_riparian_tint() {
        for biome in [
            BiomeClass::TemperateBroadleaf,
            BiomeClass::TropicalRainforest,
            BiomeClass::Boreal,
        ] {
            let mut f = river_field(biome, VegetationEra::Modern, 100.0);
            ecology_pass(&mut f);
            assert!(
                f.ecology.iter().all(|e| e[ECOLOGY_RIPARIAN] == 0),
                "{biome:?}"
            );
            // Not vacuous: the pass ran (the water fade is written).
            assert!(f.ecology.iter().any(|e| e[ECOLOGY_WATER_FADE] == 255));
        }
    }

    #[test]
    fn barren_eras_get_no_riparian_tint() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Barren, 100.0);
        ecology_pass(&mut f);
        assert!(f.ecology.iter().all(|e| e[ECOLOGY_RIPARIAN] == 0));
        assert!(f.ecology.iter().any(|e| e[ECOLOGY_WATER_FADE] == 255));
        // The first plants green the banks a quarter as much.
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::EarlyPlants, 100.0);
        ecology_pass(&mut f);
        let most = f.ecology.iter().map(|e| e[ECOLOGY_RIPARIAN]).max().unwrap();
        assert_eq!(most, (255.0f64 * 0.25).round() as u8);
    }

    #[test]
    fn water_fade_is_zero_in_water_and_one_far_away() {
        let mut f = river_field(BiomeClass::TemperateBroadleaf, VegetationEra::Modern, 100.0);
        ecology_pass(&mut f);
        let profile = across(&f, ECOLOGY_WATER_FADE, 50.0);
        for &(d, v) in &profile {
            let want = byte(smoothstep(0.0, DETAIL_WATER_MARGIN_M, d.max(0.0)));
            assert_eq!(v, want, "{d} m");
            if d <= 0.0 {
                assert_eq!(v, 0);
            }
            if d >= DETAIL_WATER_MARGIN_M {
                assert_eq!(v, 255);
            }
        }
        assert!(profile.iter().any(|&(_, v)| v > 0 && v < 255));
        // No water at all: full fade everywhere, and no tint.
        let mut dry = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        ecology_pass(&mut dry);
        assert!(dry.ecology.iter().all(|e| e[ECOLOGY_WATER_FADE] == 255));
        assert!(dry.ecology.iter().all(|e| e[ECOLOGY_RIPARIAN] == 0));
    }

    #[test]
    fn roughness_follows_rock_and_slope_and_drops_on_ice() {
        // Heights rising `grade` m per m eastward.
        let tilted = |biome, ice, grade: f64| {
            let mut f = flat(biome, VegetationEra::Modern, ice);
            for r in 0..RES {
                for c in 0..RES {
                    f.elevation_m[(r * RES + c) as usize] = (x_of(c) * grade + 500.0) as f32;
                }
            }
            ecology_pass(&mut f);
            f
        };
        let centre = ((RES / 2) * RES + RES / 2) as usize;
        let rough = |f: &Field| f.ecology[centre][ECOLOGY_ROUGHNESS];
        use BiomeClass::*;
        // Rock exposure alone: a desert's 1.0, a broadleaf wood's 0.
        assert_eq!(rough(&tilted(HotDesert, 0, 0.0)), 153);
        assert_eq!(rough(&tilted(TemperateBroadleaf, 0, 0.0)), 0);
        // Slope alone: 0.4 once steeper than 0.6, nothing below 0.1, the ramp between.
        assert_eq!(rough(&tilted(TemperateBroadleaf, 0, 1.0)), 102);
        assert_eq!(rough(&tilted(TemperateBroadleaf, 0, 0.05)), 0);
        let s = smoothstep(0.1, 0.6, 0.3);
        assert_eq!(rough(&tilted(TemperateBroadleaf, 0, 0.3)), byte(0.4 * s));
        // Both, and steep ground in a desert is as rough as it gets.
        assert_eq!(rough(&tilted(HotDesert, 0, 1.0)), 255);
        // Ice smooths it to a fifth.
        assert_eq!(rough(&tilted(HotDesert, 255, 0.0)), 31);
        assert_eq!(rough(&tilted(HotDesert, 255, 1.0)), 51);
        // The field's edge takes a one-sided difference: the same slope.
        let f = tilted(TemperateBroadleaf, 0, 1.0);
        assert_eq!(f.ecology[0][ECOLOGY_ROUGHNESS], 102);
        assert_eq!(f.ecology[(RES * RES - 1) as usize][ECOLOGY_ROUGHNESS], 102);
    }

    /// The chamfer's steps: one texel straight, √2 diagonally (in whole centimetres), so a
    /// knight's move is one of each.
    #[test]
    fn chamfer_steps_are_one_and_root_two_texels() {
        let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        let c0 = RES / 2;
        let at = |r: u32, c: u32| (r * RES + c) as usize;
        f.water_level_m[at(c0, c0)] = 101.0;
        let d = water_distances_m(&f);
        let diag = (SPACING_M * std::f64::consts::SQRT_2 * 100.0).round() / 100.0;
        assert_eq!(d[at(c0, c0)], 0.0);
        for k in 1..20 {
            assert_eq!(d[at(c0, c0 + k)], SPACING_M * f64::from(k));
            assert_eq!(d[at(c0 - k, c0)], SPACING_M * f64::from(k));
            assert_eq!(
                d[at(c0 + k, c0 - k)],
                (f64::from(k) * diag * 100.0).round() / 100.0
            );
        }
        assert_eq!(d[at(c0 + 1, c0 + 2)], SPACING_M + diag);
        assert!(
            water_distances_m(&flat(BiomeClass::HotDesert, VegetationEra::Modern, 0))
                .iter()
                .all(|d| d.is_infinite())
        );
    }

    /// Where two rivers' banks are equally near, the wider river's band applies, whichever side
    /// it is on (the sweeps bring the west river first, the east one later).
    #[test]
    fn ties_go_to_the_wider_river() {
        // A 20 m river centred at x = −960 m and a 100 m one at x = +1,000 m: both banks are
        // 950 m from the centre column.
        let rivers = |flip: f64| {
            let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
            for r in 0..RES {
                for c in 0..RES {
                    let x = x_of(c) * flip;
                    let i = (r * RES + c) as usize;
                    for (centre, hw) in [(-960.0, 10.0), (1000.0, 50.0)] {
                        let offset = x - centre;
                        if offset.abs() <= 100.0 {
                            let ribbon = (hw - offset.abs()) as f32;
                            f.river[i] = encode_river(ribbon, 0.0, 0.0, offset as f32);
                        }
                    }
                }
            }
            f
        };
        let centre = (RES / 2 * RES + RES / 2) as usize;
        let want = byte(1.0 - smoothstep(0.0, 2000.0, 950.0));
        assert_ne!(want, 0, "the narrow river's 400 m band gives none");
        for flip in [1.0, -1.0] {
            let mut f = rivers(flip);
            assert_eq!(water_distances_m(&f)[centre], 950.0, "flip {flip}");
            ecology_pass(&mut f);
            assert_eq!(f.ecology[centre][ECOLOGY_RIPARIAN], want, "flip {flip}");
        }
    }

    /// The pass keeps the continent byte (set at texel time) and gives the same bytes for any
    /// strip size.
    #[test]
    fn strips_are_invisible_and_keep_the_continent() {
        let mut whole = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 100.0);
        for (i, e) in whole.ecology.iter_mut().enumerate() {
            e[ECOLOGY_CONTINENT] = (i % 6) as u8;
        }
        let base = whole.clone();
        ecology_pass(&mut whole);
        assert!(
            whole
                .ecology
                .iter()
                .enumerate()
                .all(|(i, e)| e[ECOLOGY_CONTINENT] == (i % 6) as u8)
        );
        for rows in [1, 7, 64, 1000] {
            let mut f = base.clone();
            let mut pass = EcologyPass::new(&f);
            let mut steps = 0;
            while !pass.step(&mut f, rows) {
                steps += 1;
                assert!(!pass.done());
            }
            assert!(pass.done());
            // Three sweeps of RES rows.
            assert_eq!(steps + 1, (3 * RES).div_ceil(rows), "strips of {rows}");
            assert_eq!(f.ecology, whole.ecology, "strips of {rows}");
        }
    }
}
