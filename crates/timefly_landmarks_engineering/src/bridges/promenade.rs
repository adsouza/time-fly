//! A masonry bridge's promenade: a boarded footpath between the roadways, 5.5 m over them from
//! anchorage to anchorage, on beams between the inner trusses. It widens to a balcony at each
//! tower and passes the middle pier on both sides, through the arches, and ramps down to the
//! road along the approaches.
//!
//! The Brooklyn Bridge's is 18 ft (5.5 m) over the roadways and 10 to 17 ft (3.0 to 5.2 m) wide,
//! with an iron railing and balconies overhanging the roadways at the towers
//! (<https://en.wikipedia.org/wiki/Brooklyn_Bridge>). The ramps' length and the spacing of the
//! beams and posts are estimates.

use super::*;

/// The boards.
pub(super) const BOARDS: [u8; 3] = [150, 118, 84];
/// The railings' iron.
const IRON: [u8; 3] = [92, 90, 84];

/// The promenade's height above the roadways (m) over the spans and the anchorages, its width
/// and thickness.
const RISE_M: f32 = 5.5;
const WIDTH_M: f32 = 5.0;
const THICK_M: f32 = 0.5;
/// How far (m) past an anchorage it takes to ramp down, at most, and how high its boards lie
/// over the road from there to the street.
const RAMP_M: f32 = 200.0;
const KERB_M: f32 = 0.2;
/// The balcony at a tower reaches this far (m) out from the tower's faces along the bridge, and
/// this far beyond the middle pier's sides.
const BALCONY_M: f32 = 8.0;
const PASSAGE_M: f32 = 2.6;
/// Beams stand this far (m) apart, at every other joint of the trusses.
const BEAM_STEP_M: f32 = 2.0 * SUSPENDER_STEP_M;
const BEAM_M: f32 = 0.35;
/// The boards need posts only from this height (m) over the road.
const LOWEST_BEAM_M: f32 = 1.0;
/// The railing's height and its posts' spacing (m).
const RAIL_M: f32 = 1.2;
const POST_STEP_M: f32 = 2.5;
/// The fly's boxes along it are at most this long (m).
const COLLIDER_M: f32 = 12.5;

impl Bridge {
    /// The promenade's boards (m above the road) at `x` (before the shift).
    fn promenade_rise(&self, x: f32) -> f32 {
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let al = self.anchorage.x;
        let (past, run) = if x < a0 - al {
            (a0 - al - x, a0 - al - e0)
        } else {
            (x - a1 - al, e1 - a1 - al)
        };
        let down = (past / run.min(RAMP_M)).clamp(0.0, 1.0);
        RISE_M + (KERB_M - RISE_M) * down
    }

    /// The boards' surface (m above the base) at `x`.
    pub(super) fn promenade(&self, x: f32) -> f32 {
        self.road(x) + self.promenade_rise(x)
    }

    /// The promenade's stretches between the towers' faces and the streets.
    pub(super) fn promenade_runs(&self) -> [[f32; 2]; 3] {
        let [t0, t1] = self.towers_x();
        let [e0, e1] = self.ends_x();
        let half = self.tower.x / 2.0;
        [[e0, t0 - half], [t0 + half, t1 - half], [t1 + half, e1]]
    }

    /// Samples along one stretch at most `step` apart, with every bend of the road and ramps.
    fn promenade_samples(&self, [from, to]: [f32; 2], step: f32) -> Vec<f32> {
        let [a0, a1] = self.anchors_x();
        let [e0, e1] = self.ends_x();
        let al = self.anchorage.x;
        let mut bends = vec![from];
        bends.extend(
            [
                (a0 - al - RAMP_M).max(e0),
                a0 - al,
                a0,
                a1,
                a1 + al,
                (a1 + al + RAMP_M).min(e1),
            ]
            .into_iter()
            .filter(|x| *x > from + 0.01 && *x < to - 0.01),
        );
        bends.push(to);
        let mut xs = vec![from];
        for w in bends.windows(2) {
            xs.extend(samples(w[0], w[1], step).into_iter().skip(1));
        }
        xs
    }

