//! The habitat groups: a lit window in a dark wall, a painted country behind it, and an animal
//! before that. Which animal stands in which window is a guess.
use super::*;
use crate::geometry::Builder;
use crate::parts::wire;

/// An animal for a window: how long and high its body is, its neck, its coat and its horns.
struct Beast {
    long: f32,
    legs: f32,
    deep: f32,
    neck: [f32; 2],
    head: f32,
    horns: f32,
    coat: Colour,
}

const BEASTS: [Beast; 7] = [
    // Kudu, buffalo, giraffe, lion, zebra, rhinoceros, bongo.
    beast(1.5, 0.95, 0.5, [0.45, 0.6], 0.4, 0.75, [142, 114, 84]),
    beast(1.9, 0.8, 0.8, [0.45, 0.1], 0.5, 0.35, [62, 54, 50]),
    beast(1.4, 1.3, 0.6, [0.5, 1.3], 0.35, 0.12, [186, 142, 82]),
    beast(1.6, 0.6, 0.45, [0.35, 0.2], 0.4, 0., [190, 150, 94]),
    beast(1.5, 0.8, 0.6, [0.45, 0.45], 0.42, 0., [214, 206, 192]),
    beast(2.2, 0.65, 0.85, [0.5, 0.], 0.6, 0.45, [118, 110, 100]),
    beast(1.5, 0.8, 0.6, [0.4, 0.35], 0.38, 0.5, [150, 78, 44]),
];

const fn beast(
    long: f32,
    legs: f32,
    deep: f32,
    neck: [f32; 2],
    head: f32,
    horns: f32,
    coat: Colour,
) -> Beast {
    Beast {
        long,
        legs,
        deep,
        neck,
        head,
        horns,
        coat,
    }
}

const SKIES: [Colour; 3] = [[158, 190, 206], [222, 190, 146], [176, 196, 190]];
const HILLS: [Colour; 3] = [[116, 134, 128], [158, 124, 98], [94, 118, 88]];
const LANDS: [Colour; 3] = [[166, 146, 92], [176, 142, 92], [104, 112, 62]];

impl Beast {
    /// Stands it at `at`, looking along `way`.
    fn draw(&self, b: &mut Builder, at: Vec3, way: Vec3) {
        let side = way.cross(Vec3::Y);
        let on = |x: f32, y: f32, z: f32| at + way * x + Vec3::Y * y + side * z;
        let turn = Quat::from_rotation_arc(Vec3::X, way);
        let back = self.legs + 0.5 * self.deep;
        let half = 0.5 * self.long;
        let thick = 0.42 * self.deep;
        b.prism(
            on(-half, back, 0.),
            on(half, back + 0.06, 0.),
            0.5 * self.deep,
        );
        for x in [-0.8 * half, 0.8 * half] {
            for z in [-thick, thick] {
                wire(
                    b,
                    on(x, back, 0.6 * z),
                    on(x, 0., 0.7 * z),
                    0.13 * self.deep,
                );
            }
        }
        let [on_x, up] = self.neck;
        let poll = on(half + on_x, back + 0.2 * self.deep + up, 0.);
        b.prism(on(0.8 * half, back + 0.1, 0.), poll, 0.24 * self.deep);
        b.cuboid(
            poll + way * 0.3 * self.head,
            v(self.head, 0.5 * self.head, 0.42 * self.head),
            turn * Quat::from_rotation_z(-0.4),
        );
        if self.horns > 0. {
            for z in [-0.12, 0.12] {
                let root = poll + side * z + Vec3::Y * 0.15 * self.head;
                let tip = root + (Vec3::Y - 0.3 * way) * self.horns + side * 1.4 * z;
                wire(b, root, tip, 0.035);
            }
        }
        wire(
            b,
            on(-half, back, 0.),
            on(-half - 0.15, 0.8 * self.legs, 0.),
            0.04,
        );
    }
}

/// A window `[w, h]` large with its foot at `foot`, `u` along `face`.
pub(super) fn window(s: &mut Site, face: Wall, u: f32, [w, h]: [f32; 2], foot: f32, kind: usize) {
    let half = w / 2.;
    let top = foot + h;
    let deep = 0.75;
    let tone = kind % 3;
    let m = &mut s.m;
    let sky = Opening::new(u, w, foot, top, Head::Flat);
    face.pane(m.part(SKIES[tone]), sky, 0.03);
    face.bar(
        m.part(LANDS[tone]),
        [u - half, u + half],
        [foot, foot + 0.12],
        [0., deep - 0.1],
    );
    let hill = |t: f32| foot + h * (0.34 + 0.13 * (5. * t + kind as f32).sin());
    let far: Vec<Vec3> = (0..=4)
        .map(|k| k as f32 / 4.)
        .map(|t| face.point(u - half + w * t, hill(t), 0.06))
        .chain([
            face.point(u + half, foot, 0.06),
            face.point(u - half, foot, 0.06),
        ])
        .collect();
    crate::parts::face(m.part(HILLS[tone]), &far, point(face.out, 0.));
    // The case round it.
    let b = m.part(BRONZE);
    let t = 0.16;
    face.bar(b, [u - half - t, u - half], [foot - t, top + t], [0., deep]);
    face.bar(b, [u + half, u + half + t], [foot - t, top + t], [0., deep]);
    face.bar(b, [u - half, u + half], [top, top + t], [0., deep]);
    face.bar(b, [u - half, u + half], [foot - t, foot], [0., deep]);
    let mid = face.point(u, (foot + top) / 2., deep / 2.);
    let along = v2(face.out.y, -face.out.x).abs() * w + face.out.abs() * deep;
    m.collide(mid, v(along.x, h, along.y));
    if s.full() {
        let at = face.point(u - 0.12 * w, foot + 0.12, 0.38);
        let way = (face.point(1., 0., 0.) - face.point(0., 0., 0.)).normalize();
        let way = if kind.is_multiple_of(2) { way } else { -way };
        let beast = &BEASTS[kind % BEASTS.len()];
        beast.draw(s.m.part(beast.coat), at, way);
    }
}

/// `n` windows along `len` metres of `face`, but for those over a way through at `clear`.
pub(super) fn row(
    s: &mut Site,
    face: Wall,
    len: f32,
    n: usize,
    [size_w, size_h, foot]: [f32; 3],
    clear: Option<[f32; 2]>,
    seed: usize,
) {
    for (k, u) in crate::world::facade::bays(len, n).enumerate() {
        let shut = clear.is_some_and(|[at, half]| (u - at).abs() < half + size_w / 2. + 0.4);
        if !shut {
            window(s, face, u, [size_w, size_h], foot, seed + k);
        }
    }
}
