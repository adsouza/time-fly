//! The building on 125th Street: four bays of tall windows between five great pilasters.
use super::*;

/// Half the front's width, and its plane (m): 50 feet across.
pub(super) const HALF: f32 = 7.6;
pub(super) const FRONT: f32 = 13.6;
/// The foot of the terracotta order, its capitals and the cornice (m).
const FOOT: f32 = 6.3;
const CAPITAL: f32 = 11.7;
const CORNICE: f32 = 13.4;
const RAIL: f32 = 14.1;
pub(super) const TOP: f32 = 15.6;
/// The pilasters between the bays, and those at the ends (their middles and half widths).
const INNER: [f32; 3] = [-3.75, 0., 3.75];
const BAY: f32 = 3.75;
const FASCIA: Colour = [222, 172, 60];
const DOORS: Colour = [70, 62, 56];

pub(super) fn draw(s: &mut Site, look: Look) {
    let glaze = look.glaze();
    // The brick building behind the front steps up toward the auditorium.
    s.with_finish(Finish::Brick, |s| {
        s.block(SIDE_BRICK, [0., 4.4, 15.2, 17.6], 0., RAIL);
        s.block(SIDE_BRICK, [0., -12.4, 15.2, 16.], 0., 17.4);
    });
    s.block(glaze, [0., 13.4, 15.2, 0.4], 0., RAIL);
    flat_roof(s, [0., 4.4, 15.2, 17.6], RAIL);
    flat_roof(s, [0., -12.4, 15.2, 16.], 17.4);
    let wall = Wall::new([0., FRONT], [0., 1.], s.lod);
    order(s, wall, glaze);
    windows(s, wall, glaze);
    balustrade(s, glaze);
    street_floor(s, wall, look);
}

/// The pilasters, the dentilled course under them and the entablature over them.
fn order(s: &mut Site, wall: Wall, glaze: Colour) {
    let across = [-HALF, HALF];
    wall.rib(s.m.part(glaze), across, [5.6, FOOT], 0.3);
    wall.rib(s.m.part(glaze), across, [12.4, CORNICE], 0.22);
    wall.rib(s.m.part(glaze), across, [CORNICE + 0.35, RAIL], 0.85);
    wall.rib(s.m.part(glaze), across, [CORNICE, CORNICE + 0.35], 0.35);
    for u in [-HALF + 0.55, HALF - 0.55] {
        wall.rib(s.m.part(glaze), [u - 0.55, u + 0.55], [FOOT, 12.4], 0.24);
        if s.near() {
            // Plain capitals, over a long sunk panel.
            wall.rib(s.m.part(glaze), [u - 0.62, u + 0.62], [CAPITAL, 12.4], 0.34);
            let line = Opening::new(u, 0.6, FOOT + 0.5, CAPITAL - 0.4, Head::Flat);
            wall.frame(s.m.part(glaze), line, 0.08, 0.29);
        }
    }
    for u in INNER {
        wall.rib(s.m.part(glaze), [u - 0.45, u + 0.45], [FOOT, 12.4], 0.26);
        if s.near() {
            wall.rib(
                s.m.part(glaze),
                [u - 0.6, u + 0.6],
                [FOOT, FOOT + 0.35],
                0.36,
            );
            wall.rib(s.m.part(glaze), [u - 0.62, u + 0.62], [12.1, 12.4], 0.42);
            for side in [-0.5, 0.5] {
                scroll(s, glaze, wall, u + side);
            }
        }
        if s.full() {
            for k in -3..=3 {
                let u = u + 0.13 * k as f32;
                let flute = [u - 0.025, u + 0.025];
                wall.rib(s.m.part(SHADE), flute, [FOOT + 0.45, CAPITAL], 0.265);
            }
        }
    }
    if s.near() {
        for u in bays(2. * HALF - 0.4, s.steps(22, 11, 1)) {
            let block = [u - 0.14, u + 0.14];
            wall.rib(
                s.m.part(glaze),
                block,
                [CORNICE + 0.02, CORNICE + 0.35],
                0.75,
            );
        }
    }
    if s.full() {
        for u in bays(2. * HALF - 0.2, 46) {
            wall.rib(s.m.part(glaze), [u - 0.08, u + 0.08], [5.86, 6.02], 0.38);
        }
    }
}

const SHADE: Colour = [150, 144, 132];

/// One of an Ionic capital's scrolls.
fn scroll(s: &mut Site, glaze: Colour, wall: Wall, u: f32) {
    let n = s.steps(10, 6, 4);
    let rim: Vec<Vec3> = (0..n)
        .map(|i| {
            let p = Vec2::new(u, 11.93) + 0.21 * Vec2::from_angle(TAU * i as f32 / n as f32);
            wall.point(p.x, p.y, 0.4)
        })
        .collect();
    face(s.m.part(glaze), &rim, point(wall.out, 0.));
}

