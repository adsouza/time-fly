//! The Great Hall behind the doors, under three shallow domes with a balcony all round, and the
//! Grand Staircase that climbs from it to the floor above.
use super::*;
use crate::interiors::ring_deck;
use crate::parts::lathe_sides;

/// The walls behind the hall and before it, and the floor under the balcony.
const X: [f32; 2] = [-30.5, 31.];
const Z: [f32; 2] = [48., 75.5];
/// The open middle, from the main floor to the domes.
const OPEN_X: [f32; 2] = [-26., 26.];
const OPEN_Z: [f32; 2] = [54.3, 71.];
const MID_Z: f32 = 62.65;
const UNDER: f32 = 11.8;
const CEILING: f32 = 22.4;
const BAY: f32 = 52. / 3.;
/// The floor of the main hall, its bands, and the domes' plaster.
const MOSAIC: Colour = [112, 98, 84];
const BAND: Colour = [150, 136, 114];
const DOME: Colour = [172, 164, 148];
const SKY: Colour = [206, 218, 224];
/// The staircase: half its width, and where it starts and ends.
const STAIR: f32 = 4.2;
const FLIGHT: [f32; 2] = [48., 23.7];
/// The ways beside it, on the main floor.
pub(super) const AISLES: [[f32; 3]; 2] = [[-8.4, -5.1, 9.], [5.1, 8.4, 9.]];
/// From the hall to the Egyptian galleries, and from the balcony to the Asian ones.
const TO_EGYPT: [f32; 3] = [48.7, 52.4, 9.];
const TO_ASIA: [f32; 3] = [59.6, 65.6, 17.];

pub(super) fn draw(s: &mut Site, age: Age) {
    shell(s, age);
    balcony(s);
    domes(s);
    floor(s);
    flowers(s);
    s.m.hang_doors(
        crate::doors::BRONZE,
        true,
        &front::DOORS,
        [76.4, -1.],
        LEVEL,
    );
    let room = [
        v(X[0] - 0.1, LEVEL - 0.1, Z[0] - 3.05),
        v(X[1] + 1.05, 25.4, Z[1] + 2.),
    ];
    for x in [-BAY, 0., BAY] {
        daylight(s, 0.62, v(x, 23., MID_Z), 17., room);
        lamp(s, 0.5, v(x, 10., MID_Z), 13., room);
        for z in [50.6, 73.6] {
            lamp(s, 0.36, v(x, 18.6, z), 9., room);
        }
    }
    for x in [-28.4, 28.6] {
        lamp(s, 0.45, v(x, 9.6, MID_Z), 11., room);
    }
    staircase(s);
}

