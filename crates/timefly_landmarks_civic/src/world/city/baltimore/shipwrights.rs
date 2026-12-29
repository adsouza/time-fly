//! What a yard for wooden ships is made of, for the marine railways of Baltimore: a railway down
//! into the water, a schooner hauled out on it, and the timber, tar and oakum round her.
use super::*;
use crate::world::intrepid::hulls::{Station, hull};
use timefly_geom::caulkers::{Caulker, Era, KETTLE_M, SEAM_M, Task};
use timefly_geom::people::roll;

pub(super) const PLANKS: Colour = [150, 134, 112];
pub(super) const WET: Colour = [98, 82, 64];
pub(super) const TAR: Colour = [58, 50, 44];
pub(super) const FRESH: Colour = [186, 152, 104];
const HULL: Colour = [164, 122, 78];
const BOTTOM: Colour = [122, 84, 58];
const WALE: Colour = [52, 48, 46];
const DECK: Colour = [190, 164, 122];
const ROPE: Colour = [110, 96, 74];
const CANVAS: Colour = [222, 214, 192];
const OAKUM: Colour = [172, 146, 96];
const IRON: Colour = [66, 62, 60];

/// The colour for planking of `c`, a shade off it: a model's finishes may not share a colour.
pub(super) const fn planked([r, g, b]: Colour) -> Colour {
    [r + 1, g + 1, b + 1]
}

/// A round timber whose sawn ends show.
pub(super) fn capped(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
    s.beam(c, a, b, r);
    s.m.part(c).prism(a, b, r);
}

/// Piles from `a` to `b` along a wharf's edge, about `gap` apart and a little higher than its
/// `top`.
pub(super) fn piles(s: &mut Site, [a, b]: [Vec2; 2], gap: f32, top: f32) {
    let n = ((b - a).length() / gap) as usize;
    for k in 0..n {
        let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
        s.block(TAR, [p.x, p.y, 0.36, 0.36], -3., top + 0.7);
    }
}

/// A marine railway: rails that run from `head` toward `+z`, `long` metres, and fall by `fall` a
/// metre from the height `top`.
pub(super) struct Railway {
    pub x: f32,
    pub head: f32,
    pub long: f32,
    pub top: f32,
    pub fall: f32,
    pub gauge: f32,
}

impl Railway {
    pub(super) fn rail(&self, z: f32) -> f32 {
        self.top - (z - self.head) * self.fall
    }

    pub(super) fn draw(&self, s: &mut Site) {
        let at = |x: f32, z: f32| Vec3::new(x, self.rail(z), z);
        let [from, to] = [self.head, self.head + self.long];
        for x in [self.x - self.gauge / 2., self.x + self.gauge / 2.] {
            s.beam(WET, at(x, from), at(x, to), 0.28);
            let up = Vec3::Y * 0.34;
            s.rod(DARK, at(x, from) + up, at(x, to) + up, 0.07);
        }
        let sleepers = s.steps((self.long / 1.8) as usize, (self.long / 3.6) as usize, 0);
        for k in 0..sleepers {
            let z = from + 0.6 + (self.long - 1.) * k as f32 / sleepers as f32;
            let p = at(self.x, z) - Vec3::Y * 0.36;
            let size = Vec3::new(self.gauge + 3.6, 0.28, 0.3);
            s.m.part(WET).cuboid(p, size, Quat::IDENTITY);
        }
    }

    /// The cradle that carries a ship from `z[0]` down to `z[1]`: its blocks stand higher toward
    /// the water, so that her keel lies level at the height returned.
    pub(super) fn cradle(&self, s: &mut Site, z: [f32; 2], wide: f32) -> f32 {
        let keel = self.rail(z[0]) + 1.2;
        for side in [-1., 1.] {
            let x = self.x + side * self.gauge / 2.;
            let at = |z: f32| Vec3::new(x, self.rail(z) + 0.56, z);
            capped(s, PLANKS, at(z[0]), at(z[1]), 0.2);
        }
        let n = s.steps(6, 6, 3);
        for k in 0..n {
            let z = z[0] + (z[1] - z[0]) * (k as f32 + 0.5) / n as f32;
            let foot = self.rail(z) + 0.7;
            s.block(PLANKS, [self.x, z, wide, 0.5], foot, foot + 0.3);
            s.block(WET, [self.x, z, 0.7, 0.45], foot + 0.3, keel);
        }
        keel
    }
}

