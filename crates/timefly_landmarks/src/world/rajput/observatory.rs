//! Jantar Mantar, Maharaja Jai Singh's observatory at Jaipur: sundials and star instruments built
//! of stone, as big as houses. `+x` runs east and `-z` north, as the instruments need.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-9., 3.),
    yaw: 90.,
};
/// Yellow-washed masonry, and the marble or lime the scales are cut in.
const WASH: Colour = [214, 166, 92];
const SCALE: [Colour; 2] = [[206, 196, 170], [240, 238, 230]];
const BRASS: Colour = [176, 134, 62];
const LATITUDE: f32 = 26.92;

/// The wall round the yard on the survey.
const WALL: [[f32; 2]; 12] = [
    [93.7, 45.9],
    [-12.5, 72.],
    [-19., 68.8],
    [-22.7, 50.8],
    [-31.3, 40.6],
    [-39.4, 45.],
    [-60., 46.2],
    [-94., 54.],
    [-112., -22.],
    [-43.7, -40.],
    [13.5, -53.],
    [68., -66.],
];

pub(super) fn yard(s: &mut Site) {
    let p = PLAN;
    let worn = s.phase == Some("worn");
    let marble = SCALE[usize::from(s.phase != Some("worn"))];
    let mut line: Vec<_> = WALL.iter().map(|w| p.at(w[0], w[1])).collect();
    line.push(p.at(82.8, -1.));
    line.push(line[0]);
    for w in line.windows(2) {
        s.strip(SANDSTONE, [w[0], w[1]], [0., 3.6], 0.9);
        if s.near() {
            s.strip(BUFF, [w[0], w[1]], [3.6, 3.9], 1.2);
        }
    }
    let great = p.at(30., -25.);
    s.placed(great, 0., |s| {
        sundial(s, marble, [22.3, 22.6, 15.15, 2.8], !worn)
    });
    let small = p.at(4., 31.);
    s.placed(small, 0., |s| {
        sundial(s, marble, [6.9, 7., 4.6, 1.5], !worn)
    });
    zodiac(s, marble);
    bowls(s, marble, p.at(-26., 2.6));
    pillars_of_ram(s, marble, p.at(-66., -4.2), 0);
    pillars_of_ram(s, marble, p.at(-90., -4.2), 1);
    rings(s, p.at(-80., -20.));
    noon_discs(s, marble, p.at(-12.6, 29.));
    noon_wall(s, marble, p.at(-52., 33.));
    brass(s, p.at(-45., -18.), p.at(-46., 6.), p.at(-72., 32.));
    for (e, n, l, w) in [
        (7.2, 6.2, 39., 9.),
        (41.4, 6.4, 21., 8.),
        (1.6, -30., 13., 34.),
        (44., 26., 26., 24.),
        (75., 32., 22., 18.),
        (62., -27., 12., 66.),
    ] {
        let q = p.at(e, n);
        s.block(if worn { EARTH } else { LAWN }, [q.x, q.y, l, w], 0., 0.64);
    }
    let house = p.at(47., 64.);
    s.block(WASH, [house.x, house.y - 2., 20., 13.], 0., 6.);
    let room = p.at(-16., 24.);
    s.kiosk([WASH, SCALE[1]], room, 0., 3.6, 2.8);
}

