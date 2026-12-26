//! Paquimé, a city of poured earth in Chihuahua: blocks of rooms up to four storeys high round a
//! plaza with macaw pens, and mounds and a ball court beside them. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(0., 60.),
    yaw: 90.,
};
const WASH: [Colour; 3] = [[216, 190, 154], [208, 180, 144], [224, 202, 170]];
const MUD: Colour = [182, 146, 108];
const COBBLE: Colour = [158, 146, 126];
const MACAW: Colour = [206, 48, 36];
const STOREY: f32 = 2.9;

/// The blocks of rooms: their easts and norths, and how many storeys they rise to.
const BLOCKS: [([f32; 2], [f32; 2], usize); 8] = [
    ([-20., -1.], [6., 40.], 1),
    ([-32., -8.], [-15., 5.], 1),
    ([0., 42.], [-20., 17.], 2),
    ([-16., 42.], [-78., -21.], 3),
    ([43., 78.], [-76., 40.], 4),
    ([37., 58.], [41., 84.], 3),
    ([25., 68.], [85., 123.], 2),
    ([59., 95.], [42., 71.], 1),
];

/// The blocks cut into rooms: each room's place, size and storeys.
fn rooms(top: usize) -> impl Iterator<Item = ([f32; 4], usize)> {
    let blocks = BLOCKS.into_iter().enumerate();
    blocks.flat_map(move |(b, (e, n, high))| {
        let [x, z, l, w] = PLAN.span(e, n);
        let (i, j) = ((l / 6.6).round() as usize, (w / 6.2).round() as usize);
        (0..i * j).map(move |k| {
            let (u, v) = (k % i, k / i);
            let (dl, dw) = (l / i as f32, w / j as f32);
            let at = [
                x - 0.5 * l + dl * (u as f32 + 0.5),
                z - 0.5 * w + dw * (v as f32 + 0.5),
                dl,
                dw,
            ];
            let inner = u > 0 && v > 0 && u + 1 < i && v + 1 < j;
            let roll = spread(b * 41 + k * 7 + 5);
            let rise = high.min(top) as f32 * (roll + if inner { 0.45 } else { 0.05 });
            (at, (rise.ceil() as usize).clamp(1, high.min(top)))
        })
    })
}

pub(super) fn city(s: &mut Site) {
    match s.phase {
        Some("village") => {
            homes(s, 1);
            pens(s, true);
        }
        Some("city") => {
            homes(s, 4);
            pens(s, true);
            mounds(s, true);
        }
        Some("empty") => {
            walls(s, 5.2);
            mounds(s, true);
        }
        Some("buried") => {
            for (i, (e, n, high)) in BLOCKS.into_iter().enumerate() {
                let at = PLAN.span(e, n);
                let h = 1.2 + 1.3 * high as f32;
                s.taper(MUD, at, 0., h, [0.55 * at[2], 0.7 * at[3]]);
                // A stub of wall still sticks out.
                let x = at[0] + 0.2 * at[2] * (spread(i) - 0.5);
                s.block(WASH[2], [x, at[1], 0.7, 0.3 * at[3]], 0., h + 1.4);
            }
            mounds(s, false);
        }
        _ => {
            walls(s, 1.5);
            pens(s, false);
            mounds(s, true);
        }
    }
}

