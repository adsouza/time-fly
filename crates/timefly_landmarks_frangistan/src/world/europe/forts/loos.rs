//! Pit 11/19 at Loos-en-Gohelle: two black hills of waste as high as the Great Pyramid, side by side, and
//! at their foot the steel wheels of the old pit and the concrete tower of the new one. `+x` runs from
//! the western hill to the eastern one, and the pit lies along `+z`.
use super::*;

const SHALE: [Colour; 3] = [[74, 70, 70], [88, 82, 80], [104, 94, 88]];
const BIRCH: Colour = [104, 122, 76];
const BRICK: Colour = [164, 92, 72];
const ROOF: Colour = [112, 108, 106];
const STEEL: Colour = [98, 104, 106];
const CONCRETE: Colour = [196, 192, 180];
const GLASS: Colour = [128, 146, 150];
/// Where the hills' tops stand along `x`, and how far their feet reach.
const TOPS: f32 = 198.5;
const FOOT: f32 = 252.;
/// The old shaft and the new one.
const OLD_PIT: Vec2 = Vec2::new(387., 460.);
const NEW_PIT: Vec2 = Vec2::new(292., 458.);

pub(super) fn heaps(s: &mut Site) {
    let high = match s.phase {
        Some("tip") => 0.66,
        Some("closed") => 1.,
        _ => 0.,
    };
    if high > 0. {
        for side in [-1., 1.] {
            hill(s, side * TOPS, high * if side < 0. { 1. } else { 0.985 });
        }
        tower(s);
    }
    match s.phase {
        Some("sunk") => winding(s, 24., BRICK),
        Some("shelled") => shelled(s),
        _ => {
            winding(s, 45., STEEL);
        }
    }
    if s.phase != Some("shelled") {
        sheds(s, high > 0.);
    }
}

/// One hill: a cone of shale with gullies down it, and since the pit closed young trees on its foot.
fn hill(s: &mut Site, x: f32, share: f32) {
    let top = 141. * share;
    let foot = FOOT * (0.35 + 0.65 * share);
    let (rows, cols) = (s.steps(16, 10, 6), s.steps(56, 32, 16));
    let reach = |t: f32| foot * (0.012 + 0.988 * t.powf(1.06));
    let at = |i: usize, k: usize| {
        let t = i as f32 / rows as f32;
        let a = TAU * (k % cols) as f32 / cols as f32;
        let gully = 1.
            + (0.035 * (9. * a + x).sin() + 0.03 * (17. * a).sin()) * (PI * t).sin().max(0.)
            - 0.05 * (0.5 + 0.5 * (3. * a + x).sin());
        let v = Vec2::from_angle(a) * reach(t) * gully;
        Vec3::new(x + v.x, top * (1. - t) - 0.6 * t, v.y)
    };
    for i in 0..rows {
        for k in 0..cols {
            let tone = SHALE[(k * 5 + i * 3 + k / 3) % 3];
            let quad = [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)];
            let out = 0.5 * (quad[0] + quad[2]) - Vec3::new(x, -40., 0.);
            face(s.m.part(tone), &quad, out);
        }
    }
    face(
        s.m.part(SHALE[1]),
        &(0..cols).map(|k| at(0, k)).collect::<Vec<_>>(),
        Vec3::Y,
    );
    // Solid all through, in square steps that stay under the slope.
    let n = 14;
    for i in 0..n {
        let y = top * i as f32 / n as f32;
        let r = reach(1. - (i as f32 + 0.6) / n as f32) * 0.92;
        for (l, w) in [(0.92, 0.38), (0.71, 0.71), (0.38, 0.92)] {
            s.m.collide(
                Vec3::new(x, y + 0.5 * top / n as f32, 0.),
                Vec3::new(2. * r * l, top / n as f32, 2. * r * w),
            );
        }
    }
    if s.phase == Some("closed") {
        for k in 0..s.steps(150, 90, 34) {
            let a = 2.4 * k as f32;
            let t = 0.66 + 0.3 * ((k * 37 % 100) as f32) / 100.;
            let v = Vec2::from_angle(a) * reach(t) * 0.99;
            let y = top * (1. - t);
            let r = 2. + (k % 4) as f32 * 0.7;
            s.post(
                BIRCH,
                Vec2::new(x + v.x, v.y),
                &[(0.5 * r, y - 1.), (r, y + 2.4), (0., y + 3.4 + r)],
                5,
            );
        }
    } else {
        // The track that the tubs ran up, with the tipping frame at its end.
        let side = x.signum();
        let run = [
            Vec3::new(x + side * 14., top - 9., 8.),
            Vec3::new(x + side * 40., 3., 236. * share + 10.),
        ];
        s.beam(STEEL, run[0], run[1], 1.3);
        for k in 1..s.steps(9, 6, 3) {
            let p = run[0].lerp(run[1], k as f32 / 9.);
            s.beam(
                STEEL,
                Vec3::new(p.x, p.y, p.z),
                Vec3::new(p.x, (p.y - 16.).max(-1.), p.z),
                0.6,
            );
        }
    }
}

