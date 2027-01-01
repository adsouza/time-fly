//! A settlement tile's power lines ([`timefly_core::settlement::power`]): the pylons that stand in
//! it, each with the wires that go on to the next, and the ground they keep clear.
//!
//! Every tile works out a pylon from its line alone, so two tiles that share a span agree on both
//! its ends. Trees keep off the strip under the wires, and so do made-up houses and roads; mapped
//! ones stay.
use std::sync::Arc;

use timefly_core::flight::obstacles::Obstacle;
use timefly_core::settlement::field::Round;
use timefly_core::settlement::layout::OrientedRect;
use timefly_core::settlement::power::{Node, Pylon, Run, Voltage};
use timefly_core::settlement::sites::{drawn_water, seed_unit_at};
use timefly_core::terrain::drawn_ground_m;

use crate::prelude::*;
use crate::pylons::{GANTRY_BOARD, GANTRY_SHARE, Hold, gantry_holds, holds, pad_box, solid};
use crate::reach::SITE_REACH_M;
use crate::survey::Survey;
use crate::tile_types::{SettlementSource, SettlementTileKey};

const STREAM_HEIGHT: u32 = 0x5051;
/// The lowest wire hangs at least this high (m) over the ground.
const CLEAR_M: f32 = 8.0;
/// A pylon is made at most so much taller than usual to keep them there.
const TALLEST: f32 = 0.9;
/// A wire hangs by its span squared over eight times this (m).
const TENSION_M: f32 = 1_500.0;
/// Where the spans are shorter than this (m), so are the pylons.
const USUAL_SPAN_M: f32 = 110.0;
/// How far (m) past its feet a pylon keeps plants and made-up houses off.
const FOOT_CLEAR_M: f64 = 1.5;
/// Made-up houses and roads keep so far (m) from the middle of the line, and trees so far, by
/// voltage.
const HOUSES_M: [f64; 5] = [6., 13., 17., 24., 32.];
const TREES_M: [f64; 5] = [8., 15., 19., 26., 36.];
/// The ground of a yard may rise or fall by this (m) at most; on a steeper place there is none.
const YARD_SLOPE_M: f32 = 2.4;

/// How a pylon stands.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stood {
    /// Its foot on the drawn ground, or the water's level (region-local).
    pub at: Vec3,
    pub height: f32,
    /// Turned by this about y, its +X looks along the line.
    pub yaw: f32,
    /// It is the gantry of a yard at the line's end, and no pylon.
    pub gantry: bool,
}

impl Stood {
    fn turn(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
    }

    /// Where the wires of its line hang, in the region.
    fn holds(&self, line: &Line) -> impl Iterator<Item = (Vec3, bool)> + use<> {
        let held: Vec<Hold> = if self.gantry {
            gantry_holds(line.pylon, line.one_side)
        } else {
            holds(line.pylon, line.one_side)
        };
        let (at, turn, height) = (self.at, self.turn(), self.height);
        held.into_iter()
            .map(move |h| (at + turn * h.at * height, h.ground))
    }
}

/// What all of a line's pylons share.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Line {
    pub pylon: Pylon,
    pub voltage: Voltage,
    pub one_side: bool,
}

/// A pylon of the tile.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Placed {
    pub line: Line,
    pub stood: Stood,
    /// Another line's pylon stands here and holds these wires too.
    pub shared: bool,
    /// The next one, if wires go on to it.
    pub next: Option<Stood>,
    /// The yard behind it, if it is a gantry.
    pub yard: Option<Yard>,
}

/// The end of a line in a substation.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Yard {
    /// Turned by this about y, its +X looks away from the line.
    pub yaw: f32,
    /// How far (m) its gravel lies over the gantry's foot, if the ground is level enough for more
    /// of it than the gantry.
    pub level: Option<f32>,
}

/// A wire's two ends and how far (m) it hangs below the straight line between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wire {
    pub from: Vec3,
    pub to: Vec3,
    pub sag: f32,
    /// It takes the lightning, and is thinner than those that carry the current.
    pub ground: bool,
}

