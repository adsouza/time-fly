//! A Cistercian abbey, generic to the monasteries' table (`timefly_core::landmarks::monasteries`): one
//! plan for them all, as the order itself had. The church faces east (`+x`), its long plain nave for the
//! lay brothers and the monks, a transept with chapels, and a short presbytery that ends square or in
//! a round apse. The Cistercians forbade great stone towers, so the crossing carries a low
//! lantern or a small wooden bell spire. The cloister lies against the nave with the monks' dormitory
//! range in line with the transept, the refectory opposite the church and the lay brothers'
//! range along the west. A low wall rings it, with a gatehouse to the west, a guest house, a tithe barn
//! and an infirmary.
//!
//! In ruin (Britain and Ireland, after the Dissolution) the lead and the timber are gone: the nave's
//! piers and the east gable stand, and the ranges are broken walls in the grass.
use super::*;
use timefly_core::landmarks::params::monuments::{Masonry, Monastery, MonasteryState};

/// Half the precinct, inside the footprint's 150 by 130 m.
const PRECINCT: Vec2 = Vec2::new(73., 63.);
/// The church's axis, off the middle on the side away from the cloister.
const AXIS: f32 = -22.;
/// Where the nave ends and the transept begins, and where the transept ends.
const CROSSING: [f32; 2] = [17., 27.];
/// Half the nave's width, half the width with its aisles, and the transept's reach.
const NAVE: f32 = 4.9;
const AISLES: f32 = 9.5;
const TRANSEPT: f32 = 17.;
/// The nave's eaves and ridge, and its aisles' eaves and where their roof meets the nave.
const CHURCH_H: [f32; 2] = [14.5, 20.];
const AISLE_H: [f32; 2] = [6., 9.2];
/// The cloister's square: its two ends along the church, and its far side.
const CLOISTER: [f32; 2] = [-16., 16.];
const REFECTORY: f32 = 19.5;
/// The two long ranges: their width, their far end, and their eaves and ridge.
const RANGE_W: f32 = 11.;
const RANGE_END: f32 = 41.;
const RANGE_H: [f32; 2] = [8.5, 13.];
const WALK_W: f32 = 3.6;
const OPENING: Colour = [62, 62, 64];
const WOOD: Colour = [104, 84, 62];

/// What it is built of: its walls and its roofs, each with a finish.
#[derive(Clone, Copy)]
struct Fabric {
    wall: (Colour, Finish),
    roof: (Colour, Finish),
}

fn fabric(m: Masonry) -> Fabric {
    let (wall, roof) = match m {
        Masonry::Grey => (
            ([164, 157, 142], Finish::Stone),
            ([86, 93, 100], Finish::Matte),
        ),
        Masonry::Pale => (
            ([214, 198, 164], Finish::Stone),
            ([178, 112, 80], Finish::RoofTile),
        ),
        Masonry::Brick => (
            ([176, 108, 80], Finish::Brick),
            ([132, 66, 50], Finish::RoofTile),
        ),
    };
    Fabric { wall, roof }
}

/// The plan of one abbey.
struct Plan {
    f: Fabric,
    /// The nave's west end.
    west: f32,
    /// The presbytery's east end.
    east: f32,
    apse: bool,
    lantern: bool,
    /// 1 where the cloister lies south of the church, -1 north of it: the side's sign.
    side: f32,
}

impl Plan {
    fn of(p: &Monastery) -> Self {
        let share = |bit: u32| (p.seed >> bit & 7) as f32 / 7.;
        Self {
            f: fabric(p.masonry),
            west: -21. - 13. * share(4),
            east: 37. + 6. * share(9),
            apse: p.apse,
            lantern: p.seed >> 13 & 1 == 0,
            side: if p.cloister_north { -1. } else { 1. },
        }
    }

