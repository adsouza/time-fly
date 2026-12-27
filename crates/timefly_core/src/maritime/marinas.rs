//! Marinas: which mapped docks are a marina's, and how small boats lie along them (Tony,
//! 2026-12-27: "there should be many small yachts & sailboats in the marina").
//!
//! - **Where.** The docks are the present-day pier survey's outlines. A marina is one of
//!   OpenStreetMap's `leisure=marina` areas (`data/industry/modern/marinas.json`,
//!   `tools/bakers/bake_marinas.py`), or a dock with a comb of at least [`COMB_FINGERS`] finger
//!   piers, which nothing but small boats needs.
//! - **Berths.** A finger pier has a boat along each side, no longer than the finger and never
//!   more than half the slip across; a slip too narrow for two has one down its middle. The other
//!   sides of a marina's docks have boats lying stern to them where the water ahead is wide, and
//!   alongside where it is not.
//! - **Tiles.** Each settlement tile lays out the docks near it by itself, so whether a boat is
//!   kept depends only on what lies round it ([`settle`]) and never on the order of work: both
//!   tiles at a seam agree.
//!
//! The boats lie still. Lengths, the mix of craft and the share of empty berths are Claude's
//! choices; no survey gives them.

use std::collections::HashMap;
use std::sync::LazyLock;

use bevy_math::DVec2;

use crate::lookup::examined;
use crate::settlement::layout::OrientedRect;

/// A dock with at least this many finger piers is a marina's, whatever the map says of it.
pub const COMB_FINGERS: usize = 4;
/// The share of berths left empty: boats are out sailing.
pub const EMPTY_SHARE: f32 = 0.12;

/// The widest end (m) of a finger pier, and its shortest and longest side.
const TIP_M: f64 = 6.5;
const FINGER_M: std::ops::RangeInclusive<f64> = 5.0..=26.0;
/// The longest (m) the other side of a finger pier: past its root it runs on along the walkway's
/// end. Beyond this the short end is the walkway's own.
const FLUSH_M: f64 = 36.0;
/// The shortest boat worth drawing (m).
const LEAST_M: f64 = 5.0;
/// The gap (m) between a boat's side and the dock it lies along, and between neighbours.
const FENDER_M: f64 = 0.35;
const APART_M: f64 = 0.9;
/// How far (m) the clear water off a dock is measured.
const LOOK_M: f64 = 36.0;
/// Clear water (m) off a dock from which boats lie stern to it.
const STERN_TO_M: f64 = 13.0;
/// A dock's side is filled in stretches of about this length (m), each with boats of one size.
const BAY_M: f64 = 12.0;
/// A turn whose cosine is above this is no corner: the outline runs on.
const STRAIGHT_COS: f64 = 0.99;
const CELL_M: f64 = 16.0;

/// A small craft's kind.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Craft {
    /// A sailing yacht with its sails stowed.
    Sloop,
    /// A motor yacht with a cabin.
    Cruiser,
    /// An open motor boat.
    Runabout,
}

impl Craft {
    /// Its length over its beam.
    pub fn fineness(self) -> f64 {
        match self {
            Self::Sloop => 3.2,
            Self::Cruiser => 2.9,
            Self::Runabout => 2.6,
        }
    }

    fn pick(length_m: f64, roll: f32) -> Self {
        let (sail, motor) = if length_m < 6.5 {
            (0.25, 0.35)
        } else {
            (0.58, 0.96)
        };
        match roll {
            r if r < sail => Self::Sloop,
            r if r < motor => Self::Cruiser,
            _ => Self::Runabout,
        }
    }
}

/// A boat at its berth.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Berth {
    pub at: DVec2,
    /// The bow's bearing, as [`OrientedRect::yaw`]: along the rectangle's own first axis.
    pub yaw: f64,
    pub length_m: f64,
    pub beam_m: f64,
    pub craft: Craft,
    /// What its colours and fittings vary by.
    pub seed: u32,
    /// Whether the dock is a marina's by its comb of fingers alone.
    pub comb: bool,
    /// Which of two boats in each other's way stays: the lower.
    rank: (bool, u64, u32, u32),
}

