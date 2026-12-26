//! Nachi, the tallest single drop of water in Japan: 133 metres, thirteen across at the top, and a
//! god. Its shrine has no hall, because you can see the god from the gate. `+z` is the way the
//! falls look, to the south-east.
use super::super::falls::Fall;
use super::*;
use crate::sculpt::carve;

const HALF: Vec2 = Vec2::new(72., 92.);
/// The top of the falls, over the pool.
const RIM: f32 = 134.6;
const POOL: f32 = 1.6;
/// How far back the lip is.
const LIP: f32 = -34.;
const BASIN: Vec2 = Vec2::new(0., -14.);
const ROCK: Colour = [128, 122, 114];
const DAMP: Colour = [92, 90, 86];
const MOSS: Colour = [90, 104, 62];
const WATER: Colour = [70, 128, 122];
/// The terrace with the gate, and the one in red wood beside it.
const TERRACE: f32 = 7.;

/// Slow waves with no straight lines in them, between -1 and 1.
fn waves(p: Vec2) -> f32 {
    0.6 * (0.9 * p.x + 1.3 * (0.6 * p.y).sin()).sin() + 0.4 * (1.7 * p.y - 0.8 * p.x + 0.7).sin()
}

/// The height of the mountain round the falls.
fn brow(q: Vec2) -> f32 {
    let rough = 1. - eased(0.75, 0.95, (q.abs() / HALF).max_element());
    let down = 118. * eased(-34., 88., q.y);
    RIM + 0.8 - down + 3. * rough * waves(q * 0.09)
}

/// The cliff: a hollow with a flat back wall of upright columns, a notch for the river, and a
/// valley that goes away to the front.
fn cliff(p: Vec3) -> f32 {
    let q = p.xz();
    let land = (p.y - brow(q)) * 0.8;
    // Columns split from top to bottom, and a few ledges.
    let columns = 1.1 * waves(Vec2::new(0.42 * q.x, 0.3 * q.y)) + 0.5 * (1.3 * q.x).sin();
    let ledges = 0.8 * (0.21 * p.y + 1.4 * waves(q * 0.04)).sin();
    let wall = LIP + 3. - 0.02 * p.y + columns + ledges + 0.013 * q.x * q.x;
    let wide = 21. + 0.12 * p.y + 0.36 * (q.y - LIP).max(0.) + 2.4 * waves(q.yx() * 0.07);
    let pit = (q.x.abs() - wide).max(wall - q.y);
    let notch = (q.x.abs() - 7.)
        .max(LIP + 9. - q.y - 60.)
        .max(q.y - LIP - 8.);
    let notch = notch.max(RIM - 2.2 - p.y);
    let dry = q.distance(BASIN) - 10.;
    let rise = 5. * eased(8., 40., q.y) * eased(5., 16., q.x.abs());
    let floor = 0.4 + (2.4 + rise + 0.8 * waves(q * 0.15)) * eased(-1., 7., dry);
    let bowl = (q.distance(BASIN) - 10.).max(POOL - p.y);
    carve(carve(land, pit, 2.5), notch.min(bowl), 1.).min(0.9 * (p.y - floor))
}

