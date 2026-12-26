//! Shared Jordan `Site::lights` helper.

use super::anatolia::arch;
use super::*;

impl Site<'_> {
    pub fn lights(&mut self, c: Colour, at: Vec3, out: Vec2, [n, gap]: [f32; 2], size: [f32; 2]) {
        let line = arch(size[0], size[1], false, self.steps(5, 2, 1));
        for i in 0..n as usize {
            let u = gap * (i as f32 - 0.5 * (n - 1.));
            self.relief(c, at + point(out.perp(), 0.) * u, out, &line, 0.06);
        }
    }
}
