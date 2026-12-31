//! Carlsbad's front door. It was bats' first. `+x` is where the seats are.
use super::*;

const DESERT: Colour = [176, 164, 118];
const ROCK: Colour = [206, 192, 160];
const STONE: Colour = [186, 168, 136];

pub(super) fn entrance(s: &mut Site) {
    let phase = s.phase.unwrap_or("seats");
    s.polygon(DESERT, &shore([78., 62.], 5), 0., LOW);
    Hill {
        half: [44., 46.],
        high: 13.,
        gap: [17., 23.],
        grass: DESERT,
        rock: ROCK,
    }
    .build(s);
    for i in 0..s.steps(60, 32, 12) {
        let v = Vec2::from_angle(TAU * odd(i + 100));
        let p = (49. + 9. * odd(i + 200)) * v;
        if p.x > 20. {
            continue;
        }
        bush(s, p, i);
    }
    match phase {
        "stairs" => {
            bucket(s);
            stairs(s);
        }
        "seats" => {
            seats(s);
            path(s);
        }
        _ => {}
    }
    bats(s, Vec3::new(1., 7., 0.), Vec3::new(64., 44., 26.));
}

/// A yucca, a prickly pear or an ocotillo. All of them hurt, but they hurt differently.
fn bush(s: &mut Site, p: Vec2, i: usize) {
    match i % 3 {
        0 => {
            for k in 0..s.steps(9, 6, 3) {
                let v = Vec2::from_angle(0.7 * k as f32 + i as f32);
                s.rod(
                    [138, 152, 96],
                    point(p, 0.7),
                    point(p + 0.8 * v, 1.5 + 0.5 * odd(k + i)),
                    0.05,
                );
            }
        }
        1 => {
            for k in 0..3 {
                let q = p + Vec2::new(0.5 * k as f32 - 0.5, 0.3 * odd(k));
                s.boulder([112, 146, 92], q, 1. + 0.3 * odd(k + i), 0.42);
            }
        }
        _ => {
            for k in 0..s.steps(6, 4, 3) {
                let v = Vec2::from_angle(1.1 * k as f32 + i as f32);
                let top = point(p + 0.9 * v, 4.2 + odd(k + i));
                s.rod([128, 118, 84], point(p, 0.6), top, 0.05);
                s.boulder([206, 72, 52], Vec2::new(top.x, top.z), top.y, 0.14);
            }
        }
    }
}

/// Before the stairs you went down in the bucket, and the bucket had had bat droppings in it all week. It's
/// still there. Nobody's asked to go in it.
fn bucket(s: &mut Site) {
    let y = 13.2;
    for z in [-1.4, 1.4] {
        s.rod(
            OAK,
            Vec3::new(-20., y - 1., z),
            Vec3::new(-6., y + 5., 0.4 * z),
            0.2,
        );
        s.rod(
            OAK,
            Vec3::new(-20., y - 1., z),
            Vec3::new(-20., y + 3., z),
            0.18,
        );
    }
    s.rod(
        OAK,
        Vec3::new(-20., y + 3., 0.),
        Vec3::new(-6., y + 5., 0.),
        0.18,
    );
    s.block([146, 112, 78], [-24., 0., 7., 6.], y - 1.6, y + 1.6);
    s.gable([120, 110, 100], [-24., 0., 8., 7.], y + 1.5, 1.8);
    let at = Vec2::new(-6., 0.);
    s.rod(DARK, point(at, 8.2), point(at, y + 4.9), 0.05);
    s.post([128, 122, 116], at, &[(0.7, 6.7), (0.95, 8.1)], 10);
}

/// Wooden ones. There were two hundred and sixteen, and you'd to come back up them as well.
fn stairs(s: &mut Site) {
    let way = [
        Vec3::new(26., 5.4, 3.),
        Vec3::new(14., 5.6, 3.),
        Vec3::new(9., 3.4, -7.),
        Vec3::new(4., 1.4, 3.),
    ];
    for w in way.windows(2) {
        s.beam([158, 124, 88], w[0], w[1], 0.5);
        for q in [-0.5, 0.5] {
            let up = Vec3::new(0., 1.2, q);
            s.rod(OAK, w[0] + up, w[1] + up, 0.06);
        }
    }
    folk(s, &[(25., 3.), (23., 3.2), (20., 2.8), (17., 3.1)], 5.9);
}

/// The path that goes down by itself, back and forth, till you can't see your feet.
fn path(s: &mut Site) {
    let way = [
        Vec2::new(40., 3.),
        Vec2::new(16., 2.),
        Vec2::new(12., -12.),
        Vec2::new(8., 9.),
        Vec2::new(5., -7.),
    ];
    let y = [1.4, 5.4, 4.2, 2.8, 1.4];
    for (i, w) in way.windows(2).enumerate() {
        let [a, b] = [point(w[0], y[i]), point(w[1], y[i + 1])];
        s.beam([168, 156, 136], a, b, 0.7);
        s.rod([116, 112, 106], a + Vec3::Y * 1.5, b + Vec3::Y * 1.5, 0.05);
    }
    folk(s, &[(15., -1.), (14., -5.)], 5.6);
}

/// Stone seats, in a fan. Everybody has to turn their telephone off, and then nobody says anything at all,
/// and then the bats come out.
fn seats(s: &mut Site) {
    let at = Vec2::new(30., 0.);
    let n = s.steps(14, 10, 7);
    for row in 0..6 {
        let r = 13. + 2.6 * row as f32;
        let top = 1.3 + 0.75 * row as f32;
        let arc = |k: f32, i: usize| {
            let a = -0.85 + 1.7 * i as f32 / n as f32;
            at + k * Vec2::from_angle(a)
        };
        let mut ring: Vec<Vec2> = (0..=n).map(|i| arc(r, i)).collect();
        ring.extend((0..=n).rev().map(|i| arc(r + 2.7, i)));
        for i in 0..n {
            let q = [
                arc(r, i),
                arc(r, i + 1),
                arc(r + 2.7, i + 1),
                arc(r + 2.7, i),
            ];
            s.polygon(tone(STONE, 6 * (row % 2)), &q, 0.2, top);
        }
        let all: Vec<(f32, f32)> = (0..n)
            .filter(|i| odd(i * 7 + row as usize) > 0.3)
            .map(|i| {
                let p = 0.5 * (arc(r + 1.2, i) + arc(r + 1.2, i + 1));
                (p.x, p.y)
            })
            .collect();
        folk(s, &all, top);
    }
    s.block(STONE, [33., 0., 3., 3.], 0.2, 1.4);
    folk(s, &[(33., 0.)], 1.4);
}
