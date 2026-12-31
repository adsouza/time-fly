//! Japan at work: a silk mill, farmhouses with silkworms in the roof, a church built for sailors,
//! and the hall that was left standing under the first atomic bomb.
use super::*;
use timefly_landmarks_kit::world::east_asia::sides;

mod gassho;
mod hiroshima;
mod oura;
mod tomioka;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "hiroshima-peace-memorial" => hiroshima::hall(s),
        "shirakawa-go" => gassho::village(s),
        "tomioka-silk-mill" => tomioka::mill(s),
        "oura-cathedral" => oura::cathedral(s),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

impl Site<'_> {
    /// `n` openings `wide` across in the wall from `a` to `b` that looks to the right of the way
    /// from one to the other, each from `y[0]` up to `y[1]`, drawn on its face.
    fn openings_in(&mut self, c: Colour, [a, b]: [Vec2; 2], n: usize, wide: f32, y: [f32; 2]) {
        let way = (b - a).normalize_or_zero();
        let out = -way.perp();
        let part = self.m.part(c);
        for i in 0..n {
            let p = a.lerp(b, (i as f32 + 0.5) / n as f32) + out * 0.07;
            let (u, v) = (p - way * 0.5 * wide, p + way * 0.5 * wide);
            let quad = [
                point(u, y[0]),
                point(v, y[0]),
                point(v, y[1]),
                point(u, y[1]),
            ];
            face(part, &quad, point(out, 0.));
        }
    }

    /// Windows `wide` across, about `gap` apart, on all four walls of a house.
    fn glazed(&mut self, c: Colour, at: [f32; 4], gap: f32, wide: f32, y: [f32; 2]) {
        for wall in sides(at) {
            let n = ((wall[1] - wall[0]).length() / gap).round().max(1.) as usize;
            self.openings_in(c, wall, n, wide, y);
        }
    }
}
