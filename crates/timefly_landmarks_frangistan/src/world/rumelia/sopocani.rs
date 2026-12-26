//! Sopoćani, King Uroš's burial church, white and high-shouldered, with a tower at its door. It
//! stood without a roof for more than two hundred years, and its painted saints looked at the sky.
//!
//! `+x` is east, the altar's end, `+z` south.
use super::*;

const PLASTER: Colour = [226, 212, 182];
const BARE: Colour = [178, 164, 138];
const TILE_RED: Colour = [160, 90, 66];

pub(super) fn monastery(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let ruin = stage == "ruin";
    let c = if ruin { BARE } else { PLASTER };
    s.block(GRASS, [0., 0., 58., 44.], 0., LOW);
    let x = 3.;
    // The nave, with chapels down its sides that make it look like a church of three aisles.
    let hi = if ruin { 9. } else { 12. };
    if ruin {
        s.room(
            c,
            [x, 0., 24., 8.],
            1.1,
            [0., hi],
            [[2., 3.], [0.; 2], [0.; 2], [0.; 2]],
        );
        s.room(
            c,
            [x, 0., 24., 15.4],
            1.,
            [0., 4.6],
            [[2., 3.], [0.; 2], [0.; 2], [0.; 2]],
        );
        for i in 0..9 {
            let u = x - 12. + 3. * i as f32;
            let h = 3. * spread(i * 3);
            s.block(c, [u, 3.45, 2.6, 1.1], hi, hi + h);
            s.block(c, [u + 0.6, -3.45, 2.4, 1.1], hi, hi + 2.4 * spread(i * 5));
            s.block(
                RUBBLE,
                [u, 4. - 8. * spread(i * 7), 2., 1.6],
                0.,
                LOW + 1. * spread(i) + 0.2,
            );
        }
        // What is left of the painted walls.
        for z in [-1., 1.] {
            let at = Vec3::new(x, 2.4, z * 2.86);
            pane(s, [94, 118, 142], at, Vec2::NEG_Y * z, [14., 4.6]);
        }
    } else {
        s.block(c, [x, 0., 24., 8.], 0., hi);
        saddle(s, TILE_RED, [x, 0., 24., 8.], hi, 2.6);
        s.block(c, [x, 0., 24., 15.4], 0., 6.4);
        for z in [-5.8, 5.8] {
            s.taper(TILE_RED, [x, z, 24.6, 4.2], 6.4, 8.4, [24.6, 0.6]);
        }
        s.block(c, [x + 4., 0., 6.6, 8.6], hi, hi + 2.8);
        lantern(
            s,
            c,
            TILE_RED,
            Vec2::new(x + 4., 0.),
            [2.7, hi + 2.6, hi + 7., hi + 9.6],
        );
        cross(s, Vec2::new(x + 4., 0.), hi + 9.5, 1.3);
    }
    apse(
        s,
        c,
        if ruin { BARE } else { TILE_RED },
        Vec2::new(x + 12., 0.),
        [3., hi - 2.4],
    );
    lights(s, x, ruin);
    if stage != "royal" {
        tower(s, ruin);
    }
    walls(s, ruin);
}

fn lights(s: &mut Site, x: f32, ruin: bool) {
    if !s.near() {
        return;
    }
    for z in [-1., 1.] {
        for i in 0..5 {
            let u = x - 9.6 + 4.8 * i as f32;
            pane(
                s,
                NIGHT,
                Vec3::new(u, 2.8, 7.76 * z),
                Vec2::Y * z,
                [0.7, 1.5],
            );
            if !ruin {
                s.panel(NIGHT, Vec2::new(u, 4.05 * z), Vec2::Y * z, [1., 2.2], 8.6);
            }
        }
    }
    s.panel(NIGHT, Vec2::new(x + 14.96, 0.), Vec2::X, [0.9, 2.6], 3.);
}

/// The open porch and the tower that Emperor Dušan's time put before the door.
fn tower(s: &mut Site, ruin: bool) {
    let c = if ruin { BARE } else { PLASTER };
    let x = -16.;
    for z in [-1., 1.] {
        for i in 0..3 {
            let u = -11. - 3.6 * i as f32;
            s.bay(
                c,
                Vec2::new(u, 5.6 * z),
                0.,
                [2.4, 3.6, 5.],
                [1.2, 1.],
                false,
            );
        }
    }
    let h = if ruin { 13. } else { 18.6 };
    for z in [-1., 1.] {
        s.block(c, [x - 2., 2.2 * z, 5.4, 1.2], 0., 5.4);
    }
    s.block(c, [x - 2., 0., 5.4, 5.6], 5.4, h);
    for (k, y) in [7.4, 11., 14.6].into_iter().enumerate() {
        if ruin && k == 2 {
            continue;
        }
        for out in WAYS {
            for u in [-0.8, 0.8] {
                let half = if out.x == 0. { 2.8 } else { 2.7 };
                let q = Vec2::new(x - 2., 0.) + out * half + out.perp() * u;
                s.panel(NIGHT, q, out, [0.9, 2.], y);
            }
        }
    }
    if !ruin {
        s.taper(TILE_RED, [x - 2., 0., 6.2, 6.4], h, h + 3.6, [0.1, 0.1]);
        cross(s, Vec2::new(x - 2., 0.), h + 3.5, 1.2);
    }
}

/// Low walls of the houses that stood round the church.
fn walls(s: &mut Site, ruin: bool) {
    for i in 0..s.steps(16, 12, 8) {
        let way = radial(i, 16);
        let p = way * Vec2::new(26., 19.);
        let h = if ruin { 0.4 } else { 0.9 } + 0.8 * spread(i * 3);
        s.placed(p, way.to_angle() + 0.5 * PI, |s| {
            s.block(RUBBLE, [0., 0., 6.4, 0.8], 0., LOW + h);
        });
    }
}
