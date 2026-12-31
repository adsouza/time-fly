//! The belfry of Ghent, where the town kept its rights in a chest and a dragon on the roof to mind
//! them, and the hall of the cloth traders beside it. The top was built five times. `+z` is south-east.
use super::*;

const STONE: Colour = [192, 186, 172];
const PALE: Colour = [214, 206, 188];
const AT: Vec2 = Vec2::new(-15., -4.5);
const HALF: f32 = 5.6;
const DRAGON: Colour = [206, 164, 70];

pub(super) fn belfry(s: &mut Site) {
    let phase = s.phase;
    s.block(COBBLES, [0., 0., 48., 32.], 0., LOW);
    s.with_finish(Finish::Stone, |s| {
        shaft(s);
        if phase != Some("dragon") {
            hall(s, phase == Some("now"));
        }
        match phase {
            Some("dragon" | "hall") => wooden_top(s),
            Some("iron") => {
                s.post(STONE, AT, &[(4.4, 66.), (4.2, 74.)], 8);
                iron_top(s);
            }
            _ => stone_top(s),
        }
    });
    let top = match phase {
        Some("dragon" | "hall") => 86.,
        Some("iron") => 89.,
        _ => 91.4,
    };
    dragon(s, point(AT, top));
}

fn shaft(s: &mut Site) {
    let two = 2. * HALF;
    s.block(STONE, [AT.x, AT.y, two + 1., two + 1.], 0., 9.);
    s.block(STONE, [AT.x, AT.y, two, two], 9., 60.);
    s.block(PALE, [AT.x, AT.y, two + 1.2, two + 1.2], 58.6, 60.4);
    // The stair winds up inside one corner.
    s.post(
        STONE,
        AT + Vec2::new(-HALF, HALF),
        &[(2., 0.), (2., 62.)],
        s.steps(8, 8, 6),
    );
    for k in 0..4 {
        let v = Vec2::from_angle(PI * (0.25 + 0.5 * k as f32)) * HALF * 1.36;
        s.post(PALE, AT + v, &[(1.1, 56.), (1.1, 65.)], s.steps(8, 6, 5));
        s.steep(SLATE, AT + v, [1.3, 65., 71.], s.steps(8, 6, 5));
    }
    for out in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X] {
        for (y, h, w, n) in [(14., 7., 1.4, 2), (26., 8., 1.6, 2), (39., 15., 2.2, 2)] {
            for k in 0..n {
                let u = 2.4 * (2. * k as f32 - 1.);
                tracery(
                    s,
                    PALE,
                    point(AT + out * HALF + out.perp() * u, y),
                    out,
                    [w, h],
                );
            }
        }
        let clock = point(AT + out * (HALF + 0.7), 57.);
        s.medal([44, 48, 62], clock + Vec3::Y * 0.4, out, 1.9);
        s.medal(GOLD, clock + Vec3::Y * 0.4 + point(out * 0.1, 0.), out, 0.4);
    }
    s.light(
        OAK,
        point(AT + Vec2::Y * (HALF + 0.5), LOW),
        Vec2::Y,
        [2.4, 5.],
        true,
    );
}