fn shell(s: &mut Site, age: Age) {
    let m = &mut s.m;
    let [x0, x1, z0, z1] = wings::MIDDLE;
    solid_box(m, LIMESTONE, v(x0, 0., z0), v(x1, LEVEL, z1));
    solid_box(m, LIMESTONE, v(x0, CROWN - 1.3, z0), v(x1, CROWN, z1));
    let low = [LEVEL, UNDER];
    let high = [UNDER, CROWN - 1.3];
    // The wall to the staircase: the flight and the ways beside it, and the landing's over them.
    let ways = [AISLES[0], [-STAIR, STAIR, UNDER], AISLES[1]];
    wall(m, LINING, true, [x0, x1], [z0, Z[0]], low, &ways);
    wall(
        m,
        LINING,
        true,
        [x0, x1],
        [z0, Z[0]],
        high,
        &[[-8.4, 8.4, 19.4]],
    );
    // The front, with a skin of limestone over the lining.
    let doors = &front::DOORS;
    for (c, across) in [(LINING, [Z[1], Z[1] + 0.4]), (LIMESTONE, [Z[1] + 0.4, z1])] {
        wall(m, c, true, [x0, x1], across, low, doors);
        wall(m, c, true, [x0, x1], across, high, &[]);
    }
    let (egypt, asia): (&[[f32; 3]], &[[f32; 3]]) = match age {
        Age::Avenue | Age::Knights => (&[], &[]),
        Age::Now => (&[TO_EGYPT], &[TO_ASIA]),
    };
    let ends = [Z[0], Z[1]];
    wall(
        m,
        LINING,
        false,
        ends,
        [x0, X[0]],
        [LEVEL, CROWN - 1.3],
        &[],
    );
    wall(m, LINING, false, ends, [X[1], x1], low, egypt);
    wall(m, LINING, false, ends, [X[1], x1], [UNDER, UPPER], &[]);
    wall(
        m,
        LINING,
        false,
        ends,
        [X[1], x1],
        [UPPER, CROWN - 1.3],
        asia,
    );
    let (lo, hi) = (v(X[0], LEVEL - 0.02, Z[0]), v(X[1], LEVEL + 0.02, Z[1]));
    deco_box(m, MOSAIC, lo, hi);
    // The rooms under the balcony, all shut: shops, coats and lifts.
    for x in [[-26., -9.], [9., 26.]] {
        for z in [[Z[0], OPEN_Z[0]], [OPEN_Z[1], Z[1]]] {
            solid_box(m, LINING, v(x[0], LEVEL, z[0]), v(x[1], UNDER, z[1]));
        }
    }
    // Daylight in the arched windows over the doors, and pictures of arches on the other side.
    let front = Wall::new([0., Z[1]], [0., -1.], s.lod);
    for x in [-19.15, 0., 19.15] {
        let o = Opening::new(x, 9.6, UPPER + 0.9, 20.2, Head::Round);
        front.pane(s.m.part(SKY), o, 0.03);
        for d in bays(9.6, s.steps(8, 4, 1)) {
            let tall = 15.4 + (23.04 - d * d).max(0.).sqrt() - 0.15;
            front.rib(
                s.m.part(BRONZE),
                [x + d - 0.05, x + d + 0.05],
                [o.lo, tall],
                0.1,
            );
        }
        for y in [15.4, 17.4] {
            let half = (23.04_f32 - (y - 15.4) * (y - 15.4)).sqrt();
            front.rib(s.m.part(BRONZE), [x - half, x + half], [y, y + 0.1], 0.1);
        }
    }
}

/// The balcony: its floor, the columns that carry it at the ends and before the ways through, and
/// its parapet.
fn balcony(s: &mut Site) {
    let ([a0, a1], [b0, b1]) = (OPEN_X, OPEN_Z);
    for at in [
        [X[0], X[1], Z[0], b0],
        [X[0], X[1], b1, Z[1]],
        [X[0], a0, b0, b1],
        [a1, X[1], b0, b1],
    ] {
        let [x0, x1, z0, z1] = at;
        solid_box(&mut s.m, LINING, v(x0, UNDER, z0), v(x1, UPPER, z1));
        let (lo, hi) = (v(x0, UPPER, z0), v(x1, UPPER + 0.02, z1));
        deco_box(&mut s.m, FLOORING, lo, hi);
    }
    let n = s.steps(14, 8, 0);
    let mut spots = Vec::new();
    for z in [b0 - 0.6, b1 + 0.6] {
        spots.extend([-6.3, -2.1, 2.1, 6.3].map(|x| v2(x, z)));
    }
    for x in [a0 - 0.6, a1 + 0.6] {
        spots.extend([-6.3, -2.1, 2.1, 6.3].map(|z| v2(x, MID_Z + z)));
    }
    for c in spots {
        let shaft = [
            (0.68, LEVEL),
            (0.68, LEVEL + 0.3),
            (0.5, LEVEL + 0.45),
            (0.44, UNDER - 0.7),
            (0.62, UNDER - 0.35),
            (0.62, UNDER),
        ];
        lathe_sides(s.m.round_part(TRIM), c, &shaft, n, 0.);
        s.m.collide(point(c, (LEVEL + UNDER) / 2.), v(1., UNDER - LEVEL, 1.));
    }
    // The parapets, with a rail and pierced panels.
    let mid = [(a0 + a1) / 2., MID_Z];
    let rails = [
        (Wall::new([mid[0], b0], [0., 1.], s.lod), a1 - a0),
        (Wall::new([mid[0], b1], [0., -1.], s.lod), a1 - a0),
        (Wall::new([a0, mid[1]], [1., 0.], s.lod), b1 - b0),
        (Wall::new([a1, mid[1]], [-1., 0.], s.lod), b1 - b0),
    ];
    for (side, len) in rails {
        parapet(s, side, len);
        let along = [-len / 2., len / 2.];
        side.rib(s.m.part(TRIM), along, [UNDER, UNDER + 0.5], 0.25);
    }
}

