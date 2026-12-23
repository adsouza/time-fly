//! The deer park of Sarnath: the Dhamek stupa, Ashoka's pillar before the main shrine, his stupa
//! beside it and a row of monasteries. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(-24., 104.),
    yaw: 90.,
};
const DHAMEK: [f32; 2] = [52., 94.];
const SHRINE: [f32; 2] = [-90., 104.];
const ROUND: [f32; 2] = [-90., 66.];
const PILLAR: [f32; 2] = [-111., 104.];
const JAIN: [f32; 2] = [1., 69.];
const STONE: Colour = [198, 172, 134];

pub(super) fn park(s: &mut Site) {
    let phase = s.phase.unwrap_or("dug");
    pillar(s, matches!(phase, "ashoka" | "great"));
    first_stupa(s, phase);
    if phase == "ashoka" {
        s.forest([0., 0., 196., 116.], s.steps(60, 40, 18), [5., 10.], |p| {
            let clear = [ROUND, PILLAR]
                .iter()
                .all(|q| p.distance(PLAN.at(q[0], q[1])) > 13.);
            clear.then_some(0.)
        });
        return;
    }
    dhamek(s, phase);
    shrine(s, phase);
    monasteries(s, phase);
    if matches!(phase, "burnt" | "stripped") {
        s.forest([0., 0., 196., 116.], s.steps(46, 30, 14), [4., 9.], |p| {
            let clear = [(DHAMEK, 19.), (SHRINE, 20.), (ROUND, 13.), (JAIN, 16.)]
                .iter()
                .all(|(q, r)| p.distance(PLAN.at(q[0], q[1])) > *r);
            clear.then_some(0.)
        });
    }
    if matches!(phase, "stripped" | "dug") {
        jain_temple(s);
    }
}

/// Ashoka's pillar with its four lions, or the stump and the pieces beside it.
fn pillar(s: &mut Site, whole: bool) {
    let p = PLAN.at(PILLAR[0], PILLAR[1]);
    let n = s.steps(16, 9, 5);
    if !whole {
        s.post(STONE, p, &[(0.36, 0.), (0.35, 2.)], n);
        for i in 0..3 {
            let q = p + Vec2::new(1.6 + 0.2 * i as f32, 2.6 * (i as f32 - 1.));
            s.block(STONE, [q.x, q.y, 0.7, 2.], 0., 0.65);
        }
        return;
    }
    s.post(STONE, p, &[(0.36, 0.), (0.28, 13.)], n);
    s.post(STONE, p, &[(0.3, 13.), (0.62, 13.6), (0.6, 14.)], n);
    s.post(STONE, p, &[(0.55, 14.), (0.55, 14.4)], n);
    for i in 0..4 {
        let way = radial(i, 4);
        let q = p + way * 0.34;
        s.taper(STONE, [q.x, q.y, 0.5, 0.5], 14.4, 15.3, [0.34, 0.34]);
        let q = p + way * 0.42;
        s.block(STONE, [q.x, q.y, 0.4, 0.4], 15.1, 15.6);
    }
    // The great wheel stood over the lions.
    let ends = [-0.08, 0.08].map(|x| Vec3::new(p.x + x, 16.2, p.y));
    s.beam(STONE, ends[0], ends[1], 0.7);
}

fn first_stupa(s: &mut Site, phase: &str) {
    let p = PLAN.at(ROUND[0], ROUND[1]);
    let n = s.steps(32, 20, 10);
    let (c, line) = match phase {
        "ashoka" => (
            LIME,
            vec![(6.8, 0.), (6.6, 1.4), (6., 4.6), (3.6, 7.4), (0., 8.4)],
        ),
        "great" => (
            LIME,
            vec![
                (12., 0.),
                (11.8, 3.),
                (10.4, 3.),
                (9.8, 8.4),
                (6.4, 13.),
                (0., 15.),
            ],
        ),
        "burnt" => (
            OLD_BRICK,
            vec![(12., 0.), (10.4, 5.), (6.4, 9.4), (0., 11.)],
        ),
        // A landlord's men carried its bricks away in 1794.
        _ => {
            s.arc(OLD_BRICK, p, [9.4, 1.6], [0., TAU], n, [0., 1.3]);
            s.arc(OLD_BRICK, p, [5.4, 1.4], [0., TAU], n, [0., 0.8]);
            return;
        }
    };
    s.post(c, p, &line, n);
    let top = line[line.len() - 1].1;
    if phase != "burnt" {
        s.block(STONE, [p.x, p.y, 1.6, 1.6], top - 0.4, top + 0.9);
        s.parasols(p, top + 0.9, 1.4, 3);
    }
}

