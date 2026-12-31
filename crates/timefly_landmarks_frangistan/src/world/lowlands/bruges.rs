//! The belfry of Bruges over the cloth halls: two square storeys of brick, and since 1487 eight sides
//! on top. The spire burned twice, and after 1741 nobody built it again. `+z` looks at the market.
use super::*;

const WALL: Colour = [184, 142, 104];
const STONE: Colour = [206, 184, 146];
/// Half the halls' size and how wide their wings are.
const HALF: Vec2 = Vec2::new(21.6, 43.2);
const WING: f32 = 11.;
/// Half the tower's side, and its middle.
const SIDE: f32 = 6.8;
const AT: Vec2 = Vec2::new(0., 34.4);

pub(super) fn belfry(s: &mut Site) {
    let phase = s.phase;
    halls(s);
    s.with_finish(Finish::Brick, |s| {
        square_part(s);
        if phase == Some("square") {
            s.steep(SLATE, AT, [7.6, 55., 82.], 4);
            s.post(GOLD, AT, &[(0.3, 81.6), (0.4, 83.), (0., 84.)], 5);
            return;
        }
        eight_sides(s);
        if phase == Some("spire") {
            s.steep(SLATE, AT, [4.9, 81., 100.], 8);
            s.post(GOLD, AT, &[(0.3, 99.6), (0.5, 101.), (0., 102.4)], 6);
        }
    });
}

/// Four wings round a court. The way in runs under the tower.
fn halls(s: &mut Site) {
    s.block(COBBLES, [0., 0., 2. * HALF.x, 2. * HALF.y], 0., LOW);
    let (eaves, ridge) = (14.4, 21.);
    let wing = |s: &mut Site, plan: [f32; 4]| {
        s.with_finish(Finish::Brick, |s| s.block(WALL, plan, 0., eaves));
        let [x, z, l, w] = plan;
        let cap = if l > w { [l - 6., 0.3] } else { [0.3, w - 6.] };
        s.taper(TILES, [x, z, l + 0.6, w + 0.6], eaves, ridge, cap);
    };
    for side in [-1., 1.] {
        wing(s, [side * (HALF.x - 0.5 * WING), 0., WING, 2. * HALF.y]);
        // The front on both sides of the tower.
        s.block(WALL, [side * 8.7, HALF.y - 5.5, 4.4, 11.], 0., eaves);
        s.taper(
            TILES,
            [side * 8.7, HALF.y - 5.5, 4.8, 11.4],
            eaves,
            ridge - 1.,
            [4.8, 0.3],
        );
    }
    wing(s, [0., 5.5 - HALF.y, 2. * (HALF.x - WING), 11.]);
    let n = s.steps(5, 5, 3);
    for side in [-1., 1.] {
        for i in 0..n {
            let x = side * (9. + 11.2 * (i as f32 + 0.5) / n as f32);
            tracery(s, STONE, Vec3::new(x, 7.4, HALF.y), Vec2::Y, [1.4, 5.]);
            s.light(DARK, Vec3::new(x, 1.6, HALF.y), Vec2::Y, [1.2, 3.2], true);
        }
        let n = s.steps(18, 14, 7);
        for i in 0..n {
            let z = 2. * (HALF.y - 3.) * ((i as f32 + 0.5) / n as f32 - 0.5);
            let way = Vec2::new(side, 0.);
            tracery(s, STONE, Vec3::new(side * HALF.x, 7.4, z), way, [1.7, 5.]);
            s.light(
                DARK,
                Vec3::new(side * HALF.x, 1.4, z),
                way,
                [1.5, 3.4],
                true,
            );
            if s.near() && z.abs() < HALF.y - WING {
                let x = side * (HALF.x - WING);
                s.light(PANE, Vec3::new(x, 7.4, z), -way, [1.4, 4.6], true);
            }
        }
        if s.near() {
            // Small turrets on the front's corners, and battlements between them.
            let p = Vec2::new(side * (HALF.x - 0.6), HALF.y - 0.6);
            s.post(STONE, p, &[(0.9, 12.), (0.9, 18.)], 8);
            s.steep(SLATE, p, [1.1, 18., 22.], 8);
            for i in 0..8 {
                let x = side * (7.6 + 1.7 * i as f32);
                s.block(STONE, [x, HALF.y - 0.3, 0.9, 0.6], eaves, eaves + 1.4);
            }
        }
    }
}

