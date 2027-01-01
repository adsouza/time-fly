//! St Procopius's at Třebíč: a monks' church from 1230 to 1260 that was a stable, a brewery and a barn
//! before it was a church again. `+x` is east.
use super::*;

const STONE: Colour = [178, 156, 124];
const PALE: Colour = [206, 188, 154];
const ROOF: Colour = [138, 82, 62];

pub(super) fn basilica(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [-44., 0., 12., 34.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        body(s, phase);
        apses(s);
        porch(s, phase);
        if phase != "barn" {
            towers(s, phase == "now");
        } else {
            stumps(s);
        }
    });
    for (x, z) in [(20., -26.), (0., -32.), (40., -20.), (42., 16.)] {
        tree(s, Vec2::new(x, z), 9., 0);
    }
}

fn body(s: &mut Site, phase: &str) {
    s.block(STONE, [-1., 0., 58., 11.], 0., 21.);
    s.block(STONE, [-1., 0., 58., 23.], 0., 11.);
    let roof = if phase == "barn" { OAK } else { ROOF };
    s.taper(roof, [-1., 0., 59., 12.6], 21., 30., [59., 0.3]);
    for side in [-1., 1.] {
        let out = Vec2::new(0., side);
        let [a, b] = [side * 12., side * 5.3];
        let quad = [
            Vec3::new(-30.4, 11., a),
            Vec3::new(28.4, 11., a),
            Vec3::new(28.4, 16., b),
            Vec3::new(-30.4, 16., b),
        ];
        face(s.m.part(roof), &quad, Vec3::new(0., 1., side * 0.5));
        s.block(PALE, [-1., side * 11.6, 58., 0.6], 10.2, 11.);
        s.block(PALE, [-1., side * 5.6, 58., 0.6], 20.2, 21.);
        let shut = phase == "barn";
        for u in bays(56., 8) {
            for (z, y, w, h) in [(11.54, 4., 1.6, 4.), (5.54, 16.6, 1.6, 3.)] {
                let at = Vec3::new(u - 1., y, side * z);
                s.light(PALE, at, out, [w + 0.7, h + 0.5], false);
                let c = if shut { OAK } else { PANE };
                s.light(c, at + Vec3::new(0., 0.2, side * 0.07), out, [w, h], false);
            }
            s.block(PALE, [u + 2.5, side * 11.9, 1.2, 1.2], 0., 9.6);
        }
        // Small round arches in a row hang under the edge of the roof.
        if s.near() {
            for u in bays(57., 38) {
                let at = Vec3::new(u - 1., 9., side * 11.56);
                s.light(PALE, at, out, [0.9, 1.1], false);
            }
        }
    }
}

/// The round east end, with an open gallery of little arches and round windows like flowers.
fn apses(s: &mut Site) {
    let n = s.steps(18, 14, 10);
    for (z, r, h) in [(-8.4, 3.2, 9.), (8.4, 3.2, 9.), (0., 5.4, 18.)] {
        let p = Vec2::new(28., z);
        s.post(STONE, p, &[(r, 0.), (r, h)], n);
        s.post(PALE, p, &[(r + 0.3, h - 0.7), (r + 0.4, h)], n);
        s.post(ROOF, p, &[(r + 0.6, h), (0.3, h + 0.8 * r)], n);
    }
    for i in 0..7 {
        let v = Vec2::from_angle(0.42 * (i as f32 - 3.));
        let p = Vec2::new(28., 0.) + v * 5.43;
        s.light(DARK, point(p, 14.4), v, [1.5, 2.4], false);
        if i % 3 == 0 {
            s.medal(PALE, point(p, 8.6), v, 1.7);
            s.medal(PANE, point(p + v * 0.07, 8.6), v, 1.3);
        }
        s.light(DARK, point(p, 1.8), v, [0.7, 1.4], false);
    }
}

