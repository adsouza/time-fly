//! Annual evaporation on low land draining into a floodplain. Estimate the
//! receiving channel from upstream land runoff before charging any losses.
//! Each land cell contributes to at most one channel, and mapped lakes keep
//! their own water balance.
use std::collections::HashMap;

use super::climate::{Climate, ClimateTable, SECONDS_PER_YEAR};
use super::{CubeLattice, HydroGraph, Routed, receiver_of};

const NO_CHANNEL: u32 = u32::MAX;
const MIN_FLOW: f32 = 60.0;
/// Calibrated against the western White Nile swamp outlet. The resulting
/// annual wet fraction cannot exceed the available land area.
const MAX_INUNDATION_WEIGHT: f64 = 1.25;

#[derive(Default)]
pub(super) struct Floodplains {
    // Before the downstream walk, each entry holds the bits of provisional
    // discharge. In downstream-first order we replace it with a receiver ID.
    slots: Vec<u32>,
    step: usize,
    demand: HashMap<u32, f32>,
}

impl Floodplains {
    /// As water recedes, inundation contracts below the channel-forming flow.
    pub fn loss(&self, v: u32, q: f32) -> f32 {
        self.demand.get(&v).copied().unwrap_or(0.0) * (q / MIN_FLOW).clamp(0.0, 1.0)
    }

    pub fn bytes(&self) -> usize {
        4 * self.slots.capacity() + 12 * self.demand.capacity()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        lattice: &CubeLattice,
        routed: &Routed,
        own: &[f32],
        blocked: impl Fn(u32) -> bool,
        climate: impl Fn(u32) -> Climate,
        table: &ClimateTable,
        budget: u32,
    ) -> (bool, u32) {
        let count = routed.order.len();
        if self.slots.is_empty() && count > 0 {
            self.slots = vec![0; own.len()];
        }
        let end = (self.step + budget as usize).min(2 * count);
        let used = (end - self.step) as u32;
        while self.step < end {
            let k = self.step;
            self.step += 1;
            if k < count {
                let v = routed.order[count - 1 - k];
                let flow = f32::from_bits(self.slots[v as usize]) + own[v as usize];
                self.slots[v as usize] = flow.to_bits();
                if let Some(to) = receiver_of(lattice, routed, v) {
                    let slot = &mut self.slots[to as usize];
                    *slot = (f32::from_bits(*slot) + flow).to_bits();
                }
                continue;
            }
            let v = routed.order[k - count];
            let i = v as usize;
            let flow = f32::from_bits(self.slots[i]);
            self.slots[i] = NO_CHANNEL;
            if blocked(v) {
                continue;
            }
            let Some(to) = receiver_of(lattice, routed, v) else {
                continue;
            };
            if routed.ocean[to as usize] {
                continue;
            }
            let target = if flow >= MIN_FLOW {
                v
            } else {
                self.slots[to as usize]
            };
            self.slots[i] = target;
            if target == NO_CHANNEL {
                continue;
            }
            let z = &routed.elevation_m;
            let height = (z[i] - z[target as usize]).max(0.);
            if height >= 12. {
                continue;
            }
            let Some(exit) = receiver_of(lattice, routed, target) else {
                continue;
            };
            let length = lattice.distance_m(target, exit);
            let slope = f64::from((z[target as usize] - z[exit as usize]).abs()) / length;
            let distance = lattice.distance_m(v, target);
            if slope >= 0.001 || distance >= 60_000. {
                continue;
            }
            let c = climate(v);
            let rain = ((c.precip_mm - 400.) / 300.).clamp(0., 1.);
            if rain == 0. {
                continue;
            }
            // Two cells on cardinal axes and one on diagonals at the modern
            // 10 km spacing. Reproject face-plane offsets across cube seams.
            let (face, col, row) = lattice.face_col_row(v);
            let stride = (10_200.0 / lattice.mean_spacing_m()).round().max(1.0) as i64;
            let mut heights = [0.0; 8];
            for (h, (dc, dr)) in heights.iter_mut().zip(super::lattice::NEIGHBOUR_STEPS) {
                let offset = if dc == 0 || dr == 0 {
                    2 * stride
                } else {
                    stride
                };
                let c = i64::from(col) + i64::from(dc) * offset;
                let r = i64::from(row) + i64::from(dr) * offset;
                let n = i64::from(lattice.n);
                let cell = if (0..n).contains(&c) && (0..n).contains(&r) {
                    lattice.node(face, c as u32, r as u32)
                } else {
                    let (f, c, r) = crate::cube::texel_beyond(face, c, r, lattice.n);
                    lattice.node(f, c, r)
                };
                *h = z[cell as usize];
            }
            heights.sort_unstable_by(f32::total_cmp);
            let relief = heights[6] - heights[1];
            if relief >= 30. {
                continue;
            }
            let fraction = f64::from(rain * (1. - height / 12.) * (1. - relief / 30.))
                * (1. - distance / 60_000.)
                * (1. - slope / 0.001);
            let area = lattice.area_m2(v);
            let net =
                f64::from(table.channel_water_deficit_mm(c)) * 0.001 * area / SECONDS_PER_YEAR;
            let paid = if flow >= 20. {
                let reach_len = lattice.distance_m(v, to);
                f64::from(table.reach_loss_m3s(
                    c,
                    flow,
                    reach_len,
                    f64::from(z[i] - z[to as usize]),
                    area,
                ))
            } else {
                0.
            };
            let extra = (net + f64::from(own[i]) - paid).max(0.0)
                * (fraction * MAX_INUNDATION_WEIGHT).min(1.0);
            if extra > 0. {
                *self.demand.entry(target).or_default() += extra as f32;
            }
        }
        let done = end == count * 2;
        if done {
            self.slots = Vec::new();
        }
        (done, used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evaporating_area_contracts_with_dwindling_flow() {
        let mut plain = Floodplains::default();
        plain.demand.insert(42, 12.);
        assert_eq!(plain.loss(42, 120.), 12.);
        assert_eq!(plain.loss(42, 30.), 6.);
        assert_eq!(plain.loss(42, 0.), 0.);
        assert_eq!(plain.loss(41, 100.), 0.);
    }
}