fn hall(s: &mut Site, long: bool) {
    // Four bays were missing on the west side until 1903.
    let [a, b] = if long { [-9.4, 23.4] } else { [-9.4, 14.] };
    let (mid, l) = (0.5 * (a + b), b - a);
    let plan = [mid, 0., l, 20.];
    let (eaves, ridge) = (14., 28.);
    s.block(PALE, plan, 0., eaves);
    s.taper(SLATE, [mid, 0., l, 20.4], eaves, ridge, [l, 0.4]);
    for x in [a, b] {
        for k in 0..s.steps(7, 7, 4) {
            let n = s.steps(7, 7, 4) as f32;
            let t = k as f32 / n;
            let y = eaves + (ridge + 1. - eaves) * t;
            s.block(
                PALE,
                [x, 0., 1., 20.4 * (1. - t)],
                y,
                y + (ridge + 1. - eaves) / n,
            );
        }
    }
    let n = (l / if s.near() { 4.2 } else { 7. }) as usize;
    for side in [-1., 1.] {
        for i in 0..n {
            let x = a + l * (i as f32 + 0.5) / n as f32;
            let w = l / n as f32;
            for (y, h) in [(1.4, 4.4), (7., 5.6)] {
                tracery(
                    s,
                    STONE,
                    Vec3::new(x, y, side * 10.),
                    Vec2::new(0., side),
                    [0.5 * w, h],
                );
            }
            if s.near() {
                let x = x + 0.5 * w;
                s.block(STONE, [x, side * 10.4, 0.7, 1.4], 0., eaves - 1.);
                s.post(
                    STONE,
                    Vec2::new(x, side * 10.4),
                    &[(0.5, eaves - 1.), (0., eaves + 3.)],
                    4,
                );
                let z = side * 6.6;
                s.block(PALE, [x - 0.5 * w, z, 1.5, 2.], eaves + 2., eaves + 5.6);
                s.taper(
                    SLATE,
                    [x - 0.5 * w, z, 1.8, 2.4],
                    eaves + 5.6,
                    eaves + 8.,
                    [0.1, 2.4],
                );
            }
        }
    }
    for (y, h) in [(1.2, 5.), (7.4, 6.)] {
        for z in [-5.6, 0., 5.6] {
            tracery(s, STONE, Vec3::new(b + 0.5, y, z), Vec2::X, [2.2, h]);
        }
    }
}

/// The first top: boards and lead, like a tent.
fn wooden_top(s: &mut Site) {
    s.post([112, 84, 60], AT, &[(5., 60.), (4.6, 68.)], 8);
    s.steep(LEAD, AT, [5.6, 68., 85.6], 8);
}

/// The iron one of 1851, which nobody liked.
fn iron_top(s: &mut Site) {
    const IRON: Colour = [70, 70, 72];
    s.post(STONE, AT, &[(4.4, 60.), (4.4, 66.)], 8);
    s.steep(IRON, AT, [1.6, 74., 88.4], 6);
    for i in 0..8 {
        let v = radial(i, 8);
        s.beam(
            IRON,
            point(AT + v * 4.2, 74.),
            point(AT + v * 0.3, 88.),
            0.18,
        );
        s.steep(IRON, AT + v * 4.4, [0.5, 74., 78.], 4);
        for k in 1..s.steps(5, 3, 2) {
            let t = k as f32 / 5.;
            let at = |i: usize| point(AT + radial(i, 8) * (4.2 - 3.9 * t), 74. + 14. * t);
            s.rod(IRON, at(i), at(i + 1), 0.1);
        }
    }
}

/// The one of 1913, in stone, as a drawing of the fourteenth century has it.
fn stone_top(s: &mut Site) {
    s.post(PALE, AT, &[(4.6, 60.), (4.4, 70.)], 8);
    s.post(PALE, AT, &[(3.4, 70.), (3.2, 77.)], 8);
    s.steep(STONE, AT, [3.4, 77., 91.], 8);
    for i in 0..8 {
        let v = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        tracery(s, STONE, point(AT + v * 4.25, 61.4), v, [1.9, 7.4]);
        tracery(s, STONE, point(AT + v * 3.15, 70.8), v, [1.4, 5.]);
        let w = radial(i, 8);
        s.steep(PALE, AT + w * 4.6, [0.6, 69., 74.], 4);
    }
}

/// The gilt dragon that has turned with the wind since 1377.
fn dragon(s: &mut Site, at: Vec3) {
    let p = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    s.beam(DRAGON, at - Vec3::Y * 0.8, at + Vec3::Y * 0.9, 0.12);
    s.beam(DRAGON, p(-1.3, 1.2, 0.), p(1.1, 1.3, 0.), 0.36);
    s.beam(DRAGON, p(1., 1.3, 0.), p(1.8, 2.3, 0.), 0.22);
    s.beam(DRAGON, p(1.7, 2.3, 0.), p(2.5, 2.2, 0.), 0.2);
    s.beam(DRAGON, p(-1.2, 1.2, 0.), p(-2.6, 1.9, 0.), 0.14);
    for side in [-1., 1.] {
        let wing = [
            p(0.5, 1.5, 0.),
            p(-0.8, 1.5, 0.),
            p(-1.2, 2.9, side * 1.5),
            p(0.2, 3.1, side * 1.3),
        ];
        let part = s.m.part(DRAGON);
        face(part, &wing, Vec3::Z);
        face(part, &wing, Vec3::NEG_Z);
    }
}
