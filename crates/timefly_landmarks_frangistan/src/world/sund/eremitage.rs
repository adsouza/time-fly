//! The Eremitage, a palace for lunch: the king hunted deer in the Dyrehave and ate here without any servants,
//! because the table went down through the floor and came up with the food on it. `+z` is the south front.
use super::*;

const WALL: Colour = [214, 200, 168];
const CARVED: Colour = [236, 228, 206];
const ROOF: Colour = [74, 78, 86];
const TIMBER: Colour = [104, 62, 48];

pub(super) fn lodge(s: &mut Site) {
    if s.phase == Some("hubertus") {
        hubertus(s);
    } else {
        palace(s);
    }
    deer(s);
    for (i, p) in [
        (-34., -38.),
        (-42., 8.),
        (38., -34.),
        (44., 12.),
        (-36., 40.),
        (34., 42.),
    ]
    .into_iter()
    .enumerate()
    {
        tree(s, p.into(), 12. + (i * 2 % 5) as f32, i);
    }
}

/// The house before it, of timber, two floors high.
fn hubertus(s: &mut Site) {
    let c = [0., 0., 11., 17.];
    s.block(PLASTER, c, 0., 7.4);
    s.taper(TILES, [0., 0., 12.2, 18.2], 7.3, 12.6, [0.4, 8.]);
    glaze(s, Some(TIMBER), c, &[1.4, 4.9], [1., 1.7, 2.8]);
    for v in SIDES {
        let (half, long) = if v.x != 0. { (5.5, 17.) } else { (8.5, 11.) };
        let at = |t: f32, y: f32| point((half + 0.05) * v + t * v.perp(), y);
        for y in [0.6, 3.8, 7.1] {
            s.beam(TIMBER, at(-0.5 * long, y), at(0.5 * long, y), 0.3);
        }
        for i in 0..=(long / 2.8) as usize {
            let t = long * (i as f32 / ((long / 2.8) as usize) as f32 - 0.5);
            s.beam(TIMBER, at(t, 0.4), at(t, 7.2), 0.28);
        }
    }
    s.square_pane(DARK, Vec3::new(0., 0.6, 8.6), Vec2::Y, [1.8, 2.8]);
    s.block(TIMBER, [0., 0., 2.4, 2.4], 11.6, 14.4);
    s.taper(LEAD, [0., 0., 3., 3.], 14.3, 17., [0.1, 0.1]);
    folk(s, &[(1., 13.), (2.4, 13.6), (-3., 14.)], 0.62);
}