impl Wire {
    /// The place `t` (0 to 1) of the way along it.
    pub fn at(&self, t: f32) -> Vec3 {
        self.from.lerp(self.to, t) - Vec3::Y * 4. * self.sag * t * (1. - t)
    }
}

/// How far (m) a wire over a span of `length` (m) hangs.
pub fn sag_m(length: f32) -> f32 {
    length * length / (8. * TENSION_M)
}

impl Placed {
    pub fn wires(&self) -> Vec<Wire> {
        let Some(next) = self.next else {
            return Vec::new();
        };
        let sag = sag_m(self.stood.at.distance(next.at));
        self.stood
            .holds(&self.line)
            .zip(next.holds(&self.line))
            .map(|((from, ground), (to, _))| Wire {
                from,
                to,
                // It is strung tighter than the rest, to keep over them.
                sag: if ground { 0.8 * sag } else { sag },
                ground,
            })
            .collect()
    }

    pub fn ground(&self) -> DVec2 {
        DVec2::new(self.stood.at.x.into(), self.stood.at.z.into())
    }

    /// Its colliders: the pylon's, or the gantry's posts and board and the transformer.
    pub fn obstacles(&self) -> Vec<Obstacle> {
        let Stood {
            at, height, yaw, ..
        } = self.stood;
        let (boxes, yaw) = match self.yard {
            _ if self.shared => return Vec::new(),
            None => (solid(self.line.pylon), yaw),
            Some(Yard { yaw, level }) => {
                let post = Vec3::new(0.05, 0.43, 0.05);
                let mut out = Vec::from([-0.62, 0.62].map(|z| (Vec3::new(0., 0.43, z), post)));
                out.push((Vec3::Y * 0.83, Vec3::new(0.04, 0.04, 0.62)));
                let [board, size] = GANTRY_BOARD;
                out.push((board, size / 2.));
                if let Some(up) = level {
                    let middle = Vec3::new(1.5, 0.17 + up / height, 0.);
                    out.push((middle, Vec3::new(0.2, 0.17, 0.3)));
                }
                (out, yaw)
            }
        };
        let turn = Quat::from_rotation_y(yaw);
        boxes
            .into_iter()
            .map(|(middle, half)| Obstacle::OrientedBox {
                centre_m: at.as_dvec3() + (turn * middle * height).as_dvec3(),
                half_m: half * height,
                yaw,
            })
            .collect()
    }

    /// The rounds of ground that trees keep off: under its wires to the next, and about its foot.
    fn open_rounds(&self) -> Vec<Round> {
        let radius = TREES_M[self.line.voltage as usize];
        let from = self.ground();
        let to = self
            .next
            .map_or(from, |n| DVec2::new(n.at.x.into(), n.at.z.into()));
        // So close that the strip's edge is nearly straight.
        let steps = (from.distance(to) / (0.8 * radius)).ceil().max(1.) as usize;
        (0..steps)
            .map(|k| (from.lerp(to, k as f64 / steps as f64).to_array(), radius))
            .collect()
    }
}

/// The usual height (m) of a line's pylons.
fn usual_height_m(line: &Line) -> f32 {
    let [low, kv100, kv200, kv300, kv600] = match line.pylon {
        // Two circuits one over the other are carried higher than three wires side by side.
        Pylon::Barrel | Pylon::Tube => [24., 32., 42., 54., 66.],
        Pylon::Danube => [22., 29., 39., 52., 62.],
        Pylon::Delta => [18., 25., 33., 42., 52.],
        Pylon::Triangle | Pylon::Pole => [18., 27., 36., 46., 56.],
        Pylon::HFrame => [14., 19., 25., 33., 42.],
        Pylon::Guyed => [18., 25., 32., 40., 50.],
    };
    match line.voltage {
        Voltage::Low => low,
        Voltage::Kv100 => kv100,
        Voltage::Kv200 => kv200,
        Voltage::Kv300 => kv300,
        Voltage::Kv600 => kv600,
    }
}

/// How high the lowest wire hangs on a pylon of height 1.
fn lowest(line: &Line) -> f32 {
    let held = holds(line.pylon, line.one_side);
    held.iter().map(|h| h.at.y).fold(1., f32::min)
}

