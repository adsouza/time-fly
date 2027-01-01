//! Where chiefs live. You can tell which one's the chief's because you can see it from everywhere.
use super::*;

const BRICK: Colour = [176, 92, 66];
const TILE: Colour = [156, 82, 58];
const BAMBOO: Colour = [186, 152, 102];

/// A great house: square, with bamboo walls and carved posts all round, and a hat that's more than half of it.
fn great_house(s: &mut Site, p: Vec2, y: f32, [w, wall, top]: [f32; 3], n: usize) {
    let (x, z) = (p.x, p.y);
    s.block([142, 112, 92], [x, z, w + 4.4, w + 4.4], y - 0.8, y + 0.7);
    s.block(BAMBOO, [x, z, w, w], y + 0.6, y + wall);
    if s.near() {
        for k in 0..5 {
            let v = y + 1.2 + (wall - 1.6) * k as f32 / 4.;
            s.block(tone(BAMBOO, -34), [x, z, w + 0.16, w + 0.16], v, v + 0.16);
        }
    }
    for i in 0..4 * n {
        let t = (i % n) as f32 / n as f32 * 2. - 1.;
        let h = 0.5 * w + 1.5;
        let q = match i / n {
            0 => Vec2::new(t, 1.),
            1 => Vec2::new(1., -t),
            2 => Vec2::new(-t, -1.),
            _ => Vec2::new(-1., t),
        } * h;
        s.block(
            [112, 72, 50],
            [x + q.x, z + q.y, 0.5, 0.5],
            y + 0.5,
            y + wall + 0.3,
        );
        if s.near() {
            // There's people on the posts, standing on other people, and everybody's holding something up.
            for k in 0..3 {
                let v = y + 1.1 + (wall - 1.) * k as f32 / 3.;
                let c = [[92, 56, 42], [206, 182, 142], [152, 66, 48]][(i + k) % 3];
                s.block(c, [x + q.x, z + q.y, 0.66, 0.66], v, v + 0.56);
            }
        }
    }
    let e = 0.5 * w + 2.6;
    s.post(
        THATCH,
        p,
        &[
            (1.34 * e, y + wall - 0.2),
            (1.26 * e, y + wall + 0.9),
            (0.84 * e, y + wall + 0.42 * (top - wall)),
            (0.42 * e, y + wall + 0.76 * (top - wall)),
            (0., y + top),
        ],
        s.steps(20, 16, 12),
    );
    s.patch(
        DARK,
        Vec3::new(x, y + 0.7, z + 0.5 * w + 0.12),
        Vec2::Y,
        [-0.9, 0.9],
        [0.5, 2.9],
    );
}

/// A red brick house with a red tile roof, one of a lot of them. The door's at `+z`, or `-z` if `back`.
fn brick_house(s: &mut Site, [x, z, l, w]: [f32; 4], y: f32, back: bool) {
    s.block(BRICK, [x, z, l, w], y - 0.8, y + 3.);
    s.ridged(TILE, [x, z, l + 1., w + 1.2], y + 2.9, 2.);
    let d = if back { -1. } else { 1. };
    for u in 0..(l / 4.) as usize {
        let u = x - 0.5 * l + 2. + 4. * u as f32;
        s.patch(
            DARK,
            Vec3::new(u, y, z + d * (0.5 * w + 0.04)),
            Vec2::new(0., d),
            [-0.45, 0.45],
            [0., 2.],
        );
    }
}

/// Bafut. That's the Achum, and it's where the old chiefs are. They're dead but you've still got to say good morning.
pub(super) fn bafut(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [102., 92.];
    let high = |p: Vec2| LOW + 1. + 7. * ease(-36., -78., p.y);
    ground(s, half, [60, 54], high, |p, _, _| {
        soil(
            p,
            0.3 + 0.7 * ease(-22., -36., p.y).max(ease(70., 84., p.length())),
        )
    });
    let y = LOW + 1.;
    great_house(s, Vec2::new(0., -12.), y + 0.4, [10., 4.6, 15.2], 4);
    for a in 0..2 {
        let d = 2. * a as f32 - 1.;
        for b in 0..3 {
            let z = -20. + 15. * b as f32;
            for (k, x) in [23., 41., 59.].into_iter().enumerate() {
                if k + b < 4 {
                    if now {
                        brick_house(s, [d * x, z, 14., 5.6], y, (b + k) % 2 == 1);
                    } else {
                        for u in [-4., 4.] {
                            bamboo_house(s, Vec2::new(d * x + u, z), y, (k + b) % 3);
                        }
                    }
                }
            }
        }
    }
    // Big stones, for sitting on when there's something to decide.
    for i in 0..9 {
        let p = Vec2::from_angle(PI * i as f32 / 8.) * Vec2::new(9., 6.) + Vec2::new(0., 22.);
        s.boulder([142, 132, 122], p, y - 0.3, 0.6 + 0.3 * odd(i));
    }
    for i in 0..30 {
        let p = Vec2::new(-16. + 32. * odd(i), 6. + 30. * odd(i + 50));
        folk(s, &[(p.x, p.y)], y);
    }
    lofty_trees(s, half, high, |p| p.y > -32.);
}

