//! Analytic terrain features shared by generation, collision and rendering, in region-local metres.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundFeature {
    pub centre: [f32; 2],
    /// Radius for round features, half-length along the axis for elongated ones.
    pub half_span_m: f32,
    /// Height at the rim, summit, pad or midpoint of a linear feature.
    pub elevation_m: f32,
    pub shape: GroundShape,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GroundShape {
    Cone {
        depth_m: f32,
        slope: f32,
        extent_m: f32,
    },
    Plug {
        base_m: f32,
        extent_m: f32,
    },
    Dike {
        axis: [f32; 2],
        half_width_m: f32,
    },
    Knob,
    Pit {
        yaw_rad: f32,
        depth_m: f32,
        half_width_m: f32,
    },
    Pad {
        yaw_rad: f32,
        shoulder_m: f32,
        half_width_m: f32,
    },
    /// A pad with the terrain's detail relief taken off it too ([`super::level_ground`]).
    Level {
        yaw_rad: f32,
        shoulder_m: f32,
        half_width_m: f32,
    },
    /// A river bed, bank or approach. Unlike a building pad this is part of the
    /// relief, including its lighting and the ground read by the water shader.
    Bank {
        yaw_rad: f32,
        shoulder_m: f32,
        half_width_m: f32,
    },
    /// Rounded channel which only cuts ground, never creates a sill.
    Bed {
        yaw_rad: f32,
        shoulder_m: f32,
        half_width_m: f32,
    },
    Gorge(Segment),
    GorgeWater(Segment),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub yaw_rad: f32,
    pub half_width_m: f32,
    pub grade: f32,
}

impl Segment {
    fn sample(self, feature: GroundFeature, x: f32, z: f32) -> (f32, f32) {
        let (sin, cos) = self.yaw_rad.sin_cos();
        let (dx, dz) = (x - feature.centre[0], z - feature.centre[1]);
        let along = (dx * cos + dz * sin).clamp(-feature.half_span_m, feature.half_span_m);
        (
            (dx - cos * along).hypot(dz - sin * along),
            feature.elevation_m + self.grade * along,
        )
    }
}
/// Relative elevation of a terraced pit at a fraction of its radius. The short risers and
/// broad haul benches match the earth-coloured surface mesh and terrain_cdlod.wesl.
pub fn pit_level(radius: f32, depth: f32) -> f32 {
    let count = (depth / 15.).round().max(1.);
    let t = ((radius - 0.12) / 0.84).clamp(0., 1.) * count;
    let level = t.floor() + ((t.fract() - 0.52) / 0.48).clamp(0., 1.);
    (level / count - 1.) * depth
}

/// Relative elevation of a crater or of an old pit without benches at a fraction of its radius:
/// a level floor, and walls that fall to it in one smooth sweep.
pub fn crater_level(radius: f32, depth: f32) -> f32 {
    let t = ((radius - 0.32) / 0.68).clamp(0., 1.);
    -(depth * (1. - t * t * (3. - 2. * t)))
}

/// How far (m) above its floor a gorge segment's walls reach before it lets the ground be:
/// deeper than the canyons the game cuts are drawn over the land round them.
pub const GORGE_RELIEF_M: f32 = 600.;
/// A gorge's walls' slope (m up per m out): about 51 degrees, the mean of Black Canyon's walls
/// below the Hoover Dam's crest (180 m up over 140 m out from the river's edge, 2026-12-11
/// Copernicus GLO-30 survey). One slope for every gorge, so a segment's record has room for
/// its floor's grade.
pub const GORGE_WALL_SLOPE: f32 = 1.25;
/// A gorge's water runs where its level falls more than this (m per m) along it, and stands
/// (a lake) where it falls less.
pub const GORGE_RUNNING_GRADE: f32 = 1e-5;