    /// `[x, z, l, w]` from its ends along `x`, and across, counted from the church toward the
    /// cloister.
    fn rect(&self, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]) -> [f32; 4] {
        [
            0.5 * (x0 + x1),
            self.side * 0.5 * (z0 + z1),
            x1 - x0,
            z1 - z0,
        ]
    }

    fn wall(&self, s: &mut Site, at: [f32; 4], lo: f32, hi: f32) {
        let (c, finish) = self.f.wall;
        s.with_finish(finish, |s| s.block(c, at, lo, hi));
    }

    /// A building under a gabled roof along its longer side, its stone gables' coping just proud
    /// of the roof's ends.
    fn hall(&self, s: &mut Site, at: [f32; 4], [eaves, ridge]: [f32; 2]) {
        let [x, z, l, w] = at;
        self.wall(s, at, 0., eaves);
        let cap = if l >= w { [l, 0.05] } else { [0.05, w] };
        let (c, finish) = self.f.wall;
        s.with_finish(finish, |s| s.taper(c, at, eaves, ridge, cap));
        let (long, wide) = (-0.9, 0.8);
        let (over, cap) = if l >= w {
            ([x, z, l + long, w + wide], [l + long, 0.3])
        } else {
            ([x, z, l + wide, w + long], [0.3, w + long])
        };
        let (c, finish) = self.f.roof;
        s.with_finish(finish, |s| s.taper(c, over, eaves - 0.1, ridge + 0.3, cap));
    }

    /// A roof leaning from the line `a` to `b` at the height `hi` down to `lo`, `out` away.
    fn lean(&self, s: &mut Site, [a, b]: [Vec2; 2], out: Vec2, [lo, hi]: [f32; 2]) {
        let n = s.m.set_finish(self.f.roof.1);
        let top = [
            point(a, hi),
            point(b, hi),
            point(b + out, lo),
            point(a + out, lo),
        ];
        face(s.m.part(self.f.roof.0), &top, Vec3::Y);
        let under = top.map(|p| p - Vec3::Y * 0.3);
        face(s.m.part(WOOD), &under, Vec3::NEG_Y);
        s.m.set_finish(self.f.wall.1);
        for (p, way) in [(a, a - b), (b, b - a)] {
            let end = [
                point(p, hi),
                point(p, lo - 0.3),
                point(p + out, lo - 0.3),
                point(p + out, lo),
            ];
            face(s.m.part(self.f.wall.0), &end, point(way, 0.));
        }
        s.m.set_finish(n);
        for t in [0.25, 0.75] {
            let mid = (a + b) * 0.5 + out * t;
            let span = (b - a).abs() + out.abs() * 0.5;
            let y = hi + (lo - hi) * t - 0.15;
            s.m.collide(
                point(mid, y),
                Vec3::new(span.x, 0.5 * (hi - lo) + 0.3, span.y),
            );
        }
    }

    /// Round-headed windows along a wall's face through `[x, z]` (across counted toward the
    /// cloister), looking along `out`.
    fn lights(&self, s: &mut Site, at: Vec3, out: Vec2, row: [f32; 2], size: [f32; 2]) {
        if s.near() {
            let at = Vec3::new(at.x, at.y, at.z * self.side);
            s.lights(OPENING, at, Vec2::new(out.x, out.y * self.side), row, size);
        }
    }

    fn church(&self, s: &mut Site) {
        let [cross_w, cross_e] = CROSSING;
        let nave = [self.west, cross_e];
        self.hall(s, self.rect(nave, [AXIS - NAVE, AXIS + NAVE]), CHURCH_H);
        self.hall(
            s,
            self.rect(CROSSING, [AXIS - TRANSEPT, AXIS + TRANSEPT]),
            [CHURCH_H[0] - 0.4, CHURCH_H[1] - 0.6],
        );
        let half = NAVE - 0.3;
        self.hall(
            s,
            self.rect([cross_e - 1., self.east], [AXIS - half, AXIS + half]),
            [CHURCH_H[0] - 2., CHURCH_H[1] - 2.2],
        );
        for side in [-1., 1.] {
            let across = |a: f32, b: f32| {
                let (a, b) = (AXIS + side * a, AXIS + side * b);
                [a.min(b), a.max(b)]
            };
            // The aisle, under its own leaning roof.
            let aisle = [self.west, cross_w];
            self.wall(
                s,
                self.rect(aisle, across(NAVE - 0.5, AISLES)),
                0.,
                AISLE_H[0],
            );
            let ridge = |x: f32| Vec2::new(x, self.side * (AXIS + side * NAVE));
            let out = Vec2::new(0., self.side * side * (AISLES + 0.4 - NAVE));
            self.lean(s, [ridge(self.west), ridge(cross_w)], out, AISLE_H);
            // A pair of chapels on the transept's east side.
            let chapels = self.rect([cross_e - 0.5, cross_e + 4.5], across(NAVE, TRANSEPT - 0.6));
            self.wall(s, chapels, 0., 4.8);
            let foot = |v: f32| Vec2::new(cross_e, self.side * (AXIS + side * v));
            self.lean(
                s,
                [foot(NAVE), foot(TRANSEPT - 0.6)],
                Vec2::X * 4.8,
                [4.8, 7.6],
            );

            let bays = ((cross_w - self.west) / 5.2).floor();
            let mid = 0.5 * (self.west + cross_w);
            let away = Vec2::new(0., side);
            let at = |v: f32, y: f32| Vec3::new(mid, y, AXIS + side * v);
            self.lights(s, at(NAVE, 10.4), away, [bays, 5.2], [1.3, 2.9]);
            let end = Vec3::new(0.5 * (cross_w + cross_e), 7.6, AXIS + side * TRANSEPT);
            self.lights(s, end, away, [3., 2.6], [1.3, 4.6]);
            // The cloister's walk stands against the other aisle.
            if s.near() && side < 0. {
                self.lights(s, at(AISLES, 2.4), away, [bays, 5.2], [1.1, 2.4]);
                for i in 0..=bays as usize {
                    let x = mid + 5.2 * (i as f32 - 0.5 * bays);
                    let at = self.rect([x - 0.5, x + 0.5], across(AISLES - 0.2, AISLES + 0.9));
                    self.wall(s, at, 0., 5.2);
                }
            }
        }
        self.west_front(s);
        self.east_end(s);
        self.lantern(s);
    }

    fn west_front(&self, s: &mut Site) {
        let at = |y: f32| Vec3::new(self.west, y, AXIS);
        let out = Vec2::NEG_X;
        self.lights(s, at(0.), out, [1., 0.], [2.6, 4.4]);
        self.lights(s, at(6.6), out, [3., 2.6], [1.3, 5.2]);
        if s.near() {
            // The wheel window over the door's three lights.
            let line: Vec<Vec2> = (0..12).map(|i| radial(i, 12) * 1.4).collect();
            let c = Vec3::new(self.west, 14.4, self.side * AXIS);
            s.relief(OPENING, c, out, &line, 0.06);
        }
    }

    fn east_end(&self, s: &mut Site) {
        let [eaves, _] = CHURCH_H;
        if self.apse {
            let (wall, roof) = (self.f.wall, self.f.roof);
            let r = NAVE - 0.5;
            let at = [self.east, self.side * AXIS];
            let h = eaves - 2.6;
            s.with_finish(wall.1, |s| s.turn(wall.0, at, &[(r, 0.), (r, h)]));
            let cone = [(r + 0.4, h - 0.05), (0.2, h + 3.8)];
            s.with_finish(roof.1, |s| s.turn(roof.0, at, &cone));
            if s.near() {
                for turn in [-0.9, 0., 0.9_f32] {
                    let out = Vec2::from_angle(turn);
                    let p = Vec2::from(at) + out * (r - 0.05);
                    s.lights(OPENING, point(p, 5.), out, [1., 0.], [1.2, 4.2]);
                }
            }
        } else {
            for y in [2.6, 7.6] {
                let at = Vec3::new(self.east, y, AXIS);
                self.lights(s, at, Vec2::X, [3., 2.5], [1.3, 4.2]);
            }
        }
    }

    /// The low lantern over the crossing, or the wooden bell spire that stands there instead.
    fn lantern(&self, s: &mut Site) {
        let [x0, x1] = CROSSING;
        let (x, z) = (0.5 * (x0 + x1), self.side * AXIS);
        let roof = self.f.roof;
        if self.lantern {
            let w = 2. * NAVE + 0.6;
            self.wall(s, [x, z, w, w], CHURCH_H[0], 24.);
            s.with_finish(roof.1, |s| {
                s.taper(roof.0, [x, z, w + 0.8, w + 0.8], 23.9, 29., [0.2, 0.2]);
            });
            for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let at = Vec2::new(x, AXIS) + out * 0.5 * w;
                self.lights(s, point(at, 21.), out, [3., 2.6], [1.1, 2.2]);
            }
        } else {
            s.with_finish(Finish::Timber, |s| {
                s.block(WOOD, [x, z, 2.6, 2.6], CHURCH_H[1] - 1.5, 24.);
            });
            s.with_finish(roof.1, |s| {
                s.taper(roof.0, [x, z, 3.2, 3.2], 23.9, 33., [0.15, 0.15]);
            });
        }
    }

    /// The covered walks round the garth, on their arcades, and the ranges round those.
    fn cloister(&self, s: &mut Site) {
        let [x0, x1] = CLOISTER;
        let church = AXIS + AISLES;
        let ranges = [church, RANGE_END];
        self.hall(s, self.rect([x0 - RANGE_W, x0], ranges), RANGE_H);
        let transept = AXIS + TRANSEPT - 0.5;
        self.hall(
            s,
            self.rect([x1, x1 + RANGE_W], [transept, RANGE_END + 5.]),
            RANGE_H,
        );
        // The refectory stands end on to the cloister, between the kitchen and the warming room.
        self.hall(s, self.rect([-5., 5.], [REFECTORY - 0.2, 45.]), [9., 14.]);
        for [a, b] in [[x0 - 0.5, -4.5], [4.5, x1 + 0.5]] {
            self.hall(s, self.rect([a, b], [REFECTORY, REFECTORY + 9.]), [5., 8.5]);
        }
        let long = 0.5 * (church + RANGE_END);
        for (x, out) in [(x0 - RANGE_W, -1.), (x1 + RANGE_W, 1.)] {
            for y in [1.6, 5.4] {
                let at = Vec3::new(x, y, long + 3.);
                self.lights(s, at, Vec2::X * out, [9., 4.6], [0.9, 1.8]);
            }
        }
        for out in [-1., 1.] {
            let at = Vec3::new(out * 5., 3., 37.);
            self.lights(s, at, Vec2::X * out, [3., 4.2], [1.3, 4.2]);
        }

        let corner = |x: f32, z: f32| Vec2::new(x, self.side * z);
        let (n, w) = (church, WALK_W);
        let height = [3.1, 4.7];
        let across = Vec2::new(0., self.side * w);
        self.lean(s, [corner(x0, n), corner(x1, n)], across, height);
        self.lean(
            s,
            [corner(x0, REFECTORY), corner(x1, REFECTORY)],
            -across,
            height,
        );
        self.lean(
            s,
            [corner(x0, n + w), corner(x0, REFECTORY - w)],
            Vec2::X * w,
            height,
        );
        self.lean(
            s,
            [corner(x1, n + w), corner(x1, REFECTORY - w)],
            Vec2::NEG_X * w,
            height,
        );
        if !s.near() {
            return;
        }
        // The arcades: a low wall and posts, open between.
        let t = 0.25;
        let (a, b) = (x0 + w, x1 - w);
        let (c, d) = (n + w, REFECTORY - w);
        let posts = s.steps(9, 5, 0);
        for z in [c, d] {
            self.wall(s, self.rect([a, b], [z - t, z + t]), 0., 0.9);
            for i in 0..=posts {
                let x = a + (b - a) * i as f32 / posts as f32;
                self.wall(s, self.rect([x - t, x + t], [z - t, z + t]), 0.85, 3.);
            }
        }
        for x in [a, b] {
            self.wall(s, self.rect([x - t, x + t], [c, d]), 0., 0.9);
            for i in 1..posts {
                let z = c + (d - c) * i as f32 / posts as f32;
                self.wall(s, self.rect([x - t, x + t], [z - t, z + t]), 0.85, 3.);
            }
        }
    }

    /// The wall of the inner precinct, but for the gap at the gatehouse.
    fn precinct(&self, s: &mut Site, mut lay: impl FnMut(&Self, &mut Site, [f32; 4])) {
        let Vec2 { x, y: z } = PRECINCT;
        for side in [-1., 1.] {
            lay(self, s, [0., side * z, 2. * x, 0.9]);
        }
        lay(self, s, [x, 0., 0.9, 2. * z]);
        lay(self, s, [-x, 0.5 * (z + 5.), 0.9, z - 5.]);
        lay(self, s, [-x, -0.5 * (z + 5.), 0.9, z - 5.]);
    }

    /// The gatehouse, the guest house, the barn and the infirmary, and an orchard.
    fn outer_court(&self, s: &mut Site) {
        self.precinct(s, |p, s, at| p.wall(s, at, 0., 2.8));
        // Two piers under a chamber: the way in passes between them.
        let x = -PRECINCT.x + 4.;
        for z in [-3.6, 3.6] {
            self.wall(s, [x, z, 8., 2.8], 0., 4.6);
        }
        let [eaves, ridge] = [8.2, 11.6];
        self.wall(s, [x, 0., 8., 10.], 4.5, eaves);
        let roof = self.f.roof;
        s.with_finish(roof.1, |s| {
            s.taper(roof.0, [x, 0., 8.8, 10.8], eaves - 0.1, ridge, [0.2, 5.]);
        });
        self.hall(s, [-48., self.side * -42., 24., 9.], [6., 10.]);
        self.hall(s, [-50., self.side * 47., 36., 12.], [5., 12.5]);
        self.hall(s, [50., self.side * 24., 10., 27.], [5.5, 9.5]);
        let out = Vec2::Y;
        self.lights(s, Vec3::new(-48., 2., -37.5), out, [6., 3.6], [0.9, 1.8]);
        self.lights(
            s,
            Vec3::new(45., 2., 24.),
            Vec2::NEG_X,
            [6., 4.],
            [0.9, 1.9],
        );
        let n = s.steps(12, 12, 6);
        for i in 0..n {
            let (row, k) = ((i % 3) as f32, (i / 3) as f32);
            let p = Vec2::new(34. + 9. * k + 2. * row, self.side * (-57. + 7.5 * row));
            s.tree(p, 0., 5. + (i * 7 % 5) as f32 * 0.4);
        }
    }

    /// What the Dissolution left: roofless, its lead melted down and its stone carted off.
    fn ruin(&self, s: &mut Site) {
        let (c, finish) = self.f.wall;
        s.with_finish(finish, |s| {
            let rect = |x, z| self.rect(x, z);
            let [cross_w, cross_e] = CROSSING;
            for side in [-1., 1.] {
                let v = |a: f32, b: f32| {
                    let (a, b) = (AXIS + side * a, AXIS + side * b);
                    [a.min(b), a.max(b)]
                };
                // The nave's piers, with a stretch of the clerestory still on some.
                let n = 7;
                for i in 0..n {
                    let x = self.west + (cross_w - self.west) * (i as f32 + 0.7) / n as f32;
                    let tall =
                        [8., 3.2, 7.4, 8.6, 1.6, 5.2, 9.][(i + (side > 0.) as usize * 3) % n];
                    s.block(
                        c,
                        rect([x - 0.8, x + 0.8], v(NAVE - 0.8, NAVE + 0.8)),
                        0.,
                        tall,
                    );
                }
                s.broken(
                    c,
                    rect([self.west, cross_w], v(AISLES - 1., AISLES)),
                    0.,
                    3.2,
                );
                // The transept keeps its height.
                for (at, whole) in [
                    (rect(CROSSING, v(TRANSEPT - 1.1, TRANSEPT)), 9.),
                    (rect([cross_e - 1.1, cross_e], v(NAVE, TRANSEPT)), 7.),
                    (rect([cross_e, self.east], v(NAVE - 1.1, NAVE)), 6.),
                ] {
                    s.block(c, at, 0., whole);
                    s.broken(c, at, whole, 1.8);
                }
            }
            // The two ends: gables round their tall empty windows.
            self.gable_end(s, self.east, [3.2, 12.5]);
            self.gable_end(s, self.west + 1.2, [3., 7.]);
            let church = AXIS + AISLES;
            let [x0, x1] = CLOISTER;
            for (x, end) in [
                (x0 - RANGE_W, 26.),
                (x0, RANGE_END),
                (x1, 33.),
                (x1 + RANGE_W, RANGE_END),
            ] {
                s.broken(c, rect([x - 0.5, x + 0.5], [church, end]), 0., 3.6);
            }
            for x in [-5., 5.] {
                s.broken(c, rect([x - 0.5, x + 0.5], [REFECTORY, 45.]), 0., 5.);
            }
            s.broken(c, rect([-5., 5.], [44., 45.]), 0., 6.);
            s.broken(
                c,
                rect([x0, x1], [REFECTORY - 0.5, REFECTORY + 0.5]),
                0.,
                2.2,
            );
            self.precinct(s, |_, s, at| s.broken(c, at, 0., 1.4));
        });
    }

    /// A wall across the church's end at `x`, 1.2 m thick, open where its great window was.
    fn gable_end(&self, s: &mut Site, x: f32, [wide, tall]: [f32; 2]) {
        let c = self.f.wall.0;
        let foot = 1.8;
        for side in [-1., 1.] {
            let (a, b) = (AXIS + side * 0.5 * wide, AXIS + side * NAVE);
            let at = self.rect([x - 1.2, x], [a.min(b), a.max(b)]);
            s.block(c, at, 0., 15. - 2.5 * (side + 1.));
        }
        let at = self.rect([x - 1.2, x], [AXIS - 0.5 * wide, AXIS + 0.5 * wide]);
        s.block(c, at, 0., foot);
        s.block(c, at, foot + tall, foot + tall + 1.6);
    }
}

pub(in crate::world) fn draw(s: &mut Site, p: &Monastery) -> Option<()> {
    let plan = Plan::of(p);
    match p.state {
        MonasteryState::Standing => {
            plan.church(s);
            plan.cloister(s);
            plan.outer_court(s);
        }
        MonasteryState::Ruined => plan.ruin(s),
        MonasteryState::Gone => return None,
    }
    Some(())
}

#[cfg(test)]
#[path = "monastery_tests.rs"]
mod tests;
