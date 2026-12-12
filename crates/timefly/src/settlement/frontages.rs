//! Put generated lots and block masses on the active mapped street frontage before
//! water fitting. Source buildings, designed city plans and grade-separated roads retain
//! their own geometry.
use bevy::math::DVec2;
use std::collections::HashMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
use timefly_core::{
    region::frame::FrameBasis,
    settlement::{
        Building, Layout, Site, SiteCarry, SiteOrigin, Style,
        layout::{FORM_MOUND, FORM_PALISADE, FORM_SPHERE, OrientedRect},
        survey::{MappedBlocks, SurveyGround},
    },
};

const CELL: f64 = 64.;
const FRONT_YARD: f64 = 19.;
const SETBACK: f64 = 1.;
#[derive(Debug, Clone, Copy)]
struct Street {
    a: DVec2,
    b: DVec2,
    half: f64,
    id: u64,
}

#[derive(Debug, Clone, Default)]
pub(super) struct StreetFrontages {
    streets: Vec<Street>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}
fn cells(a: DVec2, b: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let lo = (a.min(b) / CELL).floor().as_ivec2();
    let hi = (a.max(b) / CELL).floor().as_ivec2();
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |y| (x, y)))
}

impl StreetFrontages {
    pub fn insert(&mut self, id: u64, a: DVec2, b: DVec2, half: f64) {
        if a.distance_squared(b) < 0.01 {
            return;
        }
        let slot = self.streets.len();
        self.streets.push(Street { a, b, half, id });
        for cell in cells(a.min(b) - half, b.max(a) + half) {
            self.cells.entry(cell).or_default().push(slot);
        }
    }

    /// Surface streets in the district, once per segment even across index cells.
    pub(super) fn nearby(
        &self,
        centre: DVec2,
        radius: f64,
    ) -> impl Iterator<Item = (DVec2, DVec2, f64)> + '_ {
        let mut ids: Vec<_> = cells(centre - radius, centre + radius)
            .filter_map(|key| self.cells.get(&key))
            .flatten()
            .copied()
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|i| {
            let s = self.streets[i];
            (s.a, s.b, s.half)
        })
    }

    /// A corner can have two eligible frontages. Pick the nearest one with room for
    /// the whole footprint after its turn and setback. Preserve the source side of the street.
    fn fit(
        &self,
        original: OrientedRect,
        reservations: &SurveyGround,
        blocks: &MappedBlocks,
    ) -> Option<OrientedRect> {
        if blocks.overlaps(&original) {
            return None;
        }
        let available = |r: &OrientedRect| !reservations.overlaps(r) && !blocks.overlaps(r);
        let p = DVec2::from(original.centre);
        let reach = FRONT_YARD + original.half[0].hypot(original.half[1]);
        let mut ids = Vec::new();
        for cell in cells(p - reach, p + reach) {
            if let Some(i) = self.cells.get(&cell) {
                ids.extend_from_slice(i);
            }
        }
        ids.sort_unstable();
        ids.dedup();
        let mut options = Vec::new();
        for i in ids {
            let s = self.streets[i];
            let d = s.b - s.a;
            let len = d.length();
            let axis = d / len;
            let along = (p - s.a).dot(axis);
            // An endpoint has no frontage beyond the street. Permit only the part
            // of an end lot whose face can actually meet its last segment.
            if along < -original.half[0].min(original.half[1])
                || along > len + original.half[0].min(original.half[1])
            {
                continue;
            }
            let dist = p.distance(s.a + axis * along.clamp(0., len));
            if dist - s.half > reach {
                continue;
            }
            let yaw = (-axis.y).atan2(axis.x);
            let turn = (yaw - original.yaw + FRAC_PI_4).rem_euclid(FRAC_PI_2) - FRAC_PI_4;
            let mut lot = OrientedRect {
                yaw: original.yaw + turn,
                ..original
            };
            let side = axis.perp();
            let signed = (p - s.a).dot(side);
            let depth = lot
                .corners()
                .into_iter()
                .map(|v| (DVec2::from(v) - p).dot(side).abs())
                .fold(0., f64::max);
            if dist - s.half - depth > FRONT_YARD {
                continue;
            }
            let shift = (s.half + SETBACK + depth - signed.abs()).max(0.);
            if signed.abs() < 0.05 || shift > depth.min(11.) {
                continue;
            }
            lot.centre = (p + side * (signed.signum() * shift)).to_array();
            options.push((dist - s.half, turn.abs(), s.id, i, lot));
        }
        if options.is_empty() {
            return available(&original).then_some(original);
        }
        options.sort_unstable_by(|a, b| {
            a.0.total_cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
        });
        options.into_iter().map(|o| o.4).find(available)
    }
}

