//! Cable-drawn railways run independently of the mainline train dispatcher.
//! Distances along both directions are measured on the same bed we draw.
mod model;
use super::{bridge::Structure, *};
use std::collections::HashSet;
use timefly_core::deep_time::CalendarYear;
pub(super) use timefly_core::transport::cable::Kind;
use timefly_core::transport::{cable::lines, local as project};

const TUNNEL: u8 = 255;
const DWELL: f64 = 10.;

pub(super) fn collect(build: &mut Build, scene: &TerrainScene, center: DVec2, year: CalendarYear) {
    let basis = scene.grid.spec.frame().basis();
    let mut drawn = HashSet::new();
    for line in lines().filter(|l| l.runs(year)) {
        let Some(first) = project(&basis, &line.out[0]) else {
            continue;
        };
        // Every path in this bake is shorter than 6 km.
        if first.distance(center) > BUILDING_RADIUS + 6000. {
            continue;
        }
        let (Some(out), Some(back)) = (path(&basis, line.out), path(&basis, line.back)) else {
            continue;
        };
        if clear(build, [&out, &back], center) {
            lay(build, scene, (center, &mut drawn), &line, (&out, &back));
        }
    }
}

/// A line's points in the region's frame, with each span's byte, if all lie on its side.
fn path(basis: &FrameBasis, points: &[[u8; 9]]) -> Option<Vec<SpanPoint>> {
    points
        .iter()
        .map(|p| Some((project(basis, p)?, p[8])))
        .collect()
}

/// Keeps the line's open spans clear of other building; whether any comes within [`RADIUS`] of
/// `center`.
fn clear(build: &mut Build, paths: [&[SpanPoint]; 2], center: DVec2) -> bool {
    let mut nearby = false;
    for points in paths {
        for pair in points.windows(2) {
            let [(a, _), (b, span)] = [pair[0], pair[1]];
            if span != TUNNEL {
                build.clearance.add(a, b, true);
                nearby |= a.distance(center) < RADIUS || b.distance(center) < RADIUS;
            }
        }
    }
    nearby
}

/// A line point in the region's frame and its span's byte.
type SpanPoint = (DVec2, u8);

/// Lays a line's track out and back (spans already `drawn` shared) and its car.
fn lay(
    build: &mut Build,
    scene: &TerrainScene,
    (center, drawn): (DVec2, &mut HashSet<(IVec2, IVec2)>),
    line: &timefly_core::transport::cable::Line,
    (out, back): (&[SpanPoint], &[SpanPoint]),
) {
    let mut fit = |points: &[SpanPoint]| {
        Path::fit(
            points,
            center,
            &mut build.structures,
            drawn,
            line.kind,
            |p| drawn_ground_m(&scene.grid, &scene.settings, p.x, p.y, 0),
        )
    };
    let out = fit(out);
    let back = (!back.is_empty()).then(|| fit(back));
    let car = Car::new(line.kind, line.id, out, back);
    car.reserve_beds(&mut build.beds);
    build.cars.push(car);
}

struct Path {
    // Distance, position, and whether the preceding segment is underground.
    knots: Vec<(f32, Vec3, bool)>,
}

fn endpoint(p: Vec3) -> IVec2 {
    (p.xz() * 100.).round().as_ivec2()
}

impl Path {
    fn fit(
        points: &[SpanPoint],
        center: DVec2,
        mesh: &mut Structure,
        drawn: &mut HashSet<(IVec2, IVec2)>,
        kind: Kind,
        ground: impl Fn(DVec2) -> f32,
    ) -> Self {
        let mut samples = vec![(points[0].0, 0)];
        for pair in points.windows(2) {
            let (a, _) = pair[0];
            let (b, span) = pair[1];
            let count = (a.distance(b) / 6.).ceil() as usize;
            for i in 1..=count {
                samples.push((a.lerp(b, i as f64 / count as f64), span));
            }
        }
        // A shallow approach at each end of a mapped bridge avoids abrupt
        // changes in pitch. Leave tunnels in the clock but out of the mesh.
        let mut rise = vec![0f32; samples.len()];
        for i in 1..samples.len() {
            if samples[i].1 == 1 {
                rise[i] =
                    (rise[i - 1] + samples[i].0.distance(samples[i - 1].0) as f32 * 0.1).min(8.);
            }
        }
        *rise.last_mut().unwrap() = 0.;
        for i in (1..samples.len()).rev() {
            rise[i - 1] =
                rise[i - 1].min(rise[i] + samples[i].0.distance(samples[i - 1].0) as f32 * 0.1);
        }
        let mut knots = Vec::with_capacity(samples.len());
        let mut distance = 0.;
        let mut pier = 0.;
        for ((p, span), height) in samples.into_iter().zip(rise) {
            let offset = p - center;
            let y = ground(p) + 0.34 + height - curvature_drop_m(offset.length()) as f32;
            let b = Vec3::new(offset.x as f32, y, offset.y as f32);
            if let Some(&(_, a, _)) = knots.last() {
                let length = b.distance(a);
                if length < 0.01 {
                    continue;
                }
                distance += length;
                // The two Powell lines share downtown rails. Return paths
                // also reuse the main track on either side of a passing loop.
                let pair = (endpoint(a), endpoint(b));
                if span != TUNNEL && !drawn.contains(&(pair.1, pair.0)) && drawn.insert(pair) {
                    let side = (b - a).cross(Vec3::Y).normalize_or_zero();
                    let street = kind != Kind::Funicular;
                    if !street {
                        mesh.beam(
                            a - Vec3::Y * 0.19,
                            b - Vec3::Y * 0.19,
                            side,
                            2.45,
                            0.31,
                            [0.24, 0.21, 0.18],
                        );
                        if height > 1. && distance >= pier {
                            mesh.beam(
                                b - Vec3::Y * (height + 2.),
                                b - Vec3::Y * 0.22,
                                side,
                                1.08,
                                1.05,
                                [0.35, 0.32, 0.29],
                            );
                            pier = distance + 22.;
                        }
                    }
                    // Flush rails and a narrow cable slot leave the street visible.
                    let gauge = if street { 0.533 } else { 0.72 };
                    for z in [-gauge, 0., gauge] {
                        let delta = side * z;
                        let color = if z == 0. {
                            [0.035, 0.03, 0.025]
                        } else {
                            [0.54, 0.55, 0.56]
                        };
                        let edge = side * if z == 0. { 0.085 } else { 0.056 };
                        mesh.face(
                            [
                                a + delta - edge,
                                a + delta + edge,
                                b + delta + edge,
                                b + delta - edge,
                            ],
                            color,
                        );
                    }
                }
            }
            knots.push((distance, b, span == TUNNEL));
        }
        Self { knots }
    }