/// How fast (m/s) a gorge's water runs down a level falling `grade` (m per m): none on a lake;
/// on a river about 0.8 m/s plus 60 times the grade's root (about 2.1 m/s on the Colorado's
/// 0.5 m per km through Black Canyon before the dams), up to 7 m/s, white water, down a chute.
pub fn gorge_flow_mps(grade: f32) -> f32 {
    if grade <= GORGE_RUNNING_GRADE {
        return 0.;
    }
    (0.8 + 60. * grade.sqrt()).min(7.)
}

impl GroundFeature {
    pub fn pad(centre: [f32; 2], half: [f32; 2], yaw_rad: f32, height: f32, shoulder: f32) -> Self {
        Self {
            centre,
            half_span_m: half[0],
            elevation_m: height,
            shape: GroundShape::Pad {
                yaw_rad,
                shoulder_m: shoulder.max(1.),
                half_width_m: half[1],
            },
        }
    }

    /// A level ground ([`GroundShape::Level`]).
    pub fn level(
        centre: [f32; 2],
        half: [f32; 2],
        yaw_rad: f32,
        height: f32,
        shoulder: f32,
    ) -> Self {
        Self {
            shape: GroundShape::Level {
                yaw_rad,
                shoulder_m: shoulder.max(1.),
                half_width_m: half[1],
            },
            ..Self::pad(centre, half, yaw_rad, height, shoulder)
        }
    }

    pub fn knob(centre: [f32; 2], radius: f32, top: f32) -> Self {
        Self {
            centre,
            half_span_m: radius,
            elevation_m: top,
            shape: GroundShape::Knob,
        }
    }

    pub fn gorge(a: [f32; 2], b: [f32; 2], floor: [f32; 2], half_width_m: f32) -> Self {
        Self::segment(a, b, floor, half_width_m, GroundShape::Gorge)
    }

    pub fn gorge_water(a: [f32; 2], b: [f32; 2], level: [f32; 2], half_width_m: f32) -> Self {
        Self::segment(a, b, level, half_width_m, GroundShape::GorgeWater)
    }

    fn segment(
        a: [f32; 2],
        b: [f32; 2],
        heights: [f32; 2],
        width: f32,
        shape: fn(Segment) -> GroundShape,
    ) -> Self {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let half_span_m = (dx.hypot(dz) / 2.).max(1.);
        Self {
            centre: [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.],
            half_span_m,
            elevation_m: (heights[0] + heights[1]) / 2.,
            shape: shape(Segment {
                yaw_rad: dz.atan2(dx),
                half_width_m: width.max(0.),
                grade: (heights[1] - heights[0]) / (2. * half_span_m),
            }),
        }
    }

