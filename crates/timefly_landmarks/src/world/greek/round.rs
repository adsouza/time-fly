//! A round building in its ring of columns (a tholos). Its door faces local `+x`, and its columns
//! count round from the one to the door's `+z` side.
use super::super::super::parts::{shell_collide, shell_seg};
use super::*;

/// The top of the lowest step, which clears the ground.
const FIRST_STEP_M: f32 = 0.62;
const TREAD_M: f32 = 0.4;

#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Tholos {
    /// The top step's radius.
    pub floor: f32,
    pub steps: (usize, f32),
    pub columns: usize,
    /// Each column's radius and height.
    pub column: [f32; 2],
    pub order: Order,
    /// The round room's outer radius and its wall's thickness.
    pub wall: [f32; 2],
    pub entablature: f32,
    pub rise: f32,
    pub tile: Colour,
    pub finial: Colour,
}

impl Tholos {
    pub(in crate::world) fn floor_m(&self) -> f32 {
        FIRST_STEP_M.max(self.steps.0 as f32 * self.steps.1)
    }
    pub(in crate::world) fn head_m(&self) -> f32 {
        self.floor_m() + self.column[1]
    }
    pub(in crate::world) fn eaves_m(&self) -> f32 {
        self.head_m() + self.entablature
    }
    /// The circle the columns stand on.
    fn ring_m(&self) -> f32 {
        self.floor - 1.15 * self.column[0]
    }

    pub(in crate::world) fn platform(&self, s: &mut Site, c: Colour) {
        let (n, step) = self.steps;
        s.with_finish(Finish::Stone, |s| {
            let mut lo = 0.;
            for i in 0..n {
                let r = self.floor + TREAD_M * (n - 1 - i) as f32;
                let hi = if i + 1 == n {
                    self.floor_m()
                } else {
                    FIRST_STEP_M.max(step * (i + 1) as f32)
                };
                if hi > lo {
                    s.turn(c, [0., 0.], &[(r, lo), (r, hi)]);
                    lo = hi;
                }
            }
        });
    }

    /// Column `i` of the ring, with `share` of it left.
    fn stand(&self, s: &mut Site, c: Colour, i: usize, share: f32) {
        let p = radial(2 * i + 1, 2 * self.columns) * self.ring_m();
        s.order_column(c, self.order, p, self.floor_m(), self.column, share);
    }

    /// The beams over the columns from `first` for `bays` gaps.
    fn beams(&self, s: &mut Site, c: Colour, first: usize, bays: usize, painted: bool) {
        let half = 0.85 * self.column[0];
        let (head, top) = (self.head_m(), self.eaves_m());
        let frieze = head + 0.45 * self.entablature;
        let r = self.ring_m();
        let cuts = s.steps(2, 1, 1);
        for k in 0..bays * cuts {
            let a = |k: usize| {
                TAU * ((first * cuts + k) as f32 / cuts as f32 + 0.5) / self.columns as f32
            };
            let arc = [a(k), a(k + 1)];
            for (lo, hi, out) in [(head, frieze, half), (frieze, top, half - 0.05)] {
                let band = |y: f32| (r - out, r + out, y);
                let ends = (k == 0, k + 1 == bays * cuts);
                shell_seg(
                    &mut s.m,
                    Vec2::ZERO,
                    arc,
                    band(lo),
                    band(hi),
                    c,
                    c,
                    c,
                    ends.0,
                    ends.1,
                    true,
                    true,
                );
            }
            shell_collide(
                &mut s.m,
                Vec2::ZERO,
                arc,
                (r - half, r + half, head),
                (r - half, r + half, top),
            );
        }
        if s.full() && self.order == Order::Doric {
            let tone = if painted { PAINT_BLUE } else { c };
            for k in 0..=2 * bays {
                let a = TAU * (first as f32 + 0.5 * k as f32 + 0.5) / self.columns as f32;
                s.m.part(tone).cuboid(
                    point(Vec2::from_angle(a) * r, 0.5 * (frieze + top)),
                    Vec3::new(2. * half + 0.05, top - frieze - 0.05, 0.8 * self.column[0]),
                    Quat::from_rotation_y(-a),
                );
            }
        }
    }

    /// The round room's wall, open at the door, from the floor to `top`.
    fn wall(&self, s: &mut Site, c: Colour, top: f32) {
        let [out, thick] = self.wall;
        let door = (0.2 * out / out).asin() * 1.2;
        let n = s.steps(32, 16, 8);
        let lo = self.floor_m();
        s.with_finish(Finish::Stone, |s| {
            for k in 0..n {
                let a = |k: usize| door + (TAU - 2. * door) * k as f32 / n as f32;
                let arc = [a(k), a(k + 1)];
                let (foot, head) = ((out - thick, out, lo), (out - thick, out, top));
                let ends = (k == 0, k + 1 == n);
                shell_seg(
                    &mut s.m,
                    Vec2::ZERO,
                    arc,
                    foot,
                    head,
                    c,
                    c,
                    c,
                    ends.0,
                    ends.1,
                    false,
                    true,
                );
                if s.near() || k % 2 == 0 {
                    shell_collide(&mut s.m, Vec2::ZERO, arc, foot, head);
                }
            }
        });
    }

    pub(in crate::world) fn whole(&self, s: &mut Site) {
        self.platform(s, ASHLAR);
        for i in 0..self.columns {
            self.stand(s, MARBLE, i, 1.);
        }
        self.beams(s, MARBLE, 0, self.columns, true);
        let (head, eaves) = (self.head_m(), self.eaves_m());
        self.wall(s, ASHLAR, eaves);
        // Shut bronze doors under a lintel.
        let [out, thick] = self.wall;
        let width = 0.46 * out;
        let top = self.floor_m() + 0.75 * self.column[1];
        s.block(
            BRONZE,
            [out - 0.7 * thick, 0., 0.2, width],
            self.floor_m(),
            top,
        );
        s.block(
            MARBLE,
            [out - 0.6 * thick, 0., 0.9 * thick, width],
            top,
            eaves,
        );
        let r = self.floor + 0.3;
        s.turn(MARBLE, [0., 0.], &[(r, eaves), (r, eaves + 0.22)]);
        let _ = head;
        s.with_finish(Finish::RoofTile, |s| {
            let foot = eaves + 0.22;
            s.turn(
                self.tile,
                [0., 0.],
                &[
                    (r - 0.05, foot),
                    (0.4, foot + self.rise - 0.1),
                    (0., foot + self.rise),
                ],
            );
        });
        s.finial(
            self.finial,
            Vec2::ZERO,
            eaves + 0.1 + self.rise,
            0.16 * self.floor + 0.4,
        );
    }

    /// Ruins: `raised` columns from `first` still carry their beams, `stumps` is the share left of
    /// the others and `wall` how high the room's wall stands.
    pub(in crate::world) fn ruin(
        &self,
        s: &mut Site,
        [first, raised]: [usize; 2],
        stumps: f32,
        wall: f32,
    ) {
        self.platform(s, RUBBLE);
        for i in 0..self.columns {
            let up = (i + self.columns - first) % self.columns < raised;
            let share = if up {
                1.
            } else {
                stumps * (0.3 + 1.4 * spread(i))
            };
            if share > 0.03 {
                self.stand(s, if up { MARBLE } else { WORN }, i, share);
            }
        }
        if raised > 1 {
            self.beams(s, MARBLE, first, raised - 1, false);
        }
        if wall > 0. {
            self.wall(s, RUBBLE, self.floor_m() + wall);
        }
    }
}
