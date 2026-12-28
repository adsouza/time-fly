//! The region hop (M3 design §8): when the neighbouring region preloads, where it is centred, and
//! how the fly's pose carries into it (pure logic).
//!
//! Positions are the region frame's local metres: `+x` east, `−z` north, and on a [`Vec2`]
//! `(x, z)`. The inner field's edge is [`EDGE_M`] from the centre on either axis.

use bevy_math::{DVec2, DVec3, Vec2};

use super::altitudes::{
    NEIGHBOUR_ALONG_M, NEIGHBOUR_PAST_EDGE_M, PRELOAD_MIN_M, REMAKE_WITHIN_M, REUSE_MARGIN_M,
};
use crate::geo::RenderDir;
use crate::region::REGION_SIZE_M;
use crate::region::frame::RegionFrame;

/// Half the inner field: the edge a hop crosses, on either axis.
pub const EDGE_M: f32 = (REGION_SIZE_M / 2.0) as f32;

/// How far from the edge the neighbour starts generating: [`PRELOAD_MIN_M`], or farther when the
/// fly would cover more than that at `speed_mps` in the platform's `expected_gen_s`.
pub fn preload_distance_m(speed_mps: f32, expected_gen_s: f32) -> f32 {
    (PRELOAD_MIN_M as f32).max(speed_mps * expected_gen_s)
}

/// Whether the neighbour should be generating: on some axis the fly at `pos_m` is within
/// [`preload_distance_m`] of the edge (or past it) and moving out of it (`vel_mps`).
pub fn should_preload(pos_m: Vec2, vel_mps: Vec2, speed_mps: f32, expected_gen_s: f32) -> bool {
    let reach = preload_distance_m(speed_mps, expected_gen_s);
    (0..2).any(|a| {
        let (p, v) = (pos_m[a], vel_mps[a]);
        EDGE_M - p.abs() <= reach && p * v > 0.0
    })
}

/// Which edge the fly at `pos_m` reaches first flying along `heading`: the axis (0 for `x`, 1
/// for `z`), the side (±1) and how far along the heading it lies (0 once past it). With no
/// outward heading, the nearest edge.
pub fn exit_edge(pos_m: Vec2, heading: Vec2) -> (usize, f32, f32) {
    let mut best: Option<(usize, f32, f32)> = None;
    for a in 0..2 {
        let h = heading[a];
        if h == 0.0 {
            continue;
        }
        let side = h.signum();
        let t = ((side * EDGE_M - pos_m[a]) / h).max(0.0);
        if best.is_none_or(|(_, _, b)| t < b) {
            best = Some((a, side, t));
        }
    }
    best.unwrap_or_else(|| {
        let a = usize::from(pos_m.y.abs() > pos_m.x.abs());
        let side = if pos_m[a] < 0.0 { -1.0 } else { 1.0 };
        (a, side, 0.0)
    })
}

/// Where a flight leaves the inner field: the edge's axis (0 for `x`, 1 for `z`) and side (±1),
/// and the place on it (local metres).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Crossing {
    pub axis: usize,
    pub side: f32,
    pub at_m: DVec2,
}

impl Crossing {
    /// Where the fly at `pos_m` flying along `heading` leaves the field ([`exit_edge`]).
    pub fn ahead(pos_m: Vec2, heading: Vec2) -> Crossing {
        let heading = heading.normalize_or_zero();
        let (axis, side, t) = exit_edge(pos_m, heading);
        let at = pos_m.as_dvec2() + heading.as_dvec2() * f64::from(t);
        Crossing::level(axis, side, at)
    }

    /// Across the edge on `side` of `axis`, level with `pos_m`.
    pub fn level(axis: usize, side: f32, pos_m: DVec2) -> Crossing {
        let mut at_m = pos_m;
        at_m[axis] = f64::from(side) * f64::from(EDGE_M);
        Crossing { axis, side, at_m }
    }

    /// The nearest of the edge's fixed neighbours.
    fn slot(self) -> Slot {
        let step = (self.at_m[1 - self.axis] / NEIGHBOUR_ALONG_M).round();
        Slot {
            axis: self.axis,
            side: self.side,
            along_m: step.clamp(-1.0, 1.0) * NEIGHBOUR_ALONG_M,
        }
    }

