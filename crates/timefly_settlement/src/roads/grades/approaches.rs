//! Short access lanes between a modelled deck and the dated street network.
//! Resolve them from the same halo of projected roads on both sides of a tile
//! boundary. They reserve space for generated lots but are never map evidence.
use super::*;
use timefly_core::{
    landmarks::{Placed, State},
    terrain::drawn::drawn_wet,
};

// Allow for the offset of a sparse historical survey. Even two reaches
// plus the widest road fit within the grading halo on a neighbouring tile.
const REACH: f64 = 280.;

#[derive(Clone, Copy)]
pub struct Landing {
    point: DVec2,
    outward: DVec2,
    width: f64,
}

// Local road ends in metres, including the direction of curved approaches.
// The landmark rectangle encompasses towers, cables and sometimes an entire
// bend. Its ends need not coincide with either end of the travelled deck.
// Rail-only spans use railways::crossing_track. Aqueducts have no road
// until the separate Pitot carriageway at Pont du Gard.

/// One road end: its local point `[x, z]`, outward direction `[dx, dz]` and width.
type Lane = ([f64; 2], [f64; 2], f64);

/// Two ends across a deck from `a` (outward west) to `b` (outward east).
const fn span(a: [f64; 2], b: [f64; 2], width: f64) -> [Lane; 2] {
    [(a, [-1., 0.], width), (b, [1., 0.], width)]
}

/// Two ends `half` either side of the centre along the axis.
const fn pair(half: f64, width: f64) -> [Lane; 2] {
    span([-half, 0.], [half, 0.], width)
}

