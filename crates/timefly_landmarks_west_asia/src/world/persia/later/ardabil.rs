//! The shrine of Sheikh Safi at Ardabil: the round tower of a holy man with the name of God all
//! over it in blue brick, the small bright dome of the shah who came of his family, a hall for
//! reading aloud, and a room of niches cut to the shape of a thousand Chinese pots.
//!
//! `+x` runs north and `+z` east, to the court.
use super::*;

/// The sheikh's tower.
const TOWER: Vec2 = Vec2::new(-22., -12.);
const COURT: [f32; 4] = [4., 18., 32., 17.];

#[derive(Clone, Copy, PartialEq)]
enum Age {
    Tower,
    Shah,
    Garden,
}

pub(super) fn shrine(s: &mut Site) {
    let age = match s.phase {
        Some("tower") => Age::Tower,
        Some("shah") => Age::Shah,
        _ => Age::Garden,
    };
    s.block(FLAGS, [0., 0., 84., 66.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        safi(s);
        // The hall of those who recite, and its high front on the court.
        s.block(BUFF, [-4., 2., 30., 10.5], 0., 10.5);
        s.block(FIRED, [-28., 3., 17., 12.], 0., 7.);
        front(s, age);
        if age != Age::Tower {
            // A small tomb for the shah who made the whole country believe what he did.
            s.block(BUFF, [-10.5, -8., 8., 9.], 0., 10.);
            s.post(
                TURQUOISE,
                Vec2::new(-10.5, -8.),
                &[(2.9, 10.), (2.8, 14.)],
                s.steps(16, 10, 6),
            );
            s.onion(TURQUOISE, Vec2::new(-10.5, -8.), 14., [3., 4.4], 0.12);
        }
        if age == Age::Garden {
            china(s);
            walls(s);
        }
    });
    let water = [COURT[0], COURT[1], 7., 5.];
    s.block(CREAM, [water[0], water[1], 8., 6.], 0., LOW + 0.3);
    s.block(WATER, water, 0., LOW + 0.36);
}

/// The Allah Allah tower: 17.5 m of brick, a low plinth of stone, and a cap of tiles.
fn safi(s: &mut Site) {
    let n = s.steps(28, 14, 8);
    let r = 3.5;
    s.with_finish(Finish::Stone, |s| {
        s.post(CREAM, TOWER, &[(r + 0.35, 0.), (r + 0.3, LOW + 1.5)], n);
    });
    s.post(BUFF, TOWER, &[(r, LOW + 1.4), (r, 12.8)], n);
    s.post(COBALT, TOWER, &[(r + 0.12, 11.4), (r + 0.12, 12.9)], n);
    s.onion(TURQUOISE, TOWER, 12.9, [r + 0.1, 5.3], 0.03);
    if !s.full() {
        return;
    }
    // The name, over and over, slantwise round the tower.
    let part = s.m.part(COBALT);
    for row in 0..11 {
        for i in 0..18 {
            let a = TAU * (i as f32 + 0.5 * (row % 2) as f32) / 18.;
            let y = 2.7 + 0.78 * row as f32;
            let at = |da: f32, y: f32| point(TOWER + Vec2::from_angle(a + da) * (r + 0.06), y);
            let lozenge = [at(-0.1, y), at(0., y - 0.27), at(0.1, y), at(0., y + 0.27)];
            face(part, &lozenge, point(Vec2::from_angle(a), 0.));
        }
    }
}

/// The front of the hall on the court: two rows of windows in tiles, and a tall door.
fn front(s: &mut Site, age: Age) {
    let z = 7.3;
    let tiles = if age == Age::Tower { FIRED } else { COBALT };
    s.block(tiles, [-1., z, 24., 0.3], LOW, 10.);
    let (a, b) = (Vec2::new(-12.5, z + 0.2), Vec2::new(10.5, z + 0.2));
    for lo in [LOW + 0.9, 5.6] {
        s.blind(CREAM, [a, b], Vec2::Y, 6, [lo, 2.8, 3.5]);
        let off = Vec2::new(0., 0.06);
        s.blind(NIGHT, [a + off, b + off], Vec2::Y, 6, [lo, 2.1, 3.]);
    }
    let door = Iwan {
        at: Vec2::new(15., 8.6),
        out: Vec2::Y,
        wide: 4.6,
        crown: 9.6,
        top: 12.4,
        pier: 2.8,
        deep: 4.4,
        frame: TURQUOISE,
        back: tiles,
    };
    s.iwan(BUFF, door);
}

/// The House of China: eight sides and a wide low dome, for the pots a shah gave.
fn china(s: &mut Site) {
    let p = Vec2::new(8., -14.);
    let ring: Vec<_> = (0..8).map(|i| p + radial(2 * i + 1, 16) * 9.6).collect();
    s.polygon(BUFF, &ring, 0., 9.6);
    s.post(FIRED, p, &[(7.6, 9.6), (7.4, 11.2)], s.steps(20, 12, 8));
    s.onion(WORN, p, 11.2, [7.5, 5.4], 0.);
    for i in 0..8 {
        let out = radial(i, 8);
        let at = p + out * 9.6 * 0.93;
        s.panel(NIGHT, at, out, [3., 5.6], LOW + 1.);
    }
}

/// The court's tiled walls, the gate, and the long garden before it.
fn walls(s: &mut Site) {
    let [x, z, l, w] = COURT;
    for side in [-1., 1.] {
        let at = x + side * (0.5 * l + 0.6);
        s.block(BUFF, [at, z + 1., 1.2, w + 2.], 0., 6.4);
        let out = Vec2::new(-side, 0.);
        let u = at - side * 0.62;
        let ends = [Vec2::new(u, z - 0.42 * w), Vec2::new(u, z + 0.42 * w)];
        s.blind(TURQUOISE, ends, out, 4, [LOW, 3., 4.8]);
    }
    let z1 = z + 0.5 * w + 0.6;
    for side in [-1., 1.] {
        s.block(BUFF, [x + side * 10., z1, 13., 1.2], 0., 6.4);
    }
    let gate = Iwan {
        at: Vec2::new(x, z1 + 0.8),
        out: Vec2::Y,
        wide: 4.,
        crown: 6.4,
        top: 8.6,
        pier: 3.,
        deep: 1.8,
        frame: TURQUOISE,
        back: TIMBER,
    };
    s.iwan(BUFF, gate);
    for side in [-1., 1.] {
        s.block(GRASS, [x + side * 28., 18., 14., 26.], 0., LOW + 0.1);
        for i in 0..3 {
            s.tree(Vec2::new(x + side * 28., 9. + 9. * i as f32), LOW, 7.);
        }
    }
}