impl Berth {
    /// The boat's outline from above, `margin` metres clear of it all round.
    pub fn rect(&self, margin: f64) -> OrientedRect {
        OrientedRect {
            centre: self.at.to_array(),
            half: [self.length_m / 2.0 + margin, self.beam_m / 2.0 + margin],
            yaw: self.yaw,
        }
    }

    /// Whether the berth stands empty.
    pub fn empty(&self) -> bool {
        unit(self.seed, 9) < EMPTY_SHARE
    }
}

/// A repeatable number in `0..1` for `seed`'s use `k`.
pub fn unit(seed: u32, k: u32) -> f32 {
    let h = super::sea_ice::hash(seed ^ super::sea_ice::hash(k.wrapping_add(0x9E37_79B9)));
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// One straight side of a dock.
#[derive(Copy, Clone, Debug)]
struct Side {
    a: DVec2,
    b: DVec2,
    /// The unit direction off the dock, over the water.
    out: DVec2,
    dock: u64,
    index: u32,
    berths: Along,
    comb: bool,
}

/// What lies along a dock's side.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Along {
    /// One boat beside a finger pier of this length, whose tip is the side's end (`true`) or its
    /// start.
    Finger { length_m: f64, tip_at_end: bool },
    /// Boats all along it.
    Open,
    /// Nothing: a finger's tip, the head of a slip or a side too short.
    Bare,
}