/// A sundial whose straight edge points at the pole: `half` its length, how high it climbs, and
/// the radius and breadth of the curved scales it throws its shadow on.
fn sundial(s: &mut Site, marble: Colour, [half, high, r, broad]: [f32; 4], crowned: bool) {
    let thick = 0.036 * half + 0.35;
    let apart = 0.062 * half + 0.6;
    // Two sloping walls with a stair between them. North is -z.
    let slope = [
        Vec2::new(-half, 0.),
        Vec2::new(half, 0.),
        Vec2::new(half, high),
    ];
    for side in [-1., 1.] {
        let at = Vec3::new(side * apart, 0., 0.);
        s.pierced(WASH, at, Vec2::NEG_Y, &slope, thick);
        let edge = |z: f32| Vec3::new(side * apart, 0.5 * high * (1. - z / half) + 0.06, z);
        s.beam(marble, edge(half - 0.4), edge(0.4 - half), 0.34 * thick);
    }
    let n = s.steps(26, 13, 6);
    for i in 0..n {
        let t = (i as f32 + 1.) / n as f32;
        let z = half - 2. * half * (i as f32 + 0.5) / n as f32;
        let y = (high * t - 0.05 * high).max(0.62);
        s.block(
            WASH,
            [0., z, 2. * apart - thick, 2. * half / n as f32],
            0.,
            y,
        );
        s.m.collide(
            Vec3::new(0., 0.5 * high * t, z),
            Vec3::new(2. * apart + thick, high * t, 2. * half / n as f32),
        );
    }
    // Arches that let the wind through the tall end.
    if s.near() && half > 10. {
        for side in [-1., 1.] {
            for (i, h) in [(0, 3.), (1, 4.4), (2, 5.8), (3, 7.)] {
                let z = -2. - 5.2 * i as f32;
                let at = Vec3::new(side * (apart + 0.5 * thick), 0.6, z);
                s.niche(SHADE, at, Vec2::X * side, [2.6, h]);
            }
        }
    }
    let lat = LATITUDE.to_radians();
    let hub = 0.5 * high;
    let floor = |a: f32| hub - r * a.cos() * lat.cos();
    // The scale starts where it comes out of the ground.
    let from = if floor(0.) > 0.7 {
        0.
    } else {
        ((hub - 0.7) / (r * lat.cos())).acos()
    };
    let from = from.max(((apart + thick) / r).asin());
    let k = s.steps(18, 10, 5);
    for side in [-1., 1.] {
        let on = |a: f32, v: f32| {
            let d = r * a.cos();
            Vec3::new(
                side * r * a.sin(),
                hub - d * lat.cos() + v * lat.sin(),
                -d * lat.sin() - v * lat.cos(),
            )
        };
        let step = (0.5 * PI - from) / k as f32;
        for i in 0..k {
            let [a, b] = [i, i + 1].map(|j| from + step * j as f32);
            let [e, f] = [0.5 * broad, -0.5 * broad];
            let quad = [on(a, e), on(b, e), on(b, f), on(a, f)];
            let up = Vec3::new(-side, 0.6, 0.);
            face(s.m.part(marble), &quad, up);
            // Masonry under it, a step at a time.
            let mid = 0.5 * (quad[0] + quad[2]);
            let wide = (quad[1].x - quad[0].x).abs().max(0.12);
            let low = quad.iter().map(|q| q.y).fold(f32::MAX, f32::min);
            s.block(WASH, [mid.x, mid.z, wide, broad], 0., (low - 0.04).max(0.3));
        }
        // The outer wall of the scale, with a stair up it.
        let end = on(0.5 * PI, 0.);
        let out = 0.09 * r + 0.3;
        s.block(
            WASH,
            [end.x + side * 0.5 * out, end.z, out, broad],
            0.,
            hub + 0.12,
        );
        let foot = Vec3::new(end.x + side * 0.6 * out, 0., end.z + 0.8 * r);
        s.climb(
            WASH,
            foot,
            Vec3::new(foot.x, hub, end.z + 0.4 * broad),
            out,
            0.,
        );
    }
    if crowned && half > 10. {
        s.kiosk(
            [WASH, marble],
            Vec2::new(0., 1.4 - half),
            high - 0.4,
            2.4,
            2.6,
        );
    } else {
        let at = [0., 1. - half, 2. * apart, 1.6];
        s.block(WASH, at, 0., high);
    }
}

/// Twelve small sundials, one to each sign of the zodiac, each turned its own way.
fn zodiac(s: &mut Site, marble: Colour) {
    let q = PLAN.at(-25.5, -23.5);
    s.block(WASH, [q.x, q.y, 27., 17.], 0., 0.62);
    for i in 0..12 {
        let (col, row) = (i % 4, i / 4);
        let p = Vec2::new(
            q.x + 6.6 * (col as f32 - 1.5),
            q.y + 5.4 * (row as f32 - 1.),
        );
        let yaw = 0.42 * (TAU * i as f32 / 12.).sin();
        s.placed(p, yaw, |s| {
            let slope = [Vec2::new(-1.9, 0.), Vec2::new(1.9, 0.), Vec2::new(1.9, 2.4)];
            s.pierced(WASH, Vec3::Y * 0.62, Vec2::NEG_Y, &slope, 0.6);
            for k in 0..3 {
                let h = 0.8 * (k as f32 + 0.7);
                let z = 1.27 * (1. - k as f32);
                s.m.collide(Vec3::new(0., 0.62 + 0.5 * h, z), Vec3::new(0.6, h, 1.27));
            }
            let n = s.steps(6, 4, 2);
            for side in [-1., 1.] {
                let on = |j: usize| {
                    let (sin, cos) = (0.5 * PI * (0.16 + 0.84 * j as f32 / n as f32)).sin_cos();
                    Vec2::new(side * 1.5 * sin, 2.3 - 1.4 * cos)
                };
                for j in 0..n {
                    let (a, b) = (on(j), on(j + 1));
                    let quad = [
                        Vec3::new(a.x, a.y, -0.4),
                        Vec3::new(b.x, b.y, -0.4),
                        Vec3::new(b.x, b.y, 0.4),
                        Vec3::new(a.x, a.y, 0.4),
                    ];
                    face(s.m.part(marble), &quad, Vec3::new(-side, 0.6, 0.));
                    let at = [0.5 * (a.x + b.x), 0., (b.x - a.x).abs().max(0.1), 0.8];
                    s.block(WASH, at, 0.62, a.y - 0.03);
                }
                s.block(WASH, [side * 1.66, 0., 0.32, 0.8], 0.62, 2.36);
            }
        });
    }
}

