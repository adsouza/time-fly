//! Where a line runs into a tunnel. The tiles hold no tunnels, so a surface line stops at the
//! mouth. The track comes down to it between walls, and runs on inside for a train's length:
//! a train goes in, and the end of its line is out of sight.
use std::collections::{BTreeMap, HashMap};

use super::bridge::{Profile, Structure, key};
use super::mountain::Cuts;
use super::prelude::*;
use super::{Edge, Panel, streetcars, traffic, urban::Style};

/// How deep the rails lie under the ground at the mouth (m): a train, its wires and the roof.
const DEPTH: f32 = 6.4;
/// How deep they lie inside (m), clear of the ground cut away over the ramp.
const INSIDE: f32 = 9.;
/// How far inside they reach that depth (m).
const SETTLE: f64 = 40.;
/// How steeply the track comes down, and the steepest it may where something stands in the way.
const GRADE: f32 = 0.055;
const STEEPEST: f32 = 0.11;
/// Tracks closer together than this (m) share a trench and a mouth: with a wall each, one's
/// would stand in the other's way.
const SHARED: f64 = 5.4;

const CONCRETE: [f32; 3] = [0.43, 0.41, 0.37];
const COPING: [f32; 3] = [0.52, 0.5, 0.45];
const DARK: [f32; 3] = [0.05, 0.047, 0.043];
const BED: [f32; 3] = [0.118, 0.103, 0.085];

/// The head room inside, from the rails to the roof (m).
const ROOM: f32 = 5.1;
/// From the middle of the track to the middle of its wall (m), and half the wall.
const WALL: f32 = 2.98;
const HALF_WALL: f32 = 0.3;

/// Which part of a tunnel's approach an edge is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sunk {
    #[default]
    No,
    /// The open ramp down.
    Ramp,
    /// The track inside.
    Bore,
}

/// A tunnel's mouth, relative to the centre of the build, and the way in.
#[derive(Clone, Copy, Debug)]
pub struct Mouth {
    at: DVec2,
    way: DVec2,
    class: u8,
}

impl Mouth {
    /// The mouth of a track that sends no trains of its own.
    pub(super) fn new(at: DVec2, way: DVec2) -> Self {
        Self { at, way, class: 0 }
    }
}

/// The mouths at the ends of `edge` that lie on its part `lo..hi` within reach.
pub(super) fn of(edge: &Edge, lo: f64, hi: f64) -> impl Iterator<Item = Mouth> {
    let first = (edge.mouths[0] && lo == 0.).then_some((edge.a, -edge.unit));
    let last = (edge.mouths[1] && hi == edge.length).then_some((edge.b, edge.unit));
    let class = edge.class;
    [first, last]
        .into_iter()
        .flatten()
        .map(move |(at, way)| Mouth { at, way, class })
}

/// The track inside a mouth.
#[derive(Debug)]
pub(super) struct Bore {
    mouth: Mouth,
    length: f64,
    open: [bool; 2],
}

impl Bore {
    /// Its profile, from the ground above it (`sample`).
    pub fn profile(self, sample: impl FnOnce(DVec2, DVec2) -> Profile) -> Profile {
        let Mouth { at, way, class } = self.mouth;
        let mut p = sample(at, at + way * self.length);
        p.class = class;
        p.sunk = Sunk::Bore;
        p.open = vec![self.open; p.panels()];
        // It runs on level, unless the ground above falls away. Water above it is no matter.
        p.samples.fill(None);
        let level = p.ground[0] - DEPTH;
        for (i, (grade, ground)) in p.grade.iter_mut().zip(&p.ground).enumerate() {
            let inside = (f64::from(p.step) * i as f64 / SETTLE).min(1.) as f32;
            *grade = (-DEPTH - (INSIDE - DEPTH) * inside).min(level - ground);
        }
        p
    }
}

/// Whether trains run along the edge on the ground.
fn grounded(e: &Profile) -> bool {
    e.class & streetcars::NETWORK == 0
        && e.samples.iter().all(Option::is_none)
        && e.survey
            .is_none_or(|s| s.style == Style::Ground && s.at(0.) == 0. && s.at(1.) == 0.)
}

type Key = (i32, i32);