/// The docks near a tile, ready to be asked for berths.
#[derive(Clone, Debug, Default)]
pub struct Basin {
    sides: Vec<Side>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl Basin {
    /// Adds a dock: its outline and then its holes, in region-local metres. `id` is the same
    /// whichever tile asks.
    pub fn add(&mut self, id: u64, rings: &[Vec<DVec2>]) {
        let first = self.sides.len();
        let mut fingers = 0;
        for (r, ring) in rings.iter().enumerate() {
            fingers += self.add_ring(id, ring, r > 0);
        }
        for (i, side) in self.sides[first..].iter_mut().enumerate() {
            side.index = i as u32;
            side.comb = fingers >= COMB_FINGERS;
        }
        for i in first..self.sides.len() {
            let Side { a, b, .. } = self.sides[i];
            for cell in cells(a.min(b), a.max(b)) {
                self.cells.entry(cell).or_default().push(i as u32);
            }
        }
    }

    /// Adds a ring's sides and counts its finger piers.
    fn add_ring(&mut self, dock: u64, ring: &[DVec2], hole: bool) -> usize {
        let ring = corners(ring);
        let n = ring.len();
        if n < 3 {
            return 0;
        }
        let area: f64 = (0..n).map(|i| ring[i].perp_dot(ring[(i + 1) % n])).sum();
        let turn = if (area > 0.0) != hole { 1.0 } else { -1.0 };
        let edge = |i: usize| ring[(i + 1) % n] - ring[i % n];
        let first = self.sides.len();
        for i in 0..n {
            let d = edge(i).normalize_or_zero();
            self.sides.push(Side {
                a: ring[i],
                b: ring[(i + 1) % n],
                out: DVec2::new(d.y, -d.x) * turn,
                dock,
                index: 0,
                berths: Along::Open,
                comb: false,
            });
        }
        let mut fingers = 0;
        for tip in 0..n {
            let (before, after) = ((tip + n - 1) % n, (tip + 1) % n);
            let (a, b) = (edge(before), edge(after));
            let length_m = a.length().min(b.length());
            // Sides that come back on each other round a short end, which points out from the
            // dock and not into it.
            let doubles_back = a.normalize_or_zero().dot(b.normalize_or_zero()) < -0.9;
            let juts = self.sides[first + tip].out.dot(a) > 0.0;
            if edge(tip).length() > TIP_M
                || !FINGER_M.contains(&length_m)
                || a.length().max(b.length()) > FLUSH_M
                || !doubles_back
                || !juts
            {
                continue;
            }
            fingers += 1;
            self.sides[first + tip].berths = Along::Bare;
            for (side, tip_at_end) in [(before, true), (after, false)] {
                self.sides[first + side].berths = Along::Finger {
                    length_m,
                    tip_at_end,
                };
            }
        }
        // Between two fingers a dock's side is the head of a slip.
        let finger = |s: &Side| matches!(s.berths, Along::Finger { .. });
        for i in 0..n {
            let (before, after) = ((i + n - 1) % n, (i + 1) % n);
            let slip = finger(&self.sides[first + before]) && finger(&self.sides[first + after]);
            let length = edge(i).length();
            let side = &mut self.sides[first + i];
            if side.berths == Along::Open && (length < 8.0 || slip && length < 25.0) {
                side.berths = Along::Bare;
            }
        }
        fingers
    }

    /// How many sides there are to ask [`Self::berths`] for.
    pub fn sides(&self) -> usize {
        self.sides.len()
    }

    /// The boats that would lie along side `i`, before any is held against the water or the
    /// boats round it.
    pub fn berths(&self, i: usize) -> Vec<Berth> {
        let side = &self.sides[i];
        match side.berths {
            Along::Finger {
                length_m,
                tip_at_end,
            } => self
                .finger_berth(side, length_m, tip_at_end)
                .into_iter()
                .collect(),
            Along::Open => self.open_berths(side),
            Along::Bare => Vec::new(),
        }
    }

    /// The boat beside a finger pier.
    fn finger_berth(&self, side: &Side, finger_m: f64, tip_at_end: bool) -> Option<Berth> {
        let (tip, root) = if tip_at_end {
            (side.b, side.a)
        } else {
            (side.a, side.b)
        };
        let to_tip = (tip - root).normalize();
        let head = tip - to_tip * finger_m;
        let seed = side.seed(0);
        let wide = self.clear(head, to_tip, side.out, [0.6, finger_m - 0.2], LOOK_M);
        let mut length = (finger_m * f64::from(0.8 + 0.22 * unit(seed, 0))).max(LEAST_M);
        let craft = Craft::pick(length, unit(seed, 1));
        // The water ends at another boat's fingers as often as at a wall: leave half to it.
        let half = wide / 2.0 - FENDER_M;
        let shared = (half - FENDER_M) * craft.fineness();
        let off = if shared >= LEAST_M.max(0.6 * length) {
            length = length.min(shared);
            FENDER_M + length / craft.fineness() / 2.0
        } else {
            // One boat for both sides' fingers, down the middle.
            length = length.min((wide - 2.0 * FENDER_M) * craft.fineness());
            wide / 2.0
        };
        if length < LEAST_M {
            return None;
        }
        let bow = if unit(seed, 2) < 0.6 { to_tip } else { -to_tip };
        let along = 0.8 + length / 2.0;
        Some(side.berth(
            head + to_tip * along + side.out * off,
            bow,
            length,
            craft,
            (true, seed, 0),
        ))
    }

    /// Boats along an open side, a bay at a time.
    fn open_berths(&self, side: &Side) -> Vec<Berth> {
        let along = side.b - side.a;
        let (total, dir) = (along.length(), along.normalize_or_zero());
        let bays = (total / BAY_M).round().max(1.0) as u32;
        let bay_m = total / f64::from(bays);
        let mut out = Vec::new();
        for bay in 0..bays {
            let from = side.a + dir * (f64::from(bay) * bay_m);
            let seed = side.seed(bay + 1);
            let wide = self.clear(from, dir, side.out, [0.3, bay_m - 0.3], LOOK_M);
            if wide >= STERN_TO_M {
                let usual = wide * f64::from(0.29 + 0.12 * unit(seed, 0));
                let usual = usual.clamp(6.0, 13.5);
                let pitch = usual / Craft::Cruiser.fineness() + APART_M;
                let count = (bay_m / pitch).floor().max(1.0) as u32;
                for k in 0..count {
                    let slot = bay * 64 + k;
                    let seed = side.seed(1000 + slot);
                    let craft = Craft::pick(usual, unit(seed, 1));
                    let length = usual * f64::from(0.84 + 0.16 * unit(seed, 2));
                    let u = bay_m * (f64::from(k) + 0.5) / f64::from(count);
                    let at = from + dir * u + side.out * (0.8 + length / 2.0);
                    out.push(side.berth(at, side.out, length, craft, (false, seed, slot)));
                }
            } else {
                let craft = Craft::pick(9.0, unit(seed, 1));
                let beam = (wide / 2.0 - 2.0 * FENDER_M).min(3.4);
                let length = (beam * craft.fineness()).min(bay_m - APART_M);
                if length < LEAST_M {
                    continue;
                }
                let bow = if unit(seed, 2) < 0.5 { dir } else { -dir };
                let off = FENDER_M + length / craft.fineness() / 2.0;
                let at = from + dir * (bay_m / 2.0) + side.out * off;
                out.push(side.berth(at, bow, length, craft, (false, seed, bay * 64)));
            }
        }
        out
    }

    /// How far (m, at most `most`) the water runs from `at` along `out` before a dock, over the
    /// stretch `[from, to]` metres along `dir`.
    fn clear(&self, at: DVec2, dir: DVec2, out: DVec2, [from, to]: [f64; 2], most: f64) -> f64 {
        let box_of = [from, to].map(|u| at + dir * u);
        let far = box_of.map(|p| p + out * most);
        let lo = box_of[0].min(box_of[1]).min(far[0]).min(far[1]);
        let hi = box_of[0].max(box_of[1]).max(far[0]).max(far[1]);
        let mut near: Vec<u32> = cells(lo, hi)
            .filter_map(|c| self.cells.get(&c))
            .flatten()
            .copied()
            .collect();
        near.sort_unstable();
        near.dedup();
        let mut clear = most;
        for i in examined("dock sides", near) {
            let s = &self.sides[i as usize];
            let local = |p: DVec2| DVec2::new((p - at).dot(dir), (p - at).dot(out));
            let (mut p, mut q) = (local(s.a), local(s.b));
            if p.x > q.x {
                std::mem::swap(&mut p, &mut q);
            }
            if q.x <= from || p.x >= to {
                continue;
            }
            let v = |u: f64| match q.x - p.x {
                run if run < 1e-9 => p.y.min(q.y),
                run => p.y + (q.y - p.y) * (u - p.x) / run,
            };
            let (v0, v1) = (v(p.x.max(from)), v(q.x.min(to)));
            // Its own dock's side, or something behind it.
            if v0.max(v1) > 0.05 {
                clear = clear.min(v0.min(v1).max(0.0));
            }
        }
        clear
    }
}

impl Side {
    fn seed(&self, slot: u32) -> u32 {
        use super::sea_ice::hash;
        let dock = hash(self.dock as u32) ^ hash((self.dock >> 32) as u32).rotate_left(7);
        hash(dock ^ hash(self.index.wrapping_mul(8191).wrapping_add(slot)))
    }

