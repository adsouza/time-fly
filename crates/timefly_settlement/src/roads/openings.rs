//! Openings in the side walls of raised roads. Each deck carries a wall along both edges, so a
//! slip road's walls ran on over the lanes it joined and the motorway's own wall shut its mouth
//! (San Francisco bug shot, 2026-12-27). A wall is left out where it stands on another road's
//! surface at the same level, and so is the line painted along a carriageway's edge.
use super::*;
use timefly_core::cell_map::{CellMap, CellSet};

/// How far apart (m) two surfaces may lie to count as one: less than a wall and a deck's
/// thickness together, and far less than the clearance of a road crossing over another.
const SAME_LEVEL_M: f32 = 1.2;
/// How far (m) inside a road's edge a wall must stand to be in its way. Two decks side by side
/// keep the walls along the edge they share.
const EDGE_M: f64 = 0.06;
/// The same for a road whose traffic comes the other way: the walls between two carriageways
/// drawn a little too wide for their median stay up.
const MEDIAN_M: f64 = 1.;
/// Stubs of wall (m) shorter than this between two openings go too.
const STUB_M: f32 = 1.;
/// The side (m) of the squares roads are filed under.
const SQUARE_M: f64 = 32.;
/// How far (m) past a tile's edge its raised roads' walls may meet another road's middle: half
/// the width of each.
const REACH_M: f64 = 16.;
/// The length (m) of the pieces a raised road is noted in, as its lift changes.
const PIECE_M: f64 = 12.;

/// A stretch of drawn road surface, with its lift over the ground at either end.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Carriageway {
    /// As [`freeway::Span::corners`]: start and end of one side, then end and start of the other.
    pub corners: [DVec2; 4],
    pub lifts: [f32; 2],
    /// Whether all its traffic runs from its start to its end.
    pub one_way: bool,
}

/// A stretch of a road without its wall and edge line: the side, and shares of its length.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Opening {
    pub side: u8,
    pub from: f32,
    pub to: f32,
}

impl Carriageway {
    /// The road between the centreline points `ends`, `sides` being the offsets to its edges.
    pub fn new(ends: [DVec2; 2], sides: [DVec2; 2], lifts: [f64; 2], one_way: bool) -> Self {
        let ([a, b], [s, t]) = (ends, sides);
        Self {
            corners: [a + s, b + t, b - t, a - s],
            lifts: lifts.map(|h| h as f32),
            one_way,
        }
    }

    /// Notes the stretch of a road between the centreline points `a` and `b` that a tile's walls
    /// may meet: `side` gives the offset to its edge at a point, `rise` its lift there.
    pub fn note(
        survey: &mut Survey,
        [a, b]: [DVec2; 2],
        [lo, hi]: [DVec2; 2],
        side: impl Fn(DVec2) -> DVec2,
        rise: impl Fn(DVec2) -> f64,
        one_way: bool,
    ) {
        if !survey.detail.chunks() {
            return;
        }
        let Some((a, b)) = clip(a, b, lo - REACH_M, hi + REACH_M) else {
            return;
        };
        let steps = (a.distance(b) / PIECE_M).ceil().max(1.) as usize;
        let roads = Arc::make_mut(&mut survey.carriageways);
        for i in 0..steps {
            let ends = [i, i + 1].map(|i| a.lerp(b, i as f64 / steps as f64));
            roads.push(Self::new(ends, ends.map(&side), ends.map(&rise), one_way));
        }
    }

    fn middle(&self) -> [DVec2; 2] {
        let [a, b, c, d] = self.corners;
        [(a + d) * 0.5, (b + c) * 0.5]
    }

    fn axis(&self) -> DVec2 {
        let [a, b] = self.middle();
        (b - a).normalize_or_zero()
    }

    fn bounds(&self) -> (DVec2, DVec2) {
        let [a, rest @ ..] = self.corners;
        rest.iter()
            .fold((a, a), |(lo, hi), &p| (lo.min(p), hi.max(p)))
    }

