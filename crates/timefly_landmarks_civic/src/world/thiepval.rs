//! The Memorial to the Missing of the Somme at Thiepval, by Edwin Lutyens: arches on arches of brick and
//! white stone, and on the white stone 72,000 names. The graves lie to the west (`+z`).
use super::*;

const BRICK: Colour = [170, 98, 76];
const STONE: Colour = [230, 224, 206];
const GRAVE: Colour = [238, 236, 228];
const CROSS: Colour = [150, 146, 138];
/// The top of the steps, where the names begin.
const FLOOR: f32 = 6.1;

/// A block with a round arch along `z` and a lower one along `x`, both open: its half width along `x`
/// and `z`, its foot and top, then each arch's half width and the height of its crown over the foot.
struct Pier {
    at: Vec2,
    half: Vec2,
    lo: f32,
    hi: f32,
    through: [f32; 2],
    across: [f32; 2],
}

impl Pier {
    fn build(&self, s: &mut Site) {
        let [a, high] = self.through;
        let [b, low] = self.across;
        // Four legs, the crowns over the lower arch, then the block above the higher one.
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                let (l, w) = (self.half.x - a, self.half.y - b);
                let c = self.at + Vec2::new(sx * (a + 0.5 * l), sz * (b + 0.5 * w));
                s.block(
                    STONE,
                    [c.x, c.y, l + 0.16, w + 0.16],
                    self.lo,
                    self.lo + 5.6,
                );
                s.block(BRICK, [c.x, c.y, l, w], self.lo + 5.6, self.lo + low);
                s.block(
                    STONE,
                    [c.x, c.y, l + 0.3, w + 0.3],
                    self.lo + low - b - 0.7,
                    self.lo + low - b,
                );
            }
        }
        for side in [-1., 1.] {
            if high >= low {
                let x = self.at.x + side * 0.5 * (self.half.x + a);
                s.block(
                    BRICK,
                    [x, self.at.y, self.half.x - a, 2. * self.half.y],
                    self.lo + low,
                    self.lo + high,
                );
                self.vault(s, [b, low], Vec2::X, [side * a, side * self.half.x]);
            } else {
                let z = self.at.y + side * 0.5 * (self.half.y + b);
                s.block(
                    BRICK,
                    [self.at.x, z, 2. * self.half.x, self.half.y - b],
                    self.lo + high,
                    self.lo + low,
                );
                self.vault(s, [a, high], Vec2::Y, [side * b, side * self.half.y]);
            }
        }
        s.block(
            BRICK,
            [self.at.x, self.at.y, 2. * self.half.x, 2. * self.half.y],
            self.lo + high.max(low),
            self.hi,
        );
        if high >= low {
            self.vault(s, [a, high], Vec2::Y, [-self.half.y, self.half.y]);
        } else {
            self.vault(s, [b, low], Vec2::X, [-self.half.x, self.half.x]);
        }
        s.block(
            STONE,
            [
                self.at.x,
                self.at.y,
                2. * self.half.x + 0.8,
                2. * self.half.y + 0.8,
            ],
            self.hi - 1.1,
            self.hi - 0.2,
        );
    }

    /// The round head of an arch that runs along `way` between two places on it.
    fn vault(&self, s: &mut Site, [half, crown]: [f32; 2], way: Vec2, [from, to]: [f32; 2]) {
        let side = Vec2::new(way.y, way.x);
        let n = s.steps(10, 6, 3);
        let turn = |i: usize| Vec2::from_angle(PI * i as f32 / n as f32) * half;
        let y = self.lo + crown;
        let foot = y - half;
        let p = |w: f32, q: Vec2| point(self.at + way * w + side * q.x, foot + q.y);
        for i in 0..n {
            let (a, b) = (turn(i), turn(i + 1));
            face(
                s.m.part(STONE),
                &[p(from, a), p(from, b), p(to, b), p(to, a)],
                point(-side * (a.x + b.x), -(a.y + b.y)),
            );
            for (w, out) in [(from, (from - to).signum()), (to, (to - from).signum())] {
                let up = |q: Vec2| Vec2::new(q.x, half);
                face(
                    s.m.part(BRICK),
                    &[p(w, a), p(w, b), p(w, up(b)), p(w, up(a))],
                    point(way * out, 0.),
                );
            }
            let (c, size) = (0.5 * (a + b), (a - b).abs());
            let h = half - c.y;
            if h > 0.1 {
                let mid = p(0.5 * (from + to), Vec2::new(c.x, half - 0.5 * h));
                let l = (to - from).abs();
                s.m.collide(
                    mid,
                    Vec3::new(way.x * l + side.x * size.x, h, way.y * l + side.y * size.x),
                );
            }
        }
    }
}

