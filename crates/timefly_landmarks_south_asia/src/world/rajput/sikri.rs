//! Akbar's palace at Fatehpur Sikri: the queens' court, the five-storey tower of the winds, the
//! hall with one pillar in its middle and the pool with an island. `+x` runs east.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(120., 120.),
    yaw: 90.,
};
const RED: Colour = SANDSTONE;
/// The blue tiles on the queens' roofs.
const BLUE: Colour = [74, 138, 160];

pub(super) fn palace(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let p = PLAN;
    queens(s);
    birbal(s, p.at(-17.5, 97.));
    miriam(s, p.at(90.5, 97.));
    winds(s, p.at(144., 123.));
    private_hall(s, p.at(160.5, 204.));
    treasury(s);
    sultana(s, p.at(181.5, 109.5));
    pool(s, p.at(159.5, 90.5), phase != "left");
    sleeping_house(s);
    public_court(s);
    for (e, n, l, w) in [
        (97., 163., 18., 48.),
        (178.5, 144., 9., 19.),
        (178.5, 168., 9., 18.),
        (192.5, 142.5, 9., 18.),
        (194., 167., 11., 18.),
        (236., 152., 46., 104.),
        (144., 28., 86., 22.),
    ] {
        let q = p.at(e, n);
        let c = if phase == "now" { LAWN } else { EARTH };
        s.block(c, [q.x, q.y, l, w], 0., 0.64);
    }
    if phase != "new" {
        let q = p.at(144., 28.);
        s.forest([q.x, q.y, 80., 18.], s.steps(9, 6, 4), [5., 8.], |_| {
            Some(0.64)
        });
    }
}

/// The house of the queens: high blank walls, one guarded gate, and rooms round a wide court.
fn queens(s: &mut Site) {
    let p = PLAN;
    let hi = 9.4;
    let at = p.span([3., 69.], [20., 91.]);
    let gate = [6., 6.4];
    s.room(RED, at, 1.6, [0., hi], [[0., 0.], gate, [0., 0.], [0., 0.]]);
    let yard = p.span([18., 58.], [34., 76.]);
    s.block(BUFF, yard, 0., 0.62);
    let [x, z] = [yard[0], yard[1]];
    let y = [0., 7.];
    let bays = s.steps(8, 8, 3);
    for (a, b) in [
        ((-31.4, -27.4), (31.4, -27.4)),
        ((31.4, 27.4), (-31.4, 27.4)),
        ((-25.7, 21.), (-25.7, -21.)),
        ((25.7, -21.), (25.7, -5.)),
        ((25.7, 5.), (25.7, 21.)),
    ] {
        let line = [a, b].map(|q| Vec2::new(x + q.0, z + q.1));
        let n = if line[0].distance(line[1]) < 20. {
            bays / 3
        } else {
            bays
        };
        // The court is on the right of the way.
        let deep = if a.0 == b.0 { 11.4 } else { 12.8 };
        s.cloister(RED, line, n.max(1), y, deep);
    }
    for side in [-1., 1.] {
        // Rooms on the roof with ridges of blue tile, and domes at the corners.
        let q = Vec2::new(x, z + side * 28.);
        s.block(RED, [q.x, q.y, 26., 8.], hi - 2.4, hi + 3.2);
        s.taper(BLUE, [q.x, q.y, 28., 10.], hi + 3.2, hi + 6.4, [27., 0.4]);
        for i in 0..5 {
            let u = 5. * (i as f32 - 2.);
            let face = Vec3::new(q.x + u, hi - 0.6, q.y - side * 4.02);
            s.niche(SHADE, face, Vec2::new(0., -side), [2., 3.]);
        }
        for end in [-1., 1.] {
            let q = Vec2::new(x + end * 27.6, z + side * 30.);
            let y = hi;
            s.block(RED, [q.x, q.y, 9., 9.], y - 2.4, y + 0.4);
            let dome = [(4., y), (3.9, y + 1.6), (2.4, y + 3.8), (0., y + 4.9)];
            s.post(MARBLE, q, &dome, s.steps(14, 8, 6));
        }
    }
    let door = p.at(71., 55.5);
    s.gateway(RED, door, [0., hi + 2.6], [16., 5.], &[[0., 5., 6.4]]);
    for side in [-1., 1.] {
        let q = Vec2::new(door.x + 1., door.y + side * 6.4);
        s.kiosk([RED, MARBLE], q, hi + 2.6, 2.2, 2.2);
    }
}