fn lofty_trees(
    s: &mut Site,
    half: [f32; 2],
    high: impl Fn(Vec2) -> f32,
    clear: impl Fn(Vec2) -> bool,
) {
    super::super::lofty::wood(s, half, 90, 13., high, clear);
}

/// A square bamboo house with a tall pointy hat, only not as tall as his.
fn bamboo_house(s: &mut Site, p: Vec2, y: f32, i: usize) {
    s.block(
        tone(BAMBOO, i as i32 * 8 - 8),
        [p.x, p.y, 4.6, 4.6],
        y - 0.6,
        y + 2.6,
    );
    s.post(
        tone(THATCH, i as i32 * 7 - 7),
        p,
        &[(3.9, y + 2.4), (2.5, y + 4.9), (0., y + 7.4)],
        s.steps(12, 10, 7),
    );
    s.patch(
        DARK,
        Vec3::new(p.x, y, p.y + 2.34),
        Vec2::Y,
        [-0.45, 0.45],
        [0.3, 1.9],
    );
}

/// Bandjoun. It's the same sort of house only it's enormous. It burnt down and they did it again.
pub(super) fn bandjoun(s: &mut Site) {
    let fire = s.phase == Some("fire");
    let now = s.phase == Some("now");
    let half = [96., 86.];
    ground(
        s,
        half,
        [56, 50],
        |_| LOW + 1.,
        |p, _, _| {
            soil(
                p,
                0.2 + 0.8 * ease(44., 62., (p / Vec2::new(1., 0.9)).length()),
            )
        },
    );
    let y = LOW + 1.;
    let at = Vec2::new(0., -18.);
    if fire {
        s.block([92, 78, 70], [at.x, at.y, 20.4, 20.4], y - 0.8, y + 0.7);
        for i in 0..20 {
            let t = (i % 5) as f32 * 3.8 - 7.6;
            let q = match i / 5 {
                0 => Vec2::new(t, 8.6),
                1 => Vec2::new(8.6, t),
                2 => Vec2::new(t, -8.6),
                _ => Vec2::new(-8.6, t),
            } + at;
            s.block(
                [54, 46, 42],
                [q.x, q.y, 0.5, 0.5],
                y + 0.5,
                y + 1.6 + 3.4 * odd(i),
            );
        }
        for i in 0..16 {
            let p = at + Vec2::from_angle(2.4 * i as f32) * (7.6 * odd(i).sqrt());
            s.boulder([66, 58, 54], p, y + 0.4, 0.7 + 0.5 * odd(i + 3));
        }
        // The one post that'd been holding up nothing in particular is still doing it.
        s.block([54, 46, 42], [at.x, at.y, 0.7, 0.7], y + 0.5, y + 9.);
    } else {
        great_house(s, at, y + 0.2, [15.6, 5.4, 17.], 6);
    }
    for (i, z) in [-16., 0., 16., 32.].into_iter().enumerate() {
        for d in [-1., 1.] {
            bamboo_house(s, Vec2::new(19. * d, z), y, i % 3);
            bamboo_house(s, Vec2::new(27. * d, z + 7.), y, (i + 1) % 3);
        }
    }
    for d in [-1., 1.] {
        s.walling(
            tone(BAMBOO, -18),
            [Vec2::new(34. * d, -36.), Vec2::new(34. * d, 48.)],
            0.3,
            [y - 0.4, y + 2.2],
        );
    }
    if now {
        // The museum. You've got to have a museum, or people just stand about.
        s.block([196, 176, 152], [46., 22., 14., 9.], y - 0.8, y + 4.);
        s.ridged(TILE, [46., 22., 15.4, 10.4], y + 3.9, 3.);
    }
    for i in 0..36 {
        let p = Vec2::new(-11. + 22. * odd(i), 0. + 38. * odd(i + 50));
        folk(s, &[(p.x, p.y)], y);
    }
    for i in 0..s.steps(28, 28, 14) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(80., 71.) * (0.86 + 0.14 * odd(i));
        if p.y < 48. {
            if i % 3 == 0 {
                palm(s, p, y, 9.);
            } else {
                bush(s, p, y, 8. + 4. * odd(i + 3), i);
            }
        }
    }
}