/// Rooms with flat roofs stepping up to `top` storeys, with doors shaped like a T.
fn homes(s: &mut Site, top: usize) {
    for (k, ([x, z, l, w], high)) in rooms(top).enumerate() {
        let h = STOREY * high as f32;
        let c = WASH[k % 3];
        // Each wall is a hair off its neighbour's, or the two would flicker.
        let shy = 0.03 * (k % 4) as f32;
        s.block(c, [x, z, l - shy, w - shy], 0., h + 0.05 * (k % 5) as f32);
        if s.full() {
            for (i, out) in [Vec2::NEG_X, Vec2::X, Vec2::NEG_Y, Vec2::Y]
                .into_iter()
                .enumerate()
            {
                let far = if out.x == 0. { 0.5 * w } else { 0.5 * l };
                if (k + i) % 2 == 0 {
                    let at = point(Vec2::new(x, z) + out * (far + 0.03), h - STOREY + 0.5);
                    s.patch(SHADE, at, out, [-0.35, 0.35], [0., 0.8]);
                    s.patch(SHADE, at, out, [-0.6, 0.6], [0.8, 1.5]);
                }
            }
            // A ladder's two poles through a hole in the roof.
            if k % 7 == 0 {
                s.rod(
                    TIMBER,
                    Vec3::new(x, h, z),
                    Vec3::new(x + 0.5, h + 1.2, z),
                    0.08,
                );
                s.rod(
                    TIMBER,
                    Vec3::new(x, h, z + 0.6),
                    Vec3::new(x + 0.5, h + 1.2, z + 0.6),
                    0.08,
                );
            }
        }
    }
}

/// The same rooms without roofs, their walls worn down to about `mean` metres.
fn walls(s: &mut Site, mean: f32) {
    for (e, n, high) in BLOCKS {
        let [x, z, l, w] = PLAN.span(e, n);
        let (i, j) = ((l / 6.6).round() as usize, (w / 6.2).round() as usize);
        let h = mean * (0.7 + 0.18 * high as f32);
        s.block(MUD, [x, z, l - 1., w - 1.], 0., 0.61);
        s.rooms_left(WASH[1], [x, z, l, w], [i, j], 0.6, [0., h]);
    }
}

/// Rows of low pens where macaws were bred, each shut by a round stone with a hole in it.
fn pens(s: &mut Site, birds: bool) {
    for i in 0..16 {
        let p = PLAN.at(8. + 14. * (i / 8) as f32, 50. + 5. * (i % 8) as f32);
        s.block(WASH[1], [p.x, p.y, 1.9, 4.6], 0., 1.);
        if s.near() {
            let at = Vec3::new(p.x + 0.98, 0.2, p.y);
            s.patch(SHADE, at, Vec2::X, [-0.3, 0.3], [0., 0.6]);
        }
        if birds && s.full() {
            for k in 0..2 {
                let z = p.y + 1.6 * (spread(i * 2 + k) - 0.5) + k as f32;
                s.block(MACAW, [p.x, z, 0.22, 0.24], 1., 1.36);
                s.taper(MACAW, [p.x - 0.28, z, 0.4, 0.12], 0.94, 1.14, [0.1, 0.1]);
            }
        }
    }
}

/// The Mound of the Cross and its four round platforms, the ball court, and the mounds along the
/// west side.
fn mounds(s: &mut Site, clear: bool) {
    let c = if clear { COBBLE } else { THORN };
    let p = PLAN.at(28., 185.);
    s.block(c, [p.x, p.y, 14.2, 4.4], 0., 1.1);
    s.block(c, [p.x, p.y, 4.4, 14.2], 0., 1.13);
    for (e, n) in [(14.5, 185.5), (44., 185.5), (28., 199.5), (29., 170.)] {
        let q = PLAN.at(e, n);
        s.turn(c, [q.x, q.y], &[(4.2, 0.), (3.9, 1.), (0., 1.05)]);
    }
    let court = PLAN.at(-75., 168.);
    s.placed(court, 0., |s| {
        for side in [-1., 1.] {
            s.taper(c, [side * 12.6, 0., 9., 38.], 0., 3.2, [5., 36.]);
            s.taper(c, [0., side * 24., 33., 4.4], 0., 1.6, [31., 2.4]);
        }
    });
    let q = PLAN.at(-70., 125.);
    s.taper(c, [q.x, q.y, 24., 22.], 0., 1.6, [22.6, 20.6]);
    let q = PLAN.at(-12., 107.);
    s.taper(c, [q.x, q.y, 20., 46.], 0., 3.8, [12., 36.]);
    let q = PLAN.at(-79., 17.);
    s.turn(
        THORN,
        [q.x, q.y],
        &[(15.5, 0.), (12., 3.4), (6., 5.6), (0., 6.)],
    );
}
