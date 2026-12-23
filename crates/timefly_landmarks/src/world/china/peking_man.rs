//! Dragon Bone Hill at Zhoukoudian: a cave full of a hundred thousand winters' ash, dug out from
//! the top down, and since 2018 a second hillside of petals over the hole. `+x` runs north along
//! the hill; `+z` looks east, to the river.
use super::*;
use crate::sculpt::{carve, egg, surface};

const LIMESTONE: Colour = [178, 170, 152];
const HOLLOW: Colour = [112, 98, 78];
const DUSK: Colour = [152, 138, 114];
const SCRUB: Colour = [122, 122, 80];
const CAVE_EARTH: Colour = [164, 118, 78];
const FIELD: Colour = [142, 134, 92];
const PETAL: Colour = [172, 162, 142];
const LEAF: Colour = [126, 134, 98];
const PLANK: Colour = [148, 116, 78];
const HALF: Vec2 = Vec2::new(66., 46.);
const TALL: f32 = 36.;

/// The height of the slope before anybody dug.
fn slope(p: Vec3) -> f32 {
    let ends = 15. * eased(34., 66., p.x.abs());
    let y = TALL - ends - 0.62 * (p.z + 34.).max(0.) - 0.12 * (-34. - p.z).max(0.);
    y.max(LOW - 6.)
}

/// How far `p` is outside the pit's walls.
fn pit(p: Vec3, floor: f32) -> f32 {
    egg(
        p,
        Vec3::new(-2., floor + 16., -7.),
        Vec3::new(21., 30., 15.),
    )
}

/// The hill, with the pit in it `deep` of the way down: 0 to 1.
fn hill(p: Vec3, deep: f32) -> f32 {
    let beds = 0.45 * (0.9 * p.y + 0.4 * (0.11 * p.x).sin()).sin();
    let rough = 0.8 * (0.19 * p.x + (0.23 * p.z).sin()).sin();
    let top = (p.y - slope(p) - 0.5 * rough) * 0.8 - 0.3 * beds;
    let mut d = top
        .max(p.x.abs() - HALF.x + 0.8)
        .max(p.z.abs() - HALF.y + 0.8);
    // The pit is long and narrow, with steep walls, and open to the east at its foot.
    let floor = 27. - deep * 25.4;
    let wall = pit(p, floor) + 0.4 * beds;
    d = carve(d, wall.max(floor - p.y), 0.8);
    if deep > 0.9 {
        let way = Vec3::new(p.x + 10., p.y - 4.4, p.z - 14.);
        let door = (way.x.abs() - 3.).max(way.y - 3.).max(way.z.abs() - 22.);
        d = carve(d, door.max(floor - p.y), 0.4);
    }
    // Pigeon Hall Cave, low in the side, and the Upper Cave where people slept much later.
    let hall = egg(p, Vec3::new(16., 5., 17.), Vec3::new(4., 4., 9.));
    let upper = egg(p, Vec3::new(8., 31., -24.), Vec3::new(3.6, 3., 5.));
    d = carve(d, hall.max(LOW - p.y), 0.5);
    carve(d, upper, 0.4)
}

pub(super) fn dragon_bone_hill(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let deep = match phase {
        "begun" => 0.2,
        "dig" => 0.72,
        _ => 1.,
    };
    let shape = |p: Vec3| hill(p, deep);
    s.block(FIELD, [0., 0.5 * HALF.y, 2. * HALF.x, HALF.y], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        let cell = [1.5, 2.6, 4.6][s.steps(0, 1, 2)];
        let (lo, hi) = (point(-HALF, -cell), point(HALF, TALL + 3.));
        // Bare rock where the hill was dug or hollowed out, and scrub on the slopes.
        let floor = 27. - deep * 25.4;
        let slope = |p: Vec3| p.y > slope(p) - 1.6 && pit(p, floor) > 0.6;
        let skin = surface(shape, lo, hi, cell);
        let tones = skin.by_openness(shape, 2.6).into_iter();
        for (tone, c) in tones.zip([HOLLOW, DUSK, LIMESTONE]) {
            for t in tone {
                let c = if t.iter().all(|&p| slope(p)) {
                    SCRUB
                } else {
                    c
                };
                s.m.smooth_part(c).add(&t, &[[0, 1, 2]]);
            }
        }
        s.solid_rock(HALF, TALL + 2., 2., shape);
    });
    let floor = 27. - deep * 25.4;
    if phase == "now" {
        shell(s);
        walks(s, floor);
        let room = [Vec3::new(-30., 0., -28.), Vec3::new(28., 38., 14.)];
        s.m.light(Vec3::new(-2., 18., -6.), 30., room);
    } else {
        dig(s, floor);
    }
    s.pines(HALF - 3., 90, [4., 8.], |p| {
        let away = (p - Vec2::new(-1., -5.)).abs();
        let clear = if phase == "now" {
            [34., 28.]
        } else {
            [26., 20.]
        };
        (away.x > clear[0] || away.y > clear[1])
            .then(|| top_of(p, deep))
            .flatten()
    });
}

fn top_of(p: Vec2, deep: f32) -> Option<f32> {
    (3..78)
        .rev()
        .map(|k| 0.5 * k as f32)
        .find(|&y| hill(point(p, y), deep) < 0.)
}