/// Goulfey's tower. It's for lizards. They're about as long as a grown-up, and they're in charge of looking after everyone.
pub(super) fn goulfey(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let half = [92., 82.];
    ground(
        s,
        half,
        [60, 54],
        |_| LOW + 0.8,
        |p, _, _| mix([222, 190, 142], [196, 158, 112], 0.5 + 0.8 * slow(p, 0.06)),
    );
    let y = LOW + 0.8;
    let c: Colour = [166, 146, 122];
    s.taper(c, [0., -6., 9.2, 9.2], y - 0.8, y + 12., [7.5, 6.5]);
    for (x, z, l, w) in [
        (0., -2.95, 7.5, 0.3),
        (0., -9.05, 7.5, 0.3),
        (3.6, -6., 0.3, 6.),
        (-3.6, -6., 0.3, 6.),
    ] {
        s.block(tone(c, 8), [x, z, l, w], y + 11.9, y + 12.7);
    }
    // The stairs are longer than the tower's tall, because lizards have got short legs.
    for k in 0..s.steps(22, 11, 6) {
        let n = s.steps(22, 11, 6) as f32;
        let t = (k as f32 + 0.5) / n;
        let x = -13.5 + 16. * t;
        s.block(
            tone(c, if k % 2 == 0 { 6 } else { -6 }),
            [x, -0.6, 16. / n, 1.9],
            y - 0.6,
            y + 0.4 + 11.2 * t,
        );
    }
    for (i, x) in [7., 9.6, 12.2].into_iter().enumerate() {
        s.taper(MUD, [x, 2., 1.5, 1.5], y - 0.4, y + 1., [1.1, 1.1]);
        lizard(s, Vec2::new(x, 2.), 0.3 * i as f32, y + 1., 0.5);
    }
    if phase != "lizards" {
        // There's a mosque too, and it's only ten steps away, and nobody minds.
        mudhouse(s, tone(MUD, 10), [20., -8., 13., 10.], y, 4.);
        s.taper(MUD, [25., -2.4, 2.6, 2.6], y - 0.6, y + 8., [1.6, 1.6]);
    }
    for (x, z, t) in [(-5., 7., 0.4), (-1., 9., 2.2), (4., 6.6, 3.4)] {
        lizard(s, Vec2::new(x, z), t, y, 1.);
    }
    folk(s, &[(1., 7.), (2., 8.), (-3., 10.4)], y);
    if phase == "now" {
        // It's ladies who put the new mud on, and it's mud from the river, and they do it with their hands.
        for x in [-2.6, 1.4] {
            for d in [-0.35, 0.35] {
                s.rod(
                    OAK,
                    Vec3::new(x + d, y - 0.2, 4.2),
                    Vec3::new(x + d, y + 8.6, -0.1),
                    0.07,
                );
            }
        }
        folk(s, &[(-2., 5.4), (2.4, 5.2), (3.4, 5.8), (-7., 4.)], y);
        s.boulder([126, 122, 116], Vec2::new(-5., 4.4), y - 0.3, 1.1);
    }
    for i in 0..24 {
        let a = TAU * i as f32 / 24.;
        let p = Vec2::from_angle(a) * Vec2::new(46., 40.) * (1. + 0.45 * odd(i));
        if p.y > 22. && p.x.abs() < 20. || p.distance(Vec2::new(20., -8.)) < 16. {
            continue;
        }
        if i % 4 == 0 {
            hut(s, p, y - 0.1, 2.5);
        } else {
            mudhouse(
                s,
                tone(MUD, (i % 4) as i32 * 7 - 12),
                [p.x, p.y, 7.4, 5.4],
                y,
                3.2,
            );
        }
    }
    for (x, z) in [(-22., 14.), (31., 15.)] {
        bush(s, Vec2::new(x, z), y, 8., 2);
    }
}

/// A monitor lizard, `k` of a big one. It tastes the air with its tongue, which is how it knows about you.
fn lizard(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.near() {
        return;
    }
    let c: Colour = [112, 104, 72];
    s.placed(p, turn, |s| {
        s.taper(
            c,
            [0., 0., 1.1 * k, 0.44 * k],
            lo,
            lo + 0.34 * k,
            [0.9 * k, 0.2 * k],
        );
        s.block(
            c,
            [0.74 * k, 0., 0.5 * k, 0.24 * k],
            lo + 0.12 * k,
            lo + 0.34 * k,
        );
        s.beam(
            c,
            Vec3::new(-0.5 * k, lo + 0.16 * k, 0.),
            Vec3::new(-1.7 * k, lo + 0.05 * k, 0.3 * k),
            0.08 * k,
        );
        for (x, z) in [(0.36, 0.34), (0.36, -0.34), (-0.36, 0.34), (-0.36, -0.34)] {
            s.block(
                tone(c, -14),
                [x * k, z * k, 0.14 * k, 0.34 * k],
                lo,
                lo + 0.12 * k,
            );
        }
    });
}

