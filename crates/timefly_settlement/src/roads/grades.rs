//! A tile's ordinary and profiled roads, collected across dated frames before drawing.
//! A grade travels along shared map vertices, never across intersecting lines.
use super::*;
mod approaches;
mod gaps;
use bevy_math::I64Vec2;
use std::collections::VecDeque;

pub const GRADE: f64 = 0.08;
// Even the largest possible MR2 lift (255 fifths of a metre) runs out
// inside the halo. Neighbours solve the same heights at a tile boundary.
const HALO: f64 = 51. / GRADE + 2.;
const ROAD_LIFT: f64 = 6.4;
const PATH_LIFT: f64 = 4.2;

#[derive(Clone, Default)]
pub struct Network {
    nodes: HashMap<I64Vec2, Node>,
    queue: VecDeque<I64Vec2>,
    checked_gaps: bool,
    edges: Vec<Edge>,
    profiles: Vec<freeway::Segment>,
    landings: Vec<approaches::Landing>,
}

#[derive(Clone, Default)]
struct Node {
    lift: f64,
    neighbours: Vec<(DVec2, f64)>,
}

#[derive(Clone)]
struct Edge {
    a: DVec2,
    b: DVec2,
    width: f64,
    colour: [u8; 3],
    crossing: u8,
    path: bool,
    clearance: Clearance,
}

fn node(p: DVec2) -> I64Vec2 {
    (p * 1000.).round().as_i64vec2()
}

impl Network {
    pub fn seed(&mut self, p: DVec2, lift: f64) {
        if lift <= 0. {
            return;
        }
        let key = node(p);
        let n = self.nodes.entry(key).or_default();
        if lift > n.lift {
            n.lift = lift;
            self.queue.push_back(key);
        }
    }

    fn connect(&mut self, a: DVec2, b: DVec2, lifts: [f64; 2]) {
        let length = a.distance(b);
        for (p, q, h) in [(a, b, lifts[0]), (b, a, lifts[1])] {
            self.nodes
                .entry(node(p))
                .or_default()
                .neighbours
                .push((q, length));
            self.seed(p, h);
        }
    }

    pub fn profile(&mut self, segment: freeway::Segment) {
        self.connect(segment.start, segment.end, segment.lifts);
        self.seed(segment.start, segment.clearance.at(0.));
        self.seed(segment.end, segment.clearance.at(1.));
        self.profiles.push(segment);
    }

    pub fn add(
        &mut self,
        [a, b]: [DVec2; 2],
        road: &Road,
        colour: [u8; 3],
        lo: DVec2,
        hi: DVec2,
        clearance: Clearance,
    ) {
        if clip(a, b, lo - HALO, hi + HALO).is_none() {
            return;
        }
        if road.crossing != 3 {
            let lift = match (road.crossing, road.path) {
                (1, 0) => ROAD_LIFT,
                (1, _) => PATH_LIFT,
                _ => 0.,
            };
            self.connect(
                a,
                b,
                [lift.max(clearance.at(0.)), lift.max(clearance.at(1.))],
            );
        }
        self.edges.push(Edge {
            a,
            b,
            width: road.width,
            colour,
            crossing: road.crossing,
            path: road.path != 0,
            clearance,
        });
    }

    pub fn pending(&self) -> bool {
        !self.landings.is_empty()
            || !self.edges.is_empty()
            || !self.profiles.is_empty()
            || !self.queue.is_empty()
    }

    // Keep both the graph walk and tessellation incremental on the browser.
    pub fn step(&mut self, source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey) {
        if !self.checked_gaps {
            self.checked_gaps = true;
            if !self.queue.is_empty() {
                self.close_gaps(source, survey);
            }
        }
        for _ in 0..256 {
            let Some(p) = self.queue.pop_front() else {
                break;
            };
            let lift = self.nodes[&p].lift;
            for i in 0..self.nodes[&p].neighbours.len() {
                let (q, length) = self.nodes[&p].neighbours[i];
                self.seed(q, lift - GRADE * length);
            }
        }
        if !self.queue.is_empty() {
            return;
        }
        self.draw_landings(source, key, survey);
        for _ in 0..128 {
            if let Some(profile) = self.profiles.pop() {
                let heights = [profile.start, profile.end].map(|p| self.nodes[&node(p)].lift);
                profile.draw(source, key, survey, heights);
                continue;
            }
            let Some(edge) = self.edges.pop() else { break };
            edge.draw(source, key, survey, &self.nodes);
        }
        if self.edges.is_empty() && self.profiles.is_empty() {
            *self = Self::default();
        }
    }
}

