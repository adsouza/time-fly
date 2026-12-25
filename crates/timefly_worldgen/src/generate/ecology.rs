//! The ecology field (M4 design §5.2, plan Task 3): per texel, `[riparian, continent, roughness,
//! water_fade]`, each 0..=255. It feeds the terrain shader's green river banks in dry land (G10),
//! Task 5's detail relief and Task 9's plant placement.
//!
//! - **Continent** (byte 1) is set at texel time, from the texel's lattice key
//!   ([`continent_of_key`](timefly_core::vegetation::continent::continent_of_key)): a function of the
//!   direction, so overlapping regions agree bit for bit.
//! - The other three come from [`EcologyPass`], a post-pass over an assembled field, by two
//!   two-pass chamfer transforms (steps of one texel and √2 texels, in whole centimetres, so they
//!   are exact integer arithmetic):
//!   - **Water distance** `d`, from every water source: a texel with drawn standing water
//!     (`water_level_m > elevation_m`), at 0, or a river texel ([`Field::is_river`]), at
//!     `max(0, −ribbon)`, its own distance to the water's edge, so a river narrower than a texel,
//!     whose water covers no texel centre, still counts (a river texel outside its ribbon is
//!     land, as the water shader draws it, even where the carved ground lies below the river's
//!     level). `water_fade = round(255 ·
//!     smoothstep(0, DETAIL_WATER_MARGIN_M, d))`.
//!   - **Riparian reach**, from rivers and lakes only (ruling R3-1): the sea, standing water at
//!     level 0 (the generator's sea level; a lake whose level is exactly 0 counts as sea), is no
//!     source. Each source carries its own floodplain band `B = clamp(FLOODPLAIN_BAND_PER_WIDTH
//!     · width, 2 · RIPARIAN_MIN_BAND_M, FLOODPLAIN_MAX_BAND_M)` (`width` twice a river's
//!     half-width, 0 for a lake) and its water level, and the transform keeps the least
//!     *normalised* distance `d / B` (ruling R3-3), compared exactly as `d₁ · B₂ < d₂ · B₁`; ties
//!     go to the wider band. So a narrow tributary nearer than a wide river never cuts the wide
//!     river's band short. The bank band is `band = clamp(B / 2, RIPARIAN_MIN_BAND_M,
//!     RIPARIAN_MAX_BAND_M)`, which is `clamp(RIPARIAN_BAND_PER_WIDTH · width, …)`.
//!     `riparian = round(255 · dryness(biome) · era_vegetation(era) · max(1 − smoothstep(0, 1,
//!     d / band), flood))` on land (and on dry river texels). `flood` is the floodplain of a
//!     river wider than about 150 m (the Indus and the Nile through their deserts are farmed
//!     tens of km across, the owner's Harappan playtest of 2026-12-04): `smoothstep(6 km, 12 km,
//!     B) · (1 − smoothstep(0, 1, d / B)) · (1 − smoothstep(FLOODPLAIN_RISE_M, h))`, `h` the
//!     texel's height above the source's water level, so the green spreads over the flats beside
//!     a big river and never up its valley sides or terraces. For every narrower river and lake
//!     `flood` is 0 and the band is as before. Ruling R3-2: a sea texel writes 0, and a
//!     texel under any other drawn water writes the highest riparian of its land neighbours (0
//!     with none), so the shader's bilinear read never ramps the water's own full value out over
//!     the bank.
//!   - `roughness = round(255 · (0.6 · rock_exposure(era, biome) + 0.4 · smoothstep(0.1, 0.6,
//!     slope)) · mix(1, 0.2, ice))`, the slope from central differences of `elevation_m`
//!     (one-sided at the field's edge).
//!
//!   The biome, era and ice are the texel's surface bytes. A field with no water source gives
//!   `d = ∞`: no riparian tint and full water fade.
//!
//! A canal that only the terrain's paint draws holds no texel's water, so no sweep starts from
//! it. One that waters fields ([`EcologyPass::with_canals`]) adds a band of its own as the bytes
//! are written, by the straight distance to it: its banks grow green in dry land and the land-use
//! pass gathers the fields there (Cairo's Khalij crossed bare sand, the owner's bug shot of
//! 2026-12-25). Where a river's band reaches as well, the greener of the two holds.
//!
//! The pass runs in row strips ([`EcologyPass::step`]), so the web's time-boxed generation
//! never spends more than a strip of rows in one step. Distances come from each region's own
//! field, so overlapping regions agree on the distance-derived bytes only where the nearest
//! water lies inside both (`the_ecology_field_agrees_between_overlapping_regions`).

use super::Field;
use super::detail::smoothstep;
use super::landuse::{FarmWater, ISLET_MAX_M2, Islets, LAKE_SHORE_FLAT_M};
use bevy_math::DVec2;
use timefly_core::landmarks::canals;
use timefly_core::region::biome::{
    BiomeClass, VegetationEra, dryness, era_vegetation, rock_exposure,
};
pub use timefly_core::region::grid::{
    ECOLOGY_CONTINENT, ECOLOGY_RIPARIAN, ECOLOGY_ROUGHNESS, ECOLOGY_WATER_FADE,
};
use timefly_core::region::grid::{decode_river, ecology_shore};
use timefly_core::region::shore::SHORE_STEPS;
use timefly_core::terrain::detail::DETAIL_WATER_MARGIN_M;

/// The riparian band is this many river widths wide (M4 Global Constraints).
pub const RIPARIAN_BAND_PER_WIDTH: f64 = 20.0;
/// The narrowest riparian band (m): lakes and small rivers.
pub const RIPARIAN_MIN_BAND_M: f64 = 300.0;
/// The widest riparian band (m).
pub const RIPARIAN_MAX_BAND_M: f64 = 3_000.0;
/// A river's floodplain band is this many river widths wide (twice the riparian band's).
pub const FLOODPLAIN_BAND_PER_WIDTH: f64 = 2.0 * RIPARIAN_BAND_PER_WIDTH;
/// The widest floodplain band (m): the Indus in Sindh (about 310 m wide in the regions) reaches
/// it, green to about 6 km from its banks and fading out by 12 km.
pub const FLOODPLAIN_MAX_BAND_M: f64 = 12_000.0;
/// The floodplain's green fades out over this height above its river's water level (m).
pub const FLOODPLAIN_RISE_M: (f64, f64) = (3.0, 12.0);

/// Distances are whole centimetres.
const UNITS_PER_M: f64 = 100.0;
/// No source reached the texel.
const FAR: u32 = u32::MAX;

/// Where an [`EcologyPass`] is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Phase {
    /// The chamfers' forward sweep (north-west to south-east), seeding each row's sources as it
    /// reaches them.
    Forward,
    /// The backward sweep (south-east to north-west).
    Backward,
    /// The bytes, row by row.
    Bytes,
    Done,
}

