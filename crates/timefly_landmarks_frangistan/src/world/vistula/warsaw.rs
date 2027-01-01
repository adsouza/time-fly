//! The Royal Castle in Warsaw: five wings round a yard with five sides, blown up in 1944 and built again from
//! 1971 to 1984 out of drawings, photographs and saved pieces. `+x` is east, down to the river.
use super::super::moravia::standing;
use super::*;

const WALL: Colour = [204, 126, 92];
const TRIM: Colour = [232, 218, 188];
const LEAD: Colour = [92, 122, 108];
const RUBBLE: Colour = [168, 118, 92];
const TALL: f32 = 15.;
const DEEP: f32 = 14.;
/// The middle lines of the wings, corner to corner.
const RING: [[f32; 2]; 5] = [
    [-37., -25.],
    [-43., 55.],
    [29., 63.],
    [39., 0.],
    [27., -26.],
];

pub(super) fn castle(s: &mut Site) {
    s.block(FLAGS, [-3., 1., 110., 158.], 0., LOW);
    if s.phase == Some("rubble") {
        rubble(s);
        return;
    }
    let ring = RING.map(Vec2::from);
    s.with_finish(Finish::Plaster, |s| {
        for i in 0..5 {
            wing(s, [ring[i], ring[(i + 1) % 5]]);
        }
        // The old north end runs on toward the river's edge.
        wing(s, [ring[4], Vec2::new(8., -70.)]);
        if matches!(s.phase, Some("river" | "now")) {
            river_front(s, [ring[3], ring[2]]);
        }
        clock_tower(s);
        for p in [ring[0] + Vec2::new(-5., -5.), ring[1] + Vec2::new(-5., 5.)] {
            corner(s, p);
        }
    });
}

fn wing(s: &mut Site, [a, b]: [Vec2; 2]) {
    let way = b - a;
    let long = way.length();
    s.placed(0.5 * (a + b), way.to_angle(), |s| {
        let box_ = [0., 0., long + 0.72 * DEEP, DEEP];
        s.block(WALL, box_, 0., TALL);
        s.block(TRIM, [0., 0., box_[2] + 1., DEEP + 1.], TALL - 0.7, TALL);
        s.ridged(TILES, [0., 0., box_[2] + 1., DEEP + 1.], TALL, 6.);
        let n = (long / 5.).round() as usize;
        for side in [-1., 1.] {
            let out = Vec2::new(0., side);
            let z = side * (0.5 * DEEP + 0.05);
            s.square_pane(TRIM, Vec3::new(0., 5., z), out, [long, 0.4]);
            for u in bays(long - 6., n) {
                for (y, h) in [(1.6, 2.4), (6.2, 3.6), (11., 2.2)] {
                    let at = Vec3::new(u, y, z);
                    s.square_pane(TRIM, at, out, [2.3, h + 0.5]);
                    let p = at + Vec3::new(0., 0.2, side * 0.06);
                    s.square_pane(PANE, p, out, [1.5, h]);
                }
            }
        }
    });
}

/// The east front of the 1740s: three parts step forward, with gables and pillars.
fn river_front(s: &mut Site, [a, b]: [Vec2; 2]) {
    let way = b - a;
    let long = way.length();
    s.placed(0.5 * (a + b), way.to_angle(), |s| {
        for (u, l) in [(-0.38, 11.), (0., 15.), (0.38, 11.)] {
            let x = u * long;
            let z = -0.5 * DEEP - 1.4;
            s.block(TRIM, [x, z, l, 3.], 0., TALL + 1.);
            let line = [
                Vec2::new(0.5 * l, 0.),
                Vec2::new(0.3 * l, 2.),
                Vec2::new(0., 3.6),
                Vec2::new(-0.3 * l, 2.),
                Vec2::new(-0.5 * l, 0.),
            ];
            standing(
                s,
                TRIM,
                Vec3::new(x, TALL + 1., z - 0.6),
                Vec2::NEG_Y,
                &line,
                0.9,
            );
            for k in bays(l - 2., 3) {
                for (y, h) in [(1.4, 3.), (6., 4.4), (11.6, 2.4)] {
                    let at = Vec3::new(x + k, y, z - 1.56);
                    s.light(PANE, at, Vec2::NEG_Y, [1.7, h], false);
                }
            }
        }
    });
}

