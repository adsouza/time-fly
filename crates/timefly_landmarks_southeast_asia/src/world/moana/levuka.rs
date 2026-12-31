//! Sacred Heart, Levuka: a wooden church on a beach and a stone tower that tells the time twice. `+x` is the
//! altar and `-x` the street and the sea.
use super::*;

const CREAM: Colour = [240, 230, 200];
const BLUE: Colour = [112, 150, 172];
const IRON: Colour = [168, 82, 66];
const PANE: Colour = [70, 88, 98];

pub(super) fn church(s: &mut Site) {
    let phase = s.phase.unwrap_or("tower");
    let y = 1.;
    s.block([172, 164, 150], [0., 0., 20.4, 9.4], 0., y);
    for (x, z, l, w, h) in [(0., 0., 19.6, 8.4, 5.), (4.4, 0., 6., 14.6, 4.6)] {
        s.block(CREAM, [x, z, l, w], y - 0.1, y + h);
    }
    let roof = if phase == "wood" { THATCH } else { IRON };
    s.ridged(roof, [0., 0., 20.8, 9.8], y + 4.9, 4.2);
    s.placed(Vec2::new(4.4, 0.), 0.5 * PI, |s| {
        s.ridged(roof, [0., 0., 15.4, 7.2], y + 4.5, 3.2)
    });
    // Boards. From far off they're just cream.
    if s.near() {
        for k in 1..9 {
            for side in [-1., 1.] {
                s.block(
                    tone(CREAM, -18),
                    [-4.4, side * 4.2, 10.6, 0.1],
                    y + 0.5 * k as f32,
                    y + 0.5 * k as f32 + 0.07,
                );
            }
        }
    }
    for x in [-8., -5.6, -3.2, -0.8] {
        for side in [-1., 1.] {
            arch(
                s,
                Vec3::new(x, y + 1.2, side * 4.22),
                Vec2::new(0., side),
                [1., 2.6],
            );
        }
    }
    for side in [-1., 1.] {
        for x in [3.2, 5.6] {
            arch(
                s,
                Vec3::new(x, y + 1.2, side * 7.32),
                Vec2::new(0., side),
                [1., 2.6],
            );
        }
    }
    front(s, y);
    if phase != "wood" {
        tower(s, Vec2::new(-14.6, 6.2), phase == "neon");
        // Where the priests lived, until a very big wind.
        if phase == "tower" {
            s.block(CREAM, [6., 19., 17., 9.], 0., 6.4);
            s.hipped(IRON, [6., 19., 19., 11.], [6.3, 9.4]);
            for i in 0..6 {
                let x = -1.2 + 2.9 * i as f32;
                for lo in [1., 4.] {
                    pane(s, PANE, Vec3::new(x, lo, 14.48), Vec2::NEG_Y, [1.1, 1.7]);
                }
                s.block(LIME, [x + 1.4, 13., 0.2, 0.2], 0., 5.6);
            }
            s.block(IRON, [6., 13.6, 19., 2.2], 5.5, 5.75);
        }
    }
    for (x, z) in [(-19., -8.), (-17., -14.), (11., -13.), (15., 5.)] {
        palm(s, Vec2::new(x, z), 0., 10. + 3. * odd(x as usize));
    }
    folk(
        s,
        &[
            (-14., -1.),
            (-15., 1.),
            (-17., -3.),
            (-16., 2.4),
            (-9., -9.),
        ],
        0.,
    );
}

fn arch(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    pane(s, LIME, at - Vec3::Y * 0.12, out, [w + 0.36, h + 0.3]);
    pane(s, PANE, at + point(0.07 * out, 0.), out, [w, h]);
}

/// The front: a door, a round window and a cross.
fn front(s: &mut Site, y: f32) {
    let x = -9.84;
    s.block(CREAM, [-10., 0., 0.5, 8.8], 0., y + 5.);
    s.taper(CREAM, [-10., 0., 0.5, 9.4], y + 4.95, y + 9.7, [0.5, 0.1]);
    let at = |z: f32, h: f32| Vec3::new(x - 0.45, h, z);
    pane(s, BLUE, at(0., y), Vec2::NEG_X, [2.2, 3.4]);
    pane(
        s,
        tone(BLUE, -40),
        at(0., y) - Vec3::X * 0.06,
        Vec2::NEG_X,
        [0.12, 3.2],
    );
    for z in [-2.9, 2.9] {
        arch(s, at(z, y + 1.2), Vec2::NEG_X, [1., 2.6]);
    }
    s.medal(PANE, at(0., y + 5.8), Vec2::NEG_X, 0.9);
    s.stairs([-11.4, 0., 2.6, 4.], 0., y);
    s.block(LIME, [-10., 0., 0.18, 0.18], y + 9.6, y + 11.4);
    s.block(LIME, [-10., 0., 0.18, 1.1], y + 10.6, y + 10.8);
}

/// A square stone tower, twenty-four metres of it, and it isn't joined on to anything.
fn tower(s: &mut Site, p: Vec2, neon: bool) {
    let c = [150, 142, 128];
    s.placed(p, 0., |s| {
        s.block(c, [0., 0., 4.6, 4.6], 0., 1.2);
        s.block(c, [0., 0., 4., 4.], 1.1, 16.6);
        for y in [6., 11.2, 16.4] {
            s.block(LIME, [0., 0., 4.5, 4.5], y, y + 0.35);
        }
        for v in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            arch(s, point(2.02 * v, 7.4), v, [0.9, 2.4]);
            s.medal(LIME, point(2.03 * v, 14.2), v, 1.25);
            s.medal(DARK, point(2.09 * v, 14.2), v, 1.05);
            s.medal(LIME, point(2.14 * v, 14.2), v, 0.94);
            // Five past, or it's about to be.
            for (dy, dz) in [(0.62, 0.36), (0.2, -0.4)] {
                let a = point(2.24 * v, 14.2);
                s.rod(DARK, a, a + point(dz * v.perp(), dy), 0.05);
            }
            for q in [-0.8, 0.8] {
                pane(s, DARK, point(2.02 * v + q * v.perp(), 12.), v, [0.7, 1.]);
            }
        }
        s.taper(c, [0., 0., 4.2, 4.2], 16.7, 22.4, [0.5, 0.5]);
        let red = if neon { [236, 74, 66] } else { LIME };
        s.block(red, [0., 0., 0.24, 0.24], 22.2, 24.4);
        s.block(red, [0., 0., 0.24, 1.4], 23.4, 23.66);
    });
}
