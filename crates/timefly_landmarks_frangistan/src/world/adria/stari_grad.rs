//! A corner of the Stari Grad Plain on Hvar: where four of the fields meet that Greek settlers measured out
//! in 384 BCE, between walls that still stand on the same lines, with vines, olives and a round stone hut.
use super::*;

const LEAF: Colour = [116, 146, 68];
const OLIVE: Colour = [134, 150, 112];
const VIOLET: Colour = [142, 118, 176];
const EARTH: Colour = [172, 118, 82];
const TRACK: Colour = [206, 188, 152];
const DRY: Colour = [204, 200, 188];

pub(super) fn fields(s: &mut Site) {
    let new = s.phase == Some("first");
    s.block(EARTH, [0., 0., 132., 108.], 0., 0.62);
    // Two straight tracks cross here, each between walls.
    s.block(TRACK, [0., 0., 130., 3.6], LOW - 0.1, LOW + 0.02);
    s.block(TRACK, [-10., 0., 3.6, 106.], LOW - 0.1, LOW + 0.03);
    let (high, thick) = if new { (0.9, 1.) } else { (1.7, 2.4) };
    for side in [-1., 1.] {
        let z = side * (1.9 + 0.5 * thick);
        for (a, b) in [(-65., -12. - thick), (-8. + thick, 65.)] {
            dry(s, DRY, [Vec2::new(a, z), Vec2::new(b, z)], high, thick);
        }
        let x = -10. + side * (1.9 + 0.5 * thick);
        for (a, b) in [(-53., -2. - thick), (2. + thick, 53.)] {
            dry(s, DRY, [Vec2::new(x, a), Vec2::new(x, b)], high, thick);
        }
    }
    vines(s, [28., -28., 62., 40.], LEAF, new);
    vines(
        s,
        [-40., 28., 42., 40.],
        if new { LEAF } else { VIOLET },
        new,
    );
    olives(s, [28., 28., 62., 40.], new);
    olives(s, [-40., -28., 42., 40.], new);
    if new {
        // Marking the line: poles, a rope, and people with an opinion.
        for i in 0..5 {
            let x = 2. + 14. * i as f32;
            s.beam(WOOD, Vec3::new(x, 0.6, 8.), Vec3::new(x, 3., 8.), 0.07);
            if i < 4 {
                s.beam(
                    PALE,
                    Vec3::new(x, 1.4, 8.),
                    Vec3::new(x + 14., 1.4, 8.),
                    0.03,
                );
            }
        }
        for (i, p) in [
            (1., 9.6),
            (3., 9.),
            (29.6, 9.4),
            (45., 9.2),
            (-14., 9.),
            (-24., 14.),
        ]
        .iter()
        .enumerate()
        {
            let c = [[232, 226, 210], [196, 112, 84], [120, 142, 168]][i % 3];
            s.figure(c, Vec2::from(*p), LOW, 1.6);
        }
        s.block(DRY, [-10., 0., 0.6, 0.9], LOW, 1.9);
    } else {
        hut(s, Vec2::new(3., 14.), 3.2);
        hut(s, Vec2::new(-48., -10.), 2.6);
        // The stones picked out of the fields, in a heap as long as a house.
        s.taper(DRY, [54., 9., 14., 5.], 0., 2.4, [11., 2.4]);
    }
}

/// Bushes in straight rows on low posts.
fn vines(s: &mut Site, [x, z, l, w]: [f32; 4], c: Colour, young: bool) {
    let rows = s.steps(12, 8, 5);
    for r in 0..rows {
        let v = z - 0.5 * w + w * (r as f32 + 0.5) / rows as f32;
        let n = s.steps(12, 6, 1);
        for i in 0..n {
            let u = x - 0.5 * l + l * (i as f32 + 0.5) / n as f32;
            let long = l / n as f32 * if young { 0.4 } else { 0.86 };
            let high = if young {
                1.2
            } else {
                1.5 + 0.15 * ((i + r) % 3) as f32
            };
            s.taper(c, [u, v, long, 1.2], 0.6, high, [0.8 * long, 0.5]);
        }
    }
}

fn olives(s: &mut Site, [x, z, l, w]: [f32; 4], young: bool) {
    let [n, m] = [(l / 10.) as usize, (w / 10.) as usize];
    for i in 0..n {
        for k in 0..m {
            let p = Vec2::new(
                x - 0.5 * l + 10. * (i as f32 + 0.5) + ((i * 3 + k) % 3) as f32 - 1.,
                z - 0.5 * w + 10. * (k as f32 + 0.5),
            );
            let r = if young {
                0.8
            } else {
                2. + 0.3 * ((i + k) % 3) as f32
            };
            let y = if young { 1. } else { 1.9 };
            s.post(WOOD, p, &[(0.16 * r, 0.5), (0.1 * r, y + 0.4)], 6);
            let line = [
                (0.4 * r, y),
                (r, y + 0.6 * r),
                (0.8 * r, y + 1.1 * r),
                (0.1, y + 1.4 * r),
            ];
            s.post(OLIVE, p, &line, s.steps(8, 6, 5));
        }
    }
}

/// A trim: a round hut of flat stones laid in ever smaller rings, with no mortar and no beam.
fn hut(s: &mut Site, p: Vec2, r: f32) {
    let mut line = vec![(r, 0.), (0.96 * r, 1.7)];
    let n = s.steps(7, 5, 3);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let wide = 0.96 * r * (1. - t);
        line.push((wide * 0.95, 1.7 + 1.1 * r * t));
        line.push((wide * 0.92, 1.7 + 1.1 * r * (t + 0.8 / n as f32)));
    }
    line.push((0.05, 1.75 + 1.1 * r));
    s.post(DRY, p, &line, s.steps(14, 10, 7));
    s.block(DRY, [p.x, p.y - r, 2., 0.7], 0., 2.);
    s.light(
        DARK,
        Vec3::new(p.x, LOW - 0.04, p.y - r - 0.4),
        Vec2::NEG_Y,
        [0.9, 1.2],
        false,
    );
}