    /// How far across from the middle the balconies and the passages through the arches reach.
    pub(super) fn balcony_half(&self) -> f32 {
        self.arches_z().1 / 2.0 + PASSAGE_M
    }

    /// The balconies' ends along the bridge: from out over the span to the tower's face, on both
    /// sides of both towers.
    fn balconies(&self) -> [[f32; 2]; 4] {
        let [t0, t1] = self.towers_x();
        let (near, far) = (self.tower.x / 2.0, self.tower.x / 2.0 + BALCONY_M);
        [
            [t0 - far, t0 - near],
            [t0 + near, t0 + far],
            [t1 - far, t1 - near],
            [t1 + near, t1 + far],
        ]
    }

    /// The underside of a balcony or a passage that stands over the truss at `z` anywhere
    /// between `x0` and `x1`.
    pub(super) fn balcony_underside(&self, x0: f32, x1: f32, z: f32) -> Option<f32> {
        let reach = self.tower.x / 2.0 + BALCONY_M;
        let over = z.abs() < self.balcony_half()
            && self
                .towers_x()
                .iter()
                .any(|t| x0 < t + reach && x1 > t - reach);
        over.then(|| self.promenade(x0).min(self.promenade(x1)) - THICK_M)
    }

    /// The balconies and the passages through the arches, as `[from, to]` along the bridge and
    /// `[from, to]` across it.
    fn tower_boards(&self) -> Vec<([f32; 2], [f32; 2])> {
        let (inner, outer) = (self.arches_z().1 / 2.0, self.balcony_half());
        let half = self.tower.x / 2.0;
        let mut out = Vec::new();
        for x in self.balconies() {
            // Beside the path, whose own boards run on to the tower's face.
            out.push((x, [WIDTH_M / 2.0, outer]));
            out.push((x, [-outer, -WIDTH_M / 2.0]));
        }
        for t in self.towers_x() {
            for (from, to) in [(t - half, t), (t, t + half)] {
                out.push(([from, to], [inner, outer]));
                out.push(([from, to], [-outer, -inner]));
            }
        }
        out
    }
}

/// The boards, the beams and posts that carry them, and at full detail the railings.
pub(super) fn build(m: &mut Model, br: &Bridge, lod: Lod) {
    if lod == Lod::Far || br.style == Style::Steel {
        return;
    }
    let s = br.shift;
    let top = |x: f32| br.promenade(x - s);
    let under = |x: f32| top(x) - THICK_M;
    let boards = m.part(BOARDS);
    for run in br.promenade_runs() {
        let xs: Vec<f32> = br
            .promenade_samples(run, SEGMENT_M)
            .iter()
            .map(|x| x + s)
            .collect();
        ribbon(boards, &xs, 0.0, WIDTH_M / 2.0, top, under);
    }
    for ([x0, x1], [z0, z1]) in br.tower_boards() {
        ribbon(
            boards,
            &[x0 + s, x1 + s],
            (z0 + z1) / 2.0,
            (z1 - z0) / 2.0,
            top,
            under,
        );
    }
    supports(m, br);
    if lod == Lod::Full {
        railings(m, br);
    }
}

