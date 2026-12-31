use bevy::{
    math::{DVec2, DVec3},
    prelude::*,
};
use timefly_core::{
    flight::obstacles::{Obstacle, SlabBottom},
    transport::escalator::{CLIMBS, HALF_WIDTH_M, Roof},
};
use timefly_landmarks::geometry::{Builder, coloured_mesh};

const STEEL: [u8; 3] = [158, 163, 166];
const DARK: [u8; 3] = [34, 36, 39];
const TREAD: [u8; 3] = [112, 116, 120];
const GROOVE: [u8; 3] = [70, 74, 78];
const YELLOW: [u8; 3] = [236, 190, 32];
const GLASS: [u8; 3] = [186, 214, 218];
const ORANGE: [u8; 3] = [232, 98, 28];
const CONCRETE: [u8; 3] = [156, 152, 144];

/// How deep a step's tread is (m).
pub(super) const TREAD_M: f32 = 0.4;
/// Half the width of a step.
const STEP_HALF_M: f32 = 0.5;
/// The level plate people step onto at each end is this long (m).
const PLATE_M: f32 = 1.1;
/// The steps slide just under the plates by this (m).
const UNDER_M: f32 = 0.015;
/// The plates stand this far over the ground or pavement (m).
const OVER_GROUND_M: f32 = 0.02;
/// A ramp this long leads from each plate down to the bare ground, which lies this far under a
/// pavement (m). Where there is a pavement it hides the ramp.
const APRON_M: f32 = 1.6;
const PAVED_M: f32 = 0.4;
/// The handrail's height over the steps (m), and the roof's.
const RAIL_M: f32 = 0.95;
const ROOF_M: f32 = 2.7;
/// The casing reaches this far into the ground (m).
const BURIED_M: f32 = 1.2;
/// An escalator is refused where the ground between its ends would lift it higher than this (m).
const MOST_RAISED_M: f32 = 1.2;

/// A flight of steps, from the edge of its lower plate.
pub(super) struct Steps {
    pub(super) mesh: Mesh,
    /// The lower plate's edge, from the flight's foot.
    pub(super) from: Vec3,
    /// What one step's length along the flight moves them by.
    pub(super) pitch: Vec3,
}

/// A flight's fixed parts and steps, placed from its foot (region-local, at no height).
pub(super) struct Built {
    pub(super) frame: Mesh,
    pub(super) glass: Mesh,
    /// What the fly hits (region-local).
    pub(super) solids: Vec<Obstacle>,
    pub(super) steps: Steps,
}

/// A flight's line: it runs level over a plate at each end and climbs evenly between.
struct Course {
    /// Along the flight and to its right.
    way: Vec3,
    right: Vec3,
    /// Each corner's distance along the flight and height (m).
    corners: [Vec2; 4],
}

