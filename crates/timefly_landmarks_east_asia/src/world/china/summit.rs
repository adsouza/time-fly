//! Two holy summits: Wudang's hall of gilded bronze behind its wall in the clouds, and the gate
//! at the top of Taishan's last and steepest stairs.
use super::*;

const ROCK: Colour = [142, 134, 118];
const CRAG: Colour = [120, 114, 100];
const SCRUB: Colour = [82, 96, 58];
const GOLD: Colour = [206, 160, 72];
const DARK_GOLD: Colour = [150, 108, 52];
const PAVING: Colour = [178, 172, 158];

/// The golden peak: how high the ground stands. `+z` is where the hall looks, east.
fn peak(p: Vec2) -> f32 {
    let r = (p / Vec2::new(50., 38.)).length();
    let rough = 1.6 * (0.3 * p.x + (0.21 * p.y).sin()).sin() * (0.27 * p.y).cos();
    let top = 34.;
    let ledge = 17.;
    let crown = ledge + (top - ledge) * (1. - eased(0.24, 0.62, r));
    let foot = ledge * (1. - eased(0.8, 1.02, r));
    let y = if r < 0.7 { crown } else { foot };
    let bare = eased(0.24, 0.34, r) * (1. - eased(0.56, 0.62, r)) + eased(0.82, 0.9, r);
    (y + rough * bare * 0.8).max(LOW)
}

pub(super) fn golden_hall(s: &mut Site) {
    let half = Vec2::new(54., 42.);
    s.land(half, [54, 42], peak, |p, steep| {
        let r = (p / Vec2::new(50., 38.)).length();
        Some(if r < 0.25 || (r > 0.62 && r < 0.8) {
            PAVING
        } else if steep > 1.5 {
            CRAG
        } else if steep > 0.9 {
            ROCK
        } else {
            SCRUB
        })
    });
    s.heap(half, 2., peak);
    wall(s);
    let y = 34.;
    s.block(GRANITE, [0., 0., 19., 14.], y - 6., y + 0.5);
    s.block(GRANITE, [0., -0.4, 7.4, 6.2], y, y + 1.3);
    bronze_hall(s, y + 1.3);
    // A rail of marble posts, and the steps up from the wall.
    let rail = [
        [0., -6.8, 18.6, 0.2],
        [9.3, 0., 0.2, 13.6],
        [-9.3, 0., 0.2, 13.6],
    ];
    for at in rail {
        s.block(LIME, at, y + 0.5, y + 1.5);
    }
    for side in [-1., 1.] {
        s.block(LIME, [side * 5.8, 6.8, 7., 0.2], y + 0.5, y + 1.5);
        // Little brick rooms for the seal and the oracle.
        let p = Vec2::new(side * 7., -4.2);
        s.block(OCHRE, [p.x, p.y, 2.6, 2.6], y + 0.5, y + 3.1);
        s.swept_roof([72, 104, 92], p, Vec2::splat(2.), 0.6, [y + 3.1, 1.3]);
    }
    s.climb(
        GRANITE,
        Vec3::new(0., 17.2, 24.5),
        Vec3::new(0., y + 0.5, 7.),
        3.,
        12.,
    );
    s.pines(half - 3., 170, [3., 6.5], |p| {
        let r = (p / Vec2::new(50., 38.)).length();
        ((0.34..0.58).contains(&r) || r > 0.86)
            .then(|| peak(p) - 0.2)
            .filter(|_| p.x.abs() > 3. || p.y < 0.)
    });
}

