//! A group shares its leader's tile and habitat. Space is a hard constraint,
//! so a narrow shore or a crowded wood may support fewer than the target.
use super::*;
use modern::Animal::*;
use timefly_core::{terrain::blended_water, vegetation::place::Plant};
pub const LIONESS: usize = bamboo::GROVE + 1;
pub struct Habitat<'a> {
    pub view: &'a Land<'a>,
    pub centre: DVec2,
    pub forest: &'a [Plant],
    pub trees: &'a [(DVec2, f64)],
    pub cleared: &'a dyn Fn(f64, f64) -> bool,
}
fn group(kind: usize) -> Option<(usize, usize, f64)> {
    if kind == cenozoic::BASE + cenozoic::Species::Bison as usize {
        return Some((6, 15, 5.6));
    }
    Some(match *modern::ALL.get(kind.checked_sub(modern::BASE)?)? {
        Llama => (3, 7, 2.8),
        Ostrich => (2, 5, 2.5),
        Zebra => (5, 12, 4.6),
        Elephant => (3, 7, 7.1),
        Giraffe => (2, 5, 5.7),
        Roo => (4, 10, 3.8),
        Penguin => (10, 25, 1.15),
        Walrus => (5, 12, 4.2),
        Lion => (3, 6, 4.1),
        _ => return None,
    })
}
pub fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    n ^ (n >> 16)
}
impl Habitat<'_> {
    fn ground(&self, p: DVec2) -> f64 {
        drawn_ground_m(self.view.grid, self.view.settings, p.x, p.y, 0) as f64
    }
    fn dry(&self, p: DVec2, h: f64) -> bool {
        let w = blended_water(self.view.grid, p.x, p.y);
        (w.ribbon_m < 0. || h > f64::from(w.level_m)) && !(self.cleared)(p.x, p.y)
    }
    pub fn members(
        &self,
        kind: usize,
        at: DVec3,
        yaw: f32,
        seed: u32,
    ) -> Vec<(usize, DVec3, f32, f32, u32)> {
        let Some((lo, hi, gap)) = group(kind) else {
            return Vec::new();
        };
        let n = lo + mix(seed) as usize % (hi - lo + 1);
        let animal = kind
            .checked_sub(modern::BASE)
            .and_then(|i| modern::ALL.get(i))
            .copied();
        let mut out = Vec::with_capacity(n - 1);
        let mut taken = vec![at.xz()];
        let polar = matches!(animal, Some(Penguin | Walrus));
        for i in 1..=n * 6 {
            if taken.len() >= n {
                break;
            }
            let id = mix(seed.wrapping_add(i as u32));
            let free = |pos: DVec2| taken.iter().all(|p| pos.distance_squared(*p) > gap * gap);
            if animal == Some(Giraffe)
                && i <= 4
                && let Some((p, heading)) = modern::browse(
                    Giraffe,
                    self.view,
                    self.forest,
                    self.centre,
                    self.trees,
                    |x, z| {
                        let pos = DVec2::new(x, z);
                        !free(pos)
                            || pos.distance_squared(at.xz()) > 19. * 19.
                            || (self.cleared)(x, z)
                    },
                )
            {
                taken.push(p.xz());
                out.push((kind, p, heading, 1., id));
                continue;
            }
            // A companion can stand watch when there isn't a second reachable crown.
            let angle = f64::from(yaw) + 2.399963 * i as f64 + f64::from(id % 100) * 0.004;
            let distance = gap * (1.08 + ((i - 1) as f64 * 0.31).sqrt() * 0.64);
            let p = at.xz() + DVec2::from_angle(angle) * distance;
            if (p - self.centre).abs().max_element() > class_tile_m(SizeClass::Shrub) * 0.5 - 5.
                || !free(p)
            {
                continue;
            }
            let h = self.ground(p);
            if !self.dry(p, h) || (!polar && near_drawn_water(self.view.grid, p.x, p.y)) {
                continue;
            }
            let heading = yaw + ((id >> 8) % 1000) as f32 * 0.0024 - 1.2;
            let axis = (Quat::from_rotation_y(heading) * Vec3::X).as_dvec3().xz();
            if clearance(p, axis, kind, self.trees) < 1.6 {
                continue;
            }
            let scale = if animal == Some(Elephant) && taken.len() == 1 {
                0.53
            } else if taken.len() == 2 && matches!(animal, Some(Lion | Roo | Zebra | Llama)) {
                0.65
            } else {
                0.84 + (id % 151) as f32 * 0.001
            };
            let (x, z) = match animal {
                Some(Penguin) => (0.21, 0.19),
                Some(Elephant) => (1.34, 0.76),
                Some(Walrus) => (1.46, 0.57),
                Some(Llama) => (0.47, 0.21),
                Some(Roo) => (0.62, 0.32),
                Some(Zebra | Lion | Giraffe) => (0.77, 0.4),
                _ => (1.21, 0.66),
            };
            if ![-x, x].into_iter().all(|a| {
                [-z, z].into_iter().all(|b| {
                    let point = p + (axis * a + axis.perp() * b) * f64::from(scale);
                    let y = self.ground(point);
                    (y - h).abs() < 0.1 * f64::from(scale) && self.dry(point, y)
                })
            }) {
                continue;
            }
            let model = match animal {
                Some(Lion) => LIONESS,
                Some(Zebra) if id & 4 != 0 => drinking::BASE + 1,
                _ => kind,
            };
            taken.push(p);
            out.push((model, DVec3::new(p.x, h, p.y), heading, scale, id));
        }
        out
    }
    pub fn bamboo(&self, at: DVec3, yaw: f32, seed: u32) -> Vec<(DVec3, f32, f32)> {
        let mut clumps = Vec::new();
        for i in 0..12 {
            let id = mix(seed.wrapping_add(i));
            let angle = f64::from(yaw) + 1.22 + f64::from(i % 6) * 0.76;
            let p = at.xz() + DVec2::from_angle(-angle) * (2.1 + 2.1 * f64::from(i / 6));
            if (p - self.centre).abs().max_element() > 29.
                || self.trees.iter().any(|(t, r)| t.distance(p) < r + 0.88)
            {
                continue;
            }
            let h = self.ground(p);
            if !self.dry(p, h)
                || [DVec2::X, DVec2::Y]
                    .into_iter()
                    .any(|d| (self.ground(p + d * 0.55) - h).abs() > 0.14)
            {
                continue;
            }
            clumps.push((
                DVec3::new(p.x, h, p.y),
                (id % 628) as f32 * 0.01,
                0.71 + ((id >> 12) % 50) as f32 * 0.01,
            ));
            if clumps.len() == 5 {
                break;
            }
        }
        clumps
    }
}

