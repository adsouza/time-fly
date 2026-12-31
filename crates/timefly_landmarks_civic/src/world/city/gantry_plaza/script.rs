//! The sign's lettering: "Peppy:Koala" in the looping script of the soft drink's logo of 1940.
//!
//! Each stroke is a line down its middle with a width that swells and tapers, as a brush draws
//! it. The swashes follow photographs of the sign: the big capital's curled foot, the sweep from
//! it under the first word, the pennant that flies back over it, and the loop at the end.
use super::*;

/// A stroke's points in inches: right of the sign's middle, up from the letters' feet, and half
/// the stroke's width. One that ends where it starts is a closed loop.
type Stroke = &'static [[i16; 3]];

#[rustfmt::skip]
const STROKES: &[Stroke] = &[
    // The big P: a curled foot and its back.
    &[[-800, 100, 2], [-788, 112, 15], [-773, 134, 25], [-778, 170, 28], [-810, 174, 29], [-834, 138, 31], [-834, 86, 34], [-800, 42, 36], [-750, 42, 36], [-714, 86, 36], [-690, 168, 36], [-664, 268, 36], [-638, 358, 36], [-616, 440, 34]],
    // its flag and its bowl.
    &[[-790, 340, 1], [-768, 392, 12], [-726, 432, 23], [-668, 456, 28], [-600, 464, 32], [-540, 444, 38], [-508, 394, 42], [-512, 326, 40], [-550, 274, 34], [-604, 248, 26], [-650, 250, 14], [-672, 264, 3]],
    // the flag's forked tip.
    &[[-742, 466, 1], [-734, 444, 10], [-712, 428, 14]],
    // the sweep from its foot under the first word.
    &[[-728, 66, 8], [-690, 56, 12], [-620, 42, 18], [-520, 34, 25], [-410, 34, 31], [-310, 42, 31], [-200, 64, 29], [-80, 100, 31], [20, 140, 30]],
    // The big K: its back, and the loop it stands on.
    &[[84, 490, 2], [70, 466, 24], [40, 408, 38], [10, 318, 38], [-4, 218, 37], [2, 148, 36], [40, 90, 36], [110, 56, 34], [190, 56, 34], [256, 90, 32], [272, 128, 28], [240, 162, 23], [170, 174, 20], [100, 172, 18], [40, 156, 18]],
    // the pennant over the first word.
    &[[-394, 478, 1], [-364, 436, 19], [-300, 402, 29], [-220, 398, 27], [-130, 422, 19], [-40, 448, 15], [50, 456, 14]],
    // the pennant's curl.
    &[[-340, 418, 20], [-348, 382, 23], [-370, 382, 16], [-378, 400, 9], [-366, 410, 2]],
    // its arm.
    &[[28, 256, 10], [64, 298, 20], [112, 368, 26], [158, 436, 29], [210, 476, 29], [260, 468, 30], [272, 430, 29], [240, 406, 22], [202, 414, 17], [186, 436, 12], [194, 450, 2]],
    // its leg.
    &[[44, 280, 12], [80, 258, 24], [114, 208, 26], [132, 176, 24]],
    // E.
    &[[-494, 102, 26], [-493, 110, 19], [-489, 147, 17], [-481, 207, 17], [-477, 244, 19], [-476, 252, 26]],
    &[[-477, 240, 10], [-448, 240, 10], [-430, 234, 14], [-424, 213, 7], [-425, 201, 1]],
    &[[-485, 180, 8], [-460, 180, 8], [-452, 180, 17], [-448, 180, 17]],
    &[[-493, 114, 10], [-463, 114, 10], [-441, 120, 14], [-427, 141, 10], [-430, 162, 4]],
    // P.
    &[[-397, 104, 24], [-396, 112, 17], [-391, 149, 16], [-383, 209, 16], [-379, 246, 17]],
    &[[-411, 242, 3], [-389, 250, 12], [-359, 250, 13], [-337, 232, 16], [-335, 202, 16], [-355, 178, 12], [-385, 174, 8]],
    // P.
    &[[-303, 111, 24], [-302, 119, 17], [-297, 156, 16], [-289, 216, 16], [-285, 253, 17]],
    &[[-317, 249, 3], [-295, 257, 12], [-265, 257, 13], [-243, 239, 16], [-241, 209, 16], [-261, 185, 12], [-291, 181, 8]],
    // Y.
    &[[-214, 274, 20], [-210, 268, 17], [-192, 226, 16], [-176, 190, 15]],
    &[[-126, 278, 18], [-132, 268, 12], [-154, 226, 11], [-176, 188, 14], [-182, 156, 16], [-186, 128, 18], [-187, 122, 25]],
    // O.
    &[[205, 360, 12], [231, 346, 15], [233, 299, 19], [216, 252, 15], [190, 238, 12], [165, 255, 15], [163, 299, 19], [178, 346, 15], [205, 360, 12]],
    // A.
    &[[261, 218, 18], [264, 226, 11], [281, 266, 9], [305, 330, 10], [318, 365, 12]],
    &[[308, 371, 14], [321, 359, 17], [330, 308, 18], [342, 248, 18], [346, 226, 19], [347, 218, 26]],
    &[[278, 268, 7], [308, 269, 7], [332, 269, 7]],
    // L.
    &[[423, 358, 27], [422, 350, 20], [417, 312, 17], [410, 252, 17], [405, 214, 20], [404, 206, 27]],
    &[[406, 218, 10], [436, 218, 10], [459, 227, 15], [467, 252, 13], [456, 270, 4]],
    // The last A, with a curled foot and a tail.
    &[[522, 180, 3], [510, 158, 14], [492, 166, 16], [498, 202, 14], [522, 262, 14], [554, 342, 17], [568, 374, 20]],
    &[[522, 366, 2], [538, 386, 14], [568, 384, 22], [590, 342, 26], [600, 282, 27], [612, 212, 28], [632, 152, 25], [662, 106, 15], [692, 80, 1]],
    &[[510, 280, 2], [518, 262, 10], [542, 258, 12], [602, 266, 12]],
];

