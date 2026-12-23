//! Kasubi, the hill in Kampala where four kings of Buganda are buried in one house of poles and straw,
//! thirty metres across. Their widows' families keep it. It burnt in 2010 and was made again.
//!
//! `+x` is east, `+z` south.
use super::*;

const REED: Colour = [178, 154, 104];
const FRESH: Colour = [174, 148, 92];
const BRICK: Colour = [156, 88, 64];

/// Houses round the court: `[x, z, radius]`.
const ROUND: [[f32; 3]; 9] = [
    [0., -57., 6.],
    [21., -74., 5.4],
    [34., -70., 5.],
    [42., -92., 4.6],
    [-72., -42., 4.6],
    [-65., -37., 4.2],
    [-83., 30., 5.],
    [-27., -106., 5.4],
    [48., -60., 4.4],
];
/// Square ones, for families: `[x, z, long, wide]`.
const SQUARE: [[f32; 4]; 9] = [
    [-54., -66., 20., 6.],
    [-28., -58., 9., 7.],
    [-86., 5., 7., 11.],
    [59., -29., 5., 9.],
    [60., -6., 5., 11.],
    [-37., 51., 10., 8.],
    [-63., 64., 13., 11.],
    [-3., 54., 11., 7.],
    [37., 70., 13., 12.],
];

pub(super) fn hill(s: &mut Site) {
    let now = s.phase == Some("now");
    tomb(s, if now { FRESH } else { STRAW });
    for [x, z, r] in ROUND {
        hut(s, [REED, OLD_STRAW], Vec2::new(x, z), 0., [r, 2.2, 6.4]);
    }
    s.with_finish(Finish::Plaster, |s| {
        for (i, [x, z, l, w]) in SQUARE.into_iter().enumerate() {
            if now {
                s.block(BRICK, [x, z, l, w], 0., 2.8);
                let ridge = if l > w {
                    [l + 0.6, 0.2]
                } else {
                    [0.2, w + 0.6]
                };
                s.taper([150, 138, 128], [x, z, l + 0.8, w + 0.8], 2.8, 4.4, ridge);
            } else if i % 2 == 0 {
                hut(s, [REED, STRAW], Vec2::new(x, z), 0., [3.4, 2., 5.2]);
            }
        }
    });
    gatehouse(s);
    fence(s);
    for i in 0..12 {
        let p = Vec2::new(0., -22.) + Vec2::from_angle(0.52 * i as f32) * Vec2::new(88., 92.);
        if i % 3 == 0 {
            s.tree(p, 0., 8. + 4. * spread(i));
        } else {
            plantain(s, p, 3.6 + spread(i));
        }
    }
}

/// The great house: straw from the ring at its top nearly to the ground, thick as an arm is long, and
/// an arched way in.
fn tomb(s: &mut Site, c: Colour) {
    let n = s.steps(48, 28, 14);
    s.post(REED, Vec2::ZERO, &[(13.4, 0.), (13.2, 2.6)], n);
    let dome = [
        (15.4, 1.1),
        (15.2, 1.8),
        (12.6, 4.1),
        (8.8, 6.),
        (4.4, 7.3),
        (1.2, 7.8),
        (0., 8.7),
    ];
    s.post(c, Vec2::ZERO, &dome, n);
    // The eaves are lifted over the door, which looks east across the court.
    let door = Vec2::from_angle(-0.35);
    s.placed(door * 13.2, -0.35 - 0.5 * PI, |s| {
        s.taper(c, [0., 0.6, 8.4, 6.], 2.5, 5., [3., 2.]);
        for x in [-3., 3.] {
            s.block(c, [x, 0.6, 2.2, 5.2], 0.2, 2.5);
        }
        s.panel(DUSK, Vec2::new(0., 2.4), Vec2::Y, [3.6, 2.5], 0.);
        s.block(REED, [0., 1., 3.8, 2.6], 0., 2.5);
        for x in [-1.9, 1.9] {
            s.rod(POLE, Vec3::new(x, 0., 3.4), Vec3::new(x, 2.6, 3.4), 0.14);
        }
    });
    if s.near() {
        for k in 0..4 {
            let r = 12.2 - 3. * k as f32;
            let y = 4.35 + 1.05 * k as f32 - 0.08 * (k * k) as f32;
            s.post(
                OLD_STRAW,
                Vec2::ZERO,
                &[(r + 0.25, y - 0.12), (r - 0.15, y + 0.12)],
                n,
            );
        }
    }
}

/// Bujjabukula, the way in, and the house of the drums behind it.
fn gatehouse(s: &mut Site) {
    let p = Vec2::new(68., -50.);
    for side in [-1., 1.] {
        s.block(REED, [p.x, p.y + 2.6 * side, 7., 2.6], 0., 2.7);
    }
    s.taper(STRAW, [p.x, p.y, 9.6, 10.2], 2.5, 6.4, [0.4, 4.]);
}

/// Reeds woven upright round the court.
fn fence(s: &mut Site) {
    let n = s.steps(40, 26, 16);
    let on = |i: usize| Vec2::new(-6., -8.) + radial(i % n, n) * Vec2::new(52., 38.);
    for i in 0..n {
        let (a, b) = (on(i), on(i + 1));
        if a.distance(Vec2::new(44., -20.)) > 6. {
            segment(&mut s.m, REED, a, b, 0., 2.1, 0.25);
        }
    }
}

fn plantain(s: &mut Site, p: Vec2, h: f32) {
    s.post([128, 134, 84], p, &[(0.22, 0.), (0.14, 0.6 * h)], 5);
    let n = s.steps(7, 5, 3);
    for i in 0..n {
        let way = radial(i, n);
        let side = point(way.perp() * 0.35, 0.);
        let (from, tip) = (point(p, 0.58 * h), point(p + way * 0.55 * h, 0.72 * h));
        let mid = from.lerp(tip, 0.5) + Vec3::Y * 0.22 * h;
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(
                s.m.part([98, 142, 66]),
                &[from, mid - side, tip, mid + side],
                up,
            );
        }
    }
}
