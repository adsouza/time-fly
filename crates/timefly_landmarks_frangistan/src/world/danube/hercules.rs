//! Hercules over Kassel, on a pyramid on a castle of rough stone, and the steps of water that run down the
//! hill from his feet. `+x` runs down the cascades to the east. The hill is the game's own ground.
use super::*;

const TUFF: Colour = [142, 126, 104];
const PALE: Colour = [176, 158, 130];
const BRONZE: Colour = [104, 148, 126];
/// How high the hill is along the cascades, from the castle's foot.
const HILL: [[f32; 2]; 8] = [
    [36., -1.],
    [60., -9.],
    [90., -26.],
    [120., -41.],
    [150., -50.],
    [210., -67.],
    [270., -86.],
    [310., -98.],
];
const DEEP: f32 = 16.;

fn hill(x: f32) -> f32 {
    let i = HILL
        .windows(2)
        .position(|w| x <= w[1][0])
        .unwrap_or(HILL.len() - 2);
    let [a, b] = [HILL[i], HILL[i + 1]];
    a[1] + (b[1] - a[1]) * ((x - a[0]) / (b[0] - a[0])).clamp(0., 1.)
}

pub(super) fn giant(s: &mut Site) {
    s.with_finish(Finish::Stone, |s| {
        octagon(s);
        pyramid(s);
        grotto(s);
        cascades(s);
    });
    hero(s);
}

fn ring(r: f32) -> [Vec2; 8] {
    std::array::from_fn(|i| Vec2::from_angle(PI * (i as f32 + 0.5) / 4.) * r)
}

/// Two floors of rough arches round a court, and a gallery on top of them.
fn octagon(s: &mut Site) {
    let sides = |r: f32| {
        let p = ring(r);
        [0, 1, 2, 3, 4, 5, 6, 7].map(|i| [p[i], p[(i + 1) % 8]])
    };
    let tau = 8;
    s.post(TUFF, Vec2::ZERO, &[(38., -DEEP), (37., 0.6)], tau);
    for [a, b] in sides(33.) {
        let (mid, long) = (0.5 * (a + b), a.distance(b));
        let out = mid.normalize();
        s.placed(mid - out * 5., (b - a).to_angle(), |s| {
            for u in bays(long - 4., 3) {
                let wide = (long - 4.) / 3.;
                let p = Vec2::new(u, 0.);
                s.bay(
                    TUFF,
                    p,
                    0.,
                    [0.62 * wide, 8.6, 11.],
                    [0.38 * wide, 10.],
                    false,
                );
                s.bay(
                    PALE,
                    p,
                    11.,
                    [0.6 * wide, 18.6, 21.],
                    [0.4 * wide, 9.4],
                    false,
                );
                s.bay(
                    TUFF,
                    p,
                    21.,
                    [0.62 * wide, 28.6, 31.],
                    [0.38 * wide, 8.8],
                    false,
                );
            }
            s.block(DARK, [0., 0., long - 10., 5.], 0., 30.);
            s.block(PALE, [0., 0., long - 1., 11.], 10.6, 11.4);
            s.block(PALE, [0., 0., long - 1., 10.4], 20.6, 21.4);
            s.block(PALE, [0., 0., long - 1., 10.4], 31., 31.7);
            for side in [-1., 1.] {
                s.block(PALE, [0., side * 4.9, long - 2., 0.5], 31.7, 32.7);
            }
        });
        for (r, h) in [(4., 11.), (3.6, 21.), (3.2, 32.7)] {
            s.post(TUFF, a, &[(r, 0.), (r - 0.4, h)], 6);
        }
        if s.near() {
            for i in 0..5 {
                let p = a.lerp(b, 0.1 + 0.2 * i as f32) + out * 1.6;
                s.boulder(TUFF, p, 0., 1.5 + 0.4 * (i % 3) as f32);
            }
        }
    }
}

const TIP: Vec2 = Vec2::new(27., 0.);

fn pyramid(s: &mut Site) {
    s.block(TUFF, [TIP.x, 0., 13., 14.], 0., 34.);
    s.taper(TUFF, [TIP.x, 0., 10.6, 10.6], 34., 59.6, [2.7, 2.7]);
    for k in 1..s.steps(12, 6, 0) {
        let t = k as f32 / 12.;
        let w = 10.6 - 7.9 * t + 0.24;
        s.block(PALE, [TIP.x, 0., w, w], 34. + 25.6 * t, 34.3 + 25.6 * t);
    }
    for v in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(TIP + v * 5.2, 35.), v, [1.8, 3.4], false);
    }
    s.block(PALE, [TIP.x, 0., 3.4, 3.4], 59.6, 62.);
}