    /// The shares of the wall `wall` (its ends, with their lifts) that stand on this road.
    fn under(&self, wall: [(DVec2, f32); 2], opposed: bool) -> Option<[f64; 2]> {
        let [(p, p_lift), (q, q_lift)] = wall;
        let mut kept = [0., 1.];
        // Keep the part of the wall where a value running from `v` to `w` is positive.
        let mut keep = |v: f64, w: f64| {
            if v < 0. && w < 0. {
                kept = [1., 0.];
            } else if (v < 0.) != (w < 0.) {
                let at = v / (v - w);
                if v < 0. {
                    kept[0] = f64::max(kept[0], at);
                } else {
                    kept[1] = f64::min(kept[1], at);
                }
            }
        };
        let centre = self.corners.iter().sum::<DVec2>() * 0.25;
        let sides = if opposed { MEDIAN_M } else { EDGE_M };
        // The ends reach out a little instead: roads carry on from piece to piece.
        for (i, inset) in [sides, -EDGE_M, sides, -EDGE_M].into_iter().enumerate() {
            let (a, b) = (self.corners[i], self.corners[(i + 1) % 4]);
            let mut inward = (b - a).perp().normalize_or_zero();
            if inward.dot(centre - a) < 0. {
                inward = -inward;
            }
            keep(inward.dot(p - a) - inset, inward.dot(q - a) - inset);
        }
        let [a, b] = self.middle();
        let along = b - a;
        let apart = |v: DVec2, lift: f32| {
            let t = (v - a).dot(along) / along.length_squared();
            f64::from(lift) - f64::from(self.lifts[0]).lerp(f64::from(self.lifts[1]), t)
        };
        let (v, w) = (apart(p, p_lift), apart(q, q_lift));
        let level = f64::from(SAME_LEVEL_M);
        keep(level - v, level - w);
        keep(level + v, level + w);
        (kept[1] > kept[0]).then_some(kept)
    }
}

fn squares((lo, hi): (DVec2, DVec2)) -> impl Iterator<Item = (i32, i32)> {
    let [lo, hi] = [lo, hi].map(|p| (p / SQUARE_M).floor().as_ivec2());
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |z| (x, z)))
}

/// Joins openings that meet or leave only a stub of wall between them, on a deck `length` m long.
fn joined(mut open: Vec<[f64; 2]>, length: f32) -> Vec<[f32; 2]> {
    open.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f32; 2]> = Vec::new();
    for [from, to] in open.into_iter().map(|o| o.map(|t| t as f32)) {
        match out.last_mut() {
            Some(last) if (from - last[1]) * length < STUB_M => last[1] = last[1].max(to),
            _ => out.push([from, to]),
        }
    }
    out
}

/// Opens the walls of the raised roads, and the edge lines of the marked ones, where they stand on
/// another road. For once every road frame has arrived.
pub fn open_edges(survey: &mut Survey) {
    let roads = std::mem::take(&mut survey.carriageways);
    let edged = |s: &freeway::Span| s.lanes > 0 || (s.deck && s.parapets);
    let chunks = Arc::make_mut(&mut survey.chunks);
    let mut wanted: CellSet<(i32, i32)> = CellSet::default();
    for span in chunks.values_mut().flat_map(|c| &mut c.freeways) {
        if edged(span) {
            wanted.extend(squares(span.carriageway().bounds()));
        }
    }
    if wanted.is_empty() {
        return;
    }
    let mut filed: CellMap<(i32, i32), Vec<&Carriageway>> = CellMap::default();
    for road in roads.iter() {
        for square in squares(road.bounds()).filter(|s| wanted.contains(s)) {
            filed.entry(square).or_default().push(road);
        }
    }
    for span in chunks.values_mut().flat_map(|c| &mut c.freeways) {
        if edged(span) {
            span.openings = openings(&span.carriageway(), &filed);
        }
    }
}

/// The openings in the walls of `deck` among the roads `filed` by square.
fn openings(deck: &Carriageway, filed: &CellMap<(i32, i32), Vec<&Carriageway>>) -> Vec<Opening> {
    let [a, b, c, d] = deck.corners;
    let axis = deck.axis();
    let near = squares(deck.bounds())
        .filter_map(|square| filed.get(&square))
        .flatten();
    let near: Vec<_> = timefly_core::lookup::examined("roads::openings", near).collect();
    let mut out = Vec::new();
    for (side, [p, q]) in [(0, [a, b]), (1, [d, c])] {
        let wall = [(p, deck.lifts[0]), (q, deck.lifts[1])];
        let open = near
            .iter()
            .filter_map(|road| {
                let opposed = deck.one_way && road.one_way && axis.dot(road.axis()) < -0.9;
                road.under(wall, opposed)
            })
            .collect();
        out.extend(
            joined(open, p.distance(q) as f32)
                .into_iter()
                .map(|[from, to]| Opening { side, from, to }),
        );
    }
    out
}

