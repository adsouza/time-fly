//! Modern mapped building pieces. The bake fits decimetre rectangles inside the source
//! polygons in the grid's (u,v) frame. A parcel with a courtyard can contribute several
//! pieces sharing its height. Each piece belongs to exactly one district.
use super::{PlanBuilding, Skyline, TOWER_M, b64};
use crate::deep_time::CalendarYear;
use crate::table_read::{Fault, ReadError};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(super) struct Mapped {
    pub year: CalendarYear,
    pub groups: BTreeMap<[i32; 2], Vec<PlanBuilding>>,
    occupied: Vec<bool>,
}

impl Mapped {
    pub fn parse(data: &serde_json::Value, plan: &Skyline) -> Result<Self, ReadError> {
        let bad = || Fault::rule("invalid mapped footprints").at(&plan.id);
        let year = data["year"]
            .as_i64()
            .and_then(|y| i32::try_from(y).ok())
            .map(CalendarYear)
            .ok_or_else(bad)?;
        let bytes = data["rectangles_dm"]
            .as_str()
            .and_then(b64)
            .ok_or_else(bad)?;
        let (rows, tail) = bytes.as_chunks::<16>();
        if rows.is_empty() || !tail.is_empty() {
            return Err(bad());
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        let mut occupied = vec![false; plan.columns * plan.rows];
        for row in rows {
            let coord = |start: usize| {
                f64::from(i32::from_le_bytes(
                    row[start..start + 4].try_into().unwrap(),
                )) / 10.
            };
            let word = |start| u16::from_le_bytes([row[start], row[start + 1]]);
            let centre = [coord(0), coord(4)];
            let half = [f64::from(word(8)) / 10., f64::from(word(10)) / 10.];
            let yaw = word(12);
            let height_m = f32::from(word(14)) / 10.;
            if half.contains(&0.) || height_m == 0. || yaw >= 1800 {
                return Err(bad());
            }
            if super::is_sliver_rect(half, height_m, 0.0) {
                continue;
            }
            let building = PlanBuilding {
                centre,
                half,
                yaw: (f64::from(yaw) / 10.).to_radians(),
                height_m,
                tower: height_m >= TOWER_M,
                yard: false,
            };
            // Keep procedural fabric away even from small mapped buildings that
            // covered too little of a statistical height cell to register a lot.
            let corners = building.corners();
            let limits = |axis: usize, count: usize| {
                let index = |value: f64| {
                    ((value - plan.grid_origin_m[axis]) / plan.cell_m)
                        .floor()
                        .clamp(0., (count - 1) as f64) as usize
                };
                let lo = corners
                    .iter()
                    .map(|p| p[axis])
                    .fold(f64::INFINITY, f64::min);
                let hi = corners
                    .iter()
                    .map(|p| p[axis])
                    .fold(f64::NEG_INFINITY, f64::max);
                index(lo)..=index(hi)
            };
            for j in limits(1, plan.rows) {
                for i in limits(0, plan.columns) {
                    occupied[j * plan.columns + i] = true;
                }
            }
            groups
                .entry(plan.district_of(centre[0], centre[1]))
                .or_default()
                .push(building);
        }
        Ok(Self {
            year,
            groups,
            occupied,
        })
    }

    pub fn occupies(&self, i: usize) -> bool {
        self.occupied[i]
    }
}

/// A plan can have a small angle between its cross streets and the perpendicular to the
/// avenues. Its map rectangle is then a parallelogram on the ground. Use its true first
/// axis and inset the other two faces just enough to keep an orthogonal mesh inside it.
pub(super) fn orthogonal_half(plan: &Skyline, building: PlanBuilding) -> [f64; 2] {
    if plan.cross == plan.yaw {
        return building.half;
    }
    let (sin, cos) = building.yaw.sin_cos();
    let (su, cu) = plan.cross;
    let (sv, cv) = plan.yaw;
    let a = [cu * cos + sv * sin, -su * cos + cv * sin];
    let b = [-cu * sin + sv * cos, su * sin + cv * cos];
    let length = a[0].hypot(a[1]);
    let shear = ((a[0] * b[0] + a[1] * b[1]) / length).abs();
    let width = building.half[0] * length;
    let depth = building.half[1].min(width / (2. * shear));
    [
        width - depth * shear,
        depth * (a[0] * b[1] - a[1] * b[0]).abs() / length,
    ]
}
