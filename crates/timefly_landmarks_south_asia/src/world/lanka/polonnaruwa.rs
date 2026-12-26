//! The terrace of the Tooth Relic at Polonnaruwa: the round relic house, the image houses beside
//! it and the seven-storeyed tower. `+x` runs east.
use super::*;
use crate::parts::lathe_sides;

const PLAN: Plan = Plan {
    mid: Vec2::new(-4., -11.),
    yaw: 90.,
};
const FLOOR: f32 = 1.2;
const WALL: Colour = [170, 112, 84];
const STONE: Colour = [156, 146, 132];
/// The round relic house's middle, on the survey.
const ROUND: [f32; 2] = [9., -34.];

pub(super) fn quadrangle(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let lost = phase == "lost";
    s.block(
        if lost { TURF } else { SAND },
        [0., 0., 124., 112.],
        0.,
        FLOOR,
    );
    let new = phase == "new";
    let c = if new { LIME } else { WALL };
    relic_house(s, PLAN.at(ROUND[0], ROUND[1]), phase);
    thuparama(s, c, new);
    // Hatadage and Atadage, where the tooth of the Buddha was kept.
    let h = if new { 7. } else { 4.6 };
    let at = PLAN.span([5., 16.], [20., 32.]);
    s.room(
        c,
        at,
        1.1,
        [FLOOR, FLOOR + h],
        [[0., 0.], [0., 0.], [0., 0.], [2., 3.4]],
    );
    let porch = PLAN.span([8., 15.], [12., 20.6]);
    s.room(
        c,
        porch,
        0.9,
        [FLOOR, FLOOR + 0.7 * h],
        [[0., 0.], [0., 0.], [2., 3.], [2., 3.]],
    );
    for (x, tall) in [(8., 2.4), (10.5, 2.9), (13., 2.4)] {
        let p = PLAN.at(x, 29.);
        s.standing(STONE, p, Vec2::Y, FLOOR, tall);
    }
    if new {
        s.hip_roof(TILE, [at[0], at[1], 13., 14.], FLOOR + h - 0.1, 5.);
        s.hip_roof(
            TILE,
            [porch[0], porch[1] + 0.6, 9., 9.],
            FLOOR + 0.7 * h - 0.1,
            3.2,
        );
    }
    let hall = PLAN.span([-19., -6.], [11., 33.]);
    s.block(STONE, hall, FLOOR, FLOOR + 0.6);
    for i in 0..6 {
        for k in 0..9 {
            let p = PLAN.at(-17.5 + 2. * i as f32, 13. + 2.2 * k as f32);
            let tall = if new {
                3.4
            } else {
                1.4 + 2. * spread(i * 9 + k)
            };
            s.block(STONE, [p.x, p.y, 0.4, 0.4], FLOOR + 0.6, FLOOR + 0.6 + tall);
        }
    }
    s.standing(STONE, PLAN.at(-12.5, 31.), Vec2::Y, FLOOR + 0.6, 2.9);
    if new {
        s.block(
            TIMBER,
            [hall[0], hall[1], 13., 21.],
            FLOOR + 4.,
            FLOOR + 6.4,
        );
        s.hip_roof(TILE, [hall[0], hall[1], 15., 23.6], FLOOR + 6.3, 4.6);
    }
    seven_storeys(s, c, new);
    lotus_hall(s, new);
    // The Stone Book, 8 m long, and three small shrines.
    s.block(
        STONE,
        PLAN.span([26.8, 28.2], [15., 22.9]),
        FLOOR,
        FLOOR + 0.7,
    );
    for (e, n, l, w) in [
        (31., 34.5, 10., 8.),
        (-12., -11., 10., 10.),
        (-32., -30., 8., 8.),
    ] {
        let p = PLAN.at(e, n);
        let tall = if new { 3.8 } else { 1.2 };
        s.block(STONE, [p.x, p.y, l + 1., w + 1.], FLOOR, FLOOR + 0.5);
        s.room(
            c,
            [p.x, p.y, l, w],
            0.7,
            [FLOOR, FLOOR + tall],
            [[1.6, 1.2]; 4],
        );
        if new {
            s.hip_roof(TILE, [p.x, p.y, l + 1.6, w + 1.6], FLOOR + 3.7, 3.);
        }
    }
    if lost {
        s.forest([0., 0., 120., 108.], s.steps(110, 70, 30), [8., 15.], |p| {
            let q = PLAN.at(-37., -56.);
            let keep = (p - q).abs().cmpgt(Vec2::new(16., 9.)).any();
            let r = p.distance(PLAN.at(ROUND[0], ROUND[1]));
            keep.then_some(if r < 16. { 4. } else { FLOOR - 0.3 })
        });
    } else {
        for (i, (e, n)) in [
            (48., -50.),
            (-55., 30.),
            (40., -5.),
            (-56., -30.),
            (45., 10.),
        ]
        .into_iter()
        .enumerate()
        {
            s.tree(PLAN.at(e, n), FLOOR, 7. + 3. * spread(i));
        }
    }
}