    /// Whether the region centred on `centre` can stand in for the fixed neighbour: a hop here
    /// lands in it at least [`REUSE_MARGIN_M`] from its edges, with most of it still ahead.
    fn served_by(self, frame: &RegionFrame, centre: RenderDir) -> bool {
        let Some((x, z)) = frame.dir_to_local(centre) else {
            return false;
        };
        let c = DVec2::new(x, z);
        let out = f64::from(self.side) * c[self.axis];
        // The hop reads its edge from the centre: the axis it lies farthest along.
        if out < f64::from(EDGE_M) + REUSE_MARGIN_M || out <= c[1 - self.axis].abs() {
            return false;
        }
        let there = RegionFrame { center: centre }.basis();
        there
            .dir_to_local(frame.local_to_dir(self.at_m.x, self.at_m.y))
            .is_some_and(|(x, z)| x.abs().max(z.abs()) <= f64::from(EDGE_M) - REUSE_MARGIN_M)
    }
}

/// One of the twelve fixed neighbours of a region, three past each edge: known as soon as the
/// region is, so they can be made before the fly picks one.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Slot {
    axis: usize,
    side: f32,
    along_m: f64,
}

impl Slot {
    fn all() -> impl Iterator<Item = Slot> {
        (0..2).flat_map(|axis| {
            [-1.0, 1.0].into_iter().flat_map(move |side| {
                [-1.0, 0.0, 1.0].into_iter().map(move |step| Slot {
                    axis,
                    side,
                    along_m: step * NEIGHBOUR_ALONG_M,
                })
            })
        })
    }

    fn centre_m(self) -> DVec2 {
        let mut c = DVec2::splat(self.along_m);
        c[self.axis] = f64::from(self.side) * (f64::from(EDGE_M) + NEIGHBOUR_PAST_EDGE_M);
        c
    }

    fn centre(self, frame: &RegionFrame) -> RenderDir {
        let c = self.centre_m();
        frame.local_to_dir(c.x, c.y)
    }

    /// Whether the region centred on `centre` can stand in for this one wherever the fly crosses
    /// the edge on its way here.
    fn covered_by(self, frame: &RegionFrame, centre: RenderDir) -> bool {
        [-0.5, 0.5].into_iter().all(|end| {
            let at = DVec2::splat(self.along_m + end * NEIGHBOUR_ALONG_M);
            Crossing::level(self.axis, self.side, at).served_by(frame, centre)
        })
    }
}

/// The regions around the one shown that are already made, by their centres.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct MadeRegions([Option<RenderDir>; MADE_MOST]);

/// The most regions kept made: every fixed neighbour, and the region shown.
pub const MADE_MOST: usize = 13;

impl FromIterator<RenderDir> for MadeRegions {
    /// The first [`MADE_MOST`] centres.
    fn from_iter<I: IntoIterator<Item = RenderDir>>(centres: I) -> MadeRegions {
        let mut made = MadeRegions::default();
        for (slot, centre) in made.0.iter_mut().zip(centres) {
            *slot = Some(centre);
        }
        made
    }
}

impl MadeRegions {
    fn iter(&self) -> impl Iterator<Item = RenderDir> {
        self.0.iter().flatten().copied()
    }
}

/// The neighbour's centre for a fly leaving the field at `crossing`: a region already `made`
/// that has it well inside, or else the nearest of the edge's three fixed neighbours,
/// [`NEIGHBOUR_PAST_EDGE_M`] past it and [`NEIGHBOUR_ALONG_M`] apart. The fly arrives with room
/// to go on, at most half that spacing off the neighbour's middle.
pub fn neighbour_centre(frame: &RegionFrame, crossing: Crossing, made: &MadeRegions) -> RenderDir {
    let slot = crossing.slot().centre(frame);
    made.iter()
        .filter(|&c| crossing.served_by(frame, c))
        .max_by(|a, b| a.0.dot(slot.0).total_cmp(&b.0.dot(slot.0)))
        .unwrap_or(slot)
}

/// A neighbour to make before the fly needs it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Early {
    pub centre: RenderDir,
    /// A made region (its index) to drop for it.
    pub instead_of: Option<usize>,
}

