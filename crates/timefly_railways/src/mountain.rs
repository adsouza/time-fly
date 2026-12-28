//! Infer a smoother track bed from the longitudinal profile. The source has
//! no surveyed grades or reliable tunnel flags. Stop at junctions and taper
//! to the shared elevation, so a branch never floats above its neighbours.
use super::bridge::{Profile, Structure};
use super::prelude::*;
use super::*;

const WINDOW: f64 = 400.;
const COVER: f32 = 8.;
// The roof starts just above the inside of the arch. Keep the ground
// above it so a view across a sloping portal cannot see behind the lining.
const APERTURE: f32 = 6.75;
const HALF: f32 = 2.65;

pub(super) fn grade(edges: &mut [Profile]) {
    let mut nodes = BTreeMap::<_, Vec<(usize, bool)>>::new();
    for (i, e) in edges.iter().enumerate() {
        if e.survey.is_some() {
            continue;
        }
        for (p, reverse) in [(e.a, false), (e.b, true)] {
            nodes.entry(bridge::key(p)).or_default().push((i, reverse));
        }
    }
    let mut seen = vec![false; edges.len()];
    let starts: Vec<_> = nodes
        .values()
        .filter(|n| n.len() != 2)
        .flatten()
        .copied()
        .collect();
    for (mut i, mut reverse) in starts
        .into_iter()
        .chain((0..edges.len()).map(|i| (i, false)))
    {
        if seen[i] || edges[i].survey.is_some() {
            continue;
        }
        let mut path = Vec::new();
        let mut distance = 0.;
        while !seen[i] {
            seen[i] = true;
            let edge = &edges[i];
            for k in 0..=edge.panels() {
                let j = if reverse { edge.panels() - k } else { k };
                path.push((distance, i, j, edge.ground[j]));
                if k < edge.panels() {
                    distance += f64::from(edge.step)
                }
            }
            let next = &nodes[&bridge::key(if reverse { edge.a } else { edge.b })];
            if next.len() != 2 {
                break;
            }
            let Some(&(other, rev)) = next.iter().find(|(id, _)| !seen[*id]) else {
                break;
            };
            i = other;
            reverse = rev;
        }
        if distance < 100. {
            continue;
        }
        // Fade the engineered grade back to the existing bridge approach
        // instead of stepping abruptly at the edge of its reservation.
        let mut water_distance = vec![WINDOW; path.len()];
        let mut previous = -WINDOW;
        for (k, &(s, i, j, _)) in path.iter().enumerate() {
            if edges[i].samples[j].is_some() {
                previous = s;
            }
            water_distance[k] = s - previous;
        }
        let mut next = distance + WINDOW;
        for (k, &(s, i, j, _)) in path.iter().enumerate().rev() {
            if edges[i].samples[j].is_some() {
                next = s;
            }
            water_distance[k] = water_distance[k].min(next - s);
        }
        let mut lo = 0;
        let mut hi = 0;
        for (k, &(s, i, j, h)) in path.iter().enumerate() {
            if edges[i].samples[j].is_some() {
                continue;
            }
            let r = WINDOW.min(s).min(distance - s);
            if r < 40. {
                continue;
            }
            while path[lo + 1].0 < s - r {
                lo += 1
            }
            while hi + 2 < path.len() && path[hi + 1].0 < s + r {
                hi += 1
            }
            let at = |k: usize, t: f64| {
                let (x, _, _, a) = path[k];
                let (y, _, _, b) = path[k + 1];
                a + (b - a) * ((t - x) / (y - x).max(1e-6)) as f32
            };
            // A chord over the shoulder of a ridge cuts into it. The same
            // chord across a hollow carries the rail above the valley floor.
            let left = at(lo, s - r);
            let right = at(hi, s + r);
            let relief = (left - h).abs().max((right - h).abs());
            let strength = ((relief - 8.) / 18.).clamp(0., 1.);
            let mid = (left + right) * 0.5;
            let factor = if mid > h { 1.0 } else { 0.78 };
            let offset = (mid - h) * strength * factor;
            let shift = offset.signum() * (offset.abs() - 1.).max(0.);
            edges[i].grade[j] = if shift < 0. {
                shift * (water_distance[k] / WINDOW).min(1.) as f32
            } else {
                shift
            };
        }
    }
}