/// Rey Bouba. It's a wall, and there's a whole other town behind it, and you've got to take your shoes off.
pub(super) fn rey(s: &mut Site) {
    let now = s.phase == Some("now");
    let half = [118., 104.];
    ground(s, half, [60, 54], |_| LOW + 0.8, |p, _, _| soil(p, 0.15));
    let y = LOW + 0.8;
    let c: Colour = [186, 136, 98];
    let [a, b, d, e] = [(-76., -66.), (76., -66.), (76., 26.), (-76., 26.)].map(Vec2::from);
    let gate = [Vec2::new(-5., 26.), Vec2::new(5., 26.)];
    for [p, q] in [[a, b], [b, d], [a, e], [e, gate[0]], [gate[1], d]] {
        let n = (p.distance(q) / 8.) as usize;
        for k in 0..n {
            // It's fat at the bottom and thin at the top, which is the right way round for a wall.
            let m = p.lerp(q, (k as f32 + 0.5) / n as f32);
            let along = p.distance(q) / n as f32 + 0.02;
            let h = if now { 6.3 + 0.7 * odd(k + n) } else { 7. };
            let (base, top) = if (p.y - q.y).abs() < 1. {
                ([m.x, m.y, along, 1.7], [along, 0.6])
            } else {
                ([m.x, m.y, 1.7, along], [0.6, along])
            };
            s.taper(tone(c, (k % 3) as i32 * 4 - 4), base, y - 0.8, y + h, top);
        }
    }
    // You go through a round room, and that's so they can have a look at you.
    s.post(
        tone(c, 6),
        Vec2::new(0., 24.),
        &[(6.2, y - 0.8), (5.8, y + 5.)],
        16,
    );
    s.post(
        THATCH,
        Vec2::new(0., 24.),
        &[(7.6, y + 4.6), (4., y + 8.4), (0., y + 11.4)],
        16,
    );
    s.patch(
        DARK,
        Vec3::new(0., y, 30.24),
        Vec2::Y,
        [-1.3, 1.3],
        [0., 3.],
    );
    for i in 0..42 {
        let (u, v) = (i % 7, i / 7);
        let p = Vec2::new(
            -63. + 21. * u as f32 + 5. * odd(i),
            -58. + 14.4 * v as f32 + 4. * odd(i + 60),
        );
        if p.length() < 13. || p.distance(Vec2::new(0., 20.)) < 15. {
            continue;
        }
        if i % 5 == 4 && now {
            s.block([206, 172, 132], [p.x, p.y, 8., 5.], y - 0.5, y + 3.);
            s.ridged(TIN, [p.x, p.y, 8.8, 5.8], y + 2.9, 1.3);
        } else if i % 5 == 2 {
            s.block([112, 156, 76], [p.x, p.y, 9., 6.], y - 0.5, y + 0.58);
        } else {
            hut(s, p, y - 0.1, 2.9);
        }
    }
    let big = Vec2::new(0., -14.);
    s.post(c, big, &[(5., y - 0.8), (4.8, y + 4.)], 16);
    s.post(
        THATCH,
        big,
        &[(6.6, y + 3.6), (3.4, y + 7.6), (0., y + 11.)],
        16,
    );
    for i in 0..14 {
        let x = -26. + 4. * i as f32;
        if x.abs() < 7. {
            continue;
        }
        if i % 3 == 0 {
            horse(
                s,
                Vec2::new(x, 38.),
                if x < 0. { 0.2 } else { PI - 0.2 },
                y,
                i,
            );
        } else {
            folk(s, &[(x, 37. + odd(i))], y);
        }
    }
    for i in 0..18 {
        let p = Vec2::new(-98. + 196. * odd(i), 50. + 32. * odd(i + 30));
        if inside(p, half, 0.84) {
            hut(s, p, y - 0.1, 2.5);
        }
    }
    for i in 0..s.steps(16, 16, 8) {
        let p = Vec2::from_angle(2.4 * i as f32) * Vec2::new(98., 86.);
        if p.y < 0. || p.x.abs() > 60. {
            bush(s, p, y, 7. + 3. * odd(i), i);
        }
    }
}

/// A horse in a padded coat. It's for arrows, but it does look cosy.
fn horse(s: &mut Site, p: Vec2, turn: f32, lo: f32, i: usize) {
    let b = Beast {
        coat: [112, 76, 54],
        size: [2., 1.5, 0.6],
        horns: 0.,
    };
    beast(s, b, p, turn, lo);
    if s.near() {
        s.placed(p, turn, |s| {
            let c = [[186, 62, 52], [226, 182, 72], [62, 92, 146]][i % 3];
            s.block(c, [0., 0., 1.6, 0.8], lo + 0.5, lo + 1.56);
            s.figure(WHITE, Vec2::ZERO, lo + 1.5, 1.2);
        });
    }
}