fn transformed(rect: OrientedRect, old: &OrientedRect, new: &OrientedRect) -> OrientedRect {
    let [x, z] = old.to_local(rect.centre[0], rect.centre[1]);
    let (s, c) = new.yaw.sin_cos();
    OrientedRect {
        centre: [new.centre[0] + x * c + z * s, new.centre[1] - x * s + z * c],
        yaw: rect.yaw + new.yaw - old.yaw,
        ..rect
    }
}

/// A city block and its near-detail houses get the same rigid transform. A block
/// spanning an intersection can be left out while eligible individual lots still fit.
#[derive(Clone)]
pub(super) struct StreetFit {
    pub site: Site,
    pub layout: Layout,
    carry: SiteCarry,
    masses: Vec<Building>,
    houses: Vec<Building>,
    transforms: Vec<(OrientedRect, OrientedRect)>,
    next: usize,
    occupied: SurveyGround,
    moved: SurveyGround,
}
impl StreetFit {
    pub fn eligible(site: &Site, streets: &StreetFrontages) -> bool {
        !streets.streets.is_empty()
            && !site.city
            && !matches!(site.origin, SiteOrigin::Skyline(_))
            && matches!(
                site.style,
                Style::Grid
                    | Style::Packed
                    | Style::Longhouses
                    | Style::Tell
                    | Style::Modern
                    | Style::Metro
                    | Style::Colonial
                    | Style::Medieval
                    | Style::Medina
            )
    }
    pub fn new(site: Site, mut layout: Layout, carry: SiteCarry) -> Self {
        let masses = std::mem::take(&mut layout.masses);
        let houses = std::mem::take(&mut layout.buildings);
        Self {
            site,
            layout,
            carry,
            masses,
            houses,
            transforms: Vec::new(),
            next: 0,
            occupied: SurveyGround::default(),
            moved: SurveyGround::default(),
        }
    }
    pub fn step(
        &mut self,
        survey: &super::survey::Survey,
        basis: &FrameBasis,
        budget: usize,
    ) -> bool {
        let n = self.masses.len() + self.houses.len();
        let end = (self.next + budget).min(n);
        while self.next < end {
            let i = self.next;
            self.next += 1;
            let mass = i < self.masses.len();
            let mut b = if mass {
                self.masses[i]
            } else {
                self.houses[i - self.masses.len()]
            };
            if !mass
                && (super::tiles::city_landmark(&b)
                    || matches!(b.form, FORM_MOUND | FORM_PALISADE | FORM_SPHERE))
            {
                self.layout.buildings.push(b);
                continue;
            }
            let Some(original) = self.carry.building(basis, &b).map(|v| v.footprint) else {
                continue;
            };
            let inherited = (!mass)
                .then(|| {
                    self.transforms
                        .iter()
                        .find(|(old, _)| old.contains(original.centre[0], original.centre[1], 0.02))
                })
                .flatten();
            let fit = match inherited {
                Some((old, new)) if !survey.blocks.overlaps(&original) => {
                    Some(transformed(original, old, new))
                }
                Some(_) => None,
                None => survey.streets.fit(original, &survey.ground, &survey.blocks),
            };
            let Some(fit) = fit else { continue };
            if !mass && fit == original && self.moved.overlaps(&fit) {
                continue;
            }
            if fit != original {
                if survey.ground.overlaps(&fit)
                    || survey.blocks.overlaps(&fit)
                    || (!mass && self.occupied.overlaps(&fit))
                {
                    continue;
                }
                let Some(local) = self.carry.local_footprint(basis, &fit) else {
                    continue;
                };
                b.footprint = local;
                if mass {
                    self.transforms.push((original, fit));
                }
            }
            if mass {
                self.layout.masses.push(b);
            } else {
                // Keep lots disjoint after neighbouring blocks rotate independently.
                // Slightly inset the ownership box so party walls may meet.
                let guard = OrientedRect {
                    half: fit.half.map(|h| (h - 0.05).max(0.01)),
                    ..fit
                };
                let [a, bp, c, d] = guard.corners().map(DVec2::from);
                self.occupied.insert([a, bp, c]);
                self.occupied.insert([a, c, d]);
                if fit != original {
                    self.moved.insert([a, bp, c]);
                    self.moved.insert([a, c, d]);
                }
                self.layout.buildings.push(b);
            }
        }
        end == n
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lot(p: DVec2) -> OrientedRect {
        OrientedRect {
            centre: p.to_array(),
            half: [5., 3.],
            yaw: 0.,
        }
    }
    fn street(
        streets: &mut StreetFrontages,
        ground: &mut SurveyGround,
        id: u64,
        a: DVec2,
        b: DVec2,
    ) {
        streets.insert(id, a, b, 3.);
        let side = (b - a).normalize().perp() * 3.;
        ground.insert([a + side, b + side, b - side]);
        ground.insert([a + side, b - side, a - side]);
    }
    #[test]
    fn an_oblique_frontage_turns_the_lot_and_sets_its_entire_face_back() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        let axis = DVec2::new(3., 2.).normalize();
        street(&mut streets, &mut ground, 1, -axis * 100., axis * 100.);
        let lot = streets
            .fit(lot(axis.perp() * 5.), &ground, &MappedBlocks::default())
            .unwrap();
        let front = DVec2::new(lot.yaw.cos(), -lot.yaw.sin());
        assert!(front.dot(axis).abs() > 0.999999);
        assert!(
            lot.corners()
                .iter()
                .all(|p| DVec2::from(*p).dot(axis.perp()) >= 3.99)
        );
        assert!(!ground.overlaps(&lot));
    }
    #[test]
    fn lots_between_parallel_streets_keep_the_near_curb_and_their_side() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        for (n, z) in [(1, 0.), (2, 22.)] {
            street(
                &mut streets,
                &mut ground,
                n,
                DVec2::new(-50., z),
                DVec2::new(50., z),
            );
        }
        let lower = streets
            .fit(lot(DVec2::new(-8., 5.2)), &ground, &MappedBlocks::default())
            .unwrap();
        let upper = streets
            .fit(lot(DVec2::new(8., 17.1)), &ground, &MappedBlocks::default())
            .unwrap();
        assert_eq!(lower.centre[1], 7.);
        assert_eq!(upper.centre[1], 15.);
        assert!(!ground.overlaps(&lower) && !ground.overlaps(&upper));
    }

    #[test]
    fn corner_lots_leave_both_roadways_clear() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        street(
            &mut streets,
            &mut ground,
            1,
            DVec2::new(-90., 0.),
            DVec2::new(90., 0.),
        );
        street(
            &mut streets,
            &mut ground,
            2,
            DVec2::new(0., -90.),
            DVec2::new(0., 90.),
        );
        assert!(
            streets
                .fit(lot(DVec2::new(4., 3.)), &ground, &MappedBlocks::default())
                .is_none()
        );
        let edge = streets
            .fit(lot(DVec2::new(13., 5.)), &ground, &MappedBlocks::default())
            .unwrap();
        assert!(!ground.overlaps(&edge));
    }

    #[test]
    fn a_street_cannot_move_a_generated_house_off_a_mapped_roof_or_onto_one() {
        let (mut streets, mut ground) = (StreetFrontages::default(), SurveyGround::default());
        street(
            &mut streets,
            &mut ground,
            1,
            DVec2::new(-60., 0.),
            DVec2::new(60., 0.),
        );
        let house = lot(DVec2::new(0., 5.));
        for z in [2.5, 9.5] {
            let roof = OrientedRect {
                centre: [0., z],
                half: [0.5, 0.2],
                yaw: 0.,
            };
            let mut blocks = MappedBlocks::default();
            blocks.insert_outline(&roof.corners().map(DVec2::from));
            assert!(streets.fit(house, &ground, &blocks).is_none());
        }
    }

    #[test]
    fn an_unmapped_historical_layout_retains_its_coordinates_and_yaw() {
        let lot = OrientedRect {
            yaw: 0.37,
            ..lot(DVec2::new(48., -13.))
        };
        let streets = StreetFrontages::default();
        assert_eq!(
            streets.fit(lot, &SurveyGround::default(), &MappedBlocks::default()),
            Some(lot)
        );
    }

    #[test]
    fn the_block_and_its_lots_turn_together_without_collapsing_the_yards() {
        let old = OrientedRect {
            centre: [3., 8.],
            half: [16., 9.],
            yaw: 0.21,
        };
        let new = OrientedRect {
            centre: [8., 14.],
            yaw: 0.57,
            ..old
        };
        let a = lot(DVec2::new(4., 9.));
        let b = lot(DVec2::new(13., 8.));
        let aa = transformed(a, &old, &new);
        let bb = transformed(b, &old, &new);
        assert!(
            (DVec2::from(aa.centre).distance(DVec2::from(bb.centre))
                - DVec2::from(a.centre).distance(DVec2::from(b.centre)))
            .abs()
                < 1e-9
        );
        assert!((aa.yaw - a.yaw - (new.yaw - old.yaw)).abs() < 1e-9);
    }
}