fn parapet(s: &mut Site, side: Wall, len: f32) {
    let along = [-len / 2., len / 2.];
    side.bar(
        s.m.part(TRIM),
        along,
        [UPPER + 0.9, UPPER + 1.1],
        [-0.4, 0.05],
    );
    side.bar(s.m.part(LINING), along, [UPPER, UPPER + 0.2], [-0.4, 0.05]);
    if s.full() {
        for u in bays(len, (len / 0.55) as usize) {
            let post = [u - 0.1, u + 0.1];
            side.bar(
                s.m.part(LINING),
                post,
                [UPPER + 0.2, UPPER + 0.9],
                [-0.3, -0.08],
            );
        }
    }
    let lo = side.point(along[0], UPPER, -0.4);
    let hi = side.point(along[1], UPPER + 1.1, 0.05);
    s.m.collide((lo + hi) / 2., (hi - lo).abs());
}

/// The piers and arches over the balcony, and the three domes on them, each with a skylight.
fn domes(s: &mut Site) {
    let sides = [OPEN_Z[0] - 1.1, OPEN_Z[1] + 1.1];
    let across = [-1.5 * BAY - 0.9, -BAY / 2., BAY / 2., 1.5 * BAY + 0.9];
    for z in sides {
        for x in across {
            let half = v(1.05, 0., 1.05);
            let c = v(x, 0., z);
            solid_box(
                &mut s.m,
                LINING,
                c - half + Vec3::Y * UPPER,
                c + half + Vec3::Y * CEILING,
            );
        }
        for x in [-BAY, 0., BAY] {
            let span = Span {
                mid: v2(x, z),
                on_x: true,
                bay: BAY,
                width: BAY - 2.1,
                thick: 1.7,
                crown: 21.2,
                top: CEILING,
            };
            span.draw(s, LINING);
        }
    }
    for x in across {
        let span = Span {
            mid: v2(x, MID_Z),
            on_x: false,
            bay: sides[1] - sides[0],
            width: sides[1] - sides[0] - 2.1,
            thick: 1.7,
            crown: 21.7,
            top: CEILING,
        };
        span.draw(s, LINING);
    }
    let (n, r) = (24, 7.8);
    for k in 0..3 {
        let x = BAY * (k as f32 - 1.);
        let edge = |k: usize, wall: f32, inner: f32| if k == 0 { wall } else { inner };
        let lo = v2(edge(k, X[0], x - BAY / 2.), Z[0]);
        let hi = v2(edge(2 - k, X[1], x + BAY / 2.), Z[1]);
        let c = v2(x, MID_Z);
        let y = [CEILING, CEILING + 0.4];
        ring_deck(&mut s.m, LINING, c, n, r, 0., [lo, hi], y);
        dome(s, c, r);
    }
}

/// Bands of pale marble in the floor, one square under each dome with a round in it.
fn floor(s: &mut Site) {
    let y = LEVEL + 0.03;
    let deep = OPEN_Z[1] - OPEN_Z[0];
    for x in [-BAY, 0., BAY] {
        let half = v2(BAY / 2. - 0.6, deep / 2. - 0.6);
        for (a, b) in [
            (v2(-half.x, -half.y), v2(half.x, 0.5 - half.y)),
            (v2(-half.x, half.y - 0.5), half),
            (v2(-half.x, -half.y), v2(0.5 - half.x, half.y)),
            (v2(half.x - 0.5, -half.y), half),
        ] {
            let quad = [a, v2(b.x, a.y), b, v2(a.x, b.y)].map(|p| point(p + v2(x, MID_Z), y));
            face(s.m.part(BAND), &quad, Vec3::Y);
        }
        let n = s.steps(28, 14, 0);
        let p = |k: usize, r: f32| {
            point(
                v2(x, MID_Z) + Vec2::from_angle(TAU * k as f32 / n as f32) * r,
                y,
            )
        };
        for k in 0..n {
            let quad = [p(k, 5.4), p(k + 1, 5.4), p(k + 1, 5.9), p(k, 5.9)];
            face(s.m.part(BAND), &quad, Vec3::Y);
        }
    }
}

