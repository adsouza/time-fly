//! The seats of a Greek theatre, on their hillside.
//!
//! Local `+x` points from the seats to the stage. The rows curve round the orchestra, whose middle
//! is at `centre_x`.
use super::super::super::parts::{shell_collide, shell_seg};
use super::*;

/// The orchestra's floor, just clear of the ground.
pub(in crate::world) const FLOOR_M: f32 = 0.62;

/// A tier of rows with one slope.
#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Tier {
    pub rows: usize,
    /// How far back and up each row lies from the one before.
    pub row: [f32; 2],
    pub wedges: usize,
    /// The arc the rows run through (degrees).
    pub sweep: f32,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::world) struct Theatre<'a> {
    pub centre_x: f32,
    /// The radius of the lowest row's front.
    pub front: f32,
    pub tiers: &'a [Tier],
    /// The walk between two tiers: how wide it is, and the wall behind it.
    pub walk: [f32; 2],
    /// How far the earth behind the top row runs out before it meets the ground.
    pub bank: f32,
    /// What that earth, or the earth over buried seats, looks like.
    pub earth: Colour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::world) enum Seats {
    Whole,
    /// Rows with gaps and sunken blocks.
    Worn,
    /// A hollow of earth and scrub, with the tops of a few blocks showing.
    Buried,
}

