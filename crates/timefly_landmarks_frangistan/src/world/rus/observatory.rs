//! The Engelhardt Observatory in the woods west of Kazan: a long house with a round roof that opens, and a
//! stone tower with another. `+x` is east.
use super::*;

const PLASTER: Colour = [232, 214, 170];
const TIN: Colour = [186, 192, 196];

pub(super) fn engelhardt(s: &mut Site) {
    s.block(GRASS, [8., 0., 76., 64.], 0., 0.62);
    s.block(EARTH, [8., 13., 76., 3.], 0., LOW);
    // The house with its two wings and the big dome on the middle.
    s.block(PLASTER, [0., 0., 28., 9.], 0., 6.2);
    s.gabled(IRON, [0., 0., 29.2, 10.2], [6.1, 8.8]);
    for x in [-11., 11.] {
        s.block(PLASTER, [x, 0., 6., 18.], 0., 6.6);
        s.taper(IRON, [x, 0., 7., 19.], 6.5, 8.8, [1., 12.]);
    }
    for (v, half, long, n) in [
        (Vec2::Y, 4.5, 15., 4),
        (Vec2::NEG_Y, 4.5, 15., 4),
        (Vec2::X, 14., 16., 4),
        (Vec2::NEG_X, 14., 16., 4),
    ] {
        for t in bays(long, n) {
            s.light(
                WHITE,
                point(half * v + t * v.perp(), 1.8),
                v,
                [1.9, 3.2],
                false,
            );
            s.light(
                PANE,
                point((half + 0.05) * v + t * v.perp(), 2.),
                v,
                [1.4, 2.8],
                false,
            );
        }
    }
    s.block(WHITE, [0., 5.6, 5., 2.6], 0., 5.4);
    s.gabled(WHITE, [0., 5.6, 5.6, 3.], [5.3, 6.8]);
    s.light(OAK, Vec3::new(0., LOW, 6.92), Vec2::Y, [1.8, 3.], false);
    open_dome(s, Vec2::new(0., -1.), 4.6, [0., 11.]);
    // The tower of 1908 and the pavilion of 1914.
    let tower = Vec2::new(30., -24.);
    s.with_finish(Finish::Stone, |s| {
        s.post(STONE, tower, &[(3.6, 0.), (3.2, 7.)], 14);
    });
    s.light(
        OAK,
        point(tower + 3.45 * Vec2::Y, LOW),
        Vec2::Y,
        [1.2, 2.4],
        false,
    );
    open_dome(s, tower, 3.1, [6.8, 8.6]);
    s.block(PLASTER, [34., 10., 9., 7.], 0., 3.8);
    open_dome(s, Vec2::new(34., 10.), 2.8, [3.7, 5.2]);
    // The vault on its mound where two of the astronomers lie.
    let grave = Vec2::new(-22., -19.);
    s.post(GRASS, grave, &[(8., 0.4), (4., 2.6), (0., 2.6)], 14);
    s.block(WHITE, [grave.x, grave.y, 4., 4.], 2.4, 5.6);
    s.taper(IRON, [grave.x, grave.y, 4.8, 4.8], 5.5, 7.4, [0.3, 0.3]);
    s.light(
        OAK,
        Vec3::new(grave.x, 2.6, grave.y + 2.02),
        Vec2::Y,
        [1.1, 2.1],
        false,
    );
    for (i, p) in [
        (-22., 20.),
        (-10., 24.),
        (12., 24.),
        (24., 22.),
        (40., 24.),
        (-24., 2.),
        (18., -24.),
        (2., -26.),
        (42., -26.),
    ]
    .iter()
    .enumerate()
    {
        tree(s, Vec2::from(*p), 9. + (i % 3) as f32, i);
    }
}

/// A round wall and a half ball of tin with a slot, and the end of a telescope looking out of it.
fn open_dome(s: &mut Site, p: Vec2, r: f32, [lo, hi]: [f32; 2]) {
    let n = s.steps(18, 12, 8);
    s.post(
        WHITE,
        p,
        &[
            (r, lo),
            (r, hi),
            (1.06 * r, hi + 0.1),
            (1.06 * r, hi + 0.5),
            (0., hi + 0.5),
        ],
        n,
    );
    s.dome_on(TIN, p.into(), hi + 0.4, r, r);
    let foot = hi + 0.4;
    let k = s.steps(8, 5, 3);
    let on = |i: usize| {
        let v = Vec2::from_angle(0.25 + 1.25 * i as f32 / k as f32) * 1.01 * r;
        Vec3::new(p.x, foot + v.y, p.y + v.x)
    };
    for i in 0..k {
        s.loft(DARK, on(i), on(i + 1), Vec2::new(0.3 * r, 0.1));
    }
    let eye = Vec3::new(0., 0.72, 0.69);
    s.rod(
        OAK,
        point(p, foot) + 0.7 * r * eye,
        point(p, foot) + 1.3 * r * eye,
        0.09 * r,
    );
}
