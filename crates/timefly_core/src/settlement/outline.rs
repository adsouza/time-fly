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
    /// margin. The radii are the smallest (least squares) that hold, along every bearing, the
    /// farthest any disc reaches within a few degrees of it, so the straight reading between
    /// two sectors' radii never cuts a disc; a lone house off the centre then clears a narrow
    /// lens round it, not the whole of its neighbouring sectors. `None` without buildings.
    pub fn around<'a>(
        centre: [f64; 2],
        buildings: impl IntoIterator<Item = &'a Building>,
        margin: f64,
    ) -> Option<Outline> {
        let mut need = [0.0f64; BEARINGS];
        let mut any = false;
        for b in buildings {
            any = true;
            let f = &b.footprint;
            let rho = f.half[0].hypot(f.half[1]) + margin;
            disc_reach(
                &mut need,
                f.centre[0] - centre[0],
                f.centre[1] - centre[1],
                rho,
            );
        }
        any.then(|| Outline {
            centre,
            radii: fit(&need).map(|r| (r + FIT_SLACK_M) as f32),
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

    /// Whether the rect at `centre` (region-local) with unit long `axis` and `half` sizes (m)
    /// comes within `margin` (m) of the outline: its nearest point to the outline's centre lies
    /// within the outline's radius toward that point plus the margin. The terrain shader's
    /// `parcel_meets_town`.
    pub fn meets_rect(
        &self,
        centre: [f64; 2],
        axis: [f64; 2],
        half: [f64; 2],
        margin: f64,
    ) -> bool {
        let side = [-axis[1], axis[0]];
        let d = [self.centre[0] - centre[0], self.centre[1] - centre[1]];
        let local = [
            d[0] * axis[0] + d[1] * axis[1],
            d[0] * side[0] + d[1] * side[1],
        ];
        let near = [
            local[0].clamp(-half[0], half[0]),
            local[1].clamp(-half[1], half[1]),
        ];
        if near == local {
            return true;
        }
        let p = [
            centre[0] + axis[0] * near[0] + side[0] * near[1],
            centre[1] + axis[1] * near[0] + side[1] * near[1],
        ];
        self.contains(p[0], p[1], margin)
    }

    /// Its farthest radius (m).
    pub fn reach_m(&self) -> f64 {
        f64::from(self.radii.iter().copied().fold(0.0, f32::max))
    }
}

/// Bearings sampled within each sector when fitting the radii.
const SAMPLES: usize = 12;

/// Bearings sampled round the outline.
const BEARINGS: usize = OUTLINE_SECTORS * SAMPLES;

/// One sample's turn (radians).
const STEP: f64 = SECTOR / SAMPLES as f64;

/// Rounds of the fit's projections; it settles to well under a metre long before.
const FIT_ROUNDS: usize = 200;

/// Added to every fitted radius (m), so its rounding to `f32` never cuts a house.
const FIT_SLACK_M: f64 = 1e-3;

/// Raises `need` (m, per sampled bearing) to the farthest the disc of radius `rho` round
/// `(dx, dz)` reaches along any bearing within a step of each: the disc's far edge along the
/// bearing nearest its own, and none where the disc doesn't reach.
fn disc_reach(need: &mut [f64; BEARINGS], dx: f64, dz: f64, rho: f64) {
    let d = dx.hypot(dz);
    let at = dz.atan2(dx);
    let half = if d <= rho {
        std::f64::consts::PI
    } else {
        (rho / d).asin() + STEP
    };
    let first = ((at - half) / STEP).floor() as i64;
    let last = ((at + half) / STEP).ceil() as i64;
    for j in first..=last.min(first + BEARINGS as i64 - 1) {
        let turn = (turn_between(j as f64 * STEP, at) - STEP).max(0.0);
        let across = d * turn.sin();
        if across >= rho || (d > rho && turn >= std::f64::consts::FRAC_PI_2) {
            continue;
        }
        let far = d * turn.cos() + (rho * rho - across * across).sqrt();
        let slot = &mut need[j.rem_euclid(BEARINGS as i64) as usize];
        *slot = slot.max(far);
    }
}

/// The sector radii (m) of least squares whose straight reading holds every sampled `need`:
/// Hildreth's projections on the dual, then one pass raising whatever the rounds left short
/// (raising radii never breaks a need already held, so the pass ends feasible).
fn fit(need: &[f64; BEARINGS]) -> [f64; OUTLINE_SECTORS] {
    // Sample j lies between sectors j / SAMPLES and the next, a share f of the way.
    let ends = |j: usize| {
        let i = j / SAMPLES;
        let f = (j % SAMPLES) as f64 / SAMPLES as f64;
        (i, (i + 1) % OUTLINE_SECTORS, 1.0 - f, f)
    };
    let mut radii = [0.0f64; OUTLINE_SECTORS];
    let mut duals = [0.0f64; BEARINGS];
    for _ in 0..FIT_ROUNDS {
        let mut moved = 0.0f64;
        for (j, dual) in duals.iter_mut().enumerate() {
            if need[j] <= 0.0 && *dual == 0.0 {
                continue;
            }
            let (a, b, wa, wb) = ends(j);
            let short = need[j] - (wa * radii[a] + wb * radii[b]);
            let next = (*dual + short / (wa * wa + wb * wb)).max(0.0);
            let step = next - *dual;
            *dual = next;
            radii[a] += step * wa;
            radii[b] += step * wb;
            moved = moved.max(step.abs());
        }
        if moved < 1e-4 {
            break;
        }
    }
    for (j, &q) in need.iter().enumerate() {
        let (a, b, wa, wb) = ends(j);
        let short = q - (wa * radii[a] + wb * radii[b]);
        if short > 0.0 {
            let norm = wa * wa + wb * wb;
            radii[a] += short * wa / norm;
            radii[b] += short * wb / norm;
        }
    }
    radii.map(|r| r.max(0.0))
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
        // Beside the house, a little round from it, the lens has closed again: the old outline
        // gave its two neighbouring sectors the house's whole reach, a wedge 60 degrees wide.
        assert!(!outline.contains(56.4, 20.5, 0.0), "{:?}", outline.radii);
        assert!(!outline.contains(56.4, -20.5, 0.0), "{:?}", outline.radii);
    }

    /// A parcel meets the outline where its nearest point comes within the margin, however it
    /// is turned, and wherever it covers the centre.
    #[test]
    fn a_parcel_meets_the_outline_within_the_margin() {
        let ring = Outline {
            centre: [10.0, -5.0],
            radii: [100.0; OUTLINE_SECTORS],
        };
        let (axis, turned) = ([1.0, 0.0], [0.6, 0.8]);
        // Its near edge 125 m out along +x: within 30 m, not within 20.
        assert!(ring.meets_rect([10.0 + 125.0 + 40.0, -5.0], axis, [40.0, 25.0], 30.0));
        assert!(!ring.meets_rect([10.0 + 125.0 + 40.0, -5.0], axis, [40.0, 25.0], 20.0));
        // Its corner the nearest point: (135, 25) from the centre is ~137.3 m out.
        assert!(ring.meets_rect([10.0 + 175.0, -5.0 + 50.0], axis, [40.0, 25.0], 38.0));
        assert!(!ring.meets_rect([10.0 + 175.0, -5.0 + 50.0], axis, [40.0, 25.0], 36.0));
        // Over the centre, turned.
        assert!(ring.meets_rect([0.0, 0.0], turned, [40.0, 25.0], 0.0));
        // Turned, its near edge 110 m out along its own short axis.
        let side = [-turned[1], turned[0]];
        let c = [10.0 + side[0] * 135.0, -5.0 + side[1] * 135.0];
        assert!(ring.meets_rect(c, turned, [40.0, 25.0], 10.5));
        assert!(!ring.meets_rect(c, turned, [40.0, 25.0], 9.5));
    }
}