    pub fn gorge_water_at(features: &[Self], x: f32, z: f32) -> Option<(f32, [f32; 2])> {
        features
            .iter()
            .filter_map(|feature| {
                let GroundShape::GorgeWater(segment) = feature.shape else {
                    return None;
                };
                let (distance, level) = segment.sample(*feature, x, z);
                (distance < segment.half_width_m).then_some((distance, level, segment))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, level, segment)| {
                let speed = -gorge_flow_mps(segment.grade.abs()) * segment.grade.signum();
                let (sin, cos) = segment.yaw_rad.sin_cos();
                (level, [cos * speed, sin * speed])
            })
    }
    pub fn is_pad(&self) -> bool {
        matches!(
            self.shape,
            GroundShape::Pad { .. } | GroundShape::Level { .. }
        )
    }
    pub fn is_gorge_water(&self) -> bool {
        matches!(self.shape, GroundShape::GorgeWater(_))
    }
    pub fn reach(&self) -> f32 {
        let r = self.half_span_m;
        match self.shape {
            GroundShape::Plug { extent_m, .. } => (r + 400.).max(extent_m + 260.),
            GroundShape::Bed {
                half_width_m,
                shoulder_m,
                ..
            } => r + half_width_m + shoulder_m,
            GroundShape::Bank {
                half_width_m,
                shoulder_m,
                ..
            }
            | GroundShape::Pad {
                half_width_m,
                shoulder_m,
                ..
            }
            | GroundShape::Level {
                half_width_m,
                shoulder_m,
                ..
            } => r.hypot(half_width_m) + shoulder_m,
            GroundShape::Pit { half_width_m, .. } => r.max(half_width_m),
            GroundShape::Knob => r,
            GroundShape::Gorge(s) => r + s.half_width_m + GORGE_RELIEF_M / GORGE_WALL_SLOPE,
            GroundShape::GorgeWater(s) => r + s.half_width_m,
            GroundShape::Cone { .. } | GroundShape::Dike { .. } => r + 400.,
        }
    }
    /// How far (m) to each side the light reads the ground's slope near this feature: closer beside
    /// a narrow bank, a canal's, or the level street 8 m off it is shaded as the bank.
    /// Mirrored by `normal_step` in terrain_cdlod.wesl.
    pub(crate) fn light_step_m(&self) -> f32 {
        match self.shape {
            GroundShape::Bed { shoulder_m, .. } => (0.4 * shoulder_m).clamp(1., 8.),
            _ => 8.,
        }
    }
    pub(crate) fn near(&self, x: f64, z: f64, margin: f64) -> bool {
        self.half_span_m > 0.
            && (x - f64::from(self.centre[0]))
                .abs()
                .max((z - f64::from(self.centre[1])).abs())
                <= f64::from(self.reach()) + margin
    }
    /// Mirrored by crater_height in terrain_cdlod.wesl.
    pub fn height(self, x: f32, z: f32, h: f32) -> f32 {
        let [cx, cz] = self.centre;
        let (r, rim) = (self.half_span_m, self.elevation_m);
        if r == 0. {
            return h;
        }
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt();
        if d >= self.reach() {
            return h;
        }
        match self.shape {
            GroundShape::Pit {
                yaw_rad,
                depth_m,
                half_width_m,
            } => {
                let (sin, cos) = yaw_rad.sin_cos();
                let (dx, dz) = (x - cx, z - cz);
                let u = ((dx * cos + dz * sin) / r).hypot((dz * cos - dx * sin) / half_width_m);
                let y = rim + pit_level(u, depth_m);
                let t = ((u - 0.96) / 0.04).clamp(0., 1.);
                y + (h - y) * t * t * (3. - 2. * t)
            }
            GroundShape::Knob => {
                let u = d / r;
                let w = (1. - u * u) * (1. - u * u);
                h + (rim - h).max(0.) * w
            }
            GroundShape::Bed {
                yaw_rad,
                shoulder_m,
                half_width_m,
            } => {
                let segment = Segment {
                    yaw_rad,
                    half_width_m,
                    grade: 0.,
                };
                let (distance, floor) = segment.sample(self, x, z);
                let t = ((distance - half_width_m) / shoulder_m).clamp(0., 1.);
                h - (h - floor).max(0.) * (1. - t * t * (3. - 2. * t))
            }
            GroundShape::GorgeWater(_) => h,
            GroundShape::Gorge(segment) => {
                let (out, floor) = segment.sample(self, x, z);
                h.min(floor + GORGE_WALL_SLOPE * (out - segment.half_width_m).max(0.))
            }
            GroundShape::Bank {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
            | GroundShape::Pad {
                yaw_rad,
                shoulder_m,
                half_width_m,
            }
            | GroundShape::Level {
                yaw_rad,
                shoulder_m,
                half_width_m,
            } => {
                let (sin, cos) = yaw_rad.sin_cos();
                let (dx, dz) = (x - cx, z - cz);
                let u = (dx * cos + dz * sin).abs() - r;
                let v = (dz * cos - dx * sin).abs() - half_width_m;
                let out = u.max(0.).hypot(v.max(0.));
                if out >= shoulder_m {
                    return h;
                }
                let t = out / shoulder_m;
                rim + (h - rim) * (t * t * (3. - 2. * t))
            }
            GroundShape::Dike {
                axis: [axis_x, axis_z],
                half_width_m,
            } => {
                let dx = x - cx;
                let dz = z - cz;
                let along = (dx * axis_x + dz * axis_z).clamp(-r, r);
                let distance =
                    ((dx - axis_x * along).powi(2) + (dz - axis_z * along).powi(2)).sqrt();
                if distance >= half_width_m {
                    return h;
                }
                let t = distance / half_width_m;
                rim + (h - rim) * (t * t * (3. - 2. * t))
            }
            GroundShape::Plug { base_m, extent_m } => {
                let t = ((d - r) / (extent_m - r)).clamp(0., 1.);
                let wall = rim + (base_m - rim) * (t * t * (3. - 2. * t));
                let fade = ((d - extent_m) / 260.).clamp(0., 1.);
                wall + (h - wall) * (fade * fade * (3. - 2. * fade))
            }
            GroundShape::Cone {
                depth_m: depth,
                slope,
                extent_m: reach,
            } => {
                let profile = rim + crater_level(d / r, depth) - slope * (d - r).max(0.);

                let a = if reach > 0. {
                    if d >= reach {
                        return h;
                    }
                    ((d - r) / (reach - r)).clamp(0., 1.)
                } else {
                    ((d - r - 100.) / 300.).clamp(0., 1.)
                };
                profile + (h - profile) * (a * a * (3. - 2. * a))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gorge_cuts_a_floor_and_walls_into_the_ground_and_never_raises_it() {
        // A segment from (0, 0) to (400, 300): 500 m long, its floor from 200 m down to 190 m,
        // 40 m either side of its line, the walls rising GORGE_WALL_SLOPE per metre out.
        let g = GroundFeature::gorge([0., 0.], [400., 300.], [200., 190.], 40.);
        assert!(!g.is_pad());
        assert_eq!(g.reach(), 250. + 40. + GORGE_RELIEF_M / GORGE_WALL_SLOPE);
        // On the line and within the floor: the floor, linear along the segment.
        assert!((g.height(200., 150., 500.) - 195.).abs() < 1e-3);
        assert!((g.height(0., 0., 500.) - 200.).abs() < 1e-3);
        assert!((g.height(400., 300., 500.) - 190.).abs() < 1e-3);
        let (nx, nz) = (-0.6f32, 0.8f32);
        assert!((g.height(200. + 30. * nx, 150. + 30. * nz, 500.) - 195.).abs() < 1e-3);
        // Out across the wall: GORGE_WALL_SLOPE up for every metre past the floor's edge.
        let wall = g.height(200. + 100. * nx, 150. + 100. * nz, 500.);
        assert!(
            (wall - (195. + 60. * GORGE_WALL_SLOPE)).abs() < 0.01,
            "{wall}"
        );
        // Past the wall's top the land is untouched, and past the ends the cut rounds off.
        assert_eq!(g.height(200. + 400. * nx, 150. + 400. * nz, 500.), 500.);
        let beyond = g.height(400. + 0.8 * 100., 300. + 0.6 * 100., 500.);
        assert!(
            (beyond - (190. + 60. * GORGE_WALL_SLOPE)).abs() < 0.01,
            "{beyond}"
        );
        // Ground already below the cut stays as it was.
        assert_eq!(g.height(200., 150., 150.), 150.);
        // The next piece shares the joint's floor: one continuous canyon.
        let next = GroundFeature::gorge([400., 300.], [800., 300.], [190., 188.], 40.);
        let joint = next.height(400., 300., g.height(400., 300., 500.));
        assert!((joint - 190.).abs() < 1e-3, "{joint}");
    }

    #[test]
    fn gorge_water_stands_in_its_band_at_its_level_and_leaves_the_ground_alone() {
        let a = GroundFeature::gorge_water([0., 0.], [1000., 0.], [200., 199.], 300.);
        let b = GroundFeature::gorge_water([1000., 0.], [1000., 1000.], [339., 339.], 300.);
        assert_eq!(a.height(500., 0., 400.), 400.);
        assert_eq!(a.reach(), 500. + 300.);
        let recs = [a, b];
        // A river running toward +x, 1 m per km: about 2.7 m/s.
        let (level, flow) = GroundFeature::gorge_water_at(&recs, 500., 100.).unwrap();
        assert!((level - 199.5).abs() < 1e-3, "{level}");
        assert!(
            flow[0] > 2. && flow[0] < 3. && flow[1].abs() < 1e-3,
            "{flow:?}"
        );
        // Nearest segment wins: past the corner, b's lake, standing.
        let (level, flow) = GroundFeature::gorge_water_at(&recs, 1100., 600.).unwrap();
        assert_eq!((level, flow), (339., [0., 0.]));
        assert!(GroundFeature::gorge_water_at(&recs, 500., 301.).is_none());
    }

    #[test]
    fn a_knob_raises_the_ground_toward_its_top_and_never_lowers_it() {
        let knob = GroundFeature::knob([100., -50.], 200., 1700.);
        assert!(!knob.is_pad());
        assert_eq!(knob.reach(), 200.);
        // At its centre the ground reaches the top; half way out, (1 - 0.25)^2 of the rise.
        assert!((knob.height(100., -50., 1500.) - 1700.).abs() < 1e-3);
        let half = knob.height(200., -50., 1500.);
        assert!((half - (1500. + 200. * 0.5625)).abs() < 1e-2, "{half}");
        // Rising toward the centre, untouched at and past the radius.
        assert!(knob.height(250., -50., 1500.) < half);
        assert_eq!(knob.height(300., -50., 1500.), 1500.);
        assert_eq!(knob.height(100., 160., 1500.), 1500.);
        // Ground already above the top stays as it was.
        assert_eq!(knob.height(100., -50., 1800.), 1800.);
        // A second knob on the first's flank only adds: a ridge, never a notch.
        let next = GroundFeature::knob([250., -50.], 150., 1650.);
        let ridge = next.height(180., -50., knob.height(180., -50., 1500.));
        assert!(ridge >= knob.height(180., -50., 1500.));
    }

    #[test]
    fn a_pad_is_flat_inside_and_blends_over_its_shoulder() {
        // 200 × 100 m, its length turned 30° from +x toward +z, flat at 20 m, 30 m shoulder.
        let yaw = 30f32.to_radians();
        let pad = GroundFeature::pad([500., -200.], [100., 50.], yaw, 20., 30.);
        let (sin, cos) = yaw.sin_cos();
        let at = |along: f32, across: f32| {
            let x = 500. + along * cos - across * sin;
            let z = -200. + along * sin + across * cos;
            pad.height(x, z, 50.)
        };
        for (along, across) in [(0., 0.), (99., 0.), (-99., 49.), (60., -49.)] {
            assert!((at(along, across) - 20.).abs() < 1e-3, "{along} {across}");
        }
        // Half way across the shoulder, half way between: smoothstep(0.5) = 0.5.
        assert!((at(115., 0.) - 35.).abs() < 1e-3);
        assert!((at(0., 65.) - 35.).abs() < 1e-3);
        // Rising with distance out to the shoulder, untouched past it.
        assert!(at(0., 55.) < at(0., 70.));
        assert_eq!(at(131., 0.), 50.);
        assert_eq!(at(0., 81.), 50.);
        // The corners reach out diagonally, and the reach covers them.
        assert!(at(110., 60.) < 50.);
        assert!(pad.reach() >= 100f32.hypot(50.) + 30.);
        assert!(pad.near(500. + 130., -200., 0.));
    }
}