#[derive(Default)]
pub struct Cuts {
    // 96 x 96 bins of 128 m around the render anchor. Only occupied
    // cells reference segments. Each pair stores xyz endpoints and radius.
    bins: HashMap<usize, Vec<[[f32; 4]; 2]>>,
}
impl Cuts {
    pub(super) fn add(&mut self, a: Vec3, b: Vec3) {
        self.push(a, b, HALF, APERTURE);
    }

    /// Opens the ground from `a` to `b` (metres from the centre), `half` to either side: a stair
    /// down from the street, with nothing to keep above it.
    pub fn open(&mut self, a: Vec2, b: Vec2, half: f32) {
        const SKY_M: f32 = 1e5;
        self.push(a.extend(0.).xzy(), b.extend(0.).xzy(), half, SKY_M);
    }

    fn push(&mut self, a: Vec3, b: Vec3, half: f32, aperture: f32) {
        let bin =
            |v: Vec2| ((v / 128.).floor().as_ivec2() + 48).clamp(IVec2::ZERO, IVec2::splat(95));
        let lo = bin(a.xz().min(b.xz()) - half);
        let hi = bin(a.xz().max(b.xz()) + half);
        for z in lo.y..=hi.y {
            for x in lo.x..=hi.x {
                self.bins
                    .entry((z * 96 + x) as usize)
                    .or_default()
                    .push([a.extend(half).to_array(), b.extend(aperture).to_array()]);
            }
        }
    }
    /// The `[min, max]` corners of the bins that hold a cutting, in the metres of `center`: a
    /// cutting is listed in every bin its width reaches, and the shader reads no other bin.
    pub fn areas(&self, center: DVec2) -> Vec<[DVec2; 2]> {
        self.bins
            .keys()
            .map(|cell| {
                let corner = DVec2::new((cell % 96) as f64, (cell / 96) as f64) - 48.;
                let min = center + corner * 128.;
                [min, min + 128.]
            })
            .collect()
    }
    pub fn rows(self, center: DVec2) -> Vec<[f32; 4]> {
        let mut rows = vec![[0f32; 4]];
        if !self.bins.is_empty() {
            rows[0] = [center.x as f32, center.y as f32, 96., 128.];
            rows.resize(1 + 96 * 96, [0.; 4]);
            for (cell, segments) in self.bins {
                rows[1 + cell] = [rows.len() as f32, segments.len() as f32, 0., 0.];
                rows.extend(segments.into_iter().flatten());
            }
        }
        rows
    }
}

const ROCK: [f32; 3] = [0.29, 0.235, 0.18];
const LINING: [f32; 3] = [0.052, 0.044, 0.038];
const STONE: [f32; 3] = [0.47, 0.42, 0.33];
const BED: [f32; 3] = [0.118, 0.103, 0.085];

impl Structure {
    fn portal(&mut self, p: Vec3, side: Vec3, dir: Vec3) {
        let y = Vec3::Y;
        for sign in [-1., 1.] {
            let foot = p + side * (sign * 3.32);
            self.beam(foot - y, foot + y * 4., side, 1.48, 2., STONE);
        }
        // The masonry above and beside the voussoirs closes the space
        // between the curved lining and the hillside.
        self.beam(
            p - side * 4.15 + y * 8.15,
            p + side * 4.15 + y * 8.15,
            dir,
            2.1,
            0.55,
            STONE,
        );
        for column in -8i32..=8 {
            let x = column as f32 * 0.45;
            let bottom = 4. + (3.12f32.powi(2) - x * x).max(0.).sqrt();
            self.beam(
                p + side * x + y * bottom,
                p + side * x + y * 8.,
                side,
                0.46,
                1.6,
                ROCK,
            );
        }
        let point = |i: usize| {
            let t = i as f32 * std::f32::consts::PI / 12.;
            p + y * 4. + (side * t.cos() + y * t.sin()) * 3.3
        };
        for i in 0..12 {
            let color = if i % 2 == 0 {
                STONE
            } else {
                [0.38, 0.33, 0.26]
            };
            self.beam(point(i), point(i + 1), dir, 2., 1.45, color);
        }
    }