/// A beam under the boards at every other joint of the trusses, on posts from the road: in the
/// inner trusses' lines over the spans, and under the boards' edges where no truss stands.
fn supports(m: &mut Model, br: &Bridge) {
    let s = br.shift;
    let truss = br
        .cables
        .iter()
        .map(|z| z.abs())
        .fold(f32::INFINITY, f32::min);
    let [a0, a1] = br.anchors_x();
    let [e0, e1] = br.ends_x();
    let steel = m.part(br.paint);
    for x in samples(e0, a0, BEAM_STEP_M)
        .into_iter()
        .chain(samples(a0, a1, BEAM_STEP_M).into_iter().skip(1))
        .chain(samples(a1, e1, BEAM_STEP_M).into_iter().skip(1))
    {
        if br.in_tower(x, 0.5) || br.promenade_rise(x) < LOWEST_BEAM_M {
            continue;
        }
        let (road, under) = (br.road(x), br.promenade(x) - THICK_M);
        let hung = br.truss_at(x) >= RISE_M && truss > WIDTH_M / 2.0;
        let z = if hung { truss } else { WIDTH_M / 2.0 - 0.2 };
        block(
            steel,
            Vec3::new(x + s - BEAM_M / 2.0, under - BEAM_M, -z),
            Vec3::new(x + s + BEAM_M / 2.0, under, z),
        );
        // In the trusses' lines the posts run on up to the top chord.
        let head = if hung { road + br.truss_at(x) } else { under };
        for z in [-z, z] {
            wire(
                steel,
                Vec3::new(x + s, road, z),
                Vec3::new(x + s, head, z),
                0.12,
            );
        }
    }
}

/// The railings: along both edges of the path, round the balconies and through the arches.
fn railings(m: &mut Model, br: &Bridge) {
    let s = br.shift;
    let iron = m.part(IRON);
    let at = |x: f32, up: f32, z: f32| Vec3::new(x + s, br.promenade(x) + up, z);
    let mut rail = |[x0, z0]: [f32; 2], [x1, z1]: [f32; 2]| {
        for up in [RAIL_M * 0.5, RAIL_M] {
            wire(iron, at(x0, up, z0), at(x1, up, z1), 0.04);
        }
        let n = ((x1 - x0).hypot(z1 - z0) / POST_STEP_M).ceil().max(1.0) as usize;
        for k in 0..n {
            let u = k as f32 / n as f32;
            let (x, z) = (x0 + (x1 - x0) * u, z0 + (z1 - z0) * u);
            wire(iron, at(x, 0.0, z), at(x, RAIL_M, z), 0.04);
        }
    };
    let [t0, t1] = br.towers_x();
    let reach = br.tower.x / 2.0 + BALCONY_M;
    let [e0, e1] = br.ends_x();
    let edge = WIDTH_M / 2.0 - 0.08;
    let outer = br.balcony_half() - 0.08;
    for side in [-1.0f32, 1.0] {
        for run in [[e0, t0 - reach], [t0 + reach, t1 - reach], [t1 + reach, e1]] {
            for w in br.promenade_samples(run, SEGMENT_M).windows(2) {
                rail([w[0], side * edge], [w[1], side * edge]);
            }
        }
        for t in [t0, t1] {
            // The balconies' ends, then their outer edges on through the arch.
            for x in [t - reach, t + reach] {
                rail([x, side * edge], [x, side * outer]);
            }
            rail([t - reach, side * outer], [t, side * outer]);
            rail([t, side * outer], [t + reach, side * outer]);
        }
    }
}

/// The boards as boxes, so the fly lands on them. Where they lie low the boxes reach down to the
/// road, so none leaves a gap the fly could be caught in.
pub(super) fn colliders(m: &mut Model, br: &Bridge) {
    if br.style == Style::Steel {
        return;
    }
    let s = br.shift;
    let mut add = |[x0, x1]: [f32; 2], [z0, z1]: [f32; 2]| {
        let (y0, y1) = (br.promenade(x0), br.promenade(x1));
        let under = y0.min(y1) - THICK_M;
        let road = br.road(x0).min(br.road(x1));
        let lo = if under - road < 2.0 { road } else { under };
        let (lo, hi) = (Vec3::new(x0 + s, lo, z0), Vec3::new(x1 + s, y0.max(y1), z1));
        m.collide((lo + hi) / 2.0, hi - lo);
    };
    for run in br.promenade_runs() {
        for w in br.promenade_samples(run, COLLIDER_M).windows(2) {
            add([w[0], w[1]], [-WIDTH_M / 2.0, WIDTH_M / 2.0]);
        }
    }
    for (x, z) in br.tower_boards() {
        add(x, z);
    }
}