impl Edge {
    fn draw(
        &self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
        nodes: &HashMap<I64Vec2, Node>,
    ) {
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let length = self.a.distance(self.b);
        if self.crossing == 1
            && self.width <= 3.
            && length <= 45.
            && deck_walk(source, self.a, self.b)
        {
            return;
        }
        let [start, end] = [self.a, self.b].map(|p| nodes.get(&node(p)));
        let mut drawn = Drawn {
            edge: self,
            source,
            axis: (self.b - self.a).normalize(),
            length,
            lifts: [start, end].map(|n| n.map_or(0., |n| n.lift)),
            half: self.width * 0.5,
            normals: [DVec2::ZERO; 2],
            in_valley: false,
            near_shore: false,
        };
        drawn.reserve_levels(survey, lo, hi);
        let Some((a, b)) = clip(self.a, self.b, lo, hi) else {
            return;
        };
        let centre = (a + b) * 0.5;
        let shore = &survey.shore;
        drawn.near_shore = !shore.is_empty()
            && shore.near(centre.x, centre.y, a.distance(b) * 0.5 + drawn.half + 5.);
        let raised = drawn.raised(a, b);
        drawn.normals = if raised {
            [
                drawn.normal(self.a, start, 1.),
                drawn.normal(self.b, end, -1.),
            ]
        } else {
            [drawn.axis.perp(); 2]
        };
        // A long chord through a switchback disappears inside the hill.
        // Refine only ground strips in the terraced valleys. Leave the road
        // graph, bridge grades, and mapped reservations alone.
        drawn.in_valley = !raised
            && self.crossing == 0
            && source
                .terrace_slopes
                .iter()
                .any(|&(c, r)| centre.distance_squared(c) <= (r + a.distance(b) * 0.5).powi(2));
        let spacing = drawn.spacing(raised);
        let steps = (a.distance(b) / spacing).ceil().max(1.) as usize;
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            drawn.step(survey, u, v);
        }
    }
}

/// An edge being drawn: its direction and length, the lifts of the nodes at its ends, its
/// half width, the normals its sections turn between, and whether it runs through a terraced
/// valley or near the shore.
struct Drawn<'a> {
    edge: &'a Edge,
    source: &'a SettlementSource,
    axis: DVec2,
    length: f64,
    lifts: [f64; 2],
    half: f64,
    normals: [DVec2; 2],
    in_valley: bool,
    near_shore: bool,
}