fn palace(s: &mut Site) {
    let new = s.phase == Some("now");
    // The terrace it stands on, with a wall and steps on two sides.
    s.block(SAND, [0., 0., 30., 38.], 0., 1.5);
    s.block(SAND, [0., 0., 30.6, 38.6], 1.3, 1.55);
    for side in [-1., 1.] {
        s.placed(
            Vec2::new(0., side * 21.),
            if side > 0. { 0. } else { PI },
            |s| {
                s.stairs([0., 0., 9., 4.], 0., 1.5);
            },
        );
        for x in bays(28., 6) {
            s.post(
                CARVED,
                Vec2::new(x, side * 18.8),
                &[(0.4, 1.5), (0.5, 2.1), (0.2, 2.6), (0., 2.8)],
                6,
            );
        }
    }
    let g = 1.5;
    let c = [0., 0., 13., 19.];
    s.block(tone(WALL, -14), c, 0., g + 2.);
    s.block(WALL, c, g, g + 11.4);
    s.block(CARVED, [0., 0., 13.8, 19.8], g + 10.8, g + 11.5);
    s.block(CARVED, [0., 0., 13.4, 19.4], g + 1.8, g + 2.1);
    // A steep roof with a flat top.
    s.taper(ROOF, [0., 0., 13.6, 19.6], g + 11.5, g + 16., [9.4, 15.2]);
    s.taper(ROOF, [0., 0., 9.6, 15.4], g + 15.9, g + 17.8, [2., 7.]);
    let y = [g + 2.7, g + 7.6];
    glaze(s, Some(CARVED), c, &y, [1.4, 3., 2.7]);
    for v in SIDES {
        // The middle of each side steps out, with a gable and stone people on it.
        let (half, wide) = if v.x != 0. { (6.5, 6.4) } else { (9.5, 5.4) };
        s.placed(half * v, facing(v), |s| {
            s.block(WALL, [0., 0.2, wide, 1.4], g, g + 11.5);
            let line = [
                (-0.5 * wide - 0.3, 0.),
                (0.5 * wide + 0.3, 0.),
                (0.36 * wide, 1.3),
                (0.2 * wide, 2.6),
                (0., 3.2),
                (-0.2 * wide, 2.6),
                (-0.36 * wide, 1.3),
            ]
            .map(Vec2::from);
            standing(s, CARVED, Vec3::new(0., g + 11.4, 0.4), Vec2::Y, &line, 0.5);
            s.light(
                DARK,
                Vec3::new(0., g + 0.1, 0.95),
                Vec2::Y,
                [2., 3.8],
                false,
            );
            s.light(
                PANE,
                Vec3::new(0., g + 6.6, 0.95),
                Vec2::Y,
                [2.2, 4.],
                false,
            );
            for x in [-1., 1.] {
                s.block(
                    CARVED,
                    [x * (0.5 * wide - 0.4), 0.95, 0.6, 0.3],
                    g + 1.,
                    g + 11.,
                );
                if s.full() {
                    s.figure(CARVED, Vec2::new(x * (0.5 * wide + 0.6), 0.2), g + 11.5, 2.);
                }
            }
            for x in bays(wide + 5., 2) {
                s.block(CARVED, [1.1 * x, -0.9, 1.5, 1.8], g + 11.8, g + 14.2);
                s.square_pane(
                    PANE,
                    Vec3::new(1.1 * x, g + 12.2, 0.04),
                    Vec2::Y,
                    [0.9, 1.5],
                );
            }
        });
    }
    for x in [-3., 3.] {
        s.block(BRICK, [x, 0., 1., 2.4], g + 15.5, g + 19.4);
    }
    s.post(
        GOLD,
        Vec2::ZERO,
        &[(0.5, g + 17.6), (0.6, g + 18.4), (0., g + 19.6)],
        8,
    );
    if new {
        folk(
            s,
            &[(0., 26.), (1.4, 27.), (-8., 24.), (-20., 12.), (20., -6.)],
            0.62,
        );
    } else {
        // The hunt comes home: a coach, dogs, and everybody hungry.
        folk(
            s,
            &[(-2., 25.), (0., 26.), (3., 25.4), (5., 27.), (6.4, 26.6)],
            0.62,
        );
        for i in 0..6 {
            let p = Vec2::new(-9. - 1.7 * i as f32, 26. + 1.3 * ((i * 3) % 4) as f32);
            beast(s, p, 0.3 * i as f32, [214, 200, 176], 0.45);
        }
    }
}

/// Something with four legs, `k` times as big as a red deer.
fn beast(s: &mut Site, p: Vec2, turn: f32, c: Colour, k: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        let g = 0.6;
        s.block(c, [0., 0., 1.6 * k, 0.55 * k], g + 0.8 * k, g + 1.4 * k);
        for x in [-0.65, 0.65] {
            for z in [-0.18, 0.18] {
                s.block(c, [x * k, z * k, 0.14 * k, 0.14 * k], g, g + 0.85 * k);
            }
        }
        let [a, b] = [[0.7, 1.3], [1.15, 1.95]].map(|[x, y]| Vec3::new(x * k, g + y * k, 0.));
        s.beam(c, a, b, 0.32 * k);
        s.beam(c, b, b + Vec3::new(0.5, -0.12, 0.) * k, 0.26 * k);
        if k > 0.9 {
            for side in [-1., 1.] {
                let m = b + Vec3::new(-0.15, 0.5, 0.35 * side) * k;
                s.beam([206, 190, 158], b, m, 0.07);
                s.beam(
                    [206, 190, 158],
                    m,
                    m + Vec3::new(0.2, 0.5, 0.2 * side) * k,
                    0.06,
                );
                s.beam([206, 190, 158], m, m + Vec3::new(0.45, 0.2, 0.) * k, 0.06);
            }
        }
    });
}

/// The deer, who live here and don't get asked to lunch.
fn deer(s: &mut Site) {
    for (i, (x, z)) in [
        (30., 20.),
        (33., 23.),
        (36., 19.),
        (31., 27.),
        (38., 25.),
        (-30., -20.),
        (-33., -24.),
    ]
    .into_iter()
    .enumerate()
    {
        let k = if i % 3 == 0 { 1.1 } else { 0.85 };
        beast(s, Vec2::new(x, z), 0.8 * i as f32, [146, 98, 66], k);
    }
}
