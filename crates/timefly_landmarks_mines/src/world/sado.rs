//! Doyu no Warito on Sado: a hill with a vein of gold through it, and the gap where the vein was,
//! thirty metres across at the top and seventy-four deep, cut by hand from 1601 on. `+x` runs
//! along the cut.
use super::*;

const WOOD: Colour = [122, 94, 68];
use crate::sculpt::{carve, surface};

const HALF: Vec2 = Vec2::new(84., 80.);
const TOP: f32 = 88.;
const ROCK: Colour = [168, 150, 122];
const PALE: Colour = [196, 182, 154];
const DEEP: Colour = [104, 92, 78];
/// The floor of the woods.
const MOULD: Colour = [96, 104, 64];
const WOODS: Colour = [86, 104, 58];

/// Slow waves with no straight lines in them, between -1 and 1.
fn waves(p: Vec2) -> f32 {
    0.6 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin() + 0.4 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
}

/// The hill before anyone touched it.
fn hill(q: Vec2) -> f32 {
    let t = q / Vec2::new(HALF.x - 3., HALF.y - 3.);
    let out = (t.x.abs().powf(2.6) + t.y.abs().powf(2.6)).powf(1. / 2.6);
    let edge = 1. - eased(0.7, 0.98, out);
    let high = TOP * (1. - eased(-0.28, 1.12, out)) / (1. - eased(-0.28, 1.12, 0.));
    (high + 4. * edge * waves(q * 0.06)).max(0.2)
}

/// The hill, less the cut down to `floor`.
fn cut(p: Vec3, floor: f32) -> f32 {
    let q = p.xz();
    let land = (p.y - hill(q)) * 0.7;
    let along = q.y - 3. * (0.035 * q.x).sin();
    let up = ((p.y - floor) / (TOP - floor)).clamp(0., 1.2);
    let rough =
        1.5 * waves(Vec2::new(0.21 * q.x, 0.24 * p.y)) + 0.8 * (0.5 * p.y + 0.3 * q.x).sin();
    let wide = 2.6 + 12.6 * up.powf(1.25) + rough * up.sqrt();
    let gap = (along.abs() - wide).max(floor - p.y);
    // Where they followed the vein in underneath.
    let bore = Vec2::new(along / 5.2, (p.y - 4.6) / 5.4).length() - 1.;
    let bore = (4.6 * bore + 0.5 * waves(q * 0.3)).max(LOW - 0.1 - p.y);
    let deep = floor < 20.;
    let hollow = if deep { gap.min(bore) } else { gap };
    carve(land, hollow, 1.2)
}

pub(super) fn split(s: &mut Site) {
    let floor = if s.phase == Some("young") {
        56.
    } else {
        TOP - 74.
    };
    let rock = |p: Vec3| cut(p, floor);
    let cell = [2.7, 4.2, 7.6][s.steps(0, 1, 2)];
    s.block(MOULD, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.block(PALE, [0., 0., 2. * HALF.x, 10.], 0., LOW + 0.06);
    let skin = surface(rock, point(-HALF, -3.), point(HALF, TOP + 9.), cell);
    for (tone, c) in skin
        .by_openness(rock, 2.6)
        .into_iter()
        .zip([DEEP, ROCK, PALE])
    {
        for t in tone {
            // The old slope is under trees; what was cut is bare.
            let mid = (t[0] + t[1] + t[2]) / 3.;
            let old = mid.y > hill(mid.xz()) - 1.2 && mid.z.abs() > 5.;
            let c = if old { MOULD } else { c };
            s.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
        }
    }
    s.solid_rock(HALF, TOP + 6., 4., rock);
    // Trees on all of the hill but the bare walls.
    s.rain_woods(420, |p| {
        let y = hill(p);
        let near = p.y.abs() < 19. && y > floor - 4.;
        let foot = p.y.abs() < 9.;
        let rim = (p.abs() / HALF).max_element() > 0.95;
        (!near && !foot && !rim && y > 2.).then_some(y)
    });
    let n = s.steps(46, 24, 10);
    for i in 0..n {
        let x = 150. * (spread(i * 7 + 1) - 0.5);
        let p = Vec2::new(x, 3. * (0.035 * x).sin() + 5. * (spread(i * 3) - 0.5));
        let lo = if floor < 20. { LOW } else { floor };
        if hill(p) > floor + 2. || floor < 20. {
            s.boulder(PALE, p, lo - 0.3, 0.5 + 1.2 * spread(i * 5));
        }
    }
    if floor < 20. {
        props(s);
    } else {
        diggers(s, floor);
    }
}

impl Site<'_> {
    /// Broad-leaved trees over the hill, where `lo` gives them ground, and moss under them.
    fn rain_woods(&mut self, n: usize, lo: impl Fn(Vec2) -> Option<f32>) {
        let half = HALF - 5.;
        let trees: Vec<_> = (0..n)
            .filter_map(|i| {
                let p = 2. * half * (Vec2::new(spread(i * 17 + 5), spread(i * 29 + 2)) - 0.5);
                lo(p).map(|y| (p, y - 0.8, 6. + 5. * spread(i * 7 + 1), i))
            })
            .collect();
        let highest = trees.iter().map(|t| t.1 + t.2).fold(0., f32::max);
        for (i, &(p, y, h, seed)) in trees.iter().enumerate() {
            if i >= self.steps(n, 2 * n / 3, n / 3) && y + h < highest {
                continue;
            }
            let r = 2.6 + 1.6 * spread(seed * 11);
            let c = [WOODS, [98, 116, 62], [74, 94, 54]][seed % 3];
            let crown = [
                (0.5 * r, y + 0.1 * h),
                (r, y + 0.42 * h),
                (0.7 * r, y + 0.8 * h),
                (0., y + h),
            ];
            self.post(c, p, &crown, self.steps(7, 5, 4));
        }
    }
}

/// Timbers that keep the way in under the cut open.
fn props(s: &mut Site) {
    for i in 0..s.steps(9, 5, 0) {
        let x = -40. + 8. * i as f32;
        let mid = 3. * (0.035 * x).sin();
        for side in [-1., 1.] {
            s.beam(
                WOOD,
                Vec3::new(x, LOW, mid + 3.4 * side),
                Vec3::new(x, 7.6, mid + 2.9 * side),
                0.2,
            );
        }
        s.beam(
            WOOD,
            Vec3::new(x, 7.6, mid - 3.2),
            Vec3::new(x, 7.6, mid + 3.2),
            0.22,
        );
    }
}

/// Ladders and baskets on the first cut.
fn diggers(s: &mut Site, floor: f32) {
    for i in 0..s.steps(5, 3, 0) {
        let x = -16. + 8. * i as f32;
        let side = if i % 2 == 0 { -1. } else { 1. };
        let (a, b) = (
            Vec3::new(x, floor, 1.6 * side),
            Vec3::new(x, floor + 17., 6.6 * side),
        );
        for v in [-0.4, 0.4] {
            s.beam(WOOD, a + Vec3::X * v, b + Vec3::X * v, 0.09);
        }
        for k in 0..12 {
            let at = a.lerp(b, (k as f32 + 0.5) / 12.);
            s.rod(WOOD, at - Vec3::X * 0.4, at + Vec3::X * 0.4, 0.06);
        }
    }
}