/// The hall: bronze from end to end, and gold on top of that, 5.54 m high.
fn bronze_hall(s: &mut Site, lo: f32) {
    let (l, w) = (4.4, 3.15);
    let o = Vec2::new(0., -0.4);
    s.block(DARK_GOLD, [0., o.y - 0.5 * w, l, 0.12], lo, lo + 2.5);
    for side in [-1., 1.] {
        s.block(DARK_GOLD, [side * 0.5 * l, o.y, 0.12, w], lo, lo + 2.5);
        let u = side * 0.36 * l;
        s.block(DARK_GOLD, [u, o.y + 0.5 * w, 0.28 * l, 0.1], lo, lo + 2.1);
    }
    if s.near() {
        for i in 0..4 {
            for v in [-1., 1.] {
                let p = Vec2::new(l * (i as f32 / 3. - 0.5), o.y + v * 0.5 * w);
                s.post(GOLD, p, &[(0.13, lo), (0.12, lo + 2.4)], s.steps(10, 6, 4));
            }
        }
        // The dark warrior on his seat, with a lamp that has never gone out.
        s.block(GOLD, [0., o.y - 0.8, 1., 0.7], lo, lo + 0.5);
        s.seated(GOLD, Vec2::new(0., o.y - 0.8), Vec2::Y, lo + 0.5, 1.4);
        let room = [Vec3::new(-2.2, lo, -2.), Vec3::new(2.2, lo + 2.6, 1.2)];
        s.m.light(Vec3::new(0., lo + 1.6, 0.), 3., room);
    }
    s.block(GOLD, [0., o.y, l + 0.2, w + 0.2], lo + 2.2, lo + 2.55);
    s.taper(
        GOLD,
        [0., o.y, l + 1.9, w + 1.9],
        lo + 2.55,
        lo + 3.15,
        [l - 0.5, w - 0.5],
    );
    s.block(DARK_GOLD, [0., o.y, l - 0.6, w - 0.6], lo + 3.1, lo + 3.75);
    s.swept_roof(
        GOLD,
        o,
        0.5 * Vec2::new(l + 1.4, w + 1.4),
        1.1,
        [lo + 3.75, 1.3],
    );
    s.ridge(GOLD, o, 1.1, lo + 5.05, 0.28);
}

/// The wall of the Forbidden City of the clouds, which leans in all round.
fn wall(s: &mut Site) {
    let n = s.steps(40, 40, 20);
    let at = |i: usize| radial(i, n) * Vec2::new(39., 29.6);
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let out = (0.5 * (a + b)).normalize() * 1.1;
        let ring = [a - out, a + out, b + out, b - out];
        s.polygon([164, 122, 100], &ring, 6., 21.4);
        let cap = [a - 1.3 * out, a + 1.3 * out, b + 1.3 * out, b - 1.3 * out];
        s.polygon([88, 108, 98], &cap, 21.4, 21.9);
    }
    // Four gates, of which people may use one.
    for i in 0..4 {
        let p = radial(i, 4) * Vec2::new(39., 29.6);
        let turned = if i % 2 == 0 { [5., 7.] } else { [7., 5.] };
        s.block(OCHRE, [p.x, p.y, turned[0], turned[1]], 6., 22.6);
        let half = 0.5 * Vec2::from(turned) + 0.9;
        let y = 22.6;
        s.swept_roof([72, 104, 92], p, half, 0.4, [y, 2.4]);
        if s.near() {
            let out = p.normalize();
            let q = p + out * (0.5 * turned[i % 2]);
            let size = if i % 2 == 0 { [0.2, 2.6] } else { [2.6, 0.2] };
            s.block(SHADE, [q.x, q.y, size[0], size[1]], 17., 20.4);
        }
    }
}

/// How high Taishan's shoulder stands round the gate: `+z` is downhill.
fn shoulder(p: Vec2) -> f32 {
    const TOP: f32 = 40.;
    let stair = TOP - (TOP - 3.) * ((p.y - 6.) / 48.).clamp(0., 1.);
    let side = eased(5., 22., p.x.abs());
    let rough =
        1.5 * (0.33 * p.x + 0.7 * (0.23 * p.y).sin()).sin() + 1.1 * (0.41 * p.y - 0.19 * p.x).sin();
    let crag = 7. * side * (1. + 0.4 * (0.17 * p.y + p.x.signum()).sin());
    let back = 1. - 0.85 * eased(2., -16., p.y);
    (stair + (crag + rough * side) * back).max(LOW)
}

