//! Göreme: cones of soft tuff, hollowed out by monks into chapels, dining rooms and a convent of
//! several floors.
use super::*;
use crate::sculpt::{melt, surface};

const TUFF: Colour = [216, 200, 168];
const BUFF: Colour = [198, 176, 140];
const SHADE: Colour = [176, 152, 118];

/// A cone of rock: its middle, its foot's radius and its height.
struct Rock(f32, f32, f32, f32);

const ROCKS: [Rock; 11] = [
    // The convent, tallest of all, and the monastery facing it.
    Rock(-34., -24., 15., 23.),
    Rock(-24., -17., 9., 15.),
    Rock(-35., 14., 13., 17.),
    // The Dark Church's cliff and its neighbours round the hollow.
    Rock(4., -26., 15., 15.),
    Rock(20., -24., 13., 17.),
    Rock(34., -14., 12., 14.),
    Rock(38., 4., 12., 16.),
    Rock(29., 20., 11., 12.),
    Rock(10., 26., 12., 14.),
    Rock(-10., 27., 9., 10.),
    Rock(2., -4., 6., 8.),
];

/// The distance to the rocks at `p`, below 0 inside.
fn rocks(p: Vec3) -> f32 {
    let mut d = p.y - 0.8;
    for (i, &Rock(x, z, r, h)) in ROCKS.iter().enumerate() {
        let q = Vec2::new(p.x - x, p.z - z);
        let a = q.to_angle();
        // Rain has fluted the sides and rounded the tops.
        let flute = 0.06 * (a * 5. + i as f32).sin() + 0.035 * (a * 11. + 2. * i as f32).sin();
        let t = (p.y / h).clamp(-0.2, 1.3);
        let wide = r * (1. + flute) * (1. - 0.82 * t.max(0.).powf(1.15));
        let side = (q.length() - wide) * 0.86;
        d = melt(d, side.max(p.y - h), 1.6);
    }
    // Beds of harder rock stand out a little.
    d + 0.16 * (p.y * 1.7).sin()
}

/// Where a line going out from `mid` along `way`, `aside` of it and at `y`, leaves the rock.
fn skin(mid: Vec2, way: Vec2, [aside, y]: [f32; 2]) -> Vec2 {
    let mid = mid + way.perp() * aside;
    let mut t = 0.;
    while t < 30. && rocks(point(mid + way * t, y)) < 0. {
        t += 0.05;
    }
    mid + way * t
}

struct Hole {
    rock: usize,
    /// Its bearing from the rock's middle, in degrees from `+x` toward `+z`.
    side: f32,
    y: f32,
    size: [f32; 2],
    arch: bool,
}

fn hole(s: &mut Site, h: &Hole, framed: bool) {
    let Rock(x, z, ..) = ROCKS[h.rock];
    let way = Vec2::from_angle(h.side.to_radians());
    let [w, tall] = h.size;
    let line = if h.arch {
        arch(w, tall, false, 5)
    } else {
        let (a, b) = (0.5 * w, tall);
        vec![
            Vec2::new(-a, 0.),
            Vec2::new(a, 0.),
            Vec2::new(a, b),
            Vec2::new(-a, b),
        ]
    };
    // Laid on the rock's own slope. Coarser rock farther off needs more to clear it.
    let proud = match s.lod {
        Lod::Full => 0.14,
        Lod::Mid => 0.3,
        Lod::Far => 0.8,
    } + if w > 2. { 0.25 } else { 0. };
    let mut lay = |c: Colour, grow: Vec2, proud: f32| {
        let on: Vec<Vec3> = line
            .iter()
            .map(|q| {
                let (u, y) = (q.x * grow.x, h.y + q.y * grow.y);
                point(skin(Vec2::new(x, z), way, [u, y]) + way * proud, y)
            })
            .collect();
        // Where two rocks meet, an opening would stretch from one to the other.
        let out = |p: &Vec3| p.xz().dot(way);
        let near = on.iter().map(out).fold(f32::INFINITY, f32::min);
        let far = on.iter().map(out).fold(f32::NEG_INFINITY, f32::max);
        if far - near > 2.6 {
            return;
        }
        for t in triangulate(&line) {
            face(s.m.part(c), &t.map(|i| on[i]), point(way, 0.3));
        }
    };
    if framed {
        lay(PAINT_RED, Vec2::new(1.4, 1.14), proud);
    }
    lay(DARK, Vec2::ONE, proud + if framed { 0.08 } else { 0. });
}