/// Brings the track down to each mouth it can reach, and returns the tracks inside them. At a
/// mouth straight off a bridge the line just ends.
pub(super) fn sink(edges: &mut [Profile], mouths: &[Mouth]) -> Vec<Bore> {
    if mouths.is_empty() {
        return Vec::new();
    }
    let mut joined: HashMap<Key, Vec<(Key, f64)>> = HashMap::new();
    let mut fixed: HashMap<Key, bool> = HashMap::new();
    for e in edges.iter().filter(|e| e.class & streetcars::NETWORK == 0) {
        let (a, b, length) = (key(e.a), key(e.b), e.a.distance(e.b));
        joined.entry(a).or_default().push((b, length));
        joined.entry(b).or_default().push((a, length));
        for k in [a, b] {
            *fixed.entry(k).or_default() |= !grounded(e);
        }
    }
    let mut depths: HashMap<Key, (f32, f32)> = HashMap::new();
    let mut dug = Vec::new();
    for mouth in mouths {
        let Some((near, grade)) = ramp(key(mouth.at), &joined, &fixed) else {
            continue;
        };
        for (k, distance) in near {
            let depth = DEPTH - grade * distance as f32;
            let old = depths.entry(k).or_insert((0., grade));
            if depth > old.0 {
                *old = (depth, grade);
            }
        }
        dug.push(*mouth);
    }
    for e in edges.iter_mut().filter(|e| grounded(e)) {
        let ends = [e.a, e.b].map(|p| depths.get(&key(p)).copied().unwrap_or_default());
        if ends[0].0.max(ends[1].0) <= 0. {
            continue;
        }
        e.sunk = Sunk::Ramp;
        let panels = e.panels();
        for (i, grade) in e.grade.iter_mut().enumerate() {
            let from = |(depth, grade): (f32, f32), i: usize| depth - grade * e.step * i as f32;
            let depth = from(ends[0], i).max(from(ends[1], panels - i));
            *grade = grade.min(-depth);
        }
    }
    share(edges);
    let beside = |m: &Mouth| {
        let near = |sign: f64| {
            dug.iter().any(|o| {
                let d = o.at - m.at;
                m.way.dot(o.way) > 0.9
                    && d.dot(m.way).abs() < 30.
                    && (1. ..SHARED).contains(&(d.dot(m.way.perp()) * sign))
            })
        };
        [near(-1.), near(1.)]
    };
    dug.iter()
        .map(|m| Bore {
            mouth: *m,
            length: f64::from(traffic::route::margin(m.class)) + SETTLE,
            open: beside(m),
        })
        .collect()
}

/// How far the joints near a mouth lie from it along the track, and how steeply the track comes
/// down to it. None where there is no room to.
fn ramp(
    mouth: Key,
    joined: &HashMap<Key, Vec<(Key, f64)>>,
    fixed: &HashMap<Key, bool>,
) -> Option<(BTreeMap<Key, f64>, f32)> {
    let run = f64::from(DEPTH / GRADE);
    let mut room = run;
    let mut near = BTreeMap::from([(mouth, 0.)]);
    let mut queue = vec![mouth];
    while let Some(k) = queue.pop() {
        let distance = near[&k];
        let ends = joined.get(&k)?;
        // The far end of the line stays on the ground too.
        if fixed[&k] || (k != mouth && ends.len() == 1) {
            room = room.min(distance);
            continue;
        }
        for &(next, length) in ends {
            let there = distance + length;
            if there < run && near.get(&next).is_none_or(|&d| there < d) {
                near.insert(next, there);
                queue.push(next);
            } else if there >= run {
                near.entry(next).or_insert(there);
            }
        }
    }
    let grade = DEPTH / room as f32;
    (grade <= STEEPEST).then_some((near, grade))
}

