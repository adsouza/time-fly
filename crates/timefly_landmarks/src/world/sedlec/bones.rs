//! Bones, up close: skulls, long bones and heaps of bone ends, and the pyramids stacked of them.
use super::*;
use crate::geometry::Builder;
use crate::ornament::Panel;

const PALE: Colour = [206, 184, 142];
const AGED: Colour = [168, 142, 100];
pub(super) const HOLLOW: Colour = [58, 46, 36];
/// The bones' own tones, for the checks.
#[cfg(test)]
pub(super) const TONES: [Colour; 2] = [PALE, AGED];
/// The dust and shade between stacked bones.
const DEEP: Colour = [122, 104, 78];
const TIMBER: Colour = [84, 62, 44];

/// Bones gathered to be drawn together, in two tones and the dark of their hollows.
#[derive(Default)]
pub(super) struct Heap {
    pale: Builder,
    aged: Builder,
    hollow: Builder,
    count: u32,
}

impl Heap {
    /// The tone of the next bone, a few in a row alike by chance and no two heaps the same.
    fn next(&mut self) -> &mut Builder {
        self.count += 1;
        let h = self.count.wrapping_mul(0x9E37_79B9);
        if (h ^ h >> 15).is_multiple_of(3) {
            &mut self.aged
        } else {
            &mut self.pale
        }
    }

    /// A long bone from `a` to `b`, its shaft `r` thick (its radius) and swelling to its ends.
    pub(super) fn bone(&mut self, a: Vec3, b: Vec3, r: f32) {
        let part = self.next();
        let axis = (b - a).normalize_or(Vec3::Y);
        let u = axis.any_orthonormal_vector();
        let w = axis.cross(u);
        let long = (b - a).length();
        let end = (2.2 * r).min(0.3 * long);
        let ring = |t: f32, r: f32| {
            [0., 1., 2.].map(|k| {
                let d = Vec2::from_angle(TAU * k / 3.) * r;
                a + axis * t + u * d.x + w * d.y
            })
        };
        let rings = [
            ring(end, 1.9 * r),
            ring(0.5 * long, 0.9 * r),
            ring(long - end, 1.9 * r),
        ];
        for k in 0..3 {
            let j = (k + 1) % 3;
            let out = rings[0][k] + rings[0][j] - 2. * (a + axis * end);
            face(part, &[a, rings[0][k], rings[0][j]], out - axis * r);
            face(part, &[b, rings[2][k], rings[2][j]], out + axis * r);
            for w in rings.windows(2) {
                face(part, &[w[0][k], w[0][j], w[1][j], w[1][k]], out);
            }
        }
    }

    /// A skull `size` metres high about `c`, looking along `out`.
    pub(super) fn skull(&mut self, c: Vec3, out: Vec3, size: f32) {
        let f = out.normalize_or(Vec3::X);
        let right = f.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(f);
        let at = |x: f32, y: f32, z: f32| c + (right * x + up * y + f * z) * size;
        // From the jaw to the crown: the height, half the width, how far it reaches forward and
        // back.
        let ring = |[y, w, front, back]: [f32; 4]| {
            [
                at(0.6 * w, y, front),
                at(w, y, 0.3 * (front - back)),
                at(0.6 * w, y, -back),
                at(-0.6 * w, y, -back),
                at(-w, y, 0.3 * (front - back)),
                at(-0.6 * w, y, front),
            ]
        };
        let rings = [
            [-0.5, 0.2, 0.34, 0.02],
            [-0.14, 0.33, 0.4, 0.36],
            [0.16, 0.38, 0.42, 0.52],
            [0.4, 0.27, 0.26, 0.38],
        ]
        .map(ring);
        let part = self.next();
        let mid = at(0., 0., -0.05);
        for w in rings.windows(2) {
            for k in 0..6 {
                let j = (k + 1) % 6;
                let quad = [w[0][k], w[0][j], w[1][j], w[1][k]];
                face(part, &quad, 0.25 * quad.iter().sum::<Vec3>() - mid);
            }
        }
        let top = at(0., 0.5, -0.06);
        for k in 0..6 {
            face(part, &[rings[3][k], rings[3][(k + 1) % 6], top], up);
        }
        face(part, &rings[0], -up);
        // The sockets and the nose lie on the flat of the face.
        let on = |x: f32, y: f32| at(x, y, if y < -0.14 { 0.4 } else { 0.42 } + 0.01);
        for k in [-1., 1.] {
            let eye = [(0.04, 0.02), (0.04, 0.12), (0.18, 0.13), (0.18, -0.02)];
            face(&mut self.hollow, &eye.map(|(x, y)| on(k * x, y)), f);
        }
        let nose = [on(-0.04, -0.13), on(0.04, -0.13), on(0., -0.02)];
        face(&mut self.hollow, &nose, f);
    }