/// The next neighbour to make early for the fly at `pos_m` flying along `heading`: of the `most`
/// likeliest fixed ones (the one ahead, then by how little the fly would turn for it), the first
/// that no region in `made` stands in for and that did not fail before. With `most` made, one
/// that is no use here makes way; one that is only makes way for the neighbour ahead, and only
/// within [`REMAKE_WITHIN_M`] of its edge, so a fly that circles does not have them made over
/// and over.
pub fn early_neighbour(
    frame: &RegionFrame,
    pos_m: Vec2,
    heading: Vec2,
    made: &[RenderDir],
    failed: &[RenderDir],
    most: usize,
) -> Option<Early> {
    let likeliest = likeliest_slots(pos_m, heading);
    let (rank, slot) = likeliest.iter().take(most).enumerate().find(|(_, s)| {
        let centre = s.centre(frame);
        !failed.contains(&centre) && !made.iter().any(|&m| s.covered_by(frame, m))
    })?;
    let centre = slot.centre(frame);
    if made.len() < most {
        return Some(Early {
            centre,
            instead_of: None,
        });
    }
    let (worst, its_rank) = least_useful(frame, &likeliest, made)?;
    let left_m = f64::from(EDGE_M - slot.side * pos_m[slot.axis]);
    let heads_out = rank == 0 && its_rank > 0 && left_m <= REMAKE_WITHIN_M;
    (its_rank == usize::MAX || heads_out).then_some(Early {
        centre,
        instead_of: Some(worst),
    })
}

/// The region of `made` that the fly at `pos_m` flying along `heading` is least likely to hop to.
pub fn least_likely(
    frame: &RegionFrame,
    pos_m: Vec2,
    heading: Vec2,
    made: &[RenderDir],
) -> Option<usize> {
    least_useful(frame, &likeliest_slots(pos_m, heading), made).map(|(i, _)| i)
}

/// The region of `made` that stands in for the last of the `likeliest` slots, and which that is:
/// `usize::MAX` for a region that stands in for none.
fn least_useful(
    frame: &RegionFrame,
    likeliest: &[Slot],
    made: &[RenderDir],
) -> Option<(usize, usize)> {
    let use_of = |centre: RenderDir| {
        likeliest
            .iter()
            .position(|s| s.covered_by(frame, centre))
            .unwrap_or(usize::MAX)
    };
    made.iter()
        .map(|&m| use_of(m))
        .enumerate()
        .max_by_key(|&(_, rank)| rank)
}

/// The fixed neighbours, the one ahead first and the rest by how far the fly at `pos_m` would
/// turn from `heading` to reach them (the nearer first, for the same turn or no heading).
fn likeliest_slots(pos_m: Vec2, heading: Vec2) -> Vec<Slot> {
    let ahead = Crossing::ahead(pos_m, heading).slot();
    let heading = heading.normalize_or_zero().as_dvec2();
    let mut slots: Vec<_> = Slot::all()
        .map(|s| {
            let to = s.centre_m() - pos_m.as_dvec2();
            let turn = 1.0 - heading.dot(to.normalize_or_zero());
            (s != ahead, turn, to.length(), s)
        })
        .collect();
    slots.sort_by(|a, b| {
        let by = a.0.cmp(&b.0).then(a.1.total_cmp(&b.1));
        by.then(a.2.total_cmp(&b.2))
    });
    slots.into_iter().map(|(.., s)| s).collect()
}

/// The fly at `pos_m` (`x`, height, `z`) heading `yaw` (about `+y` from north, positive west)
/// in `old`, carried into `new`: the same place on the sphere, and the yaw toward the point
/// 1 km ahead carried the same way. The height is passed through; the caller keeps the height
/// above the ground.
pub fn carry_pose(old: &RegionFrame, new: &RegionFrame, pos_m: DVec3, yaw: f32) -> (DVec3, f32) {
    const AHEAD_M: f64 = 1_000.0;
    let (old, new) = (old.basis(), new.basis());
    let carry = |x: f64, z: f64| {
        new.dir_to_local(old.local_to_dir(x, z))
            .expect("a neighbour is never antipodal")
    };
    let (x, z) = carry(pos_m.x, pos_m.z);
    // Bevy's yaw about +y turns −z (north) toward −x (west).
    let (s, c) = f64::from(yaw).sin_cos();
    let (ax, az) = carry(pos_m.x - s * AHEAD_M, pos_m.z - c * AHEAD_M);
    let yaw = (-(ax - x)).atan2(-(az - z)) as f32;
    (DVec3::new(x, pos_m.y, z), yaw)
}

