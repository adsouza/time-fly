//! La Compañía in Córdoba. It never got its plaster, so it's full of holes, and the pigeons think it's for
//! them. The roof's a boat. `-x` is the front.
use super::*;

const STONE: Colour = [176, 158, 132];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(PAVING, [-34., 0., 10., 32.], 0., 0.63);
    if phase == "begun" {
        for side in [-1., 1.] {
            s.broken(STONE, [0., 6.4 * side, 56., 2.4], 0., 6.);
        }
        s.broken(STONE, [28., 0., 2.4, 15.], 0., 7.);
        s.block(STONE, [-28., 0., 2.4, 15.], 0., 4.);
        // The shipbuilder's putting the ribs up. He's never done a church, but he says it's the same thing
        // the other way up.
        for i in 0..7 {
            rib(s, -8. + 5.4 * i as f32);
        }
        folk(s, &[(-34., 1.), (-35., 2.), (-14., 1.), (4., -2.)], 0.63);
        return;
    }
    s.block(STONE, [0., 0., 57., 14.], 0., 12.);
    for side in [-1., 1.] {
        s.block(STONE, [-4., 10. * side, 40., 7.], 0., 7.);
        s.block(TILES, [-4., 10.2 * side, 41., 7.8], 6.9, 7.6);
        s.block(STONE, [14., 10. * side, 11., 8.], 0., 12.);
        for i in 0..5 {
            sash(
                s,
                tone(STONE, 20),
                Vec3::new(-20. + 7. * i as f32, 8.8, 7.03 * side),
                Vec2::new(0., side),
                [1.2, 1.7],
            );
        }
    }
    s.ridged(TILES, [0., 0., 58., 15.6], 11.9, 4.4);
    s.placed(Vec2::new(14., 0.), 0.5 * PI, |s| {
        s.ridged(TILES, [0., 0., 29., 12.], 11.9, 3.8)
    });
    s.block(STONE, [14., 0., 9., 9.], 12., 17.);
    s.hipped(TILES, [14., 0., 10., 10.], [16.9, 20.]);
    front(s);
    if phase == "shut" {
        let f = -31.3;
        for y in [1.6, 3.2] {
            s.beam(OAK, Vec3::new(f, y, -2.2), Vec3::new(f, y + 0.4, 2.2), 0.16);
        }
        folk(s, &[(-35., 6.)], 0.63);
    } else {
        folk(
            s,
            &[(-34., 1.), (-35., 2.), (-36., -8.), (-33., 8.), (-37., 11.)],
            0.63,
        );
    }
    for i in 0..7 {
        let z = -9. + 3. * i as f32;
        s.boulder([120, 124, 134], Vec2::new(-29.6, 0.5 * z), 14.1, 0.2);
    }
}

fn rib(s: &mut Site, x: f32) {
    let n = s.steps(10, 8, 5);
    let at = |i: usize| {
        let t = PI * i as f32 / n as f32;
        Vec3::new(x, 6. + 7. * t.sin(), 6.4 * t.cos())
    };
    for i in 0..n {
        s.beam([168, 124, 82], at(i), at(i + 1), 0.24);
    }
}

fn front(s: &mut Site) {
    let x = -29.;
    let out = Vec2::NEG_X;
    s.block(STONE, [x, 0., 2.4, 14.], 0., 14.);
    s.block(tone(STONE, 18), [x, 0., 2.9, 14.4], 13.6, 14.2);
    for side in [-1., 1.] {
        let p = Vec2::new(x + 0.6, 9.4 * side);
        s.block(STONE, [p.x, p.y, 5.6, 5.6], 0., 15.);
        s.block(tone(STONE, 18), [p.x, p.y, 6.1, 6.1], 14.6, 15.2);
        s.block(STONE, [p.x, p.y, 5.2, 5.2], 15.2, 20.);
        for v in SIDES {
            s.light(DARK, point(p + 2.63 * v, 16.), v, [1.7, 3.1], false);
        }
        s.taper(STONE, [p.x, p.y, 5.4, 5.4], 20., 25.6, [0.3, 0.3]);
        cross(s, p, 25.4, 1.5);
    }
    let f = x - 1.23;
    for z in [-4.6, 0., 4.6] {
        arch(
            s,
            tone(STONE, 22),
            Vec3::new(f, 0.7, z),
            out,
            [
                if z == 0. { 2.8 } else { 1.7 },
                if z == 0. { 5. } else { 3.4 },
            ],
        );
        arch(
            s,
            tone(STONE, 22),
            Vec3::new(f, 8.4, 0.8 * z),
            out,
            [1.3, 2.2],
        );
    }
    // Holes, where the scaffolding was.
    for j in 0..s.steps(6, 3, 0) {
        for i in 0..9 {
            let z = -11.2 + 2.8 * i as f32;
            let g = if z.abs() > 6.7 { x - 2.23 } else { f };
            pane(
                s,
                DARK,
                Vec3::new(g, 2.2 + 2.1 * j as f32, z + 0.6 * (j % 2) as f32),
                out,
                [0.28, 0.28],
            );
        }
    }
}
