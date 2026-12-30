//! Montreal's bridges over the St. Lawrence. Local `+x` runs along each bridge from the island to
//! the south shore, `+z` upstream or down as its bearing has it, and heights are above the river.
//!
//! Every line is OpenStreetMap's (through Overture Maps), in metres from the bridge's anchor. The
//! spans and the clearances are the ones the entries' sources give; the heights between them, the
//! depths of the girders and the shapes of the piers are estimates.
use super::*;

mod islands;
mod jacques_cartier;
mod mercier;
mod seaway;
mod victoria;

const ASPHALT: Colour = [84, 86, 88];
const CONCRETE: Colour = [176, 172, 162];
const LIMESTONE: Colour = [142, 138, 128];
/// How far apart (m) a deck's cross-sections stand, near and far.
const STEP: [f32; 3] = [20., 40., 90.];

pub(super) fn build(s: &mut Site, name: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let ends = ends.unwrap_or([4.; 2]);
    match name.strip_prefix("montreal-")? {
        "victoria" => victoria::build(s, ends),
        "saint-laurent" => victoria::saint_laurent(s),
        "jacques-cartier" => jacques_cartier::build(s, ends),
        "concorde" => islands::concorde(s, ends),
        "iles" => islands::iles(s, ends),
        "champlain" => seaway::champlain(s, ends),
        "estacade" => seaway::ice_barrier(s, ends),
        "mercier" => mercier::build(s, ends),
        _ => return None,
    }
    s.m.one_finish_a_colour();
    Some(())
}

/// A deck's line: `[x, z, height]` from one end to the other.
struct Line<const N: usize>([[f32; 3]; N]);

impl<const N: usize> Line<N> {
    fn at(&self, x: f32) -> Vec3 {
        let i = self.0[1..N - 1].iter().take_while(|p| p[0] < x).count();
        let [a, b] = [self.0[i], self.0[i + 1]];
        let t = (x - a[0]) / (b[0] - a[0]);
        Vec3::new(x, a[2] + (b[2] - a[2]) * t, a[1] + (b[1] - a[1]) * t)
    }

    /// The stations between `from` and `to` that a deck needs: its bends, and one each [`STEP`].
    fn stations(&self, s: &Site, [from, to]: [f32; 2]) -> Vec<f32> {
        let step = STEP[s.steps(0, 1, 2)];
        let mut at = vec![from];
        let bends = self.0.iter().map(|p| p[0]);
        for x in bends
            .filter(|x| (from + 1.0..to - 1.0).contains(x))
            .chain([to])
        {
            let a = at[at.len() - 1];
            let n = ((x - a) / step).ceil().max(1.);
            at.extend((1..=n as usize).map(|i| a + (x - a) * i as f32 / n));
        }
        at
    }

    /// A paved deck `w` wide and `d` thick between two stations, on a slab of `c`.
    fn deck(&self, s: &mut Site, c: Colour, [w, d]: [f32; 2], span: [f32; 2]) {
        let at = self.stations(s, span);
        let n = at.len() - 1;
        s.roadway(c, [w, d], n, |t| {
            self.at(at[(t * n as f32).round() as usize])
        });
        for pair in at.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|x| self.at(x) + Vec3::Y * 0.06);
            let half = Vec3::Z * (w * 0.5 - 0.8);
            face(
                s.m.part(ASPHALT),
                &[a - half, a + half, b + half, b - half],
                Vec3::Y,
            );
            if s.full() {
                for z in SIDES {
                    // A paved deck's lamps, one to a section.
                    let foot = a + Vec3::Z * (z * (w * 0.5 - 0.5));
                    s.rod(METAL, foot, foot + Vec3::Y * 9., 0.09);
                }
            }
        }
    }

    /// Two trusses `half` metres either side of the line, `bays` long between two stations. `chords`
    /// gives the heights of the lower and the upper chord over the deck, from 0 to 1 along them.
    fn trusses(
        &self,
        s: &mut Site,
        (c, r): (Colour, f32),
        half: f32,
        ([a, b], bays): ([f32; 2], usize),
        chords: impl Fn(f32) -> [f32; 2],
    ) {
        let n = if s.near() { bays } else { bays.div_ceil(2) };
        let at = |t: f32, side: f32| {
            let p = self.at(a + (b - a) * t) + Vec3::Z * (side * half);
            chords(t).map(|y| p + Vec3::Y * y)
        };
        for side in SIDES {
            s.lattice(c, r, n, |t| at(t, side));
            for t in [0., 1.] {
                let [lo, hi] = at(t, side);
                s.rod(c, lo, hi, r);
            }
        }
        if s.near() {
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let [[lo, hi], [low, high]] = SIDES.map(|z| at(t, z));
                s.rod(c, lo, low, r * 0.7);
                // Struts over a road leave room for what drives under them.
                if hi.y < self.at(hi.x).y || hi.y > self.at(hi.x).y + 5.5 {
                    s.rod(c, hi, high, r * 0.7);
                }
            }
        }
    }

    /// A tapering pier under station `x`, `[along, across]` at its head, `below` the deck.
    fn pier(&self, s: &mut Site, c: Colour, x: f32, [l, w]: [f32; 2], below: f32) {
        let p = self.at(x);
        let top = p.y - below;
        if top > 1.5 {
            s.taper(c, [x, p.z, l * 1.25, w * 1.12], -5., top, [l, w]);
        }
    }
}

/// `n` stations from `a` to `b`, both of them included.
fn spread_over(a: f32, b: f32, n: usize) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| a + (b - a) * i as f32 / (n - 1) as f32)
}