    pub(super) fn cutting(
        &mut self,
        cuts: &mut Cuts,
        a: Vec3,
        b: Vec3,
        side: Vec3,
        depth: [f32; 2],
    ) {
        let y = Vec3::Y;
        let dir = (b - a).normalize_or_zero();
        cuts.add(a, b);
        self.beam(
            a - dir * 0.2 - y * 0.24,
            b + dir * 0.2 - y * 0.24,
            side,
            6.3,
            0.4,
            BED,
        );
        let bore = depth[0] >= COVER || depth[1] >= COVER;
        if (depth[0] >= COVER) != (depth[1] >= COVER) {
            self.portal(if depth[0] < COVER { a } else { b }, side, dir);
        }
        for sign in [-1., 1.] {
            let wall = side * sign;
            if bore {
                self.beam(
                    a + wall * 2.79 + y * 1.9,
                    b + wall * 2.79 + y * 1.9,
                    side,
                    0.42,
                    4.4,
                    LINING,
                );
            } else {
                // Strata on the exposed faces. Vary the ledges by layer.
                for k in 0..=(depth[0].max(depth[1]) + 0.8).min(COVER) as usize {
                    let offset =
                        wall * (2.92 + 0.05 * (k as f32 * 3.1).cos()) + y * (k as f32 + 0.18);
                    let color = if k % 2 == 0 { ROCK } else { [0.22, 0.19, 0.16] };
                    self.beam(
                        a + offset - dir * 0.12,
                        b + offset + dir * 0.12,
                        side,
                        0.68,
                        1.1,
                        color,
                    );
                }
            }
        }
        if bore {
            self.beam(
                a - dir * 0.18 + y * 7.45,
                b + dir * 0.18 + y * 7.45,
                side,
                6.6,
                1.4,
                ROCK,
            );
            for sign in [-1., 1.] {
                let offset = side * sign * 3.03 + y * 5.5;
                self.beam(
                    a + offset - dir * 0.15,
                    b + offset + dir * 0.15,
                    side,
                    0.8,
                    3.3,
                    ROCK,
                );
            }
            for k in 0..10 {
                let t = (k as f32 + 0.5) * std::f32::consts::PI / 10.;
                let radial = side * t.cos() + y * t.sin();
                let offset = y * 4. + radial * 2.8;
                self.beam(
                    a + offset - dir * 0.12,
                    b + offset + dir * 0.12,
                    radial,
                    0.46,
                    0.94,
                    LINING,
                );
            }
        }
    }