/// Hercules leans on his club and holds the apples behind his back. Eight people fit into the club.
fn hero(s: &mut Site) {
    let at = |x: f32, y: f32, z: f32| Vec3::new(TIP.x + x, 62. + y, z);
    s.with_finish(Finish::Matte, |s| {
        let n = s.steps(10, 8, 6);
        let mut limb = |a: Vec3, b: Vec3, r: f32| s.beam(BRONZE, a, b, r);
        limb(at(0., 0., -0.7), at(0.1, 2., -0.62), 0.34);
        limb(at(0.1, 2., -0.62), at(0., 3.9, -0.42), 0.46);
        limb(at(0.5, 0., 0.8), at(0.5, 2., 0.7), 0.32);
        limb(at(0.5, 2., 0.7), at(0., 3.9, 0.42), 0.44);
        limb(at(0.1, 6.5, -1.2), at(-0.2, 5., -1.6), 0.3);
        limb(at(-0.2, 5., -1.6), at(-0.8, 4.4, -0.5), 0.26);
        limb(at(0.1, 6.5, 1.2), at(0.3, 5.1, 1.9), 0.3);
        limb(at(0.3, 5.1, 1.9), at(0.7, 4.4, 1.6), 0.26);
        limb(at(1., 0., 2.2), at(0.5, 5.4, 1.7), 0.5);
        let p = TIP;
        s.post(
            BRONZE,
            p,
            &[
                (0.5, 65.4),
                (0.82, 66.),
                (0.74, 67.),
                (1.16, 68.2),
                (1.1, 68.9),
                (0.4, 69.3),
                (0.32, 69.6),
            ],
            n,
        );
        s.post(
            BRONZE,
            p + Vec2::X * 0.1,
            &[(0.2, 69.4), (0.52, 69.8), (0.54, 70.3), (0.05, 70.8)],
            n,
        );
    });
}

/// The grotto with the hidden jets, and the first pools under it.
fn grotto(s: &mut Site) {
    let y = hill(60.);
    s.block(TUFF, [48., 0., 22., 44.], y - DEEP, y + 3.);
    s.block(FLAGS, [66., 0., 18., 40.], y - DEEP - 6., y + 0.8);
    for z in bays(40., 7) {
        let at = Vec3::new(59.1, y + 0.8, z);
        s.light(DARK, at, Vec2::X, [3.6, 5.6], false);
    }
    s.block(TUFF, [55., 0., 8., 44.], y, y + 8.);
    s.block(PALE, [55., 0., 8.8, 44.8], y + 7.6, y + 8.4);
    for side in [-1., 1.] {
        s.block(TUFF, [62., side * 21., 14., 5.], y - DEEP, y + 7.);
        for k in 0..6 {
            // Stairs down both sides.
            let x = 45. + 2.4 * k as f32;
            let top = y + 9. - 1.3 * k as f32;
            s.block(PALE, [x, side * 25., 2.4, 5.], y - DEEP, top.max(y + 0.6));
        }
    }
    let n = s.steps(20, 14, 8);
    s.post(PALE, Vec2::new(67., 0.), &[(6.4, y), (6.4, y + 1.5)], n);
    s.post(WATER, Vec2::new(67., 0.), &[(5.9, y), (5.9, y + 1.56)], n);
    s.post(
        [206, 222, 228],
        Vec2::new(67., 0.),
        &[
            (0.3, y + 1.5),
            (0.5, y + 8.),
            (0.9, y + 9.),
            (0.1, y + 10.4),
        ],
        6,
    );
}

/// Three long flights of low steps with water on them, a pool at the end of each, and stairs beside them.
fn cascades(s: &mut Site) {
    let n = s.steps(66, 44, 22);
    let [from, to] = [76., 304.];
    let step = (to - from) / n as f32;
    for i in 0..n {
        let x = from + step * (i as f32 + 0.5);
        let y = hill(x - 0.5 * step) + 1.6;
        let lo = hill(x) - DEEP;
        s.block(TUFF, [x, 0., step + 0.02, 12.4], lo, y);
        s.block([188, 208, 216], [x, 0., step + 0.3, 8.6], y - 2.2, y + 0.12);
        for side in [-1., 1.] {
            s.block(PALE, [x, side * 6.6, step + 0.02, 1.2], lo, y + 1.1);
            s.block(FLAGS, [x, side * 9.4, step + 0.02, 4.2], lo, y - 0.2);
        }
    }
    for x in [150., 226., 310.] {
        let y = hill(x) + 1.2;
        let r = if x > 300. { 17. } else { 11. };
        let c = Vec2::new(x, 0.);
        let k = s.steps(24, 16, 10);
        s.post(TUFF, c, &[(r + 1.4, y - DEEP), (r + 1.4, y + 1.4)], k);
        s.post(WATER, c, &[(r, y), (r, y + 1.5)], k);
    }
}