impl Course {
    /// Fitted to the ground, so none of it lies under the ground. `None` where the ground is
    /// too level or too steep, or bulges between the ends.
    fn fit(foot: DVec2, top: DVec2, ground: impl Fn(DVec2) -> f32) -> Option<(Course, f32)> {
        let along = (top - foot).normalize();
        let length = foot.distance(top) as f32;
        let samples = (length / 0.5).ceil() as usize;
        // The highest ground across the flight, and the lowest.
        let across: Vec<_> = (0..=samples)
            .map(|k| {
                let x = length * k as f32 / samples as f32;
                let heights = [-1., 0., 1.].map(|side| {
                    ground(foot + along * f64::from(x) + along.perp() * (side * HALF_WIDTH_M))
                });
                let high = heights.into_iter().fold(f32::MIN, f32::max);
                (x, high, heights.into_iter().fold(f32::MAX, f32::min))
            })
            .collect();
        let end = |from: f32, to: f32| {
            let on = across.iter().filter(|a| (from..=to).contains(&a.0));
            on.map(|a| a.1).fold(f32::MIN, f32::max)
        };
        let edge = length - PLATE_M;
        let (low, high) = (end(0., PLATE_M + 0.5), end(edge - 0.5, length));
        if !CLIMBS.contains(&((high - low) / length)) {
            return None;
        }
        let mut course = Course {
            way: Vec3::new(along.x as f32, 0., along.y as f32),
            right: Vec3::new(-along.y as f32, 0., along.x as f32),
            corners: [
                Vec2::new(0., low),
                Vec2::new(PLATE_M, low),
                Vec2::new(edge, high),
                Vec2::new(length, high),
            ],
        };
        let raise = across.iter().map(|&(x, high, _)| high - course.level(x));
        let raise = raise.fold(0., f32::max);
        if raise > MOST_RAISED_M {
            return None;
        }
        // A tread is level, so its back lies a step's rise under the climb.
        let raise = raise + TREAD_M * course.slope();
        for c in &mut course.corners {
            c.y += raise + OVER_GROUND_M;
        }
        let depth = across.iter().map(|&(x, _, low)| course.level(x) - low);
        let depth = depth.fold(0., f32::max) + BURIED_M;
        Some((course, depth))
    }

    /// The height (m) people stand at `x` along it.
    fn level(&self, x: f32) -> f32 {
        let [_, a, b, _] = self.corners;
        a.y + (b.y - a.y) * ((x - a.x) / (b.x - a.x)).clamp(0., 1.)
    }

    /// The climb's rise over its run.
    fn slope(&self) -> f32 {
        let climb = self.corners[2] - self.corners[1];
        climb.y / climb.x
    }

    fn at(&self, side: f32, x: f32, y: f32) -> Vec3 {
        self.right * side + self.way * x + Vec3::Y * y
    }

    /// The ramps from the plates' outer edges down to the ground beyond, each as its two ends in
    /// the order of the course. There is none where the ground beyond is water.
    fn aprons(&self, foot: DVec2, ground: impl Fn(DVec2) -> f32) -> Vec<[Vec2; 2]> {
        let [start, .., end] = self.corners;
        let down = |edge: Vec2, x: f32| {
            let beyond = [-1., 0., 1.].map(|side| {
                let q = self.at(side * HALF_WIDTH_M as f32, x, 0.).as_dvec3().xz();
                ground(foot + q)
            });
            let lowest = beyond.into_iter().fold(f32::INFINITY, f32::min) - PAVED_M;
            let dry = beyond.iter().all(|y| y.is_finite());
            dry.then_some(Vec2::new(x, lowest.min(edge.y)))
        };
        let before = down(start, -APRON_M).map(|p| [p, start]);
        let after = down(end, end.x + APRON_M).map(|p| [end, p]);
        before.into_iter().chain(after).collect()
    }

    /// A band following the course between two sides, its top `up` over it and `deep` thick.
    fn band(&self, b: &mut Builder, sides: [f32; 2], up: f32, deep: f32) {
        self.strip(b, &self.corners, sides, up, deep);
    }

    /// A band like [`Self::band`] along other `corners`.
    fn strip(&self, b: &mut Builder, corners: &[Vec2], sides: [f32; 2], up: f32, deep: f32) {
        let mut points = Vec::new();
        for c in corners {
            for y in [c.y + up, c.y + up - deep] {
                points.extend(sides.map(|s| self.at(s, c.x, y)));
            }
        }
        // Each corner's points: the top's left and right, then the bottom's.
        let last = points.len() - 4;
        let mut faces = vec![[0, 2, 3], [0, 3, 1]];
        faces.extend([[0, 1, 3], [0, 3, 2]].map(|f| f.map(|i| last + i)));
        for i in (0..last).step_by(4) {
            let mut quad = |a: usize, b: usize| {
                faces.push([i + a, i + b, i + b + 4]);
                faces.push([i + a, i + b + 4, i + a + 4]);
            };
            quad(0, 1);
            quad(1, 3);
            quad(3, 2);
            quad(2, 0);
        }
        b.add(&points, &faces);
    }

