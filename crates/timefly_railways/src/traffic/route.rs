//! Follow actual connected endpoints, never spatially adjacent parallel rails.
//! All coordinates are relative to the current track mesh, in metres.
use super::super::streetcars::DIRECTED;
use crate::prelude::*;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Graph<const TRAM: bool> {
    edges: Vec<Edge>,
    ends: HashMap<IVec2, Vec<(usize, bool)>>,
    /// The ends that lie inside a tunnel.
    buried: HashSet<IVec2>,
}

struct Edge {
    class: u8,
    /// Another network's track: trains may run on to it, but none starts there.
    guest: bool,
    points: Vec<Vec3>,
}

/// The centimetre a point falls in. Tracks work out the end they share separately, so
/// [`joint`] looks for it in the next centimetre too.
fn key(p: Vec3) -> IVec2 {
    (p.xz() * 100.).round().as_ivec2()
}

fn joint(p: Vec3, known: impl Fn(&IVec2) -> bool) -> IVec2 {
    let here = key(p);
    let beside = (0..9).map(|i| here + IVec2::new(i % 3 - 1, i / 3 - 1));
    std::iter::once(here)
        .chain(beside)
        .find(known)
        .unwrap_or(here)
}

impl Edge {
    fn end(&self, last: bool) -> Vec3 {
        self.points[if last { self.points.len() - 1 } else { 0 }]
    }

    fn heading(&self, reverse: bool) -> Vec2 {
        (self.end(!reverse) - self.end(reverse))
            .xz()
            .normalize_or_zero()
    }
}

// High-speed systems and urban vehicles stay on their own track type.
// Conventional services can share ordinary, freight and electrified track.
pub(super) fn network(class: u8) -> u8 {
    match class {
        1 | 3 | 4 => 1,
        _ => class,
    }
}

/// Whether a train can run on from one track to the other. A high-speed train carries on over
/// ordinary track where its own line ends (only its network's graph holds both).
fn compatible(a: u8, b: u8) -> bool {
    let joined = |class| match network(class) {
        super::HIGH_SPEED => 1,
        n => n,
    };
    joined(a) == joined(b)
}

/// The sharpest turn (as a cosine) a train takes where tracks part or cross, and where only two
/// meet: there it can go no other way, so a corner is a curve that lost its points. Match
/// tools/bakers/rail_joins.py.
const SWITCH: f32 = 0.82;
const CORNER: f32 = 0.3;

// Leave space for a full train on either side of the starting point.
pub fn margin(class: u8) -> f32 {
    match class {
        super::SUBWAY => 72.,
        super::LIGHT_RAIL | super::STRADDLE | super::SUSPENDED => 40.,
        _ => 120.,
    }
}

impl<const TRAM: bool> Graph<TRAM> {
    pub fn add(&mut self, class: u8, points: Vec<Vec3>) {
        self.insert(Edge {
            class,
            guest: false,
            points,
        });
    }

    /// Adds `other`'s tracks for trains to run on to.
    pub(super) fn invite(&mut self, other: &Self) {
        for e in &other.edges {
            self.insert(Edge {
                class: e.class,
                guest: true,
                points: e.points.clone(),
            });
        }
        self.buried.extend(&other.buried);
    }

    /// Marks an end of a track as inside a tunnel: a train that reaches it is out of sight.
    pub fn bury(&mut self, end: Vec3) {
        let at = joint(end, |k| self.ends.contains_key(k));
        self.buried.insert(at);
    }

    fn insert(&mut self, e: Edge) {
        if e.points.len() < 2 || e.end(true).xz().distance(e.end(false).xz()) < 0.1 {
            return;
        }
        for last in [false, true] {
            let at = joint(e.end(last), |k| self.ends.contains_key(k));
            self.ends
                .entry(at)
                .or_default()
                .push((self.edges.len(), last));
        }
        self.edges.push(e);
    }