    /// The end of a bone lying in a stack: a stud on a surface at `p`, facing `out`.
    pub(super) fn stud(&mut self, p: Vec3, out: Vec3, r: f32) {
        let part = self.next();
        let u = Quat::from_axis_angle(out, 7. * p.x + 11. * p.y + 5. * p.z)
            * out.any_orthonormal_vector();
        let w = out.cross(u);
        let corner = [u, w, -u, -w].map(|d| p + d * r);
        for k in 0..4 {
            let (a, b) = (corner[k], corner[(k + 1) % 4]);
            face(
                part,
                &[a, b, p + out * 0.75 * r],
                0.5 * (a + b) - p + out * r,
            );
        }
    }

    /// The face of a skull stacked in a heap, `size` metres high, looking along `out` from the
    /// surface at `c`. The rest of it is buried.
    fn mask(&mut self, c: Vec3, out: Vec3, size: f32) {
        let right = out.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(out);
        let at = |x: f32, y: f32, z: f32| c + (right * x + up * y + out * z) * size;
        let rim = [
            at(0.16, -0.5, 0.1),
            at(0.42, 0.1, 0.),
            at(0.24, 0.48, 0.),
            at(-0.24, 0.48, 0.),
            at(-0.42, 0.1, 0.),
            at(-0.16, -0.5, 0.1),
        ];
        let brow = [at(0.22, 0.2, 0.36), at(-0.22, 0.2, 0.36)];
        let chin = at(0., -0.42, 0.32);
        let part = self.next();
        let [a, b, c, d, e, f] = rim;
        for shape in [
            &[a, b, brow[0], chin][..],
            &[b, c, brow[0]],
            &[c, d, brow[1], brow[0]],
            &[d, e, brow[1]],
            &[e, f, chin, brow[1]],
            &[brow[0], brow[1], chin],
        ] {
            face(part, shape, out);
        }
        for k in [-1., 1.] {
            let eye = [(0.035, -0.1), (0.05, 0.12), (0.21, 0.1), (0.15, -0.12)];
            let on = |(x, y): (f32, f32)| at(k * x, y, 0.37);
            face(&mut self.hollow, &eye.map(on), out);
        }
    }

    pub(super) fn draw(self, m: &mut Model) {
        for (b, colour) in [(self.pale, PALE), (self.aged, AGED)] {
            m.smooth_part(colour).append_shifted(&b, Vec3::ZERO);
        }
        m.part(HOLLOW).append_shifted(&self.hollow, Vec3::ZERO);
    }
}

/// A pyramid's outline: its apothem and height, as parts of the whole, at each storey's floor.
const STOREYS: [(f32, f32); 6] = [
    (1., 0.),
    (0.98, 0.22),
    (0.92, 0.43),
    (0.8, 0.63),
    (0.6, 0.82),
    (0.34, 1.),
];

/// A row of skulls and the row of bone ends over it, up a pyramid's side.
const COURSE: f32 = 0.5;

/// The bones of the lower chapel: heaped loose in its corners at first, then stacked in six
/// pyramids, of which four are left once Rint has used the other two.
pub(super) fn pyramids(s: &mut Site, stage: Stage) {
    let mut heap = Heap::default();
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let c = Vec2::new(x, z) * 7.05;
            let size = if stage == Stage::Gothic {
                [2.4, 1.3]
            } else {
                [2.55, 4.7]
            };
            pyramid(s, &mut heap, c, size, stage);
        }
    }
    if matches!(stage, Stage::Pyramids | Stage::Santini) {
        for z in [-1., 1.] {
            pyramid(s, &mut heap, Vec2::new(0., z * 7.7), [2.3, 4.6], stage);
        }
    }
    heap.draw(&mut s.m);
}