/// A drum of carved stone with eight great niches, and a taller one of brick on it.
fn dhamek(s: &mut Site, phase: &str) {
    let p = PLAN.at(DHAMEK[0], DHAMEK[1]);
    let n = s.steps(48, 28, 14);
    let whole = phase == "great";
    s.post(STONE, p, &[(14.4, 0.), (14.2, 11.2)], n);
    if whole {
        let line = [
            (13.8, 11.2),
            (13.6, 26.),
            (12.6, 31.),
            (9., 35.6),
            (3., 37.6),
            (0., 37.8),
        ];
        s.post(LIME, p, &line, n);
        s.block(STONE, [p.x, p.y, 2.6, 2.6], 37.4, 39.);
        s.parasols(p, 39., 1.8, 3);
    } else {
        let line = [
            (12.4, 11.2),
            (12.1, 20.),
            (11.4, 27.),
            (9.6, 31.4),
            (5.6, 33.4),
            (0., 33.6),
        ];
        s.post(OLD_BRICK, p, &line, n);
        if phase != "dug" {
            s.post(TURF, p, &[(8.6, 32.), (5., 33.9), (0., 34.6)], n);
        }
    }
    for k in 0..8 {
        let way = Vec2::from_angle(0.25 * PI * (k as f32 + 0.5));
        s.placed(p + way * 14.2, way.to_angle(), |s| {
            // Each face stands a little out, and holds a niche for an image.
            for side in [-1., 1.] {
                s.block(STONE, [0.1, side * 2.4, 1.2, 1.8], 0., 9.6);
            }
            s.block(STONE, [0.1, 0., 1.2, 3.], 0., 4.4);
            s.block(STONE, [0.1, 0., 1.2, 6.6], 7.6, 9.6);
            s.block(SHADE, [-0.1, 0., 0.7, 3.], 4.4, 7.6);
            if whole && s.near() {
                s.seated(GOLD, Vec2::new(0.42, 0.), Vec2::X, 4.4, 2.6);
            }
        });
    }
    if s.near() {
        // The band of carved flowers.
        for (y, proud) in [(3., 14.62), (3.9, 14.56), (10.4, 14.5)] {
            s.post(SAND, p, &[(proud, y), (proud - 0.03, y + 0.3)], n);
        }
    }
}

/// The main shrine, some eighteen metres square, and the courtyard east of it.
fn shrine(s: &mut Site, phase: &str) {
    let [x, z] = PLAN.at(SHRINE[0], SHRINE[1]).into();
    if phase != "great" {
        let c = OLD_BRICK;
        for (i, at) in [
            [x - 7.4, z, 3.4, 18.4],
            [x + 7.4, z + 5.8, 3.4, 6.8],
            [x + 7.4, z - 5.8, 3.4, 6.8],
            [x, z + 7.4, 11.4, 3.4],
            [x, z - 7.4, 11.4, 3.4],
        ]
        .into_iter()
        .enumerate()
        {
            let hi = if phase == "burnt" { 7. } else { 4.6 };
            s.broken(c, at, 0., hi - 0.5 * (i % 3) as f32);
        }
        return;
    }
    s.block(BRICK, [x, z, 27., 27.], 0., 1.4);
    let doors = [[0., 0.], [3., 4.4], [0., 0.], [0., 0.]];
    s.room(LIME, [x, z, 18.4, 18.4], 3.4, [1.4, 11.], doors);
    s.seated(GOLD, Vec2::new(x - 2.6, z), Vec2::X, 1.4, 4.2);
    let n = s.steps(8, 5, 3);
    for i in 0..n {
        let [a, b] = [i, i + 1].map(|k| k as f32 / n as f32);
        let [wide, next] = [a, b].map(|t| 18.4 - 11.4 * t);
        let [lo, hi] = [a, b].map(|t| 11. + 28. * t);
        s.taper(LIME, [x, z, wide, wide], lo, hi, [next + 0.4, next + 0.4]);
        s.block(LIME, [x, z, wide + 0.6, wide + 0.6], lo, lo + 0.6);
        if s.near() {
            for k in 0..4 {
                let out = radial(k, 4);
                let at = point(Vec2::new(x, z) + out * (0.5 * wide - 0.1), lo + 0.9);
                s.lights(SHADE, at, out, [3., 0.26 * wide], [0.12 * wide, 1.9]);
            }
        }
    }
    let p = Vec2::new(x, z);
    let line = [(3., 39.), (4., 40.), (3.8, 41.6), (1.4, 43.), (0., 46.)];
    s.post(GOLD, p, &line, s.steps(16, 10, 6));
    s.climb(
        BRICK,
        Vec3::new(x + 17., 0., z),
        Vec3::new(x + 13.4, 1.4, z),
        6.,
        0.,
    );
}

fn monasteries(s: &mut Site, phase: &str) {
    for i in 0..4 {
        let at = PLAN.at(-86. + 40. * i as f32, 146.);
        if phase == "great" {
            s.placed(at, PI, |s| {
                s.yard_house(BRICK, [0., 0., 34., 26.], 6., [0., 7.4]);
            });
        } else {
            let at = [at.x, at.y, 34., 26.];
            s.rooms_left(OLD_BRICK, at, [5, 3], 1.1, [0., 1.5]);
        }
    }
    for i in 0..s.steps(18, 18, 8) {
        let p = PLAN.at(
            -66. + 7.6 * (i % 9) as f32,
            96. + 9. * (i / 9) as f32 + 4. * spread(i),
        );
        let r = 1.1 + spread(i * 3);
        let c = if phase == "great" { LIME } else { OLD_BRICK };
        s.block(c, [p.x, p.y, 2.6 * r, 2.6 * r], 0., 0.9);
        if phase == "great" {
            s.cupola(c, p, 0.9, 1.1 * r, 1.7 * r);
        }
    }
}

/// The Jain temple of 1824 between the ruins.
fn jain_temple(s: &mut Site) {
    let [x, z] = PLAN.at(JAIN[0], JAIN[1]).into();
    s.block(PEACH, [x, z, 22., 18.], 0., 5.4);
    s.block(LIME, [x, z, 22.8, 18.8], 5.4, 6.);
    s.taper(LIME, [x, z, 8., 8.], 6., 15., [3., 3.]);
    s.cupola(LIME, Vec2::new(x, z), 15., 1.7, 2.);
    s.post(GOLD, Vec2::new(x, z), &[(0.3, 17.), (0., 19.)], 6);
    if s.near() {
        let at = Vec3::new(x, 0.8, z + 9.02);
        s.lights(SHADE, at, Vec2::Y, [5., 4.], [1.6, 3.2]);
    }
}

const PEACH: Colour = [222, 190, 150];