/// Where the fly moving from `prev_m` toward `next_m` may be, kept inside the inner field: on
/// each axis no farther out than [`EDGE_M`], or than it already was (a hop's hold drifts past
/// the edge under the opaque cloud, and turning back from there is never held), so it slides
/// along an edge it meets and always gets back in.
pub fn confine(prev_m: Vec2, next_m: Vec2) -> Vec2 {
    let limit = prev_m.abs().max(Vec2::splat(EDGE_M));
    next_m.clamp(-limit, limit)
}

/// [`confine`] in f64, for the fly's own f64 position (M4 Task 11, Task 1's minor M1): the f32
/// rule moved an axis it left alone by the f64 step, which near the edge could end up to half
/// an f32 ulp (about 8 mm at 150 km) past it.
pub fn confine_m(prev_m: DVec2, next_m: DVec2) -> DVec2 {
    let limit = prev_m.abs().max(DVec2::splat(f64::from(EDGE_M)));
    next_m.clamp(-limit, limit)
}

/// The nearest place to `pos_m` inside the inner field (on or within [`EDGE_M`] on each axis):
/// where a hop that ends past the edge, under the opaque cloud, puts the fly, so it is outside
/// the field only in a hop's hold.
pub fn into_field(pos_m: Vec2) -> Vec2 {
    pos_m.clamp(Vec2::splat(-EDGE_M), Vec2::splat(EDGE_M))
}

/// A wish smaller than this on an axis (m/s) is no push on it: flying along an edge the fly
/// sits exactly on ([`into_field`], [`confine`]), the wish's other axis is float noise (about
/// 1e-8 of the speed, from the yaw's sine: under 1e-3 m/s even at the boosted 40 km/s), which
/// must not start a hop. A real push clears it: since M4 Task 11 the fly's slowest speed is
/// 2 m/s (`fly_speed`'s floor, was 60), so pushing 3° out of the edge's line at grass height
/// gives 0.105 m/s (M3's 1 m/s band would have swallowed any push under 30° there).
pub const WISH_DEADBAND_MPS: f32 = 0.1;