impl Theatre<'_> {
    pub(in crate::world) fn seats(&self, s: &mut Site, look: Seats) {
        let c = Vec2::new(self.centre_x, 0.);
        let stone = match look {
            Seats::Whole => ASHLAR,
            Seats::Worn => RUBBLE,
            Seats::Buried => self.earth,
        };
        let finish = if look == Seats::Buried {
            Finish::Matte
        } else {
            Finish::Stone
        };
        let mut at = [self.front, FLOOR_M];
        let last = self.tiers.len() - 1;
        for (t, tier) in self.tiers.iter().enumerate() {
            let half = 0.5 * tier.sweep.to_radians();
            let arcs = s.steps(if look == Seats::Buried { 24 } else { 44 }, 22, 10);
            let edge = |k: usize| PI - half + 2. * half * k as f32 / arcs as f32;
            // Distant and buried rows are drawn a few at a time.
            let lump = if look == Seats::Buried {
                s.steps(3, 6, 9)
            } else {
                s.steps(1, 3, 7)
            };
            let n = tier.rows.div_ceil(lump);
            let [deep, rise] = tier.row.map(|v| v * tier.rows as f32 / n as f32);
            s.with_finish(finish, |s| {
                for i in 0..n {
                    let r = at[0] + deep * i as f32;
                    let y = at[1] + rise * (i + 1) as f32;
                    for k in 0..arcs {
                        let sunk = match look {
                            Seats::Whole => 0.,
                            Seats::Worn if s.lod == Lod::Full => {
                                (spread(i * 97 + k * 13 + t) - 0.82).max(0.) * 4. * rise
                            }
                            _ => 0.,
                        };
                        let y = y - sunk;
                        let arc = [edge(k), edge(k + 1)];
                        let foot = if i == 0 { 0. } else { y - 2. * rise };
                        shell_seg(
                            &mut s.m,
                            c,
                            arc,
                            (r, r + deep, foot.max(0.)),
                            (r, r + deep, y),
                            stone,
                            stone,
                            stone,
                            false,
                            false,
                            false,
                            true,
                        );
                    }
                    // The cut ends of the rows, down to the ground.
                    for (a, side) in [(edge(0), -1.), (edge(arcs), 1.)] {
                        let way = Vec2::from_angle(a);
                        let quad = [
                            point(c + way * r, 0.),
                            point(c + way * (r + deep), 0.),
                            point(c + way * (r + deep), y),
                            point(c + way * r, y),
                        ];
                        face(s.m.part(stone), &quad, point(way.perp() * side, 0.));
                    }
                }
                if s.full() && look != Seats::Buried {
                    self.stairs_between(s, c, at, tier);
                }
            });
            // Solid ground under the rows, a few rows and arcs to a box.
            let (rows, turns) = (tier.rows.div_ceil(4), 14);
            for i in 0..rows {
                let share = |i: usize| i as f32 / rows as f32 * tier.rows as f32;
                let (a, b) = (share(i), share(i + 1));
                let y = at[1] + tier.row[1] * 0.5 * (a + b + 1.);
                for k in 0..turns {
                    let turn = |k: usize| PI - half + 2. * half * k as f32 / turns as f32;
                    let (r0, r1) = (at[0] + a * tier.row[0], at[0] + b * tier.row[0]);
                    shell_collide(
                        &mut s.m,
                        c,
                        [turn(k), turn(k + 1)],
                        (r0, r1, 0.),
                        (r0, r1, y),
                    );
                }
            }
            at[0] += tier.rows as f32 * tier.row[0];
            at[1] += tier.rows as f32 * tier.row[1];
            if t < last {
                self.walkway(s, c, at, half, stone, finish);
                at = [at[0] + self.walk[0], at[1] + self.walk[1]];
            } else {
                self.earth(s, c, at, half);
            }
        }
    }

    /// Steps up between the wedges of seats, two to a row.
    fn stairs_between(&self, s: &mut Site, c: Vec2, at: [f32; 2], tier: &Tier) {
        let half = 0.5 * tier.sweep.to_radians();
        for w in 0..=tier.wedges {
            let inset = 0.45 / at[0];
            let a = PI - half + inset + 2. * (half - inset) * w as f32 / tier.wedges as f32;
            let way = Vec2::from_angle(a);
            for i in 0..tier.rows {
                let r = at[0] + tier.row[0] * (i as f32 - 0.25);
                let y = at[1] + tier.row[1] * (i as f32 + 0.5);
                s.m.part(WORN).cuboid(
                    point(c + way * r, y - 0.5 * tier.row[1]),
                    Vec3::new(0.5 * tier.row[0], tier.row[1], 0.75),
                    Quat::from_rotation_y(-a),
                );
            }
        }
    }

    fn walkway(
        &self,
        s: &mut Site,
        c: Vec2,
        [r, y]: [f32; 2],
        half: f32,
        stone: Colour,
        finish: Finish,
    ) {
        let n = s.steps(44, 22, 10);
        let [deep, wall] = self.walk;
        let out = r + deep;
        s.with_finish(finish, |s| {
            for k in 0..n {
                let a = |k: usize| PI - half + 2. * half * k as f32 / n as f32;
                let arc = [a(k), a(k + 1)];
                shell_seg(
                    &mut s.m,
                    c,
                    arc,
                    (r, out, 0.),
                    (r, out, y + 0.02),
                    stone,
                    stone,
                    stone,
                    k == 0,
                    k + 1 == n,
                    false,
                    true,
                );
                // The wall behind the walk, down which the upper seats look.
                shell_seg(
                    &mut s.m,
                    c,
                    arc,
                    (out - 0.2, out, y),
                    (out - 0.2, out, y + wall),
                    stone,
                    stone,
                    stone,
                    k == 0,
                    k + 1 == n,
                    false,
                    true,
                );
            }
        });
    }

    /// The hillside behind the top row.
    fn earth(&self, s: &mut Site, c: Vec2, [r, y]: [f32; 2], half: f32) {
        let n = s.steps(32, 16, 8);
        let out = r + self.bank;
        for k in 0..n {
            let a = |k: usize| PI - half + 2. * half * k as f32 / n as f32;
            let arc = [a(k), a(k + 1)];
            let lip = r + 0.12 * self.bank;
            shell_seg(
                &mut s.m,
                c,
                arc,
                (r, out, 0.),
                (r, lip, y),
                self.earth,
                self.earth,
                self.earth,
                k == 0,
                k + 1 == n,
                false,
                true,
            );
        }
        for band in 0..3 {
            let at = |i: usize| i as f32 / 3.;
            let outer = |t: f32| out + (r + 0.12 * self.bank - out) * t;
            for k in 0..12 {
                let a = |k: usize| PI - half + 2. * half * k as f32 / 12.;
                shell_collide(
                    &mut s.m,
                    c,
                    [a(k), a(k + 1)],
                    (r, outer(at(band)), y * at(band)),
                    (r, outer(at(band + 1)), y * at(band + 1)),
                );
            }
        }
    }

    /// The round dancing floor, with its stone kerb.
    pub(in crate::world) fn orchestra(&self, s: &mut Site, r: f32, floor: Colour, kerb: Colour) {
        let n = self.front.max(r) + 0.1;
        s.turn(floor, [self.centre_x, 0.], &[(n, 0.), (n, FLOOR_M - 0.02)]);
        let c = Vec2::new(self.centre_x, 0.);
        s.ring(kerb, c, [r - 0.4, r], 0., FLOOR_M + 0.06);
    }
}
