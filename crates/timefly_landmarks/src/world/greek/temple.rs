//! A temple in its ring of columns, whole or in ruins.
//!
//! Local `+x` points out of the front door. The columns of the ring count round from the front's
//! corner at `-z`: along the front to `+z`, down that flank, along the back and up the other flank.
use super::super::super::parts::slab;
use super::*;

/// How far each step of the platform stands out from the one above.
const TREAD_M: f32 = 0.45;
/// The top of the lowest step, which clears the ground.
const FIRST_STEP_M: f32 = 0.64;

#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Temple {
    /// The top step, length by width.
    pub floor: [f32; 2],
    /// Columns along a flank and across the front, each counting the corners.
    pub columns: [usize; 2],
    pub radius: f32,
    pub height: f32,
    pub order: Order,
    /// Steps up to the floor, and how high each is.
    pub steps: (usize, f32),
    /// The walls' ends (`[back, front]`, their porches included), half their width and thickness.
    pub walls: ([f32; 2], f32, f32),
    /// How deep the back and front porches are.
    pub porches: [f32; 2],
    /// The beams and frieze over the columns, and the rise of the gables.
    pub entablature: f32,
    pub rise: f32,
    pub tile: Colour,
}

/// How a whole temple is finished.
#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Dress {
    /// Each column of the ring's colour.
    pub columns: fn(usize) -> Colour,
    /// Whether the doors stand folded back.
    pub open: bool,
    /// Whether the ornaments on the roof are gilded.
    pub gilt: bool,
}

/// Marble, or stucco like marble, with its doors shut.
pub(in crate::world) const PLAIN: Dress = Dress {
    columns: |_| MARBLE,
    open: false,
    gilt: false,
};

/// What is left of a temple.
#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Ruin<'a> {
    /// Columns of the ring standing to their capitals.
    pub whole: &'a [usize],
    /// Columns broken off, with the share that is left.
    pub broken: &'a [(usize, f32)],
    /// The share left of all the others: 0 leaves none.
    pub stumps: f32,
    /// Whether neighbours that stand whole still carry their beam.
    pub beams: bool,
    /// How high the walls still stand, on average.
    pub walls: f32,
    /// Flank columns lying where they fell.
    pub fallen: &'a [usize],
}

impl Temple {
    pub(in crate::world) fn floor_m(&self) -> f32 {
        FIRST_STEP_M.max(self.steps.0 as f32 * self.steps.1)
    }
    /// The columns' heads, under the beams.
    pub(in crate::world) fn head_m(&self) -> f32 {
        self.floor_m() + self.height
    }
    pub(in crate::world) fn eaves_m(&self) -> f32 {
        self.head_m() + self.entablature
    }

    /// Where the ring's corner columns stand, from the front's at `-z` round by its other one.
    fn corners(&self) -> [Vec2; 4] {
        let half = Vec2::from(self.floor) * 0.5 - Vec2::splat(self.radius * 1.12);
        [(1., -1.), (1., 1.), (-1., 1.), (-1., -1.)].map(|(x, z)| half * Vec2::new(x, z))
    }

    /// Where the ring's columns stand.
    pub(in crate::world) fn ring(&self) -> Vec<Vec2> {
        let [long, wide] = self.columns.map(|n| n - 1);
        let corner = self.corners();
        let mut ring = Vec::new();
        for (side, bays) in [wide, long, wide, long].into_iter().enumerate() {
            for i in 0..bays {
                ring.push(corner[side].lerp(corner[(side + 1) % 4], i as f32 / bays as f32));
            }
        }
        ring
    }

    pub(in crate::world) fn platform(&self, s: &mut Site, c: Colour) {
        let (n, step) = self.steps;
        let [l, w] = self.floor;
        s.with_finish(Finish::Stone, |s| {
            let mut lo = 0.;
            for i in 0..n {
                let out = 2. * TREAD_M * (n - 1 - i) as f32;
                let hi = FIRST_STEP_M.max(step * (i + 1) as f32) + 0.01 * i as f32;
                let hi = if i + 1 == n { self.floor_m() } else { hi };
                if hi > lo {
                    s.block(c, [0., 0., l + out, w + out], lo, hi);
                    lo = hi;
                }
            }
        });
    }

