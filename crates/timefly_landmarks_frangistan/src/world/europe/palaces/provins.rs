//! Caesar's Tower in Provins: square below and eight-sided above, with a round turret on each corner.
//! Nobody knows why it is called that; Caesar was dead for twelve hundred years.
use super::*;

const STONE: Colour = [204, 188, 154];
const OLD: Colour = [184, 168, 136];
const BROWN: Colour = [132, 88, 66];
/// The top of the mound.
const HILL: f32 = 6.;

pub(super) fn tower(s: &mut Site) {
    let late = s.phase != Some("built");
    s.post(
        TURF,
        Vec2::ZERO,
        &[(30., 0.), (24., 3.4), (19.5, HILL)],
        s.steps(24, 16, 10),
    );
    for (r, hi) in [(26., 2.4), (21.5, 4.6)] {
        s.m.collide(Vec3::new(0., 0.5 * hi, 0.), Vec3::new(1.5 * r, hi, 1.5 * r));
    }
    if late {
        // The English put a thick wall round its foot in the Hundred Years' War.
        let n = s.steps(28, 18, 10);
        s.ring(OLD, Vec2::ZERO, [16.6, 18.6], 3., HILL + 7.);
        for i in 0..if s.near() { n } else { 0 } {
            let v = radial(i, n) * 18.3;
            s.placed(v, radial(i, n).to_angle(), |s| {
                s.block(OLD, [0., 0., 0.7, 1.6], HILL + 7., HILL + 8.2)
            });
        }
    }
    s.with_finish(Finish::Stone, |s| keep(s));
    openings(s);
    if s.phase == Some("roofed") {
        s.post(BROWN, Vec2::ZERO, &[(8.6, 32.6), (0.5, 45.)], 8);
        s.post(BROWN, Vec2::ZERO, &[(1.1, 44.), (1.1, 46.4), (0., 49.)], 6);
        s.rod(IRON, Vec3::Y * 48.8, Vec3::Y * 51., 0.08);
    }
}

const IRON: Colour = [70, 70, 74];

fn keep(s: &mut Site) {
    // The square foot leans in; the middle is eight-sided.
    s.taper(
        OLD,
        [0., 0., 17.4, 17.4],
        HILL - 1.,
        HILL + 5.,
        [15.6, 15.6],
    );
    s.block(STONE, [0., 0., 15.6, 15.6], HILL + 5., 21.);
    s.placed(Vec2::ZERO, PI / 8., |s| {
        s.post(STONE, Vec2::ZERO, &[(8.2, 21.), (8., 32.)], 8);
        s.post(OLD, Vec2::ZERO, &[(8.7, 31.4), (8.7, 32.8)], 8);
    });
    for k in 0..4 {
        let out = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32));
        let p = out * 9.4;
        let n = s.steps(12, 9, 6);
        s.post(
            STONE,
            p,
            &[(2.5, HILL - 1.), (2.2, HILL + 4.), (2.2, 26.)],
            n,
        );
        let roof = s.phase == Some("roofed");
        s.post(
            if roof { BROWN } else { OLD },
            p,
            &[
                (2.5, 26.),
                (if roof { 0. } else { 2.5 }, if roof { 30.4 } else { 27.4 }),
            ],
            n,
        );
        // A half arch leans from the turret to the wall.
        s.fin(
            STONE,
            out * 7.2,
            out,
            &[Vec2::new(0., 27.6), Vec2::new(0., 24.), Vec2::new(1.2, 24.)],
            0.7,
        );
    }
    if s.phase != Some("roofed") {
        for k in 0..16 {
            if k % s.steps(2, 2, 4) == 0 {
                let v = radial(k, 16) * 8.;
                s.placed(v, radial(k, 16).to_angle(), |s| {
                    s.block(STONE, [0., 0., 0.8, 1.8], 32.8, 34.4)
                });
            }
        }
    }
}

fn openings(s: &mut Site) {
    for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
        s.light(DARK, point(out * 7.8, 14.), out, [1.2, 2.6], false);
        s.light(DARK, point(out * 7.8, 18.), out, [0.7, 1.8], false);
        for u in [-1.6, 1.6] {
            s.light(
                DARK,
                point(out * 7.66 + out.perp() * u, 25.6),
                out,
                [1.4, 3.8],
                false,
            );
        }
    }
    s.light(
        OAK,
        Vec3::new(0., HILL + 5.2, 7.85),
        Vec2::Y,
        [1.8, 3.2],
        false,
    );
}