/// Two storeys of carved stone with two domes and two pointed porches.
fn birbal(s: &mut Site, q: Vec2) {
    s.block(RED, [q.x, q.y, 18., 25.], 0., 1.);
    let mid = [q.x, q.y, 11.4, 13.];
    s.block(RED, mid, 1., 6.);
    for side in [-1., 1.] {
        let porch = [q.x + side * 3., q.y + side * 9., 5.4, 5.];
        s.block(RED, porch, 1., 5.2);
        let eave = [porch[0], porch[1], 6.6, 6.2];
        s.taper(RED, eave, 5.2, 7.8, [0.4, 0.4]);
        let up = Vec2::new(q.x + side * 2.8, q.y - side * 3.2);
        s.block(RED, [up.x, up.y, 5.6, 6.], 6., 10.6);
        s.taper(RED, [up.x, up.y, 7., 7.4], 10.4, 10.9, [5.8, 6.2]);
        let dome = [(2.8, 10.9), (2.8, 11.8), (2., 13.4), (0., 14.6)];
        s.post(MARBLE, up, &dome, s.steps(16, 10, 6));
        for (way, off) in [
            (Vec2::X, 5.7),
            (Vec2::NEG_X, 5.7),
            (Vec2::Y, 6.5),
            (Vec2::NEG_Y, 6.5),
        ] {
            let at = q + way * (off + 0.02) + way.perp() * side * 3.;
            s.niche(BUFF, point(at, 1.4), way, [2.4, 3.8]);
            s.niche(SHADE, point(at + way * 0.08, 1.4), way, [1.4, 2.6]);
        }
    }
    s.taper(RED, [q.x, q.y, 13.6, 15.2], 5.8, 6.3, [11.6, 13.2]);
}

/// The Golden House, once painted all over.
fn miriam(s: &mut Site, q: Vec2) {
    s.block(RED, [q.x, q.y, 19., 22.], 0., 1.);
    s.block(RED, [q.x, q.y, 10., 13.], 1., 9.);
    porch(s, [q.x, q.y, 15.6, 18.6], [1., 5.2], [6, 7]);
    s.taper(RED, [q.x, q.y, 11.6, 14.6], 8.8, 9.3, [10.2, 13.2]);
    s.kiosk([RED, MARBLE], q, 9.3, 3., 2.4);
    let paint = [204, 150, 74];
    for side in [-1., 1.] {
        s.block(paint, [q.x, q.y + side * 6.52, 8., 0.1], 6., 8.2);
        s.block(paint, [q.x + side * 5.02, q.y, 0.1, 11.], 6., 8.2);
    }
}

/// A ring of posts under an eave, round the edge of `[x, z, l, w]`.
fn porch(s: &mut Site, [x, z, l, w]: [f32; 4], [lo, hi]: [f32; 2], [nx, nz]: [usize; 2]) {
    let (nx, nz) = if s.near() { (nx, nz) } else { (3, 3) };
    for i in 0..nx {
        for k in 0..nz {
            if i > 0 && k > 0 && i + 1 < nx && k + 1 < nz {
                continue;
            }
            let u = l * (i as f32 / (nx - 1) as f32 - 0.5);
            let v = w * (k as f32 / (nz - 1) as f32 - 0.5);
            s.block(RED, [x + u, z + v, 0.4, 0.4], lo, hi);
        }
    }
    s.taper(
        RED,
        [x, z, l + 2.4, w + 2.4],
        hi,
        hi + 0.5,
        [l + 0.4, w + 0.4],
    );
}

