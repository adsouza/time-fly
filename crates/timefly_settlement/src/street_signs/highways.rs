//! Where the signs over the highways stand: past the exits, and now and then between them.

use bevy_math::{DVec2, Vec3};
use timefly_core::cell_map::{CellMap, CellSet};
use timefly_core::settlement::city::street_signs::{HighwaySigns, highway_message};

use super::{HighwaySign, dice, flat};
use crate::roads::freeway::{Segment, Span};
use crate::street_detail::{Ground, Piece, yaw};
use crate::survey::{CHUNK_M, Chunk};

/// How far (m) past an exit the sign about it stands.
const PAST_EXIT_M: f64 = 190.0;
/// How far apart (m) the signs over one direction of traffic stand at least: those past exits,
/// and any other.
const EXITS_APART_M: f64 = 450.0;
const APART_M: f64 = 1000.0;
/// The room (m) a sign takes over the road, up to its top.
const TOP_M: f32 = 11.0;
/// Another road this much (m) lower or higher is on another level.
const LEVEL_M: f32 = 2.0;

const SALT_ORDER: u64 = 0x4167_0001;
const SALT_MESSAGE: u64 = 0x4167_0002;

/// A place for a sign over a highway: the middle of the road, the way its traffic runs, its
/// lanes, and whether an exit has just gone by.
#[derive(Copy, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spot {
    pub at: DVec2,
    pub dir: DVec2,
    pub lanes: u8,
    pub after_exit: bool,
}

/// A stretch of a one-way highway or of a slip road.
#[derive(Copy, Clone, Debug)]
struct Stretch {
    from: DVec2,
    to: DVec2,
    lanes: u8,
}

fn node(p: DVec2) -> (i64, i64) {
    let k = (p * 1000.0).round().as_i64vec2();
    (k.x, k.y)
}

/// The places for signs over the highways of `segments` that lie `inside` the tile.
pub fn spots(segments: &[Segment], inside: &dyn Fn(DVec2) -> bool) -> Vec<Spot> {
    let stretch = |s: &Segment| Stretch {
        from: s.start,
        to: s.end,
        lanes: s.lanes(),
    };
    let one_way = || segments.iter().filter(|s| !s.two_way());
    let ramps: Vec<Stretch> = one_way().filter(|s| s.is_ramp()).map(stretch).collect();
    let mut roads: Vec<Stretch> = one_way().filter(|s| !s.is_ramp()).map(stretch).collect();
    // The packs' frames arrive in any order.
    let key = |s: &Stretch| (node(s.from), node(s.to));
    roads.sort_by_key(key);
    choose(&roads, &ramps, inside)
}

fn choose(roads: &[Stretch], ramps: &[Stretch], inside: &dyn Fn(DVec2) -> bool) -> Vec<Spot> {
    let mut onward: CellMap<(i64, i64), Vec<usize>> = CellMap::default();
    for (i, s) in roads.iter().enumerate() {
        onward.entry(node(s.from)).or_default().push(i);
    }
    let arrive: CellSet<_> = roads.iter().map(|s| node(s.to)).collect();
    let mut exits: Vec<_> = ramps
        .iter()
        .map(|r| node(r.from))
        .filter(|n| onward.contains_key(n) && arrive.contains(n))
        .collect();
    exits.sort_unstable();
    exits.dedup();
    let mut found: Vec<Spot> = Vec::new();
    let mut put = |spot: Option<Spot>, apart_m: f64| {
        let Some(spot) = spot.filter(|s| inside(s.at)) else {
            return;
        };
        let near = |s: &Spot| s.at.distance(spot.at) < apart_m && s.dir.dot(spot.dir) > 0.5;
        if !found.iter().any(near) {
            found.push(spot);
        }
    };
    for exit in exits {
        put(downstream(roads, &onward, exit), EXITS_APART_M);
    }
    let mut order: Vec<&Stretch> = roads.iter().collect();
    order.sort_by_key(|s| (dice(s.from, SALT_ORDER), node(s.from), node(s.to)));
    for s in order {
        let dir = (s.to - s.from).try_normalize();
        let spot = dir.map(|dir| Spot {
            at: (s.from + s.to) * 0.5,
            dir,
            lanes: s.lanes,
            after_exit: false,
        });
        put(spot, APART_M);
    }
    found
}

/// The place [`PAST_EXIT_M`] down the road from the exit at `at`, before any other way in.
fn downstream(
    roads: &[Stretch],
    onward: &CellMap<(i64, i64), Vec<usize>>,
    mut at: (i64, i64),
) -> Option<Spot> {
    let mut left = PAST_EXIT_M;
    let mut dir: Option<DVec2> = None;
    for _ in 0..64 {
        let next = onward.get(&at)?.iter().map(|&i| &roads[i]);
        let turn = |s: &Stretch| {
            let way = (s.to - s.from).normalize_or_zero();
            dir.map_or(0.0, |d| d.dot(way))
        };
        let s = next.max_by(|a, b| turn(a).total_cmp(&turn(b)))?;
        let len = s.from.distance(s.to);
        let way = (s.to - s.from).try_normalize()?;
        if left <= len {
            return Some(Spot {
                at: s.from + way * left,
                dir: way,
                lanes: s.lanes,
                after_exit: true,
            });
        }
        left -= len;
        dir = Some(way);
        at = node(s.to);
    }
    None
}