/// Diggers' squares, ladders and the rope that brought the baskets up.
fn dig(s: &mut Site, floor: f32) {
    let c = Vec2::new(-2., -7.);
    s.block(CAVE_EARTH, [c.x, c.y, 24., 15.], floor - 2., floor + 0.75);
    if s.near() {
        for i in 0..=8 {
            let x = c.x + 3. * i as f32 - 12.;
            s.block(LIME, [x, c.y, 0.12, 15.], floor + 0.7, floor + 0.8);
        }
        for i in 0..=5 {
            let z = c.y + 3. * i as f32 - 7.5;
            s.block(LIME, [c.x, z, 24., 0.12], floor + 0.7, floor + 0.8);
        }
    }
    for i in 0..4 {
        let p = c + Vec2::new(6. * i as f32 - 9., 5. - 3. * (i % 2) as f32);
        let h = 1.1 + 0.5 * i as f32;
        s.block(CAVE_EARTH, [p.x, p.y, 3., 3.], floor, floor + h);
        s.ladder(
            Vec3::new(p.x, floor + 0.7, p.y - 7.),
            Vec3::new(p.x, floor + 8., p.y - 11.),
        );
    }
    // Two shears and a cable.
    let a = Vec3::new(-24., floor + 15., -7.);
    let b = Vec3::new(18., 25., 22.);
    for q in [a, b] {
        let lo = top_of(q.xz(), 1.).unwrap_or(LOW).min(q.y - 3.);
        for side in [-1., 1.] {
            s.rod(PLANK, Vec3::new(q.x, lo, q.z + 1.6 * side), q, 0.14);
        }
    }
    s.rod(SHADE, a, b, 0.05);
    for t in [0.3, 0.62] {
        let p = a.lerp(b, t);
        s.block(PLANK, [p.x, p.z, 0.8, 0.8], p.y - 1.4, p.y - 0.7);
    }
}

impl Site<'_> {
    fn ladder(&mut self, a: Vec3, b: Vec3) {
        for side in [-0.3, 0.3] {
            self.rod(PLANK, a + Vec3::X * side, b + Vec3::X * side, 0.06);
        }
        for i in 0..self.steps(12, 6, 0) {
            let p = a.lerp(b, (i as f32 + 0.5) / 12.);
            self.rod(PLANK, p - Vec3::X * 0.3, p + Vec3::X * 0.3, 0.04);
        }
    }
}

/// The height of the shelter over `p`: a slope like the hill that was dug away.
fn roof(u: f32, v: f32) -> Vec3 {
    // `u` along the hill, -1 to 1; `v` from the ridge, 0, down to the river side, 1.
    let x = 33. * u - 1.;
    let z = -31. + 51. * v;
    let bulge = (1. - u.powi(4)) * (0.35 + 0.65 * (PI * (0.18 + 0.72 * v)).sin());
    let line = 34. - 25. * v.powf(1.5);
    let foot = 7. * u.abs().powi(3) * (1. - 0.4 * v);
    Vec3::new(x, line + 6.5 * bulge - foot, z)
}

/// Petals in rows, each over the one below it like a scale, with room for the wind between.
fn shell(s: &mut Site) {
    let (rows, cols) = (s.steps(12, 9, 5), s.steps(16, 11, 7));
    for j in 0..rows {
        for i in 0..cols {
            let [u0, u1] = [i, i + 1].map(|k| 2. * k as f32 / cols as f32 - 1.);
            let v0 = j as f32 / rows as f32;
            let v1 = (v0 + 1.25 / rows as f32).min(1.04);
            let up = Vec3::Y * 0.55;
            let quad = [
                roof(u0, v0),
                roof(u1, v0),
                roof(u1, v1) + up,
                roof(u0, v1) + up,
            ];
            let c = if (i * 5 + j * 3) % 4 == 0 {
                LEAF
            } else {
                PETAL
            };
            for t in [[0, 1, 2], [0, 2, 3]] {
                let t = t.map(|k: usize| quad[k]);
                face(s.m.part(c), &t, Vec3::Y);
                face(s.m.part(DUSK), &t.map(|p| p - Vec3::Y * 0.12), Vec3::NEG_Y);
            }
            let mid = 0.25 * (quad[0] + quad[1] + quad[2] + quad[3]);
            let wide = (quad[2] - quad[0]).abs();
            s.m.collide(mid, Vec3::new(wide.x, 0.8, wide.z));
        }
    }
    for i in 0..=6 {
        // Ribs of steel from the ridge to the foot.
        let u = i as f32 / 3. - 1.;
        for j in 0..8 {
            let [a, b] = [j, j + 1].map(|k| roof(u, k as f32 / 8.) - Vec3::Y * 0.7);
            s.rod(METAL, a, b, 0.22);
        }
        let foot = roof(u, 1.);
        s.beam(METAL, Vec3::new(foot.x, 0., foot.z + 0.5), foot, 0.26);
    }
}

/// Walks for visitors, round the wall of the pit at three heights.
fn walks(s: &mut Site, floor: f32) {
    let c = Vec2::new(-2., -7.);
    for (k, y) in [floor + 1.4, floor + 8., floor + 15.]
        .into_iter()
        .enumerate()
    {
        let n = 16;
        for i in 0..n - 4 {
            let at = |i: usize| c + radial(i + 6, n) * Vec2::new(17. + k as f32, 11. + k as f32);
            let (a, b) = (at(i), at(i + 1));
            let lift = 0.32 * i as f32;
            let mid = 0.5 * (a + b);
            let way = (b - a).normalize();
            let half = 0.5 * a.distance(b) + 0.2;
            let ring = [
                mid - way * half - way.perp() * 0.9,
                mid + way * half - way.perp() * 0.9,
                mid + way * half + way.perp() * 0.9,
                mid - way * half + way.perp() * 0.9,
            ];
            s.polygon(PLANK, &ring, y + lift, y + lift + 0.18);
            let rail = |p: Vec2| {
                point(
                    p - way.perp() * 0.8 * way.perp().dot(mid - c).signum(),
                    y + lift + 1.2,
                )
            };
            s.rod(METAL, rail(a), rail(b), 0.05);
        }
    }
}
