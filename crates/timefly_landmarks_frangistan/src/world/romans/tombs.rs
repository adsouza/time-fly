//! Two painted and carved tombs of Thracian kings, each under its mound: Kazanlak and Sveshtari.
//! A fly can go in at the door. `+x` looks out of it.
use super::*;

const TURF: Colour = [126, 146, 78];
const SOIL: Colour = [140, 118, 84];
const LIMESTONE: Colour = [218, 206, 178];

/// A mound over a way in: rock with the passage cut out of it, for the eye, and boxes that leave
/// the passage free, for the fly.
struct Mound {
    r: f32,
    high: f32,
    /// How far the rooms run back from the middle and out to the open, and half their width.
    way: [f32; 2],
    half: f32,
    /// The top of what is cut out.
    top: f32,
}

impl Mound {
    fn height(&self, p: Vec2) -> f32 {
        let t = p.length() / self.r;
        if t >= 1. {
            return -2.;
        }
        self.high * (1. - t * t).powf(1.2) - 2. * t.powi(12)
    }
    fn cut(&self, p: Vec3) -> f32 {
        let mid = 0.5 * (self.way[1] - self.way[0]);
        let long = 0.5 * (self.way[1] + self.way[0]);
        ((p.x - mid).abs() - long)
            .max(p.z.abs() - self.half)
            .max(p.y - self.top)
    }
    fn lay(&self, s: &mut Site, c: Colour) {
        let cell = [0.8, 1.4, 2.6][s.steps(0, 1, 2)];
        let hill = |p: Vec3| (0.7 * (p.y - self.height(p.xz()))).max(-self.cut(p));
        let far = Vec3::new(self.r + 1., self.high + 2., self.r + 1.);
        let (lo, hi) = (Vec3::new(-far.x, -1., -far.z), far);
        s.rock_skin(hill, [lo, hi], cell, [c, c, c], None);
        let cell = self.r / 10.;
        s.heap(Vec2::splat(self.r), cell, |p| {
            let inside = p.x > -self.way[0] - 0.5 * cell
                && p.x < self.way[1] + 0.5 * cell
                && p.y.abs() < self.half + 0.5 * cell;
            if inside { 0. } else { self.height(p) }
        });
        // The earth over the rooms.
        let n = 8;
        let step = (self.way[0] + self.way[1]) / n as f32;
        for i in 0..n {
            let x = -self.way[0] + step * (i as f32 + 0.5);
            let y = self.height(Vec2::new(x, 0.));
            if y > self.top + 0.2 {
                let size = Vec3::new(step, y - self.top, 2. * self.half + cell);
                s.m.collide(Vec3::new(x, 0.5 * (y + self.top), 0.), size);
            }
        }
    }
}

/// The floor in the tombs.
const LOW: f32 = 0.62;

/// Kazanlak: a forecourt, a narrow passage and a round room like a beehive, painted with a prince,
/// a princess and racing chariots.
pub(super) fn kazanlak(s: &mut Site) {
    match s.phase {
        Some("house") => {
            // The shelter of 1960, with the tomb inside.
            s.with_finish(Finish::Plaster, |s| {
                let hall = [0., 0., 21.1, 11.7];
                s.block(PATCH, [0., 0., 20.6, 11.2], 0., 0.6);
                s.room(
                    PLASTER,
                    hall,
                    0.5,
                    [0., 6.4],
                    [NONE, [2.6, 3.4], NONE, NONE],
                );
                s.block(STEEL, [0., 0., 21.7, 12.3], 6.4, 6.9);
                for side in [-1., 1.] {
                    for i in 0..5 {
                        let x = 3.6 * (i as f32 - 2.);
                        s.block(DARK, [x, side * 5.86, 2., 0.08], 4.4, 5.6);
                    }
                }
            });
            s.placed(Vec2::new(-4., 0.), 0., |s| beehive(s, 1.2));
        }
        _ => {
            Mound {
                r: 20.,
                high: 7.,
                way: [2.6, 20.],
                half: 1.7,
                top: 4.6,
            }
            .lay(s, TURF);
            beehive(s, 2.2);
            // The sides of the open trench to the door.
            for side in [-1., 1.] {
                s.taper(RUBBLE, [12., side * 1.45, 15.4, 0.7], 0., 2.4, [15., 0.5]);
            }
            s.block(SOIL, [12.4, 0., 15., 2.4], 0., 0.6);
        }
    }
}

