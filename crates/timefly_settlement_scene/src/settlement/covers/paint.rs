//! Paints a cover's picture ([`super::drawings`]) in the inks of its binding.

use timefly_core::settlement::city::books::Binding;

use super::drawings::{Form, Part};

pub(super) type Rgb = [u8; 3];

/// The gold on leather and cloth, and the inks of the first jackets.
pub(super) const GILT: Rgb = [0xe2, 0xb9, 0x5a];
pub(super) const CREAM: Rgb = [0xf4, 0xea, 0xd2];
pub(super) const NIGHT: Rgb = [0x26, 0x22, 0x2b];
const RUST: Rgb = [0xc2, 0x4e, 0x34];
const TEAL: Rgb = [0x2c, 0x6e, 0x76];
/// Half the breadth of the edge round a shape (texels).
const EDGE: f32 = 2.2;
/// How finely curves are cut: straight pieces between two of their points.
const PIECES: usize = 7;

pub(super) fn mix(a: Rgb, b: Rgb, by: f32) -> Rgb {
    [0, 1, 2].map(|i| (f32::from(a[i]) * (1.0 - by) + f32::from(b[i]) * by).round() as u8)
}

/// How bright a colour is, from 0 to 1.
pub(super) fn bright([r, g, b]: Rgb) -> f32 {
    (0.3 * f32::from(r) + 0.59 * f32::from(g) + 0.11 * f32::from(b)) / 255.0
}

/// A picture made of rows of sRGB texels with their alpha.
pub(super) struct Page<'a> {
    pub texels: &'a mut [u8],
    /// The breadth of the whole sheet.
    pub width: u32,
    /// The upper left corner of this cover on it, and the cover's size.
    pub at: [u32; 2],
    pub size: [u32; 2],
}

impl Page<'_> {
    /// Lays `colour` over a texel, `by` as much of it as shows.
    pub fn lay(&mut self, [x, y]: [u32; 2], colour: Rgb, by: f32) {
        if by <= 0.0 || x >= self.size[0] || y >= self.size[1] {
            return;
        }
        let k = (((self.at[1] + y) * self.width + self.at[0] + x) * 4) as usize;
        let under = [0, 1, 2].map(|i| self.texels[k + i]);
        self.texels[k..k + 3].copy_from_slice(&mix(under, colour, by.min(1.0)));
    }

    /// Colours every texel as `look` says.
    pub fn fill(&mut self, look: impl Fn([f32; 2]) -> Option<(Rgb, f32)>) {
        let [w, h] = self.size;
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            if let Some((colour, by)) = look([x as f32 + 0.5, y as f32 + 0.5]) {
                self.lay([x, y], colour, by);
            }
        }
    }

    /// Draws `parts` round `middle`, `half` texels from there to their edges, on boards of colour
    /// `board`.
    pub fn draw(&mut self, parts: &[Part], [middle, half]: [[f32; 2]; 2], inks: (Binding, Rgb)) {
        for part in parts {
            let place = |[x, y]: [f32; 2]| {
                let to = |k: usize, v: f32| middle[k] + v / 100.0 * half[k];
                [to(0, x), to(1, y)]
            };
            let stretch = half[0] / 100.0;
            let (points, thick) = outline(part.form);
            let points: Vec<[f32; 2]> = points.into_iter().map(place).collect();
            let thick = thick.map(|half| half * stretch);
            let (ink, edge) = inked(part, inks);
            let rim = if part.on { 0.0 } else { EDGE };
            let reach = thick.unwrap_or(0.0) + rim + 1.0;
            let [from, to] = [0, 1].map(|end| {
                [0, 1].map(|k| {
                    let along = points.iter().map(|p| p[k]);
                    let v = if end == 0 {
                        along.fold(f32::INFINITY, f32::min) - reach
                    } else {
                        along.fold(f32::NEG_INFINITY, f32::max) + reach
                    };
                    v.clamp(0.0, self.size[k] as f32) as u32
                })
            });
            for (x, y) in (from[1]..=to[1]).flat_map(|y| (from[0]..=to[0]).map(move |x| (x, y))) {
                let off = distance([x as f32 + 0.5, y as f32 + 0.5], &points, thick);
                self.lay([x, y], edge, if part.on { 0.0 } else { 0.5 + rim - off });
                self.lay([x, y], ink, 0.5 - off);
            }
        }
    }
}

