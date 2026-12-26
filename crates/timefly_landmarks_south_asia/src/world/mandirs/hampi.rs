//! Two temples of the city of Vijayanagara at Hampi: Virupaksha, still in use, with its tall white
//! gate, and Vittala with its stone chariot. `+x` runs east down each temple's axis.
use super::*;

const VIRUPAKSHA: Plan = Plan {
    mid: Vec2::new(-90., 2.),
    yaw: 94.9,
};
/// The wall round Virupaksha on the survey.
const WALL: [[f32; 2]; 11] = [
    [3., 18.5],
    [3.8, 26.2],
    [-129., 37.5],
    [-133., 46.6],
    [-181.4, 50.7],
    [-186.4, -8.6],
    [-111.9, -14.9],
    [-110.4, -43.5],
    [-71.8, -46.8],
    [-60.8, -29.8],
    [1., -34.],
];

pub(super) fn virupaksha(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let p = VIRUPAKSHA;
    let c = GRANITE;
    shrine(s, p.at(-142., 19.3), phase);
    if phase == "early" {
        return;
    }
    let sacked = phase == "sacked";
    let mut line: Vec<_> = WALL.iter().map(|w| p.at(w[0], w[1])).collect();
    // The great gate stands in the gap.
    line.push(p.at(1.6, -5.6));
    for (i, w) in line.windows(2).enumerate() {
        s.strip(c, [w[0], w[1]], [0., 5.], 1.4);
        if s.near() && i != 3 {
            s.strip(c, [w[0], w[1]], [4.6, 5.4], 2.);
        }
    }
    let hi = if sacked {
        [34., 7., 12.]
    } else {
        [50., 17., 27.]
    };
    s.gate_tower([c, STUCCO], p.at(-7., 6.7), [18., 25.], [12., hi[0]], 9);
    s.gate_tower([c, STUCCO], p.at(-84., 13.), [7.6, 10.4], [6., hi[1]], 3);
    let north = p.at(-130.4, 40.4);
    s.placed(north, 0.5 * PI, |s| {
        s.gate_tower([c, STUCCO], Vec2::ZERO, [5.6, 7.], [7., hi[2]], 5);
    });
    // The hall for the king's crowning, its pillars carved as rearing beasts.
    let hall = p.at(-117., 17.);
    s.pillared(c, [hall.x, hall.y, 17., 18.], [1.3, 6.4], [6, 6]);
    s.block(STUCCO, [hall.x, hall.y, 17., 1.], 6.4, 7.6);
    let hundred = p.at(-74., -18.);
    s.pillared(c, [hundred.x, hundred.y, 33., 19.], [1.2, 5.6], [10, 7]);
    // Covered walks along the inner court.
    let north = p.at(-108., 31.);
    s.pillared(c, [north.x, north.y, 40., 5.], [0.9, 4.6], [10, 2]);
    let west = p.at(-178., 20.);
    s.pillared(c, [west.x, west.y, 5., 46.], [0.9, 4.6], [2, 11]);
    let lamp = p.at(-50., 9.5);
    for k in [0., 9.] {
        let q = [lamp.x + k, lamp.y, 0.7, 0.7];
        s.block(c, [q[0], q[1], 2.4, 2.4], 0., 1.);
        s.block(c, q, 1., 10.5);
    }
}

fn shrine(s: &mut Site, p: Vec2, phase: &str) {
    let c = GRANITE;
    if phase == "early" {
        s.block(c, [p.x, p.y, 20., 12.], 0., 1.2);
        s.block(c, [p.x - 5., p.y, 9., 9.], 1.2, 5.4);
        s.pillared(c, [p.x + 5., p.y, 9., 9.], [1.2, 4.8], [4, 4]);
        let base = Vec2::new(p.x - 5., p.y);
        s.storeyed_tower(c, base, [8., 8.], [5.4, 12.], 3);
        return;
    }
    s.block(c, [p.x, p.y, 27., 16.], 0., 1.3);
    s.block(c, [p.x, p.y, 25.6, 15.], 1.3, 6.);
    let base = Vec2::new(p.x - 6., p.y);
    let hi = if phase == "sacked" { 11. } else { 15. };
    s.storeyed_tower(STUCCO, base, [10., 10.], [6., hi], 3);
    s.block(STUCCO, [p.x, p.y, 26., 15.4], 6., 6.7);
}

const VITTALA: Plan = Plan {
    mid: Vec2::new(-14., -15.),
    yaw: 88.9,
};