/// The ecology post-pass over one field, in row strips: each [`step`](Self::step) sweeps at most
/// `max_rows` rows of the chamfers' two passes (both transforms together) and the bytes (three
/// sweeps a field in all). The result does not depend on the strip sizes.
pub struct EcologyPass {
    phase: Phase,
    /// The next row of the current phase (counting down in the backward sweep).
    row: u32,
    res: u32,
    /// One texel's step and a diagonal's, in centimetres.
    straight: u32,
    diagonal: u32,
    /// The distance (cm) to the nearest water source so far, the sea included.
    dist: Vec<u32>,
    /// The riparian transform: the distance (cm) along the best label's path so far and that
    /// label's floodplain band `B` (cm; 0 where no river or lake has reached) and its water level
    /// (m).
    reach: Vec<u32>,
    band: Vec<u32>,
    level: Vec<f32>,
    /// How strongly each texel draws a dry land's fields to its water, written with the bytes
    /// for the land-use pass ([`FarmWater`]).
    farm: FarmWater,
    /// The field's patches of land, a row at a time in the forward sweep, for the islets the
    /// land-use pass leaves unfarmed.
    islets: Islets,
    /// The painted canals that water fields, for the bytes, and those of them whose bands reach
    /// the row being written or the ones beside it.
    canals: Vec<WateringCanal>,
    canals_near: Vec<WateringCanal>,
}

/// One straight run of a painted canal that waters the fields beside it
/// ([`Reach::fields_m`](canals::Reach::fields_m)), in the region's local metres.
#[derive(Copy, Clone)]
struct WateringCanal {
    ends: [DVec2; 2],
    half_widths: [f64; 2],
    band_m: f64,
}

impl WateringCanal {
    /// Whether its band touches the field.
    fn reaches(&self, field: &Field) -> bool {
        let (half, [a, b]) = (field.size_m / 2.0, self.ends);
        a.min(b).max_element() - self.margin_m() < half
            && a.max(b).min_element() + self.margin_m() > -half
    }

    /// Whether its band reaches the rows from `z − slack` to `z + slack`.
    fn reaches_rows(&self, z: f64, slack: f64) -> bool {
        let ([a, b], margin) = (self.ends, self.margin_m() + slack);
        a.y.min(b.y) - margin < z && a.y.max(b.y) + margin > z
    }

    /// How far from its middle line the band ends, at most (m).
    fn margin_m(&self) -> f64 {
        self.band_m + self.half_widths[0].max(self.half_widths[1])
    }

    /// The distance (m) from `p` to its water, and the point of its middle line nearest `p`;
    /// `None` past its band.
    fn water_from(self, p: DVec2) -> Option<(f64, DVec2)> {
        let ([a, b], margin) = (self.ends, self.margin_m());
        if p.cmplt(a.min(b) - margin).any() || p.cmpgt(a.max(b) + margin).any() {
            return None;
        }
        let along = b - a;
        let t = ((p - a).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
        let nearest = a + along * t;
        let [half_a, half_b] = self.half_widths;
        let d = (p.distance(nearest) - (half_a + (half_b - half_a) * t)).max(0.0);
        (d < self.band_m).then_some((d, nearest))
    }
}

/// The water that greens a texel and draws a dry land's fields: how far off it is, its floodplain
/// band, and its level (m).
#[derive(Copy, Clone)]
struct Watering {
    d_m: f64,
    band_m: f64,
    level_m: f32,
}

impl EcologyPass {
    /// A pass over `field` (its resolution and spacing); no work yet.
    pub fn new(field: &Field) -> EcologyPass {
        let n = field.elevation_m().len();
        let res = if field.res() >= 2 { field.res() } else { 0 };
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
            reach: vec![FAR; n],
            band: vec![0; n],
            level: vec![0.0; n],
            farm: if res >= 2 {
                FarmWater::new(res, spacing)
            } else {
                FarmWater::default()
            },
            islets: Islets::new(res),
            canals: Vec::new(),
            canals_near: Vec::new(),
        }
    }

    /// With the fields that the painted canals among `pieces` water: the banks grow green and a
    /// dry land's fields gather by them, as by a river whose floodplain band is
    /// [`Look::fields_m`](canals::Look::fields_m). Each stands level with the ground beside it.
    pub fn with_canals(mut self, field: &Field, pieces: &[canals::Piece]) -> EcologyPass {
        if self.res == 0 {
            return self;
        }
        self.canals = pieces
            .iter()
            .filter(|p| {
                p.look.painted && p.look.state == canals::State::Water && p.look.fields_m > 0.0
            })
            .flat_map(|piece| {
                piece
                    .points
                    .windows(2)
                    .enumerate()
                    .map(|(s, ab)| WateringCanal {
                        ends: [ab[0], ab[1]],
                        half_widths: piece.segment_half_widths(s),
                        band_m: piece.look.fields_m,
                    })
            })
            .filter(|canal| canal.reaches(field))
            .collect();
        self
    }