/// The tomb of brick itself, its round room about the origin and its walls `t` thick.
fn beehive(s: &mut Site, t: f32) {
    let r = 1.325;
    let n = s.steps(20, 12, 8);
    s.with_finish(Finish::Brick, |s| {
        s.turn(PATCH, [0., 0.], &[(r + 0.3, 0.), (r + 0.3, LOW)]);
        s.block(PATCH, [2.6, 0., 2.8, 1.2], 0., LOW);
        s.block(PATCH, [5., 0., 2.2, 1.9], 0., LOW);
        // The round room, narrowing to a stone in its top. The door is toward the passage.
        let door = 0.44_f32;
        let bow = |s: &mut Site, c: Colour, r: f32, lo: f32, hi: f32, open: bool| {
            // Over the door the rings close, and are thin there, clear of the passage.
            let (ends, t) = if open {
                ([door, TAU - door], t)
            } else {
                ([0., TAU], 0.5)
            };
            s.bow(
                c,
                Vec2::ZERO,
                [r + 0.5 * t - 0.1, t - 0.2],
                ends,
                n,
                [lo, hi],
            );
        };
        bow(s, PATCH, r, LOW, LOW + 1.2, true);
        bow(s, PAINT_RED, r - 0.01, LOW + 1.2, LOW + 1.6, true);
        bow(s, PATCH, r, LOW + 1.6, LOW + 1.75, true);
        let rings = s.steps(7, 5, 3);
        for i in 0..rings {
            let u = i as f32 / rings as f32;
            let lo = LOW + 1.75 + 1.5 * u;
            let hi = lo + 1.5 / rings as f32;
            let c = match i {
                0 => PAINT_BLUE,
                2 | 5 => PAINT_RED,
                _ => PLASTER,
            };
            bow(s, c, (r * (1. - u * u)).max(0.16), lo, hi, false);
        }
        bow(s, RUBBLE, r + 0.3, LOW + 1.75, LOW + 2.6, true);
        s.turn(MARBLE, [0., 0.], &[(1.1, LOW + 3.25), (0.9, LOW + 3.6)]);
        // The prince and his wife at table, the groom with four horses, and the servants.
        if s.full() {
            for i in 0..14 {
                let a = PI + 0.34 * (i as f32 - 6.5);
                let p = Vec2::from_angle(a) * (r - 0.05);
                let c = [PAINT_RED, MARBLE, TIMBER, PAINT_BLUE][i % 4];
                let h = 0.5 + 0.06 * (i % 3) as f32;
                s.post(
                    c,
                    p,
                    &[
                        (0.09, LOW + 1.78),
                        (0.06, LOW + 1.7 + h),
                        (0., LOW + 1.8 + h),
                    ],
                    5,
                );
            }
        }
        // The passage, with its pointed roof, and the forecourt of rough stone.
        for side in [-1., 1.] {
            s.block(PLASTER, [2.55, side * 0.86, 2.1, 0.6], 0., LOW + 1.5);
            s.block(
                PAINT_RED,
                [2.55, side * 0.86, 2.08, 0.62],
                LOW + 1.5,
                LOW + 1.62,
            );
            s.block(RUBBLE, [4.95, side * 1.2, 2.7, 0.56], 0., LOW + 2.2);
            // Courses of brick lean in, one over the other, to a point.
            for k in 0..4 {
                let (inner, y) = (0.42 - 0.13 * k as f32, LOW + 1.62 + 0.2 * k as f32);
                let z = side * 0.5 * (inner + 1.16);
                s.block(PLASTER, [2.55, z, 2.1, 1.16 - inner], y, y + 0.2);
            }
        }
        s.block(PLASTER, [2.55, 0., 2.1, 2.32], LOW + 2.42, LOW + 2.7);
        s.block(RUBBLE, [4.95, 0., 2.7, 2.96], LOW + 2.2, LOW + 2.6);
        s.block(LIMESTONE, [1.35, 0., 0.3, 1.5], LOW + 1.9, LOW + 2.3);
    });
}

