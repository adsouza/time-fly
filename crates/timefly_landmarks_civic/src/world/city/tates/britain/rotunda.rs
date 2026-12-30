//! The vestibule behind the portico and the domed rotunda past it, eight-sided, with a balcony
//! on brackets round its upper floor and a scalloped pavement.
use super::*;
use crate::interiors::{Shell, drum};
use crate::parts::hollow_dome;

/// The cornice the dome stands on, and how high it rises.
pub(super) const DRUM_TOP: f32 = 17.6;
pub(super) const RISE: f32 = 7.4;
/// The three doors: from, to and head.
const DOORS: &[[f32; 3]] = &[
    [MID - 5.9, MID - 3.5, LEVEL + 4.2],
    [MID - 1.5, MID + 1.5, LEVEL + 4.2],
    [MID + 3.5, MID + 5.9, LEVEL + 4.2],
];
/// The way from the vestibule to the rotunda.
const IN: &[[f32; 3]] = &[[MID - 3.3, MID + 3.3, ARCH_TOP]];
const VESTIBULE: Hall = Hall {
    wing: [MID - SQUARE, MID + SQUARE, SQUARE_FRONT, FRONT],
    hall: [MID - 8., MID + 8., SQUARE_FRONT + 1., 52.6],
    y: [LEVEL, 11.],
    top: EAVES,
    ways: [IN, DOORS, &[], &[]],
    foot: LEVEL,
    stone: PORTLAND,
    lining: PLASTER,
    paving: MARBLE,
};
const DARK_MARBLE: Colour = [70, 74, 72];
const PINK_MARBLE: Colour = [166, 124, 108];

pub(super) fn draw(s: &mut Site) {
    VESTIBULE.build(&mut s.m);
    s.m.hang_doors(DOOR, true, DOORS, [FRONT - 0.5, -1.], LEVEL);
    let segs = s.steps(10, 8, 0);
    for x in [-6.6, 6.6] {
        for z in [46.8, 51.4] {
            let c = v2(MID + x, z);
            crate::interiors::column(&mut s.m, PINK_MARBLE, c, 0.36, [LEVEL, 11.], segs);
        }
    }
    let room = VESTIBULE.room_and([0., 0., 1.1, 1.5]);
    lamp(s, 0.8, v(MID, 9.4, 49.), 10., room);
    shell(s);
    pavement(s);
    balcony(s);
    let r = ROTUNDA + 1.35;
    let room = [
        v(MID - r, LEVEL - 0.1, ROTUNDA_Z - r),
        v(MID + r, DRUM_TOP + RISE, ROTUNDA_Z + r),
    ];
    daylight(s, 0.8, v(MID, 19., ROTUNDA_Z), 15., room);
    lamp(s, 0.5, v(MID, LEVEL + 3., ROTUNDA_Z), 9., room);
    let door = s.m.doors[1];
    s.m.light_doorway(&door);
}

/// The eight walls, open on four sides below, the drum with its windows, and the dome.
fn shell(s: &mut Site) {
    let c = v2(MID, ROTUNDA_Z);
    let m = &mut s.m;
    let floor = [
        v(MID - SQUARE, 0., SQUARE_BACK),
        v(MID + SQUARE, LEVEL, SQUARE_FRONT),
    ];
    solid_box(m, MARBLE, floor[0], floor[1]);
    let outer = ROTUNDA + 1.2;
    let walls = Shell {
        outer: PORTLAND,
        inner: PLASTER,
        edge: PLASTER,
    };
    let phase = -PI / 8.;
    let ways = [0., 2., 4., 6.].map(|side| [side, ARCH_TOP]);
    drum(
        m,
        walls,
        c,
        8,
        phase,
        [ROTUNDA, outer],
        [LEVEL, DRUM_TOP],
        &ways,
    );
    // What fills the square round the eight sides.
    let (a, b) = (outer * (PI / 8.).tan(), SQUARE);
    for turn in 0..4 {
        let turned = |ring: &[[f32; 2]]| -> Vec<Vec2> {
            let by = Vec2::from_angle(PI / 2. * turn as f32);
            ring.iter().map(|&p| c + by.rotate(p.into())).collect()
        };
        let low = turned(&[[b, a], [b, b], [a, b], [a, outer], [outer, a]]);
        s.polygon(PORTLAND, &low, LEVEL, ARCH_TOP);
        let high = turned(&[[b, -a], [b, b], [a, b], [a, outer], [outer, a], [outer, -a]]);
        s.polygon(PORTLAND, &high, ARCH_TOP, EAVES);
    }
    let n = s.steps(32, 24, 0);
    let rings = s.steps(8, 6, 0);
    hollow_dome(
        &mut s.m,
        c,
        0.,
        TAU,
        ROTUNDA,
        ROTUNDA + 0.8,
        DRUM_TOP,
        RISE,
        n,
        rings,
        LEAD,
        PLASTER,
        PORTLAND,
        12,
    );
    // The corners between the eight walls and the round of the dome.
    let ring: Vec<Vec2> = (0..8)
        .map(|k| c + Vec2::from_angle(phase + PI / 4. * k as f32) * (outer / (PI / 8.).cos()))
        .collect();
    let lip: Vec<Vec3> = ring.iter().map(|p| point(*p, DRUM_TOP)).collect();
    for (k, p) in lip.iter().enumerate() {
        let q = lip[(k + 1) % 8];
        let inward = |p: Vec3| p.lerp(point(c, DRUM_TOP), 0.24);
        let ledge = [*p, q, inward(q), inward(*p)];
        face(s.m.part(PORTLAND), &ledge, Vec3::NEG_Y);
        face(s.m.part(PORTLAND), &ledge, Vec3::Y);
    }
    for k in 0..8 {
        // A round-headed window high in each side, and a round opening of daylight at the crown.
        let side = Wall::round(c, ROTUNDA, PI / 4. * k as f32, s.lod);
        let within = Wall {
            at: side.at,
            out: -side.out,
            lod: s.lod,
        };
        let o = Opening::new(0., 2., 13.6, 16.6, Head::Round);
        within.pane(s.m.part(SKYLIGHT), o, 0.04);
        within.frame(s.m.part(SHADE), o, 0.25, 0.14);
        within.rib(
            s.m.part(SHADE),
            [-3.3, 3.3],
            [DRUM_TOP - 0.5, DRUM_TOP],
            0.3,
        );
    }
    let eye: Vec<Vec3> = (0..24)
        .map(|k| point(c + radial(k, 24) * 2.2, DRUM_TOP + RISE - 1.05))
        .collect();
    face(s.m.part(SKYLIGHT), &eye, Vec3::NEG_Y);
}

