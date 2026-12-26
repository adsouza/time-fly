//! Choirokoitia on Cyprus: round houses with flat roofs, packed on a hillside behind a wall, from
//! about 7000 BC. Five were built anew beside the dig for visitors.
use super::*;

/// The village wall runs along local `x` here, and how thick and tall it is.
const WALL_Z: f32 = -3.;
const WALL_M: [f32; 2] = [2.5, 3.];
const DAUB: Colour = [186, 160, 122];
const ROOF: Colour = [150, 124, 92];
const FIELDSTONE: Colour = [170, 158, 134];

/// A house: its middle, outer radius and height.
type House = ([f32; 2], f32, f32);

/// The houses in rows either side of the wall.
fn houses() -> Vec<House> {
    let mut all = Vec::new();
    for row in 0..5 {
        for i in 0..8 {
            let seed = row * 8 + i;
            let r = 1.7 + 2. * spread(seed);
            let x = 7.5 * (i as f32 - 3.5) + 1.8 * (spread(seed + 50) - 0.5);
            let z = [-17.5, -10., 4.2, 11.4, 18.][row] + 1.2 * (spread(seed + 90) - 0.5);
            // The rebuilt houses take the eastern corner.
            if x > 12. && z > 0. {
                continue;
            }
            all.push(([x, z], r, 2.3 + 0.35 * r));
        }
    }
    all
}

/// The five rebuilt houses.
const REBUILT: [House; 5] = [
    ([16.2, 5.8], 3.1, 3.3),
    ([23.6, 4.6], 3.6, 3.5),
    ([18.8, 13.2], 3.9, 3.6),
    ([27.2, 12.2], 3., 3.2),
    ([25.4, 19.2], 2.6, 3.),
];

fn house(s: &mut Site, ([x, z], r, h): House, stone: Colour) {
    let foot = 0.45 * h;
    s.with_finish(Finish::Stone, |s| {
        s.turn(stone, [x, z], &[(r, 0.), (r, foot)]);
    });
    s.with_finish(Finish::Plaster, |s| {
        s.turn(DAUB, [x, z], &[(r - 0.08, foot), (r - 0.14, h)]);
        s.turn(
            ROOF,
            [x, z],
            &[(r + 0.12, h), (r + 0.12, h + 0.3), (r - 0.3, h + 0.42)],
        );
    });
    if s.near() {
        // A low door, facing any way, and a slit of a window.
        let a = TAU * spread((x.abs() * 13. + z.abs() * 7.) as usize);
        for (turn, w, lo, hi) in [(0., 0.75, 0.5, 1.9), (1.3, 0.4, 1.6, 2.)] {
            let way = Vec2::from_angle(a + turn);
            s.m.part(DARK).cuboid(
                point(Vec2::new(x, z) + way * (r - 0.03), 0.5 * (lo + hi)),
                Vec3::new(0.2, hi - lo, w),
                Quat::from_rotation_y(-(a + turn)),
            );
        }
    }
}

fn footing(s: &mut Site, ([x, z], r, _): House, seed: usize) {
    let c = Vec2::new(x, z);
    s.with_finish(Finish::Stone, |s| {
        let n = s.steps(14, 9, 6);
        for k in 0..n {
            let top = 0.75 + 0.75 * spread(seed * 19 + k);
            let [a, b] = [radial(k, n), radial(k + 1, n)];
            let wedge = [a * (r - 0.6), a * r, b * r, b * (r - 0.6)].map(|p| c + p);
            super::super::super::parts::prism(s.m.part(FIELDSTONE), &wedge, 0., top, false);
        }
        s.m.collide(point(c, 0.6), Vec3::new(1.7 * r, 1.2, 1.7 * r));
    });
}

pub(super) fn village(s: &mut Site) {
    let phase = s.phase;
    let [thick, tall] = WALL_M;
    let lived = matches!(phase, Some("village"));
    s.block(EARTH, [0., 0., 63., 45.], 0., 0.6);
    s.with_finish(Finish::Stone, |s| {
        // The wall has a gap for the way in.
        for (x, l) in [(-17.5, 27.), (17.5, 27.)] {
            if lived {
                s.block(FIELDSTONE, [x, WALL_Z, l, thick], 0., tall);
            } else {
                s.broken(FIELDSTONE, [x, WALL_Z, l, thick], 0., 1.3);
            }
        }
    });
    for (i, h) in houses().into_iter().enumerate() {
        if lived {
            house(s, h, FIELDSTONE);
        } else {
            footing(s, h, i);
        }
    }
    for (i, h) in REBUILT.into_iter().enumerate() {
        if lived || phase == Some("rebuilt") {
            house(s, h, FIELDSTONE);
        } else {
            footing(s, h, i + 70);
        }
    }
}