    fn length(&self) -> f32 {
        self.knots.last().unwrap().0
    }

    fn sample(&self, s: f32) -> (Vec3, bool) {
        let i = self
            .knots
            .partition_point(|k| k.0 < s)
            .clamp(1, self.knots.len() - 1);
        let (lo, a, _) = self.knots[i - 1];
        let (hi, b, hidden) = self.knots[i];
        (a.lerp(b, ((s - lo) / (hi - lo)).clamp(0., 1.)), hidden)
    }

    fn pose(&self, t: f32, reverse: bool) -> (Transform, bool) {
        let s = 4. + (self.length() - 8.) * t;
        let (p, hidden) = self.sample(s);
        let axis = self.sample(s + 2.5).0 - self.sample(s - 2.5).0;
        let x = if reverse { -axis } else { axis }.normalize_or(Vec3::X);
        let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
        let rotation = Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z));
        (
            Transform::from_translation(p).with_rotation(rotation),
            hidden,
        )
    }
}

#[derive(Component)]
pub(super) struct Car {
    pub(super) kind: Kind,
    out: Path,
    back: Option<Path>,
    phase: f64,
    travel: f64,
}

impl Car {
    fn reserve_beds(&self, beds: &mut urban::Beds) {
        for path in std::iter::once(&self.out).chain(&self.back) {
            for pair in path.knots.windows(2) {
                let (_, b, tunnel) = pair[1];
                if !tunnel {
                    beds.add(pair[0].1, b);
                }
            }
        }
    }

    fn new(kind: Kind, id: u32, out: Path, back: Option<Path>) -> Self {
        // Give the two Powell branches a common clock with staggered
        // departures so both cars can use the same pair of downtown tracks.
        let (phase, travel) = match kind {
            Kind::Mason => (0., 800.),
            Kind::Hyde => (0.25, 800.),
            _ => (
                f64::from(id % 997) / 997.,
                f64::from(out.length() - 8.) / 4.,
            ),
        };
        Self {
            kind,
            out,
            back,
            phase,
            travel,
        }
    }

    pub(super) fn mesh(&self) -> Mesh {
        model::car(self.kind)
    }

    fn pose(&self, time: f64) -> (Transform, bool) {
        let leg = self.travel + DWELL;
        let clock = (time + self.phase * 2. * leg).rem_euclid(2. * leg);
        let returning = clock >= leg;
        let local = if returning { clock - leg } else { clock };
        let pose = |back: bool, t: f32| {
            if !back {
                self.out.pose(t, false)
            } else if let Some(path) = &self.back {
                path.pose(t, matches!(self.kind, Kind::Funicular | Kind::California))
            } else {
                self.out.pose(1. - t, false)
            }
        };
        if local < self.travel {
            // Brief acceleration and braking ramps around constant-speed running.
            let t = local / self.travel;
            let ramp = (3. / self.travel).min(0.25);
            let edge = t.min(1. - t);
            let u = if edge < ramp {
                0.5 * edge * edge / ramp
            } else {
                edge - 0.5 * ramp
            } / (1. - ramp);
            return pose(returning, if t < 0.5 { u } else { 1. - u } as f32);
        }
        let (mut p, hidden) = pose(returning, 1.);
        let (next, _) = pose(!returning, 0.);
        let t = ((local - self.travel) / DWELL) as f32;
        p.translation = p.translation.lerp(next.translation, t);
        p.rotation = p.rotation.slerp(next.rotation, t);
        (p, hidden)
    }
}

/// Short sections follow the grade of the funicular without filling the
/// space under its uphill end with a single upright box.
pub(super) fn body(mesh: &Mesh) -> crate::scene::obstacles::mobile::Body {
    crate::scene::obstacles::mobile::Body::grouped::<9>(mesh, |p| {
        let level = if p.y < 0.7 {
            0
        } else if p.y < 2.6 {
            1
        } else {
            2
        };
        level * 3
            + if p.x < -1.5 {
                0
            } else if p.x > 1.5 {
                2
            } else {
                1
            }
    })
}

pub(super) fn move_cars(
    time: Res<Time<Virtual>>,
    mut cars: Query<(&Car, &mut Transform, &mut Visibility)>,
) {
    for (car, mut transform, mut visibility) in &mut cars {
        let (pose, hidden) = car.pose(time.elapsed_secs_f64());
        *transform = pose;
        *visibility = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

#[cfg(test)]
mod tests;
