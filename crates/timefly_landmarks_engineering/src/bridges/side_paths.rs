//! A steel suspension bridge's raised paths, one along each side of the roadway: for walkers on
//! one side and for bicycles on the other. Each runs from street to street just inside the
//! suspenders and passes the towers on a platform round the outside of their legs.
//!
//! The Golden Gate Bridge's are 10 ft (3.0 m) wide beside a roadway of 62 ft (18.9 m), and
//! narrow to about 7.5 ft (2.3 m) at the towers, which they wrap round; walkers use the east one
//! and bicycles mostly the west one. The outer railing is 4 ft 6 in (1.37 m) high, and so is the
//! one put up between the paths and the traffic in 2001-2003
//! (<https://goldengate.org/bridge/history-research/statistics-data/design-construction-stats>,
//! <https://www.goldengate.org/assets/1/14/gg_bridge_bicycle_safety_study_final_oct2020.pdf>,
//! <https://goldengate.org/bridge/bridge-projects/major-bridge-improvements>). The kerb's height,
//! the railings' bars, the platforms' brackets and the bicycle symbols are estimates.

use super::*;

/// The paths' concrete, a little darker than the anchorages'.
pub(super) const PATH: [u8; 3] = [158, 154, 144];
/// The bicycle symbols' paint.
pub(super) const PAINT: [u8; 3] = [232, 231, 224];

/// How high (m) the paths lie over the roadway.
pub(super) const KERB_M: f32 = 0.22;
/// The paths stop this far (m) inside the deck's edge, where the suspenders hang.
const INSIDE_M: f32 = 0.7;
/// A platform's thickness, and the gap between it and the leg it passes (m).
const PLATFORM_M: f32 = 0.5;
const GAP_M: f32 = 0.15;
/// How much (m) a platform's outer corners are cut off.
const CORNER_M: f32 = 2.0;
/// How far (m) down the leg a platform's brackets reach.
const BRACKET_M: f32 = 3.0;
/// The railings' height, their bars' heights and how far they stand in from the edge (m).
const RAIL_M: f32 = 1.37;
const BARS_M: [f32; 3] = [0.15, 0.76, RAIL_M];
const RAIL_IN_M: f32 = 0.1;
/// A railing's posts stand at every quarter of the suspenders' spacing.
const POSTS_A_SUSPENDER: f32 = 4.0;
/// The bicycle symbols' spacing and size (m; a wheelbase of one unit).
const SYMBOL_EVERY_M: f32 = 60.0;
const SYMBOL_M: f32 = 1.3;
const STROKE_M: f32 = 0.07;
/// How high (m) the paint lies over the path.
const PAINT_RISE_M: f32 = 0.02;

/// Where a path passes a tower's leg, measured from the tower's middle and the bridge's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pass {
    /// How far along the bridge the leg's clearance and the platform reach.
    pub(super) near: f32,
    pub(super) far: f32,
    /// How far across the bridge the platform's inner and outer edges lie.
    pub(super) inner: f32,
    pub(super) outer: f32,
}

impl Bridge {
    /// A path's inner edge (the kerb) and its outer one, from the bridge's middle.
    pub(super) fn path_edges(&self) -> Option<[f32; 2]> {
        let p = self.paths.as_ref()?;
        Some([p.roadway_m / 2.0, self.deck_w / 2.0 - INSIDE_M])
    }

    /// Whether the paths fit on the deck and round the towers.
    pub(super) fn paths_fit(&self) -> bool {
        match (&self.paths, self.path_edges()) {
            (Some(p), Some([kerb, edge])) => {
                self.style == Style::Steel
                    && kerb > 0.0
                    && edge - kerb > 1.0
                    && p.at_towers_m > 1.0
                    && self.tower.y / 2.0 > self.deck_w / 2.0
            }
            _ => true,
        }
    }

    /// The path's surface (m above the base) at `x`, before the shift.
    pub(super) fn path_top(&self, x: f32) -> f32 {
        self.road(x) + KERB_M
    }

