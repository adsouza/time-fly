//! What a mapped pier or waterside building needs to stand in the drawn water. The drawn shore can
//! run a hundred metres or more inland of the mapped one (the terrain's texels are coarse, and a
//! shore filled later is drawn as water before its date), so a pier's root would hang off the land
//! and a hall on a quay would stand in the river. A pier runs on to the drawn shore
//! ([`landing`]), and a building over the water gets a quay under it ([`apron`]).
use std::f64::consts::TAU;

use crate::prelude::*;
use crate::reach::SHORE_HEIGHT_M;

/// A deck's height over the water (m): clear of `water.wesl`'s depth bias in aerial views, and
/// level with the present day's mapped decks.
pub const DECK_M: f32 = SHORE_HEIGHT_M + 0.25;

/// How far a pier runs on past its mapped root to reach the drawn shore (m).
const LANDING_REACH_M: f64 = 150.;

/// How far a landing runs onto the dry ground (m).
const LANDING_OVERLAP_M: f64 = 6.;

/// The march to the shore, and the samples along a pier's edge, are this far apart (m).
const STEP_M: f64 = 4.;

/// A pier longer than this many times its width lands at an end, not along a side.
const FINGER_ASPECT: f64 = 1.5;

/// Half the width of a gangway from a deck's long side to the shore (m), at most.
const GANGWAY_HALF_M: f64 = 4.;

/// How far a marina's gangway runs at most to the drawn shore, and onto the dry ground, and the
/// steps of the search (m).
const GANGWAY_REACH_M: f64 = 400.;
const GANGWAY_OVERLAP_M: f64 = 12.;
const GANGWAY_STEP_M: f64 = 8.;

/// The directions tried from each corner of a marina's docks.
const GANGWAY_WAYS: usize = 16;

/// The share of a pier's half length over which its end's width is read.
const ROOT_SHARE: f64 = 0.2;

/// The open deck round a building on a quay (m).
const APRON_M: f64 = 4.;

/// A building filling less of its rectangle than this has no deck round it: a T-shaped pier
/// terminal's slips would be decked over. Its own walls stand in the water.
const APRON_FILL: f64 = 0.6;

/// A finger pier lands along a side only where that is this many times nearer than its ends.
const SIDE_NEARER: f64 = 2.;

/// A rectangle round an outline: its centre, long axis (unit), and half extents along and across.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    centre: DVec2,
    along: DVec2,
    half: DVec2,
}

impl Bounds {
    /// The smallest rectangle with a side along one of `ring`'s edges.
    fn of(ring: &[DVec2]) -> Option<Self> {
        let edges = ring.iter().zip(ring.iter().cycle().skip(1));
        edges
            .filter_map(|(&a, &b)| (b - a).try_normalize())
            .map(|along| {
                let across = along.perp();
                let (lo, hi) =
                    ring.iter()
                        .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| {
                            let q = DVec2::new(p.dot(along), p.dot(across));
                            (lo.min(q), hi.max(q))
                        });
                let (mid, half) = ((lo + hi) * 0.5, (hi - lo) * 0.5);
                let centre = along * mid.x + across * mid.y;
                if half.x >= half.y {
                    Self {
                        centre,
                        along,
                        half,
                    }
                } else {
                    Self {
                        centre,
                        along: across,
                        half: half.yx(),
                    }
                }
            })
            .min_by(|a, b| {
                a.half
                    .element_product()
                    .total_cmp(&b.half.element_product())
            })
    }

    fn corners(&self) -> [DVec2; 4] {
        let (u, v) = (self.along * self.half.x, self.along.perp() * self.half.y);
        let c = self.centre;
        [c - u - v, c + u - v, c + u + v, c - u + v]
    }
}

/// A side of a pier a landing can leave from: the way out, the middle of the outline's edge
/// there, and half its width.
#[derive(Clone, Copy)]
struct Root {
    out: DVec2,
    at: DVec2,
    half: f64,
}

impl Root {
    /// The end of the outline sampled as `edge` that lies `reach` from `centre` toward `out`.
    fn of(edge: &[DVec2], centre: DVec2, out: DVec2, reach: f64) -> Self {
        let band = reach - (reach * ROOT_SHARE).max(STEP_M);
        let (lo, hi) = edge
            .iter()
            .map(|&p| p - centre)
            .filter(|p| p.dot(out) >= band)
            .map(|p| p.dot(out.perp()))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            });
        Self {
            out,
            at: centre + out * reach + out.perp() * (lo + hi) * 0.5,
            half: (hi - lo) * 0.5,
        }
    }

    /// How far off the dry ground lies ahead (m), within reach.
    fn gap(&self, wet: impl Fn(DVec2) -> bool) -> Option<f64> {
        (1..=(LANDING_REACH_M / STEP_M) as usize)
            .map(|i| i as f64 * STEP_M)
            .find(|&t| !wet(self.at + self.out * t))
    }
}