/// The fly's velocity for [`should_preload`] and the hop: as `measured_mps` (its motion over the
/// last frame), except on an axis where it is at or past the edge and the player's `wish_mps`
/// has a component on it of at least [`WISH_DEADBAND_MPS`], which counts instead. Held at an edge ([`confine`]) while pushing out
/// at an angle, the fly slides along it, so its motion alone shows no way out (fix round 2);
/// and past it, in a hop's hold, the player turning back in is seen in the frame they turn, not
/// a frame later from the drift (fix round 3). A wish back in never starts a hop.
pub fn velocity_at_edges(pos_m: Vec2, measured_mps: Vec2, wish_mps: Vec2) -> Vec2 {
    /// Within this of the edge counts as held at it (the clamp puts it exactly there).
    const AT_EDGE_M: f32 = 1.0;
    let mut v = measured_mps;
    for a in 0..2 {
        if pos_m[a].abs() >= EDGE_M - AT_EDGE_M && wish_mps[a].abs() >= WISH_DEADBAND_MPS {
            v[a] = wish_mps[a];
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight::altitudes::{EXPECTED_GEN_S_NATIVE, EXPECTED_GEN_S_WEB};
    use crate::geo::{geo_to_render, latlon_to_geo};

    const GEN_S: f32 = EXPECTED_GEN_S_NATIVE as f32;

    fn alps() -> RegionFrame {
        RegionFrame {
            center: geo_to_render(latlon_to_geo(46.5, 10.0)),
        }
    }

    /// Unit vectors along each outward direction: east, west, south (+z), north (−z).
    const OUT: [Vec2; 4] = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];

    #[test]
    fn preload_starts_earlier_when_flying_faster() {
        // Slow flight preloads at the floor; fast flight a generation's travel out.
        assert_eq!(preload_distance_m(0.0, GEN_S), PRELOAD_MIN_M as f32);
        assert_eq!(preload_distance_m(1_000.0, GEN_S), PRELOAD_MIN_M as f32);
        assert_eq!(preload_distance_m(30_000.0, GEN_S), 90_000.0);
        assert!(
            preload_distance_m(10_000.0, EXPECTED_GEN_S_WEB as f32)
                > preload_distance_m(10_000.0, GEN_S)
        );
        // 70 km from the east edge, flying east: too far at 1 km/s, inside the reach at 30 km/s.
        let p = Vec2::new(EDGE_M - 70_000.0, 0.0);
        assert!(!should_preload(p, Vec2::X * 1_000.0, 1_000.0, GEN_S));
        assert!(should_preload(p, Vec2::X * 30_000.0, 30_000.0, GEN_S));
        // Within the floor, any outward speed preloads, on each of the four edges.
        for out in OUT {
            let p = out * (EDGE_M - 40_000.0);
            assert!(should_preload(p, out * 200.0, 200.0, GEN_S), "{out}");
            // A diagonal flight preloads for the edge it nears.
            let q = p + out.perp() * 30_000.0;
            let v = (out + out.perp()).normalize() * 500.0;
            assert!(should_preload(q, v, 500.0, GEN_S), "{out}");
        }
    }

    #[test]
    fn heading_inward_never_preloads() {
        for out in OUT {
            for reach in [1.0, 10_000.0, 49_000.0] {
                let p = out * (EDGE_M - reach);
                for speed in [100.0, 10_000.0, 100_000.0] {
                    // Straight back in, and back in at an angle.
                    assert!(
                        !should_preload(p, -out * speed, speed, GEN_S),
                        "{out} {reach}"
                    );
                    let v = (-out + 0.5 * out.perp()).normalize() * speed;
                    assert!(!should_preload(p, v, speed, GEN_S), "{out} {reach}");
                    // Along the edge, with the perpendicular edge out of reach.
                    let v = out.perp() * speed;
                    assert!(
                        !should_preload(p, v, speed.min(10_000.0), GEN_S),
                        "{out} {reach}"
                    );
                }
                // Hovering.
                assert!(!should_preload(p, Vec2::ZERO, 0.0, GEN_S));
            }
        }
        // At the centre nothing preloads, whatever the heading.
        for out in OUT {
            assert!(!should_preload(Vec2::ZERO, out * 10_000.0, 10_000.0, GEN_S));
        }
    }

    /// The neighbour for a fly at `p` flying along `heading`, with none made.
    fn ahead(frame: &RegionFrame, p: Vec2, heading: Vec2) -> RenderDir {
        neighbour_centre(frame, Crossing::ahead(p, heading), &MadeRegions::default())
    }

    #[test]
    fn the_neighbour_lies_ahead_past_the_edge() {
        let frame = alps();
        let at = |c: RenderDir, want: Vec2| {
            let (x, z) = frame.dir_to_local(c).unwrap();
            assert!(
                (x - f64::from(want.x)).abs() < 1.0 && (z - f64::from(want.y)).abs() < 1.0,
                "({x}, {z}), not {want}"
            );
        };
        // Out of each edge: 100 km past it, on the nearest of three places along it.
        for out in OUT {
            for (along, place) in [
                (0.0, 0.0),
                (20_000.0, 0.0),
                (-49_000.0, 0.0),
                (51_000.0, 100_000.0),
                (-149_000.0, -100_000.0),
            ] {
                let p = out * 140_000.0 + out.perp() * along;
                at(ahead(&frame, p, out), out * 250_000.0 + out.perp() * place);
            }
        }
        // Diagonally, past the edge the fly reaches first, by where it crosses: from
        // (100 km, 120 km) heading south-east (+x, +z), the south edge at x = 130 km.
        at(
            ahead(
                &frame,
                Vec2::new(100_000.0, 120_000.0),
                Vec2::new(1.0, 1.0).normalize(),
            ),
            Vec2::new(100_000.0, 250_000.0),
        );
        // Held past another edge, no farther along than the last place.
        let past = Crossing::level(0, 1.0, DVec2::new(140_000.0, 190_000.0));
        at(
            neighbour_centre(&frame, past, &MadeRegions::default()),
            Vec2::new(250_000.0, 100_000.0),
        );
    }

    /// Everywhere a hop can leave the field, it lands well inside its neighbour, whether that is a
    /// fixed one or a made one standing in for it.
    #[test]
    fn a_hop_lands_well_inside_its_neighbour() {
        for (lat, lon) in [(0.0, 0.0), (46.5, 10.0), (-80.0, 100.0), (88.5, -30.0)] {
            let frame = RegionFrame {
                center: geo_to_render(latlon_to_geo(lat, lon)),
            };
            let made: MadeRegions = [
                Vec2::new(-245_000.0, 30_000.0),
                Vec2::new(60_000.0, 220_000.0),
                Vec2::new(0.0, -100_000.0),
                Vec2::new(250_000.0, 190_000.0),
            ]
            .map(|c| frame.local_to_dir(f64::from(c.x), f64::from(c.y)))
            .into_iter()
            .collect();
            for axis in 0..2 {
                for side in [-1.0, 1.0] {
                    for along in (-150..=150).step_by(10) {
                        let p = DVec2::splat(f64::from(along) * 1e3);
                        let crossing = Crossing::level(axis, side, p);
                        let c = neighbour_centre(&frame, crossing, &made);
                        let (x, z) = RegionFrame { center: c }
                            .dir_to_local(frame.local_to_dir(crossing.at_m.x, crossing.at_m.y))
                            .unwrap();
                        let farthest = x.abs().max(z.abs());
                        assert!(farthest < 125_000.0, "{lat} {crossing:?}: {farthest}");
                        // Most of it lies ahead.
                        let (x, z) = frame.dir_to_local(c).unwrap();
                        let out = f64::from(side) * [x, z][axis];
                        assert!(out >= 190_000.0, "{crossing:?}: {out}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_made_region_stands_in_for_the_fixed_neighbour() {
        let frame = alps();
        // Hop east, then turn round: the region just left is not where the fixed neighbour is
        // (the meridians converge), but it is the one to go back to.
        let east = RegionFrame {
            center: ahead(&frame, Vec2::ZERO, Vec2::X),
        };
        let made: MadeRegions = [east.center, frame.center].into_iter().collect();
        let west = Crossing::ahead(Vec2::new(-100_000.0, 20_000.0), Vec2::NEG_X);
        let fixed = neighbour_centre(&east, west, &MadeRegions::default());
        assert!(fixed.0.angle_between(frame.center.0) * 6.371e6 > 5_000.0);
        assert_eq!(neighbour_centre(&east, west, &made), frame.center);
        // Not from a corner, where the fly would land near its edge, nor out of another edge.
        let corner = Crossing::level(0, -1.0, DVec2::splat(149_000.0));
        assert_ne!(neighbour_centre(&east, corner, &made), frame.center);
        let north = Crossing::ahead(Vec2::ZERO, Vec2::NEG_Y);
        assert_ne!(neighbour_centre(&east, north, &made), frame.center);
    }

    /// Makes early neighbours until there is nothing left to make: their centres in order.
    fn make_all(
        frame: &RegionFrame,
        p: Vec2,
        heading: Vec2,
        made: &mut Vec<RenderDir>,
        most: usize,
    ) -> Vec<RenderDir> {
        let mut order = Vec::new();
        while let Some(early) = early_neighbour(frame, p, heading, made, &[], most) {
            if let Some(i) = early.instead_of {
                made.remove(i);
            }
            made.push(early.centre);
            order.push(early.centre);
            assert!(order.len() <= 12, "made over and over");
        }
        order
    }

    #[test]
    fn the_likeliest_neighbours_are_made_first() {
        let frame = alps();
        let local = |d: RenderDir| {
            let (x, z) = frame.dir_to_local(d).unwrap();
            ((x / 1e4).round() as i32 * 10, (z / 1e4).round() as i32 * 10)
        };
        let mut made = Vec::new();
        let order = make_all(&frame, Vec2::ZERO, Vec2::X, &mut made, 5);
        let order: Vec<_> = order.into_iter().map(local).collect();
        assert_eq!(order[0], (250, 0));
        assert_eq!(order.len(), 5);
        for place in [(250, -100), (250, 100), (100, -250), (100, 250)] {
            assert!(order.contains(&place), "{order:?}");
        }
        // Given room, all twelve.
        let mut made = Vec::new();
        assert_eq!(
            make_all(&frame, Vec2::ZERO, Vec2::X, &mut made, 12).len(),
            12
        );
        // What the fly heads for is always what is made first.
        for (p, v) in [
            (Vec2::new(20_000.0, -70_000.0), Vec2::new(0.3, -1.0)),
            (Vec2::new(-90_000.0, 110_000.0), Vec2::new(1.0, 0.8)),
        ] {
            let first = early_neighbour(&frame, p, v, &[], &[], 5).unwrap().centre;
            assert_eq!(first, ahead(&frame, p, v));
        }
        // One that failed is passed over.
        let first = ahead(&frame, Vec2::ZERO, Vec2::X);
        let next = early_neighbour(&frame, Vec2::ZERO, Vec2::X, &[], &[first], 5).unwrap();
        assert_ne!(next.centre, first);
    }

    #[test]
    fn turning_round_only_remakes_the_neighbour_ahead() {
        let frame = alps();
        let mut made = Vec::new();
        make_all(&frame, Vec2::ZERO, Vec2::X, &mut made, 5);
        // Turning on the spot makes nothing.
        for v in [Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            assert_eq!(make_all(&frame, Vec2::ZERO, v, &mut made, 5), []);
        }
        // On the way out, the neighbour ahead takes the place of one, and that is all.
        let p = Vec2::new(-60_000.0, 0.0);
        let order = make_all(&frame, p, Vec2::NEG_X, &mut made, 5);
        assert_eq!(order, [ahead(&frame, p, Vec2::NEG_X)]);
        assert_eq!(made.len(), 5);
        assert_eq!(make_all(&frame, p, Vec2::NEG_X, &mut made, 5), []);
    }

    #[test]
    fn after_a_hop_the_useless_regions_make_way() {
        let frame = alps();
        let mut made = vec![frame.center];
        make_all(&frame, Vec2::ZERO, Vec2::X, &mut made, 5);
        let next = RegionFrame {
            center: ahead(&frame, Vec2::ZERO, Vec2::X),
        };
        made.retain(|c| *c != next.center);
        made.push(frame.center);
        let p = Vec2::new(-90_000.0, 0.0);
        make_all(&next, p, Vec2::X, &mut made, 5);
        assert!(made.contains(&ahead(&next, p, Vec2::X)));
        assert!(made.len() <= 5);
    }

    #[test]
    fn carrying_the_pose_round_trips() {
        let old = alps();
        for (p, yaw) in [
            (DVec3::new(140_000.0, 3_000.0, 20_000.0), 0.7f32),
            (DVec3::new(-151_000.0, 60_000.0, -149_000.0), -2.9),
            (DVec3::new(12_345.6, 800.0, 149_999.0), 3.1),
        ] {
            let heading = Vec2::new(-yaw.sin(), -yaw.cos());
            let new = RegionFrame {
                center: ahead(&old, xz(p), heading),
            };
            // A neighbour, not the region itself (or the carry would be the identity).
            assert!(old.center.0.angle_between(new.center.0) * 6.371e6 > 200_000.0);
            let (q, yaw_new) = carry_pose(&old, &new, p, yaw);
            // The same place on the sphere, at the same height.
            let a = old.local_to_dir(p.x, p.z).0;
            let b = new.local_to_dir(q.x, q.z).0;
            assert!(a.angle_between(b) * 6.371e6 < 1e-3, "{p} → {q}");
            assert_eq!(q.y, p.y);
            // And back.
            let (r, yaw_back) = carry_pose(&new, &old, q, yaw_new);
            assert!(r.distance(p) < 1e-3, "{p} → {q} → {r}");
            let turn = (yaw_back - yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            assert!(turn.abs() < 1e-5, "{yaw} → {yaw_new} → {yaw_back}");
        }
        // Into the neighbour ahead, the fly keeps its heading (to within the meridians'
        // convergence between the centres) and lands 100 km from the new centre, on its west.
        let p = DVec3::new(EDGE_M as f64, 5_000.0, 0.0);
        let new = RegionFrame {
            center: ahead(&old, Vec2::new(EDGE_M, 0.0), Vec2::X),
        };
        let (q, yaw) = carry_pose(&old, &new, p, -std::f32::consts::FRAC_PI_2);
        assert!((q.x.hypot(q.z) - NEIGHBOUR_PAST_EDGE_M).abs() < 1.0, "{q}");
        assert!(
            q.x < -0.99 * NEIGHBOUR_PAST_EDGE_M && q.z.abs() < 6_000.0,
            "{q}"
        );
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 0.1, "{yaw}");
    }

    #[test]
    fn confining_keeps_the_fly_in_the_field_and_lets_it_back() {
        let e = EDGE_M;
        // Inside, nothing changes.
        let p = Vec2::new(100_000.0, -20_000.0);
        assert_eq!(
            confine(p, p + Vec2::new(30_000.0, 5_000.0)),
            Vec2::new(130_000.0, -15_000.0)
        );
        // Out over an edge on either side and axis: held at it, sliding along it.
        assert_eq!(
            confine(p, Vec2::new(e + 5_000.0, -10_000.0)),
            Vec2::new(e, -10_000.0)
        );
        assert_eq!(confine(p, Vec2::new(-e - 1.0, -e - 7.0)), Vec2::new(-e, -e));
        // Already out (a hold drifted past the edge): never farther out, always back in.
        let out = Vec2::new(e + 3_000.0, 0.0);
        assert_eq!(confine(out, out + Vec2::new(500.0, 0.0)), out);
        assert_eq!(
            confine(out, out - Vec2::new(500.0, 0.0)),
            out - Vec2::new(500.0, 0.0)
        );
    }

    #[test]
    fn into_the_field_is_the_nearest_place_inside() {
        let e = EDGE_M;
        let p = Vec2::new(100_000.0, -20_000.0);
        assert_eq!(into_field(p), p);
        assert_eq!(into_field(Vec2::new(e + 4_000.0, 7.0)), Vec2::new(e, 7.0));
        assert_eq!(
            into_field(Vec2::new(-e - 1.0, -e - 900.0)),
            Vec2::new(-e, -e)
        );
        assert_eq!(into_field(Vec2::new(3.0, e + 0.5)), Vec2::new(3.0, e));
    }

    #[test]
    fn at_an_edge_the_wish_out_of_it_is_the_velocity_on_its_axis() {
        let e = EDGE_M;
        // Pinned at the east edge, pushing out 20° off straight, sliding along it: the push out
        // counts on x, the slide on z, so the edge it is held at is the one it flies out of.
        let (s, c) = 20f32.to_radians().sin_cos();
        let wish = Vec2::new(c, s) * 10_000.0;
        let slide = Vec2::new(0.0, wish.y);
        let v = velocity_at_edges(Vec2::new(e, 3_000.0), slide, wish);
        assert_eq!(v, Vec2::new(wish.x, wish.y));
        assert!(should_preload(Vec2::new(e, 3_000.0), v, v.length(), 3.0));
        // At a corner, held on both axes.
        let wish = Vec2::new(1.0, -1.0) * 5_000.0;
        assert_eq!(velocity_at_edges(Vec2::new(e, -e), Vec2::ZERO, wish), wish);
        // Inside the field, or with no wish on the axis: the motion as measured.
        let m = Vec2::new(700.0, -20.0);
        assert_eq!(velocity_at_edges(Vec2::new(e - 5_000.0, 0.0), m, wish), m);
        let along = velocity_at_edges(Vec2::new(e, 0.0), m, Vec2::new(0.0, 9.0));
        assert_eq!(along, m);
        // Past the edge (a hop's hold), turning back in: seen at once, not from the drift out
        // (fix round 3); it is no outward motion, so it starts no hop.
        let out = Vec2::new(e + 2_000.0, 0.0);
        let back = velocity_at_edges(out, m, Vec2::new(-3_000.0, 0.0));
        assert_eq!(back, Vec2::new(-3_000.0, -20.0));
        assert!(!should_preload(out, back, back.length(), 3.0));
        let v = velocity_at_edges(Vec2::new(-e, 0.0), Vec2::ZERO, Vec2::X * 100.0);
        assert_eq!(v, Vec2::X * 100.0);
        assert!(!should_preload(Vec2::new(-e, 0.0), v, v.length(), 3.0));
    }

    #[test]
    fn float_noise_in_the_wish_is_no_push_out_of_the_edge() {
        let e = EDGE_M;
        // `into_field` parks the fly exactly on the east edge; flying north along it, the
        // wish's x is float noise from the yaw's sine, not a push out (final review).
        let at = into_field(Vec2::new(e + 3_000.0, 1_000.0));
        assert_eq!(at.x, e);
        let along = Vec2::new(0.0, -10_000.0);
        for noise in [1e-8, 1e-3, 0.05, WISH_DEADBAND_MPS * 0.99] {
            let wish = Vec2::new(noise, -10_000.0);
            let v = velocity_at_edges(at, along, wish);
            assert_eq!(v.x, 0.0, "{noise}");
            assert!(!should_preload(at, v, v.length(), 3.0), "{noise}");
        }
        // A real push out, from the deadband up, still counts.
        let wish = Vec2::new(WISH_DEADBAND_MPS, -10_000.0);
        let v = velocity_at_edges(at, along, wish);
        assert_eq!(v.x, WISH_DEADBAND_MPS);
        assert!(should_preload(at, v, v.length(), 3.0));
    }

    /// The horizontal `(x, z)` of a local position.
    fn xz(p: DVec3) -> Vec2 {
        Vec2::new(p.x as f32, p.z as f32)
    }
}
