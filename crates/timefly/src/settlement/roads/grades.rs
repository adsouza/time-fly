//! A tile's ordinary and profiled roads, collected across dated frames before drawing.
//! A grade travels along shared map vertices, never across intersecting lines.
use super::*;
mod approaches;
mod gaps;
use bevy::math::I64Vec2;
use std::collections::VecDeque;

pub(super) const GRADE: f64 = 0.08;
// Even the largest possible MR2 lift (255 fifths of a metre) runs out
// inside the halo. Neighbours solve the same heights at a tile boundary.
const HALO: f64 = 51. / GRADE + 2.;
const ROAD_LIFT: f64 = 6.4;
const PATH_LIFT: f64 = 4.2;

#[derive(Clone, Default)]
pub(in crate::settlement) struct Network {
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
    pub(super) fn seed(&mut self, p: DVec2, lift: f64) {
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

    pub(super) fn profile(&mut self, segment: freeway::Segment) {
        self.connect(segment.start, segment.end, segment.lifts);
        self.seed(segment.start, segment.clearance.at(0.));
        self.seed(segment.end, segment.clearance.at(1.));
        self.profiles.push(segment);
    }

    pub(super) fn add(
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

    pub(in crate::settlement) fn pending(&self) -> bool {
        !self.landings.is_empty()
            || !self.edges.is_empty()
            || !self.profiles.is_empty()
            || !self.queue.is_empty()
    }

    // Keep both the graph walk and tessellation incremental on the browser.
    pub(in crate::settlement) fn step(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
    ) {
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
        let axis = (self.b - self.a).normalize();
        let length = self.a.distance(self.b);
        if self.crossing == 1
            && self.width <= 3.
            && length <= 45.
            && deck_walk(source, self.a, self.b)
        {
            return;
        }
        let [start, end] = [self.a, self.b].map(|p| nodes.get(&node(p)));
        let along = |p: DVec2| (p - self.a).dot(axis);
        let rise = |p: DVec2| {
            if self.crossing == 3 {
                return 0.;
            }
            let t = along(p);
            let a = start.map_or(0., |n| n.lift);
            let b = end.map_or(0., |n| n.lift);
            let base = if self.crossing == 1 {
                a + (b - a) * (t / length)
            } else {
                (a - GRADE * t).max(b - GRADE * (length - t)).max(0.)
            };
            base.max(self.clearance.at(t / length))
        };
        let half = self.width * 0.5;
        let side = axis.perp() * half;
        // Keep the placement reservations unchanged (including OHM priority).
        // The separate column index distinguishes an approach from a ground
        // street even when both reserve the same land. Include tile neighbours.
        if let Some((a, b)) = clip(self.a, self.b, lo - half - 2., hi + half + 2.) {
            let levels = Arc::make_mut(&mut survey.freeway_levels);
            let steps = if !self.clearance.is_empty() || rise(a).max(rise(b)) > 0. {
                (a.distance(b) / 12.).ceil().max(1.) as usize
            } else {
                1
            };
            for j in 0..steps {
                let u = a.lerp(b, j as f64 / steps as f64);
                let v = a.lerp(b, (j + 1) as f64 / steps as f64);
                let level = -rise((u + v) * 0.5) as f32;
                levels.insert_with([u + side, v - side, u - side], level);
                levels.insert_with([u + side, v + side, v - side], level);
            }
        }
        let Some((a, b)) = clip(self.a, self.b, lo, hi) else {
            return;
        };
        let centre = (a + b) * 0.5;
        let shore = &survey.shore;
        let near_shore =
            !shore.is_empty() && shore.near(centre.x, centre.y, a.distance(b) * 0.5 + half + 5.);
        let raised = !self.clearance.is_empty() || rise(a).max(rise(b)) > 0.;
        let normal = |p: DVec2, n: Option<&Node>, sign: f64| {
            let other = n.filter(|n| n.neighbours.len() == 2).and_then(|n| {
                n.neighbours.iter().find_map(|&(q, _)| {
                    let d = ((p - q) * sign).try_normalize()?;
                    (d.dot(axis) > -0.99999).then_some(d)
                })
            });
            freeway::join(axis, other, 0)
        };
        let normals = if raised {
            [normal(self.a, start, 1.), normal(self.b, end, -1.)]
        } else {
            [axis.perp(); 2]
        };
        // A long chord through a switchback disappears inside the hill.
        // Refine only ground strips in the terraced valleys. Leave the road
        // graph, bridge grades, and mapped reservations alone.
        let in_valley = !raised
            && self.crossing == 0
            && source
                .terrace_slopes
                .iter()
                .any(|&(c, r)| centre.distance_squared(c) <= (r + a.distance(b) * 0.5).powi(2));
        let ground = |p: DVec2| drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        let surface = |p: DVec2| blended_surface_m(&source.grid, p.x, p.y);
        let section = |p: DVec2| {
            let lift = rise(p) as f32;
            let delta = normals[0].lerp(normals[1], along(p) / length) * half;
            let grade = if lift > 0. {
                ground(p).max(surface(p))
            } else {
                0.
            };
            [p + delta, p - delta].map(|q| {
                let mut h = ground(q);
                if in_valley {
                    // From an aerial view, the wider terrain triangles span
                    // dips between samples. Cover that discrepancy without
                    // lifting the path by a full terrain step at close range.
                    let coarse =
                        |lod| drawn_ground_m(&source.grid, &source.settings, q.x, q.y, lod);
                    h = h.max(coarse(4)).max(coarse(5)).min(h + 0.45);
                }
                let bank = if near_shore {
                    shore.height_near(q.x, q.y, 5.).unwrap_or(h)
                } else {
                    h
                };
                let y = if self.crossing == 3 {
                    h.max(surface(q)).max(bank)
                } else if lift > 0. {
                    h.max(bank).lerp(grade, lift.min(1.)) + lift
                } else {
                    h.max(bank)
                };
                Vec3::new(q.x as f32, y + 0.23, q.y as f32)
            })
        };
        let spacing = if in_valley {
            1.5
        } else if near_shore {
            5.
        } else if raised {
            10.
        } else {
            20.
        };
        let steps = (a.distance(b) / spacing).ceil().max(1.) as usize;
        for j in 0..steps {
            let u = a.lerp(b, j as f64 / steps as f64);
            let v = a.lerp(b, (j + 1) as f64 / steps as f64);
            let mid = (u + v) * 0.5;
            let lift = rise(mid);
            if self.crossing == 0
                && lift < 0.1
                && surface(mid) - blended_height_m(&source.grid, mid.x, mid.y) > 1.
                && !shore.near(mid.x, mid.y, 0.)
            {
                continue;
            }
            if lift > 0. && landmark_span(source, mid, axis) {
                continue;
            }
            let [a0, a1] = section(u);
            let [b0, b1] = section(v);
            let corners = [a0, b0, b1, a1];
            let cell = (mid / CHUNK_M).floor().as_ivec2();
            let chunk = Arc::make_mut(&mut survey.chunks)
                .entry((cell.x, cell.y))
                .or_default();
            if rise(u).max(rise(v)) > 0. {
                // Anchor supports to the region grid, not the first point of
                // each streamed row. Short rows can carry columns too.
                let k = usize::from(axis.y.abs() > axis.x.abs());
                let t = (16. - u[k].min(v[k])).rem_euclid(32.) / (v[k] - u[k]).abs();
                let column = if t < 1. {
                    let t = if u[k] < v[k] { t } else { 1. - t };
                    let p = u.lerp(v, t);
                    let top = (a0 + a1).lerp(b0 + b1, t as f32) * 0.5;
                    (rise(p) > 3.).then(|| freeway::Column {
                        top,
                        floor: ground(p),
                        lift: rise(p) as f32,
                    })
                } else {
                    None
                };
                chunk
                    .freeways
                    .push(freeway::Span::ordinary(corners, self.colour, column));
            } else {
                chunk.roads.push(Strip {
                    corners,
                    colour: self.colour,
                });
            }
        }
    }
}

#[test]
fn valley_trails_follow_the_slopes_without_subdividing_distant_roads() {
    use crate::settlement::tiles::mapped_neighbour_tests::flat_source_at;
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
