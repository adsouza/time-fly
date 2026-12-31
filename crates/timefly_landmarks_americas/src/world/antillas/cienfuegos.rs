//! The main square of Cienfuegos, which French people built in Cuba with a ruler. `+x` is north and `-z` west.
use super::*;

const BLUE_WALL: Colour = [146, 178, 204];
const STONE_PALE: Colour = [226, 216, 194];
const LAWN: Colour = [126, 160, 86];

pub(super) fn square(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let republic = matches!(phase, "arch" | "now");
    garden(s, republic);
    church(s);
    if republic {
        arch(s);
        theatre(s);
        s.placed(Vec2::new(-1., -1.), 0., |s| {
            s.block(PAVING, [0., 0., 7., 7.], 0., 1.);
            s.taper(LIME, [0., 0., 3.4, 3.4], 1., 4.6, [2., 2.]);
            s.figure(LIME, Vec2::ZERO, 4.6, 2.9);
        });
    }
    if phase == "now" {
        ferrer(s);
        bandstand(s, false);
    } else {
        bandstand(s, true);
    }
    folk(
        s,
        &[
            (4., 14.),
            (5., 15.),
            (-8., -30.),
            (2., -62.),
            (3., -60.),
            (10., 50.),
            (-14., 8.),
            (12., -20.),
        ],
        0.63,
    );
}

/// Paths, four lawns, benches and palms, with two lions at the east gate.
fn garden(s: &mut Site, republic: bool) {
    s.block(PAVING, [0., -1.5, 68., 165.], 0., 0.63);
    for (x, z, l, w) in [
        (-19., -44., 24., 58.),
        (19., -44., 24., 58.),
        (-19., 38., 24., 62.),
        (19., 38., 24., 62.),
    ] {
        s.block(LAWN, [x, z, l, w], 0.6, 0.76);
        for i in 0..4 {
            let c = z + (i as f32 - 1.5) * 0.24 * w;
            palm(
                s,
                Vec2::new(x + 9. * x.signum(), c),
                0.7,
                if republic { 11. + (i % 2) as f32 } else { 7. },
            );
            s.block(OAK, [x - 13.4 * x.signum(), c, 0.6, 2.2], 0.6, 1.1);
            if republic {
                s.rod(
                    DARK,
                    Vec3::new(x - 13.4 * x.signum(), 0.6, c + 3.),
                    Vec3::new(x - 13.4 * x.signum(), 4.4, c + 3.),
                    0.08,
                );
                s.dome_on(LIME, [x - 13.4 * x.signum(), c + 3.], 4.4, 0.3, 0.4);
            }
        }
    }
    for side in [-1., 1.] {
        let p = [5.4 * side, 78.];
        s.block(LIME, [p[0], p[1], 1.6, 3.2], 0.6, 2.4);
        s.block(LIME, [p[0], p[1], 0.8, 2.2], 2.4, 3.1);
        s.boulder(LIME, Vec2::new(p[0], p[1] + 1.1), 3.2, 0.6);
    }
}

/// The cathedral, with two red-capped towers that don't match because one's taller.
fn church(s: &mut Site) {
    let c = [[222, 204, 160], LIME];
    s.placed(Vec2::new(22.5, 108.), PI / 2., |s| {
        body(s, c, [0., 48.], [0., 15.], 9.);
        body(s, c, [0., 47.], [0., 7.4], 14.);
        dome(s, [c[0], TILES], Vec2::new(38., 0.), 5.2, [14.6, 2.4, 4.6]);
        s.block(c[0], [0.6, 0., 1.6, 18.], 0., 15.);
        cornice(s, LIME, [0.6, 0., 1.6, 18.], 15.);
        for z in [-6., 0., 6.] {
            s.light(
                LIME,
                Vec3::new(-0.25, 0.6, z),
                Vec2::NEG_X,
                [3.4, 6.8],
                false,
            );
            s.light(
                OAK,
                Vec3::new(-0.32, 0.6, z),
                Vec2::NEG_X,
                [2.4, 5.8],
                false,
            );
            s.light(
                PANE,
                Vec3::new(-0.32, 9., z),
                Vec2::NEG_X,
                [1.6, 3.6],
                false,
            );
        }
        for (z, tall, y) in [(-12.4, 9., 15.), (12.4, 6., 15.)] {
            Tower {
                at: Vec2::new(2.6, z),
                half: 3.2,
                foot: y,
                wall: c[0],
                trim: LIME,
                tiers: &[Tier(2.8, tall, 1)],
                bells: true,
                cap: ([176, 72, 62], 4.6),
            }
            .build(s);
        }
    });
}