    fn beam(&self, s: &mut Site, c: Colour, a: Vec2, b: Vec2, painted: bool) {
        let head = self.head_m();
        let frieze = head + 0.42 * self.entablature;
        let top = self.eaves_m() - 0.14 * self.entablature;
        let mid = (a + b) * 0.5;
        let span = (a - b).abs() + Vec2::splat(1.7 * self.radius);
        s.block(c, [mid.x, mid.y, span.x, span.y], head, frieze);
        s.block(c, [mid.x, mid.y, span.x - 0.12, span.y - 0.12], frieze, top);
        // Triglyphs over each column and each gap between two.
        if s.full() && self.order == Order::Doric {
            let run = (b - a).length();
            let way = (b - a) / run;
            let bay = self.floor[0] / self.columns[0] as f32;
            let n = (2. * run / bay).round().max(1.) as usize;
            let tone = if painted { PAINT_BLUE } else { c };
            let deep = 1.7 * self.radius + 0.06;
            let width = 0.4 * self.radius * 2.;
            for i in 0..=n {
                let q = a.lerp(b, i as f32 / n as f32);
                let size = way.abs() * width + way.perp().abs() * deep;
                s.m.part(tone).cuboid(
                    point(q, 0.5 * (frieze + top)),
                    Vec3::new(size.x, top - frieze - 0.04, size.y),
                    Quat::IDENTITY,
                );
            }
        }
    }

    /// The walls: two flanks, a back and a front with its door, `height` high.
    pub(in crate::world) fn walls(&self, s: &mut Site, open: bool) {
        let ([back, front], half, thick) = self.walls;
        let (lo, hi) = (self.floor_m(), self.eaves_m() - 0.14 * self.entablature);
        let door = (0.34 * half * 2., lo + 0.72 * (self.head_m() - lo));
        s.with_finish(Finish::Stone, |s| {
            for z in [-half, half] {
                s.block(
                    ASHLAR,
                    [0.5 * (back + front), z, front - back, thick],
                    lo,
                    hi,
                );
            }
            let inner = 2. * half - thick;
            if self.porches[0] > 0. {
                s.block(ASHLAR, [back + self.porches[0], 0., thick, inner], lo, hi);
            }
            let x = front - self.porches[1];
            let side = 0.5 * (inner - door.0);
            for z in [-1., 1.] {
                s.block(ASHLAR, [x, z * 0.5 * (door.0 + side), thick, side], lo, hi);
            }
            s.block(ASHLAR, [x, 0., thick, door.0], door.1, hi);
        });
        let x = front - self.porches[1];
        if !open {
            s.block(BRONZE, [x - 0.1, 0., thick * 0.5, door.0], lo, door.1);
        } else if s.near() {
            // The leaves stand folded back inside.
            for z in [-1., 1.] {
                let leaf = 0.5 * door.0;
                s.block(
                    BRONZE,
                    [x - 0.5 * (thick + leaf), z * 0.52 * door.0, leaf, 0.25],
                    lo,
                    door.1,
                );
            }
        }
        // Two columns between the ends of the walls in each porch.
        for (x, deep) in [(back, self.porches[0]), (front, self.porches[1])] {
            if deep > 2.5 * self.radius {
                let r = 0.86 * self.radius;
                let x = x - x.signum() * r;
                for z in [-1., 1.] {
                    let p = Vec2::new(x, z * half * 0.34);
                    s.order_column(MARBLE, self.order, p, lo, [r, self.height], 1.);
                }
                if s.near() {
                    let beam = [x, 0., 1.6 * r, 2. * half];
                    s.block(MARBLE, beam, self.head_m(), hi);
                }
            }
        }
    }