    /// The pull toward the field's water the bytes phase wrote, for
    /// [`LandUsePass::with_water`](super::landuse::LandUsePass::with_water) (empty before the
    /// pass is done, and after it is taken).
    pub fn take_farm_water(&mut self) -> FarmWater {
        if self.done() {
            std::mem::take(&mut self.farm)
        } else {
            FarmWater::default()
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
                        self.reach = Vec::new();
                        self.band = Vec::new();
                        self.level = Vec::new();
                        self.islets = Islets::default();
                        self.canals = Vec::new();
                        self.canals_near = Vec::new();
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

    /// Takes distance `d` (cm) at texel `i` where it is nearer.
    fn relax(&mut self, i: usize, d: u32) {
        self.dist[i] = self.dist[i].min(d);
    }

    /// Takes the riparian label `(d, band)` (cm) at texel `i` where its normalised distance
    /// `d / band` is less, or equal from a wider band (so the result does not depend on the order
    /// labels arrive in). Exact: `d₁ · band₂ < d₂ · band₁` in 64 bits.
    fn relax_reach(&mut self, i: usize, d: u32, band: u32, level: f32) {
        let (d0, b0) = (self.reach[i], self.band[i]);
        let take = b0 == 0 || {
            let (lhs, rhs) = (
                u64::from(d) * u64::from(b0),
                u64::from(d0) * u64::from(band),
            );
            lhs < rhs || (lhs == rhs && band > b0)
        };
        if take {
            self.reach[i] = d;
            self.band[i] = band;
            self.level[i] = level;
        }
    }

    /// A wide source can win again beyond a narrower source, where propagating only
    /// the local winner would lose it. Visit its finite band using the sweep's metric.
    /// Minimum-width sources cannot regain a lead along a path after losing it.
    ///
    /// `beside(dr, dc)` is the source next to it there, if it is one: the texels on a side whose
    /// neighbour wins them all ([`Self::outdone`]) are left to it. A river's texel thus seeds
    /// little more than the line across its river, where every one seeding its whole disc (81
    /// texels wide) took a row of a wide river 15 ms.
    fn seed_band(
        &mut self,
        (r, c): (usize, usize),
        (d0, band): (u32, u32),
        level: f32,
        beside: impl Fn(isize, isize) -> Option<(u32, u32)>,
    ) {
        let n = self.res as usize;
        self.relax_reach(r * n + c, d0, band, level);
        if band <= (2.0 * RIPARIAN_MIN_BAND_M * UNITS_PER_M) as u32 || d0 >= band {
            return;
        }
        let radius = (band - d0)
            .checked_div(self.straight)
            .map_or(n, |v| v as usize)
            .min(n);
        // One step nearer along a row or a column is worth at least a diagonal step less a
        // straight one; one nearer along both, a diagonal step.
        let (across, corner) = (self.diagonal - self.straight, self.diagonal);
        let lost = |dr: isize, dc: isize| {
            let gain = if dr != 0 && dc != 0 { corner } else { across };
            beside(dr, dc).is_some_and(|other| Self::outdone((d0, band), other, gain))
        };
        let sides = [-1isize, 0, 1].map(|dr| [-1isize, 1].map(|dc| lost(0, dc) || lost(dr, dc)));
        let (above, below) = (lost(-1, 0), lost(1, 0));
        for row in r.saturating_sub(radius)..=(r + radius).min(n - 1) {
            if (row < r && above) || (row > r && below) {
                continue;
            }
            let dy = r.abs_diff(row) as u64;
            let [west, east] = sides[1 + usize::from(row > r) - usize::from(row < r)];
            let from = if west { c } else { c.saturating_sub(radius) };
            let to = if east { c } else { (c + radius).min(n - 1) };
            for col in from..=to {
                let dx = c.abs_diff(col) as u64;
                let distance = u64::from(d0)
                    + dx.min(dy) * u64::from(self.diagonal)
                    + dx.abs_diff(dy) * u64::from(self.straight);
                if distance < u64::from(band) {
                    self.relax_reach(row * n + col, distance as u32, band, level);
                }
            }
        }
    }

    /// Whether the source `(d0, band)` (cm) loses every texel of its band that lies at least
    /// `gain` (cm) nearer to `other`: that one's normalised distance is less at all of them. With
    /// `e` the gain less what `other` starts behind, a texel `d` away has `(d − e) / band₂` against
    /// `d / band`, and `d < band`, so `band₂ > band − e` is enough.
    fn outdone((d0, band): (u32, u32), other: (u32, u32), gain: u32) -> bool {
        let e = i64::from(gain) + i64::from(d0) - i64::from(other.0);
        e > 0 && i64::from(other.1) > i64::from(band) - e
    }

    /// Relaxes texel `i` from its neighbour `j`, a step of `w` away, in both transforms.
    fn relax_from(&mut self, i: usize, j: usize, w: u32) {
        if self.dist[j] != FAR {
            self.relax(i, self.dist[j].saturating_add(w));
        }
        if self.band[j] != 0 {
            self.relax_reach(
                i,
                self.reach[j].saturating_add(w),
                self.band[j],
                self.level[j],
            );
        }
    }

    /// Row `r` of the forward sweep: its sources first, then each texel from its north-west,
    /// north, north-east and west neighbours.
    fn forward(&mut self, field: &Field, r: u32) {
        let n = self.res as usize;
        let (r, (a, b)) = (r as usize, (self.straight, self.diagonal));
        for c in 0..n {
            let i = r * n + c;
            if let Some(src) = source(field, i) {
                self.relax(i, src.d0());
                if let Some(label) = src.label() {
                    let beside = |dr: isize, dc: isize| {
                        let row = r.checked_add_signed(dr).filter(|&row| row < n)?;
                        let col = c.checked_add_signed(dc).filter(|&col| col < n)?;
                        source(field, row * n + col)?.label()
                    };
                    self.seed_band((r, c), label, field.water_level_m()[i], beside);
                }
            }
        }
        self.islets.add_row(r as u32, |c| {
            water_kind(field, r * n + c as usize) == WaterKind::Land
        });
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

    /// The river or lake whose band governs texel `i`, and the painted canal, where they reach it.
    fn waterings(&self, field: &Field, i: usize) -> [Option<Watering>; 2] {
        let swept = (self.band[i] != 0).then(|| Watering {
            d_m: f64::from(self.reach[i]) / UNITS_PER_M,
            band_m: f64::from(self.band[i]) / UNITS_PER_M,
            level_m: self.level[i],
        });
        [swept, self.canal_watering(field, i)]
    }

    /// The painted canal that waters texel `i`: the nearest for its band, level with the ground
    /// it crosses there.
    fn canal_watering(&self, field: &Field, i: usize) -> Option<Watering> {
        if self.canals_near.is_empty() {
            return None;
        }
        let i = i as u32;
        let p = DVec2::from(field.local_of(i / self.res, i % self.res));
        let share = |(canal, (d, _)): &(&WateringCanal, (f64, DVec2))| d / canal.band_m;
        let (canal, (d_m, nearest)) = self
            .canals_near
            .iter()
            .filter_map(|canal| Some((canal, canal.water_from(p)?)))
            .min_by(|a, b| share(a).total_cmp(&share(b)))?;
        let last = f64::from(self.res - 1);
        let texel = ((nearest + field.size_m / 2.0) / field.spacing_m())
            .round()
            .clamp(DVec2::ZERO, DVec2::splat(last));
        let level = texel.y as usize * self.res as usize + texel.x as usize;
        Some(Watering {
            d_m,
            band_m: canal.band_m,
            level_m: field.elevation_m()[level],
        })
    }

    /// The riparian value (0..1) the water about texel `i` gives it, before ruling R3-2's water
    /// rule.
    fn reach_riparian(&self, field: &Field, i: usize) -> f64 {
        self.waterings(field, i)
            .into_iter()
            .flatten()
            .map(|water| Self::riparian_by(field, i, water))
            .fold(0.0, f64::max)
    }

    /// The riparian value (0..1) that `water` gives texel `i`.
    fn riparian_by(field: &Field, i: usize, water: Watering) -> f64 {
        let (d, flood_band) = (water.d_m, water.band_m);
        let band = (flood_band / 2.0).clamp(RIPARIAN_MIN_BAND_M, RIPARIAN_MAX_BAND_M);
        let bank = 1.0 - smoothstep(0.0, 1.0, d / band);
        let wide = smoothstep(2.0 * RIPARIAN_MAX_BAND_M, FLOODPLAIN_MAX_BAND_M, flood_band);
        let flood = if wide > 0.0 {
            let rise = f64::from(field.elevation_m()[i] - water.level_m);
            wide * (1.0 - smoothstep(0.0, 1.0, d / flood_band))
                * (1.0 - smoothstep(FLOODPLAIN_RISE_M.0, FLOODPLAIN_RISE_M.1, rise))
        } else {
            0.0
        };
        green(field.surface()[i]) * bank.max(flood)
    }

    /// Texel `(r, c)`'s riparian value: 0 at sea; under other drawn water, the highest of its
    /// land neighbours' (ruling R3-2); on land, its own.
    fn riparian(&self, field: &Field, r: usize, c: usize) -> f64 {
        let n = self.res as usize;
        let i = r * n + c;
        match water_kind(field, i) {
            WaterKind::Sea => 0.0,
            WaterKind::Land => self.reach_riparian(field, i),
            WaterKind::Drawn => {
                let mut best = 0.0f64;
                for rr in r.saturating_sub(1)..=(r + 1).min(n - 1) {
                    for cc in c.saturating_sub(1)..=(c + 1).min(n - 1) {
                        let j = rr * n + cc;
                        if j != i && water_kind(field, j) == WaterKind::Land {
                            best = best.max(self.reach_riparian(field, j));
                        }
                    }
                }
                best
            }
        }
    }

    /// Row `r`'s riparian, roughness and water-fade bytes (the continent byte is kept).
    fn bytes(&mut self, field: &mut Field, r: u32) {
        let n = self.res as usize;
        let r = r as usize;
        let spacing = field.spacing_m();
        // Drawn water reads the rows beside it too.
        let (_, z) = field.local_of(r as u32, 0);
        let near = self
            .canals
            .iter()
            .filter(|c| c.reaches_rows(z, 1.5 * spacing));
        self.canals_near = near.copied().collect();
        let h = |row: usize, col: usize| f64::from(field.elevation_m()[row * n + col]);
        let mut out = Vec::with_capacity(n);
        let (mut pulls, mut dry) = (Vec::with_capacity(n), Vec::with_capacity(n));
        let mut bare = Vec::with_capacity(n);
        let islet_texels = ISLET_MAX_M2 / (spacing * spacing);
        for c in 0..n {
            let i = r * n + c;
            let land = water_kind(field, i) == WaterKind::Land;
            let bare_here = land && (self.islets.islet(i, islet_texels) || lake_beach(field, r, c));
            pulls.push(if bare_here {
                0
            } else {
                self.farm_pull(field, i)
            });
            // Drawn water holds none of HYDE's share of the land, so it sends none to the flats.
            dry.push(if land {
                FarmWater::dry_byte(field.surface()[i])
            } else {
                0
            });
            bare.push(bare_here);
            // Central differences, one-sided at the field's edge.
            let (c0, c1) = (c.saturating_sub(1), (c + 1).min(n - 1));
            let (r0, r1) = (r.saturating_sub(1), (r + 1).min(n - 1));
            let gx = (h(r, c1) - h(r, c0)) / (spacing * (c1 - c0) as f64);
            let gz = (h(r1, c) - h(r0, c)) / (spacing * (r1 - r0) as f64);
            let d_m = match self.dist[i] {
                FAR => f64::INFINITY,
                d => f64::from(d) / UNITS_PER_M,
            };
            out.push(texel_bytes(
                field.surface()[i],
                field.ecology()[i][ECOLOGY_CONTINENT],
                self.riparian(field, r, c),
                d_m,
                gx.hypot(gz),
            ));
        }
        field.ecology_mut()[r * n..(r + 1) * n].copy_from_slice(&out);
        self.farm.set_row(r as u32, &pulls, &dry, &bare);
    }

    /// Texel `i`'s pull toward its river, lake or painted canal ([`FarmWater::pull_byte`]): 0
    /// under drawn water, at sea and where none reaches.
    fn farm_pull(&self, field: &Field, i: usize) -> u8 {
        if water_kind(field, i) != WaterKind::Land {
            return 0;
        }
        self.waterings(field, i)
            .into_iter()
            .flatten()
            .map(|water| {
                let rise = f64::from(field.elevation_m()[i] - water.level_m);
                FarmWater::pull_byte(water.d_m, water.band_m, rise)
            })
            .max()
            .unwrap_or(0)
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

/// The pass's two sweeps alone, over a copy of `field`.
#[cfg(test)]
fn swept(field: &Field) -> EcologyPass {
    let mut f = field.clone();
    let mut pass = EcologyPass::new(&f);
    while pass.phase != Phase::Bytes && !pass.done() {
        pass.step(&mut f, 1);
    }
    pass
}

#[cfg(test)]
fn metres(d: &[u32]) -> Vec<f64> {
    d.iter()
        .map(|&d| match d {
            FAR => f64::INFINITY,
            d => f64::from(d) / UNITS_PER_M,
        })
        .collect()
}

/// Each texel's chamfer distance (m) to the nearest water source, ∞ where there is none.
#[cfg(test)]
pub(crate) fn water_distances_m(field: &Field) -> Vec<f64> {
    metres(&swept(field).dist)
}

/// Each texel's path length (m) to the river or lake whose band governs its riparian value, ∞
/// where none reaches.
#[cfg(test)]
pub(crate) fn riparian_reach_m(field: &Field) -> Vec<f64> {
    metres(&swept(field).reach)
}

/// What stands at a texel, for the riparian water rule (ruling R3-2).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum WaterKind {
    /// No drawn water over its centre. A river texel outside its ribbon is land even where the
    /// river's level stands above the carved ground: the water shader draws a river only inside
    /// its ribbon.
    Land,
    /// The sea: drawn standing water at level 0.
    Sea,
    /// Any other drawn water: a lake, or a river whose ribbon covers the texel's centre.
    Drawn,
}

/// Whether texel `i` lies under drawn water: a lake, the sea, or a river whose ribbon covers its
/// centre (the land-use pass's fields stand on dry ground only).
pub(crate) fn under_drawn_water(field: &Field, i: usize) -> bool {
    water_kind(field, i) != WaterKind::Land
}

/// Whether land texel `(r, c)` is a lake's beach: beside (4-connected) a lake's drawn water, not
/// the sea's or a river's, and standing less than [`LAKE_SHORE_FLAT_M`] over its level.
fn lake_beach(field: &Field, r: usize, c: usize) -> bool {
    let n = field.res() as usize;
    let h = field.elevation_m()[r * n + c];
    let mut beside = [None; 4];
    if r > 0 {
        beside[0] = Some((r - 1) * n + c);
    }
    if r + 1 < n {
        beside[1] = Some((r + 1) * n + c);
    }
    if c > 0 {
        beside[2] = Some(r * n + c - 1);
    }
    if c + 1 < n {
        beside[3] = Some(r * n + c + 1);
    }
    beside.into_iter().flatten().any(|j| {
        !field.is_river(j)
            && water_kind(field, j) == WaterKind::Drawn
            && h - field.water_level_m()[j] < LAKE_SHORE_FLAT_M
    })
}

fn water_kind(field: &Field, i: usize) -> WaterKind {
    let level = field.water_level_m()[i];
    if field.is_river(i) {
        let ribbon = decode_river(field.sampled_river(i))[0];
        return if level > field.elevation_m()[i] && ribbon > 0.0 {
            WaterKind::Drawn
        } else {
            WaterKind::Land
        };
    }
    if level <= field.elevation_m()[i] {
        WaterKind::Land
    } else if level == 0.0 {
        WaterKind::Sea
    } else {
        WaterKind::Drawn
    }
}

/// A water source at a texel.
struct Source {
    /// Its distance (m) to the water's edge: 0 under drawn water.
    d0_m: f64,
    /// Its floodplain band `B` (m), `None` for the sea (ruling R3-1).
    band_m: Option<f64>,
}

impl Source {
    /// Its distance to the water's edge (cm).
    fn d0(&self) -> u32 {
        (self.d0_m * UNITS_PER_M).round() as u32
    }

    /// Its riparian label, distance and band (cm); `None` for the sea.
    fn label(&self) -> Option<(u32, u32)> {
        let band_m = self.band_m?;
        Some((self.d0(), (band_m * UNITS_PER_M).round() as u32))
    }
}

/// Texel `i`'s water source, if it is one.
fn source(field: &Field, i: usize) -> Option<Source> {
    let band = |width_m: f64| {
        (FLOODPLAIN_BAND_PER_WIDTH * width_m)
            .clamp(2.0 * RIPARIAN_MIN_BAND_M, FLOODPLAIN_MAX_BAND_M)
    };
    if field.is_river(i) {
        let [ribbon, _, _, offset] = decode_river(field.sampled_river(i));
        let half_width_m = f64::from((ribbon + offset.abs()).max(0.0));
        // Its own distance to the water's edge: 0 inside the ribbon.
        let d0_m = f64::from(-ribbon).max(0.0);
        return (d0_m.is_finite() && half_width_m.is_finite()).then(|| Source {
            d0_m,
            band_m: Some(band(2.0 * half_width_m)),
        });
    }
    match water_kind(field, i) {
        WaterKind::Land => None,
        WaterKind::Sea => Some(Source {
            d0_m: 0.0,
            band_m: None,
        }),
        WaterKind::Drawn => Some(Source {
            d0_m: 0.0,
            band_m: Some(band(0.0)),
        }),
    }
}

/// How green the banks of a texel with surface bytes `surface` grow: `dryness · era_vegetation`.
fn green(surface: [u8; 4]) -> f64 {
    match (
        BiomeClass::from_u8(surface[0]),
        VegetationEra::from_u8(surface[1]),
    ) {
        (Some(b), Some(e)) => f64::from(dryness(b)) * f64::from(era_vegetation(e).0),
        _ => 0.0,
    }
}

/// How bare the rock of a wholly rocky shore lies, as a biome's
/// [`rock_exposure`](timefly_core::region::biome::rock_exposure).
const SHORE_ROCK_EXPOSURE: f64 = 0.9;

/// The ecology bytes of a texel with surface bytes `surface`, continent byte `continent` and
/// riparian value `riparian` (0..1), at `d_m` from the nearest water, on ground of slope `slope`
/// (rise over run): the module's rules.
fn texel_bytes(surface: [u8; 4], continent: u8, riparian: f64, d_m: f64, slope: f64) -> [u8; 4] {
    let biome = BiomeClass::from_u8(surface[0]);
    let era = VegetationEra::from_u8(surface[1]);
    let ice = f64::from(surface[2]) / 255.0;
    let water_fade = smoothstep(0.0, DETAIL_WATER_MARGIN_M, d_m);
    let shore = ecology_shore(continent).map_or(0.0, |s| {
        SHORE_ROCK_EXPOSURE * f64::from(s.rock) / f64::from(SHORE_STEPS)
    });
    let rock = match (biome, era) {
        (Some(b), Some(e)) => f64::from(rock_exposure(e, b)),
        _ => 0.0,
    }
    .max(shore);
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
    use crate::generate::water::encode_river;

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
                f.river_mut()[i] = encode_river(ribbon, 0.5, 0.0, x as f32);
                if ribbon > 0.0 {
                    f.water_level_m_mut()[i] = f.elevation_m()[i] + 1.0;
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
            .map(|c| (x_of(c).abs() - hw, f.ecology()[(r * RES + c) as usize][k]))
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
        let row0: Vec<u8> = (0..RES as usize).map(|c| f.ecology()[c][0]).collect();
        assert_eq!(row0, profile.iter().map(|p| p.1).collect::<Vec<_>>());
    }

    /// A field 32 km across (200 m texels) at 100 m, with a straight river `width_m` wide down
    /// its centre column whose valley's river texels (out to four widths each side) carry the
    /// river's level, 100.5 m, as the generator writes them; the ground beyond `terrace_from_m`
    /// of the centre stands at `terrace_m`.
    fn wide_river_field(width_m: f64, terrace_from_m: f64, terrace_m: f32) -> (Field, Vec<f64>) {
        const N: u32 = 161;
        const TEXEL_M: f64 = 200.0;
        let x_of = |c: u32| (f64::from(c) - f64::from(N - 1) / 2.0) * TEXEL_M;
        let n = (N * N) as usize;
        let mut elevation = vec![100.0f32; n];
        for r in 0..N {
            for c in 0..N {
                if x_of(c).abs() >= terrace_from_m {
                    elevation[(r * N + c) as usize] = terrace_m;
                }
            }
        }
        let surface = [
            BiomeClass::HotDesert as u8,
            VegetationEra::Modern as u8,
            0,
            0,
        ];
        let mut f = Field::dry(N, TEXEL_M * f64::from(N - 1), elevation, vec![surface; n]);
        let hw = width_m / 2.0;
        for r in 0..N {
            for c in 0..N {
                let x = x_of(c);
                if x.abs() > 4.0 * width_m {
                    continue;
                }
                let i = (r * N + c) as usize;
                f.river_mut()[i] = encode_river((hw - x.abs()) as f32, 0.5, 0.0, x as f32);
                f.water_level_m_mut()[i] = 100.5;
            }
        }
        let edge: Vec<f64> = (0..N).map(|c| x_of(c).abs() - hw).collect();
        (f, edge)
    }

    /// The owner's Harappan playtest (2026-12-04): a river wider than about 150 m greens its
    /// floodplain far past the 3 km bank band, by the floodplain rule, on ground near its level.
    #[test]
    fn a_wide_desert_river_greens_its_floodplain() {
        let (mut f, edge) = wide_river_field(400.0, f64::INFINITY, 0.0);
        ecology_pass(&mut f);
        let r = 80usize;
        let row: Vec<u8> = (0..161)
            .map(|c| f.ecology()[r * 161 + c][ECOLOGY_RIPARIAN])
            .collect();
        // B = clamp(40 × 400, 600, 12,000) = 12,000 m, a full floodplain.
        for (c, &d) in edge.iter().enumerate() {
            if d <= 0.0 {
                continue;
            }
            let bank = 1.0 - smoothstep(0.0, RIPARIAN_MAX_BAND_M, d);
            let flood = 1.0 - smoothstep(0.0, FLOODPLAIN_MAX_BAND_M, d);
            assert_eq!(row[c], (255.0 * bank.max(flood)).round() as u8, "{d} m");
        }
        let at = |m: f64| row[edge.iter().position(|&d| d == m).unwrap()];
        assert!(at(4_000.0) >= 180, "{}", at(4_000.0));
        assert_eq!(at(12_000.0), 0);
    }

    /// The floodplain stays on the flats: ground 20 m above the river's level gets only the bank
    /// band, and a 100 m river keeps its 2 km band whatever the ground.
    #[test]
    fn the_floodplain_keeps_off_terraces_and_narrow_rivers() {
        let (mut f, edge) = wide_river_field(400.0, 2_000.0, 120.0);
        ecology_pass(&mut f);
        let row: Vec<u8> = (0..161)
            .map(|c| f.ecology()[80 * 161 + c][ECOLOGY_RIPARIAN])
            .collect();
        for (c, &d) in edge.iter().enumerate() {
            if d > 1_800.0 {
                let bank = 1.0 - smoothstep(0.0, RIPARIAN_MAX_BAND_M, d);
                assert_eq!(row[c], (255.0 * bank).round() as u8, "{d} m");
            }
        }
        let (mut f, edge) = wide_river_field(100.0, f64::INFINITY, 0.0);
        ecology_pass(&mut f);
        for (c, &d) in edge.iter().enumerate() {
            if d >= 2_000.0 {
                assert_eq!(f.ecology()[80 * 161 + c][ECOLOGY_RIPARIAN], 0, "{d} m");
            }
        }
    }

    /// A river narrower than a texel draws no water over any texel centre, and still gets its
    /// band (its river texels carry their distance to the edge).
    #[test]
    fn a_sub_texel_river_still_gets_its_band() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 20.0);
        for i in 0..f.water_level_m().len() {
            f.water_level_m_mut()[i] = f.elevation_m()[i] - 64.0;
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
                    f.water_level_m_mut()[i] = f.elevation_m()[i] + 5.0;
                }
            }
        }
        ecology_pass(&mut f);
        // On land; the lake's own texels follow the water rule
        // (`water_texels_do_not_bleed_riparian`).
        let profile = across(&f, ECOLOGY_RIPARIAN, radius_m);
        for (d, v) in profile.into_iter().filter(|&(d, _)| d > 0.0) {
            let want = 255.0 * 0.8 * (1.0 - smoothstep(0.0, RIPARIAN_MIN_BAND_M, d));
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
                f.ecology().iter().all(|e| e[ECOLOGY_RIPARIAN] == 0),
                "{biome:?}"
            );
            // Not vacuous: the pass ran (the water fade is written).
            assert!(f.ecology().iter().any(|e| e[ECOLOGY_WATER_FADE] == 255));
        }
    }

    #[test]
    fn barren_eras_get_no_riparian_tint() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Barren, 100.0);
        ecology_pass(&mut f);
        assert!(f.ecology().iter().all(|e| e[ECOLOGY_RIPARIAN] == 0));
        assert!(f.ecology().iter().any(|e| e[ECOLOGY_WATER_FADE] == 255));
        // The first plants green the banks a quarter as much.
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::EarlyPlants, 100.0);
        ecology_pass(&mut f);
        let most = f
            .ecology()
            .iter()
            .map(|e| e[ECOLOGY_RIPARIAN])
            .max()
            .unwrap();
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
        assert!(dry.ecology().iter().all(|e| e[ECOLOGY_WATER_FADE] == 255));
        assert!(dry.ecology().iter().all(|e| e[ECOLOGY_RIPARIAN] == 0));
    }

    #[test]
    fn roughness_follows_rock_and_slope_and_drops_on_ice() {
        // Heights rising `grade` m per m eastward.
        let tilted = |biome, ice, grade: f64| {
            let mut f = flat(biome, VegetationEra::Modern, ice);
            for r in 0..RES {
                for c in 0..RES {
                    f.elevation_m_mut()[(r * RES + c) as usize] = (x_of(c) * grade + 500.0) as f32;
                }
            }
            ecology_pass(&mut f);
            f
        };
        let centre = ((RES / 2) * RES + RES / 2) as usize;
        let rough = |f: &Field| f.ecology()[centre][ECOLOGY_ROUGHNESS];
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
        assert_eq!(f.ecology()[0][ECOLOGY_ROUGHNESS], 102);
        assert_eq!(
            f.ecology()[(RES * RES - 1) as usize][ECOLOGY_ROUGHNESS],
            102
        );
    }

    /// The chamfer's steps: one texel straight, √2 diagonally (in whole centimetres), so a
    /// knight's move is one of each.
    #[test]
    fn chamfer_steps_are_one_and_root_two_texels() {
        let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        let c0 = RES / 2;
        let at = |r: u32, c: u32| (r * RES + c) as usize;
        f.water_level_m_mut()[at(c0, c0)] = 101.0;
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
    /// The sides a source leaves to its neighbours are ones they win: with and without them the
    /// labels are the same bits, over winding rivers of changing width, forks and a lake.
    #[test]
    fn a_source_leaves_its_neighbours_only_what_they_win() {
        let n = 129usize;
        let size_m = 293.0 * (n - 1) as f64;
        let field = Field::dry(n as u32, size_m, vec![0.0; n * n], vec![[0; 4]; n * n]);
        for seed in 0..24u32 {
            let turn = f64::from(seed) * 0.26;
            let wide = [80.0, 290.0, 330.0, 600.0][seed as usize % 4];
            let mut sources = std::collections::BTreeMap::new();
            for arm in 0..2 {
                let (mut x, mut z) = (64.0f64, 64.0f64);
                for k in 0..400 {
                    let s = f64::from(k);
                    let way = turn + 2.4 * f64::from(arm) + 0.7 * (0.05 * s).sin();
                    x += 0.3 * way.cos();
                    z += 0.3 * way.sin();
                    let (c, r) = (x.round(), z.round());
                    if !(0.0..n as f64).contains(&c) || !(0.0..n as f64).contains(&r) {
                        break;
                    }
                    let width = wide * (1.0 + 0.3 * (0.03 * s).sin()) + 9.0 * (1.9 * s).sin();
                    let band = (40.0 * width).clamp(600.0, 12_000.0);
                    let off = (293.0 * (x - c).hypot(z - r) - width / 2.0).max(0.0);
                    let label = ((off * 100.0).round() as u32, (band * 100.0).round() as u32);
                    sources.insert((r as usize, c as usize), (label, 50.0 - 0.1 * s as f32));
                }
            }
            for r in 20..26 {
                for c in 90..99 {
                    sources.insert((r, c), ((0, 60_000), 7.0));
                }
            }
            let seeded = |pruned: bool| {
                let mut pass = EcologyPass::new(&field);
                for (&at, &(label, level)) in &sources {
                    pass.seed_band(at, label, level, |dr, dc| {
                        let near = (at.0.checked_add_signed(dr)?, at.1.checked_add_signed(dc)?);
                        sources.get(&near).filter(|_| pruned).map(|s| s.0)
                    });
                }
                (pass.reach, pass.band, pass.level)
            };
            assert!(seeded(true) == seeded(false), "seed {seed}");
        }
    }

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
                            f.river_mut()[i] = encode_river(ribbon, 0.0, 0.0, offset as f32);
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
            assert_eq!(f.ecology()[centre][ECOLOGY_RIPARIAN], want, "flip {flip}");
        }
    }

    /// The 8 neighbours of texel `(r, c)` inside a `res`-square field.
    fn neighbours(res: u32, r: u32, c: u32) -> Vec<usize> {
        let mut out = Vec::new();
        for dr in -1i64..=1 {
            for dc in -1i64..=1 {
                let (rr, cc) = (i64::from(r) + dr, i64::from(c) + dc);
                if (dr, dc) != (0, 0)
                    && (0..i64::from(res)).contains(&rr)
                    && (0..i64::from(res)).contains(&cc)
                {
                    out.push((rr as u32 * res + cc as u32) as usize);
                }
            }
        }
        out
    }

    /// Ruling R3-1: the sea is no riparian source (a dry coast stays dry), though it still fades
    /// the detail out (water fade).
    #[test]
    fn a_dry_coast_gets_no_riparian_band() {
        let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        for r in 0..RES {
            for c in 0..RES {
                let i = (r * RES + c) as usize;
                if x_of(c) < 0.0 {
                    f.elevation_m_mut()[i] = -20.0;
                    f.water_level_m_mut()[i] = 0.0;
                } else {
                    f.elevation_m_mut()[i] = 10.0;
                    f.water_level_m_mut()[i] = 10.0 - 64.0;
                }
            }
        }
        ecology_pass(&mut f);
        assert!(
            f.ecology().iter().all(|e| e[ECOLOGY_RIPARIAN] == 0),
            "most {}",
            f.ecology()
                .iter()
                .map(|e| e[ECOLOGY_RIPARIAN])
                .max()
                .unwrap()
        );
        let row = (RES / 2 * RES) as usize;
        let fade = |c: u32| f.ecology()[row + c as usize][ECOLOGY_WATER_FADE];
        assert!((0..RES).filter(|&c| x_of(c) < 0.0).all(|c| fade(c) == 0));
        // The coast's land texels fade in from the sea's edge as before.
        for c in (0..RES).filter(|&c| x_of(c) >= 0.0) {
            let want = byte(smoothstep(0.0, DETAIL_WATER_MARGIN_M, x_of(c) + SPACING_M));
            assert_eq!(fade(c), want, "x = {}", x_of(c));
        }
    }

    /// Ruling R3-2: a texel under drawn standing water (a lake) writes the highest riparian of its
    /// land neighbours, so the shader's bilinear read never ramps the water's own value out over
    /// the bank; one with no land neighbour writes 0. On coarse texels (the apron's 4.7 km) a
    /// lake's 300 m band reaches no land texel, so nothing is green at all.
    #[test]
    fn water_texels_do_not_bleed_riparian() {
        let lake = |res: u32, spacing: f64, radius_texels: f64| {
            let n = (res * res) as usize;
            let mut f = Field::dry(
                res,
                spacing * f64::from(res - 1),
                vec![100.0; n],
                vec![
                    [
                        BiomeClass::HotDesert as u8,
                        VegetationEra::Modern as u8,
                        0,
                        0
                    ];
                    n
                ],
            );
            let r0 = f64::from(res / 2);
            for r in 0..res {
                for c in 0..res {
                    if (f64::from(r) - r0).hypot(f64::from(c) - r0) <= radius_texels {
                        f.water_level_m_mut()[(r * res + c) as usize] = 104.0;
                    }
                }
            }
            ecology_pass(&mut f);
            f
        };
        let f = lake(RES, SPACING_M, 12.0);
        let drawn = |f: &Field, i: usize| f.water_level_m()[i] > f.elevation_m()[i];
        let (mut shore, mut inner) = (0, 0);
        for r in 0..RES {
            for c in 0..RES {
                let i = (r * RES + c) as usize;
                if !drawn(&f, i) {
                    continue;
                }
                let land: Vec<u8> = neighbours(RES, r, c)
                    .into_iter()
                    .filter(|&j| !drawn(&f, j))
                    .map(|j| f.ecology()[j][ECOLOGY_RIPARIAN])
                    .collect();
                let want = land.iter().copied().max().unwrap_or(0);
                assert_eq!(f.ecology()[i][ECOLOGY_RIPARIAN], want, "({r}, {c})");
                if land.is_empty() {
                    inner += 1;
                } else {
                    shore += 1;
                }
            }
        }
        assert!(shore > 20 && inner > 100, "{shore} shore, {inner} inner");
        let coarse = lake(33, 4687.5, 3.0);
        assert!(coarse.ecology().iter().all(|e| e[ECOLOGY_RIPARIAN] == 0));
    }

    /// A river texel whose level stands above its (carved) ground but whose ribbon is negative
    /// draws no water (the water shader draws a river only inside its ribbon): it is land for the
    /// water rule, with its own value, so a floodplain carved below the river's surface stays
    /// green rather than taking the 0 of a texel with no land neighbour (the fix round's Nile
    /// render showed such stripes).
    #[test]
    fn a_floodplain_below_the_river_level_stays_green() {
        let mut f = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 100.0);
        for (i, r) in f.river().to_vec().iter().enumerate() {
            if *r != crate::generate::RIVER_NONE {
                f.elevation_m_mut()[i] = 90.0;
                f.water_level_m_mut()[i] = 95.0;
            }
        }
        ecology_pass(&mut f);
        let profile = across(&f, ECOLOGY_RIPARIAN, 50.0);
        for &(d, v) in &profile {
            let want = byte(1.0 - smoothstep(0.0, 2000.0, d.max(0.0)));
            assert!(v.abs_diff(want) <= 1, "{v} against {want} at {d} m");
        }
    }

    /// Ruling R3-3: each source's band is its own, so a narrow tributary nearer than a wide river
    /// never notches the wide river's band: 500 m from a 20 m stream (band 400 m) and 900 m from
    /// a 200 m river (band 3,000 m), the bank is as green as the wide river alone makes it.
    #[test]
    fn a_narrow_tributary_does_not_notch_a_wide_rivers_band() {
        let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        for r in 0..RES {
            for c in 0..RES {
                let x = x_of(c);
                let i = (r * RES + c) as usize;
                for (centre, hw) in [(-1000.0, 100.0), (510.0, 10.0)] {
                    let offset = x - centre;
                    if offset.abs() <= hw + 150.0 {
                        let ribbon = hw - offset.abs();
                        f.river_mut()[i] = encode_river(ribbon as f32, 0.0, 0.0, offset as f32);
                        if ribbon > 0.0 {
                            f.water_level_m_mut()[i] = f.elevation_m()[i] + 1.0;
                        }
                    }
                }
            }
        }
        ecology_pass(&mut f);
        let centre = (RES / 2 * RES + RES / 2) as usize;
        let want = byte(1.0 - smoothstep(0.0, 3000.0, 900.0));
        assert_eq!(want, 200);
        let got = f.ecology()[centre][ECOLOGY_RIPARIAN];
        assert!(got.abs_diff(want) <= 1, "{got} against {want}");
    }

    #[test]
    fn a_wide_river_reaches_land_on_the_far_side_of_a_stream() {
        let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
        for r in 0..RES {
            for (offset, half_width) in [(0, 100.0), (12, 7.5)] {
                let i = (r * RES + RES / 2 + offset) as usize;
                f.river_mut()[i] = encode_river(half_width, 0.0, 0.0, 0.0);
                f.water_level_m_mut()[i] = f.elevation_m()[i] + 1.0;
            }
        }
        ecology_pass(&mut f);
        let far_bank = (RES / 2 * RES + RES / 2 + 18) as usize;
        assert_eq!(
            f.ecology()[far_bank][ECOLOGY_RIPARIAN],
            byte(1.0 - smoothstep(0.0, 3000.0, 900.0))
        );
    }

    /// The pass does not depend on which way the sweeps run: a field mirrored east to west gives
    /// the mirrored bytes.
    #[test]
    fn a_mirrored_field_gives_mirrored_bytes() {
        let build = |flip: bool| {
            let mut f = flat(BiomeClass::Steppe, VegetationEra::Modern, 0);
            for r in 0..RES {
                for c in 0..RES {
                    let x = if flip { -x_of(c) } else { x_of(c) };
                    let i = (r * RES + c) as usize;
                    for (centre, hw) in [(-1300.0, 60.0), (700.0, 10.0)] {
                        let offset = x - centre;
                        if offset.abs() <= hw + 150.0 {
                            let ribbon = hw - offset.abs();
                            f.river_mut()[i] = encode_river(ribbon as f32, 0.0, 0.0, offset as f32);
                        }
                    }
                    if (x - 2500.0).abs() < 200.0 && r % 40 < 20 {
                        f.water_level_m_mut()[i] = f.elevation_m()[i] + 2.0;
                    }
                }
            }
            ecology_pass(&mut f);
            f
        };
        let (a, b) = (build(false), build(true));
        for r in 0..RES {
            for c in 0..RES {
                let (i, j) = ((r * RES + c) as usize, (r * RES + RES - 1 - c) as usize);
                assert_eq!(a.ecology()[i], b.ecology()[j], "({r}, {c})");
            }
        }
    }

    /// The web's slice bound (fix round 1, finding 5): the longest step of 16 rows (the shell's
    /// `WEB_ECOLOGY_ROWS`) over a full-resolution inner field (1,025-texel rows) with a river, a
    /// lake and the sea, per phase. Timing only; run it optimised:
    /// `CARGO_PROFILE_DEV_OPT_LEVEL=3 cargo test -p timefly_worldgen --lib -- --ignored ecology_strip_timing --nocapture`.
    #[test]
    #[ignore = "timing; run optimised with --nocapture"]
    fn ecology_strip_timing() {
        let res = 1025u32;
        let n = (res * res) as usize;
        let spacing = 300_000.0 / f64::from(res - 1);
        let mut f = Field::dry(
            res,
            spacing * f64::from(res - 1),
            (0..n).map(|i| (i % 97) as f32 * 3.0).collect(),
            vec![
                [
                    BiomeClass::HotDesert as u8,
                    VegetationEra::Modern as u8,
                    0,
                    0
                ];
                n
            ],
        );
        for r in 0..res {
            let centre = 500.0 + 40.0 * (f64::from(r) / 60.0).sin();
            for c in 0..res {
                let i = (r * res + c) as usize;
                let offset = (f64::from(c) - centre) * spacing;
                if offset.abs() <= 60.0 + 3.0 * spacing {
                    f.river_mut()[i] =
                        encode_river((60.0 - offset.abs()) as f32, 0.5, 0.0, offset as f32);
                }
                if c < 40 {
                    f.water_level_m_mut()[i] = 0.0;
                    f.elevation_m_mut()[i] = -10.0;
                }
                if (f64::from(r) - 300.0).hypot(f64::from(c) - 800.0) < 30.0 {
                    f.water_level_m_mut()[i] = f.elevation_m()[i] + 2.0;
                }
            }
        }
        let mut pass = EcologyPass::new(&f);
        let mut longest = [std::time::Duration::ZERO; 3];
        loop {
            let phase = match pass.phase {
                Phase::Forward => 0,
                Phase::Backward => 1,
                Phase::Bytes => 2,
                Phase::Done => break,
            };
            let t = std::time::Instant::now();
            pass.step(&mut f, 16);
            longest[phase] = longest[phase].max(t.elapsed());
        }
        println!(
            "16-row strips of 1,025 texels, longest: forward {:?}, backward {:?}, bytes {:?}",
            longest[0], longest[1], longest[2]
        );
    }

    /// A painted canal down [`flat`]'s centre column to the middle row, in the pieces a region
    /// hands over.
    fn painted_canal(fields_m: f64, state: canals::State) -> canals::Piece {
        canals::Piece {
            reach: "a-canal".into(),
            look: canals::Look {
                state,
                width_m: 15.0,
                depth_m: 2.0,
                level_m: None,
                embanked: false,
                painted: true,
                fields_m,
                caption: String::new(),
            },
            points: vec![DVec2::new(10.0, -9_000.0), DVec2::new(10.0, 0.0)],
            half_widths: Vec::new(),
        }
    }

    /// A desert canal that waters fields greens its banks and draws the fields to them, as far
    /// as it runs; a dry one, or one that waters none, leaves the field as it was. Strips are
    /// invisible, and the water fade (for drawn water) doesn't change.
    #[test]
    fn a_painted_canal_waters_the_fields_beside_it() {
        let run = |piece: Option<canals::Piece>, rows: u32| {
            let mut f = flat(BiomeClass::HotDesert, VegetationEra::Modern, 0);
            let mut pass = EcologyPass::new(&f).with_canals(&f, piece.as_slice());
            while !pass.step(&mut f, rows) {}
            let farm = pass.take_farm_water();
            (f, farm)
        };
        let (bare, no_pull) = run(None, u32::MAX);
        for piece in [
            painted_canal(0.0, canals::State::Water),
            painted_canal(2_000.0, canals::State::Dry),
        ] {
            let (f, farm) = run(Some(piece), u32::MAX);
            assert_eq!(f.ecology(), bare.ecology());
            assert_eq!(farm, no_pull);
        }
        let canal = painted_canal(2_000.0, canals::State::Water);
        let (f, farm) = run(Some(canal.clone()), u32::MAX);
        assert_ne!(farm, no_pull);
        let green = |row: u32, col: u32| f.ecology()[(row * RES + col) as usize][ECOLOGY_RIPARIAN];
        let mid = RES / 2;
        assert!(green(20, mid) > 240, "{}", green(20, mid));
        let across: Vec<u8> = (mid..RES).map(|c| green(20, c)).collect();
        assert!(across.windows(2).all(|w| w[1] <= w[0]), "{across:?}");
        assert_eq!(green(20, mid + 25), 0, "past half the fields' reach");
        assert_eq!(green(RES - 1, mid), 0, "past the canal's end");
        for (a, b) in f.ecology().iter().zip(bare.ecology()) {
            assert_eq!(a[ECOLOGY_WATER_FADE], b[ECOLOGY_WATER_FADE]);
        }
        for rows in [1, 7, 64] {
            let (strips, strip_farm) = run(Some(canal.clone()), rows);
            assert_eq!(strips.ecology(), f.ecology(), "strips of {rows}");
            assert_eq!(strip_farm, farm, "strips of {rows}");
        }
    }

    /// Beside a river, a canal's own narrower band only adds to what the river waters: nothing
    /// between the two grows drier for it (Cairo's Khalij runs along the Nile's flats).
    #[test]
    fn a_painted_canal_dries_nothing_a_river_waters() {
        let river = || river_field(BiomeClass::HotDesert, VegetationEra::Modern, 300.0);
        let mut bare = river();
        ecology_pass(&mut bare);
        let mut f = river();
        let canal = painted_canal(1_000.0, canals::State::Water);
        let mut pass = EcologyPass::new(&f).with_canals(
            &f,
            &[canals::Piece {
                points: vec![DVec2::new(2_500.0, -9_000.0), DVec2::new(2_500.0, 9_000.0)],
                ..canal
            }],
        );
        while !pass.step(&mut f, 64) {}
        let green =
            |f: &Field| -> Vec<u8> { f.ecology().iter().map(|e| e[ECOLOGY_RIPARIAN]).collect() };
        let (with, without) = (green(&f), green(&bare));
        assert!(with.iter().zip(&without).all(|(a, b)| a >= b));
        assert!(with.iter().zip(&without).any(|(a, b)| a > b));
    }

    /// The pass keeps the continent byte (set at texel time) and gives the same bytes for any
    /// strip size.
    #[test]
    fn strips_are_invisible_and_keep_the_continent() {
        let mut whole = river_field(BiomeClass::HotDesert, VegetationEra::Modern, 100.0);
        for (i, e) in whole.ecology_mut().iter_mut().enumerate() {
            e[ECOLOGY_CONTINENT] = (i % 6) as u8;
        }
        let base = whole.clone();
        ecology_pass(&mut whole);
        assert!(
            whole
                .ecology()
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
            assert_eq!(f.ecology(), whole.ecology(), "strips of {rows}");
        }
    }
}
