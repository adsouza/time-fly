//! Hegmataneh, the hill of old Ecbatana in Hamadan: a town of mud brick drawn with a ruler, behind
//! a wall 9 m thick.
use super::*;

const UNIT: f32 = 17.5;
const STREET: f32 = 3.5;
/// Houses stand in back-to-back pairs between streets that run along `+x`.
const PAIRS: usize = 3;
const LONG: usize = 8;

pub(super) fn town(s: &mut Site) {
    let whole = s.phase == Some("town");
    s.block(EARTH, [0., 0., 172., 152.], 0., 0.6);
    s.with_finish(Finish::Plaster, |s| {
        let deep = PAIRS as f32 * (2. * UNIT + STREET);
        for pair in 0..PAIRS {
            for row in 0..2 {
                for i in 0..LONG {
                    let x = (i as f32 - 0.5 * (LONG - 1) as f32) * UNIT;
                    let z = -0.5 * deep
                        + pair as f32 * (2. * UNIT + STREET)
                        + (row as f32 + 0.5) * UNIT
                        + 14.;
                    let door = if row == 0 { -1. } else { 1. };
                    house(s, Vec2::new(x, z), door, whole, pair * 16 + row * 8 + i);
                }
            }
        }
        rampart(s, whole);
    });
    // Streets paved with square bricks, a drain down the middle.
    s.with_finish(Finish::Brick, |s| {
        for k in 0..=PAIRS {
            let z = (k as f32 - 0.5 * PAIRS as f32) * (2. * UNIT + STREET) - 0.5 * STREET + 14.;
            s.block([176, 128, 92], [0., z, 156., STREET], 0., 0.64);
            s.block(DARK, [0., z, 150., 0.3], 0.3, 0.66);
        }
    });
    if s.phase == Some("roofed") {
        shed(s);
    }
}

/// A square house: a hall or a court in the middle, and rooms on two sides of it.
fn house(s: &mut Site, p: Vec2, door: f32, whole: bool, seed: usize) {
    let at = [p.x, p.y, UNIT - 0.1, UNIT - 0.1];
    if whole {
        let h = 4.4 + 0.5 * spread(seed);
        if !s.near() {
            s.block(PLASTER, at, 0.3, h);
            return;
        }
        s.room(
            PLASTER,
            at,
            4.9,
            [0.3, h],
            [
                [0., 0.],
                [0., 0.],
                if door < 0. { [2., 2.6] } else { [0., 0.] },
                if door > 0. { [2., 2.6] } else { [0., 0.] },
            ],
        );
        for side in [-1., 1.] {
            s.block(
                ROOF,
                [p.x + side * 6.2, p.y, 4.6, UNIT - 1.],
                h - 0.05,
                h + 0.25,
            );
        }
        if spread(seed + 5) > 0.4 {
            // Half of them roof the middle too, higher, with light from the sides.
            s.block(PLASTER, [p.x, p.y, 8., 8.], 0.3, h + 1.5);
            s.block(ROOF, [p.x, p.y, 8.4, 8.4], h + 1.5, h + 1.9);
        }
        return;
    }
    let mean = 1.5;
    for side in [-1., 1.] {
        s.broken(MUD, [p.x + side * 8., p.y, 1.4, UNIT], 0.3, mean);
        s.broken(MUD, [p.x + side * 4., p.y, 1.1, UNIT - 3.], 0.3, 0.8 * mean);
        s.broken(MUD, [p.x + side * 4.7, p.y + door * 8., 7., 1.4], 0.3, mean);
        if s.near() {
            s.broken(MUD, [p.x + side * 6., p.y + 2.6, 3.4, 0.9], 0.3, 0.7 * mean);
        }
    }
    s.broken(MUD, [p.x, p.y - door * 8., UNIT, 1.4], 0.3, mean);
}

/// The town wall along one side, with towers.
fn rampart(s: &mut Site, whole: bool) {
    let z = -69.;
    if whole {
        s.block(PLASTER, [0., z, 168., 9.], 0., 9.);
        s.teeth(PLASTER, [0., z, 168., 9.], 9., 3.);
    } else {
        s.broken(MUD, [0., z, 168., 9.], 0.3, 3.);
    }
    for i in 0..5 {
        let x = -72. + 36. * i as f32;
        if whole {
            s.block(PLASTER, [x, z + 0.8, 9., 12.], 0., 11.);
            s.teeth(PLASTER, [x, z + 0.8, 9., 12.], 11., 2.6);
        } else {
            s.taper(
                MUD,
                [x, z + 0.8, 9., 12.],
                0.3,
                3. + 2. * spread(i),
                [7., 9.],
            );
        }
    }
}

/// One long shed keeps the rain off part of the digs.
fn shed(s: &mut Site) {
    const PANEL: Colour = [214, 206, 188];
    for i in 0..7 {
        for z in [-18., 22.] {
            let p = Vec2::new(-46. + 15. * i as f32, z);
            s.beam(METAL, point(p, 0.3), point(p, 6.4), 0.16);
        }
    }
    for side in [-1., 1.] {
        let mid = 2. + side * 10.6;
        let (a, b) = (
            [
                Vec3::new(-49., 6.2, 2. + side * 21.4),
                Vec3::new(47., 6.2, 2. + side * 21.4),
            ],
            [Vec3::new(47., 9.6, 2.), Vec3::new(-49., 9.6, 2.)],
        );
        let quad = [a[0], a[1], b[0], b[1]];
        face(s.m.part(PANEL), &quad, Vec3::Y);
        face(
            s.m.part(PANEL),
            &quad.map(|p| p - Vec3::Y * 0.15),
            Vec3::NEG_Y,
        );
        s.m.collide(Vec3::new(-1., 7.9, mid), Vec3::new(96., 3.4, 21.2));
    }
}