    /// How the paths pass the towers' legs, which are widest at the road's own height.
    pub(super) fn pass(&self) -> Option<Pass> {
        let width = self.paths.as_ref()?.at_towers_m;
        let road = self.road_at_tower();
        let leg = steel_tower_boxes(self, 0.0)
            .into_iter()
            .filter(|(lo, hi)| lo.z > 0.0 && lo.y < road + RAIL_M && hi.y > road)
            .fold(Vec3::ZERO, |m, (_, hi)| m.max(hi));
        let (near, inner) = (leg.x + GAP_M, leg.z + GAP_M);
        Some(Pass {
            near,
            far: near + width,
            inner,
            outer: inner + width,
        })
    }

    /// The paths' straight stretches, up to the towers' legs.
    pub(super) fn path_runs(&self) -> Option<[[f32; 2]; 3]> {
        let near = self.pass()?.near;
        let [t0, t1] = self.towers_x();
        let [e0, e1] = self.ends_x();
        Some([[e0, t0 - near], [t0 + near, t1 - near], [t1 + near, e1]])
    }

    /// Samples along one stretch at most `step` apart, with every bend of the road.
    fn path_samples(&self, run: [f32; 2], step: f32) -> Vec<f32> {
        let ([a0, a1], al) = (self.anchors_x(), self.anchorage.x);
        samples_through(run, &[a0 - al, a0, a1, a1 + al], step)
    }
}

impl Pass {
    /// A platform's outline from the path before the tower to the path after it: its outer edge
    /// and, point for point, its inner one, as offsets along and across the bridge.
    fn outline(&self, edge: f32) -> [[Vec2; 6]; 2] {
        let (n, f, i, o) = (self.near, self.far, self.inner, self.outer);
        let c = CORNER_M;
        let half = |s: f32| {
            [
                [Vec2::new(s * f, edge), Vec2::new(s * n, edge)],
                [Vec2::new(s * f, o - c), Vec2::new(s * n, i)],
                [Vec2::new(s * (f - c), o), Vec2::new(s * n, i)],
            ]
        };
        let ([a, b, d], [g, h, k]) = (half(-1.0), half(1.0));
        let whole = [a, b, d, k, h, g];
        [whole.map(|p| p[0]), whole.map(|p| p[1])]
    }
}

/// The paths and their platforms, and nearer than far off their railings and markings.
pub(super) fn build(m: &mut Model, br: &Bridge, lod: Lod) {
    let (Some(paths), Some([kerb, edge]), Some(runs), Some(pass)) =
        (&br.paths, br.path_edges(), br.path_runs(), br.pass())
    else {
        return;
    };
    let s = br.shift;
    let top = |x: f32| br.path_top(x - s);
    let concrete = m.finished_part(Finish::Plaster, PATH);
    for side in [-1.0f32, 1.0] {
        for run in runs {
            let xs: Vec<f32> = br
                .path_samples(run, SEGMENT_M)
                .iter()
                .map(|x| x + s)
                .collect();
            if lod == Lod::Far {
                for w in xs.windows(2) {
                    let at = |x: f32, z: f32| Vec3::new(x, top(x), side * z);
                    let quad = [
                        at(w[0], kerb),
                        at(w[1], kerb),
                        at(w[1], edge),
                        at(w[0], edge),
                    ];
                    face(concrete, &quad, Vec3::Y);
                }
            } else {
                let (mid, half) = (side * (kerb + edge) / 2.0, (edge - kerb) / 2.0);
                ribbon(concrete, &xs, mid, half, top, |x| top(x) - KERB_M - 0.1);
            }
        }
    }
    if lod == Lod::Far {
        return;
    }
    for t in br.towers_x() {
        for side in [-1.0f32, 1.0] {
            platform(m, br, &pass, [t, side, edge]);
        }
    }
    if lod == Lod::Full {
        railings(m, br, paths, &pass);
        if let Some(side) = paths.cycles {
            symbols(m, br, side, [kerb, edge]);
        }
    }
}