/// The tower of the winds: open floors one above another, on 84, 56, 20, 12 and 4 pillars.
fn winds(s: &mut Site, q: Vec2) {
    let floors = [[14, 6], [8, 7], [5, 4], [4, 3], [2, 2]];
    let sizes = [[25., 17.], [17., 14.], [10.6, 8.4], [7., 5.2], [2.8, 2.8]];
    let mut y = 0.7;
    s.block(RED, [q.x, q.y, 27., 22.], 0., y);
    for (i, ([nx, nz], [l, w])) in floors.into_iter().zip(sizes).enumerate() {
        let h = if i == 0 { 4.2 } else { 3.1 };
        // Each floor draws in toward one corner, as on the tower.
        let p = q + Vec2::new(0.5 * (25. - l), 0.5 * (17. - w)) * 0.55;
        let (nx, nz) = if s.near() {
            (nx, nz)
        } else {
            (nx.min(4), nz.min(3))
        };
        for a in 0..nx {
            for b in 0..nz {
                let u = l * (a as f32 / (nx - 1) as f32 - 0.5);
                let v = w * (b as f32 / (nz - 1) as f32 - 0.5);
                s.block(RED, [p.x + u, p.y + v, 0.42, 0.42], y, y + h);
            }
        }
        y += h;
        if i == 4 {
            s.taper(
                RED,
                [p.x, p.y, l + 1.8, w + 1.8],
                y,
                y + 0.4,
                [l + 0.4, w + 0.4],
            );
            s.cupola(RED, p, y + 0.4, 1.7, 1.9);
            break;
        }
        s.taper(
            RED,
            [p.x, p.y, l + 2.4, w + 2.4],
            y - 0.2,
            y + 0.4,
            [l + 0.7, w + 0.7],
        );
        y += 0.4;
        if s.near() {
            for side in [-1., 1.] {
                s.block(
                    RED,
                    [p.x, p.y + side * (0.5 * w + 0.2), l + 0.6, 0.14],
                    y,
                    y + 0.8,
                );
                s.block(
                    RED,
                    [p.x + side * (0.5 * l + 0.2), p.y, 0.14, w + 0.6],
                    y,
                    y + 0.8,
                );
            }
        }
    }
}

/// The hall of private audience: from outside two storeys, inside one tall room with a pillar in
/// the middle, where the emperor sat, and four stone bridges to it.
fn private_hall(s: &mut Site, q: Vec2) {
    let door = [2.6, 3.6];
    s.block(RED, [q.x, q.y, 18., 18.], 0., 0.7);
    s.room(RED, [q.x, q.y, 14., 14.], 1.2, [0.7, 10.4], [door; 4]);
    s.block(RED, [q.x, q.y, 14., 14.], 10.4, 11.);
    let ledge = 5.6;
    for side in [-1., 1.] {
        s.block(RED, [q.x + side * 5.4, q.y, 1.2, 11.8], ledge - 0.4, ledge);
        s.block(RED, [q.x, q.y + side * 5.4, 9.6, 1.2], ledge - 0.4, ledge);
        s.block(
            RED,
            [q.x + side * 7.6, q.y, 1.4, 16.6],
            ledge - 0.3,
            ledge + 0.1,
        );
        s.block(
            RED,
            [q.x, q.y + side * 7.6, 13.8, 1.4],
            ledge - 0.3,
            ledge + 0.1,
        );
    }
    let n = s.steps(16, 10, 6);
    let line = [
        (0.8, 0.7),
        (0.8, 1.5),
        (0.55, 1.7),
        (0.55, 3.2),
        (1.5, 4.6),
        (1.8, ledge - 0.2),
        (1.8, ledge),
    ];
    s.post(RED, q, &line, n);
    for i in 0..4 {
        let way = Vec2::from_angle(0.25 * PI + 0.5 * PI * i as f32);
        s.strip(
            RED,
            [q + way * 1.6, q + way * 7.2],
            [ledge - 0.35, ledge],
            0.9,
        );
        let up = radial(i, 4);
        for u in [-4., 4.] {
            let at = q + up * 7.02 + up.perp() * u;
            s.niche(SHADE, point(at, 6.6), up, [1.6, 2.6]);
            s.niche(BUFF, point(at, 1.2), up, [1.8, 3.2]);
        }
        let corner = q + way * 2_f32.sqrt() * 5.6;
        s.kiosk([RED, RED], corner, 11., 2.4, 2.4);
    }
    s.taper(RED, [q.x, q.y, 16., 16.], 10., 10.5, [14.2, 14.2]);
}