/// Two round platforms, a ring of brick wall with four doors, a small stupa and a Buddha before
/// each door, all under a roof of timber that has gone.
fn relic_house(s: &mut Site, p: Vec2, phase: &str) {
    let n = s.steps(40, 24, 14);
    if phase == "lost" {
        let line = [
            (19., FLOOR),
            (15., FLOOR + 1.6),
            (9., FLOOR + 3.6),
            (0., FLOOR + 4.4),
        ];
        s.post(TURF, p, &line, s.steps(24, 14, 9));
        for i in 0..s.steps(24, 16, 9) {
            // The heads of its pillars stick out of the earth.
            let q = p + radial(i, 24) * 14.4;
            let h = FLOOR + 2.4 + 0.9 * spread(i);
            s.block(STONE, [q.x, q.y, 0.4, 0.4], FLOOR, h);
        }
        return;
    }
    let new = phase == "new";
    let low = FLOOR + 1.3;
    let high = low + 1.6;
    s.post(STONE, p, &[(18.5, FLOOR), (18.5, low), (0., low)], n);
    s.post(STONE, p, &[(12.2, low), (12.2, high), (0., high)], n);
    // One stair up to the lower ring from the north, four on to the upper.
    let foot = p - Vec2::Y * 21.;
    s.climb(
        STONE,
        point(foot, FLOOR),
        point(p - Vec2::Y * 18.3, low),
        3.4,
        FLOOR,
    );
    let c = if new { LIME } else { WALL };
    let wall = if new { 5.2 } else { 3.4 };
    for k in 0..4 {
        let way = radial(k, 4);
        let head = p + way * 12.1;
        s.climb(
            STONE,
            point(head + way * 2.4, low),
            point(head, high),
            2.8,
            low,
        );
        for side in [-1., 1.] {
            let q = head + way * 2.4 + way.perp() * side * 2.;
            s.block(STONE, [q.x, q.y, 0.7, 0.7], low, low + 1.7);
        }
        let a = k as f32 * 0.25 * TAU;
        let gap = 0.13;
        let count = s.steps(8, 5, 3);
        s.arc(
            c,
            p,
            [10.6, 0.76],
            [a + gap, a + 0.25 * TAU - gap],
            count,
            [high, high + wall],
        );
        s.seated(STONE, p + way * 5.8, way, high + 0.86, 1.6);
        let q = p + way * 5.8;
        s.block(STONE, [q.x, q.y, 1.9, 1.9], high, high + 0.86);
    }
    let dome = [
        (4.4, high),
        (4.4, high + 0.7),
        (4.1, high + 0.7),
        (4.05, high + 2.4),
        (3.3, high + 3.8),
        (1.4, high + 4.6),
        (0., high + 4.7),
    ];
    let cut = if new { dome.len() } else { 5 };
    let mut line = dome[..cut].to_vec();
    if !new {
        line.push((0., high + 3.9));
    }
    s.post(c, p, &line, s.steps(24, 14, 8));
    // The outer pillars still stand, and the inner rows have gone.
    for i in 0..32 {
        let q = p + Vec2::from_angle(TAU * (i as f32 + 0.5) / 32.) * 13.2;
        let tall = if new { 4.6 } else { 2.4 - 0.8 * spread(i) };
        s.block(STONE, [q.x, q.y, 0.36, 0.36], low, low + tall);
    }
    if !new {
        return;
    }
    for (count, r) in [(16, 7.6), (20, 9.2)] {
        for i in 0..count {
            let q = p + Vec2::from_angle(TAU * (i as f32 + 0.5) / count as f32) * r;
            s.block(TIMBER, [q.x, q.y, 0.34, 0.34], high, high + 8.);
        }
    }
    let n = s.steps(28, 18, 10);
    for [r, inner, y, up] in [
        [15., 9.6, low + 4.5, low + 7.6],
        [10.4, 0.2, high + 7.6, high + 14.],
    ] {
        // Each roof is a cone with a hollow underside.
        let part = s.m.part(TILE);
        lathe_sides(part, p, &[(r, y), (inner, up)], n, 0.);
        let part = s.m.part(TIMBER);
        lathe_sides(part, p, &[(inner, up - 0.3), (r, y - 0.05)], n, 0.);
        for i in 0..n {
            let q = p + radial(i, n) * 0.5 * (r + inner);
            s.m.collide(point(q, 0.5 * (y + up)), Vec3::new(2., up - y, 2.));
        }
    }
    s.post(GOLD, p, &[(0.5, high + 13.8), (0.1, high + 15.6)], 6);
}