/// A wooden vessel, `long` metres on deck, her bow toward `+x` and her keel at the height `keel`.
pub(super) struct Vessel {
    pub long: f32,
    pub half_beam: f32,
    /// From her keel to her rail amidships.
    pub depth: f32,
    /// Where her masts step, from -1 at the stern to 1 at the bow, and their heights over the rail.
    pub masts: &'static [(f32, f32)],
}

impl Vessel {
    /// The heights over the keel and the half widths of her side at `t`, -1 at the stern to 1 at
    /// the bow, from the keel up to the rail.
    fn lines(&self, t: f32) -> [[f32; 2]; 5] {
        let (fore, aft) = (t.max(0.), (-t).max(0.));
        let low = (1. - fore.powf(1.7)) * (1. - 0.97 * aft.powf(1.9));
        let mid = (1. - fore.powf(2.3)) * (1. - 0.75 * aft.powf(3.));
        let high = (1. - fore.powf(3.2)) * (1. - 0.34 * aft.powf(3.));
        let sheer = 0.2 * self.depth * (1.1 * fore * fore + 0.7 * aft * aft);
        // Her forefoot is cut away, and her keel runs straight to the sternpost.
        let cut = 0.42 * self.depth * ((t - 0.8).max(0.) / 0.2).powi(2);
        let (d, b) = (self.depth, self.half_beam);
        [
            [cut, 0.14],
            [(0.2 * d).max(cut + 0.05), (0.56 * b * low).max(0.15)],
            [0.46 * d, (0.92 * b * mid).max(0.17)],
            [0.74 * d + sheer, (b * high).max(0.2)],
            [d + sheer, (0.98 * b * high).max(0.22)],
        ]
    }

    /// Half her width at `t` and at the height `up` over her keel.
    pub(super) fn half_width(&self, t: f32, up: f32) -> f32 {
        let rows = self.lines(t);
        let k = (1..4).find(|&k| up < rows[k][0]).unwrap_or(4);
        let [[y0, w0], [y1, w1]] = [rows[k - 1], rows[k]];
        w0 + (w1 - w0) * ((up - y0) / (y1 - y0)).clamp(0., 1.)
    }

    fn along(&self, t: f32) -> f32 {
        t * self.long / 2.
    }

    pub(super) fn draw(&self, s: &mut Site, keel: f32) {
        let n = s.steps(18, 10, 6);
        let stations: Vec<_> = (0..=n)
            .map(|i| {
                let t = 2. * i as f32 / n as f32 - 1.;
                let rows = self.lines(t).map(|[y, w]| [y + keel, w]);
                Station(self.along(t), rows)
            })
            .collect();
        s.with_finish(Finish::Planking, |s| {
            let strakes = [BOTTOM, BOTTOM, HULL, WALE].map(planked);
            hull(s, 0., &stations, &strakes, planked(DECK));
        });
        let rail = keel + self.depth;
        if s.near() {
            self.seams(s, keel);
            self.fittings(s, &stations, rail);
        }
        self.rig(s, keel);
    }

    /// The seams between her strakes, dark with oakum and pitch where they are finished and pale
    /// with new oakum toward the bow.
    fn seams(&self, s: &mut Site, keel: f32) {
        if !s.full() {
            return;
        }
        for side in [-1., 1.] {
            for row in 1..9 {
                let up = |t: f32| {
                    let rows = self.lines(t);
                    rows[0][0] + (rows[3][0] - rows[0][0]) * row as f32 / 9.
                };
                let at = |t: f32| {
                    let w = self.half_width(t, up(t)) + 0.012;
                    Vec3::new(self.along(t), keel + up(t), side * w)
                };
                for k in 0..12 {
                    let t = |k: usize| -0.94 + 1.86 * k as f32 / 12.;
                    let colour = if k > 7 { OAKUM } else { TAR };
                    s.rod(colour, at(t(k)), at(t(k + 1)), 0.022);
                }
            }
        }
    }

