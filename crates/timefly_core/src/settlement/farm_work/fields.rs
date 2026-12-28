//! The fields near a point: the parcels of the painted country round it, and the strips of a
//! farm's own field.
use super::Holding;
use crate::landuse::parcels::{MAX_PARCEL_DIAGONAL_M, Parcel, footprint, parcel_at};
use crate::settlement::FieldPatch;
use bevy_math::DVec2;
use std::collections::HashSet;

/// How far apart (m) [`parcels_near`] looks: a circle through the corners of such a square fits
/// in the narrowest parcel (39 m), so none is missed.
const STEP_M: f64 = 27.0;
/// How far apart (m) a field's ground is looked at, at most.
const SAMPLE_M: f64 = 20.0;
/// The ground (m) along a field's edges that belongs to its hedge or its track.
const PARCEL_EDGE_M: f64 = 3.5;
const STRIP_EDGE_M: f64 = 1.5;

/// One field: a rectangle of ground with a crop or grass of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    /// What its hashes are rolled from, as the paint and the crop rows do.
    pub key: [i32; 2],
    pub holding: Holding,
    pub centre: DVec2,
    /// The way its rows run (unit).
    pub axis: DVec2,
    /// Half its length along the rows and half its width (m), inside its edges.
    pub half: DVec2,
}

impl Field {
    /// The region-local place of `(along, across)` (m from the middle).
    pub fn place(&self, at: DVec2) -> DVec2 {
        self.centre + self.axis * at.x + self.axis.perp() * at.y
    }

    /// `(along, across)` of region-local `xz` (m from the middle).
    pub fn within(&self, xz: DVec2) -> DVec2 {
        let d = xz - self.centre;
        DVec2::new(d.dot(self.axis), d.dot(self.axis.perp()))
    }

    /// Points spread over the field, its corners among them, no more than [`SAMPLE_M`] apart:
    /// a list of those across it at each place along it.
    pub fn columns(&self) -> impl Iterator<Item = Vec<DVec2>> + '_ {
        let [n, m] = [self.half.x, self.half.y].map(|h| (h * 2. / SAMPLE_M).ceil().max(2.) as i32);
        (0..=n).map(move |i| {
            let point = |j| {
                let share = DVec2::new(f64::from(i) / f64::from(n), f64::from(j) / f64::from(m));
                self.place(self.half * (share * 2. - 1.))
            };
            (0..=m).map(point).collect()
        })
    }

    /// [`Field::columns`], one after another.
    pub fn samples(&self) -> impl Iterator<Item = DVec2> + '_ {
        self.columns().flatten()
    }

    /// The longest stretch of the field that lies even and dry: `height` gives the ground (m) at
    /// a point that takes a machine or a bale, and nowhere may it slope more than `steepest`.
    /// `None` if that is less than `least_m` long.
    pub fn level(
        &self,
        steepest: f64,
        least_m: f64,
        mut height: impl FnMut(DVec2) -> Option<f64>,
    ) -> Option<Field> {
        let heights: Vec<Option<Vec<f64>>> = self
            .columns()
            .map(|points| points.into_iter().map(&mut height).collect())
            .collect();
        let steps = heights.len() - 1;
        let step = self.half.x * 2. / steps as f64;
        let side = |column: &[f64]| self.half.y * 2. / (column.len() - 1) as f64;
        let even = |column: &Vec<f64>| {
            let most = steepest * side(column);
            column.windows(2).all(|w| (w[1] - w[0]).abs() <= most)
        };
        let joined = |a: &[f64], b: &[f64]| {
            let most = steepest * step;
            a.iter().zip(b).all(|(a, b)| (a - b).abs() <= most)
        };
        let (mut best, mut start) = (0..0, 0);
        for i in 0..=steps {
            let good = heights[i].as_ref().filter(|c| even(c));
            let Some(column) = good else {
                start = i + 1;
                continue;
            };
            let follows = i > start
                && heights[i - 1]
                    .as_ref()
                    .is_some_and(|before| joined(before, column));
            if !follows {
                start = i;
            }
            if i - start > best.len() {
                best = start..i;
            }
        }
        let long = best.len() as f64 * step;
        (long >= least_m).then(|| {
            let middle = (best.start + best.end) as f64 / 2. * step - self.half.x;
            Field {
                centre: self.place(DVec2::new(middle, 0.)),
                half: DVec2::new(long / 2., self.half.y),
                ..*self
            }
        })
    }
}