/// The frame that held the wheels over the shaft, the wheels, and the engine house behind.
fn winding(s: &mut Site, high: f32, c: Colour) {
    let p = OLD_PIT;
    let deck = high - 6.;
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            let foot = point(p + Vec2::new(4.6 * a, 4.6 * b), 0.);
            let head = point(p + Vec2::new(2.6 * a, 2.6 * b), deck);
            s.beam(c, foot, head, 0.42);
            // Two long legs lean back against the pull of the ropes.
            if a > 0. {
                s.beam(
                    c,
                    point(p + Vec2::new(-24., 5.6 * b), 0.),
                    point(p + Vec2::new(-2., 2.6 * b), deck),
                    0.6,
                );
            }
        }
        for k in 0..s.steps(7, 5, 3) {
            let n = s.steps(7, 5, 3) as f32;
            let [t, u] = [k as f32 / n, (k as f32 + 1.) / n];
            let half = |t: f32| 4.6 - 2. * t;
            s.beam(
                c,
                point(p + Vec2::new(-half(t), a * half(t)), deck * t),
                point(p + Vec2::new(half(u), a * half(u)), deck * u),
                0.2,
            );
            s.beam(
                c,
                point(p + Vec2::new(a * half(t), -half(t)), deck * t),
                point(p + Vec2::new(a * half(u), half(u)), deck * u),
                0.2,
            );
        }
    }
    s.block(c, [p.x, p.y, 8., 7.4], deck, deck + 0.6);
    for z in [-1.3, 1.3] {
        let hub = point(p + Vec2::new(-0.6, z), deck + 3.4);
        let n = s.steps(18, 12, 8);
        for k in 0..n {
            let [a, b] = [k, k + 1].map(|k| {
                let v = radial(k, n) * 2.75;
                hub + Vec3::new(v.x, v.y, 0.)
            });
            s.beam(c, a, b, 0.16);
            if k % 3 == 0 {
                s.rod(c, hub, a, 0.07);
            }
        }
        s.rod(
            DARK,
            hub + Vec3::X * -2.6,
            point(Vec2::new(p.x - 38., p.y + z), 7.),
            0.06,
        );
    }
    s.taper(c, [p.x, p.y, 7., 6.6], high - 0.6, high, [5., 1.]);
    for x in [-3., 3.] {
        s.beam(
            c,
            point(p + Vec2::new(x, 0.), deck),
            point(p + Vec2::new(x, 0.), high - 0.5),
            0.2,
        );
    }
}