/// Each crossing's road ends, by landmark id.
const LANES: &[(&str, &[Lane])] = &[
    ("brooklyn-bridge", &pair(854.65, 14.)),
    ("williamsburg-bridge", &pair(1113.0, 15.)),
    ("manhattan-bridge", &pair(1044.5, 16.)),
    ("queensboro-bridge", &pair(1131.5, 14.)),
    ("triborough-bridge", &pair(824.0, 16.)),
    ("golden-gate-bridge", &pair(1356.5, 18.)),
    ("tower-bridge", &pair(160.15, 9.)),
    ("sydney-harbour-bridge", &pair(574.5, 21.)),
    ("millau-viaduct", &pair(1230.0, 16.)),
    ("ponte-vecchio", &pair(50.5, 6.)),
    (
        "newyorkcity-george-washington-bridge",
        &span([-725.0, 0.0], [1050.0, 0.0], 21.),
    ),
    ("newyorkcity-verrazzanonarrows-bridge", &pair(1615.0, 22.)),
    // The other end continues through the modelled Yerba Buena tunnel.
    (
        "sanfrancisco-san-franciscooakland-bay-bridge",
        &[([-1925., 0.], [-1., 0.], 20.)],
    ),
    ("london-millennium-bridge", &pair(162.5, 4.)),
    ("philadelphia-frankford-avenue-bridge", &pair(23.5, 7.)),
    ("vancouver-capilano-suspension-bridge", &pair(68.5, 1.5)),
    ("paris-pont-alexandre-iii", &pair(80.0, 18.)),
    ("paris-pont-diena", &pair(77.0, 18.)),
    ("paris-pont-de-bir-hakeim", &pair(118.5, 10.)),
    ("paris-pont-des-arts", &pair(77.0, 6.)),
    ("paris-pont-neuf", &pair(119.0, 13.)),
    // Follow the quay where no crossing street survives in the survey.
    (
        "amsterdam-magere-brug",
        &[([-40., 0.], [-0.25, -1.], 4.), ([40., 0.], [0.25, -1.], 4.)],
    ),
    (
        "amsterdam-torensluis",
        &[
            ([-20.5, 0.], [-0.25, -1.], 6.),
            ([20.5, 0.], [0.25, -1.], 6.),
        ],
    ),
    ("copenhagen-circle-bridge", &pair(20.5, 3.)),
    ("singapore-anderson-bridge", &pair(35.0, 8.)),
    ("singapore-esplanade-bridge", &pair(142.0, 18.)),
    ("singapore-helix-bridge", &pair(140.0, 4.)),
    ("rome-ponte-santangelo", &pair(67.5, 6.)),
    ("detroit-ambassador-bridge", &pair(1040.0, 14.)),
    (
        "austin-ann-w-richards-congress-avenue-bridge",
        &pair(145.0, 16.),
    ),
    ("crossing-stari-most", &pair(23.0, 3.)),
    (
        "crossing-golden",
        &[
            ([-58., 19.2], [-1., 2.48], 3.),
            // Turn back across the ridge terrace to the same park path.
            ([58., 19.2], [-1., 0.18], 3.),
        ],
    ),
    ("crossing-kintai", &pair(95.0, 4.)),
    ("crossing-dom-luis", &pair(197.0, 8.)),
    ("crossing-khaju", &pair(69.0, 5.)),
    ("crossing-puente-nuevo", &pair(33.0, 7.)),
    ("crossing-chengyang", &pair(32.0, 3.)),
    ("crossing-victoria-falls", &pair(99.0, 7.)),
    ("crossing-gateshead", &pair(63.0, 4.)),
    ("crossing-jk", &pair(600.0, 16.)),
    ("crossing-vizcaya", &pair(80.0, 6.)),
    ("crossing-rialto", &pair(24.0, 5.)),
    ("crossing-charles", &pair(256., 8.)),
    (
        "crossing-qeswachaka",
        &[
            // Follow the two ledges along the gorge, away from the river bends.
            ([-14., 0.], [-0.2, 1.], 1.2),
            ([14., 0.], [0.2, -1.], 1.2),
        ],
    ),
    ("crossing-akashi", &span([-2380.0, 0.0], [2900.0, 0.0], 20.)),
    ("crossing-bixby", &pair(109.0, 8.)),
    ("crossing-chain", &pair(187.0, 12.)),
    ("crossing-henderson", &pair(137.0, 4.)),
    ("crossing-howrah", &pair(352.0, 15.)),
    ("crossing-erasmus", &pair(401.0, 16.)),
    ("crossing-nongriat", &pair(11.0, 1.4)),
    ("crossing-dragon", &pair(333.0, 17.)),
    ("crossing-clifton", &pair(206.0, 7.)),
    ("crossing-huajiang", &pair(1445.0, 18.)),
    (
        "crossing-sea-cliff",
        &[
            ([-224.0, 0.0], [-448.0, 163.36], 13.0),
            ([224.0, 0.0], [448.0, -163.36], 13.0),
        ],
    ),
    ("crossing-old-london", &pair(140.0, 8.)),
    (
        "edmonton-high-level-bridge",
        &[
            ([-386., 21.4], [-1., 0.24], 7.2),
            // 109 Street's two arms.
            ([380., 16.2], [1., -0.03], 7.2),
            ([384., -23.8], [1., -0.12], 7.2),
        ],
    ),
    (
        "long-bien-bridge",
        &[
            ([-929., -4.9], [-1., 0.], 3.6),
            ([-929., 4.9], [-1., 0.], 3.6),
            ([929., -4.9], [1., 0.], 3.6),
            ([929., 4.9], [1., 0.], 3.6),
        ],
    ),
    (
        "mont-saint-michel-causeway",
        &[
            // At the mount the road meets the gate. Only continue inland.
            ([959., 0.], [1., 0.], 7.),
        ],
    ),
    (
        "pont-du-gard",
        &[
            ([-101., -5.9], [-0.18, -1.], 5.),
            ([67., -5.9], [0.18, -1.], 5.),
        ],
    ),
    (
        "sandiego-san-diegocoronado-bridge",
        &[
            ([-1110., -368.], [-73., -216.], 13.),
            ([1181., -196.], [125., -44.], 13.),
        ],
    ),
    (
        "crossing-octavio-frias",
        &[
            ([-370., 237.], [-1., 0.95], 10.),
            ([-370., -7.], [-1., 0.29], 10.),
            ([370., 237.], [1., 0.95], 10.),
            ([370., -7.], [1., 0.29], 10.),
        ],
    ),
    (
        "crossing-sheikh-zayed",
        &[
            ([-421., -12.], [-1., 0.], 12.),
            ([421., -12.], [1., 0.], 12.),
            ([-421., 12.], [-1., 0.], 12.),
            ([421., 12.], [1., 0.], 12.),
        ],
    ),
    (
        "crossing-oresund",
        &[
            ([-3540., -313.29], [-1., -0.177], 17.),
            ([4270., -401.12], [1., -0.188], 17.),
        ],
    ),
    (
        "crossing-maputo",
        &[
            ([-1536., 6.], [-1., 0.25], 17.),
            ([1426., -425.], [0.28, -1.], 17.),
        ],
    ),
    (
        "crossing-montreal-victoria",
        &[
            ([-1007.9, -8.1], [-1., 0.], 4.8),
            ([-1007.9, 8.1], [-1., 0.], 4.8),
            ([1007.9, -8.1], [1., 0.], 4.8),
            ([1007.9, 8.1], [1., 0.], 4.8),
        ],
    ),
    (
        "crossing-montreal-jacques-cartier",
        &[
            ([-1561., -165.], [-1., 0.], 22.),
            ([1561., -165.], [1., 0.], 22.),
        ],
    ),
    ("crossing-montreal-concorde", &pair(440., 24.)),
    ("crossing-montreal-iles", &pair(143.6, 24.)),
    ("crossing-montreal-estacade", &pair(1050., 7.)),
    (
        "crossing-montreal-mercier",
        &[
            ([-1240., -92.7], [-1., 0.], 12.),
            ([-1181., -135.8], [-1., 0.3], 12.),
            ([1235., 239.8], [0.68, 0.73], 12.),
            ([1220., 206.], [0.69, 0.73], 12.),
        ],
    ),
    (
        "crossing-avignon",
        &[([-451., 0.], [-1., 0.], 4.), ([451., 0.], [1., 0.], 4.)],
    ),
];