/// Finds which panels of the ramps lie beside another.
fn share(edges: &mut [Profile]) {
    let sunk: Vec<_> = edges
        .iter()
        .filter(|e| e.sunk == Sunk::Ramp)
        .map(|e| (e.a, e.b))
        .collect();
    for e in edges.iter_mut().filter(|e| e.sunk == Sunk::Ramp) {
        let way = (e.b - e.a).normalize();
        let panels = e.panels();
        e.open = (0..panels)
            .map(|i| {
                let p = e.a.lerp(e.b, (i as f64 + 0.5) / panels as f64);
                let mut open = [false; 2];
                for &(a, b) in &sunk {
                    let d = b - a;
                    let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
                    let to = a + d * t - p;
                    if to.length() < SHARED && way.dot(d.normalize()).abs() > 0.9 {
                        let side = to.dot(way.perp());
                        open[0] |= side < -1.;
                        open[1] |= side > 1.;
                    }
                }
                open
            })
            .collect();
    }
}

/// The ends of `panel`, `up` over the rails at each, a little past the joints with the next ones.
fn along(panel: &Panel, up: [f32; 2]) -> (Vec3, Vec3) {
    let past = (panel.here - panel.prev).normalize_or_zero() * 0.1;
    (
        panel.prev - past + Vec3::Y * up[0],
        panel.here + past + Vec3::Y * up[1],
    )
}

impl Structure {
    /// A panel of the way into a tunnel, its rails `depth` under the ground at each end: a
    /// trench down the ramp, then the mouth and the tunnel.
    pub(super) fn trench(
        &mut self,
        cuts: &mut Cuts,
        profile: &Profile,
        panel: &Panel,
        depth: [f32; 2],
    ) {
        if depth[0].max(depth[1]) < 0.05 {
            return;
        }
        cuts.add(panel.prev, panel.here);
        let bore = profile.sunk == Sunk::Bore;
        let open = profile
            .open
            .get(panel.index - 1)
            .copied()
            .unwrap_or_default();
        let (p, q) = along(panel, [-0.24; 2]);
        self.beam(p, q, panel.across, 6.2, 0.4, BED);
        for (sign, open) in [(-1., open[0]), (1., open[1])] {
            if !open {
                self.trench_wall(panel, sign, depth, bore);
            }
        }
        if bore {
            self.tunnel(panel, open, depth[0], profile.panels());
        }
    }

    /// The wall of a trench or of the tunnel (`bore`) on one side, `sign` of the way across.
    fn trench_wall(&mut self, panel: &Panel, sign: f32, depth: [f32; 2], bore: bool) {
        let side = panel.across;
        let wall = side * (sign * WALL);
        let (top, color) = if bore {
            ([ROOM + 0.2; 2], DARK)
        } else {
            (depth.map(|d| d.max(0.) + 0.9), CONCRETE)
        };
        // From under the bed to the top, as a sloping beam would lean away from the wall.
        let (p, q) = along(panel, [0.; 2]);
        self.wall([p + wall, q + wall], side * HALF_WALL, top, color);
        if !bore {
            let (p, q) = along(panel, top.map(|t| t + 0.08));
            self.beam(p + wall, q + wall, side, 0.8, 0.16, COPING);
        }
    }

    /// The tunnel's roof, the face over its mouth, `depth` under the ground, at its first panel
    /// and the wall at the end of its last (`panels`).
    fn tunnel(&mut self, panel: &Panel, open: [bool; 2], depth: f32, panels: usize) {
        let (a, b, side, y) = (panel.prev, panel.here, panel.across, Vec3::Y);
        let dir = (b - a).normalize_or_zero();
        // The roof reaches to the walls, or half way to the next track.
        let reach = |sign: f32, open: bool| side * sign * if open { 2.7 } else { WALL + HALF_WALL };
        let (left, right) = (reach(-1., open[0]), reach(1., open[1]));
        let width = (right - left).length();
        let middle = (left + right) * 0.5;
        let (p, q) = along(panel, [ROOM + 0.3; 2]);
        self.beam(p + middle, q + middle, side, width, 0.6, DARK);
        if panel.index == 1 {
            // The face over the mouth, up to a parapet over the street.
            let face = depth + 1. - ROOM;
            let at = a + y * (ROOM + face * 0.5);
            self.beam(at + left, at + right, dir, 0.9, face, CONCRETE);
            let cap = a + y * (ROOM + face + 0.08);
            self.beam(cap + left, cap + right, dir, 1.2, 0.16, COPING);
        }
        if panel.index == panels {
            let end = b + y * (ROOM * 0.5);
            self.beam(end + left, end + right, dir, 0.4, ROOM + 0.6, DARK);
        }
    }