/// The concrete tower with its engine at the top, and glass all down one side.
fn tower(s: &mut Site) {
    let p = NEW_PIT;
    s.block(CONCRETE, [p.x, p.y, 15., 13.], 0., 47.);
    s.block(CONCRETE, [p.x, p.y, 23., 19.], 46.6, 65.);
    s.block(ROOF, [p.x, p.y, 21., 17.], 65., 66.);
    for out in [Vec2::Y, Vec2::NEG_Y] {
        s.light(GLASS, point(p + out * 6.5, 4.), out, [3.4, 40.], false);
        for i in 0..5 {
            s.light(
                GLASS,
                point(p + out * 9.5 + Vec2::X * (4.2 * (i as f32 - 2.)), 50.),
                out,
                [3., 10.],
                false,
            );
        }
    }
    for side in [-1., 1.] {
        for i in 0..4 {
            let at = p + Vec2::new(side * 11.5, 4.2 * (i as f32 - 1.5));
            s.light(GLASS, point(at, 50.), Vec2::X * side, [3., 10.], false);
        }
        s.block(CONCRETE, [p.x + side * 9.4, p.y, 1.4, 11.], 0., 47.);
    }
    // The bridge that carried coal to the washing plant.
    s.block(CONCRETE, [p.x - 24., p.y, 34., 5.], 14., 19.);
    s.block(CONCRETE, [p.x - 40., p.y, 3., 5.], 0., 14.2);
}

fn sheds(s: &mut Site, new: bool) {
    let walls = Walls {
        wall: BRICK,
        trim: [212, 200, 176],
        roof: ROOF,
        pane: GLASS,
    };
    let hall = Range {
        walls,
        plan: [OLD_PIT.x - 46., OLD_PIT.y, 20., 26.],
        foot: 0.,
        eaves: 11.,
        ridge: 16.,
        top: Top::Gable,
        rows: &[[2.4, 5.6]],
        wide: 2.4,
        bay: 5.,
        arched: true,
        dormers: false,
        chimneys: 0,
    };
    // The new pit took the ground of the old one's engine house.
    let x = if new {
        OLD_PIT.x - 22.
    } else {
        OLD_PIT.x - 46.
    };
    Range {
        plan: [x, OLD_PIT.y - if new { 34. } else { 0. }, 20., 26.],
        ..hall
    }
    .build(s);
    Range {
        plan: [OLD_PIT.x + 24., OLD_PIT.y - 6., 22., 40.],
        eaves: 9.,
        ridge: 13.5,
        ..hall
    }
    .build(s);
    Range {
        plan: [OLD_PIT.x + 6., OLD_PIT.y - 32., 44., 13.],
        eaves: 7.,
        ridge: 11.,
        rows: &[[2., 3.]],
        ..hall
    }
    .build(s);
    if !new {
        for x in [-78., -70.] {
            s.post(
                BRICK,
                OLD_PIT + Vec2::new(x, -14.),
                &[(1.9, 0.), (1.2, 38.), (1.4, 38.6), (1.4, 39.4)],
                s.steps(12, 8, 6),
            );
        }
    }
}

/// 1917: bent steel and broken walls.
fn shelled(s: &mut Site) {
    let p = OLD_PIT;
    for (a, b) in [
        ([-9., -3.], [10., 5.4]),
        ([-7., 5.], [13., 3.]),
        ([4., -8.], [-6., 8.]),
    ] {
        s.beam(
            STEEL,
            point(p + Vec2::from(a), 0.4),
            point(p + Vec2::from(b), 5.2),
            0.4,
        );
    }
    for i in 0..s.steps(26, 16, 9) {
        let q = p + Vec2::new(-60. + (i * 29 % 96) as f32, -34. + (i * 17 % 52) as f32);
        if i % 3 == 0 {
            s.block(BRICK, [q.x, q.y, 9., 0.8], 0., 2.4 + (i % 5) as f32);
        } else {
            s.post(
                if i % 2 == 0 { BRICK } else { SHALE[2] },
                q,
                &[(4., -0.2), (2., 1.6), (0., 2.6)],
                6,
            );
        }
    }
}