/// Rings of scallops in three marbles, which grow outward from the middle.
fn pavement(s: &mut Site) {
    let c = v2(MID, ROTUNDA_Z);
    let n = s.steps(28, 16, 0);
    let y = LEVEL + 0.02;
    let rings = 6;
    for i in 0..rings {
        let r = |i: f32| 1.1 + (ROTUNDA - 1.5) * (i / rings as f32).powf(1.15);
        let (a, b) = (r(i as f32), r(i as f32 + 0.86));
        for k in 0..n {
            let at = |k: f32, r: f32| point(c + Vec2::from_angle(TAU * k / n as f32) * r, y);
            let off = k as f32 + if i % 2 == 0 { 0.5 } else { 0. };
            let scale = [
                at(off, a),
                at(off + 0.42, (a + b) / 2.),
                at(off + 0.3, b),
                at(off - 0.3, b),
                at(off - 0.42, (a + b) / 2.),
            ];
            let paint = if i % 2 == 0 { DARK_MARBLE } else { SHADE };
            face(s.m.part(paint), &scale, Vec3::Y);
        }
    }
}

/// The walk round the upper floor, with its brackets and rail.
fn balcony(s: &mut Site) {
    let c = v2(MID, ROTUNDA_Z);
    let y = ARCH_TOP + 1.4;
    let corner = |k: usize, r: f32, y: f32| {
        let a = PI / 4. * k as f32 - PI / 8.;
        point(c + Vec2::from_angle(a) * (r / (PI / 8.).cos()), y)
    };
    for k in 0..8 {
        let (near, far) = (ROTUNDA - 1.3, ROTUNDA);
        for (h, out) in [(y, Vec3::Y), (y - 0.35, Vec3::NEG_Y)] {
            let deck = [
                corner(k, near, h),
                corner(k + 1, near, h),
                corner(k + 1, far, h),
                corner(k, far, h),
            ];
            face(s.m.part(MARBLE), &deck, out);
        }
        let edge = [
            corner(k, near, y - 0.35),
            corner(k + 1, near, y - 0.35),
            corner(k + 1, near, y),
            corner(k, near, y),
        ];
        let mid = (edge[0] + edge[1]) / 2.;
        face(s.m.part(MARBLE), &edge, (point(c, mid.y) - mid).with_y(0.));
        let a = PI / 4. * k as f32;
        s.m.colliders.push(crate::models::Collider {
            shell: None,
            yaw: -a,
            centre: point(c + Vec2::from_angle(a) * (ROTUNDA - 0.65), y - 0.17),
            half: v(0.65, 0.18, 2.9),
        });
        let up = Vec3::Y;
        let part = s.m.part(DARK_MARBLE);
        crate::parts::wire(
            part,
            corner(k, near + 0.1, y) + up,
            corner(k + 1, near + 0.1, y) + up,
            0.06,
        );
        for j in 0..6 {
            let foot = corner(k, near + 0.1, y).lerp(corner(k + 1, near + 0.1, y), j as f32 / 6.);
            crate::parts::wire(part, foot, foot + up, 0.03);
        }
    }
}