fn square_part(s: &mut Site) {
    let two = 2. * SIDE;
    // The passage from the market to the court.
    for side in [-1., 1.] {
        s.block(WALL, [side * 4.4, AT.y, two - 8.8, two], 0., 7.);
    }
    s.block(WALL, [0., AT.y, two, two], 7., 34.);
    for z in [SIDE, -SIDE] {
        for side in [-1., 1.] {
            let web = [
                Vec3::new(side * 2., 4.4, AT.y + z * 1.004),
                Vec3::new(side * 2., 7.1, AT.y + z * 1.004),
                Vec3::new(0., 7.1, AT.y + z * 1.004),
            ];
            face(s.m.part(STONE), &web, Vec3::Z * z);
        }
    }
    s.block(WALL, [0., AT.y, two - 1.6, two - 1.6], 34., 55.);
    for (half, hi) in [(SIDE, 34.), (SIDE - 0.8, 55.)] {
        s.block(
            STONE,
            [0., AT.y, 2. * half + 0.8, 2. * half + 0.8],
            hi - 1.,
            hi + 0.2,
        );
        for i in 0..4 {
            let v = Vec2::from_angle(PI * (0.25 + 0.5 * i as f32)) * half * SQRT_2;
            let p = AT + v;
            s.post(
                STONE,
                p,
                &[(1.2, hi - 10.), (1.2, hi + 4.)],
                s.steps(8, 8, 5),
            );
            s.steep(SLATE, p, [1.4, hi + 4., hi + 9.], s.steps(8, 8, 5));
        }
    }
    for (half, y, high) in [(SIDE, 11., 8.6), (SIDE, 22., 9.), (SIDE - 0.8, 37., 14.)] {
        for out in [Vec2::Y, Vec2::NEG_Y, Vec2::X, Vec2::NEG_X] {
            if y < 20. && out != Vec2::Y {
                continue;
            }
            for k in [-1., 1.] {
                let at = AT + out * half + out.perp() * k * 2.6;
                tracery(s, STONE, point(at, y), out, [2.6, high]);
            }
        }
    }
    // The clock.
    let at = point(AT + Vec2::Y * (SIDE - 0.7), 48.);
    s.medal([40, 44, 60], at + Vec3::Z * 0.1, Vec2::Y, 2.);
    s.medal(GOLD, at + Vec3::Z * 0.2, Vec2::Y, 0.5);
}

const SQRT_2: f32 = std::f32::consts::SQRT_2;

/// Tall open arches with 47 bells behind them, and arms of stone that lean on the corners.
fn eight_sides(s: &mut Site) {
    let r = 5.3;
    s.placed(AT, PI / 8., |s| {
        s.post(STONE, Vec2::ZERO, &[(r, 55.), (r - 0.3, 79.)], 8);
        s.post(STONE, Vec2::ZERO, &[(r + 0.4, 78.4), (r + 0.4, 80.)], 8);
        for i in 0..8 {
            let v = Vec2::from_angle(TAU * i as f32 / 8.);
            let p = v * (r + 0.1);
            s.taper(STONE, [p.x, p.y, 0.9, 0.9], 79., 83., [0.3, 0.3]);
            let w = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
            tracery(s, STONE, point(w * (r - 0.35), 58.), w, [2.5, 18.]);
        }
    });
    for i in 0..4 {
        let v = Vec2::from_angle(PI * (0.25 + 0.5 * i as f32));
        let a = AT + v * 8.;
        s.beam(STONE, point(a, 59.), point(AT + v * 5., 70.), 0.35);
    }
    if s.near() {
        for i in 0..5 {
            let p = AT + radial(i, 5) * 3.;
            s.post(
                [120, 112, 84],
                p,
                &[(1., 60.), (0.7, 61.), (0.5, 62.), (0., 62.4)],
                7,
            );
        }
    }
}