    // Extend the seed in both directions. Ignore hairpins and favour the
    // straight continuation at a junction, even when a way is stored backwards.
    fn extend(&self, mut id: usize, mut rev: bool, seen: &mut HashSet<usize>) -> Vec<Vec3> {
        let backwards = rev;
        let mut result = Vec::new();
        loop {
            let edge = &self.edges[id];
            let end = edge.end(!rev);
            let heading = edge.heading(rev);
            let meeting = &self.ends[&joint(end, |k| self.ends.contains_key(k))];
            let sharpest = if TRAM {
                0.55
            } else if meeting.len() == 2 {
                CORNER
            } else {
                SWITCH
            };
            let next = meeting
                .iter()
                .copied()
                .filter_map(|(i, r)| {
                    let other = &self.edges[i];
                    let turn = heading.dot(other.heading(r));
                    if seen.contains(&i)
                        || (other.class & DIRECTED != 0 && r != backwards)
                        || turn < sharpest
                        || (end.y - other.end(r).y).abs() > 1.
                        || (!TRAM && !compatible(edge.class, other.class))
                    {
                        return None;
                    }
                    let score = turn + if edge.class == other.class { 0.03 } else { 0. };
                    Some((i, r, score))
                })
                .max_by(|a, b| a.2.total_cmp(&b.2));
            let Some((i, r, _)) = next else { break };
            seen.insert(i);
            let points = &self.edges[i].points;
            if r {
                result.extend(points.iter().rev().skip(1).copied());
            } else {
                result.extend_from_slice(&points[1..]);
            }
            (id, rev) = (i, r);
        }
        result
    }

    pub fn route(&self, eye: Vec3, resume: Option<(Vec2, u8)>) -> Option<Route> {
        let radius = if TRAM { 300. } else { 900. };
        let mut candidates = Vec::new();
        for (id, e) in self.edges.iter().enumerate() {
            if match resume {
                Some((_, class)) => !TRAM && !compatible(class, e.class),
                None => e.guest,
            } {
                continue;
            }
            let a = e.end(false).xz();
            let d = e.end(true).xz() - a;
            let t = ((eye.xz() - a).dot(d) / d.length_squared()).clamp(0., 1.);
            let distance = (eye.xz() - a - d * t).length();
            if distance <= if resume.is_some() { 1. } else { radius } {
                candidates.push((distance, id));
            }
        }
        candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, id) in candidates.into_iter().take(32) {
            let e = &self.edges[id];
            let mut seen = HashSet::from([id]);
            let mut points = self.extend(id, true, &mut seen);
            points.reverse();
            points.extend_from_slice(&e.points);
            points.extend(self.extend(id, false, &mut seen));
            // A reversing loop can close on the seed while walking backwards.
            // Put the join out of sight so the car keeps going past the fly.
            if TRAM && points[0].distance(*points.last().unwrap()) < 0.1 {
                points.pop();
                let far = (0..points.len())
                    .max_by(|&a, &b| {
                        points[a]
                            .distance_squared(eye)
                            .total_cmp(&points[b].distance_squared(eye))
                    })
                    .unwrap();
                points.rotate_left(far);
                points.push(points[0]);
            }
            let directed = TRAM && seen.iter().any(|&i| self.edges[i].class & DIRECTED != 0);
            let buried = [points[0], *points.last().unwrap()].map(|end| {
                self.buried
                    .contains(&joint(end, |k| self.buried.contains(k)))
            });
            let mut route = Route::new(points, e.class & !DIRECTED, eye);
            route.buried = buried;
            let offset = eye - route.at(route.nearest);
            // At grass height the fly can take minutes to cover 900 m.
            // Aim for about four seconds of approach at normal cruise.
            let reach = (offset.y.abs() * 3.2).clamp(100., radius);
            let approach = if TRAM { 32. } else { margin(e.class) };
            if route.length() < approach * 2.
                || offset.length() > radius + 100.
                || offset.xz().length() > reach
            {
                continue;
            }
            let heading = route.heading(route.nearest);
            // Keep the original direction across a 400 m track rebuild.
            if let Some((dir, _)) = resume {
                if dir.dot(heading).abs() < 0.94 {
                    continue;
                }
                if dir.dot(heading) < 0. {
                    if directed {
                        continue;
                    }
                    route.reverse();
                }
            } else if !directed
                && (route.nearest < approach
                    || (route.nearest > route.length() * 0.65
                        && route.length() - route.nearest >= approach))
            {
                route.reverse();
            }
            return Some(route);
        }
        None
    }
}

pub struct Route {
    points: Vec<(f32, Vec3)>,
    pub class: u8,
    pub nearest: f32,
    /// Whether it starts inside a tunnel, and whether it ends in one.
    pub buried: [bool; 2],
}