    pub(super) fn viaduct(
        &mut self,
        a: Vec3,
        b: Vec3,
        side: Vec3,
        drop: [f32; 2],
        pier: bool,
        end: bool,
    ) {
        let y = Vec3::Y;
        self.span(a, b, side, false, false, false);
        for (p, d, needed) in [(a, drop[0], pier), (b, drop[1], end)] {
            if !needed {
                continue;
            }
            let foot = p - y * (d.max(0.) + 3.);
            self.beam(foot, p - y * 1.1, side, 4.3, 2.6, STONE);
            self.beam(p - y * 2., p - y * 0.78, side, 6.3, 3.1, ROCK);
            if drop[0] > 6. && drop[1] > 6. {
                let along = (b - a).normalize_or_zero();
                for sign in [-1., 1.] {
                    self.beam(
                        p - y * 5.,
                        p + along * sign * 4. - y * 1.2,
                        side,
                        3.6,
                        0.85,
                        STONE,
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn edge(a: f64, b: f64, peak: f32) -> Profile {
        let n = ((a - b).abs() / 10.) as usize;
        Profile {
            survey: None,
            class: 0,
            a: DVec2::new(a, 0.),
            b: DVec2::new(b, 0.),
            step: 10.,
            ground: (0..=n)
                .map(|i| {
                    let x = a + (b - a) * i as f64 / n as f64;
                    1200. + peak * (1. - (x.abs() / 400.).min(1.) as f32)
                })
                .collect(),
            samples: vec![None; n + 1],
            grade: vec![0.; n + 1],
            connected_wet_end: false,
            sunk: mouths::Sunk::No,
            open: Vec::new(),
        }
    }
    #[test]
    fn bed_follows_connected_track_in_both_directions() {
        for peak in [40., -40.] {
            let mut path = [edge(-500., 0., peak), edge(500., 0., peak)];
            grade(&mut path);
            let shift = path[0].grade[50];
            assert_eq!(shift, path[1].grade[50]);
            assert!(shift * peak < 0. && shift.abs() > COVER);
            assert!(
                path[0]
                    .grade
                    .iter()
                    .any(|h| h.abs() > 2. && h.abs() < COVER)
            );
            assert_eq!(path[0].grade[0], 0.);
        }
    }
    #[test]
    fn flat_tracks_and_junctions_keep_their_levels() {
        let mut tracks = [
            edge(-500., 0., 40.),
            edge(500., 0., 40.),
            edge(0., 300., 40.),
        ];
        grade(&mut tracks);
        assert_eq!(tracks[0].grade[50], 0.);
        assert_eq!(tracks[2].grade[0], 0.);
        let mut flat = [edge(-500., 500., 0.)];
        grade(&mut flat);
        assert_eq!(flat[0].render_panels(), 1);
    }
    #[test]
    fn portal_cuts_are_indexed_across_bin_boundaries() {
        let mut cuts = Cuts::default();
        let mut mesh = Structure::default();
        mesh.cutting(
            &mut cuts,
            Vec3::new(-4., 10., 0.),
            Vec3::new(4., 10., 0.),
            Vec3::Z,
            [6., 10.],
        );
        assert_eq!(cuts.bins.len(), 4);
        assert!(
            cuts.bins
                .values()
                .all(|v| v[0][0][3] == HALF && v[0][1][3] == APERTURE)
        );
        // The four bins round the origin, 128 m square, moved with the anchor.
        let center = DVec2::new(1000., -500.);
        let mut areas = cuts.areas(center);
        areas.sort_by(|[a, _], [b, _]| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        assert_eq!(areas[0], [center - 128., center]);
        assert_eq!(areas[3], [center, center + 128.]);
        assert!(mesh.mesh().is_some());
    }

    #[test]
    fn viaduct_omits_flared_buttresses_at_cliff_abutments() {
        let mut mesh = Structure::default();
        mesh.viaduct(
            Vec3::new(0., 30., 0.),
            Vec3::new(10., 30., 0.),
            Vec3::Z,
            [20., 20.],
            true,
            false,
        );
        let mut abutment = Structure::default();
        abutment.viaduct(
            Vec3::new(0., 30., 0.),
            Vec3::new(10., 30., 0.),
            Vec3::Z,
            [20., 2.],
            true,
            false,
        );
        assert!(
            mesh.mesh().unwrap().count_vertices() > abutment.mesh().unwrap().count_vertices(),
            "cliff abutment panels must omit outward flared buttresses"
        );
    }

    #[test]
    fn valley_viaduct_keeps_full_grade_across_dry_hollow_near_creek() {
        let mut path = [edge(-500., 0., -40.), edge(500., 0., -40.)];
        // A narrow creek sample at the valley floor must not collapse the viaduct grade.
        path[0].samples[50] = Some(bridge::Level {
            water: 1160.,
            distance: 0.,
        });
        grade(&mut path);
        let beside_creek = path[0].grade[45];
        assert!(
            beside_creek > 15.,
            "valley viaduct beside creek collapsed to {beside_creek}"
        );
    }
}