/// Two bowls that mirror the sky, cut in strips with walks between for the watcher.
fn bowls(s: &mut Site, marble: Colour, q: Vec2) {
    let r = 2.7;
    for (k, off) in [-4.6, 4.6].into_iter().enumerate() {
        let p = Vec2::new(q.x, q.y + off);
        let n = s.steps(24, 12, 8);
        s.arc(WASH, p, [r + 0.05, 1.5], [0., TAU], n, [0., 2.84]);
        s.arc(marble, p, [r + 0.05, 0.5], [0., TAU], n, [2.84, 2.9]);
        // One bowl has the strips that the other leaves out.
        for i in 0..12 {
            let c = if i % 2 == k { marble } else { SHADE };
            let sink = if i % 2 == k { 1. } else { 1.012 };
            let [a, b] = [i, i + 1].map(|j| TAU * j as f32 / 12.);
            s.shell(c, s.steps(2, 1, 1), s.steps(7, 4, 3), |u, v| {
                let way = Vec2::from_angle(a + (b - a) * u);
                let (sin, cos) = (0.5 * PI * v).sin_cos();
                let y = (2.84 - r * sin * sink).max(0.12);
                point(p + way * (r * cos * sink), y)
            });
        }
        for turn in [0.25, 0.75] {
            let way = Vec2::from_angle(PI * turn);
            let [a, b] = [way, -way].map(|w| point(p + w * r, 2.86));
            s.rod(IRON, a, b, 0.03);
        }
        let foot = Vec3::new(p.x + 7., 0., p.y);
        s.climb(WASH, foot, Vec3::new(p.x + 4., 2.84, p.y), 1.4, 0.);
    }
}

/// A round building open to the sky: a post in the middle, twelve pillars, and between them slabs
/// that carry the scale. Its twin has pillars where this has gaps.
fn pillars_of_ram(s: &mut Site, marble: Colour, p: Vec2, twin: usize) {
    let [r, h] = [3.48, 4.5];
    let shift = if twin == 0 { 0. } else { PI / 12. };
    let n = s.steps(3, 2, 1);
    for i in 0..12 {
        let mid = TAU * i as f32 / 12. + shift;
        let wide = PI / 24. + 0.02;
        s.arc(WASH, p, [r, 0.75], [mid - wide, mid + wide], n, [0., h]);
        let way = Vec2::from_angle(mid);
        let side = way.perp();
        let quad = [
            p + way * 0.6 - side * 0.1,
            p + way * r - side * 0.44,
            p + way * r + side * 0.44,
            p + way * 0.6 + side * 0.1,
        ];
        s.polygon(marble, &quad, 1., 1.12);
        let [a, b] = [0.8, 0.4].map(|t| p + way * (r * t));
        s.block(WASH, [a.x, a.y, 0.3, 0.3], 0., 1.);
        s.block(WASH, [b.x, b.y, 0.2, 0.2], 0., 1.);
    }
    s.arc(
        WASH,
        p,
        [r, 0.75],
        [0., TAU],
        s.steps(36, 18, 10),
        [h - 0.6, h],
    );
    s.arc(
        marble,
        p,
        [r, 0.8],
        [0., TAU],
        s.steps(36, 18, 10),
        [h, h + 0.08],
    );
    s.post(BRASS, p, &[(0.09, 0.), (0.09, h)], 6);
}

/// Two round walls, one inside the other, for finding the bearing of a star.
fn rings(s: &mut Site, p: Vec2) {
    s.round_wall(WASH, p, [4.6, 0.6], [0., 1.], 0.5 * PI, 1.);
    s.round_wall(WASH, p, [8.4, 0.6], [0., 2.], 0.5 * PI, 1.2);
    s.post(WASH, p, &[(0.35, 0.), (0.35, 1.)], 10);
}