/// The nodes of a run that lie `at` these places, on the drawn ground: `None` past the region's
/// edge, and where a landmark, an airport or a railway has the place.
fn stand(source: &SettlementSource, run: &Run, at: &[Option<DVec2>]) -> Vec<Option<Stood>> {
    let line = line_of(run);
    let surface = |p: DVec2| {
        let ground = drawn_ground_m(&source.grid, &source.settings, p.x, p.y, 0);
        drawn_water(&source.grid, p.x, p.y).map_or(ground, |water| water.max(ground))
    };
    let feet: Vec<Option<(DVec2, f32)>> = at
        .iter()
        .map(|p| {
            let p = (*p)?;
            (!source.works.reserved(p.x, p.y)).then(|| (p, surface(p)))
        })
        .collect();
    let lowest = lowest(&line);
    let span = |k: usize| {
        let (a, b) = (at.get(k)?.as_ref()?, at.get(k + 1)?.as_ref()?);
        Some(a.distance(*b) as f32)
    };
    // Pylons that stand close together, as inside a substation, are lower.
    let height = |k: usize, longest: f32| {
        let n = &run.nodes[k];
        let own = 0.93 + 0.14 * seed_unit_at(n.seed, STREAM_HEIGHT, 0) as f32;
        let short = (longest / USUAL_SPAN_M).clamp(0.45, 1.);
        let usual = usual_height_m(&line) * own * short;
        if n.yard { usual * GANTRY_SHARE } else { usual }
    };
    // How much taller both ends of the span after each node have to be. Another run that has only
    // this span's two ends must find the same, so their other spans don't count.
    let raise = |k: usize| -> f32 {
        let (Some((a, foot)), Some(Some((b, next)))) = (feet[k], feet.get(k + 1).copied()) else {
            return 0.;
        };
        if !run.nodes[k].wired {
            return 0.;
        }
        const SAMPLES: usize = 6;
        let length = a.distance(b) as f32;
        let hang = |k: usize, foot: f32| {
            let low = if run.nodes[k].yard { 0.8 } else { lowest };
            foot + low * height(k, length)
        };
        let ends = [hang(k, foot), hang(k + 1, next)];
        let sag = sag_m(length);
        (1..SAMPLES)
            .map(|s| {
                let t = s as f32 / SAMPLES as f32;
                let wire = ends[0] + (ends[1] - ends[0]) * t - 4. * sag * t * (1. - t);
                surface(a.lerp(b, t.into())) + CLEAR_M - wire
            })
            .fold(0., f32::max)
    };
    let raises: Vec<f32> = (0..feet.len()).map(raise).collect();
    let heading = |k: usize| {
        let here = feet[k].map(|(p, _)| p)?;
        let step = |j: Option<usize>, sign: f64| {
            let (p, _) = feet.get(j?).copied().flatten()?;
            ((p - here) * sign).try_normalize()
        };
        let into = step(k.checked_sub(1).filter(|&j| run.nodes[j].wired), -1.);
        let on = step(run.nodes[k].wired.then_some(k + 1), 1.);
        let sum = into.unwrap_or_default() + on.unwrap_or_default();
        // A hairpin's pylon looks one of the two ways.
        sum.try_normalize().or(on).or(into)
    };
    (0..feet.len())
        .map(|k| {
            let (p, foot) = feet[k]?;
            let gantry = run.nodes[k].yard;
            let before = k.checked_sub(1).map_or(0., |j| raises[j]);
            let more = if gantry { 0. } else { raises[k].max(before) };
            let ways = [k.checked_sub(1).and_then(span), span(k)];
            let usual = height(k, ways.into_iter().flatten().fold(0., f32::max));
            let way = heading(k).unwrap_or(DVec2::X);
            Some(Stood {
                at: Vec3::new(p.x as f32, foot, p.y as f32),
                height: usual + more.min(TALLEST * usual),
                yaw: (-way.y).atan2(way.x) as f32,
                gantry,
            })
        })
        .collect()
}

fn line_of(run: &Run) -> Line {
    Line {
        pylon: run.pylon,
        voltage: run.voltage,
        one_side: run.one_side,
    }
}