    /// The same band as the fly hits it.
    fn solid(&self, foot: DVec2, sides: [f32; 2], up: f32, deep: f32) -> Vec<Obstacle> {
        self.solid_strip(foot, &self.corners, sides, up, deep)
    }

    fn solid_strip(
        &self,
        foot: DVec2,
        corners: &[Vec2],
        sides: [f32; 2],
        up: f32,
        deep: f32,
    ) -> Vec<Obstacle> {
        let origin = DVec3::new(foot.x, 0., foot.y).as_vec3();
        let at = |side: f32, c: Vec2| origin + self.at(side, c.x, c.y + up);
        let bottom = SlabBottom::Depth(deep);
        corners
            .windows(2)
            .flat_map(|c| {
                let [a, b] = sides.map(|s| at(s, c[0]));
                let [d, e] = sides.map(|s| at(s, c[1]));
                [[a, b, e], [a, e, d]].map(|top| Obstacle::Slab { top, bottom })
            })
            .collect()
    }

    fn handrail(&self, b: &mut Builder, side: f32) {
        let [foot, a, c, top] = self.corners;
        let path = [
            foot + Vec2::new(0.22, 0.16),
            foot + Vec2::new(0.06, 0.42),
            foot + Vec2::new(0.08, 0.74),
            foot + Vec2::new(0.28, RAIL_M),
            a + Vec2::Y * RAIL_M,
            c + Vec2::Y * RAIL_M,
            top + Vec2::new(-0.28, RAIL_M),
            top + Vec2::new(-0.08, 0.74),
            top + Vec2::new(-0.06, 0.42),
            top + Vec2::new(-0.22, 0.16),
        ];
        for p in path.windows(2) {
            let [p, q] = [p[0], p[1]].map(|p| self.at(side, p.x, p.y));
            b.prism(p, q, 0.045);
        }
    }

    /// The steps from the lower plate's edge, as they stand at the start of a pitch. One more
    /// waits under the lower plate, and the last slides in under the upper one.
    fn steps(&self) -> Steps {
        let (mut tread, mut groove, mut yellow) =
            (Builder::default(), Builder::default(), Builder::default());
        let rise = TREAD_M * self.slope();
        let run = self.corners[2].x - self.corners[1].x;
        let count = (run / TREAD_M).floor() as i32;
        let quad = |b: &mut Builder, sides: [f32; 2], from: Vec2, to: Vec2| {
            let [l, r] = sides;
            let p = [(l, from), (r, from), (r, to), (l, to)];
            let p = p.map(|(s, v)| self.at(s, v.x, v.y));
            b.add(&p, &[[0, 1, 2], [0, 2, 3]]);
        };
        let whole = [-STEP_HALF_M, STEP_HALF_M];
        for k in -1..count {
            let front = Vec2::new(k as f32 * TREAD_M, k as f32 * rise - UNDER_M);
            let back = front + Vec2::X * TREAD_M;
            quad(&mut groove, whole, front - Vec2::Y * (rise + 0.02), front);
            quad(&mut tread, whole, front, back);
            // The painted edges, and the dark grooves between.
            let lift = Vec2::Y * 0.004;
            quad(
                &mut yellow,
                whole,
                front + lift,
                front + lift + Vec2::X * 0.045,
            );
            for side in [-1., 1.] {
                let mut edge = [side * STEP_HALF_M, side * (STEP_HALF_M - 0.04)];
                edge.sort_by(f32::total_cmp);
                quad(&mut yellow, edge, front + lift, back + lift);
            }
            for i in 0..8 {
                let middle = -0.4 + 0.8 * i as f32 / 7.;
                let from = front + lift + Vec2::X * 0.06;
                quad(
                    &mut groove,
                    [middle - 0.02, middle + 0.02],
                    from,
                    back + lift,
                );
            }
        }
        let [_, a, ..] = self.corners;
        Steps {
            mesh: coloured_mesh([(tread, TREAD), (groove, GROOVE), (yellow, YELLOW)]),
            from: self.at(0., a.x, a.y),
            pitch: self.at(0., TREAD_M, rise),
        }
    }
}