/// The three rooms called the treasury, and the little seat beside them.
fn treasury(s: &mut Site) {
    let q = PLAN.at(133.5, 203.);
    for (z, l) in [(-9.6, 16.), (0., 10.), (9.6, 16.)] {
        s.block(RED, [q.x - 0.5 * (16. - l), q.y + z, l, 8.6], 0., 6.4);
        s.taper(
            RED,
            [q.x - 0.5 * (16. - l), q.y + z, l + 1.6, 9.4],
            6.2,
            6.7,
            [l, 8.4],
        );
        let x = q.x - 0.5 * (16. - l) + 0.5 * l + 0.02;
        s.niche(SHADE, Vec3::new(x, 0.6, q.y + z), Vec2::X, [2., 3.6]);
    }
    let seat = PLAN.at(142., 184.);
    s.kiosk([RED, RED], seat, 0., 3., 3.);
}

/// One small room, every inch of it carved, with a porch all round.
fn sultana(s: &mut Site, q: Vec2) {
    s.block(RED, [q.x, q.y, 10., 10.], 0., 0.8);
    s.block(BUFF, [q.x, q.y, 4.6, 4.6], 0.8, 4.4);
    porch(s, [q.x, q.y, 7.8, 7.8], [0.8, 3.6], [4, 4]);
    s.taper(RED, [q.x, q.y, 8.4, 8.4], 4.1, 5.4, [3.4, 0.6]);
    for i in 0..4 {
        let way = radial(i, 4);
        s.niche(SHADE, point(q + way * 2.32, 0.9), way, [1.1, 2.4]);
    }
}

/// The pool with a seat in the middle and four narrow bridges to it.
fn pool(s: &mut Site, q: Vec2, wet: bool) {
    let half = 14.5;
    for side in [-1., 1.] {
        s.block(RED, [q.x, q.y + side * half, 2. * half + 3., 3.], 0., 1.3);
        s.block(RED, [q.x + side * half, q.y, 3., 2. * half - 3.], 0., 1.3);
    }
    let c = if wet { POOL } else { EARTH };
    s.block(c, [q.x, q.y, 2. * half - 3., 2. * half - 3.], 0., 0.7);
    s.block(RED, [q.x, q.y, 7.4, 7.4], 0., 1.3);
    s.block(BUFF, [q.x, q.y, 4., 4.], 1.3, 1.8);
    for i in 0..4 {
        let way = radial(i, 4);
        s.strip(
            RED,
            [q + way * 3.7, q + way * (half - 1.5)],
            [0.9, 1.3],
            0.9,
        );
        for u in [6., 9.5] {
            let at = q + way * u;
            s.block(RED, [at.x, at.y, 0.5, 0.5], 0., 0.9);
        }
    }
}

/// The emperor's bedroom on the roof of the long range south of the pool.
fn sleeping_house(s: &mut Site) {
    let p = PLAN;
    let q = p.at(150., 64.);
    let n = s.steps(12, 12, 4);
    let line = [Vec2::new(q.x - 28., q.y), Vec2::new(q.x + 28., q.y)];
    s.cloister(RED, [line[1], line[0]], n, [0., 4.6], 7.);
    s.block(RED, [q.x, q.y - 0.6, 7.4, 5.4], 4.6, 9.);
    porch(s, [q.x, q.y - 0.4, 10., 6.2], [4.6, 7.8], [5, 3]);
    let wall = [p.at(118., 58.), p.at(118., 112.)];
    s.cloister(RED, wall, n, [0., 4.4], 6.);
}

/// The court where anyone might bring a complaint, with the emperor's seat on its west side.
fn public_court(s: &mut Site) {
    let p = PLAN;
    let y = [0., 5.2];
    let bays = s.steps(10, 10, 4);
    for (a, b, n) in [
        ((267.5, 213.), (267.5, 93.), 2 * bays),
        ((205., 209.5), (264., 209.5), bays),
        ((264., 95.5), (205., 95.5), bays),
        ((204.5, 93.), (204.5, 138.), bays * 7 / 10),
        ((204.5, 167.), (204.5, 213.), bays * 7 / 10),
    ] {
        s.cloister(RED, [p.at(a.0, a.1), p.at(b.0, b.1)], n, y, 6.6);
    }
    let q = p.at(206.5, 152.5);
    s.block(RED, [q.x, q.y, 11., 22.], 0., 2.4);
    s.block(RED, [q.x - 1., q.y, 6., 9.], 2.4, 6.8);
    porch(s, [q.x, q.y, 10., 20.], [2.4, 6.4], [3, 6]);
    s.taper(RED, [q.x, q.y, 11., 21.], 6.9, 9., [1., 14.]);
}
