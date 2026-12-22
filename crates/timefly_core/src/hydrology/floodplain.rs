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

    /// A row of three nodes on a flat face, `a` draining to `t` (a river) and `t` to `exit`.
    fn chain(lattice: &CubeLattice) -> ([u32; 3], Routed) {
        use crate::hydrology::HydroGraph;
        use crate::hydrology::route::{NO_BASIN, RECEIVER_NONE};
        let mid = lattice.n / 2;
        let [a, t, exit] =
            [0, 1, 2].map(|k| lattice.node(crate::cube::CubeFace::PosX, mid + k, mid));
        let count = lattice.len() as usize;
        let mut receiver = vec![RECEIVER_NONE; count];
        for (from, to) in [(a, t), (t, exit)] {
            let k = lattice.neighbours(from).iter().position(|n| *n == Some(to));
            receiver[from as usize] = k.unwrap() as u8;
        }
        let mut z = vec![100.0; count];
        z[a as usize] = 103.0;
        z[exit as usize] = 96.0;
        let routed = Routed {
            filled_m: z.clone(),
            elevation_m: z,
            ocean: vec![false; count],
            receiver,
            order: vec![exit, t, a],
            basins: vec![],
            basin_of: vec![NO_BASIN; count],
            held: vec![],
            submerged: vec![],
            blocked: vec![],
        };
        ([a, t, exit], routed)
    }

    /// Low, flat, watered land beside a river adds its evaporation to the river, less with its
    /// height over it, its relief, its distance and the river's slope, and none in a dry climate,
    /// high above the river, off the sea's own outlet or where the rain outdoes the evaporation.
    #[test]
    fn low_land_beside_a_river_adds_its_evaporation() {
        let lattice = CubeLattice { n: 320 };
        let table = crate::testkit::shipped_table();
        let ([a, t, exit], routed) = chain(&lattice);
        let mut own = vec![0.0; routed.elevation_m.len()];
        own[a as usize] = 10.0;
        own[t as usize] = 70.0;
        let hot = Climate {
            temp_c: 27.0,
            precip_mm: 550.0,
        };
        let desert = Climate {
            precip_mm: 100.0,
            ..hot
        };
        // The demand on the river, the land climate `c` at `a` and a desert along the river.
        let demand = |routed: &Routed, own: &[f32], c: Climate, budget: u32| {
            let mut plain = Floodplains::default();
            let climate = |v| if v == a { c } else { desert };
            let mut used = 0;
            loop {
                let (done, n) =
                    plain.step(&lattice, routed, own, |_| false, climate, &table, budget);
                used += n;
                if done {
                    break;
                }
            }
            assert_eq!(used, 6, "each node once up and once down");
            assert!(plain.demand.keys().all(|&v| v == t), "{:?}", plain.demand);
            plain.demand.get(&t).copied()
        };
        let d = lattice.distance_m(a, t);
        assert!(d < 45_000.0, "{d}");
        let slope = 4.0 / lattice.distance_m(t, exit);
        let area = lattice.area_m2(a);
        let deficit_m3s =
            f64::from(table.channel_water_deficit_mm(hot)) / 1e3 * area / SECONDS_PER_YEAR;
        assert!(deficit_m3s > 1.0, "{deficit_m3s}");
        // Half the rain's ramp (400 to 700 mm), three of the twelve metres up.
        let wet = 0.5 * (1.0 - 3.0 / 12.0) * (1.0 - d / 60_000.0) * (1.0 - slope / 0.001);
        let want = (deficit_m3s + 10.0) * wet * MAX_INUNDATION_WEIGHT;
        let got = f64::from(demand(&routed, &own, hot, 100).unwrap());
        assert!((got - want).abs() < 1e-3 * want, "{got} for {want}");
        assert_eq!(demand(&routed, &own, hot, 1).map(f64::from), Some(got));
        // Two of the eight cells round it 15 m higher: half the relief it bears.
        let mut hilly = routed.clone();
        let (face, col, row) = lattice.face_col_row(a);
        for (dc, dr) in [(0, 2), (0, -2)] {
            let v = lattice.node(face, col, row.checked_add_signed(dr).unwrap() + dc);
            hilly.elevation_m[v as usize] += 15.0;
        }
        let half = f64::from(demand(&hilly, &own, hot, 100).unwrap());
        assert!((half - got / 2.0).abs() < 1e-3 * got, "{half} of {got}");
        // A river's own cell pays its losses along the reach first.
        let paid = |q: f32| {
            let mut own = own.clone();
            own[a as usize] = q;
            let reach = table.reach_loss_m3s(hot, q, d, 3.0, area);
            let extra = f64::from(demand(&routed, &own, hot, 100).unwrap_or(0.0));
            (
                extra,
                (deficit_m3s + f64::from(q - reach)) * wet * MAX_INUNDATION_WEIGHT,
            )
        };
        let (extra, want) = paid(30.0);
        assert!((extra - want).abs() < 1e-3 * want, "{extra} for {want}");
        // Nothing where it is dry, high up, or wetter than it evaporates.
        assert_eq!(demand(&routed, &own, desert, 100), None);
        let mut high = routed.clone();
        high.elevation_m[a as usize] = 112.0;
        assert_eq!(demand(&high, &own, hot, 100), None);
        let rainforest = Climate {
            precip_mm: 9_000.0,
            ..hot
        };
        assert_eq!(demand(&routed, &own, rainforest, 100), None);
        let mut coast = routed.clone();
        coast.ocean[t as usize] = true;
        coast.receiver[t as usize] = crate::hydrology::route::RECEIVER_NONE;
        coast.order = vec![exit, a, t];
        assert_eq!(demand(&coast, &own, hot, 100), None);
    }
}