/// The deck that joins the pier outlined by `ring` to the drawn shore, where the whole outline
/// stands in the water and dry land lies ahead of it within reach. A finger pier runs on at its
/// full width from the end nearer the shore; one that lies along the shore gets a gangway from its
/// side, and one as wide as it is long takes the nearest side.
pub fn landing(ring: &[DVec2], wet: impl Fn(DVec2) -> bool) -> Option<[DVec2; 4]> {
    let edges = ring.iter().zip(ring.iter().cycle().skip(1));
    let edge: Vec<DVec2> = edges
        .flat_map(|(&a, &b)| {
            let steps = (a.distance(b) / STEP_M).ceil().max(1.) as usize;
            (0..steps).map(move |i| a.lerp(b, i as f64 / steps as f64))
        })
        .collect();
    if edge.iter().any(|&p| !wet(p)) {
        return None;
    }
    let Bounds {
        centre,
        along,
        half,
    } = Bounds::of(ring)?;
    let nearest = |out: DVec2, reach: f64| {
        [out, -out]
            .into_iter()
            .map(|out| Root::of(&edge, centre, out, reach))
            .filter_map(|root| Some((root.gap(&wet)?, root)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    };
    let bias = if half.x < half.y * FINGER_ASPECT {
        1.
    } else {
        SIDE_NEARER
    };
    let (ends, sides) = (nearest(along, half.x), nearest(along.perp(), half.y));
    let (gap, root) = match (ends, sides) {
        (Some(end), Some(side)) if side.0 * bias < end.0 => gangway(side),
        (Some(end), _) => end,
        (None, side) => gangway(side?),
    };
    // Start inside the outline: a skewed end leaves its rectangle's corner open.
    let from = root.at - root.out * root.half.min(half.y);
    let to = root.at + root.out * (gap + LANDING_OVERLAP_M);
    let side = root.out.perp() * root.half;
    Some([from - side, to - side, to + side, from + side])
}

/// The gangway to the nearest drawn shore from the outermost `corners` of a marina's joined docks,
/// where they all stand in the water and dry land lies within reach.
pub fn gangway_ashore(corners: &[DVec2], wet: impl Fn(DVec2) -> bool) -> Option<[DVec2; 4]> {
    if corners.iter().any(|&p| !wet(p)) {
        return None;
    }
    let middle = corners.iter().sum::<DVec2>() / corners.len() as f64;
    let ways: Vec<(DVec2, DVec2)> = corners
        .iter()
        .flat_map(|&from| {
            (0..GANGWAY_WAYS)
                .map(|k| DVec2::from_angle(k as f64 * TAU / GANGWAY_WAYS as f64))
                .filter(move |out| out.dot(from - middle) > 0.)
                .map(move |out| (from, out))
        })
        .collect();
    let ashore = |&&(from, out): &&(DVec2, DVec2), t: f64| {
        !wet(from + out * t) && !wet(from + out * (t + GANGWAY_OVERLAP_M))
    };
    (1..=(GANGWAY_REACH_M / GANGWAY_STEP_M) as usize)
        .map(|i| i as f64 * GANGWAY_STEP_M)
        .find_map(|t| ways.iter().find(|way| ashore(way, t)).map(|way| (*way, t)))
        .map(|((from, out), t)| {
            let (root, end) = (from - out, from + out * (t + GANGWAY_OVERLAP_M));
            let side = out.perp() * GANGWAY_HALF_M * 0.5;
            [root - side, end - side, end + side, root + side]
        })
}

fn gangway((gap, root): (f64, Root)) -> (f64, Root) {
    let half = root.half.min(GANGWAY_HALF_M);
    (gap, Root { half, ..root })
}

/// The quay a building outlined by `ring` stands on: its rectangle with an open deck round it,
/// where it fills the rectangle.
pub fn apron(ring: &[DVec2]) -> Option<[DVec2; 4]> {
    let mut bounds = Bounds::of(ring)?;
    let edges = ring.iter().zip(ring.iter().cycle().skip(1));
    let area = edges.map(|(a, b)| a.perp_dot(*b)).sum::<f64>().abs() * 0.5;
    if area < APRON_FILL * 4. * bounds.half.element_product() {
        return None;
    }
    bounds.half += APRON_M;
    Some(bounds.corners())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `length` by `width` pier out along -x from `root` metres off a shore at x = 0.
    fn finger(root: f64, length: f64, width: f64) -> [DVec2; 4] {
        let (x0, x1) = (-root - length, -root);
        [
            DVec2::new(x0, 0.),
            DVec2::new(x1, 0.),
            DVec2::new(x1, width),
            DVec2::new(x0, width),
        ]
    }

    fn sea(p: DVec2) -> bool {
        p.x < 0.
    }

    #[test]
    fn a_pier_off_the_shore_runs_on_to_it_at_its_full_width() {
        let deck = landing(&finger(40., 130., 20.), sea).expect("a landing");
        let (lo, hi) = deck
            .iter()
            .fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), &p| {
                (lo.min(p), hi.max(p))
            });
        assert!(lo.x < -40. && hi.x > 0. && hi.x < 12., "{lo} {hi}");
        assert!((hi.y - 20.).abs() < 1e-6 && lo.y.abs() < 1e-6, "{lo} {hi}");
    }

    #[test]
    fn a_pier_on_the_shore_or_far_out_is_left_as_mapped() {
        assert!(landing(&finger(-5., 130., 20.), sea).is_none());
        assert!(landing(&finger(400., 130., 20.), sea).is_none());
    }

    #[test]
    fn an_l_shaped_wharf_runs_on_at_its_stems_width() {
        // A stem 12 m wide, with a 40 m head at the seaward end.
        let wharf = [
            [-120., 0.],
            [-40., 0.],
            [-40., 12.],
            [-105., 12.],
            [-105., 40.],
            [-120., 40.],
        ]
        .map(DVec2::from);
        let deck = landing(&wharf, sea).expect("a landing");
        assert!(deck.iter().all(|p| (-1e-6..12.0 + 1e-6).contains(&p.y)));
    }

    #[test]
    fn a_quay_along_the_shore_gets_a_gangway() {
        // 20 m along x, 130 m along the shore.
        let deck = landing(&finger(30., 20., 130.), sea).expect("a gangway");
        let width = deck.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max)
            - deck.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        assert!((width - 2. * GANGWAY_HALF_M).abs() < 1e-6, "{width}");
        assert!(deck.iter().any(|&p| !sea(p)));
    }

    #[test]
    fn a_marinas_gangway_takes_the_nearest_shore() {
        // Docks 90 m by 70 m, `gap` from the shore.
        let docks = |gap: f64| finger(gap, 90., 70.);
        let deck = gangway_ashore(&docks(100.), sea).expect("a gangway");
        let (lo, hi) = (deck[0].min(deck[2]), deck[0].max(deck[2]));
        assert!(lo.x < -100. && hi.x > 0. && hi.x < 25., "{deck:?}");
        assert!(hi.y - lo.y < 5., "it runs straight ashore: {deck:?}");
        assert!(
            gangway_ashore(&docks(-20.), sea).is_none(),
            "ashore already"
        );
        assert!(gangway_ashore(&docks(900.), sea).is_none(), "too far out");
    }

    #[test]
    fn a_pier_terminals_slips_stay_open() {
        // A T: a 200 m by 30 m pier with a 40 m by 120 m head.
        let terminal = [
            [0., 0.],
            [40., 0.],
            [40., 45.],
            [240., 45.],
            [240., 75.],
            [40., 75.],
            [40., 120.],
            [0., 120.],
        ]
        .map(DVec2::from);
        assert!(apron(&terminal).is_none());
    }

    #[test]
    fn an_apron_clears_a_turned_building_on_every_side() {
        let turn = DVec2::from_angle(0.4);
        let ring = finger(0., 60., 14.).map(|p| turn.rotate(p));
        let quay = apron(&ring).unwrap().map(|p| turn.rotate(p - ring[0]));
        let inner = ring.map(|p| turn.rotate(p - ring[0]));
        let area = |q: [DVec2; 4]| (q[1] - q[0]).length() * (q[2] - q[1]).length();
        assert!((area(quay) - 68. * 22.).abs() < 1e-6, "{}", area(quay));
        assert!((area(inner) - 60. * 14.).abs() < 1e-6);
    }
}