fn dome(s: &mut Site, c: Vec2, r: f32) {
    let n = s.steps(24, 24, 0);
    let rows = s.steps(5, 3, 0);
    let eye = 2.3;
    let at = |i: usize, k: usize| {
        let t = i as f32 / rows as f32;
        let a = TAU * k as f32 / n as f32;
        let ring = 1.01 * r + (eye - 1.01 * r) * t;
        point(
            c + Vec2::from_angle(a) * ring,
            CEILING + 2.5 * (t * PI / 2.).sin(),
        )
    };
    let hub = point(c, CEILING - 6.);
    for i in 0..rows {
        for k in 0..n {
            let quad = [at(i, k), at(i, k + 1), at(i + 1, k + 1), at(i + 1, k)];
            face(s.m.part(DOME), &quad, hub - quad[0]);
        }
    }
    let rim: Vec<Vec3> = (0..n).map(|k| at(rows, k)).collect();
    face(s.m.part(SKY), &rim, Vec3::NEG_Y);
    for k in 0..8 {
        let out = point(Vec2::from_angle(TAU * k as f32 / 8.), 0.);
        let y = CEILING + 2.45;
        let hub = point(c, y);
        crate::parts::wire(s.m.part(BRONZE), hub + out * 0.7, hub + out * eye, 0.07);
    }
    // A ring at the dome's foot, and one half way up.
    for (r, y) in [(1.005 * r, CEILING), (0.8 * r, CEILING + 1.05)] {
        let ring = [
            (r - 0.02, y + 0.42),
            (r - 0.28, y + 0.3),
            (r - 0.2, y + 0.02),
            (r, y),
        ];
        lathe_sides(s.m.round_part(TRIM), c, &ring, n, 0.);
    }
    let band = [
        (eye + 0.35, CEILING + 2.42),
        (eye + 0.35, CEILING + 2.3),
        (eye, CEILING + 2.3),
    ];
    lathe_sides(s.m.round_part(TRIM), c, &band, n, 0.);
    s.m.collide(point(c, CEILING + 3.1), v(2. * r, 1.2, 2. * r));
}

/// The great vases of fresh flowers: four in niches by the doors' wall and one over the desk.
fn flowers(s: &mut Site) {
    solid_ring(s);
    let mut spots = vec![v(0., LEVEL + 1.15, MID_Z)];
    for x in [-17.3, 17.3] {
        for z in [OPEN_Z[0] + 0.9, OPEN_Z[1] - 0.9] {
            plinth(s, TRIM, [x - 0.6, x + 0.6, z - 0.6, z + 0.6], LEVEL, 1.6);
            spots.push(v(x, LEVEL + 1.6, z));
        }
    }
    let n = s.steps(10, 6, 0);
    for at in spots {
        let c = at.xz();
        let urn = [
            (0.3, at.y),
            (0.55, at.y + 0.6),
            (0.3, at.y + 1.1),
            (0.42, at.y + 1.3),
        ];
        lathe_sides(s.m.round_part([124, 116, 104]), c, &urn, n, 0.);
        if !s.full() {
            continue;
        }
        for k in 0..34 {
            let a = 2.4 * k as f32;
            let reach = 0.3 + 1.1 * ((k * 7 % 34) as f32 / 34.);
            let tip = at
                + v(
                    reach * a.cos(),
                    1.5 + 1.5 * (1. - reach / 1.6) + 0.5,
                    reach * a.sin(),
                );
            let stem = at + Vec3::Y * 1.25;
            crate::parts::wire(s.m.part([88, 104, 66]), stem, tip, 0.015);
            let bloom = [[206, 150, 156], [196, 190, 176], [178, 96, 110]][k % 3];
            let half = Vec3::splat(0.11);
            crate::parts::block(s.m.part(bloom), tip - half, tip + half);
        }
        s.m.collide(at + Vec3::Y * 1.4, v(1.4, 2.8, 1.4));
    }
}

