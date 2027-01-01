//! Short breaks between a surveyed bridge and its continuation. Resolve
//! only unambiguous pairs, before propagating the deck's grade.
use super::*;
use timefly_core::{settlement::OrientedRect, terrain::drawn::drawn_wet};

const MAX_GAP: f64 = 8.;

impl Network {
    pub fn close_gaps(&mut self, source: &SettlementSource, survey: &mut Survey) {
        let loose = |p| {
            self.nodes
                .get(&node(p))
                .is_some_and(|n| n.neighbours.len() == 1)
        };
        let cell = |p: DVec2| (p / MAX_GAP).floor().as_ivec2();
        // Index only bridge tips. Most tiles have none. Include neighbouring
        // buckets so a street tip needs a single lookup.
        let mut tips = CellMap::default();
        for bridge in self.edges.iter().filter(|e| e.crossing == 1) {
            for (p, q) in [(bridge.a, bridge.b), (bridge.b, bridge.a)] {
                if !loose(p) {
                    continue;
                }
                for x in -1..=1 {
                    for y in -1..=1 {
                        tips.entry(cell(p) + IVec2::new(x, y))
                            .or_insert_with(Vec::new)
                            .push((p, (p - q).normalize(), bridge));
                    }
                }
            }
        }
        if tips.is_empty() {
            return;
        }
        let mut matches = Vec::new();
        let mut count = CellMap::default();
        for road in self.edges.iter().filter(|e| e.crossing == 0) {
            for (p, q) in [(road.a, road.b), (road.b, road.a)] {
                let Some(near) = tips.get(&cell(p)) else {
                    continue;
                };
                if !loose(p) {
                    continue;
                }
                for &(start, outward, bridge) in near {
                    let width = bridge.width.min(road.width);
                    let d = p - start;
                    let length = d.length();
                    if bridge.path != road.path
                        || width < 0.7 * bridge.width.max(road.width)
                        || !(0.01..=width.clamp(3., MAX_GAP)).contains(&length)
                        || outward.dot(d) < 0.92 * length
                        || (q - p).normalize().dot(d) < 0.92 * length
                    {
                        continue;
                    }
                    for v in [start, p] {
                        *count.entry(node(v)).or_insert(0) += 1;
                    }
                    matches.push(Edge {
                        a: start,
                        b: p,
                        width,
                        // The source clearance stations apply only to the surveyed edge.
                        clearance: Clearance::default(),
                        ..road.clone()
                    });
                }
            }
        }
        for edge in matches {
            let (a, b) = (edge.a, edge.b);
            if count[&node(a)] != 1 || count[&node(b)] != 1 {
                continue;
            }
            let d = b - a;
            let side = d.normalize().perp() * edge.width * 0.5;
            let rect = OrientedRect {
                centre: ((a + b) * 0.5).to_array(),
                yaw: (-d.y).atan2(d.x),
                half: [d.length() * 0.5, edge.width * 0.5],
            };
            if survey.blocks.overlaps_outline(&rect)
                || (0..=4).any(|i| {
                    let p = a.lerp(b, i as f64 / 4.);
                    [p, p - side, p + side].into_iter().any(|q| {
                        drawn_wet(&source.grid, q.x, q.y) || source.works.reserved(q.x, q.y)
                    })
                })
            {
                continue;
            }
            self.connect(a, b, [0.; 2]);
            self.edges.push(edge);
            let reserve = Arc::make_mut(&mut survey.generated_only);
            reserve.insert([a + side, b - side, a - side]);
            reserve.insert([a + side, b + side, b - side]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_at;

    fn graph() -> Network {
        let mut net = Network::default();
        for (x, end, crossing) in [(-20., -1., 1), (2., 70., 0)] {
            let a = DVec2::new(x, 8.);
            let b = DVec2::new(end, 8.);
            net.connect(a, b, [f64::from(crossing) * ROAD_LIFT; 2]);
            net.edges.push(Edge {
                clearance: Clearance::default(),
                a,
                b,
                width: 6.,
                path: false,
                stepped: false,
                colour: [0; 3],
                crossing,
                kerbs: None,
                one_way: None,
                cycleway: None,
                footway: false,
                style: Style::default(),
            });
        }
        net
    }

    #[test]
    fn a_break_across_a_bucket_boundary_carries_grade_onto_the_road() {
        let mut net = graph();
        let mut survey = Survey::default();
        let dry = flat_source_at(43., 5., 5.);
        net.close_gaps(&dry, &mut survey);
        assert_eq!(net.edges.len(), 3);
        assert_eq!(net.nodes[&node(DVec2::new(2., 8.))].neighbours.len(), 2);
        assert!(survey.generated_only.near(0., 8., 0.1));
        assert!(survey.ground.is_empty());
    }

    #[test]
    fn reject_cross_streets_paths_ambiguity_and_water() {
        let dry = flat_source_at(43., 5., 5.);
        let mut survey = Survey::default();
        let mut net = graph();
        net.close_gaps(&flat_source_at(43., 5., -5.), &mut survey);
        assert_eq!(net.edges.len(), 2);
        net.edges[1].path = true;
        net.close_gaps(&dry, &mut survey);
        assert_eq!(net.edges.len(), 2);
        net.edges[1].path = false;
        let mut other = net.edges[1].clone();
        net.edges[1].b = DVec2::new(2., 80.);
        net.close_gaps(&dry, &mut survey);
        assert_eq!(net.edges.len(), 2);
        net.edges[1] = other.clone();
        other.a.y += 0.5;
        net.connect(other.a, other.b, [0.; 2]);
        net.edges.push(other);
        net.close_gaps(&dry, &mut survey);
        assert_eq!(net.edges.len(), 3);
    }
}
