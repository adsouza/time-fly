//! The Bagua Mansion on Kulangsu, a house for a banker's family that a missionary doctor drew: a
//! red dome of eight ribs on eight sides, over four porches. `+z` is the way in, from the
//! south-east.
use super::super::super::anatolia::arch;
use super::*;

const WALL: Colour = [226, 216, 196];
const RED_DOME: Colour = [172, 66, 52];
const RAW: Colour = [170, 108, 82];
const GARDEN: Colour = [98, 124, 68];

pub(super) fn mansion(s: &mut Site) {
    let raw = s.phase == Some("begun");
    let wall = if raw { RAW } else { WALL };
    s.block(GARDEN, [0., 0., 84., 84.], 0., LOW);
    s.block(STONE, [0., 0., 50., 50.], 0., LOW + 0.2);
    // Cellars like a ship's hold keep the damp out of the rooms.
    s.block(STONE, [0., 0., 38., 38.], 0., LOW + 2.4);
    let lo = LOW + 2.4;
    let top = lo + 10.4;
    s.block(wall, [0., 0., 30., 30.], lo, top + 0.4);
    for side in 0..4 {
        s.placed(Vec2::ZERO, 0.5 * PI * side as f32, |s| {
            porch(s, wall, [lo, top], raw)
        });
    }
    s.block(wall, [0., 0., 37., 37.], top, top + 1.);
    if s.near() {
        for i in 0..28 {
            let (side, u) = (i / 7, (i % 7) as f32 * 5.6 - 16.8);
            let way = radial(side, 4);
            let p = way * 17.8 + way.perp() * u;
            s.block(wall, [p.x, p.y, 0.5, 0.5], top + 1., top + 1.9);
        }
        for side in 0..4 {
            let way = radial(side, 4);
            let p = way * 17.8;
            let long = way.perp().abs() * 34. + 0.3;
            s.block(wall, [p.x, p.y, long.x, long.y], top + 1.9, top + 2.2);
        }
    }
    dome(s, wall, top + 1., raw);
    for i in 0..s.steps(60, 40, 20) {
        let p = 82. * (Vec2::new(spread(i * 17 + 5), spread(i * 29 + 11)) - 0.5);
        if p.abs().max_element() > 29. && p.x.abs() > 5. {
            s.tree(p, LOW - 0.1, 6. + 5. * spread(i));
        }
    }
}

/// One side's porch: columns two floors high, and steps up to them.
fn porch(s: &mut Site, wall: Colour, [lo, top]: [f32; 2], raw: bool) {
    let mid = 0.5 * (lo + top);
    s.block(STONE, [0., 20.5, 18., 5.], 0., lo);
    s.block(wall, [0., 20.4, 18.4, 5.4], top, top + 1.);
    if !raw {
        for i in 0..6 {
            let p = Vec2::new(3.2 * i as f32 - 8., 22.);
            let line = [(0.75, lo), (0.62, lo + 0.5), (0.52, top - 0.5), (0.8, top)];
            s.post(WALL, p, &line, s.steps(10, 7, 5));
        }
        for i in 0..7 {
            let u = 5.2 * i as f32 - 15.6;
            let p = Vec2::new(u, 17.6);
            if u.abs() > 8.5 {
                s.post(WALL, p, &[(0.5, lo), (0.44, top)], s.steps(8, 6, 4));
            }
        }
        s.block(WALL, [0., 16.6, 36., 3.4], mid - 0.2, mid + 0.2);
    }
    s.climb(
        STONE,
        Vec3::new(0., LOW, 28.4),
        Vec3::new(0., lo, 23.),
        9.,
        0.,
    );
    if s.near() {
        for floor in [lo, mid + 0.2] {
            for i in 0..5 {
                let at = Vec3::new(5.4 * i as f32 - 10.8, floor + 0.1, 15.);
                s.relief(SHADE, at, Vec2::Y, &arch(2., 3.8, false, 4), 0.06);
            }
        }
    }
}

/// The dome that gives the house its name: eight sides, on a drum of eight sides.
fn dome(s: &mut Site, wall: Colour, y: f32, raw: bool) {
    let o = Vec2::ZERO;
    s.placed(o, PI / 8., |s| {
        s.post(
            wall,
            o,
            &[(8.6, y), (8.6, y + 0.8), (7.4, y + 0.8), (7.4, y + 4.2)],
            8,
        );
        s.post(wall, o, &[(8.2, y + 4.2), (8.2, y + 4.8)], 8);
        for k in 0..8 {
            let way = Vec2::from_angle((k as f32 + 0.5) * TAU / 8.);
            let at = point(way * 7.4 * (PI / 8.).cos(), y + 1.2);
            s.relief(SHADE, at, way, &arch(2.2, 2.6, false, 4), 0.08);
        }
        let c = if raw { RAW } else { RED_DOME };
        let y = y + 4.8;
        let n = s.steps(8, 5, 4);
        let line: Vec<_> = (0..=n)
            .map(|i| {
                let a = 0.5 * PI * i as f32 / n as f32;
                (7.6 * a.cos().max(0.).powf(0.8), y + 6.6 * a.sin())
            })
            .collect();
        s.post(c, o, &line, 8);
        for k in 0..8 {
            for w in line.windows(2) {
                let [a, b] = [w[0], w[1]].map(|(r, y)| point(radial(k, 8) * r, y));
                s.rod(c, a, b, 0.28);
            }
        }
        let tip = y + 6.4;
        s.post(wall, o, &[(1.3, tip), (1.1, tip + 1.6)], 8);
        s.post(
            c,
            o,
            &[(1.5, tip + 1.6), (0.9, tip + 2.4), (0., tip + 3.4)],
            8,
        );
    });
}