/// Two round dials back to back, one lit in summer and the other in winter.
fn noon_discs(s: &mut Site, marble: Colour, p: Vec2) {
    s.block(WASH, [p.x, p.y, 4.6, 5.2], 0., 1.5);
    let lat = LATITUDE.to_radians();
    let axis = Vec3::new(0., lat.sin(), -lat.cos());
    let up = Vec3::new(0., lat.cos(), lat.sin());
    let hub = Vec3::new(p.x, 3.5, p.y);
    let on = |a: f32, r: f32, d: f32| hub + axis * d + (Vec3::X * a.cos() + up * a.sin()) * r;
    let n = s.steps(28, 14, 8);
    let r = 1.85;
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| TAU * k as f32 / n as f32);
        for d in [-0.8, 0.8] {
            let tri = [hub + axis * d, on(a, r, d), on(b, r, d)];
            face(s.m.part(marble), &tri, axis * d);
        }
        let rim = [on(a, r, -0.8), on(b, r, -0.8), on(b, r, 0.8), on(a, r, 0.8)];
        face(s.m.part(WASH), &rim, on(a, 1., 0.) - hub);
    }
    for d in [-1.5, 1.5] {
        s.rod(IRON, hub, hub + axis * d, 0.05);
    }
    s.block(WASH, [p.x, p.y, 1.6, 1.], 1.5, 3.);
    s.m.collide(hub, Vec3::new(3.6, 3.6, 2.4));
}

/// A wall on the meridian with arcs cut in it, to catch the sun at noon.
fn noon_wall(s: &mut Site, marble: Colour, p: Vec2) {
    s.block(WASH, [p.x, p.y, 2.2, 18.], 0., 6.4);
    s.climb(
        WASH,
        Vec3::new(p.x - 2., 0., p.y + 9.),
        Vec3::new(p.x - 2., 6.4, p.y - 3.),
        1.6,
        0.,
    );
    let n = s.steps(14, 8, 4);
    for mid in [-3.6, 3.6] {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| 0.5 * PI * k as f32 / n as f32);
            let side = f32::signum(mid);
            let on = |a: f32, r: f32| {
                let u = side * (r * a.sin() - 3.);
                Vec3::new(p.x + 1.14, 5.9 - r * a.cos(), p.y + mid + u)
            };
            let quad = [on(a, 5.2), on(b, 5.2), on(b, 4.7), on(a, 4.7)];
            face(s.m.part(marble), &quad, Vec3::X);
        }
    }
}

/// The metal instruments: two star maps hung in frames, two hoops on posts and one big ring.
fn brass(s: &mut Site, maps: Vec2, hoops: Vec2, ring: Vec2) {
    let n = s.steps(28, 14, 8);
    for side in [-1., 1.] {
        let q = Vec2::new(maps.x + side * 2., maps.y);
        for post in [-1.6, 1.6] {
            s.block(WASH, [q.x + post, q.y, 0.4, 0.4], 0., 3.4);
        }
        s.block(WASH, [q.x, q.y, 3.6, 0.4], 3.2, 3.6);
        let disc: Vec<_> = (0..n).map(|i| radial(i, n) * 1.21).collect();
        s.relief(BRASS, Vec3::new(q.x, 1.8, q.y), Vec2::Y, &disc, 0.06);
        let q = Vec2::new(hoops.x + side * 2., hoops.y);
        for z in [-1.4, 1.4] {
            s.block(WASH, [q.x, q.y + z, 0.6, 0.6], 0., 2.);
        }
        hoop(s, Vec3::new(q.x, 1.9, q.y), 0.92, 0.07);
    }
    for z in [-3.1, 3.1] {
        s.block(WASH, [ring.x, ring.y + z, 1., 0.7], 0., 6.6);
    }
    s.block(WASH, [ring.x, ring.y, 1., 6.9], 6.2, 6.8);
    hoop(s, Vec3::new(ring.x, 3.5, ring.y), 2.67, 0.1);
}

/// A ring standing up along the meridian, with a cross of bars in it.
fn hoop(s: &mut Site, hub: Vec3, r: f32, t: f32) {
    let n = s.steps(24, 12, 8);
    let on = |i: usize| {
        let p = radial(i % n, n) * r;
        hub + Vec3::new(0., p.y, p.x)
    };
    for i in 0..n {
        s.rod(BRASS, on(i), on(i + 1), t);
    }
    s.rod(BRASS, on(0), on(n / 2), 0.7 * t);
    s.rod(BRASS, on(n / 4), on(n * 3 / 4), 0.7 * t);
}
