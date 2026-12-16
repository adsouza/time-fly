//! A village's or town's clearing as the outline of its houses, not their bounding box: a ring
//! of [`OUTLINE_SECTORS`] radii round the box's centre, read between them in straight lines. A
//! round town's box reached 100 m and more past its outer houses at its corners, and the paint
//! cleared those corners of fields and trees, so the town stood on a pale lawn of a rectangle
//! (the Malagasy highlands' render, 2026-12-16).

use super::layout::{Building, OrientedRect};

/// The outline's radii, evenly round it from region-local +x towards +z
/// (`atan2(z, x)`; the terrain shader's `OUTLINE_SECTORS`).
pub const OUTLINE_SECTORS: usize = 12;

/// A site's clearing round its houses: [`Outline::radii`] (m) round [`Outline::centre`]
/// (region-local), sector `i` at `i` twelfths of a turn.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Outline {
    pub centre: [f64; 2],
    pub radii: [f32; OUTLINE_SECTORS],
}

/// One sector's turn (radians).
const SECTOR: f64 = std::f64::consts::TAU / OUTLINE_SECTORS as f64;

impl Outline {
    /// The outline round `buildings` (region-local) from `centre`, every footprint and `margin`
    /// (m) round it inside: each footprint counts as the disc round its corners, widened by the
    /// margin, and reaches every sector whose middle lies within a sector's turn of the disc's
    /// own, so the straight reading between two sectors' radii never cuts it. `None` without
    /// buildings.
    pub fn around<'a>(
        centre: [f64; 2],
        buildings: impl IntoIterator<Item = &'a Building>,
        margin: f64,
    ) -> Option<Outline> {
        let mut radii = [0.0f64; OUTLINE_SECTORS];
        let mut any = false;
        for b in buildings {
            any = true;
            let f = &b.footprint;
            let rho = f.half[0].hypot(f.half[1]) + margin;
            let (dx, dz) = (f.centre[0] - centre[0], f.centre[1] - centre[1]);
            let d = dx.hypot(dz);
            let far = d + rho;
            if d <= rho {
                // Over the centre: the disc reaches every way.
                radii.iter_mut().for_each(|r| *r = r.max(far));
                continue;
            }
            let reach = SECTOR + (rho / d).asin();
            let at = dz.atan2(dx);
            for (i, r) in radii.iter_mut().enumerate() {
                if turn_between(i as f64 * SECTOR, at) <= reach {
                    *r = r.max(far);
                }
            }
        }
        any.then(|| Outline {
            centre,
            radii: radii.map(|r| r as f32),
        })
    }

    /// The outline round a rect's corners (a site laid out without houses' footprints, a test).
    pub fn of_rect(rect: &OrientedRect) -> Outline {
        let r = rect.half[0].hypot(rect.half[1]) as f32;
        Outline {
            centre: rect.centre,
            radii: [r; OUTLINE_SECTORS],
        }
    }

    /// Its radius (m) toward region-local `(x, z)`: the straight reading between the two
    /// sectors round its bearing.
    pub fn radius_toward(&self, x: f64, z: f64) -> f64 {
        let at = (z - self.centre[1]).atan2(x - self.centre[0]);
        let t = (at / SECTOR).rem_euclid(OUTLINE_SECTORS as f64);
        let i = (t.floor() as usize) % OUTLINE_SECTORS;
        let f = t - t.floor();
        let (a, b) = (
            f64::from(self.radii[i]),
            f64::from(self.radii[(i + 1) % OUTLINE_SECTORS]),
        );
        a + (b - a) * f
    }

    /// How far (m) region-local `(x, z)` lies outside the outline along its bearing (negative
    /// inside).
    pub fn outside_m(&self, x: f64, z: f64) -> f64 {
        (x - self.centre[0]).hypot(z - self.centre[1]) - self.radius_toward(x, z)
    }

    /// Whether `(x, z)` lies within `margin` (m) of the outline.
    pub fn contains(&self, x: f64, z: f64, margin: f64) -> bool {
        self.outside_m(x, z) <= margin
    }

    /// Its farthest radius (m).
    pub fn reach_m(&self) -> f64 {
        f64::from(self.radii.iter().copied().fold(0.0, f32::max))
    }
}

/// The turn (radians, 0..=π) between bearings `a` and `b`.
fn turn_between(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(std::f64::consts::TAU);
    d.min(std::f64::consts::TAU - d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn house(x: f64, z: f64, yaw: f64) -> Building {
        crate::settlement::city::skyline::mapped_building(
            OrientedRect {
                centre: [x, z],
                half: [5.0, 4.0],
                yaw,
            },
            6.0,
        )
    }

    /// Every corner of every house stands a margin inside the outline, whichever way it lies
    /// round the centre; and a round town's outline keeps well inside its box's corners.
    #[test]
    fn the_outline_holds_every_house_and_hugs_a_round_town() {
        let mut houses = Vec::new();
        // A ring town of radius ~100 m, and houses scattered at odd bearings near its edge.
        for k in 0..40 {
            let a = k as f64 * 0.157 + 0.05;
            let r = 30.0 + 70.0 * ((k * 7 % 11) as f64 / 10.0);
            houses.push(house(r * a.cos(), r * a.sin(), a * 1.3));
        }
        houses.push(house(-3.0, 2.0, 0.4));
        let outline = Outline::around([0.0, 0.0], &houses, 8.0).unwrap();
        for h in &houses {
            for [x, z] in h.footprint.corners() {
                assert!(outline.outside_m(x, z) <= -8.0 + 1e-6, "({x}, {z})");
            }
        }
        // The box round the houses reaches ~120 m at its corners; the outline far less there.
        assert!(outline.outside_m(100.0, 100.0) > 15.0);
        assert!(Outline::around([0.0, 0.0], &[], 8.0).is_none());
    }

    /// A lone house far off the centre gives a lens, not a ring.
    #[test]
    fn a_lone_house_off_the_centre_clears_only_its_side() {
        let outline = Outline::around([0.0, 0.0], &[house(60.0, 0.0, 0.0)], 8.0).unwrap();
        assert!(outline.contains(60.0, 0.0, 0.0));
        assert!(!outline.contains(-30.0, 0.0, 0.0));
        assert!(!outline.contains(0.0, 50.0, 0.0));
    }
}