/// The one image house whose vault never fell: walls 2 m thick, dark inside.
fn thuparama(s: &mut Site, c: Colour, new: bool) {
    let at = PLAN.span([-49., -33.], [-63., -49.]);
    let [x, z, l, w] = at;
    let top = FLOOR + 8.4;
    s.block(STONE, [x + 4., z, l + 10., w + 1.6], FLOOR, FLOOR + 0.5);
    let door = [[0., 0.], [2., 3.6], [0., 0.], [0., 0.]];
    s.room(c, at, 2.2, [FLOOR, top], door);
    // The porch in front, to the east.
    let porch = PLAN.span([-33.2, -24.], [-61., -51.]);
    s.room(
        c,
        porch,
        1.4,
        [FLOOR, FLOOR + 6.2],
        [[2., 3.6], [2.2, 3.6], [0., 0.], [0., 0.]],
    );
    s.block(c, porch, FLOOR + 6.2, FLOOR + 7.);
    s.half_round(SOOT, [x, z, l - 4.4, w - 4.4], [FLOOR + 4., 4.], 0.4, false);
    s.block(c, [x, z, l + 0.8, w + 0.8], top + 0.3, top + 1.4);
    // A square tower over the shrine.
    let n = if new { 3 } else { 2 };
    for i in 0..n {
        let wide = 8. - 1.7 * i as f32;
        let y = top + 1.4 + 2.2 * i as f32;
        s.block(c, [x - 1., z, wide, wide], y, y + 2.);
        s.block(c, [x - 1., z, wide + 0.6, wide + 0.6], y + 1.9, y + 2.2);
    }
    if new {
        s.cupola(c, Vec2::new(x - 1., z), top + 8., 1.9, 2.2);
    }
    if s.near() {
        for side in [-1., 1.] {
            for i in 0..4 {
                let q = Vec3::new(x - 6. + 4. * i as f32, FLOOR + 1.6, z + side * 0.5 * w);
                let line = arch(1.3, 3.2, false, 3);
                s.relief(SHADE, q, Vec2::Y * side, &line, 0.1);
            }
        }
    }
    s.seated(BRICK, Vec2::new(x - 3.6, z), Vec2::X, FLOOR + 1., 2.8);
    for side in [-1., 1.] {
        let p = Vec2::new(x + 1., z + side * 3.6);
        s.standing(STONE, p, Vec2::Y * -side, FLOOR + 0.5, 2.3);
    }
}

/// Plaster black with the smoke of lamps.
const SOOT: Colour = [104, 82, 68];

/// Satmahal Prasada: a stepped tower like none other on the island.
fn seven_storeys(s: &mut Site, c: Colour, new: bool) {
    let p = PLAN.at(45., 34.5);
    let n = if new { 7 } else { 6 };
    let mut lo = FLOOR;
    for i in 0..n {
        let wide = 9. - 1.15 * i as f32;
        let hi = lo + 2.7 - 0.13 * i as f32;
        s.block(c, [p.x, p.y, wide, wide], lo, hi);
        if s.near() {
            for way in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let at = point(p + way * 0.5 * wide, lo + 0.3);
                let line = arch(0.24 * wide, 1.7, false, 3);
                s.relief(SHADE, at, way, &line, 0.08);
            }
        }
        lo = hi;
    }
    if !new {
        s.block(c, [p.x + 0.4, p.y, 1.8, 1.6], lo, lo + 0.8);
    }
}

/// Nissanka Lata Mandapa: pillars carved as lotus stalks, bent three times.
fn lotus_hall(s: &mut Site, new: bool) {
    let p = PLAN.at(-29.5, -5.);
    s.block(STONE, [p.x, p.y, 10., 8.6], FLOOR, FLOOR + 0.9);
    for i in 0..4 {
        for side in [-1., 1.] {
            let q = p + Vec2::new(2.4 * i as f32 - 3.6, 2.1 * side);
            let y = FLOOR + 0.9;
            let bend = [(0., 0.), (0.22, 0.8), (-0.18, 1.6), (0.1, 2.5)];
            for w in bend.windows(2) {
                let [a, b] = [w[0], w[1]].map(|(x, up)| point(q + Vec2::X * x, y + up));
                s.rod(STONE, a, b, 0.15);
            }
            s.m.collide(point(q, y + 1.25), Vec3::new(0.6, 2.5, 0.4));
            s.block(STONE, [q.x + 0.1, q.y, 0.7, 0.7], y + 2.45, y + 2.75);
        }
    }
    let dome = [(1.1, 0.9), (1.1, 1.3), (0.9, 2.), (0., 2.4)].map(|(r, y)| (r, FLOOR + y));
    s.post(STONE, p, &dome, s.steps(12, 8, 5));
    if new {
        s.hip_roof(TILE, [p.x, p.y, 11., 9.6], FLOOR + 3.6, 3.);
    }
}