pub(super) fn rocks_site(s: &mut Site) {
    let cell = match s.lod {
        Lod::Full => 0.95,
        Lod::Mid => 1.6,
        Lod::Far => 3.2,
    };
    let half = Vec3::new(56., 0., 46.);
    let lo = Vec3::new(-half.x, -2., -half.z);
    let skin = surface(rocks, lo, Vec3::new(half.x, 25., half.z), cell);
    let tones = skin.by_openness(rocks, 2.);
    for (tone, c) in tones.into_iter().zip([SHADE, BUFF, TUFF]) {
        let part = s.m.smooth_part(c);
        for t in tone {
            part.add(&t, &[[0, 1, 2]]);
        }
    }
    s.heap(half.xz() - 2., 2.5, |p| {
        let mut y = 24.;
        while y > 0.3 && rocks(point(p, y)) > 0. {
            y -= 0.4;
        }
        y
    });
    let monks = s.phase == Some("monks");
    // The convent: six floors of rooms, joined by tunnels closed with millstones.
    for floor in 0..6 {
        let y = 1. + 3.1 * floor as f32;
        for k in 0..7 - floor {
            let side = 45. + 24. * (k as f32 - 0.5 * (6 - floor) as f32);
            // Where the front has fallen, whole rooms stand open.
            let open = !monks && (floor + 2 * k) % 5 == 0;
            let size = if open { [2.4, 2.2] } else { [0.9, 1.5] };
            hole(
                s,
                &Hole {
                    rock: 0,
                    side,
                    y,
                    size,
                    arch: k % 2 == 0,
                },
                false,
            );
        }
    }
    for floor in 0..3 {
        for k in 0..4 {
            let side = -70. + 26. * k as f32;
            let y = 1. + 3.2 * floor as f32;
            hole(
                s,
                &Hole {
                    rock: 2,
                    side,
                    y,
                    size: [1., 1.6],
                    arch: k % 2 == 1,
                },
                false,
            );
        }
    }
    // Chapels, each with its door, and windows of cells above.
    for (rock, side) in [
        (3, 90.),
        (4, 100.),
        (5, 150.),
        (6, 185.),
        (7, 225.),
        (8, 265.),
        (9, 280.),
        (1, 20.),
        (10, 70.),
    ] {
        hole(
            s,
            &Hole {
                rock,
                side,
                y: 0.6,
                size: [1.3, 2.3],
                arch: true,
            },
            monks || rock == 3,
        );
        let Rock(.., h) = ROCKS[rock];
        for k in 0..3 {
            let side = side - 34. + 34. * k as f32;
            hole(
                s,
                &Hole {
                    rock,
                    side,
                    y: 0.4 * h,
                    size: [0.8, 1.1],
                    arch: false,
                },
                false,
            );
        }
        hole(
            s,
            &Hole {
                rock,
                side: side + 10.,
                y: 0.62 * h,
                size: [0.7, 0.8],
                arch: true,
            },
            false,
        );
    }
    // The Dark Church's carved front: rows of blind arches picked out in red paint.
    for row in 0..2 {
        for k in 0..5 {
            let side = 58. + 8. * k as f32 + 36. * (k / 3) as f32 * 0.5;
            let y = 4.2 + 2.4 * row as f32;
            hole(
                s,
                &Hole {
                    rock: 3,
                    side,
                    y,
                    size: [1., 1.8],
                    arch: true,
                },
                true,
            );
        }
    }
    if s.phase == Some("museum") {
        // The paved path visitors follow.
        for i in 0..22 {
            let a = 0.4 + 5.4 * i as f32 / 22.;
            let p = Vec2::new(3., 5.) + Vec2::from_angle(a) * Vec2::new(19., 13.);
            s.placed(p, a + FRAC_PI_2, |s| {
                s.with_finish(Finish::Stone, |s| {
                    s.block(ASHLAR, [0., 0., 5.2, 2.4], 0., 0.64)
                });
            });
        }
    }
}