/// The yard at the end of the line that is its node `k`.
fn yard(source: &SettlementSource, run: &Run, k: usize, stood: &Stood) -> Yard {
    // Away from the wires.
    let yaw = if run.nodes[k].wired {
        stood.yaw + std::f32::consts::PI
    } else {
        stood.yaw
    };
    let turn = Quat::from_rotation_y(yaw);
    let [size, middle] = pad_box();
    let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| {
        let corner = middle + size * 0.5 * Vec3::new(x, 0., z);
        let at = stood.at + turn * (corner * stood.height).with_y(0.);
        let (x, z) = (at.x.into(), at.z.into());
        let taken = source.works.reserved(x, z) || drawn_water(&source.grid, x, z).is_some();
        (!taken).then(|| drawn_ground_m(&source.grid, &source.settings, x, z, 0) - stood.at.y)
    });
    let highest = corners.iter().try_fold(0f32, |top, &up| Some(top.max(up?)));
    let lowest = corners.iter().flatten().copied().fold(0., f32::min);
    Yard {
        yaw,
        level: highest.filter(|top| top - lowest < YARD_SLOPE_M),
    }
}

fn insert(ground: &mut Arc<timefly_core::settlement::city::SurveyGround>, rect: &OrientedRect) {
    let [a, b, c, d] = rect.corners().map(DVec2::from);
    let ground = Arc::make_mut(ground);
    ground.insert([a, b, c]);
    ground.insert([a, c, d]);
}

/// The part of a run whose spans come into the box from `near` to `far`, with the two nodes
/// before and after it that its pylons' heights and turns go by.
fn part(run: &Run, at: &[Option<DVec2>], near: DVec2, far: DVec2) -> Option<Run> {
    let comes = |k: &usize| {
        let ends = [at[*k], at.get(k + 1).copied().flatten()];
        let ends = ends.into_iter().flatten();
        let (lo, hi) = ends.fold((DVec2::MAX, DVec2::MIN), |(lo, hi), p| {
            (lo.min(p), hi.max(p))
        });
        hi.cmpge(near).all() && lo.cmple(far).all()
    };
    let first = (0..at.len()).find(comes)?;
    let last = (0..at.len()).rfind(comes)?;
    let kept = first.saturating_sub(2)..(last + 4).min(at.len());
    let mut nodes = run.nodes[kept].to_vec();
    // These only lend their places.
    for (k, node) in nodes.iter_mut().enumerate() {
        node.lead |= k < first.min(2) || k > last - first + first.min(2);
    }
    Some(Run {
        nodes,
        ..run.clone()
    })
}

/// Stands the `runs` that stood at the region's date in the tile `key`, and keeps their ground, and
/// that of the ones just outside it, from what is made up.
pub fn lay(source: &SettlementSource, key: SettlementTileKey, survey: &mut Survey, runs: &[Run]) {
    let year = source.grid.spec.snapshot.date();
    let tile = key.rect();
    let near = DVec2::from(tile.min_m) - SITE_REACH_M;
    let far = DVec2::from(tile.min_m) + tile.size_m + SITE_REACH_M;
    let basis = source.grid.spec.frame().basis();
    for run in runs.iter().filter(|r| r.stands(year)) {
        let Some(run) = &part(run, &run.place(&basis), near, far) else {
            continue;
        };
        let stood = stand(source, run, &run.place(&basis));
        let line = line_of(run);
        for (k, node) in run.nodes.iter().enumerate() {
            let Node {
                lead,
                shared,
                wired,
                ..
            } = *node;
            let Some(own) = stood[k].filter(|_| !lead) else {
                continue;
            };
            let next = stood.get(k + 1).copied().flatten().filter(|_| wired);
            let mut placed = Placed {
                line,
                stood: own,
                shared,
                next,
                yard: None,
            };
            let at = placed.ground();
            let ends = next.map_or(at, |n| DVec2::new(n.at.x.into(), n.at.z.into()));
            let reach = HOUSES_M[line.voltage as usize];
            if at.max(ends).cmplt(near - reach).any() || at.min(ends).cmpgt(far + reach).any() {
                continue;
            }
            if own.gantry {
                placed.yard = Some(yard(source, run, k, &own));
            }
            reserve(survey, &placed, ends, reach);
            let inside = |(at, radius): &Round| {
                let (at, lo) = (DVec2::from(*at), DVec2::from(tile.min_m));
                at.distance(at.clamp(lo, lo + tile.size_m)) < *radius
            };
            let rounds = placed.open_rounds().into_iter().filter(inside);
            survey.under_lines.extend(rounds);
            if tile.contains(at.x, at.y) {
                survey.power.push(placed);
            }
        }
    }
}

