//! What Korea's palaces, schools and forts share: tiled walls, brick battlements and burnt halls.

use super::greek::order::spread;
use super::masonry::LOW;
use super::*;

const TILE: Colour = [86, 88, 90];
const GRANITE: Colour = [190, 184, 170];
const SHADE: Colour = [52, 44, 40];
/// The stones of a gate, and the bricks of its parapet.
pub const BLOCKS: Colour = [184, 174, 154];
pub const BRICKS: Colour = [112, 104, 98];

impl Site<'_> {
    /// A wall of stones and clay with a roof of its own.
    pub fn tiled_wall(&mut self, [a, b]: [Vec2; 2], h: f32) {
        self.walling(GRANITE, [a, b], 0.7, [0., LOW + 0.5 * h]);
        self.walling([176, 146, 116], [a, b], 0.6, [LOW + 0.5 * h, LOW + h]);
        self.walling(TILE, [a, b], 1.3, [LOW + h, LOW + h + 0.25]);
        self.walling(TILE, [a, b], 0.6, [LOW + h + 0.2, LOW + h + 0.5]);
    }

    /// Tiled walls round `[x, z, l, w]` with a way in, `gap` wide, in the middle of the front.
    pub fn walled_yard(&mut self, [x, z, l, w]: [f32; 4], h: f32, gap: f32) {
        let at = |u: f32, v: f32| Vec2::new(x + 0.5 * u * l, z + 0.5 * v * w);
        self.tiled_wall([at(-1., -1.), at(1., -1.)], h);
        for side in [-1., 1.] {
            self.tiled_wall([at(side, -1.), at(side, 1.)], h);
            let post = Vec2::new(x + side * 0.5 * gap, z + 0.5 * w);
            self.tiled_wall([at(side, 1.), post], h);
        }
    }

    /// Low broken foundations where a hall of `[x, z, l, w]` burnt down on its terrace.
    pub fn charred(&mut self, [x, z, l, w]: [f32; 4], lo: f32) {
        self.block([96, 88, 78], [x, z, l, w], lo - 0.2, lo + 0.12);
        let n = self.steps(9, 7, 5);
        for i in 0..n {
            for v in [-0.46, 0.46] {
                let u = l * ((i as f32 + 0.5) / n as f32 - 0.5);
                let h = 0.5 + 1.6 * spread(i * 7 + (v > 0.) as usize * 3);
                self.block(SHADE, [x + u, z + v * w, 0.7, 0.7], lo, lo + h);
            }
        }
    }
}

/// A battlement: a wall from `a` to `b` with a parapet of brick along its outer side.
pub fn rampart(s: &mut Site, [a, b]: [Vec2; 2], thick: f32, h: f32) {
    s.walling(BLOCKS, [a, b], thick, [0., LOW + h]);
    let way = (b - a).normalize();
    // Outward is to the left of the way.
    let out = -way.perp() * (0.5 * thick - 0.4);
    let n = (a.distance(b) / 5.).ceil() as usize;
    for i in 0..n {
        let [p, q] = [i, i + 1].map(|k| a.lerp(b, k as f32 / n as f32) + out);
        s.walling(
            BRICKS,
            [p.lerp(q, 0.12), p.lerp(q, 0.88)],
            0.8,
            [LOW + h - 0.1, LOW + h + 1.5],
        );
    }
}

/// The way through a wall: half round overhead, along `z`.
pub fn vault(s: &mut Site, p: Vec2, [r, h, long]: [f32; 3]) {
    let n = s.steps(8, 6, 4);
    let spring = LOW + h - r - 0.4;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| Vec2::from_angle(PI * k as f32 / n as f32) * r);
        let mid = 0.5 * (a + b);
        let ends = [-0.5 * long, 0.5 * long];
        let at = |q: Vec2, z: f32| Vec3::new(p.x + q.x, spring + q.y.max(0.), p.y + z);
        let quad = [
            at(a, ends[0]),
            at(b, ends[0]),
            at(b, ends[1]),
            at(a, ends[1]),
        ];
        face(s.m.part(BRICKS), &quad, Vec3::new(-mid.x, -mid.y, 0.));
        // What is between the round and the square of the opening.
        for end in ends {
            let top = |q: Vec2| Vec3::new(p.x + q.x, LOW + h, p.y + end);
            let side = [at(a, end), at(b, end), top(b), top(a)];
            face(s.m.part(BLOCKS), &side, Vec3::Z * end);
        }
        let lo = spring + a.y.min(b.y).max(0.);
        if LOW + h - lo > 0.1 {
            let size = Vec3::new((a.x - b.x).abs(), LOW + h - lo, long);
            s.m.collide(Vec3::new(p.x + mid.x, 0.5 * (lo + LOW + h), p.y), size);
        }
    }
}