/// One pyramid, eight-sided and five storeys high, `size` its apothem and height. Its sides
/// toward the walls, that nothing can see, are left plain.
fn pyramid(s: &mut Site, heap: &mut Heap, c: Vec2, [apothem, height]: [f32; 2], stage: Stage) {
    let corner = 1. / (PI / 8.).cos();
    let rows = STOREYS.map(|(r, y)| (r * apothem, FLOOR + y * height));
    let core: Vec<(f32, f32)> = rows.iter().map(|&(r, y)| (r * corner, y)).collect();
    crate::parts::lathe(s.m.part(DEEP), c, &core, 8, PI / 8.);
    let away = c.normalize();
    for side in 0..8 {
        let out = radial(side, 8);
        if out.dot(away) > 0.5 {
            continue;
        }
        for w in rows.windows(2) {
            storey(heap, c, out, [w[0], w[1]], out.dot(away) < -0.1);
        }
    }
    for w in rows.windows(2) {
        let ((r0, y0), (r1, y1)) = (w[0], w[1]);
        let r = 0.5 * (r0 + r1);
        for size in [[2., 0.83], [0.83, 2.], [1.42, 1.42]] {
            let plan = Vec2::from(size) * r;
            let mid = 0.5 * (y0 + y1);
            s.m.collide(point(c, mid), v(plan.x, y1 - y0, plan.y));
        }
    }
    if stage == Stage::Gothic {
        return;
    }
    let part = s.m.part(TIMBER);
    let edge = |k: usize, (r, y): (f32, f32)| {
        point(
            c + Vec2::from_angle(PI * (k as f32 + 0.5) / 4.) * (r * corner + 0.08),
            y,
        )
    };
    for k in 0..8 {
        for &row in &rows[1..] {
            wire(part, edge(k, row), edge(k + 1, row), 0.05);
        }
        for w in rows.windows(2) {
            wire(part, edge(k, w[0]), edge(k, w[1]), 0.05);
        }
    }
    // The crawlway through it, between two skulls.
    let front = -away;
    let mouth = Panel::wall(point(c + front * (apothem + 0.06), FLOOR), point(front, 0.));
    let arch = [
        [-0.3, 0.35],
        [0.3, 0.35],
        [0.3, 0.8],
        [0., 1.05],
        [-0.3, 0.8],
    ]
    .map(Vec2::from);
    mouth.paint(&mut s.m, HOLLOW, 0.06, &arch);
    for x in [-0.45, 0.45] {
        heap.skull(
            mouth.point(Vec2::new(x, 0.5)) + point(front * 0.1, 0.),
            point(front, 0.),
            0.24,
        );
    }
    if stage >= Stage::Santini {
        crown(s, point(c, FLOOR + height + 0.35));
    }
}

/// The skulls and the ends of the long bones stacked in one storey of one side, course on
/// course: a row of skulls, then a row of bone ends. A side seen only aslant, along the wall,
/// is all bone ends.
fn storey(heap: &mut Heap, c: Vec2, out: Vec2, rows: [(f32, f32); 2], skulls: bool) {
    let [(r0, y0), (r1, y1)] = rows;
    let lean = Vec2::new(r0 - r1, y1 - y0);
    let normal = point(out * lean.y, lean.x).normalize();
    let courses = (lean.length() / COURSE).round().max(1.) as usize;
    let mut row = |t: f32, step: f32, skull: bool| {
        let (r, y) = (r0 + (r1 - r0) * t, y0 + (y1 - y0) * t);
        let half = r * (PI / 8.).tan();
        let across = (2. * half / step).round().max(1.) as usize;
        for k in 0..across {
            let u = half * (2. * (k as f32 + 0.5) / across as f32 - 1.);
            let shift = 0.02 * (((k * 5 + (31. * y) as usize) % 3) as f32 - 1.);
            let p = point(c + out * r + out.perp() * (u + shift), y + shift);
            if skull {
                heap.mask(p, normal, 0.31);
            } else {
                heap.stud(p, normal, 0.42 * step + shift);
            }
        }
    };
    for i in 0..courses {
        let at = |t: f32| (i as f32 + t) / courses as f32;
        if skulls {
            row(at(0.34), 0.29, true);
            row(at(0.84), 0.22, false);
        } else {
            row(at(0.25), 0.3, false);
            row(at(0.75), 0.3, false);
        }
    }
}

/// The gilt wooden crown that hangs over a pyramid.
fn crown(s: &mut Site, p: Vec3) {
    let c = p.xz();
    castles::round(&mut s.m, GILT, c, &[(0.3, p.y), (0.34, p.y + 0.12)], 8);
    let part = s.m.part(GILT);
    for k in 0..8 {
        let d = radial(k, 8);
        let bow = [(0.33, 0.12), (0.4, 0.34), (0.2, 0.5), (0., 0.5)];
        for w in bow.windows(2) {
            let at = |(r, y): (f32, f32)| point(c + d * r, p.y + y);
            wire(part, at(w[0]), at(w[1]), 0.025);
        }
    }
}
