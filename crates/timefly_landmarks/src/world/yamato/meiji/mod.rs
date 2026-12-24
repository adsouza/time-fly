//! Japan at work: a silk mill, a coal island, a silver mine and a gold mountain with a cut in it,
//! farmhouses with silkworms in the roof, a church built for sailors, and the hall that was left
//! standing under the first atomic bomb.
use super::*;

mod gassho;
mod gunkanjima;
mod hiroshima;
mod oura;
mod sado;
pub(in crate::world) mod silver;
mod tomioka;

pub(super) fn build(s: &mut Site, id: &str) -> Option<()> {
    match id {
        "hiroshima-peace-memorial" => hiroshima::hall(s),
        "shirakawa-go" => gassho::village(s),
        "tomioka-silk-mill" => tomioka::mill(s),
        "hashima-island" => gunkanjima::island(s),
        "sado-doyu-no-warito" => sado::split(s),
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

    /// The four walls of `[x, z, l, w]`, each to the right of the way from its first corner.
    fn sides([x, z, l, w]: [f32; 4]) -> [[Vec2; 2]; 4] {
        let at = |u: f32, v: f32| Vec2::new(x + 0.5 * u * l, z + 0.5 * v * w);
        let (a, b, c, d) = (at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.));
        [[a, b], [b, c], [c, d], [d, a]]
    }

    /// Windows `wide` across, about `gap` apart, on all four walls of a house.
    fn glazed(&mut self, c: Colour, at: [f32; 4], gap: f32, wide: f32, y: [f32; 2]) {
        for wall in Self::sides(at) {
            let n = ((wall[1] - wall[0]).length() / gap).round().max(1.) as usize;
            self.openings_in(c, wall, n, wide, y);
        }
    }

    /// A pitched roof over `[x, z, l, w]` with its ridge along the longer side and its eaves at
    /// `eaves`.
    pub(in crate::world) fn ridged(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        eaves: f32,
        rise: f32,
    ) {
        let cap = if l >= w { [l, 0.1] } else { [0.1, w] };
        self.taper(c, [x, z, l, w], eaves, eaves + rise, cap);
    }
}