/// The stretches of wall left on `side` of a deck with these `openings`.
pub fn standing(openings: &[Opening], side: u8) -> impl Iterator<Item = [f32; 2]> {
    let mut from = 0.;
    openings
        .iter()
        .filter(move |o| o.side == side)
        .copied()
        .chain([Opening {
            side,
            from: 1.,
            to: 1.,
        }])
        .filter_map(move |o| {
            let stretch = [from, o.from];
            from = o.to;
            (stretch[1] - stretch[0] > 1e-3).then_some(stretch)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::flat_source_at;
    use timefly_core::flight::obstacles::Obstacle;

    fn road(from: [f64; 2], to: [f64; 2], half: f64, lift: f64, one_way: bool) -> Carriageway {
        let ends = [from, to].map(DVec2::from);
        let side = (ends[1] - ends[0]).normalize().perp() * half;
        Carriageway::new(ends, [side; 2], [lift; 2], one_way)
    }

    fn opened(deck: &Carriageway, roads: &[Carriageway]) -> Vec<Opening> {
        let mut filed: CellMap<(i32, i32), Vec<&Carriageway>> = CellMap::default();
        for road in roads {
            for square in squares(road.bounds()) {
                filed.entry(square).or_default().push(road);
            }
        }
        openings(deck, &filed)
    }

    #[test]
    fn a_wall_opens_across_a_road_at_its_level_alone() {
        // Side 0 of an eastbound deck lies to its +z (`perp` turns x to z).
        let deck = road([0., 0.], [40., 0.], 4., 6., false);
        let joining = |lift| road([20., 0.], [20., 30.], 3., lift, false);
        let at_level = opened(&deck, &[joining(6.)]);
        let [Opening { side: 0, from, to }] = at_level[..] else {
            panic!("{at_level:?}");
        };
        assert!((from * 40. - 17.06).abs() < 0.01 && (to * 40. - 22.94).abs() < 0.01);
        // One passing over or under leaves both walls standing.
        assert!(opened(&deck, &[joining(0.), joining(12.4)]).is_empty());
        // So do the deck itself, the next piece of its road and a deck built against it.
        let next = road([40., 0.], [80., 0.], 4., 6., false);
        let beside = road([0., 8.], [40., 8.], 4., 6., false);
        assert!(opened(&deck, &[deck.clone(), next, beside]).is_empty());
    }

    #[test]
    fn a_wall_opens_only_where_a_falling_road_is_level_with_it() {
        let deck = road([0., 0.], [40., 0.], 4., 6., false);
        let mut falling = road([0., 6.], [40., 6.], 4., 6., false);
        falling.lifts = [6., 2.];
        let open = opened(&deck, &[falling]);
        let [Opening { side: 0, from, to }] = open[..] else {
            panic!("{open:?}");
        };
        assert!(from == 0. && (to - 0.3).abs() < 0.001);
    }

    #[test]
    fn the_walls_between_two_ways_of_traffic_stay_up() {
        let deck = road([0., 0.], [40., 0.], 6., 6., true);
        let onward = road([0., 11.5], [40., 11.5], 6., 6., true);
        let oncoming = road([40., 11.5], [0., 11.5], 6., 6., true);
        assert_eq!(opened(&deck, &[onward]).len(), 1);
        assert!(opened(&deck, &[oncoming]).is_empty());
        // One standing well out in the oncoming lanes still goes.
        let across = road([40., 8.], [0., 8.], 6., 6., true);
        assert_eq!(opened(&deck, &[across]).len(), 1);
    }

    #[test]
    fn stubs_between_openings_go_and_the_rest_stands() {
        assert_eq!(
            joined(vec![[0.5, 0.6], [0., 0.2], [0.21, 0.3], [0.1, 0.15]], 20.),
            [[0., 0.3], [0.5, 0.6]]
        );
        let opening = |side, from, to| Opening { side, from, to };
        let openings = [
            opening(0, 0., 0.3),
            opening(0, 0.5, 0.6),
            opening(1, 0.2, 1.),
        ];
        let left = |side| standing(&openings, side).collect::<Vec<_>>();
        assert_eq!(left(0), [[0.3, 0.5], [0.6, 1.]]);
        assert_eq!(left(1), [[0., 0.2]]);
        assert_eq!(standing(&[], 0).collect::<Vec<_>>(), [[0., 1.]]);
    }

    /// The bug shot's junction (US 101 at Candlestick, 2026-12-27): a one-lane slip road runs at a
    /// slant into the middle of a raised motorway. Nothing may stand in a lane of either.
    #[test]
    fn a_slip_road_joins_a_raised_motorway_without_walls_across_the_lanes() {
        let mut source = flat_source_at(0., 0., 30.);
        Arc::make_mut(&mut source.grid).spec.snapshot =
            timefly_core::deep_time::YearsBp::of_year(2026);
        let key = SettlementTileKey { ix: 0, iz: 0 };
        // About 11 mm a unit: 200 m of motorway, met half way by 100 m of slip road.
        let rows = [
            ("[[1000,-9000],[10000,-9000],[19000,-9000]]", 8, 1),
            ("[[1000,-7000],[10000,-9000]]", 8 | 16, 2),
        ]
        .map(|(points, flags, id)| {
            let mut road: Road =
                serde_json::from_str(&format!("[{id},1900,2027,9,1,0,0,0,{points}]")).unwrap();
            let n = road.points.len();
            let mut bytes = vec![128, flags];
            bytes.extend(vec![10; n]);
            freeway::read_profiles(&bytes, std::slice::from_mut(&mut road)).unwrap();
            road
        });
        let mut network = Network::default();
        let mut survey = Survey::default();
        for road in &rows {
            road.project(&source, key, &mut survey, &mut network, false, None);
        }
        while network.pending() {
            network.step(&source, key, &mut survey);
        }
        let blocked = |survey: &Survey| {
            let spans: Vec<_> = survey.chunks.values().flat_map(|c| &c.freeways).collect();
            let decks: Vec<_> = spans.iter().map(|s| s.carriageway()).collect();
            let mut blocked = 0;
            for span in &spans {
                let mut solids = Vec::new();
                span.draw(
                    DVec2::ZERO,
                    &mut HashMap::new(),
                    &mut Builder::default(),
                    &mut solids,
                );
                // The deck's own two slabs come first, then its walls'.
                for wall in &solids[2..] {
                    let Obstacle::Slab { top, .. } = wall else {
                        panic!("a wall is a slab");
                    };
                    let p = (top.iter().sum::<Vec3>() / 3.).as_dvec3().xz();
                    // Half a metre in from the edge: clear of a deck's own wall.
                    blocked += usize::from(decks.iter().any(|deck| {
                        let [a, b] = deck.middle();
                        let half = deck.corners[0].distance(deck.corners[3]) * 0.5;
                        let along = (p - a).dot(deck.axis()) / a.distance(b);
                        (0. ..1.).contains(&along)
                            && (p - a).perp_dot(deck.axis()).abs() < half - 0.5
                    }));
                }
            }
            blocked
        };
        assert!(blocked(&survey) > 0, "the walls once crossed the lanes");
        survey.finish_roof_paint();
        assert_eq!(blocked(&survey), 0);
        assert!(survey.carriageways.is_empty());
        // The outer walls stand.
        let walls = survey
            .chunks
            .values()
            .flat_map(|c| &c.freeways)
            .flat_map(|s| [0, 1].map(|side| standing(&s.openings, side).count()))
            .sum::<usize>();
        assert!(walls > 20, "{walls} walls left");
        // The slip road's own edge lines stop with its walls: only the deck's paint is left there.
        let end = survey
            .chunks
            .values()
            .flat_map(|c| &c.freeways)
            .filter(|s| s.lanes == 1)
            .max_by(|a, b| a.corners[1].x.total_cmp(&b.corners[1].x))
            .unwrap();
        let mut meshes = HashMap::new();
        end.draw(
            DVec2::ZERO,
            &mut meshes,
            &mut Builder::default(),
            &mut Vec::new(),
        );
        assert!(meshes[&[224, 220, 202]].is_empty());
    }
}