/// The road ends of crossing `id` in `phase`, when its deck is complete unless `begun`.
fn lanes(id: &str, phase: Option<&str>, begun: bool) -> &'static [Lane] {
    let Some(&(_, lanes)) = LANES.iter().find(|(name, _)| *name == id) else {
        return &[];
    };
    match (id, phase) {
        (_, Some("gap")) => &[],
        ("sydney-harbour-bridge", _) if begun => &[],
        ("pont-du-gard", phase) if phase != Some("road") => &[],
        // The remnant keeps only its second end.
        ("crossing-avignon", Some("remnant")) => &lanes[1..],
        _ => lanes,
    }
}

fn landings(p: &Placed, mut emit: impl FnMut(Landing)) {
    let begun = p.stage.state == State::Begun;
    for &([x, z], [dx, dz], width) in lanes(p.entry.id.as_str(), p.stage.params.phase(), begun) {
        emit(Landing {
            point: p.point(x, z),
            outward: (p.axis * dx + p.axis.perp() * dz).normalize(),
            width,
        });
    }
}

impl Landing {
    // Find an ordinary street ahead, never a tunnel, a parallel bridge
    // below the deck or a grade-separated road crossing above the quay.
    fn targets(self, roads: &Network) -> Vec<DVec2> {
        let mut candidates = Vec::new();
        let mut consider = |start: DVec2, end: DVec2, width: f64, profiled: bool| {
            let length = start.distance(end);
            let min_width = if self.width <= 5. {
                1.
            } else {
                (self.width * 0.3).min(4.)
            };
            if length < 0.1 || width < min_width {
                return;
            }
            // An ordinary road can return to ground well before the next
            // vertex. Use the same envelope as Edge::draw. A baked profile
            // interpolates the whole way, so both ends must be on grade.
            let [left, right] =
                [start, end].map(|p| roads.nodes.get(&node(p)).map_or(0., |n| n.lift));
            if profiled && left.max(right) >= 0.1 || left + right >= length * GRADE {
                return;
            }
            let a = start.lerp(end, left / (length * GRADE));
            let b = end.lerp(start, right / (length * GRADE));
            let d = b - a;
            if d.length_squared() < 0.01 {
                return;
            }
            let project = |q: DVec2| a + d * ((q - a).dot(d) / d.length_squared()).clamp(0., 1.);
            let nearest = project(self.point);
            if nearest.distance(self.point) <= width * 0.5 + 0.5 {
                candidates.push((0., self.point, start, end));
                return;
            }
            let q = project(self.point + self.outward * 24.);
            let v = q - self.point;
            let forward = v.dot(self.outward);
            let across = v.perp_dot(self.outward).abs();
            let score = v.length() + across * 0.4;
            // On a pedestrian bridge the way off can turn along the quay.
            let quay = self.width <= 6. && across < 100.;
            if forward > 1. && (across <= forward + self.width || quay) && score < REACH {
                candidates.push((score, q, start, end));
            }
        };
        for edge in &roads.edges {
            if edge.crossing == 0 {
                consider(edge.a, edge.b, edge.width, false);
            }
        }
        for road in &roads.profiles {
            consider(road.start, road.end, 7., true);
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut targets = Vec::new();
        let mut stub = None;
        for (_, p, a, b) in candidates {
            if targets.iter().any(|q: &DVec2| q.distance_squared(p) < 1.) {
                continue;
            }
            // A nearby fragment can end immediately behind the abutment.
            // Prefer a line continuing inland, including around a bend.
            if !self.continues(roads, a, b, p) {
                stub.get_or_insert(p);
                continue;
            }
            targets.push(p);
            if p == self.point || targets.len() == 12 {
                break;
            }
        }
        if targets.is_empty() {
            targets.extend(stub);
        }
        targets
    }

    fn continues(self, roads: &Network, a: DVec2, b: DVec2, p: DVec2) -> bool {
        let reach = (p.distance(self.point) + 12.).max(25.);
        let mut seen = std::collections::HashSet::new();
        let mut todo = VecDeque::from([a, b]);
        while let Some(v) = todo.pop_front() {
            let delta = v - self.point;
            if delta.dot(self.outward) >= -1. && delta.length() >= reach {
                return true;
            }
            if delta.length() > reach + 25. || !seen.insert(node(v)) {
                continue;
            }
            if let Some(n) = roads.nodes.get(&node(v)) {
                todo.extend(n.neighbours.iter().map(|&(q, _)| q));
            }
        }
        false
    }

    // No survey in this period? Look for a dry route off the abutment
    // and out onto the bank. Reject routes through mapped buildings and
    // score the alternatives by total climb and departure from the deck.
    fn route(
        self,
        source: &SettlementSource,
        survey: &Survey,
        targets: &[DVec2],
    ) -> Option<(DVec2, f64)> {
        let mut best = f64::INFINITY;
        let mut route = None;
        let run = (self.width * 10.).clamp(48., 140.);
        let side = self.outward.perp();
        // The clear street between buildings can be narrower than the
        // span, especially through an old gateway. Try the widest fit first.
        let minimum = if self.width > 10. { 5. } else { 2. };
        let widths = || {
            std::iter::successors(Some(self.width), |&w| {
                (w > minimum).then(|| (w * 0.5).max(minimum))
            })
        };
        let links = targets
            .iter()
            .copied()
            .flat_map(|p| widths().map(move |w| (p, w, 0.)));
        let rays = widths().flat_map(|width| {
            [0., -0.45, 0.45, -1., 1.]
                .into_iter()
                .map(move |turn: f64| {
                    (
                        self.point + (self.outward + side * turn).normalize() * run,
                        width,
                        turn.abs() * 0.08 + (1. - width / self.width) * 0.2,
                    )
                })
        });
        let h = |p: DVec2| blended_height_m(&source.grid, p.x, p.y);
        'route: for (end, width, mut score) in links.chain(rays) {
            let d = end - self.point;
            let length = d.length();
            let rect = timefly_core::settlement::OrientedRect {
                centre: ((self.point + end) * 0.5).to_array(),
                yaw: (-d.y).atan2(d.x),
                half: [length * 0.5, width * 0.5],
            };
            if survey.blocks.overlaps_outline(&rect) {
                continue;
            }
            let shoulder = d.perp() * (width * 0.5 / length);
            let n = (length / 4.).ceil() as usize;
            let mut prev = h(self.point);
            for i in 1..=n {
                let p = self.point + d * (i as f64 / n as f64);
                if [p, p + shoulder, p - shoulder]
                    .iter()
                    .any(|q| drawn_wet(&source.grid, q.x, q.y))
                {
                    continue 'route;
                }
                let y = h(p);
                score += f64::from((y - prev).abs()) / length;
                prev = y;
            }
            if length > 160. && score > 0.1 {
                continue;
            }
            if score < best {
                best = score;
                route = Some((end, width));
            }
            if targets.contains(&end) || best < 0.035 {
                break;
            }
        }
        route
    }