pub(super) fn vittala(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let c = GRANITE;
    let p = VITTALA;
    let whole = phase == "great";
    for (x, z, l, w) in [
        (0., 47., 158., 1.6),
        (0., -47., 158., 1.6),
        (-78.6, 0., 1.6, 94.),
        (78.6, 29., 1.6, 36.),
        (78.6, -29., 1.6, 36.),
    ] {
        if whole {
            s.block(c, [x, z, l, w], 0., 5.);
        } else {
            s.broken(c, [x, z, l, w], 0., 3.4);
        }
    }
    let tops = if whole { 15. } else { 9. };
    s.gate_tower([c, BRICKWORK], p.at(60., -15.5), [9., 13.4], [6.6, tops], 3);
    for (e, n) in [(-34., 27.), (21., -58.)] {
        s.placed(p.at(e, n), 0.5 * PI, |s| {
            s.gate_tower([c, BRICKWORK], Vec2::ZERO, [7.4, 11.], [6.2, tops - 1.], 3);
        });
    }
    // The long temple: closed at the back, a great open hall in front.
    let back = p.at(-50., -16.);
    s.block(c, [back.x, back.y, 27., 19.4], 0., 1.4);
    s.block(c, [back.x, back.y, 25.4, 18.], 1.4, 5.8);
    if whole {
        let base = Vec2::new(back.x - 4., back.y);
        s.storeyed_tower(BRICKWORK, base, [8., 8.], [5.8, 14.], 3);
    }
    let front = p.at(-14., -15.);
    let music = [front.x, front.y, 27., 27.];
    if whole {
        s.pillared(c, music, [1.6, 7.], [7, 7]);
    } else {
        fallen_hall(s, c, music);
    }
    let side = p.at(-14., -15.);
    s.block(c, [side.x + 1., side.y, 43., 11.], 0., 1.6);
    for (e, n, l, w, nx, nz) in [
        (32.6, 8.8, 18., 18., 5, 5),
        (11.8, -44.2, 16., 16.8, 5, 5),
        (-56., -53.2, 28., 15., 10, 5),
        (-74.4, 16.4, 34., 14., 8, 4),
    ] {
        let q = p.at(e, n);
        s.pillared(c, [q.x, q.y, l, w], [1.4, 6.], [nx, nz]);
    }
    let q = p.at(-74.4 - 9., 16.4);
    s.block(c, [q.x, q.y, 12., 11.], 1.4, 5.4);
    chariot(s, p.at(24., -15.), whole);
}

const BRICKWORK: Colour = [178, 118, 88];

/// The hall of singing pillars with the roof over its middle gone.
fn fallen_hall(s: &mut Site, c: Colour, [x, z, l, w]: [f32; 4]) {
    s.block(c, [x, z, l, w], 0., 1.6);
    let deep = 7.4;
    for side in [-1., 1.] {
        let v = z + side * 0.5 * (w - deep);
        s.pillared(c, [x, v, l, deep], [1.6, 7.], [7, 3]);
    }
    let mid = w - 2. * deep;
    let at = [x + 0.5 * (l - 6.), z, 6., mid - 1.];
    s.pillared(c, at, [1.6, 7.], [2, 4]);
    for i in 0..3 {
        let p = Vec2::new(x - 9. + 4.6 * i as f32, z + 3. * (i % 2) as f32 - 1.6);
        s.stone_pillar(c, p, [1.6, 5.8], 0.8);
    }
}

/// The shrine shaped like a chariot, with stone wheels and two small elephants to pull it.
fn chariot(s: &mut Site, p: Vec2, whole: bool) {
    let c = GRANITE;
    s.block(c, [p.x, p.y, 8.4, 5.4], 0., 0.62);
    s.block(c, [p.x, p.y, 5.4, 3.], 0.9, 1.9);
    s.block(c, [p.x, p.y, 4.4, 2.8], 1.9, 4.4);
    s.block(SHADE, [p.x - 2.22, p.y, 0.1, 1.1], 1.9, 3.8);
    for x in [-2.5, -0.9, 0.9, 2.5] {
        for side in [-1., 1.] {
            s.stone_pillar(c, Vec2::new(p.x + x, p.y + side * 1.5), [1.9, 4.5], 0.4);
        }
    }
    s.taper(c, [p.x, p.y, 5.8, 4.2], 4.4, 5., [4.6, 3.]);
    if whole {
        s.storeyed_tower(BRICKWORK, p, [4., 2.8], [5., 9.], 2);
    }
    let n = s.steps(18, 12, 8);
    for x in [-1.75, 1.75] {
        for side in [-1., 1.] {
            let hub = Vec3::new(p.x + x, 1.5, p.y + side * 1.55);
            let out = Vec2::Y * side;
            let rim: Vec<_> = (0..n).map(|k| radial(k, n)).collect();
            for (r, deep) in [(0.88, 0.36), (0.6, 0.44), (0.24, 0.62)] {
                let line: Vec<_> = rim.iter().map(|p| *p * r).collect();
                s.relief(c, hub, out, &line, deep);
            }
        }
    }
    for side in [-1., 1.] {
        let q = Vec2::new(p.x - 3.2, p.y + side * 1.1);
        s.elephant(c, q, Vec2::NEG_X, 0.62, 1.3);
    }
    s.climb(
        c,
        Vec3::new(p.x - 4.8, 0.62, p.y),
        Vec3::new(p.x - 2.6, 1.9, p.y),
        0.8,
        0.62,
    );
}