    /// The gabled roof, on a cornice that ceils the whole temple.
    fn roof(&self, s: &mut Site, gilt: bool) {
        let [l, w] = self.floor;
        let (l, w) = (l + 0.7, w + 0.9);
        let eaves = self.eaves_m();
        s.block(
            MARBLE,
            [0., 0., l, w],
            eaves - 0.14 * self.entablature,
            eaves,
        );
        let ridge = eaves + self.rise;
        let end = 0.5 * l - 1.1 * self.radius;
        let gable = [
            Vec2::new(-0.5 * w, eaves),
            Vec2::new(0.5 * w, eaves),
            Vec2::new(0., ridge),
        ];
        slab(s.m.part(MARBLE), -end, end, &gable);
        if s.near() {
            // Painted red behind the figures.
            let back = gable.map(|p| Vec2::new(p.x * 0.94, eaves + (p.y - eaves) * 0.94));
            slab(s.m.part(PAINT_RED), -end - 0.05, end + 0.05, &back);
        }
        let thick = 0.09 * self.rise + 0.18;
        let half = 0.5 * w + 0.15;
        s.with_finish(Finish::RoofTile, |s| {
            for z in [-1., 1.] {
                let slope = [
                    Vec2::new(z * half, eaves),
                    Vec2::new(0., ridge),
                    Vec2::new(0., ridge + thick),
                    Vec2::new(z * half, eaves + thick),
                ];
                slab(s.m.part(self.tile), -0.5 * l, 0.5 * l, &slope);
            }
        });
        let strips = 10;
        for i in 0..strips {
            let z = w * ((i as f32 + 0.5) / strips as f32 - 0.5);
            let h = self.rise * (1. - (2. * z / w).abs()) + thick;
            s.m.collide(
                Vec3::new(0., eaves + 0.5 * h, z),
                Vec3::new(l, h, w / strips as f32),
            );
        }
        let c = if gilt { GILT } else { MARBLE };
        let size = 0.04 * w + 0.3;
        for x in [-1., 1.] {
            let x = x * (0.5 * l - 0.5 * size);
            s.finial(c, Vec2::new(x, 0.), ridge + thick - 0.1, 1.6 * size);
            if s.near() {
                for z in [-1., 1.] {
                    s.finial(
                        c,
                        Vec2::new(x, z * (half - 0.4 * size)),
                        eaves + thick - 0.05,
                        1.2 * size,
                    );
                }
            }
        }
        if s.full() {
            // The figures of the gables, tallest in the middle.
            for x in [-1., 1.] {
                let x = x * (end + 0.35 * self.radius);
                for i in -5..=5 {
                    let t = i as f32 / 6.;
                    let room = self.rise * (1. - t.abs()) - 0.12;
                    let p = [x, t * 0.5 * w * 0.94];
                    let r = (0.17 * room).clamp(0.12, 0.5);
                    s.roundel(
                        MARBLE,
                        p,
                        &[
                            (r, eaves),
                            (0.72 * r, eaves + 0.55 * room),
                            (0.98 * r, eaves + 0.72 * room),
                            (0.34 * r, eaves + 0.8 * room),
                            (0.42 * r, eaves + 0.88 * room),
                            (0., eaves + 0.97 * room),
                        ],
                    );
                }
            }
        }
    }

    /// The temple whole.
    pub(in crate::world) fn whole(&self, s: &mut Site, dress: &Dress) {
        self.platform(s, ASHLAR);
        let lo = self.floor_m();
        for (i, p) in self.ring().into_iter().enumerate() {
            let c = (dress.columns)(i);
            s.order_column(c, self.order, p, lo, [self.radius, self.height], 1.);
        }
        let corner = self.corners();
        for i in 0..4 {
            self.beam(s, MARBLE, corner[i], corner[(i + 1) % 4], true);
        }
        self.walls(s, dress.open);
        self.roof(s, dress.gilt);
    }