    fn draw(
        self,
        roads: &Network,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
    ) {
        let targets = self.targets(roads);
        if targets.first() == Some(&self.point) {
            return;
        }
        let Some((end, width)) = self.route(source, survey, &targets) else {
            return;
        };
        let rect = key.rect();
        let lo = DVec2::from(rect.min_m);
        let hi = lo + rect.size_m;
        let n = (self.point.distance(end) / 4.).ceil() as usize;
        let h = |p: DVec2| drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        let start_y = h(self.point) + 0.18;
        let ramp_m = self.point.distance(end).clamp(1e-3, 32.);
        let y_at = |p: DVec2| {
            let t = (p.distance(self.point) / ramp_m).clamp(0., 1.);
            let smooth = t * t * (3. - 2. * t);
            let local_y = h(p) + 0.18;
            start_y + (local_y - start_y) * smooth as f32
        };
        let axis = (end - self.point).normalize();
        let half = axis.perp() * width * 0.5;
        let colour = if source.grid.spec.snapshot.date() < YearCe(1850.0) || width < 4. {
            [157, 136, 111]
        } else {
            crate::roads::STREET
        };
        // Keep this conjectural link out of the measured grade graph and
        // frontage index. Split before clipping so neighbours agree on grade.
        let mut a = self.point;
        for i in 1..=n {
            let b = self.point.lerp(end, i as f64 / n as f64);
            let ground = Arc::make_mut(&mut survey.generated_only);
            ground.insert([a + half, b - half, a - half]);
            ground.insert([a + half, b + half, b - half]);
            if survey.detail.chunks()
                && let Some((u, v)) = clip(a, b, lo, hi)
            {
                let mid = (u + v) * 0.5;
                let cell = (mid / CHUNK_M).floor().as_ivec2();
                let corners = [u + half, v + half, v - half, u - half]
                    .map(|p| Vec3::new(p.x as f32, y_at(p), p.y as f32));
                Arc::make_mut(&mut survey.chunks)
                    .entry((cell.x, cell.y))
                    .or_default()
                    .roads
                    .push(Strip { corners, colour });
            }
            a = b;
        }
    }
}