/// The octagonal desk in the middle of the floor.
fn solid_ring(s: &mut Site) {
    let desk = crate::interiors::polygon(v2(0., MID_Z), 8, 2.1, PI / 8.);
    s.polygon(WOOD, &desk, LEVEL, LEVEL + 1.15);
}

/// The Grand Staircase: one flight 8 m wide between walls, with a landing half way, under five
/// arches either side. The ways to the medieval hall run beside it on the floor below.
fn staircase(s: &mut Site) {
    let hall = Hall {
        wing: [-9.5, 9.5, 14., 45.],
        hall: [-8.7, 8.7, 14.6, 45.],
        y: [LEVEL, 21.4],
        top: 23.5,
        ways: [&AISLES, &[], &[], &[]],
        foot: LEVEL,
        stone: LIMESTONE,
        lining: LINING,
        paving: FLOORING,
    };
    hall.build(&mut s.m);
    let [from, to] = FLIGHT;
    let n = s.steps(36, 18, 0);
    // The landing takes a tenth of the way, half way up.
    let rise = |t: f32| {
        let climb = if t < 0.45 { t } else { (t - 0.1).max(0.45) };
        LEVEL + (UPPER - LEVEL) * climb / 0.9
    };
    for k in 0..n {
        let t = |k: usize| k as f32 / n as f32;
        let z = [from + (to - from) * t(k + 1), from + (to - from) * t(k)];
        let top = rise(t(k + 1));
        solid_box(
            &mut s.m,
            MARBLE,
            v(-STAIR, LEVEL, z[0]),
            v(STAIR, top, z[1]),
        );
    }
    // The head of the stairs, and the corridors over the ways beside them.
    solid_box(&mut s.m, LINING, v(-4.9, LEVEL, 14.6), v(4.9, UPPER, to));
    for side in [-1f32, 1.] {
        let x = |a: f32, b: f32| [(side * a).min(side * b), (side * a).max(side * b)];
        let [a, b] = x(4.9, 8.7);
        solid_box(&mut s.m, LINING, v(a, UNDER, 14.6), v(b, UPPER, 45.));
        let [a, b] = x(STAIR, 4.9);
        solid_box(&mut s.m, LINING, v(a, LEVEL, to), v(b, UPPER, 45.));
        // Five arches, on piers.
        for k in 0..=5 {
            let z = to + (45. - to) * k as f32 / 5.;
            let z = z.clamp(to + 0.35, 44.65);
            let (lo, hi) = (v(a, UPPER, z - 0.4), v(b, 18.4, z + 0.4));
            solid_box(&mut s.m, LINING, lo, hi);
        }
        let bay = (45. - to) / 5.;
        for z in bays(45. - to, 5) {
            let span = Span {
                mid: v2(side * 4.55, (45. + to) / 2. + z),
                on_x: false,
                bay,
                width: bay - 0.8,
                thick: 0.7,
                crown: 18.,
                top: 21.4,
            };
            span.draw(s, LINING);
        }
        let rail = Wall::new([side * 4.4, (45. + to) / 2.], [-side, 0.], s.lod);
        parapet(s, rail, 45. - to);
    }
    // A painting over the head of the stairs, and one at each side of it.
    let end = Wall::new([0., 14.6], [0., 1.], s.lod);
    hang(s, end, ("parody-washington", 1.739), [0., 16.3], 4.4);
    for (picture, x) in [
        (("parody-horse-fair", 2.128), 1.),
        (("parody-card-players", 1.256), -1.),
    ] {
        let side = Wall::new([x * 8.7, 19.2], [-x, 0.], s.lod);
        hang(s, side, picture, [0., 15.6], 2.4);
    }
    let room = [v(-8.8, LEVEL - 0.1, 13.3), v(8.8, 21.5, 45.1)];
    for z in [19., 30., 40.5] {
        daylight(s, 0.55, v(0., 20.4, z), 13., room);
    }
    for x in [-6.8, 6.8] {
        for z in [20., 36.] {
            lamp(s, 0.4, v(x, 10.8, z), 9., room);
        }
    }
}
