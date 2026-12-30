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
    if (cenozoic::BASE..modern::BASE).contains(&kind) {
        return match cenozoic::ALL[kind - cenozoic::BASE] {
            cenozoic::Species::Bison => Some((6, 15, 5.6)),
            cenozoic::Species::Yak => Some((4, 10, 5.4)),
            cenozoic::Species::Muskox => Some((5, 12, 4.2)),
            _ => None,
        };
    }
    Some(match *modern::ALL.get(kind.checked_sub(modern::BASE)?)? {
        Llama => (3, 7, 2.8),
        Ostrich => (2, 5, 2.5),
        Emu => (2, 5, 2.2),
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
/// A herd being gathered round its leader at `at`: its model, animal, the leader's heading and
/// the gap kept between members.
struct Herd {
    kind: usize,
    animal: Option<modern::Animal>,
    at: DVec3,
    yaw: f32,
    gap: f64,
}

impl Herd {
    /// Whether `pos` keeps the gap from every animal in the `crowd`.
    fn free(&self, crowd: &[DVec2], pos: DVec2) -> bool {
        crowd
            .iter()
            .all(|p| pos.distance_squared(*p) > self.gap * self.gap)
    }
}

/// The scale of a herd's next member, `count` being stood already: an elephant's first calf,
/// a lion's, roo's, zebra's or llama's second young, else an adult of a little varying size.
fn member_scale(animal: Option<modern::Animal>, count: usize, id: u32) -> f32 {
    if animal == Some(Elephant) && count == 1 {
        0.53
    } else if count == 2 && matches!(animal, Some(Lion | Roo | Zebra | Llama)) {
        0.65
    } else if animal == Some(Zebra) {
        // 1.27 to 1.4 m tall (Wikipedia, "Plains zebra").
        0.93 + (id % 91) as f32 * 0.001
    } else {
        0.84 + (id % 151) as f32 * 0.001
    }
}

/// Half an adult's footprint (m, along and across its heading), which must stand level.
fn half_footprint(animal: Option<modern::Animal>) -> (f64, f64) {
    match animal {
        Some(Penguin) => (0.21, 0.19),
        Some(Elephant) => (1.34, 0.76),
        Some(Walrus) => (1.46, 0.57),
        Some(Llama) => (0.47, 0.21),
        Some(Emu) => (0.70, 0.38),
        Some(Roo) => (0.62, 0.32),
        Some(Zebra | Lion | Giraffe) => (0.77, 0.4),
        _ => (1.21, 0.66),
    }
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
        self.members_among(kind, at, yaw, seed, &[])
    }

    /// [`Habitat::members`] keeping clear of the animals already `stood` in the tile too, for
    /// groups that crowd one beach.
    pub fn members_among(
        &self,
        kind: usize,
        at: DVec3,
        yaw: f32,
        seed: u32,
        stood: &[DVec2],
    ) -> Vec<(usize, DVec3, f32, f32, u32)> {
        let Some((lo, hi, gap)) = group(kind) else {
            return Vec::new();
        };
        let n = lo + mix(seed) as usize % (hi - lo + 1);
        let animal = kind
            .checked_sub(modern::BASE)
            .and_then(|i| modern::ALL.get(i))
            .copied();
        let herd = Herd {
            kind,
            animal,
            at,
            yaw,
            gap,
        };
        let mut out = Vec::with_capacity(n - 1);
        let mut taken = 1;
        let mut crowd = stood.to_vec();
        crowd.push(at.xz());
        for i in 1..=n * 6 {
            if taken >= n {
                break;
            }
            let id = mix(seed.wrapping_add(i as u32));
            let member = if animal == Some(Giraffe) && i <= 4 {
                self.browsing(&herd, &crowd, id)
            } else {
                None
            };
            if let Some(m) = member.or_else(|| self.companion(&herd, &crowd, taken, i, id)) {
                taken += 1;
                crowd.push(m.1.xz());
                out.push(m);
            }
        }
        out
    }

    /// A giraffe browsing a reachable crown within 19 m of the leader, clear of the others.
    fn browsing(
        &self,
        herd: &Herd,
        crowd: &[DVec2],
        id: u32,
    ) -> Option<(usize, DVec3, f32, f32, u32)> {
        let (p, heading) = modern::browse(
            Giraffe,
            self.view,
            self.forest,
            self.centre,
            self.trees,
            |x, z| {
                let pos = DVec2::new(x, z);
                !herd.free(crowd, pos)
                    || pos.distance_squared(herd.at.xz()) > 19. * 19.
                    || (self.cleared)(x, z)
            },
        )?;
        Some((herd.kind, p, heading, 1., id))
    }

    /// The `i`th try at a companion, the herd's `taken`th, on a spiral round the leader: in the
    /// tile, clear of the `crowd`, on dry level ground (penguins and walruses may stand by water) with room ahead.
    /// A companion can stand watch when there isn't a second reachable crown.
    fn companion(
        &self,
        herd: &Herd,
        crowd: &[DVec2],
        taken: usize,
        i: usize,
        id: u32,
    ) -> Option<(usize, DVec3, f32, f32, u32)> {
        let angle = f64::from(herd.yaw) + 2.399963 * i as f64 + f64::from(id % 100) * 0.004;
        let distance = herd.gap * (1.08 + ((i - 1) as f64 * 0.31).sqrt() * 0.64);
        let p = herd.at.xz() + DVec2::from_angle(angle) * distance;
        if (p - self.centre).abs().max_element() > class_tile_m(SizeClass::Shrub) * 0.5 - 5.
            || !herd.free(crowd, p)
        {
            return None;
        }
        let h = self.ground(p);
        let polar = matches!(herd.animal, Some(Penguin | Walrus));
        if !self.dry(p, h) || (!polar && near_drawn_water(self.view.grid, p.x, p.y)) {
            return None;
        }
        let heading = herd.yaw + ((id >> 8) % 1000) as f32 * 0.0024 - 1.2;
        let axis = (Quat::from_rotation_y(heading) * Vec3::X).as_dvec3().xz();
        if clearance(p, axis, herd.kind, self.trees) < 1.6 {
            return None;
        }
        let scale = member_scale(herd.animal, taken, id);
        let (x, z) = half_footprint(herd.animal);
        let level = [-x, x].into_iter().all(|a| {
            [-z, z].into_iter().all(|b| {
                let point = p + (axis * a + axis.perp() * b) * f64::from(scale);
                let y = self.ground(point);
                (y - h).abs() < 0.1 * f64::from(scale) && self.dry(point, y)
            })
        });
        if !level {
            return None;
        }
        let model = match herd.animal {
            Some(Lion) => LIONESS,
            _ => herd.kind,
        };
        Some((model, DVec3::new(p.x, h, p.y), heading, scale, id))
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
        for kind in [
            Zebra, Elephant, Giraffe, Roo, Penguin, Walrus, Lion, Llama, Emu,
        ]
        .map(|s| modern::BASE + s as usize)
        .into_iter()
        .chain(
            [
                cenozoic::Species::Bison,
                cenozoic::Species::Yak,
                cenozoic::Species::Muskox,
            ]
            .map(|s| cenozoic::BASE + s as usize),
        ) {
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
    fn groves_and_their_animals_have_meshes() {
        for m in [bamboo::grove(), bamboo::panda(), modern::lioness()] {
            for (Painted(mesh, ..), _) in m {
                assert!(mesh.count_vertices() > 0);
            }
        }
    }

    /// A panda's bamboo: up to five clumps round it on dry level ground in its tile, none
    /// against a tree trunk.
    #[test]
    fn bamboo_clumps_stand_round_a_panda_off_the_trunks() {
        let mut v = bank(120., 0., false);
        let g = std::sync::Arc::get_mut(&mut v.grid).unwrap();
        for f in [&mut g.inner, &mut g.apron] {
            f.water_level_m_mut().fill(50.);
        }
        let land = v.land();
        let at = DVec3::Y * 120.;
        let clumps = fixture(&land).bamboo(at, 0.4, 9);
        assert_eq!(clumps.len(), 5);
        for (p, _, scale) in &clumps {
            assert!(p.xz().length() < 6.5 && (p.y - 120.).abs() < 1e-3, "{p}");
            assert!((0.7..1.25).contains(scale));
        }
        let trunks: Vec<(DVec2, f64)> = clumps.iter().map(|(p, ..)| (p.xz(), 0.5)).collect();
        let h = Habitat {
            trees: &trunks,
            ..fixture(&land)
        };
        let moved = h.bamboo(at, 0.4, 9);
        assert!(
            moved
                .iter()
                .all(|(p, ..)| !clumps.iter().any(|(q, ..)| q == p))
        );
        let flooded = Habitat {
            cleared: &|_, _| true,
            ..fixture(&land)
        };
        assert!(flooded.bamboo(at, 0.4, 9).is_empty());
    }
}