impl Drawn<'_> {
    /// Distance along the edge from its start.
    fn along(&self, p: DVec2) -> f64 {
        (p - self.edge.a).dot(self.axis)
    }

    /// The road's lift (m) over the ground at `p`: none in a tunnel; on a bridge, straight
    /// between its ends' lifts; else ramping down from each end's lift at [`GRADE`]; never
    /// under the clearance it must keep.
    fn rise(&self, p: DVec2) -> f64 {
        if self.edge.crossing == 3 {
            return 0.;
        }
        let t = self.along(p);
        let [a, b] = self.lifts;
        let base = if self.edge.crossing == 1 {
            a + (b - a) * (t / self.length)
        } else {
            (a - GRADE * t).max(b - GRADE * (self.length - t)).max(0.)
        };
        base.max(self.edge.clearance.at(t / self.length))
    }

    /// Whether the road is raised anywhere between `a` and `b`.
    fn raised(&self, a: DVec2, b: DVec2) -> bool {
        !self.edge.clearance.is_empty() || self.rise(a).max(self.rise(b)) > 0.
    }

    /// The section normal at end `p` (node `n`), mitred with the other edge of a node that
    /// joins two.
    fn normal(&self, p: DVec2, n: Option<&Node>, sign: f64) -> DVec2 {
        let other = n.filter(|n| n.neighbours.len() == 2).and_then(|n| {
            n.neighbours.iter().find_map(|&(q, _)| {
                let d = ((p - q) * sign).try_normalize()?;
                (d.dot(self.axis) > -0.99999).then_some(d)
            })
        });
        freeway::join(self.axis, other, 0)
    }

    /// The strips' length: short in a terraced valley, then near the shore, then raised.
    fn spacing(&self, raised: bool) -> f64 {
        if self.in_valley {
            1.5
        } else if self.near_shore {
            5.
        } else if raised {
            10.
        } else {
            20.
        }
    }

    /// Keeps the placement reservations unchanged (including OHM priority): the separate column
    /// index distinguishes an approach from a ground street even when both reserve the same
    /// land. Includes tile neighbours.
    fn reserve_levels(&self, survey: &mut Survey, lo: DVec2, hi: DVec2) {
        let half = self.half;
        let Some((a, b)) = clip(self.edge.a, self.edge.b, lo - half - 2., hi + half + 2.) else {
            return;
        };
        let side = self.axis.perp() * half;
        let levels = Arc::make_mut(&mut survey.freeway_levels);
        let steps = if self.raised(a, b) {
            (a.distance(b) / 12.).ceil().max(1.) as usize
        } else {
            1
        };
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            let level = -self.rise((u + v) * 0.5) as f32;
            levels.insert_with([u + side, v - side, u - side], level);
            levels.insert_with([u + side, v + side, v - side], level);
        }
    }

    fn ground(&self, p: DVec2) -> f32 {
        drawn_ground_m(&self.source.grid, &self.source.settings, p.x, p.y, 0)
    }

    fn surface(&self, p: DVec2) -> f32 {
        blended_surface_m(&self.source.grid, p.x, p.y)
    }

    /// The road's two edge points across `p`, on the ground, the bank, the water surface in a
    /// tunnel's cut, or lifted toward the grade.
    fn section(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        p: DVec2,
    ) -> [Vec3; 2] {
        let lift = self.rise(p) as f32;
        let delta = self.normals[0].lerp(self.normals[1], self.along(p) / self.length) * self.half;
        let grade = if lift > 0. {
            self.ground(p).max(self.surface(p))
        } else {
            0.
        };
        [p + delta, p - delta].map(|q| {
            let h = self.ground_under(q);
            let bank = if self.near_shore {
                shore.height_near(q.x, q.y, 5.).unwrap_or(h)
            } else {
                h
            };
            let y = if self.edge.crossing == 3 {
                h.max(self.surface(q)).max(bank)
            } else if lift > 0. {
                h.max(bank).lerp(grade, lift.min(1.)) + lift
            } else {
                h.max(bank)
            };
            Vec3::new(q.x as f32, y + 0.23, q.y as f32)
        })
    }

    /// The ground at `q`; in a terraced valley, raised over the coarser terrain's dips (from an
    /// aerial view, the wider terrain triangles span dips between samples) without lifting the
    /// path by a full terrain step at close range.
    fn ground_under(&self, q: DVec2) -> f32 {
        let h = self.ground(q);
        if !self.in_valley {
            return h;
        }
        let coarse = |lod| drawn_ground_m(&self.source.grid, &self.source.settings, q.x, q.y, lod);
        h.max(coarse(4)).max(coarse(5)).min(h + 0.45)
    }

    /// Whether the strip at `mid` is left out: a ground road under a raised surface away from
    /// the shore, or a raised road along a landmark's deck.
    fn skipped(
        &self,
        shore: &timefly_core::settlement::city::survey::SurveyGround<f32>,
        mid: DVec2,
    ) -> bool {
        let lift = self.rise(mid);
        (self.edge.crossing == 0
            && lift < 0.1
            && self.surface(mid) - blended_height_m(&self.source.grid, mid.x, mid.y) > 1.
            && !shore.near(mid.x, mid.y, 0.))
            || (lift > 0. && landmark_span(self.source, mid, self.axis))
    }

    /// Draws the strip `u`–`v` into its chunk: a raised span (with a column where it crosses
    /// the region grid's 32 m lines more than 3 m up) or a ground strip.
    fn step(&self, survey: &mut Survey, u: DVec2, v: DVec2) {
        let mid = (u + v) * 0.5;
        if self.skipped(&survey.shore, mid) {
            return;
        }
        let [a0, a1] = self.section(&survey.shore, u);
        let [b0, b1] = self.section(&survey.shore, v);
        let corners = [a0, b0, b1, a1];
        let cell = (mid / CHUNK_M).floor().as_ivec2();
        let raised = self.rise(u).max(self.rise(v)) > 0.;
        let column = if raised {
            self.column(u, v, [a0, a1, b0, b1])
        } else {
            None
        };
        let chunk = Arc::make_mut(&mut survey.chunks)
            .entry((cell.x, cell.y))
            .or_default();
        if raised {
            chunk
                .freeways
                .push(freeway::Span::ordinary(corners, self.edge.colour, column));
        } else {
            chunk.roads.push(Strip {
                corners,
                colour: self.edge.colour,
            });
        }
    }

    /// A column under the raised strip `u`–`v`, anchored to the region grid (not the first
    /// point of each streamed row), where it crosses a 32 m line more than 3 m up. Short rows
    /// can carry columns too.
    fn column(&self, u: DVec2, v: DVec2, [a0, a1, b0, b1]: [Vec3; 4]) -> Option<freeway::Column> {
        let k = usize::from(self.axis.y.abs() > self.axis.x.abs());
        let t = (16. - u[k].min(v[k])).rem_euclid(32.) / (v[k] - u[k]).abs();
        if t >= 1. {
            return None;
        }
        let t = if u[k] < v[k] { t } else { 1. - t };
        let p = u.lerp(v, t);
        let top = (a0 + a1).lerp(b0 + b1, t as f32) * 0.5;
        (self.rise(p) > 3.).then(|| freeway::Column {
            top,
            floor: self.ground(p),
            lift: self.rise(p) as f32,
        })
    }
}

#[test]
fn valley_trails_follow_the_slopes_without_subdividing_distant_roads() {
    use crate::test_support::flat_source_at;
    let source = flat_source_at(-13.75035, -74.13197, 4000.);
    let strips = |ix| {
        let key = SettlementTileKey { ix, iz: 0 };
        let a = DVec2::from(key.rect().min_m) + DVec2::splat(10.);
        let edge = Edge {
            a,
            b: a + DVec2::X * 60.,
            width: 1.5,
            colour: [159, 134, 104],
            crossing: 0,
            path: true,
            clearance: Clearance::default(),
        };
        let mut survey = Survey::default();
        edge.draw(&source, key, &mut survey, &HashMap::new());
        survey.chunks.values().map(|c| c.roads.len()).sum::<usize>()
    };
    assert_eq!(strips(0), 40);
    assert_eq!(strips(2), 3);
}