pub(super) fn south_gate(s: &mut Site) {
    let half = Vec2::new(34., 58.);
    s.land(half, [38, 62], shoulder, |p, steep| {
        Some(if p.x.abs() < 14. && p.y < 6. {
            PAVING
        } else if steep > 1.25 {
            ROCK
        } else if steep > 0.95 {
            CRAG
        } else {
            SCRUB
        })
    });
    s.heap(half, 2., shoulder);
    let y = 40.;
    // The last of the Eighteen Bends, between red rails.
    let flights = 4;
    for i in 0..flights {
        let [a, b] = [i, i + 1].map(|k| k as f32 / flights as f32);
        let z = |t: f32| 54. - 48. * t;
        let h = |t: f32| 3.3 + 37. * t;
        let foot = Vec3::new(0., h(a), z(a));
        let head = Vec3::new(0., h(b), z(b) + 1.6);
        s.climb(PAVING, foot, head, 5.4, (h(a) - 4.).max(0.));
        s.block(
            PAVING,
            [0., z(b) + 0.8, 5.4, 1.6],
            (h(b) - 4.).max(0.),
            h(b),
        );
        for side in [-1., 1.] {
            let x = side * 2.9;
            let up = Vec3::Y * 0.9;
            s.rod(
                RED,
                Vec3::new(x, foot.y, foot.z) + up,
                Vec3::new(x, head.y, head.z) + up,
                0.09,
            );
            let base = Vec3::new(x, 0.5 * (foot.y + head.y) - 0.6, 0.5 * (foot.z + head.z));
            if s.near() {
                for k in 0..4 {
                    let t = k as f32 / 3.;
                    let p = Vec3::new(x, foot.y, foot.z).lerp(Vec3::new(x, head.y, head.z), t);
                    s.block(PAVING, [p.x, p.z, 0.3, 0.3], p.y - 1.2, p.y + 1.);
                }
            }
            s.m.collide(base + Vec3::Y, Vec3::new(0.3, 1., 0.5));
        }
    }
    gate(s, y + 0.3);
    s.pines(half - 2., 90, [3.5, 7.], |p| {
        (p.x.abs() > 9. && (p.y > 8. || p.x.abs() > 19.)).then(|| shoulder(p) - 0.2)
    });
}

/// The gate: a red gatehouse on a stone arch, and red walls to either side.
fn gate(s: &mut Site, y: f32) {
    let red = [168, 66, 50];
    let (l, w) = (16., 8.4);
    // The base, with a way through.
    for side in [-1., 1.] {
        s.block(red, [side * 5., 0., 6., w], y - 3., y + 6.4);
        s.block(red, [side * 11.6, 0., 7.4, 2.6], y - 3., y + 4.4);
        s.block(GREY_TILE, [side * 11.6, 0., 7.8, 3.2], y + 4.4, y + 4.9);
    }
    s.block(red, [0., 0., 4., w], y + 4.2, y + 6.4);
    s.block(PAVING, [0., 0., 4., w + 1.], y - 3., y + 0.05);
    let arch = arch_line(2., 2.4);
    for v in [-1., 1.] {
        let at = Vec3::new(0., y, v * 0.5 * w);
        s.relief(GRANITE, at + Vec3::Y * 4.3, Vec2::Y * v, &arch, 0.12);
    }
    s.block(GRANITE, [0., 0., l + 0.5, w + 0.5], y + 6.4, y + 6.8);
    // The house on top of it, `the pavilion that rubs the sky`.
    let look = Look {
        post: RED,
        wall: red,
        tile: [204, 158, 62],
    };
    s.hall(look, [0., 0., 11., 5.6], y + 6.8, 3, [3.2, 2.8]);
}

/// A name board's outline: `w` half across and `h` high.
fn arch_line(w: f32, h: f32) -> [Vec2; 4] {
    let h = 0.42 * h;
    [
        Vec2::new(-0.7 * w, 0.),
        Vec2::new(0.7 * w, 0.),
        Vec2::new(0.7 * w, h),
        Vec2::new(-0.7 * w, h),
    ]
}