    fn fittings(&self, s: &mut Site, stations: &[Station<5>], rail: f32) {
        // A low bulwark, the hatches and the cabin trunk aft.
        for side in [-1., 1.] {
            for w in stations.windows(2) {
                let [p, q] = [&w[0], &w[1]]
                    .map(|k| Vec3::new(k.0, k.1[4][0] + 0.1, side * (k.1[4][1] - 0.1)));
                s.beam(WALE, p, q, 0.15);
            }
        }
        let (l, b) = (self.long, self.half_beam);
        let deck = |t: f32| rail + 0.14 * self.depth * t * t;
        for (t, long, wide, up, c) in [
            (-0.6, 0.13, 0.8, 0.8, CANVAS),
            (-0.08, 0.1, 0.8, 0.45, FRESH),
            (0.42, 0.06, 0.6, 0.4, FRESH),
        ] {
            let y = deck(t);
            s.block(c, [self.along(t), 0., long * l, wide * b], y, y + up);
        }
        // Her rudder.
        let keel = rail - self.depth;
        let blade = [-l / 2. - 0.35, 0., 0.7, 0.16];
        s.block(BOTTOM, blade, keel + 0.1, rail - self.depth * 0.25);
        s.beam(
            WALE,
            Vec3::new(l / 2., rail - 0.5 * self.depth, 0.),
            Vec3::new(l / 2. + 0.5, rail + 0.26 * self.depth, 0.),
            0.16,
        );
    }

    fn rig(&self, s: &mut Site, keel: f32) {
        let rail = keel + self.depth;
        let bow = Vec3::new(self.long / 2. - 0.4, rail + 0.24 * self.depth, 0.);
        let tip = bow + Vec3::new(0.24, 0.07, 0.) * self.long;
        let thick = 0.0075 * self.long;
        s.beam(FRESH, bow - Vec3::X * 2., tip, thick);
        // Her masts rake aft, more and more toward the stern.
        let mast = |i: usize, up: f32| {
            let (t, high) = self.masts[i];
            let rake = 0.05 + 0.03 * i as f32;
            Vec3::new(self.along(t) - rake * up * high, rail + up * high, 0.)
        };
        for (i, &(t, high)) in self.masts.iter().enumerate() {
            s.beam(FRESH, mast(i, -0.05), mast(i, 0.72), thick * 1.1);
            s.beam(FRESH, mast(i, 0.68), mast(i, 1.), thick * 0.6);
            if !s.near() {
                continue;
            }
            // The sail lies furled between its boom and gaff.
            let next = self.masts.get(i + 1).map_or(-1.02, |m| m.0 + 0.06);
            let end = Vec3::new(self.along(next), rail + 2.5, 0.);
            let foot = mast(i, 2. / high) - Vec3::X * 0.3;
            capped(s, FRESH, foot, end, thick * 0.55);
            let lift = Vec3::Y * 0.32;
            let inboard = foot.lerp(end, 0.93) + lift;
            capped(s, CANVAS, foot + lift, inboard, 0.24);
            capped(
                s,
                FRESH,
                foot + lift * 1.9,
                inboard + lift * 0.9,
                thick * 0.45,
            );
            let shrouds = s.steps(3, 2, 0);
            for side in [-1., 1.] {
                for k in 0..shrouds {
                    let t = t - 0.03 - 0.045 * k as f32;
                    let at = Vec3::new(self.along(t), rail + 0.3, side * self.half_width(t, 9.));
                    s.rod(ROPE, at, mast(i, 0.69), 0.03);
                }
            }
        }
        if s.near() {
            let stem = Vec3::new(self.long / 2., keel + 0.55 * self.depth, 0.);
            s.rod(ROPE, tip, stem, 0.035);
            s.rod(ROPE, tip, mast(0, 0.98), 0.03);
            s.rod(ROPE, bow.lerp(tip, 0.3), mast(0, 0.7), 0.03);
            for i in 1..self.masts.len() {
                s.rod(ROPE, mast(i - 1, 0.7), mast(i, 0.97), 0.03);
            }
        }
    }