/// The two slanted dots between the words (inches, as the strokes are).
const COLON: [[[i16; 2]; 4]; 2] = [
    [[-98, 238], [-64, 258], [-68, 222], [-102, 202]],
    [[-106, 184], [-72, 204], [-76, 168], [-110, 148]],
];

const INCH: f32 = 0.0254;
/// Painted aluminium faces, the neon round their edges, and the pale sides of the letters.
pub(super) const RED: Colour = [226, 44, 34];
pub(super) const NEON: Colour = [255, 104, 72];
const RETURNS: Colour = [232, 228, 218];
/// Half a letter's depth, and how much of its side the tubes take (m).
const HALF_DEPTH: f32 = 0.3;
const TUBE: f32 = 0.09;

/// Where a stroke runs: its middle, and half its width across it (m).
struct Line(Vec<(Vec2, f32)>);

impl Line {
    /// The curve through a stroke's points, in `steps` pieces between each two.
    fn through(stroke: Stroke, steps: usize) -> Self {
        let points: Vec<Vec3> = stroke
            .iter()
            .map(|p| Vec3::from(p.map(f32::from)) * INCH)
            .collect();
        let n = points.len() as isize;
        let closed = points[0] == points[points.len() - 1];
        let at = |i: isize| {
            points[if closed {
                i.rem_euclid(n - 1)
            } else {
                i.clamp(0, n - 1)
            } as usize]
        };
        let mut line = Vec::new();
        for i in 0..n - 1 {
            let [a, b, c, d] = [-1, 0, 1, 2].map(|k| at(i + k));
            for k in 0..steps {
                let t = k as f32 / steps as f32;
                // Catmull and Rom's spline.
                let p = 0.5
                    * (2. * b
                        + (c - a) * t
                        + (2. * a - 5. * b + 4. * c - d) * t * t
                        + (3. * b - a - 3. * c + d) * t * t * t);
                line.push((p.xy(), p.z.max(0.01)));
            }
        }
        let end = at(n - 1);
        line.push((end.xy(), end.z.max(0.01)));
        Self(line)
    }

    /// The stroke's two edges.
    fn edges(&self) -> Vec<[Vec2; 2]> {
        let line = &self.0;
        let last = line.len() - 1;
        let closed = line[0].0 == line[last].0;
        (0..=last)
            .map(|i| {
                let before = if i == 0 && closed {
                    last - 1
                } else {
                    i.saturating_sub(1)
                };
                let after = if i == last && closed {
                    1
                } else {
                    (i + 1).min(last)
                };
                let across = (line[after].0 - line[before].0).normalize_or_zero().perp();
                let (p, half) = line[i];
                [p + across * half, p - across * half]
            })
            .collect()
    }
}

/// Write the two words round the middle `x = 0`, their feet at `foot`, in the plane `z = 0`.
pub(super) fn write(s: &mut Site, foot: f32) {
    let steps = s.steps(4, 2, 1);
    for stroke in STROKES {
        let line = Line::through(stroke, steps);
        let edges = line.edges();
        for (i, pair) in edges.windows(2).enumerate() {
            let [[a, b], [c, d]] = [pair[0], pair[1]];
            let ends = [i == 0, i + 2 == edges.len()];
            plate(s, foot, [a, c, d, b], [true, ends[1], true, ends[0]]);
        }
        for pair in line.0.windows(2) {
            let [(p, r), (q, t)] = [pair[0], pair[1]];
            let size = (p - q).abs() + Vec2::splat((r + t) * 0.9);
            s.m.collide(
                ((p + q) / 2. + Vec2::Y * foot).extend(0.),
                size.extend(2. * HALF_DEPTH),
            );
        }
    }
    for dot in COLON {
        let dot = dot.map(|p| Vec2::from(p.map(f32::from)) * INCH);
        plate(s, foot, dot, [true; 4]);
        s.m.collide(
            ((dot[0] + dot[2]) / 2. + Vec2::Y * foot).extend(0.),
            Vec3::new(0.9, 0.9, 2. * HALF_DEPTH),
        );
    }
}

/// One four-sided piece of a letter: its faces, and those of its sides that `open` names, each
/// from a corner to the next.
fn plate(s: &mut Site, foot: f32, corners: [Vec2; 4], open: [bool; 4]) {
    let at = |p: Vec2, z: f32| (p + Vec2::Y * foot).extend(z);
    let middle = corners.iter().sum::<Vec2>() / 4.;
    let (back, front) = (-HALF_DEPTH, HALF_DEPTH);
    for (z, out) in [(front, Vec3::Z), (back, Vec3::NEG_Z)] {
        // Two triangles, as a tight curl can fold the piece over itself.
        let [a, b, c, d] = corners.map(|p| at(p, z));
        for half in [[a, b, c], [a, c, d]] {
            face(s.m.part(RED), &half, out);
        }
    }
    if !s.near() {
        return;
    }
    let bands = [(RETURNS, back, front - TUBE), (NEON, front - TUBE, front)];
    for i in 0..4 {
        let (p, q) = (corners[i], corners[(i + 1) % 4]);
        if !open[i] || p.distance_squared(q) < 1e-6 {
            continue;
        }
        let side = (q - p).perp();
        let out = (side * side.dot((p + q) / 2. - middle).signum()).extend(0.);
        for (colour, z0, z1) in bands {
            let wall = [at(p, z0), at(q, z0), at(q, z1), at(p, z1)];
            face(s.m.part(colour), &wall, out);
        }
    }
}