impl Route {
    fn new(points: Vec<Vec3>, class: u8, eye: Vec3) -> Self {
        let mut knots = vec![(0., points[0])];
        let (mut distance, mut nearest, mut best) = (0., 0., f32::INFINITY);
        for pair in points.windows(2) {
            let d = pair[1] - pair[0];
            let length = d.length();
            if length < 0.001 {
                continue;
            }
            let t = ((eye.xz() - pair[0].xz()).dot(d.xz()) / d.xz().length_squared()).clamp(0., 1.);
            let error = (pair[0] + t * d).xz().distance_squared(eye.xz());
            if error < best {
                best = error;
                nearest = distance + t * length;
            }
            distance += length;
            knots.push((distance, pair[1]));
        }
        Self {
            points: knots,
            class,
            nearest,
            buried: [false; 2],
        }
    }

    fn reverse(&mut self) {
        let length = self.length();
        self.points.reverse();
        self.buried.reverse();
        for (s, _) in &mut self.points {
            *s = length - *s;
        }
        self.nearest = length - self.nearest;
    }

    pub fn length(&self) -> f32 {
        self.points.last().unwrap().0
    }

    pub fn at(&self, s: f32) -> Vec3 {
        let i = self
            .points
            .partition_point(|(d, _)| *d < s)
            .clamp(1, self.points.len() - 1);
        let (a, p) = self.points[i - 1];
        let (b, q) = self.points[i];
        p.lerp(q, ((s - a) / (b - a)).clamp(0., 1.))
    }

    pub fn heading(&self, s: f32) -> Vec2 {
        // Past its end the route goes on as it was.
        let s = s.min(self.length() - 4.).max(4.);
        (self.at(s + 4.) - self.at(s - 4.)).xz().normalize_or_zero()
    }