/// Once every line is laid: a pylon that another line shares with one that did not stand yet is its
/// own, two lines that end at one place share its gantry, and yards don't stand on one another.
pub fn settle(survey: &mut Survey) {
    const SAME_M: f32 = 4.;
    let by = |list: &[Vec3], at: Vec3, reach: f32| list.iter().any(|p| p.distance(at) < reach);
    let mut own: Vec<Vec3> = (survey.power.iter())
        .filter(|p| !p.shared && p.yard.is_none())
        .map(|p| p.stood.at)
        .collect();
    let mut yards = Vec::new();
    for placed in &mut survey.power {
        let Stood { at, height, .. } = placed.stood;
        if let Some(yard) = &mut placed.yard {
            // As wide as its gantry, and longer than wide.
            placed.shared = by(&own, at, height);
            if placed.shared || by(&yards, at, 2.6 * height) {
                yard.level = None;
            } else {
                yards.push(at);
            }
        } else if placed.shared {
            placed.shared = by(&own, at, SAME_M);
        } else {
            continue;
        }
        if !placed.shared {
            own.push(at);
        }
    }
}

fn reserve(survey: &mut Survey, placed: &Placed, ends: DVec2, reach: f64) {
    let at = placed.ground();
    let along = ends - at;
    if along.length() > 1. {
        let strip = OrientedRect {
            centre: ((at + ends) / 2.).to_array(),
            half: [along.length() / 2., reach],
            yaw: (-along.y).atan2(along.x),
        };
        insert(&mut survey.wayleaves, &strip);
    }
    let foot = if let Some(Yard { yaw, .. }) = placed.yard {
        let [size, middle] = pad_box();
        let height = f64::from(placed.stood.height);
        let out = Quat::from_rotation_y(yaw) * middle;
        OrientedRect {
            centre: (at + DVec2::new(out.x.into(), out.z.into()) * height).to_array(),
            half: [size.x, size.z].map(|s| f64::from(s) / 2. * height + FOOT_CLEAR_M),
            yaw: yaw.into(),
        }
    } else {
        let feet = if placed.line.pylon == Pylon::HFrame {
            0.12
        } else {
            0.09
        };
        OrientedRect {
            centre: at.to_array(),
            half: [feet * f64::from(placed.stood.height) + FOOT_CLEAR_M; 2],
            yaw: placed.stood.yaw.into(),
        }
    };
    insert(&mut survey.generated_only, &foot);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{flat_source_at, flat_source_in};
    use timefly_core::deep_time::CalendarYear;
    use timefly_core::settlement::power::Cohort;

    const KEY: SettlementTileKey = SettlementTileKey { ix: 0, iz: 0 };
    /// Degrees to a metre.
    const DEG: f64 = 1. / 111_195.;

    fn node(east: f64, south: f64) -> Node {
        Node {
            lat: -south * DEG,
            lon: east * DEG,
            lead: false,
            shared: false,
            wired: true,
            yard: false,
            seed: (east * 7. + south) as u32,
        }
    }

    /// A line through these places (m east and south of the region's middle).
    fn line(places: &[[f64; 2]]) -> Run {
        let mut nodes: Vec<Node> = places.iter().map(|&[x, z]| node(x, z)).collect();
        nodes.last_mut().unwrap().wired = false;
        Run {
            pylon: Pylon::Barrel,
            voltage: Voltage::Kv300,
            one_side: false,
            from: Some(1960),
            cohort: Cohort::Early,
            turn: 0.,
            nodes,
        }
    }

    /// One that runs east 500 m south of the middle, over several tiles.
    fn eastward() -> Run {
        let places: Vec<[f64; 2]> = (0..20)
            .map(|k| [-1_500. + 350. * f64::from(k), 500.])
            .collect();
        line(&places)
    }

    fn laid(source: &SettlementSource, ix: i64, runs: &[Run]) -> Survey {
        let mut survey = Survey::default();
        lay(source, SettlementTileKey { ix, ..KEY }, &mut survey, runs);
        settle(&mut survey);
        survey
    }

    fn at(x: f64, z: f64) -> OrientedRect {
        OrientedRect {
            centre: [x, z],
            half: [2., 2.],
            yaw: 0.,
        }
    }

    #[test]
    fn tiles_share_out_a_line_and_agree_on_the_spans_between_them() {
        let source = flat_source_at(0., 0., 30.);
        let tiles = [-1, 0, 1].map(|ix| laid(&source, ix, &[eastward()]));
        let mut all: Vec<Placed> = tiles.iter().flat_map(|t| t.power.clone()).collect();
        all.sort_by(|a, b| a.stood.at.x.total_cmp(&b.stood.at.x));
        assert!(all.len() > 6);
        for pair in all.windows(2) {
            assert_eq!(pair[0].next, Some(pair[1].stood));
            assert!((pair[1].stood.at.x - pair[0].stood.at.x - 350.).abs() < 2.);
        }
        for placed in &all {
            assert!(placed.stood.yaw.abs() < 0.01, "{}", placed.stood.yaw);
        }
    }

    #[test]
    fn a_line_cut_into_runs_stands_as_a_whole_one_does() {
        let source = flat_source_at(0., 0., 30.);
        // Its spans grow ever longer, so its pylons' heights differ.
        let bends =
            (0..12).map(|k: i32| [20. + 7. * f64::from(k * k), 400. + 30. * f64::from(k % 3)]);
        let whole = line(&bends.collect::<Vec<_>>());
        // As the bake cuts them: a node before each and two after.
        let [mut first, mut second] = [whole.clone(), whole.clone()];
        first.nodes.truncate(8);
        first.nodes[6..].iter_mut().for_each(|n| n.lead = true);
        second.nodes.drain(..5);
        second.nodes[0].lead = true;
        let whole = laid(&source, 0, &[whole]).power;
        assert!(whole.len() > 7);
        assert_eq!(laid(&source, 0, &[first, second]).power, whole);
    }

    #[test]
    fn wires_hang_clear_of_the_ground_from_the_arms() {
        let source = flat_source_at(0., 0., 30.);
        for placed in laid(&source, 0, &[eastward()]).power {
            let wires = placed.wires();
            assert_eq!(wires.len(), 7);
            for wire in &wires {
                assert!((0..=10).all(|k| wire.at(k as f32 / 10.).y > 30. + CLEAR_M - 0.1));
                let foot = wire.from - placed.stood.at;
                assert!(foot.y < placed.stood.height * 1.01 && foot.xz().length() < 15.);
            }
        }
    }

    #[test]
    fn houses_and_trees_keep_from_under_a_line_and_roads_do_not() {
        let source = flat_source_at(0., 0., 30.);
        let survey = laid(&source, 0, &[eastward()]);
        assert!(survey.wayleaves.overlaps(&at(400., 500.)));
        assert!(!survey.wayleaves.overlaps(&at(400., 560.)));
        // Lanes keep off the pylons' feet alone.
        let foot = survey.power[0].ground();
        assert!(survey.generated_only.overlaps(&at(foot.x, foot.y)));
        assert!(!survey.generated_only.overlaps(&at(foot.x + 100., foot.y)));
        // In the whole tile, wherever the span's pylons stand.
        let open = |x: f64, z: f64| {
            let near = |([a, b], r): &Round| (x - a).hypot(z - b) < *r;
            survey.under_lines.iter().any(near)
        };
        let across = key_width();
        assert!((0..50).all(|k| open(f64::from(k) * across / 50., 510.)));
        assert!(!open(400., 560.));
    }

    fn key_width() -> f64 {
        KEY.rect().size_m
    }

    #[test]
    fn a_line_stands_from_its_year_on_and_not_in_a_landmarks_place() {
        let then = flat_source_in(0., 0., 30., CalendarYear(1929));
        assert!(laid(&then, 0, &[eastward()]).power.is_empty());
        let later = flat_source_in(0., 0., 30., CalendarYear(1974));
        assert!(!laid(&later, 0, &[eastward()]).power.is_empty());
    }

    #[test]
    fn a_line_ends_in_one_yard_that_faces_away_from_it() {
        let source = flat_source_at(0., 0., 30.);
        let mut run = line(&[[700., 300.], [400., 300.], [100., 300.]]);
        run.nodes[2].yard = true;
        let mut other = line(&[[106., 310.], [400., 700.]]);
        other.nodes[0].yard = true;
        let survey = laid(&source, 0, &[run, other]);
        let yards: Vec<(Yard, Stood)> = (survey.power.iter())
            .filter_map(|p| Some((p.yard?, p.stood)))
            .collect();
        assert_eq!(yards.len(), 2);
        let (yard, stood) = yards[0];
        // On to the west, as the line came.
        let away = Quat::from_rotation_y(yard.yaw) * Vec3::X;
        assert!(away.x < -0.99, "{away}");
        assert!(stood.gantry && stood.height < 30.);
        assert!(yard.level.is_some() && yards[1].0.level.is_none());
        // The other's wires still leave from there, the way that line goes.
        let from = survey
            .power
            .iter()
            .find(|p| p.yard.is_some() && p.next.is_some());
        let from = from.unwrap();
        assert!((Quat::from_rotation_y(from.stood.yaw) * Vec3::X).z > 0.7);
        assert_eq!(from.wires().len(), 7);
    }

    #[test]
    fn a_shared_pylon_stands_by_itself_until_the_other_line_is_built() {
        let mut second = eastward();
        second.nodes.iter_mut().for_each(|n| n.shared = true);
        let mut first = eastward();
        first.from = Some(1990);
        let source = flat_source_in(0., 0., 30., CalendarYear(1974));
        let runs = [first, second];
        let then = laid(&source, 0, &runs).power;
        assert!(!then.is_empty() && then.iter().all(|p| !p.shared));
        let now = laid(&flat_source_at(0., 0., 30.), 0, &runs).power;
        assert_eq!(now.len(), 2 * then.len());
        assert_eq!(now.iter().filter(|p| !p.shared).count(), then.len());
    }

    #[test]
    fn obstacles_match_pylon_shared_and_yard_gantries() {
        let source = flat_source_at(0., 0., 30.);
        let mut run = line(&[[700., 300.], [400., 300.], [100., 300.]]);
        run.nodes[2].yard = true;
        let mut other = line(&[[106., 310.], [400., 700.]]);
        other.nodes[0].yard = true;
        let survey = laid(&source, 0, &[run, other]);
        let regular = survey
            .power
            .iter()
            .find(|p| p.yard.is_none() && !p.shared)
            .unwrap();
        let obs = regular.obstacles();
        assert_eq!(obs.len(), solid(regular.line.pylon).len());
        for o in obs {
            assert!(matches!(o, Obstacle::OrientedBox { yaw, .. } if yaw == regular.stood.yaw));
        }
        let yard_with_tx = survey
            .power
            .iter()
            .find(|p| matches!(p.yard, Some(Yard { level: Some(_), .. })))
            .unwrap();
        assert_eq!(yard_with_tx.obstacles().len(), 5);
        for o in yard_with_tx.obstacles() {
            assert!(
                matches!(o, Obstacle::OrientedBox { yaw, .. } if yaw == yard_with_tx.yard.unwrap().yaw)
            );
        }
        let mut yard_no_tx = *yard_with_tx;
        yard_no_tx.yard = Some(Yard {
            yaw: 0.4,
            level: None,
        });
        assert_eq!(yard_no_tx.obstacles().len(), 4);

        let mut second = eastward();
        second.nodes.iter_mut().for_each(|n| n.shared = true);
        let shared_survey = laid(&source, 0, &[eastward(), second]);
        let shared = shared_survey.power.iter().find(|p| p.shared).unwrap();
        assert!(shared.obstacles().is_empty());
    }
}