/// Sveshtari: a passage, a front room with one beside it, and the king's room, where ten women of
/// stone hold up the roof.
pub(super) fn sveshtari(s: &mut Site) {
    let now = s.phase == Some("now");
    Mound {
        r: 34.,
        high: 11.,
        way: [4., 34.],
        half: 3.4,
        top: 5.6,
    }
    .lay(s, TURF);
    s.with_finish(Finish::Stone, |s| {
        // The king's room, about the origin, and the front room.
        let floor = LOW;
        s.block(PATCH, [2., 0., 11., 5.8], 0., floor);
        let (wall, vault) = (floor + 2.2, 1.7);
        s.room(
            LIMESTONE,
            [-0.4, 0., 6., 5.6],
            1.,
            [0., wall],
            [NONE, [1.2, floor + 1.7], NONE, NONE],
        );
        s.room(
            LIMESTONE,
            [5.6, 0., 5., 5.6],
            1.,
            [0., wall],
            [[1.3, floor + 1.8], [1.4, floor + 1.8], NONE, NONE],
        );
        for (x, l) in [(-0.4, 4.), (5.6, 3.)] {
            barrel(s, [x, l], wall, [1.8, vault], 0.6);
        }
        // Ten women, a metre and twenty high, their arms up under the beam.
        for i in 0..10 {
            let (p, out) = match i {
                0..=2 => (Vec2::new(-2.2, 1.1 * (i as f32 - 1.)), Vec2::X),
                3..=5 => (Vec2::new(-1.6 + 1.1 * (i - 3) as f32, 1.62), Vec2::NEG_Y),
                6..=8 => (Vec2::new(-1.6 + 1.1 * (i - 6) as f32, -1.62), Vec2::Y),
                _ => (Vec2::new(1.4, 1.62), Vec2::NEG_Y),
            };
            let lo = floor + 0.62;
            s.block(LIMESTONE, [p.x, p.y, 0.4, 0.4], floor, lo);
            s.figure(PAINTED, p, lo, 1.2);
            for side in [-1., 1.] {
                let hand = p + out.perp() * side * 0.26;
                s.beam(PAINTED, point(p, lo + 0.92), point(hand, lo + 1.16), 0.05);
            }
            s.block(MARBLE, [p.x, p.y, 0.5, 0.5], lo + 1.2, lo + 1.42);
        }
        for (x, z, l, w) in [
            (-2.2, 0., 0.5, 3.6),
            (-0.4, 1.62, 3.4, 0.5),
            (-0.4, -1.62, 3.4, 0.5),
        ] {
            s.block(LIMESTONE, [x, z, l, w], wall - 0.16, wall + 0.14);
        }
        // A bed of stone.
        s.block(MARBLE, [-1.2, 0.8, 1., 0.8], floor, floor + 0.36);
        // The passage out through the mound, and its carved gate.
        s.block(PATCH, [20.8, 0., 25.6, 2.], 0., floor);
        for side in [-1., 1.] {
            let high = if now { 2.9 } else { 2.6 };
            s.block(RUBBLE, [20.8, side * 1.4, 25.6, 0.8], 0., floor + high);
            s.block(LIMESTONE, [8.3, side * 0.98, 0.4, 0.42], floor, floor + 2.1);
        }
        s.block(LIMESTONE, [8.3, 0., 0.5, 2.6], floor + 2.1, floor + 2.6);
        if s.near() {
            // Heads of oxen and wreaths over the gate.
            for z in [-0.8, 0., 0.8] {
                s.block(MARBLE, [8.58, z, 0.1, 0.26], floor + 2.2, floor + 2.5);
            }
        }
        let top = floor + 2.6;
        s.block(RUBBLE, [14., 0., 11., 3.2], top, top + 0.4);
    });
    if now {
        // The door and the porch of today.
        s.with_finish(Finish::Plaster, |s| {
            for side in [-1., 1.] {
                s.block(PATCH, [31., side * 2.4, 4., 1.2], 0., 4.);
            }
            s.block(STEEL, [31., 0., 5., 6.6], 4., 4.4);
        });
    }
}

const PAINTED: Colour = [226, 196, 150];

/// A barrel vault over `[x, long]`, `half` wide, open at the ends inside its walls.
fn barrel(s: &mut Site, [x, long]: [f32; 2], lo: f32, [half, rise]: [f32; 2], t: f32) {
    let n = s.steps(10, 6, 4);
    let on = |i: usize, d: f32| {
        let (sin, cos) = (PI * i as f32 / n as f32).sin_cos();
        Vec2::new((half + d) * cos, (rise + d) * sin)
    };
    let mut line: Vec<_> = (0..=n).map(|i| on(i, 0.)).collect();
    line.extend((0..=n).rev().map(|i| on(i, t)));
    s.pierced(LIMESTONE, Vec3::new(x, lo, 0.), Vec2::Y, &line, long);
    for i in 0..n {
        let p = (on(i, 0.5 * t) + on(i + 1, 0.5 * t)) * 0.5;
        let size = (on(i, 0.5 * t) - on(i + 1, 0.5 * t)).abs() + 0.3;
        s.m.collide(Vec3::new(x, lo + p.y, p.x), Vec3::new(long, size.y, size.x));
    }
    // The two ends, walled up above the doors.
    let end: Vec<_> = (0..=n).map(|i| on(i, 0.3)).collect();
    for side in [-1., 1.] {
        let at = Vec3::new(x + side * 0.5 * (long + 0.6), lo, 0.);
        s.pierced(LIMESTONE, at, Vec2::Y, &end, 0.6);
        s.m.collide(
            at + Vec3::Y * 0.4 * rise,
            Vec3::new(0.6, 0.8 * rise, 1.6 * half),
        );
    }
}