/// A platform round the outside of the leg of the tower at `t` on one `side`, on brackets.
fn platform(m: &mut Model, br: &Bridge, pass: &Pass, [t, side, edge]: [f32; 3]) {
    let at = |p: Vec2, down: f32| {
        let x = t + p.x;
        Vec3::new(x + br.shift, br.path_top(x) - down, side * p.y)
    };
    let [outer, inner] = pass.outline(edge);
    for (o, i) in outer.windows(2).zip(inner.windows(2)) {
        let ring = if i[0] == i[1] {
            vec![o[0], o[1], i[0]]
        } else {
            vec![o[0], o[1], i[1], i[0]]
        };
        for (part, down, up) in [
            ((Finish::Plaster, PATH), 0.0, Vec3::Y),
            ((br.steel(), br.paint), PLATFORM_M, Vec3::NEG_Y),
        ] {
            let face_at: Vec<Vec3> = ring.iter().map(|p| at(*p, down)).collect();
            face(m.finished_part(part.0, part.1), &face_at, up);
        }
        // The steel edge, facing away from the leg.
        let steel = m.finished_part(br.steel(), br.paint);
        let along = o[1] - o[0];
        let mut out = Vec3::new(-along.y, 0.0, side * along.x);
        let middle = Vec3::new(o[0].x + o[1].x, 0.0, side * (o[0].y + o[1].y - 2.0 * edge));
        if out.dot(middle) < 0.0 {
            out = -out;
        }
        face(
            steel,
            &[
                at(o[0], PLATFORM_M),
                at(o[1], PLATFORM_M),
                at(o[1], 0.0),
                at(o[0], 0.0),
            ],
            out,
        );
    }
    let steel = m.finished_part(br.steel(), br.paint);
    let mut bracket = |tip: Vec2, foot: Vec2| {
        wire(
            steel,
            at(tip, PLATFORM_M),
            at(foot, PLATFORM_M + BRACKET_M),
            0.2,
        );
    };
    let (leg_x, leg_z) = (pass.near - GAP_M, pass.inner - GAP_M);
    for x in [-0.8, 0.0, 0.8].map(|u| u * leg_x) {
        bracket(Vec2::new(x, pass.outer - 0.3), Vec2::new(x, leg_z));
    }
    for along in [-1.0f32, 1.0] {
        for z in [edge + 1.5, leg_z - 0.8] {
            bracket(
                Vec2::new(along * (pass.far - 0.3), z),
                Vec2::new(along * leg_x, z),
            );
        }
    }
}

/// The railings: along each path's outer edge and round the platforms, and between the path and
/// the traffic where the bridge has one there.
fn railings(m: &mut Model, br: &Bridge, paths: &SidePaths, pass: &Pass) {
    let (Some([kerb, edge]), Some(runs)) = (br.path_edges(), br.path_runs()) else {
        return;
    };
    let steel = m.finished_part(br.steel(), br.paint);
    let at = |p: Vec2, up: f32| Vec3::new(p.x + br.shift, br.path_top(p.x) + up, p.y);
    let step = br.suspender_step / POSTS_A_SUSPENDER;
    let mut rail = |p: Vec2, q: Vec2| {
        for up in BARS_M {
            wire(steel, at(p, up), at(q, up), 0.04);
        }
        let n = (p.distance(q) / step).ceil().max(1.0) as usize;
        for k in 0..n {
            let r = p.lerp(q, k as f32 / n as f32);
            wire(steel, at(r, 0.0), at(r, RAIL_M), 0.05);
        }
    };
    let [t0, t1] = br.towers_x();
    let past = pass.far - pass.near;
    for side in [-1.0f32, 1.0] {
        for (k, run) in runs.into_iter().enumerate() {
            // The outer railing turns out along the platform before the path meets the leg.
            let open = [
                run[0] + if k > 0 { past } else { 0.0 },
                run[1] - if k < 2 { past } else { 0.0 },
            ];
            let z = side * (edge - RAIL_IN_M);
            for w in br.path_samples(open, SEGMENT_M).windows(2) {
                rail(Vec2::new(w[0], z), Vec2::new(w[1], z));
            }
            if paths.barriers {
                let z = side * (kerb + RAIL_IN_M);
                for w in br.path_samples(run, SEGMENT_M).windows(2) {
                    rail(Vec2::new(w[0], z), Vec2::new(w[1], z));
                }
            }
        }
        for t in [t0, t1] {
            let [outer, _] = pass.outline(edge - RAIL_IN_M);
            // In from the platform's edge by the railing's own margin.
            let edge = outer.map(|p| {
                let x = p.x.abs() - RAIL_IN_M * f32::from(u8::from(p.y < pass.outer));
                let y = p.y - RAIL_IN_M * f32::from(u8::from(p.y == pass.outer));
                Vec2::new(t + x.copysign(p.x), side * y)
            });
            for w in edge.windows(2) {
                rail(w[0], w[1]);
            }
        }
    }
}