/// A parcel and the field in it.
fn field_in(xz: DVec2, parcel: Parcel) -> Field {
    let (centre, axis, half) = footprint(xz.as_vec2().to_array());
    Field {
        key: parcel.key(),
        holding: Holding::Parcel,
        centre,
        axis: axis.normalize(),
        half: half - PARCEL_EDGE_M,
    }
}

/// Every parcel whose middle is within `reach_m` of `eye` and that is `wanted`, leaving out those
/// a block's wandering edge cuts across.
pub fn parcels_near(
    eye: DVec2,
    reach_m: f64,
    wanted: impl Fn(&Parcel, &Field) -> bool,
) -> Vec<(Parcel, Field)> {
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    let look = reach_m + f64::from(MAX_PARCEL_DIAGONAL_M) / 2.;
    // From a fixed lattice, so that the same parcels turn up wherever the eye is.
    let low = ((eye - look) / STEP_M).floor().as_ivec2();
    let high = ((eye + look) / STEP_M).ceil().as_ivec2();
    for j in low.y..=high.y {
        for i in low.x..=high.x {
            let xz = DVec2::new(f64::from(i), f64::from(j)) * STEP_M;
            let parcel = parcel_at(xz.as_vec2().to_array());
            if !seen.insert(parcel.key()) {
                continue;
            }
            let field = field_in(xz, parcel);
            if field.centre.distance(eye) < reach_m
                && wanted(&parcel, &field)
                && whole(&field, parcel)
            {
                found.push((parcel, field));
            }
        }
    }
    found
}

/// Whether the whole of a parcel's field is in the parcel's own block.
fn whole(field: &Field, parcel: Parcel) -> bool {
    field
        .samples()
        .all(|p| parcel_at(p.as_vec2().to_array()).block == parcel.block)
}

/// The hash key of the strip `across` metres from the lane of the farm field centred at
/// region-local `x`: the paint's (`terrain.wesl`).
pub fn strip_key(across: f64, strip_m: f64, x: f64) -> [i32; 2] {
    [
        (across / strip_m).floor() as i32,
        (x as f32 / 10.).floor() as i32,
    ]
}