    fn berth(
        &self,
        at: DVec2,
        bow: DVec2,
        length_m: f64,
        craft: Craft,
        (finger, seed, slot): (bool, u32, u32),
    ) -> Berth {
        Berth {
            at,
            yaw: (-bow.y).atan2(bow.x),
            length_m,
            beam_m: length_m / craft.fineness(),
            craft,
            seed,
            comb: finger && self.comb,
            rank: (!finger, self.dock, self.index, slot),
        }
    }
}

/// The 16 m squares a box touches.
fn cells(lo: DVec2, hi: DVec2) -> impl Iterator<Item = (i32, i32)> {
    let (lo, hi) = (
        (lo / CELL_M).floor().as_ivec2(),
        (hi / CELL_M).floor().as_ivec2(),
    );
    (lo.x..=hi.x).flat_map(move |x| (lo.y..=hi.y).map(move |z| (x, z)))
}

/// A ring's corners: repeated points and those on a straight run left out.
fn corners(ring: &[DVec2]) -> Vec<DVec2> {
    let mut points: Vec<DVec2> = Vec::with_capacity(ring.len());
    for &p in ring {
        if points.last().is_none_or(|q| q.distance(p) > 0.05) {
            points.push(p);
        }
    }
    while points.len() > 1 && points[0].distance(points[points.len() - 1]) <= 0.05 {
        points.pop();
    }
    let n = points.len();
    (0..n)
        .filter(|&i| {
            let (a, p, b) = (points[(i + n - 1) % n], points[i], points[(i + 1) % n]);
            (p - a).normalize_or_zero().dot((b - p).normalize_or_zero()) < STRAIGHT_COS
        })
        .map(|i| points[i])
        .collect()
}

/// The berths that keep their boats: of two in each other's way the one of lower rank, whatever
/// else befalls it, so that a tile seeing only part of a marina comes to the same answer.
pub fn settle(berths: &[Berth]) -> Vec<Berth> {
    let mut squares: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    for (i, b) in berths.iter().enumerate() {
        let cell = (b.at / CELL_M).floor().as_ivec2();
        squares.entry((cell.x, cell.y)).or_default().push(i as u32);
    }
    // No boat is longer than a finger and a bit, so two that touch lie within two squares.
    let reach = DVec2::splat(FINGER_M.end() * 1.1);
    berths
        .iter()
        .filter(|b| {
            let mine = b.rect(APART_M / 4.0);
            let near = cells(b.at - reach, b.at + reach)
                .filter_map(|c| squares.get(&c))
                .flatten();
            !examined("berths", near).any(|&i| {
                let other = &berths[i as usize];
                other.rank < b.rank && rects_touch(&mine, &other.rect(0.0))
            })
        })
        .copied()
        .collect()
}

/// Whether two turned rectangles share ground.
fn rects_touch(a: &OrientedRect, b: &OrientedRect) -> bool {
    let apart = |a: &OrientedRect, b: &OrientedRect| {
        let c = b.corners().map(|[x, z]| a.to_local(x, z));
        (0..2).any(|k| c.iter().all(|p| p[k] > a.half[k]) || c.iter().all(|p| p[k] < -a.half[k]))
    };
    !apart(a, b) && !apart(b, a)
}

/// The mapped marinas' outlines, each `(longitude, latitude)` in degrees.
#[derive(serde::Deserialize)]
#[serde(from = "Vec<Vec<i32>>")]
struct Outlines(Vec<([f64; 4], Vec<[f64; 2]>)>);

impl From<Vec<Vec<i32>>> for Outlines {
    fn from(rows: Vec<Vec<i32>>) -> Self {
        let ring = |row: Vec<i32>| -> Vec<[f64; 2]> {
            row.as_chunks::<2>()
                .0
                .iter()
                .map(|&[x, y]| [f64::from(x) * 1e-5, f64::from(y) * 1e-5])
                .collect()
        };
        let bounds = |ring: &[[f64; 2]]| {
            let start = [f64::INFINITY, f64::INFINITY, -f64::INFINITY, -f64::INFINITY];
            ring.iter().fold(start, |[w, s, e, n], &[x, y]| {
                [w.min(x), s.min(y), e.max(x), n.max(y)]
            })
        };
        Self(
            rows.into_iter()
                .map(ring)
                .map(|r| (bounds(&r), r))
                .collect(),
        )
    }
}

/// The outlines of the mapped marinas within `dy` degrees of latitude of a place (as wide east
/// and west): rings of `[longitude, latitude]`.
pub fn outlines_near(lat: f64, lon: f64, dy: f64) -> impl Iterator<Item = &'static [[f64; 2]]> {
    static MARINAS: LazyLock<Outlines> = LazyLock::new(|| {
        serde_json::from_str(crate::packed::packed_text!("industry/modern/marinas.json"))
            .expect("marina outlines")
    });
    let dx = dy / lat.to_radians().cos().max(0.05);
    MARINAS
        .0
        .iter()
        .filter(move |([w, s, e, n], _)| {
            lon + dx >= *w && lon - dx <= *e && lat + dy >= *s && lat - dy <= *n
        })
        .map(|(_, ring)| ring.as_slice())
}

