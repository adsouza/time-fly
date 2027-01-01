//! Toronto City Hall (Viljo Revell, 1965) and Nathan Phillips Square before it.
//!
//! Both are drawn on one plan: metres from 43.6527 N, 79.3838 W, `+x` along Queen Street (east by
//! north) and `+z` south toward it. Each entry then takes its own half, north or south of
//! [`SEAM`]. The outlines are OpenStreetMap's; the heights within them are measured on
//! photographs.
mod gardens;
mod hall;
mod square;
#[cfg(test)]
mod tests;
mod works;

pub(super) use hall::draw as hall;
pub(super) use square::draw as square;

use super::super::letters::Lettering;
use super::fronts::Front;
use super::*;

/// Revell's concrete, in the light and in shade.
const CONCRETE: Colour = [222, 214, 196];
const SHADED: Colour = [186, 177, 160];
const PAVING: Colour = [190, 185, 174];
const JOINT: Colour = [156, 151, 142];
const STEEL: Colour = [168, 174, 178];
const WHITE: Colour = [234, 234, 228];
const BRONZE: Colour = [104, 96, 62];
const LAWN: Colour = [112, 142, 74];
const SHADOW: Colour = [70, 66, 62];
/// What lies deep in a pool.
const WATER: Colour = [44, 84, 96];

/// Where the podium's straight south front runs: the line between the two entries.
const SEAM: f32 = -38.4;
/// The middles of the two entries' footprints on the plan.
const HALL_AT: Vec2 = Vec2::new(11.9, -93.05);
const SQUARE_AT: Vec2 = Vec2::new(-5.25, 26.35);
/// The square's paving, the podium's roof, and the raised walks round the square.
const GROUND: f32 = 0.75;
const PODIUM: f32 = 8.;
const WALK: f32 = 6.;

/// Draws on the common plan, then sets what was drawn about `middle`.
fn on_plan(s: &mut Site, middle: Vec2, draw: impl FnOnce(&mut Site)) {
    draw(s);
    let drawn = std::mem::take(&mut s.m);
    s.m.extend_placed(drawn, -middle, 0.);
}

/// `[x0, x1, z0, z1]` as a site's middle and size.
fn plan([x0, x1, z0, z1]: [f32; 4]) -> [f32; 4] {
    [(x0 + x1) / 2., (z0 + z1) / 2., x1 - x0, z1 - z0]
}

fn points<const N: usize>(line: &[[f32; 2]; N]) -> Vec<Vec2> {
    line.iter().copied().map(Vec2::from).collect()
}

/// A smooth curve through `line`, cut into pieces about `step` long.
fn curve(line: &[Vec2], step: f32) -> Vec<Vec2> {
    let last = line.len() - 1;
    let mut out = vec![line[0]];
    for (i, leg) in line.windows(2).enumerate() {
        let [a, b] = [leg[0], leg[1]];
        let before = line[i.saturating_sub(1)];
        let after = line[(i + 2).min(last)];
        let n = (a.distance(b) / step).round().max(1.) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            // Catmull and Rom's, through both ends.
            let bend = (2. * before - 5. * a + 4. * b - after) * t * t
                + (3. * a - before - 3. * b + after) * t * t * t;
            out.push(a + ((b - before) * t + bend) / 2.);
        }
    }
    out
}

/// `line` moved `by` to its right as `+z` is down the plan (left when negative), its corners kept.
fn beside(line: &[Vec2], by: f32) -> Vec<Vec2> {
    let side = |a: Vec2, b: Vec2| (b - a).normalize_or_zero().perp();
    let last = line.len() - 1;
    (0..=last)
        .map(|i| {
            let before = side(line[i.saturating_sub(1)], line[i.max(1)]);
            let after = side(line[i.min(last - 1)], line[(i + 1).min(last)]);
            let out = (before + after).normalize_or(after);
            line[i] + out * (by / out.dot(after).max(0.5))
        })
        .collect()
}

/// An upright sheet along `line`, seen from its right.
fn sheet(s: &mut Site, c: Colour, line: &[Vec2], [lo, hi]: [f32; 2]) {
    let part = s.m.part(c);
    for leg in line.windows(2) {
        let out = point((leg[1] - leg[0]).perp(), 0.);
        let quad = [(0, lo), (1, lo), (1, hi), (0, hi)].map(|(i, y)| point(leg[i], y));
        face(part, &quad, out);
    }
}

/// A band along `line`, `near` to `far` to its right: its front, top, foot and ends.
fn band(s: &mut Site, c: Colour, line: &[Vec2], [near, far]: [f32; 2], [lo, hi]: [f32; 2]) {
    let [back, front] = [near, far].map(|by| beside(line, by));
    sheet(s, c, &front, [lo, hi]);
    let part = s.m.part(c);
    for i in 0..line.len() - 1 {
        for (y, up) in [(hi, Vec3::Y), (lo, Vec3::NEG_Y)] {
            let level = [back[i], back[i + 1], front[i + 1], front[i]].map(|p| point(p, y));
            face(part, &level, up);
        }
    }
    let last = line.len() - 1;
    for (i, next) in [(0, 1), (last, last - 1)] {
        let end = [(back[i], lo), (front[i], lo), (front[i], hi), (back[i], hi)];
        let out = point(line[i] - line[next], 0.);
        face(part, &end.map(|(p, y)| point(p, y)), out);
    }
}

/// A straight wall or step that runs along `x` or `z`, or nearly: it is solid as one box.
fn bar(s: &mut Site, c: Colour, [a, b]: [Vec2; 2], thick: f32, [lo, hi]: [f32; 2]) {
    let side = (b - a).normalize_or_zero().perp() * (0.5 * thick);
    let ring = [a + side, b + side, b - side, a - side];
    prism(s.m.part(c), &ring, lo, hi, true);
    let least = ring.into_iter().fold(Vec2::MAX, Vec2::min);
    let most = ring.into_iter().fold(Vec2::MIN, Vec2::max);
    let mid = point((least + most) / 2., (lo + hi) / 2.);
    s.m.collide(mid, point(most - least, hi - lo));
}

/// A wall along `line`, half its thickness to either side, and solid in lengths of 12 m.
fn wall(s: &mut Site, c: Colour, line: &[Vec2], thick: f32, y: [f32; 2]) {
    for leg in line.windows(2) {
        let n = (leg[0].distance(leg[1]) / 12.).ceil().max(1.) as usize;
        for k in 0..n {
            let ends = [k, k + 1].map(|k| leg[0].lerp(leg[1], k as f32 / n as f32));
            bar(s, c, ends, thick, y);
        }
    }
}

/// Draws without what is solid in it, for `boxes` to say in fewer pieces.
fn airy(s: &mut Site, draw: impl FnOnce(&mut Site), boxes: &[(Vec3, Vec3)]) {
    let before = s.m.colliders.len();
    draw(s);
    s.m.colliders.truncate(before);
    for &(middle, size) in boxes {
        s.m.collide(middle, size);
    }
}

/// A flat bed of planting or paving, seen only from above.
fn bed(s: &mut Site, c: Colour, outline: &[Vec2], foot: f32, top: f32) {
    prism(s.m.part(c), outline, foot, top, false);
}