/// The `i`th herd member's heading on the ground: the first keeps `yaw`, the rest turn up to
/// about 20° either way.
pub fn heading(yaw: f32, i: usize) -> DVec3 {
    let turn = if i == 0 {
        0.0
    } else {
        ((i * 37) % 7) as f32 * 0.12 - 0.36
    };
    (Quat::from_rotation_y(yaw + turn) * Vec3::X).as_dvec3()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::bank;
    use timefly_core::region::grid::SURFACE_SHORE;
    fn fixture<'a>(v: &'a Land<'a>) -> Habitat<'a> {
        Habitat {
            view: v,
            centre: DVec2::ZERO,
            forest: &[],
            trees: &[],
            cleared: &|_, _| false,
        }
    }
    #[test]
    fn herd_targets_and_spacing() {
        let mut v = bank(120., 0., false);
        let g = std::sync::Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(50.);
        }
        let land = v.land();
        let h = fixture(&land);
        let at = DVec3::Y * 120.;
        for kind in [Zebra, Elephant, Giraffe, Roo, Penguin, Walrus, Lion, Llama]
            .map(|s| modern::BASE + s as usize)
            .into_iter()
            .chain([cenozoic::BASE + cenozoic::Species::Bison as usize])
        {
            let (lo, hi, gap) = group(kind).unwrap();
            for seed in 0..16 {
                let herd = h.members(kind, at, 0., seed);
                assert_eq!(
                    herd.len() + 1,
                    lo + mix(seed) as usize % (hi - lo + 1),
                    "kind {kind}"
                );
                for (i, (_, p, _, _, _)) in herd.iter().enumerate() {
                    assert!(
                        p.distance(at) > gap && herd[..i].iter().all(|m| m.1.distance(*p) > gap)
                    );
                }
                if kind == modern::BASE + Elephant as usize {
                    assert!(herd[0].3 < 0.6);
                }
            }
        }
        let blocked = Habitat {
            cleared: &|_, _| true,
            ..h
        };
        assert!(
            blocked
                .members(modern::BASE + Zebra as usize, at, 0., 1)
                .is_empty()
        );
    }
    #[test]
    fn bamboo_and_coastal_groves() {
        for m in [
            bamboo::grove(),
            bamboo::panda(),
            mangroves::model(),
            modern::lioness(),
        ] {
            for (Painted(mesh, ..), _) in m {
                assert!(mesh.count_vertices() > 0);
            }
        }
        let mut v = bank(0., 0.002, false);
        assert!(mangroves::sites(&fixture(&v.land()), 42).is_empty());
        let g = std::sync::Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            for s in f.surface_mut() {
                s[3] = SURFACE_SHORE;
            }
        }
        assert!(!mangroves::sites(&fixture(&v.land()), 42).is_empty());
        let g = std::sync::Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(5.);
        }
        assert!(mangroves::sites(&fixture(&v.land()), 42).is_empty());
    }
}