    pub(in crate::world) fn ruin(&self, s: &mut Site, left: &Ruin) {
        self.platform(s, RUBBLE);
        let ring = self.ring();
        let lo = self.floor_m();
        let share = |i: usize| {
            if left.whole.contains(&i) {
                return 1.;
            }
            match left.broken.iter().find(|(j, _)| *j == i) {
                Some((_, share)) => *share,
                None if left.stumps > 0. => left.stumps * (0.4 + 1.2 * spread(i)),
                None => 0.,
            }
        };
        for (i, p) in ring.iter().enumerate() {
            let share = share(i);
            if share > 0. {
                s.order_column(WORN, self.order, *p, lo, [self.radius, self.height], share);
            }
            let j = (i + 1) % ring.len();
            if left.beams && left.whole.contains(&i) && left.whole.contains(&j) {
                self.beam(s, WORN, *p, ring[j], false);
            }
        }
        if left.walls > 0. {
            let ([back, front], half, thick) = self.walls;
            s.with_finish(Finish::Stone, |s| {
                for z in [-half, half] {
                    let wall = [0.5 * (back + front), z, front - back, thick];
                    s.broken(RUBBLE, wall, lo, left.walls);
                }
                for x in [back + self.porches[0], front - self.porches[1]] {
                    s.broken(
                        RUBBLE,
                        [x, 0., thick, 2. * half - thick],
                        lo,
                        left.walls * 0.7,
                    );
                }
            });
        }
        let edge = 0.5 * self.floor[1] + TREAD_M * (self.steps.0 as f32 - 1.) + 0.4;
        for &i in left.fallen {
            let p = ring[i];
            let side = p.y.signum();
            let drums = (0.72 * self.height / (1.4 * self.radius)) as usize;
            s.fallen(
                WORN,
                Vec2::new(p.x, side * edge),
                Vec2::Y * side,
                0.55,
                self.radius,
                drums,
            );
        }
    }
}

impl Site<'_> {
    /// A palmette, or a figure, on the point of a gable or a round roof.
    pub(in crate::world) fn finial(&mut self, c: Colour, p: Vec2, lo: f32, h: f32) {
        self.roundel(
            c,
            p.into(),
            &[
                (0.16 * h, lo),
                (0.1 * h, lo + 0.2 * h),
                (0.24 * h, lo + 0.55 * h),
                (0.2 * h, lo + 0.78 * h),
                (0., lo + h),
            ],
        );
    }
}

/// Apollo's temple at Bassae: grey limestone, facing north, with a door in its east flank too.
pub(in crate::world) const BASSAE: Temple = Temple {
    floor: [38.24, 14.48],
    columns: [15, 6],
    radius: 0.56,
    height: 5.96,
    order: Order::Doric,
    steps: (3, 0.3),
    walls: ([-13.9, 13.9], 3.9, 0.8),
    porches: [3.1, 4.6],
    entablature: 1.9,
    rise: 1.9,
    tile: MARBLE_TILE,
};

/// The tent put over the temple in 1987.
const TENT: Colour = [226, 222, 212];
const TENT_M: [f32; 2] = [49.2, 26.2];

pub(in crate::world) fn bassae(s: &mut Site) {
    let ruin = Ruin {
        // All but the corner and two flank columns stand.
        whole: &[
            1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 37,
        ],
        broken: &[],
        stumps: 0.1,
        beams: true,
        walls: 2.6,
        fallen: &[],
    };
    match s.phase {
        Some("temple") => BASSAE.whole(s, &PLAIN),
        _ => BASSAE.ruin(s, &ruin),
    }
    if s.phase == Some("tent") {
        tent(s);
    }
}

/// White cloth over a row of masts, peaked at each, held out by a ring of poles and guys.
fn tent(s: &mut Site) {
    let [l, w] = TENT_M;
    let (eaves, peak) = (8.2, 13.5);
    let masts = [-15., 0., 15.];
    let n = s.steps(36, 18, 9);
    s.shell(TENT, n, s.steps(16, 8, 4), |u, v| {
        let (x, z) = ((u - 0.5) * l, (v - 0.5) * w);
        let near = masts
            .iter()
            .map(|m| Vec2::new((x - m) / 7.5, z / (0.5 * w)).length())
            .fold(1.0_f32, f32::min);
        Vec3::new(x, eaves + (peak - eaves) * (1. - near).powf(1.4), z)
    });
    for x in masts {
        for z in [-1., 1.] {
            // Each peak hangs between two poles outside the temple.
            let foot = Vec3::new(x, 0., z * (0.5 * w - 0.6));
            s.beam(METAL, foot, Vec3::new(x, eaves + 1.2, foot.z), 0.18);
        }
    }
    for i in 0..=6 {
        let x = (i as f32 / 6. - 0.5) * (l - 1.);
        for z in [-1., 1.] {
            let z = z * 0.5 * (w - 0.6);
            s.beam(METAL, Vec3::new(x, 0., z), Vec3::new(x, eaves, z), 0.12);
        }
    }
}