/// The arch that the workers' clubs gave on the day the republic began.
fn arch(s: &mut Site) {
    let z = -81.6;
    for (x, l) in [(-4.4, 3.), (4.4, 3.)] {
        s.block(STONE_PALE, [x, z, l, 2.4], 0., 7.6);
    }
    s.arch_bay(STONE_PALE, [0., z, 5.8, 2.4], 4.6, 2.4, 7.6);
    cornice(s, LIME, [0., z, 11.8, 2.4], 7.5);
    s.block(STONE_PALE, [0., z, 8., 2.], 8.1, 10.);
    cornice(s, LIME, [0., z, 8., 2.], 10.);
    for side in [-1., 1.] {
        for x in [-5.2, -3.6, 3.6, 5.2] {
            s.post(
                LIME,
                Vec2::new(x, z + 1.5 * side),
                &[(0.4, 0.6), (0.3, 1.), (0.26, 7.), (0.42, 7.5)],
                8,
            );
        }
    }
}

/// The Tomás Terry theatre, with three gold pictures on its front.
fn theatre(s: &mut Site) {
    let c = [76., 26.5, 48., 32.];
    s.block([230, 206, 150], c, 0., 13.);
    s.ridged([140, 116, 98], [80., 26.5, 40., 29.], 13., 5.);
    cornice(s, LIME, c, 13.);
    let front = 51.95;
    for i in 0..5 {
        let z = 26.5 + 5.6 * (i as f32 - 2.);
        s.light(
            LIME,
            Vec3::new(front, 0.4, z),
            Vec2::NEG_X,
            [3.8, 6.2],
            false,
        );
        s.light(
            DARK,
            Vec3::new(front - 0.05, 0.4, z),
            Vec2::NEG_X,
            [2.8, 5.4],
            false,
        );
        s.light(
            LIME,
            Vec3::new(front, 7.2, z),
            Vec2::NEG_X,
            [2.6, 4.6],
            false,
        );
        s.light(
            PANE,
            Vec3::new(front - 0.05, 7.4, z),
            Vec2::NEG_X,
            [1.8, 4.],
            false,
        );
    }
    s.block([230, 206, 150], [53., 26.5, 2., 15.], 13., 16.4);
    cornice(s, LIME, [53., 26.5, 2., 15.], 16.4);
    for z in [21.6, 26.5, 31.4] {
        s.light(
            [206, 164, 70],
            Vec3::new(front, 13.7, z),
            Vec2::NEG_X,
            [3., 2.6],
            false,
        );
    }
}

/// The palace on the corner with a blue lookout and a stair that goes round and round.
fn ferrer(s: &mut Site) {
    let c = [-31.5, -118.5, 22., 38.];
    s.block(BLUE_WALL, c, 0., 11.);
    cornice(s, LIME, c, 11.);
    for i in 0..7 {
        let z = -134.4 + 5.3 * i as f32;
        for (y, h) in [(0.5, 4.2), (6.2, 3.8)] {
            s.light(
                LIME,
                Vec3::new(-20.46, y, z),
                Vec2::X,
                [2.9, h + 0.4],
                false,
            );
            s.light(PANE, Vec3::new(-20.4, y, z), Vec2::X, [2., h], false);
        }
    }
    let p = Vec2::new(-24., -103.);
    s.post(
        BLUE_WALL,
        p,
        &[(3., 11.), (3., 15.), (3.4, 15.2), (3.4, 15.6)],
        10,
    );
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * i as f32 / 8.);
        s.post(LIME, p + 2.4 * v, &[(0.2, 15.6), (0.2, 19.)], 6);
    }
    s.post(LIME, p, &[(2.9, 19.), (2.9, 19.6)], 10);
    s.dome_on([64, 104, 160], [p.x, p.y], 19.5, 2.6, 3.);
    s.post(LIME, p, &[(0.2, 22.4), (0.1, 24.4), (0., 24.5)], 5);
}

fn bandstand(s: &mut Site, wood: bool) {
    let p = if wood {
        Vec2::new(26., 12.)
    } else {
        Vec2::new(-22., -1.)
    };
    let [post, roof] = if wood {
        [OAK, THATCH]
    } else {
        [LIME, [176, 72, 62]]
    };
    s.post(PAVING, p, &[(4.2, 0.), (4.2, 1.5), (0., 1.5)], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let w = Vec2::from_angle(TAU * (i as f32 + 1.5) / 8.);
        s.post(post, p + 3.8 * v, &[(0.2, 1.5), (0.17, 5.)], 6);
        s.beam(post, point(p + 3.8 * v, 5.1), point(p + 3.8 * w, 5.1), 0.2);
        s.beam(post, point(p + 3.8 * v, 2.4), point(p + 3.8 * w, 2.4), 0.09);
    }
    if wood {
        s.post(roof, p, &[(4.8, 5.2), (0., 7.6)], 8);
    } else {
        s.post(post, p, &[(4.4, 5.2), (4.4, 5.7)], 8);
        s.dome_on(roof, [p.x, p.y], 5.6, 4., 3.2);
        s.post(post, p, &[(0.3, 8.7), (0., 10.)], 5);
    }
}