/// 60 m high, with a clock whose hands stopped at 11.15 in September 1939.
fn clock_tower(s: &mut Site) {
    let p = Vec2::new(-46., 15.);
    s.block(WALL, [p.x, p.y, 9.4, 9.4], 0., 36.);
    for y in [15., 25., 35.4] {
        s.block(TRIM, [p.x, p.y, 10.2, 10.2], y, y + 0.6);
    }
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.block(TRIM, [p.x + 4.5 * x, p.y + 4.5 * z, 1.1, 1.1], 0., 35.4);
    }
    for v in SIDES {
        let at = p + v * 4.75;
        s.light(PANE, point(at, 18.), v, [2., 4.], false);
        s.medal(DARK, point(at, 30.6), v, 2.9);
        s.medal(GOLD, point(at + v * 0.05, 30.6), v, 2.5);
        s.medal(DARK, point(at + v * 0.1, 30.6), v, 2.1);
        let c = point(at + v * 0.2, 30.6);
        let side = v.perp();
        s.rod(
            GOLD,
            c,
            c + Vec3::new(-1.7 * side.x, 0., -1.7 * side.y),
            0.12,
        );
        s.rod(
            GOLD,
            c,
            c + Vec3::new(-0.9 * side.x, 0.7, -0.9 * side.y),
            0.14,
        );
    }
    s.light(
        OAK,
        point(p + Vec2::NEG_X * 4.76, LOW),
        Vec2::NEG_X,
        [3.6, 5.4],
        false,
    );
    let cap = [
        (5.6, 36.),
        (4.8, 38.4),
        (2.8, 40.),
        (2.5, 41.),
        (2.5, 44.6),
        (3.1, 45.),
        (2.6, 46.6),
        (0.9, 48.),
        (0.7, 50.6),
        (0.12, 59.),
    ];
    s.post(LEAD, p, &cap, 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        s.light(DARK, point(p + v * 2.36, 41.3), v, [0.9, 2.8], false);
    }
    s.post(GOLD, p, &[(0.1, 58.6), (0.55, 59.3), (0.1, 60.)], 6);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        s.steep(LEAD, p + 4.4 * Vec2::new(x, z), [0.7, 36., 40.], 4);
    }
}

fn corner(s: &mut Site, p: Vec2) {
    s.post(WALL, p, &[(3.6, 0.), (3.6, 19.)], 8);
    s.post(TRIM, p, &[(4., 18.4), (4., 19.2)], 8);
    let cap = [(3.9, 19.2), (3.6, 21.), (1.7, 22.6), (1.2, 24.), (0.1, 30.)];
    s.post(LEAD, p, &cap, 8);
    s.post(GOLD, p, &[(0.05, 29.8), (0.3, 30.2), (0.05, 30.6)], 5);
}

/// After 1944: brick heaps, and one piece of wall with holes for the explosive still in it.
fn rubble(s: &mut Site) {
    let ring = RING.map(Vec2::from);
    s.with_finish(Finish::Brick, |s| {
        for i in 0..5 {
            let [a, b] = [ring[i], ring[(i + 1) % 5]];
            let n = (a.distance(b) / 8.) as usize;
            for k in 0..n {
                let p = a.lerp(b, (k as f32 + 0.5) / n as f32);
                let h = [2.4, 1.4, 3.2, 1.8, 2.8][(k + 2 * i) % 5];
                s.taper(RUBBLE, [p.x, p.y, 10., 10.], 0., h, [2., 3.]);
                s.block(WALL, [p.x + 3., p.y - 3., 1., 2.6], 0., h + 1.2);
            }
        }
        let [a, b] = [Vec2::new(-20., 66.), Vec2::new(-6., 67.5)];
        s.strip(WALL, [a, b], [0., 12.], 1.4);
        s.strip(WALL, [a, a.lerp(b, 0.5)], [12., 15.], 1.4);
        for k in 0..3 {
            let p = a.lerp(b, (k as f32 + 0.5) / 3.) + Vec2::Y * 0.8;
            for y in [2., 7.] {
                s.square_pane(DARK, point(p, y), Vec2::Y, [1.7, 3.]);
            }
        }
    });
}