    /// Shores from the ground at `ground` to the turn of her bilge, and planks on trestles along
    /// each side for the caulkers, with two short ones by her stem.
    pub(super) fn stage(&self, s: &mut Site, keel: f32, ground: f32) {
        if !s.near() {
            return;
        }
        let up = 0.52 * self.depth;
        let stage = keel + self.stage_m();
        for side in [-1., 1.] {
            for t in [-0.6, -0.2, 0.2, 0.55] {
                let wide = self.half_width(t, up);
                let head = Vec3::new(self.along(t), keel + up, side * (wide + 0.02));
                let foot = Vec3::new(head.x, ground, side * (self.half_beam + 2.6));
                s.beam(WET, foot, head, 0.11);
            }
            // The planks follow her side.
            let ways = [
                [-0.72, -0.46],
                [-0.46, -0.12],
                [-0.12, 0.2],
                [0.2, 0.46],
                [0.46, 0.7],
            ];
            let up = stage - keel;
            for [from, to] in ways {
                let end = |t: f32| Vec2::new(self.along(t), side * self.stands_at(t, up));
                trestles(s, [end(from), end(to)], [ground, stage]);
            }
            let end = |t: f32| Vec2::new(self.along(t), side * self.kneels_at(up));
            trestles(s, [end(0.78), end(0.94)], [ground, stage]);
        }
    }

    /// How far off her middle line someone stands who caulks at `t`, on planks `up` over her keel.
    fn stands_at(&self, t: f32, up: f32) -> f32 {
        self.half_width(t, up + 1.31) + SEAM_M
    }

    /// How high over her keel the caulkers' planks are, for the turn of her bilge to be before
    /// their breasts.
    fn stage_m(&self) -> f32 {
        0.46 * self.depth - 1.2
    }

    /// How far off her middle line someone on one knee by her stem is, on planks `up` over her
    /// keel.
    fn kneels_at(&self, up: f32) -> f32 {
        self.half_width(STEM, up + 0.86) + SEAM_M
    }

    /// Those who caulk her seams in `era`, `gang` of them along each side of her, and one on a
    /// knee on each side of her stem.
    pub(super) fn caulkers(&self, keel: f32, era: Era, gang: usize) -> Vec<Caulker> {
        let stage = self.stage_m();
        let one = |side: f32, t: f32, task, seed| Caulker {
            feet: Vec3::new(self.along(t), keel + stage, 0.),
            // Facing her side.
            yaw: side * PI / 2.,
            task,
            era,
            seed,
        };
        let mut crew = Vec::new();
        for (row, side) in [(1, -1.), (2, 1.)] {
            for k in 0..gang {
                let seed = 100 * row + k as u64;
                let jog = 0.4 * (roll(seed, 7) - 0.5);
                let t = -0.62 + 1.24 * (k as f32 + 0.5 + jog) / gang as f32;
                let mut hand = one(side, t, Task::Caulk, seed);
                hand.feet.z = side * (self.half_width(t, stage + hand.seam_m()) + SEAM_M);
                crew.push(hand);
            }
            let mut low = one(side, STEM, Task::Kneel, 100 * row + 50);
            low.feet.z = side * self.kneels_at(stage);
            crew.push(low);
        }
        crew
    }
}

/// Where along her the kneeling caulkers work, by her stem.
const STEM: f32 = 0.86;

/// A plank from `a` to `b` on two trestles, from the ground up to its top.
fn trestles(s: &mut Site, [a, b]: [Vec2; 2], [ground, stage]: [f32; 2]) {
    let way = (b - a).normalize();
    let lap = way * 0.12;
    s.strip(FRESH, [a - lap, b + lap], [stage - 0.08, stage], 0.9);
    for p in [a + way * 0.3, b - way * 0.3] {
        for w in [-0.4, 0.4] {
            let out = way.perp() * w;
            let [top, foot] = [
                point(p + out * 0.6, stage - 0.08),
                point(p + out * 1.3, ground),
            ];
            s.rod(WET, foot, top, 0.06);
        }
    }
}