/// The colour of a part, and of its edge.
fn inked(part: &Part, (binding, board): (Binding, Rgb)) -> (Rgb, Rgb) {
    let [_, r, g, b] = part.colour.to_be_bytes();
    let own = [r, g, b];
    let light = bright(own);
    match binding {
        // What is dark on another shape is left out of the gold.
        Binding::Leather | Binding::Cloth if part.on && light < 0.62 => (board, board),
        Binding::Leather | Binding::Cloth => {
            (mix(GILT, CREAM, (light - 0.5).max(0.0) * 0.7), board)
        }
        Binding::Jacket => {
            let ink = match light {
                ..0.3 => NIGHT,
                ..0.66 if board[0] > board[2].saturating_add(40) => TEAL,
                ..0.66 => RUST,
                _ => CREAM,
            };
            (ink, NIGHT)
        }
        Binding::Colour => (own, NIGHT),
    }
}

/// The points along a form, and half the breadth of a line, which isn't closed.
fn outline(form: Form) -> (Vec<[f32; 2]>, Option<f32>) {
    let real =
        |points: &[[i8; 2]]| -> Vec<[f32; 2]> { points.iter().map(|p| p.map(f32::from)).collect() };
    match form {
        Form::Oval([x, y], half, turn) => {
            let [a, b] = half.map(f32::from);
            let (ts, tc) = f32::from(turn).to_radians().sin_cos();
            let points = (0..36).map(|k| {
                let (s, c) = (k as f32 / 36.0 * std::f32::consts::TAU).sin_cos();
                let (u, v) = (a * c, b * s);
                [
                    f32::from(x) + u * tc - v * ts,
                    f32::from(y) + u * ts + v * tc,
                ]
            });
            (points.collect(), None)
        }
        Form::Round(points) => (smooth(&real(points), true), None),
        Form::Flat(points) => (real(points), None),
        Form::Line(half, points) => (smooth(&real(points), false), Some(f32::from(half))),
    }
}

/// A curve through `points`, cut in straight pieces.
fn smooth(points: &[[f32; 2]], closed: bool) -> Vec<[f32; 2]> {
    let n = points.len() as isize;
    let at = |k: isize| {
        let k = if closed {
            k.rem_euclid(n)
        } else {
            k.clamp(0, n - 1)
        };
        points[k as usize]
    };
    let spans = if closed { n } else { n - 1 };
    let mut out = Vec::new();
    for k in 0..spans {
        let [a, b, c, d] = [-1, 0, 1, 2].map(|step| at(k + step));
        for piece in 0..PIECES {
            let t = piece as f32 / PIECES as f32;
            out.push([0, 1].map(|i| {
                let bend = 2.0 * a[i] - 5.0 * b[i] + 4.0 * c[i] - d[i];
                let twist = 3.0 * (b[i] - c[i]) + d[i] - a[i];
                b[i] + 0.5 * t * (c[i] - a[i] + t * (bend + t * twist))
            }));
        }
    }
    if !closed {
        out.push(at(n - 1));
    }
    out
}

/// How far `p` is out of a closed shape (less than 0 in it), or of a line this `thick`.
fn distance(p: [f32; 2], points: &[[f32; 2]], thick: Option<f32>) -> f32 {
    let mut nearest = f32::INFINITY;
    let mut inside = false;
    let n = points.len();
    let spans = if thick.is_some() { n - 1 } else { n };
    for k in 0..spans {
        let (a, b) = (points[k], points[(k + 1) % n]);
        let (ab, ap) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
        let long = ab[0] * ab[0] + ab[1] * ab[1];
        let t = ((ap[0] * ab[0] + ap[1] * ab[1]) / long.max(1e-9)).clamp(0.0, 1.0);
        let (dx, dy) = (ap[0] - t * ab[0], ap[1] - t * ab[1]);
        nearest = nearest.min(dx * dx + dy * dy);
        if (a[1] > p[1]) != (b[1] > p[1]) && ap[0] < ab[0] * ap[1] / ab[1] {
            inside = !inside;
        }
    }
    match thick {
        Some(half) => nearest.sqrt() - half,
        None if inside => -nearest.sqrt(),
        None => nearest.sqrt(),
    }
}
