//! The region frame: an azimuthal equidistant projection between local metres and era-frame
//! directions (design spec §5.1).
//!
//! Local axes: `+x` is east, `-z` is north (`+y` is up, not used here). Distances from the centre
//! are exact; the inverse is exact too.

use crate::geo::{EARTH_RADIUS_KM, RenderDir, geo_to_render, latlon_to_geo};
use bevy_math::DVec3;

/// Earth's radius in metres: the sphere the frame projects onto.
pub const EARTH_RADIUS_M: f64 = EARTH_RADIUS_KM * 1000.0;

/// Below this horizontal length of the centre (render X and Z) the centre counts as a pole.
const POLE_EPS: f64 = 1e-12;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RegionFrame {
    /// Unit direction of the region's centre, in the era frame (render axes).
    pub center: RenderDir,
}

impl RegionFrame {
    /// The frame of a region centred at `lat`, `lon` (degrees).
    pub fn at(lat: f64, lon: f64) -> Self {
        Self {
            center: geo_to_render(latlon_to_geo(lat, lon)),
        }
    }

    /// Unit vectors `(north, east)` tangent to the sphere at the centre. At a pole, "north" points
    /// toward longitude 0 (render +Z); east is `north x centre`, so the frame stays right-handed.
    pub fn north_east(&self) -> (DVec3, DVec3) {
        let c = self.center.0.normalize();
        // Squared: a browser has no fast `hypot`, and generation asks for this at every point.
        if c.x * c.x + c.z * c.z < POLE_EPS * POLE_EPS {
            let north = DVec3::Z;
            return (north, north.cross(c).normalize());
        }
        let east = DVec3::Y.cross(c).normalize();
        (c.cross(east).normalize(), east)
    }

    /// The centre and tangent basis, computed once. Generation projects about 1.3 million points
    /// per region, so callers in a loop take the basis once and project through it.
    pub fn basis(&self) -> FrameBasis {
        let (north, east) = self.north_east();
        FrameBasis {
            center: self.center.0.normalize(),
            north,
            east,
        }
    }

    /// Era-frame direction of the point `x_m` metres east and `-z_m` metres north of the centre.
    pub fn local_to_dir(&self, x_m: f64, z_m: f64) -> RenderDir {
        self.basis().local_to_dir(x_m, z_m)
    }

    /// Local `(x, z)` metres of a direction, or `None` at the antipode, where the azimuth is
    /// undefined. Every other direction projects, so the whole sphere is covered.
    pub fn dir_to_local(&self, d: RenderDir) -> Option<(f64, f64)> {
        self.basis().dir_to_local(d)
    }

    /// The edge of the square `size_m` across centred on the frame (north up, as the region's
    /// local axes are), as era-frame directions: `per_side` evenly spaced points along each
    /// side, starting at the north-west corner and going clockwise seen from above (east along
    /// the north edge first). The ring is open: the last point is one step before the first
    /// corner, so a caller closing it draws each side once. `per_side` below 1 counts as 1
    /// (the four corners).
    pub fn square_outline(&self, size_m: f64, per_side: usize) -> Vec<RenderDir> {
        let basis = self.basis();
        let n = per_side.max(1);
        let h = size_m / 2.0;
        // Corners in local (x east, z south) metres: NW, NE, SE, SW.
        let corners = [(-h, -h), (h, -h), (h, h), (-h, h)];
        let mut ring = Vec::with_capacity(4 * n);
        for (i, &(x0, z0)) in corners.iter().enumerate() {
            let (x1, z1) = corners[(i + 1) % 4];
            for k in 0..n {
                let t = k as f64 / n as f64;
                ring.push(basis.local_to_dir(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t));
            }
        }
        ring
    }
}

/// A [`RegionFrame`]'s unit centre and its `(north, east)` tangents, as [`RegionFrame::basis`]
/// computes them. Projects exactly as the frame does.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FrameBasis {
    pub center: DVec3,
    pub north: DVec3,
    pub east: DVec3,
}

impl FrameBasis {
    /// See [`RegionFrame::local_to_dir`].
    pub fn local_to_dir(&self, x_m: f64, z_m: f64) -> RenderDir {
        let c = self.center;
        let offset = self.east * x_m - self.north * z_m;
        let dist = offset.length();
        if dist == 0.0 {
            return RenderDir(c);
        }
        let angle = dist / EARTH_RADIUS_M;
        RenderDir((c * angle.cos() + offset * (angle.sin() / dist)).normalize())
    }