    // Two bogie centres define the rigid body. Each car gets its own yaw and pitch.
    pub fn pose(&self, s: f32, length: f32) -> Transform {
        let rear = self.at(s - length * 0.35);
        let front = self.at(s + length * 0.35);
        let x = (front - rear).normalize_or(Vec3::X);
        let z = x.cross(Vec3::Y).normalize_or(Vec3::Z);
        Transform::from_translation((front + rear) * 0.5)
            .with_rotation(Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_connected_edges_in_either_order_and_prefers_the_straight_branch() {
        let mut graph = Graph::<false>::default();
        let a = Vec3::ZERO;
        let b = Vec3::X * 120.;
        let c = Vec3::X * 300.;
        graph.add(1, vec![a, b]);
        graph.add(1, vec![c, b]);
        graph.add(1, vec![b, c + Vec3::Z * 70.]);
        graph.add(1, vec![c + Vec3::Y * 6., c + Vec3::Y * 6. + Vec3::X * 100.]);
        graph.add(1, vec![c + Vec3::Z * 2., c + Vec3::Z * 2. + Vec3::X * 100.]);
        let route = graph.route(Vec3::new(120., 10., 0.), None).unwrap();
        assert_eq!(route.length(), 300.);
        assert_eq!(route.at(0.), a);
        assert_eq!(route.at(route.length()), c);
        assert!(graph.route(Vec3::Y * 1100., None).is_none());
        assert!(graph.route(Vec3::Z * 1500., None).is_none());
        assert!(graph.route(Vec3::new(160., 10., 350.), None).is_none());
        assert!(graph.route(Vec3::new(160., 150., 350.), None).is_some());
    }

    #[test]
    fn a_corner_is_a_curve_where_only_two_tracks_meet() {
        let mut graph = Graph::<false>::default();
        let (a, b) = (Vec3::X * 300., Vec3::new(400., 0., 170.));
        graph.add(1, vec![Vec3::ZERO, a]);
        graph.add(1, vec![a, b]);
        let length = |graph: &Graph<false>| graph.route(Vec3::X * 100., None).unwrap().length();
        assert!(length(&graph) > 490.);
        // With a third there it is a junction, and no train turns that sharply.
        graph.add(1, vec![a, Vec3::new(400., 0., -170.)]);
        assert_eq!(length(&graph), 300.);
    }

    #[test]
    fn tracks_share_an_end_despite_rounding() {
        let mut graph = Graph::<false>::default();
        // Either side of a whole centimetre and a half.
        let ends = [300.0049, 300.0051];
        graph.add(1, vec![Vec3::ZERO, Vec3::X * ends[0]]);
        graph.add(1, vec![Vec3::X * ends[1], Vec3::X * 600.]);
        graph.bury(Vec3::X * 600.005);
        let route = graph.route(Vec3::X * 200., None).unwrap();
        assert!(route.length() > 599.);
        assert_eq!(route.buried, [false, true]);
    }

    #[test]
    fn streetcars_use_short_routes_but_respect_direction_and_distance() {
        let mut graph = Graph::<true>::default();
        let point = |x| Vec3::X * x;
        graph.add(7 | DIRECTED, vec![point(0.), point(36.)]);
        graph.add(7 | DIRECTED, vec![point(36.), point(80.)]);
        graph.add(7 | DIRECTED, vec![point(120.), point(80.)]);
        let route = graph.route(point(4.), None).unwrap();
        assert_eq!(route.length(), 80.);
        assert_eq!(route.class, 7);
        assert_eq!(route.at(0.), Vec3::ZERO);
        assert!(graph.route(point(30.), Some((-Vec2::X, 7))).is_none());
        assert!(graph.route(Vec3::Z * 110., None).is_none());
        assert!(graph.route(Vec3::Y * 420., None).is_none());
    }

    #[test]
    fn a_turning_loop_continues_past_the_fly() {
        let mut graph = Graph::<true>::default();
        let point = |i| {
            let (s, c) = (std::f32::consts::TAU * (i % 12) as f32 / 12.).sin_cos();
            Vec3::new(c, 0., s) * 25.
        };
        for i in 0..12 {
            graph.add(7 | DIRECTED, vec![point(i), point(i + 1)]);
        }
        let route = graph.route(point(0), None).unwrap();
        assert!(route.nearest > 60. && route.length() - route.nearest > 60.);
        assert!(route.heading(route.nearest).dot(Vec2::Y) > 0.95);
    }

    #[test]
    fn short_urban_lines_stay_on_compatible_track_even_across_rebuilds() {
        use super::super::{LIGHT_RAIL, STRADDLE, SUBWAY, SUSPENDED};
        for (class, other) in [
            (SUBWAY, 4),
            (LIGHT_RAIL, SUBWAY),
            (STRADDLE, LIGHT_RAIL),
            (SUSPENDED, STRADDLE),
        ] {
            let mut graph = Graph::<false>::default();
            let end = Vec3::X * (2. * margin(class));
            graph.add(class, vec![Vec3::ZERO, end]);
            graph.add(other, vec![end, end + Vec3::X * 500.]);
            let route = graph.route(end * 0.5, None).unwrap();
            assert_eq!(route.class, class);
            assert_eq!(route.length(), end.x);
            assert!(graph.route(end * 0.5, Some((Vec2::X, other))).is_none());
            assert!(graph.route(end * 0.5, Some((Vec2::X, class))).is_some());
        }
    }

    #[test]
    fn reanchors_without_changing_position_or_reversing() {
        let mut graph = Graph::<false>::default();
        let origin = Vec3::X * 420.;
        graph.add(1, vec![Vec3::X * 950. - origin, -origin]);
        let nose = Vec3::X * 500.;
        let route = graph.route(nose - origin, Some((Vec2::X, 1))).unwrap();
        assert!(route.heading(route.nearest).dot(Vec2::X) > 0.999);
        assert!(nose.distance(route.at(route.nearest) + origin) < 0.01);
        assert!(graph.route(nose - origin, Some((Vec2::Y, 1))).is_none());
        assert!(
            graph
                .route(nose - origin + Vec3::Z * 3., Some((Vec2::X, 1)))
                .is_none()
        );
    }

    #[test]
    fn vehicles_on_opposite_sides_of_a_bend_take_independent_grades_and_headings() {
        let route = Route::new(
            vec![Vec3::ZERO, Vec3::X * 100., Vec3::new(200., 6., 30.)],
            1,
            Vec3::ZERO,
        );
        let lead = route.pose(110., 20.);
        let rear = route.pose(90., 20.);
        assert!(lead.translation.y > 0.5);
        assert!(lead.local_x().z > 0.25 && lead.local_x().y > 0.05);
        assert!(rear.local_x().dot(Vec3::X) > 0.999);
        assert!((rear.translation.x - 90.).abs() < 0.01);
        assert!(lead.local_y().y > 0.99);
    }
}