/// Planks or squared logs in a pile, `[x, z, l, w]`, `rows` high from `y`.
pub(super) fn timber(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, rows: usize) {
    s.with_finish(Finish::Planking, |s| {
        for row in 0..rows {
            let y = y + 0.42 * row as f32;
            let shift = [0., 0.3, -0.2][row % 3];
            let colour = planked([FRESH, PLANKS][row % 2]);
            s.block(
                colour,
                [x + shift, z, l - 0.3 * row as f32, w - 0.12 * row as f32],
                y + 0.06,
                y + 0.42,
            );
        }
    });
}

/// A kettle of pitch on its fire at `at`, with barrels and a bale of oakum by it.
pub(super) fn pitch_kettle(s: &mut Site, at: [f32; 2], y: f32) {
    if !s.near() {
        return;
    }
    s.set_down(at, 0., |s| {
        s.ring([112, 104, 96], Vec2::ZERO, [0.42, 0.7], y, y + 0.3);
        s.turn(
            IRON,
            [0., 0.],
            &[
                (0.3, y + 0.35),
                (0.52, y + 0.6),
                (0.55, y + 0.95),
                (0.5, y + 1.),
            ],
        );
        s.turn(TAR, [0., 0.], &[(0.46, y + 0.9), (0.46, y + 1.01)]);
        for (x, z) in [(1.7, -0.5), (2.3, 0.3), (1.6, 0.5)] {
            let staves = [(0.26, y), (0.34, y + 0.42), (0.26, y + 0.86)];
            s.turn(PLANKS, [x, z], &staves);
        }
        s.block(OAKUM, [-1.7, 0.3, 0.9, 0.7], y, y + 0.6);
        s.block(OAKUM, [-1.6, -0.5, 0.7, 0.6], y, y + 0.45);
    });
}

/// Those round a [`pitch_kettle`] at `at` in `era`: one who stirs it, and one who rolls oakum
/// beside it.
pub(super) fn kettle_hands([x, z]: [f32; 2], y: f32, era: Era, seed: u64) -> [Caulker; 2] {
    let one = |feet, yaw, task, seed| Caulker {
        feet,
        yaw,
        task,
        era,
        seed,
    };
    let stir = Vec3::new(x, y, z - KETTLE_M);
    let bale = Vec3::new(x - 1.7, y, z + 1.6);
    [
        one(stir, -PI / 2., Task::Stir, seed),
        one(bale, 1.1, Task::Roll, seed + 1),
    ]
}

/// A plain shed of upright boards, `[l, w]`, with a door toward `+z` and its ridge along `x`.
pub(super) fn shed(s: &mut Site, [l, w]: [f32; 2], y: f32, [eaves, rise]: [f32; 2], walls: Walls) {
    let Walls(finish, wall, roof) = walls;
    s.with_finish(finish, |s| {
        s.block(wall, [0., 0., l, w], y, y + eaves);
        s.taper(wall, [0., 0., l, w], y + eaves, y + eaves + rise, [l, 0.05]);
    });
    for side in [-1., 1.] {
        let eave = Vec3::new(0., y + eaves - 0.12, side * (w / 2. + 0.4));
        let ridge = Vec3::new(0., y + eaves + rise + 0.12, 0.);
        let half = Vec3::X * (l / 2. + 0.35);
        let slope = [eave - half, eave + half, ridge + half, ridge - half];
        face(s.m.part(roof), &slope, Vec3::new(0., 1., side));
        let under = slope.map(|p| p - Vec3::Y * 0.12);
        face(s.m.part(roof), &under, Vec3::new(0., -1., -side));
    }
    if s.near() {
        s.block(WALE, [-0.1 * l, w / 2., 2.4, 0.16], y, y + 2.5);
        for x in [-0.36, 0.2, 0.36] {
            s.block(DARK, [x * l, w / 2., 0.9, 0.1], y + 1.1, y + 2.2);
        }
    }
}

/// A shed's walls and roof: the finish and colour of the walls, and the colour of the roof.
pub(super) struct Walls(pub Finish, pub Colour, pub Colour);