/// The way in on the north, with a door as deep as a tunnel and plants carved all over it.
fn porch(s: &mut Site, phase: &str) {
    s.block(STONE, [-16.5, -16.6, 11., 10.], 0., 9.);
    s.taper(ROOF, [-16.5, -16.4, 11.8, 10.8], 9., 14., [0.3, 10.8]);
    let out = Vec2::NEG_Y;
    if phase == "barn" {
        s.square_pane(OAK, Vec3::new(-16.5, LOW, -21.64), out, [3.4, 3.8]);
        return;
    }
    for (k, c) in [PALE, STONE, PALE, STONE, OAK].into_iter().enumerate() {
        let k = k as f32;
        let at = Vec3::new(-16.5, LOW, -21.64 - 0.05 * k);
        s.light(c, at, out, [7.4 - 1.1 * k, 7.2 - 0.8 * k], false);
    }
}

/// Two west towers. František Maxmilián Kaňka gave them and the front their baroque dress.
fn towers(s: &mut Site, baroque: bool) {
    let x = -33.;
    let c = if baroque { PALE } else { STONE };
    s.block(c, [x + 0.4, 0., 9., 12.], 0., 23.);
    for z in [-8.4, 8.4] {
        let p = Vec2::new(x, z);
        s.block(c, [p.x, p.y, 9., 9.], 0., 29.);
        for y in [10., 20., 28.] {
            s.block(PALE, [p.x, p.y, 9.7, 9.7], y, y + 0.7);
        }
        s.louvres(p, 4.52, [2., 1.4, 22., 4.], false);
        if baroque {
            let n = s.steps(12, 10, 8);
            let cap = [
                (6.4, 28.7),
                (5.6, 31.),
                (3., 33.),
                (2.2, 34.),
                (2.2, 36.6),
                (2.8, 37.),
                (0.1, 41.),
            ];
            s.post(ROOF, p, &cap, n);
        } else {
            s.taper(ROOF, [p.x, p.y, 9.8, 9.8], 28.7, 40., [0.2, 0.2]);
        }
        cross(s, p, if baroque { 40.6 } else { 39.6 }, 1.6);
        s.light(
            PANE,
            Vec3::new(x - 4.55, 12., z),
            Vec2::NEG_X,
            [1.6, 4.],
            false,
        );
    }
    let at = Vec3::new(x - 4.2, LOW, 0.);
    s.light(PALE, at, Vec2::NEG_X, [4.4, 6.4], false);
    s.light(OAK, at - Vec3::X * 0.07, Vec2::NEG_X, [3., 5.], false);
    s.light(PANE, at + Vec3::Y * 9., Vec2::NEG_X, [3., 6.], false);
    if baroque {
        let gable = Vec3::new(x - 3.8, 23., 0.);
        curly(s, PALE, gable, Vec2::NEG_X, [6., 7.]);
        for z in [-5., 5.] {
            s.post(PALE, Vec2::new(x - 4.4, z), &[(0.6, 0.), (0.5, 22.)], 8);
        }
    }
}

/// After the siege of 1468: broken towers, and hay in the choir.
fn stumps(s: &mut Site) {
    for (z, h) in [(-8.4, 15.), (8.4, 19.)] {
        s.block(STONE, [-33., z, 9., 9.], 0., h);
        s.taper(STONE, [-34., z + 1., 6., 5.], h, h + 3., [2., 1.]);
        s.boulder(STONE, Vec2::new(-41., 0.6 * z), 0., 2.6);
    }
    s.block(STONE, [-32.6, 0., 9., 12.], 0., 14.);
    s.square_pane(OAK, Vec3::new(-37.16, LOW, 0.), Vec2::NEG_X, [4., 4.6]);
    for (x, z) in [(-42., 6.), (-41., -10.), (-44., -3.)] {
        s.post(
            [206, 176, 100],
            Vec2::new(x, z),
            &[(1.6, 0.), (1.9, 1.4), (0.3, 3.2)],
            8,
        );
    }
}