/// The flight from `foot` to `top`, or `None` where the ground there carries none.
pub(super) fn build(
    foot: DVec2,
    top: DVec2,
    roof: Roof,
    ground: impl Fn(DVec2) -> f32,
) -> Option<Built> {
    let (course, depth) = Course::fit(foot, top, &ground)?;
    let half = HALF_WIDTH_M as f32;
    let (mut steel, mut dark, mut glass, mut orange) = (
        Builder::default(),
        Builder::default(),
        Builder::default(),
        Builder::default(),
    );
    let mut solids = course.solid(foot, [-half, half], 0., depth);
    // The casing under the steps, and the skirting and glass on either side of them.
    course.band(&mut steel, [-half, half], -0.45, (depth - 0.45).max(0.1));
    let mut concrete = Builder::default();
    for ramp in course.aprons(foot, &ground) {
        course.strip(&mut concrete, &ramp, [-half, half], 0., BURIED_M);
        solids.extend(course.solid_strip(foot, &ramp, [-half, half], 0., BURIED_M));
    }
    for side in [-1., 1.] {
        let mut skirt = [side * half, side * (STEP_HALF_M + 0.005)];
        skirt.sort_by(f32::total_cmp);
        course.band(&mut steel, skirt, 0.12, 0.6);
        solids.extend(course.solid(foot, skirt, RAIL_M, RAIL_M));
        let pane = side * (STEP_HALF_M + 0.13);
        course.band(
            &mut glass,
            [pane - 0.012, pane + 0.012],
            RAIL_M,
            RAIL_M - 0.1,
        );
        course.handrail(&mut dark, pane);
    }
    // The plates over the ends of the steps. The upper one covers the last step's travel.
    let [start, a, b, end] = course.corners;
    let rise = TREAD_M * course.slope();
    let mut plate = |from: Vec2, to: Vec2, thick: f32| {
        let size = Vec3::new(2. * STEP_HALF_M + 0.01, thick, to.x - from.x);
        let middle = course.at(0., (from.x + to.x) / 2., from.y - thick / 2.);
        let turn = Quat::from_rotation_arc(Vec3::Z, course.way);
        steel.cuboid(middle, size, turn);
        dark.cuboid(
            course.at(0., (from.x + to.x) / 2., from.y + 0.003),
            Vec3::new(size.x - 0.12, 0.004, size.z - 0.16),
            turn,
        );
    };
    plate(start, a + Vec2::X * 0.02, 0.012);
    plate(b - Vec2::X * (TREAD_M + 0.02), end, rise + 0.03);
    if roof != Roof::Open {
        let cover = if roof == Roof::Orange {
            &mut orange
        } else {
            &mut glass
        };
        let sides = [-half - 0.35, half + 0.35];
        course.band(cover, sides, ROOF_M, 0.08);
        solids.extend(course.solid(foot, sides, ROOF_M, 0.08));
        let bays = (end.x / 4.).ceil();
        for i in 0..=bays as usize {
            let x = 0.3 + (end.x - 0.6) * i as f32 / bays;
            let y = course.level(x);
            for side in [-1., 1.] {
                let s = side * (half - 0.05);
                steel.prism(
                    course.at(s, x, y),
                    course.at(s, x, y + ROOF_M - 0.04),
                    0.045,
                );
            }
        }
    }
    Some(Built {
        frame: coloured_mesh([
            (steel, STEEL),
            (dark, DARK),
            (orange, ORANGE),
            (concrete, CONCRETE),
        ]),
        glass: coloured_mesh([(glass, GLASS)]),
        solids,
        steps: course.steps(),
    })
}
