//! The Rotunda in Thessaloniki: a drum of brick with walls six metres thick, made for the emperor
//! Galerius about 306, a church from about 400 and a mosque from 1590. `+x` is where the apse is.
use super::*;

const R: f32 = 18.5;

pub(super) fn drum_of_galerius(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(FLAGS, [2., 0., 70., 64.], 0., LOW);
    s.with_finish(Finish::Brick, |s| {
        body(s, phase == "first");
        if phase != "first" {
            // The church's altar has a deep room of its own, held up by two leaning walls.
            s.block(BRICKS, [21.4, 0., 11., 14.], 0., 13.6);
            s.post(BRICKS, Vec2::new(26.9, 0.), &[(6.6, 0.), (6.6, 13.6)], 12);
            for side in [-1., 1.] {
                s.taper(BRICKS, [20., side * 11.6, 12., 2.4], 0., 13., [6., 2.4]);
            }
        }
    });
    if phase != "first" {
        s.taper(TILES, [20., 0., 14.6, 15.4], 13.5, 17., [12., 0.4]);
        s.steep(TILES, Vec2::new(26.9, 0.), [7.3, 13.5, 17.], 12);
        for a in [-0.7, 0., 0.7_f32] {
            let v = Vec2::from_angle(a);
            let at = Vec2::new(26.9, 0.) + v * 6.5;
            s.light(PANE, point(at, 3.6), v, [1.5, 4.6], false);
        }
    }
    match phase {
        "church" => walk(s),
        "now" => minaret_of_1590(s),
        _ => {}
    }
}

fn body(s: &mut Site, new: bool) {
    let p = Vec2::ZERO;
    s.post(BRICKS, p, &[(R, 0.), (R, 15.4)], 32);
    s.post(STONE, p, &[(R + 0.4, 14.8), (R + 0.4, 15.4)], 32);
    s.post(BRICKS, p, &[(R - 2.6, 15.4), (R - 2.6, 22.6)], 32);
    s.post(STONE, p, &[(R - 2.2, 22.), (R - 2.2, 22.6)], 32);
    // From outside the dome is a low cone of tiles, with a round hole at first.
    let hole = if new { 1.8 } else { 0.4 };
    s.post(TILES, p, &[(R + 0.2, 15.4), (R - 2.6, 17.4)], 32);
    s.post(TILES, p, &[(R - 1.8, 22.6), (hole, 29.8)], 32);
    if new {
        s.post(DARK, p, &[(1.7, 29.4), (0.05, 29.86)], 16);
    } else {
        s.post(STONE, p, &[(0.7, 29.4), (0.7, 30.2), (0.1, 30.8)], 8);
    }
    for i in 0..8 {
        let a = std::f32::consts::FRAC_PI_4 * i as f32;
        let v = Vec2::from_angle(a);
        // One tall window over each of the eight niches, and a small one between.
        if i > 0 || new {
            let at = v * (R - 0.02);
            s.light(DARK, point(at, 6.6), v, [3., 6.6], false);
        }
        let v = Vec2::from_angle(a + 0.5 * std::f32::consts::FRAC_PI_4);
        s.light(DARK, point(v * (R - 2.6), 18.2), v, [1.5, 2.6], false);
    }
    for i in [2, 4] {
        // Doors on the south side for the emperor, and then on the west for the church.
        let v = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32);
        s.light(STONE, point(v * (R + 0.02), LOW), v, [3.4, 5.4], false);
        s.light(OAK, point(v * (R + 0.08), LOW), v, [2.4, 4.6], false);
    }
}

/// The walk that ran round it while it was a church, until an earthquake.
fn walk(s: &mut Site) {
    let r = R + 9.4;
    s.with_finish(Finish::Brick, |s| {
        for i in 0..28 {
            let step = std::f32::consts::TAU / 32.;
            let a = step * (i as f32 + 2.);
            let [p, q] = [a, a + step].map(|a| r * Vec2::from_angle(a));
            s.strip(BRICKS, [p, q], [0., 7.], 1.2);
            let [ip, iq] = [a, a + step].map(|a| (R - 0.4) * Vec2::from_angle(a));
            let v = Vec2::from_angle(a + 0.5 * step);
            let part = s.m.part(TILES);
            let rim = 1.03;
            let high = 11.6;
            face(
                part,
                &[
                    point(p * rim, 6.9),
                    point(q * rim, 6.9),
                    point(iq, high),
                    point(ip, high),
                ],
                point(v, 3.),
            );
            s.light(
                PANE,
                point(v * (r * 0.996 + 0.62), 2.6),
                v,
                [2.2, 3.4],
                false,
            );
        }
        s.block(BRICKS, [-r - 3., 0., 7., 16.], 0., 7.6);
    });
    s.taper(TILES, [-r - 3., 0., 8., 17.], 7.5, 10., [0.4, 14.]);
    for u in [-4.6, 0., 4.6] {
        s.light(
            OAK,
            Vec3::new(-r - 6.55, LOW, u),
            Vec2::NEG_X,
            [2.4, 4.4],
            false,
        );
    }
}

fn minaret_of_1590(s: &mut Site) {
    let p = Vec2::new(-18.6, -15.);
    s.block(STONE, [p.x, p.y, 4.4, 4.4], 0., 7.);
    s.post(STONE, p, &[(2.2, 7.), (1.5, 9.4), (1.5, 27.)], 14);
    s.post(STONE, p, &[(1.5, 26.), (2.3, 27.6), (2.3, 28.7)], 14);
    s.post(STONE, p, &[(1.15, 28.), (1.15, 34.)], 14);
    // Its pointed cap fell long ago.
    s.post(STONE, p, &[(1.3, 33.6), (1.3, 34.), (0.2, 34.5)], 14);
    s.light(
        DARK,
        Vec3::new(p.x, 28.8, p.y + 1.16),
        Vec2::Y,
        [0.8, 1.9],
        false,
    );
    // The fountain for washing, with a roof on eight posts.
    let q = Vec2::new(-24., 13.);
    s.post(LIME, q, &[(1.6, 0.), (1.6, 1.6)], 8);
    for i in 0..8 {
        let a = std::f32::consts::FRAC_PI_4 * i as f32;
        s.post(
            LIME,
            q + 2.8 * Vec2::from_angle(a),
            &[(0.18, 0.), (0.18, 3.6)],
            6,
        );
    }
    s.steep(LEAD, q, [3.6, 3.5, 5.4], 8);
}