/// Bicycle symbols along the path on `side`, painted to be read by riders each way in turn.
fn symbols(m: &mut Model, br: &Bridge, side: PathSide, [kerb, edge]: [f32; 2]) {
    let Some(runs) = br.path_runs() else {
        return;
    };
    let z = side.sign() * (kerb + edge) / 2.0;
    let paint = m.part(PAINT);
    let mut way = 1.0f32;
    for [from, to] in runs {
        let n = ((to - from) / SYMBOL_EVERY_M).floor() as usize;
        for k in 0..n {
            let x = from + (to - from) * (k as f32 + 0.5) / n as f32;
            way = -way;
            for [p, q] in bicycle() {
                let across = (q - p).perp().normalize_or_zero() * STROKE_M / 2.0;
                let corners = [p - across, q - across, q + across, p + across].map(|c| {
                    let x = x + way * c.y;
                    let y = br.path_top(x) + PAINT_RISE_M;
                    Vec3::new(x + br.shift, y, z + way * c.x)
                });
                face(paint, &corners, Vec3::Y);
            }
        }
    }
}

/// A bicycle's strokes (m): two wheels and the frame, saddle and handlebar between them.
fn bicycle() -> Vec<[Vec2; 2]> {
    const SPOKES: usize = 10;
    let mut lines = Vec::new();
    for hub in [-0.5f32, 0.5] {
        let rim = |k: usize| {
            let a = std::f32::consts::TAU * k as f32 / SPOKES as f32;
            Vec2::new(hub, 0.0) + Vec2::from_angle(a) * 0.32
        };
        lines.extend((0..SPOKES).map(|k| [rim(k), rim(k + 1)]));
    }
    let (rear, front, crank) = (
        Vec2::new(-0.5, 0.0),
        Vec2::new(0.5, 0.0),
        Vec2::new(-0.04, -0.02),
    );
    let (seat, head) = (Vec2::new(-0.2, 0.42), Vec2::new(0.32, 0.42));
    lines.extend([
        [rear, crank],
        [rear, seat],
        [crank, Vec2::new(-0.25, 0.56)],
        [seat, head],
        [crank, head],
        [front, Vec2::new(0.29, 0.58)],
        [Vec2::new(-0.36, 0.56), Vec2::new(-0.13, 0.56)],
        [Vec2::new(0.27, 0.58), Vec2::new(0.46, 0.58)],
    ]);
    for l in &mut lines {
        *l = l.map(|p| (p - Vec2::Y * 0.12) * SYMBOL_M);
    }
    lines
}

/// The paths and platforms as boxes, so the fly lands on them and not on the deck below. On the
/// approaches the deck's own boxes serve: they step by more than a path's height over the road.
pub(super) fn colliders(m: &mut Model, br: &Bridge) {
    let (Some([kerb, edge]), Some(runs), Some(pass)) = (br.path_edges(), br.path_runs(), br.pass())
    else {
        return;
    };
    let mut add = |[x0, x1]: [f32; 2], [z0, z1]: [f32; 2], thick: f32| {
        let (y0, y1) = (br.path_top(x0), br.path_top(x1));
        for side in [-1.0f32, 1.0] {
            let (a, b) = (side * z0, side * z1);
            let lo = Vec3::new(x0 + br.shift, y0.min(y1) - thick, a.min(b));
            let hi = Vec3::new(x1 + br.shift, y0.max(y1), a.max(b));
            m.collide((lo + hi) / 2.0, hi - lo);
        }
    };
    let [a0, a1] = br.anchors_x();
    for [from, to] in runs {
        let run = [from.max(a0), to.min(a1)];
        for w in br.path_samples(run, STEEL_DECK_COLLIDER_M).windows(2) {
            add([w[0], w[1]], [kerb, edge], KERB_M);
        }
    }
    for t in br.towers_x() {
        let (n, f) = (pass.near, pass.far);
        add([t - f, t - n], [edge, pass.outer], PLATFORM_M);
        add([t - n, t + n], [pass.inner, pass.outer], PLATFORM_M);
        add([t + n, t + f], [edge, pass.outer], PLATFORM_M);
    }
}