/// The strips of a farm's field on either side of its lane; none of a field track.
pub fn strips(patch: &FieldPatch) -> Vec<Field> {
    let strip_m = patch.strip_m;
    if strip_m <= 0. {
        return Vec::new();
    }
    let [long, wide] = patch.area.half;
    let axis = DVec2::from_angle(-patch.area.yaw);
    let origin = DVec2::from_array(patch.area.centre);
    let n = (wide / strip_m).ceil() as i32;
    (-n..n)
        .filter_map(|k| {
            let edge = |v: f64| {
                let lane = patch.lane_m * 0.5 + 0.5;
                // The lane runs along the middle.
                if v.abs() < lane {
                    if k < 0 { -lane } else { lane }
                } else {
                    v.clamp(-wide, wide)
                }
            };
            let (a, b) = (
                edge(f64::from(k) * strip_m) + STRIP_EDGE_M,
                edge(f64::from(k + 1) * strip_m) - STRIP_EDGE_M,
            );
            let half = DVec2::new(long - STRIP_EDGE_M * 2., (b - a) / 2.);
            (half.y > 2.).then(|| Field {
                key: strip_key((f64::from(k) + 0.5) * strip_m, strip_m, origin.x),
                holding: Holding::Farm,
                centre: origin + axis.perp() * (a + b) / 2.,
                axis,
                half,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::OrientedRect;

    #[test]
    fn every_whole_parcel_near_by_is_found_once() {
        let eye = DVec2::new(1_234., -4_321.);
        let found = parcels_near(eye, 500., |_, _| true);
        let keys: HashSet<_> = found.iter().map(|(_, f)| f.key).collect();
        assert_eq!(keys.len(), found.len());
        // About one every 95 × 56 m, but for those the blocks' edges cut.
        assert!((60..190).contains(&found.len()), "{}", found.len());
        // From elsewhere, the same ones.
        let other: Vec<_> = parcels_near(eye + 13., 500., |_, _| true);
        let shared = found.iter().filter(|(_, f)| f.centre.distance(eye) < 450.);
        for (_, field) in shared {
            assert!(other.iter().any(|(_, f)| f == field), "{field:?}");
        }
    }

    #[test]
    fn a_fields_ground_is_all_its_own() {
        for (parcel, field) in parcels_near(DVec2::new(-7_000., 2_500.), 300., |_, _| true) {
            for p in field.samples() {
                let under = parcel_at(p.as_vec2().to_array());
                assert_eq!((under.key(), under.h), (field.key, parcel.h));
            }
            let at = DVec2::new(5., -7.);
            assert!(field.within(field.place(at)).distance(at) < 1e-9);
        }
    }

    #[test]
    fn only_the_even_and_dry_part_of_a_field_is_worked() {
        let field = Field {
            key: [0, 0],
            holding: Holding::Farm,
            centre: DVec2::new(100., 50.),
            axis: DVec2::from_angle(0.4),
            half: DVec2::new(180., 60.),
        };
        let flat = field.level(0.1, 50., |_| Some(3.)).unwrap();
        assert!(flat.centre.distance(field.centre) < 1e-9 && flat.half.distance(field.half) < 1e-9);
        // A pond near one end, and a hill at the other.
        let part = field.level(0.1, 50., |p| {
            let x = field.within(p).x;
            (x > -100.).then_some(if x > 80. { (x - 80.) * 0.5 } else { 0.02 * x })
        });
        let part = part.unwrap();
        let ends = [-1., 1.].map(|s| field.within(part.place(DVec2::new(s * part.half.x, 0.))).x);
        assert!(
            ends[0] > -100. && ends[0] < -78. && ends[1] < 101. && ends[1] > 60.,
            "{ends:?}"
        );
        assert!(
            field
                .level(0.1, 50., |p| (p.x > 1e6).then_some(0.))
                .is_none()
        );
        assert!(field.level(0.1, 50., |p| Some(p.y)).is_none(), "too steep");
    }

    #[test]
    fn strips_lie_beside_the_lane_and_inside_the_farm() {
        let patch = |half, strip_m, lane_m| FieldPatch {
            area: OrientedRect {
                centre: [420., -80.],
                half,
                yaw: 0.6,
            },
            strip_m,
            lane_m,
        };
        let modern = patch([190., 135.], 135., 5.);
        let two = strips(&modern);
        assert_eq!(two.len(), 2);
        assert_ne!(two[0].key, two[1].key);
        for field in strips(&modern)
            .iter()
            .chain(&strips(&patch([100., 80.], 50., 3.5)))
        {
            for p in field.samples() {
                assert!(modern.area.contains(p.x, p.y, 0.));
            }
        }
        for field in &two {
            let across = (field.centre - DVec2::from(modern.area.centre)).dot(field.axis.perp());
            assert!((across.abs() - 69.).abs() < 1., "{across}");
            assert_eq!(field.key, strip_key(across, 135., 420.));
        }
        assert!(strips(&patch([100., 80.], 0., 3.)).is_empty(), "a track");
    }
}