pub(super) fn arch(s: &mut Site) {
    s.block(TURF, [0., 14., 124., 160.], 0., LOW);
    for i in 0..6 {
        let g = 2.6 * i as f32;
        let y = LOW + (FLOOR - LOW) * (i as f32 + 1.) / 6.;
        s.block(
            STONE,
            [0., 0., 66. - g, 60. - g],
            if i == 0 { 0.2 } else { y - 1.4 },
            y,
        );
    }
    // Four arches at the corners, four between them that are higher, and the great one over all.
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            Pier {
                at: Vec2::new(sx * 15.2, sz * 12.4),
                half: Vec2::new(5.7, 5.3),
                lo: FLOOR,
                hi: FLOOR + 17.,
                through: [2.4, 10.6],
                across: [1.9, 7.6],
            }
            .build(s);
        }
        let side = Pier {
            at: Vec2::new(sx * 12.2, 0.),
            half: Vec2::new(5.4, 7.1),
            lo: FLOOR,
            hi: FLOOR + 25.,
            through: [1.9, 9.4],
            across: [3.4, 14.6],
        };
        side.build(s);
    }
    great(s);
    // A wreath for each battle.
    if s.near() {
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                for x in [-4., 4.] {
                    let p = Vec3::new(sx * 15.2 + x, FLOOR + 13.4, sz * 17.75);
                    s.rod(STONE, p, p + Vec3::Z * sz * 0.2, 1.1);
                    s.rod(BRICK, p, p + Vec3::Z * sz * 0.24, 0.7);
                }
            }
        }
    }
    let stone = [0., 0., 3.6, 1.1];
    s.block(STONE, stone, FLOOR - 0.1, FLOOR + 1.2);
    graves(s);
}

/// The tall arch, open from east to west, and what stands on it, each step narrower.
fn great(s: &mut Site) {
    let foot = FLOOR + 25.;
    let (half, crown) = (5.6, 22.4);
    let core = Pier {
        at: Vec2::ZERO,
        half: Vec2::new(8.6, 9.4),
        lo: FLOOR,
        hi: foot + 3.,
        through: [half, crown],
        across: [3.4, 14.6],
    };
    core.build(s);
    let mut lo = foot + 2.8;
    for (l, w, high) in [(15., 16.4, 5.), (12.6, 13.4, 4.2), (10., 10.4, 3.4)] {
        s.block(BRICK, [0., 0., l, w], lo, lo + high);
        s.block(
            STONE,
            [0., 0., l + 0.7, w + 0.7],
            lo + high - 0.7,
            lo + high,
        );
        lo += high - 0.1;
    }
    for x in [-2.6, 2.6] {
        s.beam(
            STONE,
            Vec3::new(x, lo - 0.1, 0.),
            Vec3::new(x, FLOOR + 43., 0.),
            0.16,
        );
    }
}

/// Three hundred British stones and three hundred French crosses, and a cross between them.
fn graves(s: &mut Site) {
    let [rows, long] = [s.steps(10, 10, 5), s.steps(30, 15, 6)];
    for side in [-1., 1.] {
        for i in 0..rows {
            for j in 0..long {
                let x = side * (6. + 27. * (j as f32 + 0.5) / long as f32);
                let z = 48. + 34. * i as f32 / rows as f32;
                if side < 0. {
                    let part = s.m.part(GRAVE);
                    block_at(part, [x, z, 0.42, 0.12], LOW - 0.1, LOW + 0.85);
                } else {
                    let part = s.m.part(CROSS);
                    block_at(part, [x, z, 0.14, 0.12], LOW - 0.1, LOW + 0.95);
                    block_at(part, [x, z, 0.6, 0.11], LOW + 0.55, LOW + 0.7);
                }
            }
        }
    }
    let z = 86.;
    s.block(STONE, [0., z, 4.6, 4.6], 0.3, 1.5);
    s.block(STONE, [0., z, 2.6, 2.6], 1.5, 2.4);
    s.beam(STONE, Vec3::new(0., 2.4, z), Vec3::new(0., 9.2, z), 0.26);
    s.beam(STONE, Vec3::new(-1.7, 7.6, z), Vec3::new(1.7, 7.6, z), 0.24);
}

fn block_at(part: &mut crate::geometry::Builder, [x, z, l, w]: [f32; 4], lo: f32, hi: f32) {
    let half = Vec2::new(0.5 * l, 0.5 * w);
    crate::parts::block(
        part,
        point(Vec2::new(x, z) - half, lo),
        point(Vec2::new(x, z) + half, hi),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interiors::probe::blocked;

    #[test]
    fn the_great_arch_at_thiepval_is_open_both_ways() {
        let m = super::super::build("thiepval-memorial", Some("now"), None, Lod::Full)
            .expect("thiepval-memorial");
        for leg in [
            [[0., 14., 40.], [0., 14., -40.]],
            [[40., 8., 0.], [-40., 8., 0.]],
        ] {
            let hit = blocked(&m, leg[0].into(), leg[1].into());
            assert_eq!(hit, None, "thiepval-memorial now");
        }
    }
}