    /// See [`RegionFrame::dir_to_local`].
    pub fn dir_to_local(&self, d: RenderDir) -> Option<(f64, f64)> {
        let c = self.center;
        let cos = c.dot(d.0);
        let tangent = d.0 - c * cos;
        let sin = tangent.length();
        if sin < 1e-15 {
            return (cos > 0.0).then_some((0.0, 0.0));
        }
        let angle = sin.atan2(cos);
        let offset = tangent * (angle * EARTH_RADIUS_M / sin);
        Some((offset.dot(self.east), -offset.dot(self.north)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::APRON_SIZE_M;
    use bevy_math::DVec3;
    use proptest::prelude::*;

    fn centre_strategy() -> impl Strategy<Value = (f64, f64)> {
        (
            prop_oneof![-90.0f64..=90.0, Just(90.0), Just(-90.0), Just(0.0)],
            prop_oneof![-180.0f64..=180.0, Just(180.0), Just(-180.0), Just(0.0)],
        )
    }

    proptest! {
        #[test]
        fn frame_round_trips(
            (lat, lon) in centre_strategy(),
            x in -APRON_SIZE_M / 2.0..=APRON_SIZE_M / 2.0,
            z in -APRON_SIZE_M / 2.0..=APRON_SIZE_M / 2.0,
        ) {
            let f = RegionFrame::at(lat, lon);
            let d = f.local_to_dir(x, z);
            prop_assert!((d.0.length() - 1.0).abs() < 1e-12);
            let (bx, bz) = f.dir_to_local(d).expect("within the apron");
            prop_assert!((bx - x).abs() < 1e-6 && (bz - z).abs() < 1e-6, "({x},{z}) -> ({bx},{bz})");
            // Distance from the centre is exact (the 1e-6 m floor is the f64 resolution of a
            // unit vector scaled to Earth's radius).
            let dist = x.hypot(z);
            let angle = f.center.0.cross(d.0).length().atan2(f.center.0.dot(d.0));
            let got = angle * EARTH_RADIUS_M;
            prop_assert!((got - dist).abs() <= 1e-9 * dist + 1e-6, "{got} vs {dist}");
        }

        #[test]
        fn minus_z_points_north((lat, lon) in centre_strategy()) {
            let f = RegionFrame::at(lat, lon);
            let (n, e) = f.north_east();
            prop_assert!((n.length() - 1.0).abs() < 1e-12 && (e.length() - 1.0).abs() < 1e-12);
            prop_assert!(n.dot(e).abs() < 1e-12 && n.dot(f.center.0).abs() < 1e-12);
            // Right-handed: east = north x centre.
            prop_assert!((n.cross(f.center.0) - e).length() < 1e-12);
            let step = 1000.0;
            let d = f.local_to_dir(0.0, -step);
            let moved = (d.0 - f.center.0) * (EARTH_RADIUS_M / step);
            prop_assert!((moved - n).length() < 1e-3);
            if lat.abs() < 89.999 {
                prop_assert!(n.y > 0.0 || lat.abs() > 89.0, "north has a +Y component");
            }
        }
    }

    #[test]
    fn at_the_equator_axes_are_east_and_north() {
        let (n, e) = RegionFrame::at(0.0, 0.0).north_east();
        assert!((e - DVec3::X).length() < 1e-12);
        assert!((n - DVec3::Y).length() < 1e-12);
    }

    #[test]
    fn at_a_pole_north_points_to_longitude_zero() {
        for lat in [90.0, -90.0] {
            let (n, e) = RegionFrame::at(lat, 123.0).north_east();
            assert!((n - DVec3::Z).length() < 1e-12, "lat {lat}: {n:?}");
            assert!(e.dot(DVec3::Y).abs() < 1e-12);
        }
    }

    #[test]
    fn the_square_outline_runs_clockwise_from_the_north_west_corner_along_the_edge() {
        let f = RegionFrame::at(35.0, -120.0);
        let size = 300_000.0;
        let ring = f.square_outline(size, 4);
        assert_eq!(ring.len(), 16);
        let local: Vec<(f64, f64)> = ring
            .iter()
            .map(|&d| f.dir_to_local(d).expect("near the centre"))
            .collect();
        let near = |(x, z): (f64, f64), (ex, ez): (f64, f64)| {
            (x - ex).abs() < 1e-6 && (z - ez).abs() < 1e-6
        };
        // The corners, north-west first, then clockwise seen from above (north is -z).
        assert!(near(local[0], (-150_000.0, -150_000.0)), "{:?}", local[0]);
        assert!(near(local[4], (150_000.0, -150_000.0)), "{:?}", local[4]);
        assert!(near(local[8], (150_000.0, 150_000.0)), "{:?}", local[8]);
        assert!(near(local[12], (-150_000.0, 150_000.0)), "{:?}", local[12]);
        // Every point is on the edge, evenly spaced: a quarter of a side apart.
        for (i, &(x, z)) in local.iter().enumerate() {
            let on_edge = (x.abs() - 150_000.0).abs() < 1e-6 || (z.abs() - 150_000.0).abs() < 1e-6;
            assert!(on_edge, "{i}: ({x}, {z})");
            let (nx, nz) = local[(i + 1) % local.len()];
            assert!(((nx - x).hypot(nz - z) - 75_000.0).abs() < 1e-6, "{i}");
        }
        // North-west is north and west of the centre.
        let (n, e) = f.north_east();
        let nw = ring[0].0 - f.center.0;
        assert!(nw.dot(n) > 0.0 && nw.dot(e) < 0.0);
    }

    #[test]
    fn a_square_outline_needs_at_least_its_corners() {
        let f = RegionFrame::at(-10.0, 50.0);
        assert_eq!(f.square_outline(1000.0, 0), f.square_outline(1000.0, 1));
        assert_eq!(f.square_outline(1000.0, 1).len(), 4);
    }

    #[test]
    fn the_antipode_has_no_local_position() {
        let f = RegionFrame::at(20.0, 30.0);
        assert!(f.dir_to_local(RenderDir(-f.center.0)).is_none());
        assert_eq!(f.dir_to_local(f.center), Some((0.0, 0.0)));
    }
}