    /// An upright wall on the line `foot`, `half` its thickness, up to `top` over each end.
    fn wall(&mut self, foot: [Vec3; 2], half: Vec3, top: [f32; 2], color: [f32; 3]) {
        let y = Vec3::Y;
        let [low, high] = [[-0.5; 2], top].map(|h| [foot[0] + y * h[0], foot[1] + y * h[1]]);
        for (sign, [i, j]) in [(-1., [0, 1]), (1., [1, 0])] {
            let out = half * sign;
            self.face(
                [low[i] + out, low[j] + out, high[j] + out, high[i] + out],
                color,
            );
        }
        for end in [0, 1] {
            let [i, j] = if end == 0 { [1., -1.] } else { [-1., 1.] };
            self.face(
                [
                    low[end] + half * i,
                    low[end] + half * j,
                    high[end] + half * j,
                    high[end] + half * i,
                ],
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::urban::Survey;
    use super::*;

    fn edge(a: [f64; 2], b: [f64; 2]) -> Profile {
        let (a, b) = (DVec2::from(a), DVec2::from(b));
        let mut e = Profile::flat(a, b);
        let n = (a.distance(b) / 10.).ceil() as usize;
        e.class = traffic::SUBWAY;
        e.samples = vec![None; n + 1];
        e.ground = vec![50.; n + 1];
        e.grade = vec![0.; n + 1];
        e.step = (a.distance(b) / n as f64) as f32;
        e
    }

    fn mouth(at: [f64; 2]) -> Mouth {
        Mouth {
            at: at.into(),
            way: DVec2::X,
            class: traffic::SUBWAY,
        }
    }

    #[test]
    fn the_track_comes_down_to_the_mouth_and_runs_on_inside() {
        let mut edges = [edge([-400., 0.], [-50., 0.]), edge([0., 0.], [-50., 0.])];
        let bores = sink(&mut edges, &[mouth([0., 0.])]);
        assert!((edges[1].grade[0] + DEPTH).abs() < 1e-3);
        // Both edges agree at their joint, and the far ground keeps its level.
        let joint = [&edges[0], &edges[1]].map(|e| *e.grade.last().unwrap());
        assert!((joint[0] - joint[1]).abs() < 1e-3);
        assert_eq!(edges[0].grade[0], 0.);
        for e in &edges {
            assert_eq!(e.sunk, Sunk::Ramp);
            assert!(
                e.grade
                    .windows(2)
                    .all(|g| (g[0] - g[1]).abs() <= GRADE * e.step + 1e-4)
            );
        }
        let [bore] = <[Bore; 1]>::try_from(bores).unwrap();
        let bore = bore.profile(|a, b| edge(a.into(), b.into()));
        assert_eq!(bore.a, DVec2::ZERO);
        assert!((bore.grade[0] + DEPTH).abs() < 1e-3);
        assert_eq!(bore.grade.last(), Some(&-INSIDE));
        // A whole train fits inside, past the ramp.
        assert!(bore.b.x >= f64::from(traffic::route::margin(traffic::SUBWAY)));
        assert_eq!((bore.sunk, bore.class), (Sunk::Bore, traffic::SUBWAY));
    }

    #[test]
    fn a_ramp_steepens_for_a_bridge_nearby_but_not_past_reason() {
        for (x, fits) in [(-80., true), (-30., false)] {
            let mut deck = edge([-300., 0.], [x, 0.]);
            deck.survey = Survey::decode(0, 0x4000 | 16 << 6 | 16, traffic::SUBWAY);
            let mut edges = [deck, edge([x, 0.], [0., 0.])];
            let bores = sink(&mut edges, &[mouth([0., 0.])]);
            assert_eq!(bores.len(), usize::from(fits));
            assert!(edges[0].grade.iter().all(|g| *g == 0.));
            assert!(edges[1].grade[0].abs() < 1e-4);
            assert_eq!(edges[1].sunk == Sunk::Ramp, fits);
        }
    }

    #[test]
    fn two_tracks_share_a_trench_without_a_wall_between() {
        let mut edges = [edge([-300., 0.], [0., 0.]), edge([2., 4.], [-300., 4.])];
        let bores = sink(&mut edges, &[mouth([0., 0.]), mouth([2., 4.])]);
        assert_eq!(edges[0].open.last(), Some(&[false, true]));
        // The second runs the other way, so its neighbour is on its right too.
        assert_eq!(edges[1].open[1], [false, true]);
        assert_eq!(bores[0].open, [false, true]);
        assert_eq!(bores[1].open, [true, false]);
        let mut apart = [edge([-300., 0.], [0., 0.]), edge([-300., 9.], [0., 9.])];
        sink(&mut apart, &[mouth([0., 0.]), mouth([0., 9.])]);
        assert!(apart.iter().flat_map(|e| &e.open).all(|o| *o == [false; 2]));
    }

    /// The corners of what [`Structure::trench`] builds of panel `index` of `track`, 10 m long,
    /// its rails at height 0 and `depth` under the ground at its ends; and whether it opens the
    /// ground.
    fn trench(track: &Profile, index: usize, depth: [f32; 2]) -> (Vec<Vec3>, bool) {
        let panel = Panel {
            prev: Vec3::ZERO,
            here: Vec3::X * 10.,
            across: Vec3::Z,
            wet: false,
            index,
            raised: false,
            prior: -depth[0],
            delta: -depth[1],
        };
        let (mut built, mut cuts) = (Structure::default(), Cuts::default());
        built.trench(&mut cuts, track, &panel, depth);
        let cut = !cuts.areas(DVec2::ZERO).is_empty();
        let Some(mesh) = built.mesh() else {
            return (Vec::new(), cut);
        };
        let corners = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let corners = corners.as_float3().unwrap();
        (corners.iter().map(|&p| Vec3::from(p)).collect(), cut)
    }

    fn highest(corners: &[Vec3], within: impl Fn(&Vec3) -> bool) -> f32 {
        let heights = corners.iter().filter(|p| within(p)).map(|p| p.y);
        heights.fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn a_ramps_walls_rise_over_the_ground_but_not_between_two_tracks() {
        let mut ramp = edge([0., 0.], [30., 0.]);
        ramp.sunk = Sunk::Ramp;
        assert_eq!(trench(&ramp, 1, [0., 0.04]), (Vec::new(), false));
        let (walled, cut) = trench(&ramp, 2, [2., 3.]);
        assert!(cut);
        for side in [-1., 1.] {
            for (x, ground) in [(0., 2.), (10., 3.)] {
                let top = highest(&walled, |p| p.z * side > 0. && (p.x - x).abs() < 1.);
                assert!((ground + 0.9..ground + 1.2).contains(&top), "{top}");
            }
        }
        ramp.open = vec![[false, true]; 3];
        let (shared, _) = trench(&ramp, 2, [2., 3.]);
        assert!(highest(&shared, |p| p.z < 0.) > 3.);
        assert!(highest(&shared, |p| p.z > 0.) < 0.);
    }

    #[test]
    fn a_tunnel_has_a_roof_a_face_over_its_mouth_and_an_end() {
        let mut bore = edge([0., 0.], [30., 0.]);
        bore.sunk = Sunk::Bore;
        let [mouth, inside, end] = [1, 2, 3].map(|i| trench(&bore, i, [DEPTH; 2]).0);
        // Inside, the roof lies under the street; over the mouth a parapet stands above it.
        let roof = highest(&inside, |_| true);
        assert!(roof > ROOM && roof < DEPTH, "{roof}");
        let parapet = highest(&mouth, |p| p.x.abs() < 1.);
        assert!(parapet > DEPTH + 0.9, "{parapet}");
        // The track runs through the middle, and stops at a wall at the end of the tunnel.
        let closed = |corners: &[Vec3]| corners.len() - inside.len();
        assert_eq!((closed(&mouth), closed(&end)), (2 * 24, 24));
        // Beside another track the roof reaches half way to it.
        bore.open = vec![[true, false]; 3];
        let shared = trench(&bore, 2, [DEPTH; 2]).0;
        let left = shared.iter().filter(|p| p.y > ROOM).map(|p| p.z);
        assert!((left.fold(0., f32::min) + 2.7).abs() < 1e-4);
    }
}
