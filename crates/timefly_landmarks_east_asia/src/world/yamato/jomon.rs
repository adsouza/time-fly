//! Sannai-Maruyama: a village of people who hunted, fished and planted chestnuts for seventeen
//! hundred years and never needed to move. `+x` is east and `+z` south.
use super::*;

const HALF: Vec2 = Vec2::new(78., 70.);
const THATCH: Colour = [158, 136, 94];
const TIMBER: Colour = [138, 108, 78];
const EARTH: Colour = [142, 120, 88];
const CLEARING: Colour = [134, 136, 84];
/// The six-post tower and the longhouse.
const TOWER: Vec2 = Vec2::new(-39.5, -55.);
const LONG: Vec2 = Vec2::new(-32., -20.);

pub(super) fn village(s: &mut Site) {
    let state = s.phase.unwrap_or("now");
    let ground = if state == "now" {
        [118, 134, 76]
    } else {
        CLEARING
    };
    s.block(ground, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    paths(s, state == "now");
    let seen: &[[f32; 3]] = &[
        [47.5, 40.5, 3.4],
        [18.5, 40.5, 3.7],
        [55., 51., 3.4],
        [29., 58., 3.],
        [15.5, 58., 3.5],
        [67., 41.5, 4.1],
    ];
    let more: &[[f32; 3]] = &[
        [-8., 46., 3.4],
        [-26., 52., 3.2],
        [-44., 42., 3.8],
        [-58., 50., 3.2],
        [-22., 34., 3.4],
        [40., 58., 3.],
        [-60., 26., 3.5],
        [6., 30., 3.3],
        [36., 28., 3.6],
        [-40., 60., 3.],
    ];
    for (i, &[x, z, r]) in seen.iter().enumerate() {
        pit_house(s, Vec2::new(x, z), r, i);
    }
    if state != "now" {
        for (i, &[x, z, r]) in more.iter().enumerate() {
            pit_house(s, Vec2::new(x, z), r, i + 7);
        }
        fires(s);
    }
    if state == "first" {
        // Before the big timbers: one longhouse, and that a smaller one.
        longhouse(s, 9., 3.6);
    } else {
        longhouse(s, 16., 5.);
        six_posts(s);
        for [x, z] in [[49., -2.5], [27., -4.5], [10., -6.]] {
            raised_store(s, Vec2::new(x, z));
        }
    }
    // The mound where broken pots, clay figures and jade were laid for a thousand years.
    let high = if state == "first" { 0.9 } else { 2.2 };
    let n = s.steps(20, 14, 8);
    let mound = [
        (15., LOW - 0.1),
        (11., LOW + 0.7 * high),
        (6., LOW + high),
        (0., LOW + 1.06 * high),
    ];
    s.post(EARTH, Vec2::new(26., -50.), &mound, n);
    for i in 0..s.steps(60, 24, 0) {
        let way = radial(i * 7, 60) * 13. * spread(i * 3 + 1).sqrt();
        let y = LOW + high * (1. - (way.length() / 14.).powi(2)) - 0.06;
        let pot = [(0.12, y), (0.2, y + 0.4), (0.17, y + 0.52), (0.2, y + 0.6)];
        s.post([176, 122, 84], Vec2::new(26., -50.) + way, &pot, 5);
    }
    chestnuts(s);
}

fn paths(s: &mut Site, today: bool) {
    let c = if today {
        [186, 176, 150]
    } else {
        [150, 130, 96]
    };
    for [x, z, l, w] in [
        [2., 16., 128., 3.4],
        [-39.5, -18., 3.4, 70.],
        [26., -14., 3.4, 60.],
        [40., 30., 3., 30.],
    ] {
        s.block(c, [x, z, l, w], 0., LOW + 0.05);
    }
}

/// A round house half in the ground, under grass or bark, with its door to the south.
fn pit_house(s: &mut Site, p: Vec2, r: f32, seed: usize) {
    let h = 0.95 * r;
    let c = [THATCH, [140, 118, 84], [116, 118, 72]][seed % 3];
    let n = s.steps(12, 8, 6);
    let dome = [
        (1.02 * r, LOW - 0.2),
        (r, LOW + 0.2 * h),
        (0.62 * r, LOW + 0.68 * h),
        (0.2 * r, LOW + 0.96 * h),
        (0., LOW + h),
    ];
    s.post(c, p, &dome, n);
    let z = p.y + 0.92 * r;
    s.with_finish(Finish::Timber, |s| {
        s.taper(c, [p.x, z, 1.9, 1.7], LOW + 1.35, LOW + 2.1, [0.2, 1.7]);
    });
    for v in [-0.75, 0.75] {
        s.block(TIMBER, [p.x + v, z, 0.16, 1.5], 0., LOW + 1.4);
    }
    s.block(SHADE, [p.x, z + 0.4, 1.3, 0.2], 0., LOW + 1.35);
    // A vent for the smoke.
    s.block(TIMBER, [p.x, p.y, 0.9, 0.5], LOW + 0.94 * h, LOW + h + 0.22);
}

/// A house `2 * half` long for everybody at once. Its ends are open, so go in.
fn longhouse(s: &mut Site, half: f32, wide: f32) {
    s.placed(LONG, 0.06, |s| {
        let h = 1.36 * wide;
        let n = s.steps(12, 8, 4);
        // Thatch that comes down to the ground; the ends are half round, with a doorway.
        let skin = |lift: f32| {
            move |u: f32, v: f32| {
                let x = (2. * u - 1.) * half;
                let end = ((x.abs() - half + 0.6 * wide) / (0.6 * wide)).max(0.);
                let w = wide * (1. - 0.38 * end * end);
                let t = 2. * v - 1.;
                let y = (h - 0.12 * h * end) * (1. - t.abs().powf(1.35));
                Vec3::new(x, LOW - 0.2 + y + lift, t * (w + lift))
            }
        };
        s.with_finish(Finish::Timber, |s| {
            s.shell(THATCH, n, s.steps(14, 10, 6), skin(0.));
            s.shell([176, 152, 106], n, s.steps(14, 10, 6), skin(0.24));
        });
        s.block(
            [128, 106, 78],
            [0., 0., 2. * half, 1.7 * wide],
            0.,
            LOW + 0.05,
        );
        for side in [-1., 1.] {
            for v in [-1., 1.] {
                // Mats either side of the doorway.
                let at = [side * (half - 0.2), v * 0.37 * wide, 0.2, 0.4 * wide];
                s.block([150, 126, 86], at, 0., LOW + 0.5 * h);
            }
            s.block(
                TIMBER,
                [side * (half - 0.2), 0., 0.3, 0.9 * wide],
                LOW + 0.44 * h,
                LOW + 0.52 * h,
            );
        }
        let bays = (half / 2.6).round() as usize;
        for i in 0..bays {
            let x = 2. * half * ((i as f32 + 0.5) / bays as f32 - 0.5) * 0.92;
            for v in [-1., 1.] {
                s.block(TIMBER, [x, v * 0.42 * wide, 0.4, 0.4], 0., LOW + 0.62 * h);
            }
            s.block(
                TIMBER,
                [x, 0., 0.3, 0.92 * wide],
                LOW + 0.58 * h,
                LOW + 0.63 * h,
            );
            if i % 2 == 1 {
                let hearth = [
                    (0.8, LOW),
                    (0.7, LOW + 0.22),
                    (0.4, LOW + 0.12),
                    (0., LOW + 0.12),
                ];
                s.post([90, 80, 72], Vec2::new(x, 0.), &hearth, 8);
            }
        }
        let mid = Vec3::new(0., LOW + 0.42 * h, 0.);
        let room = Vec3::new(half, 0.42 * h, 0.8 * wide);
        s.m.light(mid, half, [mid - room, mid + room]);
    });
}

/// Six chestnut trunks a metre thick, all of them 4.2 metres apart, holding up three floors and
/// no roof. Nobody knows what it was for.
fn six_posts(s: &mut Site) {
    let n = s.steps(14, 9, 6);
    for i in 0..3 {
        for v in [-2.1, 2.1] {
            let q = TOWER + Vec2::new(4.2 * (i as f32 - 1.), v);
            s.post(TIMBER, q, &[(0.52, 0.), (0.46, LOW + 14.7)], n);
        }
    }
    for y in [5.4, 9.9, 14.] {
        for v in [-2.1, 2.1] {
            s.block(
                TIMBER,
                [TOWER.x, TOWER.y + v * 1.28, 10.6, 0.5],
                LOW + y - 0.9,
                LOW + y - 0.35,
            );
        }
        // A floor with a hole in one corner to come up by.
        s.block(
            [164, 134, 96],
            [TOWER.x + 1., TOWER.y, 8.2, 5.4],
            LOW + y - 0.35,
            LOW + y,
        );
        s.block(
            [164, 134, 96],
            [TOWER.x - 4.1, TOWER.y + 1.1, 2., 3.2],
            LOW + y - 0.35,
            LOW + y,
        );
    }
    for k in 0..3 {
        let lo = LOW + [0., 5.4, 9.9][k];
        let hi = LOW + [5.4, 9.9, 14.][k] + 0.8;
        let foot = TOWER + Vec2::new(-4.4, -3.4);
        for u in [-0.35, 0.35] {
            s.rod(
                TIMBER,
                point(foot + Vec2::X * u, lo),
                point(foot + Vec2::new(u, 2.1), hi),
                0.08,
            );
        }
        for i in 0..s.steps(9, 5, 0) {
            let t = (i as f32 + 0.5) / s.steps(9, 5, 1) as f32;
            let at = point(foot, lo).lerp(point(foot + Vec2::Y * 2.1, hi), t);
            s.rod(TIMBER, at - Vec3::X * 0.35, at + Vec3::X * 0.35, 0.05);
        }
    }
}

/// A store on legs, out of the way of mice.
fn raised_store(s: &mut Site, p: Vec2) {
    let floor = LOW + 1.7;
    for i in 0..3 {
        for v in [-1.7, 1.7] {
            let q = p + Vec2::new(3.4 * (i as f32 - 1.), v);
            s.post(
                TIMBER,
                q,
                &[(0.26, 0.), (0.24, floor + 1.6)],
                s.steps(8, 6, 4),
            );
        }
    }
    s.block(TIMBER, [p.x, p.y, 8.4, 4.8], floor - 0.3, floor);
    s.block([150, 126, 86], [p.x, p.y, 7.6, 4.], floor, floor + 1.7);
    s.block(SHADE, [p.x + 3.82, p.y, 0.1, 0.9], floor, floor + 1.3);
    s.with_finish(Finish::Timber, |s| {
        s.taper(
            THATCH,
            [p.x, p.y, 10.4, 6.6],
            floor + 1.4,
            floor + 4.9,
            [9., 0.5],
        );
    });
    let (a, b) = (
        Vec3::new(p.x + 6., LOW, p.y),
        Vec3::new(p.x + 4.3, floor, p.y),
    );
    s.rod(TIMBER, a, b, 0.2);
}

/// Hearths outdoors, and racks with fish on them.
fn fires(s: &mut Site) {
    for [x, z] in [[-4., 24.], [30., 14.], [-52., 8.]] {
        for i in 0..7 {
            s.boulder(
                [128, 122, 112],
                Vec2::new(x, z) + radial(i, 7) * 0.9,
                LOW,
                0.24,
            );
        }
        s.post(
            [54, 48, 44],
            Vec2::new(x, z),
            &[(0.7, 0.3), (0.4, LOW + 0.14), (0., LOW + 0.2)],
            7,
        );
        let (a, b) = (
            Vec3::new(x + 3., LOW + 1.7, z - 2.),
            Vec3::new(x + 3., LOW + 1.7, z + 2.),
        );
        for p in [a, b] {
            s.rod(TIMBER, p, Vec3::new(p.x, 0.2, p.z), 0.07);
        }
        s.rod(TIMBER, a, b, 0.05);
        for i in 0..s.steps(9, 5, 0) {
            let q = a.lerp(b, (i as f32 + 0.5) / s.steps(9, 5, 1) as f32);
            s.block([188, 150, 120], [q.x, q.z, 0.05, 0.16], q.y - 0.5, q.y);
        }
    }
}

/// The chestnut wood round the village, which they planted.
fn chestnuts(s: &mut Site) {
    let trees: Vec<_> = (0..230)
        .filter_map(|i| {
            let p = 2. * (HALF - 5.) * (Vec2::new(spread(i * 13 + 7), spread(i * 31 + 3)) - 0.5);
            let edge = (p.abs() / HALF).max_element();
            let tower = p.distance(TOWER) > 13. && p.distance(Vec2::new(26., -50.)) > 20.;
            (edge > 0.82 && tower).then_some((p, 9. + 5. * spread(i * 7 + 2), i))
        })
        .collect();
    let shown = s.steps(trees.len(), 2 * trees.len() / 3, trees.len() / 3);
    let highest = trees.iter().map(|t| t.1).fold(0., f32::max);
    for (i, &(p, h, seed)) in trees.iter().enumerate() {
        if i >= shown && h < highest {
            continue;
        }
        let n = s.steps(8, 6, 5);
        s.post(TRUNK, p, &[(0.03 * h, 0.2), (0.02 * h, 0.5 * h)], 5);
        let r = 0.3 * h;
        let crown = [
            (0.5 * r, 0.28 * h),
            (r, 0.46 * h),
            (0.9 * r, 0.7 * h),
            (0.4 * r, 0.93 * h),
            (0., h),
        ];
        let c = [[96, 120, 58], [108, 128, 62], [86, 110, 56]][seed % 3];
        s.post(c, p, &crown, n);
    }
}
