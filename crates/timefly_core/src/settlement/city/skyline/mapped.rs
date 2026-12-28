//! Modern mapped building pieces. The bake fits decimetre rectangles inside the source
//! polygons in the grid's (u,v) frame. A parcel with a courtyard can contribute several
//! pieces, each as tall as its own section where the plan's lidar measured it. A building's pieces
//! all belong to one district.
use super::{PlanBuilding, Skyline, TOWER_M, b64};
use crate::deep_time::CalendarYear;
use crate::table_read::{Fault, ReadError};
use std::collections::BTreeMap;

/// The bearing's bit that joins a row to the building of the row before it: a run holds one
/// building, tallest piece first (tools/bakers/skyline_sections.py).
const JOINED: u16 = 1 << 15;

/// The building a mapped piece belongs to, by its tallest piece.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Whole {
    /// The tallest piece's centre `(u, v)` (dm).
    pub at_dm: [i32; 2],
    pub height_m: f32,
}

impl Whole {
    /// The tallest piece's centre `(u, v)` (m).
    pub fn at_m(&self) -> [f64; 2] {
        self.at_dm.map(|v| f64::from(v) / 10.)
    }
}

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
        Self::from_rows(year, &bytes, plan)
    }

    fn from_rows(year: CalendarYear, bytes: &[u8], plan: &Skyline) -> Result<Self, ReadError> {
        let bad = || Fault::rule("invalid mapped footprints").at(&plan.id);
        let (rows, tail) = bytes.as_chunks::<16>();
        if rows.is_empty() || !tail.is_empty() {
            return Err(bad());
        }
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        let mut occupied = vec![false; plan.columns * plan.rows];
        let mut last = None;
        for row in rows {
            let coord =
                |start: usize| i32::from_le_bytes(row[start..start + 4].try_into().unwrap());
            let word = |start| u16::from_le_bytes([row[start], row[start + 1]]);
            let at_dm = [coord(0), coord(4)];
            let centre = at_dm.map(|v| f64::from(v) / 10.);
            let half = [f64::from(word(8)) / 10., f64::from(word(10)) / 10.];
            let yaw = word(12) & !JOINED;
            let height_m = f32::from(word(14)) / 10.;
            if half.contains(&0.) || height_m == 0. || yaw >= 1800 {
                return Err(bad());
            }
            let whole = if word(12) & JOINED == 0 {
                Whole { at_dm, height_m }
            } else {
                last.filter(|w: &Whole| w.height_m >= height_m)
                    .ok_or_else(bad)?
            };
            last = Some(whole);
            // A building at a district's edge stays in one piece.
            let home = whole.at_m();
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
                whole: Some(whole),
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
                .entry(plan.district_of(home[0], home[1]))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(rows: &[(i32, u16, u16)]) -> Result<Mapped, ReadError> {
        let mut bytes = Vec::new();
        for &(u_dm, yaw, height_dm) in rows {
            bytes.extend(u_dm.to_le_bytes());
            bytes.extend(0i32.to_le_bytes());
            for word in [100, 100, yaw, height_dm] {
                bytes.extend(word.to_le_bytes());
            }
        }
        let plan = super::super::shipped()
            .iter()
            .find(|s| s.id == "manhattan")
            .unwrap();
        Mapped::from_rows(CalendarYear(2026), &bytes, plan)
    }

    #[test]
    fn joined_rows_are_pieces_of_the_building_before_them() {
        let m = parse(&[(0, 0, 800), (200, JOINED, 300), (400, 0, 300)]).unwrap();
        let wholes: Vec<_> = m.groups.values().flatten().map(|b| b.whole).collect();
        let whole = |u, height_m| {
            Some(Whole {
                at_dm: [u, 0],
                height_m,
            })
        };
        assert_eq!(wholes, [whole(0, 80.), whole(0, 80.), whole(400, 30.)]);
    }

    #[test]
    fn a_joined_row_needs_a_taller_row_before_it() {
        assert!(parse(&[(0, JOINED, 300)]).is_err());
        assert!(parse(&[(0, 0, 300), (200, JOINED, 800)]).is_err());
    }
}