/// Two storeys of wide panes in each bay, with a carved panel between them.
fn windows(s: &mut Site, wall: Wall, glaze: Colour) {
    for i in 0..4 {
        let u = BAY * (i as f32 - 1.5);
        let half = if i == 0 || i == 3 { 1.2 } else { 1.38 };
        let u = u + [0.2, 0., 0., -0.2][i];
        for (lo, hi) in [(FOOT, 8.35), (9.45, 11.95)] {
            wall.rib(s.m.part(PANES), [u - half, u + half], [lo, hi], 0.03);
            if s.near() {
                // The transom's bar, high up.
                let bar = [hi - 0.62, hi - 0.5];
                wall.rib(s.m.part(glaze), [u - half, u + half], bar, 0.1);
                wall.rib(s.m.part(glaze), [u - half, u + half], [hi, hi + 0.12], 0.12);
            }
        }
        if s.near() {
            wall.rib(s.m.part(glaze), [u - half, u + half], [9.3, 9.45], 0.18);
            wall.rib(s.m.part(glaze), [u - half, u + half], [8.47, 8.6], 0.14);
            shield(s, wall, glaze, u);
        }
    }
}

fn shield(s: &mut Site, wall: Wall, glaze: Colour, u: f32) {
    let line = [
        [-0.26, 9.22],
        [-0.26, 8.95],
        [0., 8.66],
        [0.26, 8.95],
        [0.26, 9.22],
    ];
    let line = line.map(|[x, y]| wall.point(u + x, y, 0.1));
    face(s.m.part(glaze), &line, point(wall.out, 0.));
    if s.full() {
        for k in 2..7 {
            for side in [-1., 1.] {
                let at = u + side * 0.19 * k as f32;
                wall.rib(s.m.part(SHADE), [at - 0.03, at + 0.03], [8.7, 9.2], 0.02);
            }
        }
    }
}

/// The parapet: posts over the pilasters and turned balusters between them.
fn balustrade(s: &mut Site, glaze: Colour) {
    let z = FRONT - 0.1;
    if !s.near() {
        s.block(glaze, [0., z, 2. * HALF, 0.4], RAIL, TOP);
        return;
    }
    s.block(glaze, [0., z, 2. * HALF, 0.42], RAIL, RAIL + 0.25);
    s.block(glaze, [0., z, 2. * HALF, 0.46], TOP - 0.22, TOP);
    for x in [-HALF + 0.55, INNER[0], INNER[1], INNER[2], HALF - 0.55] {
        s.block(glaze, [x, z, 1.1, 0.44], RAIL + 0.25, TOP - 0.22);
    }
    let n = s.steps(9, 5, 1);
    for i in 0..4 {
        for u in bays(2.5, n) {
            let x = BAY * (i as f32 - 1.5) + u;
            let foot = Vec3::new(x, RAIL + 0.25, z);
            s.rod(glaze, foot, foot.with_y(TOP - 0.22), 0.085);
        }
    }
}

/// The way in under the marquee at the left, and a shop at the right.
fn street_floor(s: &mut Site, wall: Wall, look: Look) {
    wall.rib(s.m.part(DARK), [-6.9, -0.5], [0., 4.3], 0.04);
    wall.rib(s.m.part(PANES), [0.6, 6.9], [0.5, 3.5], 0.05);
    if look == Look::Lights {
        wall.rib(s.m.part(FASCIA), [0.5, 7.], [3.6, 5.4], 0.18);
        let hand = letters::Hand {
            size: Vec2::new(0.8, 1.3),
            step: Vec2::new(1.02, 0.),
            stroke: 0.09,
        };
        if s.near() {
            hand.write(s, wall, Vec2::new(1.2, 3.85), 0.2);
        }
    } else {
        wall.rib(s.m.part(STEEL), [0.5, 7.], [3.7, 4.9], 0.12);
    }
    if !s.near() {
        return;
    }
    let doors = s.steps(6, 3, 1);
    for u in bays(5.4, doors) {
        let u = u - 3.7;
        wall.rib(s.m.part(DOORS), [u - 0.4, u + 0.4], [0., 2.5], 0.1);
        wall.rib(s.m.part(PANES), [u - 0.28, u + 0.28], [0.9, 2.3], 0.13);
    }
    for u in [-7.2, -0.05, 7.25] {
        wall.rib(s.m.part(look.glaze()), [u - 0.35, u + 0.35], [0., 5.6], 0.2);
    }
    for u in [2.7, 4.8] {
        wall.rib(s.m.part(STEEL), [u - 0.05, u + 0.05], [0., 3.5], 0.1);
    }
    if look == Look::Lights {
        // The round steel ticket booth.
        s.turn(METAL, [-1.3, FRONT], &[(0.75, 0.), (0.75, 1.05)]);
        s.turn(PANES, [-1.3, FRONT], &[(0.7, 1.05), (0.7, 2.3)]);
        s.turn(METAL, [-1.3, FRONT], &[(0.8, 2.3), (0.8, 2.7), (0., 2.75)]);
    }
}