/// Whether `p` lies inside `ring`.
pub fn inside(ring: &[DVec2], p: DVec2) -> bool {
    let mut inside = false;
    let mut b = match ring.last() {
        Some(&b) => b,
        None => return false,
    };
    for &a in ring {
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        b = a;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A walkway along x with `fingers` fingers of `length` m to the north, `pitch` m apart.
    fn comb(fingers: usize, length: f64, pitch: f64) -> Vec<Vec<DVec2>> {
        let end = fingers as f64 * pitch;
        let mut ring = vec![DVec2::ZERO, DVec2::new(end, 0.0), DVec2::new(end, 3.0)];
        for k in (0..fingers).rev() {
            let x = k as f64 * pitch + pitch / 2.0;
            ring.extend([
                DVec2::new(x + 1.0, 3.0),
                DVec2::new(x + 1.0, 3.0 + length),
                DVec2::new(x - 1.0, 3.0 + length),
                DVec2::new(x - 1.0, 3.0),
            ]);
        }
        ring.push(DVec2::new(0.0, 3.0));
        vec![ring]
    }

    fn all(basin: &Basin) -> Vec<Berth> {
        let berths: Vec<_> = (0..basin.sides()).flat_map(|i| basin.berths(i)).collect();
        settle(&berths)
    }

    fn on_dock(ring: &[DVec2], b: &Berth) -> bool {
        let rect = b.rect(0.0);
        let hits = |[x, z]: [f64; 2]| inside(ring, DVec2::new(x, z));
        rect.corners().into_iter().any(hits) || ring.iter().any(|p| rect.contains(p.x, p.y, 0.0))
    }

    #[test]
    fn every_finger_has_a_boat_on_each_side() {
        let dock = comb(6, 11.0, 13.0);
        let mut basin = Basin::default();
        basin.add(7, &dock);
        let boats = all(&basin);
        let fingers: Vec<_> = boats.iter().filter(|b| b.comb).collect();
        assert_eq!(fingers.len(), 12, "{boats:#?}");
        for b in &fingers {
            assert!(b.at.y > 3.0 && b.at.y < 16.0, "in the slips: {b:?}");
            assert!((7.0..=12.0).contains(&b.length_m), "{b:?}");
            assert!(b.yaw.cos().abs() < 1e-6, "along its finger: {b:?}");
        }
        for b in &boats {
            assert!(!on_dock(&dock[0], b), "{b:?}");
        }
    }

    #[test]
    fn a_ring_wound_the_other_way_has_the_same_berths() {
        let dock = comb(5, 11.0, 13.0);
        let mut turned = dock.clone();
        turned[0].reverse();
        let count = |d: &[Vec<DVec2>]| {
            let mut basin = Basin::default();
            basin.add(7, d);
            all(&basin).iter().filter(|b| b.comb).count()
        };
        assert_eq!(count(&dock), 10);
        assert_eq!(count(&turned), 10);
    }

    #[test]
    fn a_narrow_slip_has_one_boat_down_its_middle() {
        // 6 m from finger to finger leaves 4 m of water: no room for two abreast.
        let dock = comb(6, 11.0, 6.0);
        let mut basin = Basin::default();
        basin.add(7, &dock);
        let boats: Vec<_> = all(&basin).into_iter().filter(|b| b.comb).collect();
        // Five slips between six fingers, and the open water beyond each end.
        assert_eq!(boats.len(), 7, "{boats:#?}");
        for b in &boats {
            assert!(!on_dock(&dock[0], b), "{b:?}");
        }
    }

    #[test]
    fn three_fingers_are_no_marina_of_their_own() {
        let mut basin = Basin::default();
        basin.add(7, &comb(3, 11.0, 13.0));
        assert!(all(&basin).iter().all(|b| !b.comb));
    }

    #[test]
    fn boats_lie_stern_to_a_plain_dock_and_alongside_in_a_narrow_cut() {
        let quay = |z: f64| {
            vec![vec![
                DVec2::new(0.0, z),
                DVec2::new(60.0, z),
                DVec2::new(60.0, z + 8.0),
                DVec2::new(0.0, z + 8.0),
            ]]
        };
        let mut basin = Basin::default();
        basin.add(1, &quay(0.0));
        basin.add(2, &quay(40.0));
        basin.add(3, &quay(56.0));
        let boats = all(&basin);
        let between = |lo: f64, hi: f64| {
            let of = |b: &&Berth| b.at.y > lo && b.at.y < hi;
            boats.iter().filter(of).collect::<Vec<_>>()
        };
        let wide = between(8.0, 40.0);
        assert!(wide.len() > 16, "{}", wide.len());
        assert!(wide.iter().all(|b| b.yaw.sin().abs() > 0.999));
        let narrow = between(48.0, 56.0);
        assert!(narrow.len() >= 8, "{}", narrow.len());
        assert!(narrow.iter().all(|b| b.yaw.sin().abs() < 1e-3));
        for (i, a) in boats.iter().enumerate() {
            for b in &boats[i + 1..] {
                assert!(!rects_touch(&a.rect(0.0), &b.rect(0.0)), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn a_basin_inside_a_ring_of_docks_has_boats() {
        let square = |lo: f64, hi: f64| {
            vec![
                DVec2::new(lo, lo),
                DVec2::new(hi, lo),
                DVec2::new(hi, hi),
                DVec2::new(lo, hi),
            ]
        };
        let mut basin = Basin::default();
        basin.add(1, &[square(0.0, 60.0), square(5.0, 55.0)]);
        let within = |b: &Berth| b.at.min_element() > 5.0 && b.at.max_element() < 55.0;
        assert!(all(&basin).iter().filter(|b| within(b)).count() > 20);
    }

    #[test]
    fn part_of_a_marina_gives_the_same_boats() {
        // A second dock far off changes nothing here.
        let dock = comb(6, 11.0, 13.0);
        let far = dock[0].iter().map(|p| *p + 500.0).collect();
        let (mut one, mut two) = (Basin::default(), Basin::default());
        one.add(7, &dock);
        two.add(9, &[far]);
        two.add(7, &dock);
        let near: Vec<_> = all(&two).into_iter().filter(|b| b.at.x < 250.0).collect();
        assert_eq!(all(&one), near);
    }

    #[test]
    fn san_francisco_and_no_open_ocean_have_marinas() {
        assert!(outlines_near(37.809, -122.42, 0.01).count() >= 4);
        assert_eq!(outlines_near(0.0, -140.0, 0.01).count(), 0);
        for ring in outlines_near(0.0, 0.0, 180.0) {
            assert!(ring.len() >= 3);
        }
    }

    #[test]
    fn most_berths_are_taken_and_every_craft_is_there() {
        let empty = (0..4000).filter(|&s| unit(s, 9) < EMPTY_SHARE).count();
        assert!((380..=580).contains(&empty), "{empty}");
        let kinds: Vec<_> = (0..200).map(|s| Craft::pick(10.0, unit(s, 1))).collect();
        for craft in [Craft::Sloop, Craft::Cruiser, Craft::Runabout] {
            assert!(kinds.contains(&craft), "{craft:?}");
        }
    }
}