impl Network {
    // A mapped building can start outside a landmark but extend back
    // over the end of its deck (the Brooklyn terminal in 1883). Check
    // the actual triangles so that courtyards remain open.
    pub fn covers_landing(
        &self,
        min: DVec2,
        max: DVec2,
        flat: &[DVec2],
        caps: &[[usize; 3]],
    ) -> bool {
        self.landings.iter().any(|end| {
            let p = end.point;
            p.cmpge(min).all()
                && p.cmple(max).all()
                && caps.iter().any(|t| {
                    let [a, b, c] = t.map(|i| flat[i] - p);
                    let sides = [a.perp_dot(b), b.perp_dot(c), c.perp_dot(a)];
                    sides.iter().all(|&s| s >= 0.) || sides.iter().all(|&s| s <= 0.)
                })
        })
    }

    pub fn collect_landings(&mut self, source: &SettlementSource, key: SettlementTileKey) {
        for site in source.works.landmarks() {
            landings(site, |end| {
                if key.distance_m(end.point) <= REACH + end.width {
                    self.landings.push(end);
                }
            });
        }
    }

    pub fn draw_landings(
        &mut self,
        source: &SettlementSource,
        key: SettlementTileKey,
        survey: &mut Survey,
    ) {
        for end in std::mem::take(&mut self.landings) {
            end.draw(self, source, key, survey);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_at;
    use timefly_core::{
        deep_time::YearsBp,
        geo::{geo_to_render, latlon_to_geo},
        landmarks,
        region::grid::RegionSpec,
    };

    fn site(id: &str, year: i32) -> (Placed, Vec<Landing>) {
        let table = landmarks::table::shipped();
        let [lat, lon] = table.entries.iter().find(|e| e.id == id).unwrap().anchor;
        let spec = RegionSpec::new(
            geo_to_render(latlon_to_geo(lat, lon)),
            YearsBp::of_year(year),
            1,
        );
        let bridge = landmarks::for_region_in(table, &spec)
            .into_iter()
            .find(|p| p.entry.id == id)
            .unwrap();
        let mut ends = vec![];
        landings(&bridge, |l| ends.push(l));
        (bridge, ends)
    }

    #[test]
    fn every_listed_crossing_is_a_shipped_landmark_with_whole_ends() {
        let table = landmarks::table::shipped();
        for &(id, lanes) in LANES {
            assert!(table.entries.iter().any(|e| e.id == id), "{id}");
            assert!(!lanes.is_empty(), "{id}");
            for &(_, [dx, dz], width) in lanes {
                assert!(dx.hypot(dz) > 0.1 && width > 1., "{id}");
            }
        }
        assert!(lanes("forth-bridge", None, false).is_empty());
        assert!(lanes("brooklyn-bridge", Some("gap"), false).is_empty());
        assert_eq!(lanes("sydney-harbour-bridge", None, true).len(), 0);
        assert_eq!(lanes("sydney-harbour-bridge", None, false).len(), 2);
    }

    #[test]
    fn approaches_follow_only_travelled_decks() {
        for (id, year) in [
            ("sydney-harbour-bridge", 1930),
            ("crossing-chain", 1945),
            ("pont-du-gard", 50),
            ("forth-bridge", 1900),
        ] {
            assert!(site(id, year).1.is_empty(), "{id}");
        }
        assert_eq!(site("pont-du-gard", 1747).1.len(), 2);
        assert_eq!(site("crossing-avignon", 1250).1.len(), 2);
        let (p, ends) = site("crossing-avignon", 1669);
        assert_eq!(ends.len(), 1);
        assert_eq!(ends[0].point, p.point(451., 0.));
        let (p, ends) = site("crossing-maputo", 2018);
        assert_eq!(ends[0].point, p.point(-1536., 6.));
        assert_eq!(ends[1].point, p.point(1426., -425.));
        assert!(ends[1].outward.dot(p.axis.perp()) < -0.95);
        assert_eq!(site("crossing-octavio-frias", 2010).1.len(), 4);
    }

    fn landing() -> Landing {
        Landing {
            point: DVec2::new(8., 10.),
            outward: DVec2::X,
            width: 4.,
        }
    }

    #[test]
    fn a_link_can_narrow_through_a_gate_without_overlapping_the_buildings() {
        let dry = flat_source_at(43., 5., 5.);
        let mut survey = Survey::default();
        for y in [4., 11.5] {
            Arc::make_mut(&mut survey.blocks).insert_outline(&[
                DVec2::new(10., y),
                DVec2::new(20., y),
                DVec2::new(20., y + 4.5),
                DVec2::new(10., y + 4.5),
            ]);
        }
        let exit = DVec2::new(24., 10.);
        assert_eq!(landing().route(&dry, &survey, &[exit]), Some((exit, 2.)));
    }

    #[test]
    fn an_offset_roof_can_cover_a_landing_but_its_bounds_alone_do_not() {
        let mut network = Network::default();
        network.landings.push(landing());
        let flat = [
            DVec2::ZERO,
            DVec2::new(14., 0.),
            DVec2::splat(14.),
            DVec2::new(0., 14.),
        ];
        assert!(network.covers_landing(flat[0], flat[2], &flat, &[[0, 2, 3]]));
        assert!(!network.covers_landing(flat[0], flat[2], &flat, &[[0, 1, 2]]));
    }

    #[test]
    fn tie_to_a_street_ahead_without_doubling_a_road_or_joining_an_overpass() {
        let mut network = Network::default();
        let cross = |x, crossing| Edge {
            clearance: Clearance::default(),
            a: DVec2::new(x, -20.),
            b: DVec2::new(x, 20.),
            width: 5.,
            colour: [0; 3],
            path: false,
            stepped: false,
            crossing,
            kerbs: None,
            one_way: None,
            cycleway: None,
            footway: false,
            style: Style::default(),
        };
        network
            .edges
            .extend([cross(16., 1), cross(-5., 0), cross(50., 0)]);
        assert_eq!(
            landing().targets(&network).first().copied(),
            Some(DVec2::new(50., 10.))
        );
        network.edges.push(cross(9., 0));
        assert_eq!(
            landing().targets(&network).first().copied(),
            Some(landing().point)
        );
    }

    fn street(net: &mut Network, a: DVec2, b: DVec2, lifts: [f64; 2]) {
        net.connect(a, b, lifts);
        net.edges.push(Edge {
            clearance: Clearance::default(),
            a,
            b,
            crossing: 0,
            width: 5.,
            colour: [0; 3],
            path: false,
            stepped: false,
            kerbs: None,
            one_way: None,
            cycleway: None,
            footway: false,
            style: Style::default(),
        });
    }

    #[test]
    fn prefer_a_continuing_street_and_try_another_when_a_roof_blocks_it() {
        let mut roads = Network::default();
        let start = landing().point;
        street(&mut roads, start, start + DVec2::X * 7., [0.; 2]);
        let a = start + DVec2::X * 40.;
        let b = start + DVec2::splat(52.);
        for p in [a, b] {
            street(&mut roads, p, p + DVec2::X * 40., [0.; 2]);
        }
        let targets = landing().targets(&roads);
        assert_eq!(targets, [a, b]);
        let mut survey = Survey::default();
        Arc::make_mut(&mut survey.blocks).insert_outline(&[
            DVec2::new(26., 6.),
            DVec2::new(32., 6.),
            DVec2::new(32., 14.),
            DVec2::new(26., 14.),
        ]);
        assert_eq!(
            landing().route(&flat_source_at(43., 5., 5.), &survey, &targets),
            Some((b, 4.))
        );
    }

    #[test]
    fn a_long_street_only_connects_beyond_the_graded_part() {
        let mut roads = Network::default();
        let p = landing().point;
        street(&mut roads, p, p + DVec2::X * 200., [ROAD_LIFT, 0.]);
        assert_eq!(landing().targets(&roads), [p + DVec2::X * 80.]);
        let mut short = Network::default();
        street(&mut short, p, p + DVec2::X * 100., [ROAD_LIFT; 2]);
        assert!(landing().targets(&short).is_empty());
    }

    #[test]
    fn a_duplicate_span_is_removed_but_not_a_cross_street_or_a_longer_viaduct() {
        let (bridge, _) = site("crossing-stari-most", 2026);
        let a = bridge.point(-15., 0.);
        let b = bridge.point(22., 0.);
        assert!(replaces_edge(&bridge, a, b, bridge.axis));
        assert!(!replaces_edge(
            &bridge,
            a,
            bridge.point(95., 0.),
            bridge.axis
        ));
        assert!(!replaces_edge(
            &bridge,
            a,
            bridge.point(-15., 5.),
            bridge.axis.perp()
        ));
    }

    #[test]
    fn an_unsurveyed_approach_needs_a_dry_bank_and_reserves_generated_lots_only() {
        let key = SettlementTileKey { ix: 0, iz: 0 };
        let mut survey = Survey::default();
        let dry = flat_source_at(43., 5., 5.);
        let wet = flat_source_at(43., 5., -5.);
        let mut network = Network::default();
        network.landings.push(landing());
        assert!(network.pending());
        network.step(&wet, key, &mut survey);
        assert!(survey.chunks.is_empty());
        network.landings.push(landing());
        network.step(&dry, key, &mut survey);
        assert!(!network.pending());
        assert!(survey.generated_only.near(24., 10., 0.2));
        assert!(survey.ground.is_empty());
        assert!(survey.chunks.values().any(|c| !c.roads.is_empty()));
    }

    #[test]
    fn sea_cliff_bridge_lanes_match_curved_deck_width_and_tangents() {
        let sea_cliff = lanes("crossing-sea-cliff", None, false);
        assert_eq!(sea_cliff.len(), 2);
        let ([ax, az], [adx, adz], aw) = sea_cliff[0];
        let ([bx, bz], [bdx, bdz], bw) = sea_cliff[1];
        assert_eq!((ax, az, aw), (-224.0, 0.0, 13.0));
        assert_eq!((bx, bz, bw), (224.0, 0.0, 13.0));
        assert!(adx < 0.0 && adz > 0.0);
        assert!(bdx > 0.0 && bdz < 0.0);
        let slope = (26.0 * std::f64::consts::TAU) / 448.0;
        assert!((adz / -adx - slope).abs() < 1e-3);
        assert!((-bdz / bdx - slope).abs() < 1e-3);
    }
}
