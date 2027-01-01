//! Vauréal Falls, on Anticosti: 76 m, off the end of a grey bookshelf. `+z` is the way it falls, and the
//! river goes off to `-x`.
use super::*;

const STONE: Colour = [152, 152, 144];
const LIP: f32 = 76.;

pub(super) fn falls(s: &mut Site) {
    let phase = s.phase.unwrap_or("walk");
    // The bowl, cut out of the flat top, and the canyon that leaves it.
    let inside = |p: Vec2| {
        let bowl = (p - Vec2::new(0., 34.)).length() - 46.;
        let d = (p.y - 52. - 7. * (0.04 * p.x).sin()).abs() - 26.;
        let run = if p.x < 0. { d } else { 1e3 };
        bowl.min(run) + 2.6 * (0.23 * p.x).sin() + 2. * (0.27 * p.y).sin()
    };
    let river = |p: Vec2| p.y < -4. && (p.x - 5. * (0.05 * p.y).sin()).abs() < 9.;
    let high = |p: Vec2| {
        let t = ease(0., 7., inside(p));
        let top = LIP + 2. + if river(p) { -2.6 } else { 0. };
        2. + (top - 2.) * t
    };
    ground(s, [185., 165.], [112, 100], high, |p, y, _| {
        if river(p) {
            [118, 148, 150]
        } else if y > LIP - 1. {
            [92, 122, 78]
        } else if y < 3. {
            [166, 164, 152]
        } else {
            // Pages.
            layer(
                &[STONE, tone(STONE, -20), tone(STONE, 12), tone(STONE, -8)],
                y,
                4.6,
            )
        }
    });
    let pool: Vec<Vec2> = shore([22., 17.], 8)
        .iter()
        .map(|p| *p + Vec2::new(-2., 24.))
        .collect();
    s.polygon([92, 152, 146], &pool, 1., 3.4);
    s.block([102, 156, 150], [-68., 48., 122., 9.], 1., 3.2);
    s.waterfall(crate::world::falls::Fall {
        lip: Vec3::new(0., LIP + 0.4, -9.4),
        out: Vec2::Y,
        wide: 14.,
        drop: LIP - 3.,
        throw: 16.,
    });
    for i in 0..s.steps(120, 62, 24) {
        let a = Vec2::from_angle(TAU * odd(i));
        let p = a * Vec2::new(140., 124.) * odd(i + 160).sqrt();
        if inside(p) > 12. && !river(p * Vec2::new(0.6, 1.)) && p.y < 118. {
            fir(s, p, LIP + 1.6, 8. + 6. * odd(i + 320));
        }
    }
    for i in 0..s.steps(24, 13, 6) {
        let v = Vec2::new(-100. + 120. * odd(i + 7), 30. + 40. * odd(i + 47));
        if inside(v) < -6. {
            s.boulder(STONE, v, 2.4, 0.7 + 1.5 * odd(i + 87));
        }
    }
    match phase {
        "deer" => {
            // A man who made chocolate bought the whole island. He thought it needed deer.
            for i in 0..7 {
                let p = Vec2::new(-34. + 9. * i as f32, -44. - 6. * odd(i + 3));
                deer(s, p, 2. * odd(i + 30), LIP + 2.6);
            }
            folk(s, &[(40., -24.), (43., -26.)], LIP + 2.6);
        }
        "walk" => {
            for (x, z, turn) in [(-40., 66., 0.4), (-46., 60., 2.)] {
                deer(s, Vec2::new(x, z), turn, 3.2);
            }
            s.block([158, 126, 92], [66., 34., 9., 7.], LIP + 1., LIP + 3.);
            for (x, z) in [(61.8, 31.), (61.8, 34.), (61.8, 37.)] {
                s.block(OAK, [x, z, 0.2, 0.2], LIP + 2.8, LIP + 4.2);
            }
            s.rod(
                OAK,
                Vec3::new(61.8, LIP + 4.1, 30.8),
                Vec3::new(61.8, LIP + 4.1, 37.2),
                0.09,
            );
            folk(s, &[(63.4, 33.), (64., 36.)], LIP + 3.);
            folk(s, &[(-22., 40.), (-26., 42.), (-60., 60.)], 3.2);
        }
        _ => {}
    }
}

fn deer(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [166, 116, 78];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 1.3, 0.45], lo + 0.7, lo + 1.2);
        for (x, z) in [(-0.5, -0.15), (0.5, -0.15), (0.5, 0.15), (-0.5, 0.15)] {
            s.block(c, [x, z, 0.1, 0.1], lo - 0.2, lo + 0.8);
        }
        s.beam(
            c,
            Vec3::new(0.55, lo + 1.1, 0.),
            Vec3::new(0.85, lo + 1.7, 0.),
            0.11,
        );
        s.block(c, [1., 0., 0.4, 0.2], lo + 1.6, lo + 1.84);
        s.block(LIME, [-0.68, 0., 0.1, 0.2], lo + 0.9, lo + 1.2);
        for z in [-1., 1.] {
            s.rod(
                BONE,
                Vec3::new(0.9, lo + 1.8, 0.06 * z),
                Vec3::new(0.8, lo + 2.3, 0.35 * z),
                0.03,
            );
        }
    });
}
