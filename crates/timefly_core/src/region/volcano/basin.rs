//! Lake masks use a common site frame even when the seed is outside the
//! requested region. Reuse by active feature set, never by arbitrary age.
use super::{YearsBp, smoothstep};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, VecDeque},
    sync::OnceLock,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Landform {
    pub kind: Shape,
    pub from_years_ago: f64,
    pub until_years_ago: Option<f64>,
    #[serde(default)]
    pub center_m: [f64; 2],
    pub radius_m: f64,
    pub extent_m: f64,
    pub rim_m: f64,
    #[serde(default)]
    pub depth_m: f64,
    pub aspect: Option<f64>,
    #[serde(default)]
    pub bearing_deg: f64,
    pub lake_m: Option<f64>,
    #[serde(default)]
    pub water_colours: Vec<WaterColour>,
    pub seed_m: Option<[f64; 2]>,
    #[serde(skip)]
    masks: OnceLock<BTreeMap<u64, OnceLock<Mask>>>,
}

#[derive(Deserialize)]
pub(super) struct WaterColour {
    pub through_years_ago: f64,
    pub linear_rgb: [f32; 3],
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(super) enum Shape {
    Caldera,
    Cone,
    Dome,
    Crater,
    Column,
    Dike,
}

impl Landform {
    pub fn active(&self, age: YearsBp) -> bool {
        age.0 <= self.from_years_ago && age.0 > self.until_years_ago.unwrap_or(-1.)
    }
    pub fn validate(&self) {
        assert!(self.radius_m >= 0. && self.extent_m > self.radius_m && self.depth_m >= 0.);
        assert!(
            self.aspect.unwrap_or(1.) >= 1.
                && self.from_years_ago > self.until_years_ago.unwrap_or(-1.)
        );
        if let Some(level) = self.lake_m {
            assert!(
                self.kind == Shape::Caldera
                    && self.rim_m - self.depth_m < level
                    && level < self.rim_m
            );
        }
    }
    fn distance(&self, x: f64, z: f64) -> f64 {
        let [cx, cz] = self.center_m;
        let (sin, cos) = self.bearing_deg.to_radians().sin_cos();
        let along = (x - cx) * sin - (z - cz) * cos;
        let across = (x - cx) * cos + (z - cz) * sin;
        if self.kind == Shape::Dike {
            return across.hypot((along.abs() - self.extent_m).max(0.));
        }
        along.hypot(across * self.aspect.unwrap_or(1.))
    }
    fn bed(&self, x: f64, z: f64, h: f64) -> f64 {
        let d = self.distance(x, z);
        if self.kind == Shape::Dike {
            return h + self.rim_m * (1. - smoothstep(0., self.radius_m, d));
        }
        if d >= self.extent_m {
            return h;
        }
        if d < self.radius_m {
            let wall = if self.kind == Shape::Caldera {
                0.6
            } else {
                0.32
            };
            return self.rim_m - self.depth_m * (1. - smoothstep(wall, 1., d / self.radius_m));
        }
        let f = (d - self.radius_m) / (self.extent_m - self.radius_m);
        let weight = match self.kind {
            Shape::Dome => (1. - f * f).sqrt(),
            Shape::Column => 1. - smoothstep(0., 1., f),
            _ => 1. - f,
        };
        self.rim_m * weight + h * (1. - weight)
    }
}

struct Mask {
    n: usize,
    step: f64,
    center: [f64; 2],
    wet: Vec<bool>,
}
impl Mask {
    fn index(&self, x: f64, z: f64) -> Option<usize> {
        let i = ((x - self.center[0]) / self.step).round() as isize + (self.n / 2) as isize;
        let j = ((z - self.center[1]) / self.step).round() as isize + (self.n / 2) as isize;
        if i < 0 || j < 0 || i >= self.n as isize || j >= self.n as isize {
            return None;
        }
        Some(j as usize * self.n + i as usize)
    }
    fn flood(
        center: [f64; 2],
        radius: f64,
        seed: [f64; 2],
        below: impl Fn(f64, f64) -> bool,
    ) -> Self {
        let half = (radius / 25.).ceil().clamp(64., 384.) as usize;
        let n = 2 * half + 1;
        let step = radius / half as f64;
        let point = |k: usize| {
            (
                center[0] + (k % n) as f64 * step - radius,
                center[1] + (k / n) as f64 * step - radius,
            )
        };
        let mut out = Self {
            n,
            step,
            center,
            wet: vec![false; n * n],
        };
        let Some(start) = out.index(seed[0], seed[1]) else {
            return out;
        };
        let mut queue = VecDeque::new();
        let (x, z) = point(start);
        if below(x, z) {
            out.wet[start] = true;
            queue.push_back(start);
        }
        while let Some(i) = queue.pop_front() {
            let (x, z) = point(i);
            for j in [i.wrapping_sub(1), i + 1, i.wrapping_sub(n), i + n] {
                if j >= n * n || out.wet[j] || (i % n).abs_diff(j % n) > 1 {
                    continue;
                }
                let (u, v) = point(j);
                // An unresolved ridge between adjacent wet cell centres blocks passage.
                if below(u, v) && below((u + x) * 0.5, (v + z) * 0.5) {
                    out.wet[j] = true;
                    queue.push_back(j);
                }
            }
        }
        out
    }
}

pub(super) fn apply(
    forms: &[Landform],
    age: YearsBp,
    x: f64,
    z: f64,
    base: f64,
) -> (f64, Option<f64>) {
    let mut bed = base;
    let mut basin = None;
    let mut key = 0_u64;
    for (i, f) in forms.iter().enumerate() {
        if !f.active(age) {
            continue;
        }
        key |= 1 << i;
        bed = f.bed(x, z, bed);
        if f.kind == Shape::Caldera && f.distance(x, z) < f.radius_m {
            basin = Some(i);
        }
    }
    let Some(i) = basin else { return (bed, None) };
    let f = &forms[i];
    let Some(level) = f.lake_m.filter(|l| bed < *l) else {
        return (bed, None);
    };
    // At each inclusive birth or exclusive end, the younger interval takes
    // effect. Enumerate those finite states once, then build each mask lazily.
    let masks = f.masks.get_or_init(|| {
        forms
            .iter()
            .flat_map(|g| [g.from_years_ago, g.until_years_ago.unwrap_or(0.)])
            .filter(|&t| f.active(YearsBp(t)))
            .map(|t| {
                let bits = forms
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| g.active(YearsBp(t)))
                    .fold(0_u64, |bits, (j, _)| bits | (1 << j));
                (bits, OnceLock::new())
            })
            .collect()
    });
    let mask = masks[&key].get_or_init(|| {
        Mask::flood(
            f.center_m,
            f.radius_m,
            f.seed_m.unwrap_or(f.center_m),
            |u, v| {
                if f.distance(u, v) >= f.radius_m {
                    return false;
                }
                forms[i..]
                    .iter()
                    .filter(|g| g.active(age))
                    .fold(f.rim_m, |h, g| g.bed(u, v, h))
                    < level
            },
        )
    });
    (
        bed,
        mask.index(x, z).filter(|&k| mask.wet[k]).map(|_| level),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lake_water_stays_connected() {
        for open in [false, true] {
            let mask = Mask::flood([0., 0.], 2000., [-900., 0.], |x, z| {
                (x.abs() > 60. || (open && z.abs() < 20.)) && (x + 600.).hypot(z) > 100.
            });
            let wet = |x, z| mask.wet[mask.index(x, z).unwrap()];
            assert!(wet(-900., 0.));
            assert!(!wet(-600., 0.));
            assert_eq!(wet(900., 0.), open);
        }
    }

    /// A basin's cells are 25 m where its size allows, so a gap in a wall shows at that scale,
    /// and the mask reaches the whole of its radius and no farther.
    #[test]
    fn a_basins_mask_is_fine_and_covers_its_radius() {
        let mask = Mask::flood([500., -300.], 5000., [500., -300.], |_, _| true);
        assert_eq!((mask.n, mask.step), (401, 25.));
        assert!(mask.wet.iter().all(|&w| w));
        for (x, z, inside) in [
            (5499., -300., true),
            (-4499., -300., true),
            (500., 4699., true),
            (500., -5299., true),
            (5520., -300., false),
            (500., -5320., false),
        ] {
            assert_eq!(mask.index(x, z).is_some(), inside, "{x} {z}");
        }
        assert_eq!(Mask::flood([0., 0.], 100., [0., 0.], |_, _| true).n, 129);
        assert_eq!(
            Mask::flood([0., 0.], 90_000., [0., 0.], |_, _| false).n,
            769
        );
    }
}