/// Where `p` lies on the road `span`: the height of its surface there, if it does within `slack`
/// (m) of its edges.
fn surface(span: &Span, p: DVec2, slack: f64) -> Option<f32> {
    let [a, b, c, d] = span.corners;
    let (from, to) = ((a + d) * 0.5, (b + c) * 0.5);
    let along = flat(to) - flat(from);
    let len = along.length();
    let axis = along.try_normalize()?;
    let q = p - flat(from);
    let half = flat(a).distance(flat(d)) * 0.5;
    let t = q.dot(axis);
    let on = (-0.5..=len + 0.5).contains(&t) && q.perp_dot(axis).abs() <= half + slack;
    on.then(|| from.y + (to.y - from.y) * (t / len).clamp(0.0, 1.0) as f32)
}

/// The spans of road in the chunks within a sign's width of `p`.
fn spans_near(chunks: &CellMap<(i32, i32), Chunk>, p: DVec2) -> Vec<&Span> {
    const REACH_M: f64 = 30.0;
    let lo = ((p - REACH_M) / CHUNK_M).floor().as_ivec2();
    let hi = ((p + REACH_M) / CHUNK_M).floor().as_ivec2();
    let cells = (lo.x..=hi.x).flat_map(|x| (lo.y..=hi.y).map(move |z| (x, z)));
    let close = |s: &&Span| {
        let middle = s.corners.iter().sum::<Vec3>() * 0.25;
        flat(middle).distance(p) < REACH_M
    };
    cells
        .filter_map(|cell| chunks.get(&cell))
        .flat_map(|c| c.freeways.iter().filter(close))
        .collect()
}

/// Puts up the signs at `spots` whose roads were drawn, `clear` telling where a leg may stand.
pub fn place(
    pieces: &mut Vec<Piece>,
    ground: &impl Ground,
    spots: &[Spot],
    chunks: &CellMap<(i32, i32), Chunk>,
    clear: &dyn Fn(DVec2) -> bool,
    style: &mut dyn FnMut(DVec2) -> Option<HighwaySigns>,
) {
    for spot in spots {
        let spans = spans_near(chunks, spot.at);
        let Some(looks) = style(spot.at) else {
            continue;
        };
        let Some((at, legs)) = stand(ground, spot, &spans, clear) else {
            continue;
        };
        pieces.push(Piece::HighwaySign(HighwaySign {
            at,
            facing: yaw(-spot.dir),
            legs,
            cell: highway_message(spot.lanes, spot.after_exit, dice(spot.at, SALT_MESSAGE)),
            voice: looks.voice,
            paint: looks.paint,
        }));
    }
}