pub(super) fn falls(s: &mut Site) {
    let cell = [3.4, 5.4, 10.][s.steps(0, 1, 2)];
    s.block(DAMP, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    s.rock_skin(
        cliff,
        [point(-HALF, -3.), point(HALF, RIM + 7.)],
        cell,
        [DAMP, ROCK, [146, 138, 126]],
        Some((6., MOSS)),
    );
    s.solid_rock(HALF, RIM + 5., 5., cliff);
    let n = s.steps(28, 18, 10);
    s.post(WATER, BASIN, &[(12., 0.4), (12., POOL), (0., POOL)], n);
    let stream = [0., 0.5 * (LIP - HALF.y) - 2., 13., HALF.y + LIP - 4.];
    s.block(WATER, stream, RIM - 3., RIM - 0.8);
    s.block(
        WATER,
        [0., 0.5 * (HALF.y - 6.), 6., HALF.y + 2.],
        0.,
        LOW + 0.5,
    );
    // Three streams leave the lip side by side, and are one before they land.
    for (x, wide, drop) in [(-4.2, 3.4, 1.), (0., 4.2, 1.), (4.4, 3.2, 1.)] {
        s.waterfall(Fall {
            lip: Vec3::new(x, RIM - 0.9, LIP + 8.),
            out: Vec2::Y,
            wide: wide + 1.4,
            drop: drop * (RIM - 0.9 - POOL),
            throw: 11.,
        });
    }
    for i in 0..s.steps(70, 40, 16) {
        let t = spread(i * 3 + 1);
        let p = Vec2::new(30. * (spread(i * 7 + 2) - 0.5), -6. + 80. * t);
        let far = p.distance(BASIN) > 13. && (p.y < 36. || p.x.abs() < 9.);
        if far && cliff(point(p, 9.)) > 2. {
            s.boulder([150, 144, 132], p, 1.6, 0.9 + 2.6 * spread(i * 5 + 1));
        }
    }
    let shrine = s.phase == Some("now");
    s.cedars(HALF - 6., 330, [16., 27.], |p| {
        let y = brow(p);
        let clear = p.x.abs() > 9. || p.y > LIP;
        let court = shrine && p.distance(Vec2::new(-20., 62.)) < 21.;
        (clear && !court && cliff(point(p, y - 7.)) < -2.5).then_some(y - 0.6)
    });
    if shrine {
        gate(s);
    }
}

/// The gate to look through, and a rope across the lip that is made new twice a year.
fn gate(s: &mut Site) {
    let straw = [226, 212, 168];
    let (a, b) = (
        Vec3::new(-9.5, RIM + 0.9, LIP + 5.),
        Vec3::new(9.5, RIM + 0.9, LIP + 5.),
    );
    let sag = |t: f32| a.lerp(b, t) - Vec3::Y * 1.8 * (PI * t).sin().max(0.);
    let n = s.steps(10, 6, 3);
    for i in 0..n {
        let [u, v] = [i, i + 1].map(|k| k as f32 / n as f32);
        s.rod(straw, sag(u), sag(v), 0.22);
    }
    let y = LOW + TERRACE;
    let terrace = [-19., 62., 26., 22.];
    s.with_finish(Finish::Stone, |s| {
        s.taper(
            GRANITE,
            [terrace[0], terrace[1], 29., 25.],
            0.,
            y,
            [26., 22.],
        )
    });
    s.block(GRAVEL, terrace, y - 0.1, y + 0.06);
    s.placed(Vec2::new(-15., 54.5), 0., |s| {
        s.torii([[186, 180, 166]; 2], 5.4, [y, 5.8]);
        // The gold wand in front of it that stands for the falls.
        s.block(GRANITE, [0., -2.4, 1.2, 1.2], y, y + 1.);
        s.rod(
            GILT,
            Vec3::new(0., y + 1., -2.4),
            Vec3::new(0., y + 2.6, -2.4),
            0.06,
        );
        s.block(GILT, [0., -2.4, 0.7, 0.1], y + 1.9, y + 2.6);
    });
    for z in [66., 70.] {
        for x in [-24., -12.] {
            s.stone_lantern(Vec2::new(x, z), y, 2.3);
        }
    }
    // The stairs down from the road under the cedars.
    s.climb(
        GRANITE,
        Vec3::new(-20., y, 71.),
        Vec3::new(-20., y + 5., 86.),
        5.,
        0.,
    );
    // The red stage, closer in.
    let deck = [-15.5, 40., 8., 9.];
    let up = y + 2.4;
    s.posts(VERMILION, deck, [0.4, up], [2, 2], 0.42);
    s.block([176, 150, 116], [-15.5, 40., 9., 10.], up - 0.3, up);
    for v in [-1., 1.] {
        for h in [0.5, 1.] {
            s.block(
                VERMILION,
                [-15.5 + v * 4.4, 40., 0.14, 10.],
                up + h,
                up + h + 0.14,
            );
            if v < 0. {
                s.block(VERMILION, [-15.5, 35.1, 9., 0.14], up + h, up + h + 0.14);
            }
        }
    }
    s.climb(
        VERMILION,
        Vec3::new(-15.5, y, 52.),
        Vec3::new(-15.5, up, 45.),
        2.6,
        0.5,
    );
}