/// The road's middle under a sign at `spot` and its legs, unless another road runs through it.
#[allow(clippy::type_complexity)]
fn stand(
    ground: &impl Ground,
    spot: &Spot,
    spans: &[&Span],
    clear: &dyn Fn(DVec2) -> bool,
) -> Option<(Vec3, [Option<[f32; 2]>; 2])> {
    let along = |s: &Span| {
        let [a, b, ..] = s.corners;
        (flat(b) - flat(a)).normalize_or_zero().dot(spot.dir)
    };
    let (road, y) = spans
        .iter()
        .filter(|s| !s.two_way && along(s) > 0.95)
        .find_map(|s| surface(s, spot.at, -1.5).map(|y| (*s, y)))?;
    let half = flat(road.corners[0]).distance(flat(road.corners[3])) * 0.5;
    // Outside the wall of a raised road, or a little into the verge.
    let out = half + if road.deck { 0.3 } else { 0.9 };
    let right = spot.dir.perp();
    let roads = |p: DVec2, slack: f64| spans.iter().filter_map(move |s| surface(s, p, slack));
    let over = |p: DVec2| roads(p, 0.4).any(|h| h > y + LEVEL_M && h < y + TOP_M);
    let width = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|k| spot.at + right * (out * k));
    // Both a step before and after it: a crossing road needs room.
    if width
        .iter()
        .any(|&p| [-2.0, 0.0, 2.0].iter().any(|&k| over(p + spot.dir * k)))
    {
        return None;
    }
    let legs = [1.0, -1.0].map(|side| {
        let p = spot.at + right * (out * side);
        let on_road = roads(p, 0.1).any(|h| (h - y).abs() < LEVEL_M);
        let blocked = !road.deck && !clear(p);
        let below = if road.deck {
            1.0
        } else {
            (y - ground.ground(p)).max(0.0) + 0.3
        };
        (!on_road && !blocked && below < 4.0).then_some([out as f32, below])
    });
    legs.iter().any(Option::is_some).then(|| {
        let at = Vec3::new(spot.at.x as f32, y, spot.at.y as f32);
        (at, legs)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use timefly_core::settlement::city::street_signs::{
        AFTER_EXIT, HighwayPaint, StreetVoice, TWO_LANES,
    };

    struct Flat;
    impl Ground for Flat {
        fn ground(&self, _: DVec2) -> f32 {
            0.0
        }
    }

    /// A road of `n` stretches of 100 m to the east.
    fn road(n: usize, y: f64) -> Vec<Stretch> {
        (0..n)
            .map(|i| Stretch {
                from: DVec2::new(i as f64 * 100.0, y),
                to: DVec2::new((i + 1) as f64 * 100.0, y),
                lanes: 3,
            })
            .collect()
    }

    fn span(from: Vec3, to: Vec3, half: f32) -> Span {
        let side = (to - from).normalize().cross(Vec3::Y) * half;
        let corners = [from + side, to + side, to - side, from - side];
        Span::ordinary(corners, [70; 3], None)
    }

    #[test]
    fn a_sign_scolds_past_each_exit_and_others_keep_apart() {
        let roads = road(60, 0.0);
        let exit = Stretch {
            from: DVec2::new(1000.0, 0.0),
            to: DVec2::new(1080.0, 30.0),
            lanes: 1,
        };
        let found = choose(&roads, &[exit], &|_| true);
        let past: Vec<_> = found.iter().filter(|s| s.after_exit).collect();
        assert_eq!(past.len(), 1);
        assert!(past[0].at.distance(DVec2::new(1190.0, 0.0)) < 1e-6);
        assert!(
            (4..=7).contains(&found.len()),
            "{} signs in 6 km",
            found.len()
        );
        for (i, a) in found.iter().enumerate() {
            for b in &found[i + 1..] {
                assert!(a.at.distance(b.at) >= APART_M);
            }
        }
        // An entrance is no exit.
        let entrance = Stretch {
            from: DVec2::new(920.0, 30.0),
            to: DVec2::new(1000.0, 0.0),
            lanes: 1,
        };
        assert!(
            choose(&roads, &[entrance], &|_| true)
                .iter()
                .all(|s| !s.after_exit)
        );
        let west = |p: DVec2| p.x < 500.0;
        assert!(
            choose(&roads, &[exit], &west)
                .iter()
                .all(|s| s.at.x < 500.0)
        );
    }

    fn placed(spans: Vec<Span>, spot: Spot) -> Vec<HighwaySign> {
        let mut chunks: CellMap<(i32, i32), Chunk> = CellMap::default();
        chunks.entry((0, 0)).or_default().freeways = spans;
        let mut pieces = Vec::new();
        place(&mut pieces, &Flat, &[spot], &chunks, &|_| true, &mut |_| {
            Some(HighwaySigns {
                voice: StreetVoice::German,
                paint: HighwayPaint::Blue,
            })
        });
        let sign = |p| match p {
            Piece::HighwaySign(s) => s,
            other => panic!("{other:?}"),
        };
        pieces.into_iter().map(sign).collect()
    }

    #[test]
    fn a_sign_spans_its_road_and_keeps_off_the_others() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let here = || span(at(0.0, 0.2, 50.0), at(40.0, 0.2, 50.0), 6.0);
        let spot = Spot {
            at: DVec2::new(20.0, 50.0),
            dir: DVec2::X,
            lanes: 2,
            after_exit: false,
        };
        let alone = placed(vec![here()], spot);
        assert_eq!(alone.len(), 1);
        assert_eq!(alone[0].at, at(20.0, 0.2, 50.0));
        assert!(
            alone[0]
                .legs
                .iter()
                .all(|l| l.is_some_and(|[out, _]| out > 6.0))
        );
        assert!(!AFTER_EXIT.contains(&usize::from(alone[0].cell)));
        let past = placed(
            vec![here()],
            Spot {
                after_exit: true,
                ..spot
            },
        );
        assert!(AFTER_EXIT.contains(&usize::from(past[0].cell)));
        assert!(!TWO_LANES.contains(&usize::from(past[0].cell)));
        // The other carriageway takes the leg on its side (the reader's left, to the north).
        let beside = span(at(40.0, 0.2, 38.0), at(0.0, 0.2, 38.0), 6.0);
        let legs = placed(vec![here(), beside], spot)[0].legs;
        assert!(legs[0].is_some() && legs[1].is_none(), "{legs:?}");
        // A bridge across leaves no room, one below does no harm.
        let across = |y: f32| span(at(20.0, y, 30.0), at(20.0, y, 58.0), 4.0);
        assert!(placed(vec![here(), across(6.0)], spot).is_empty());
        assert_eq!(placed(vec![here(), across(-7.0)], spot).len(), 1);
        // Nothing was drawn here: a tunnel, or a landmark's own deck.
        assert!(placed(Vec::new(), spot).is_empty());
    }
}
