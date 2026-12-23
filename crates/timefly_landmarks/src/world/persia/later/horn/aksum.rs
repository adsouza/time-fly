//! The northern field of stelae at Aksum. The kings' stones were cut to look like tall houses, with
//! doors that don't open and rows of windows, over graves nobody was meant to see. The greatest, 33 m
//! long, fell as it was put up. The second was carried to Rome in 1937, and came back.
//!
//! `+z` is the front, to the south.
use super::*;

const PHONOLITE: Colour = [138, 142, 138];
const HOLLOW: Colour = [100, 104, 102];
const WALL: Colour = [150, 134, 110];
const GRASS: Colour = [128, 134, 78];
const STEEL: Colour = [120, 126, 130];

/// The three great stones' feet.
const GREAT: Vec2 = Vec2::new(-12., -4.);
const ROME: Vec2 = Vec2::new(8., -2.);
const EZANA: Vec2 = Vec2::new(27., -2.);
/// How high the terrace stands over the road.
const TERRACE: f32 = 2.4;

pub(super) fn field(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    s.with_finish(Finish::Stone, |s| {
        s.block(WALL, [0., -13., 104., 42.], 0., TERRACE - 0.1);
        s.block(GRASS, [0., -13., 103., 41.], TERRACE - 0.1, TERRACE);
        for (x, l) in [(-32., 36.), (28., 44.)] {
            s.block(WALL, [x, 8.6, l, 1.2], 0., TERRACE + 0.5);
        }
        s.climb(
            WALL,
            Vec3::new(-6., 0., 15.),
            Vec3::new(-6., TERRACE, 7.8),
            7.,
            0.,
        );
        s.placed(EZANA, 0., |s| stela(s, [2.65, 1.2, 20.6], 9));
        if stage == "now" {
            props(s);
        }
        match stage {
            "raised" | "now" => s.placed(ROME, 0., |s| stela(s, [2.5, 1.4, 24.], 10)),
            "fallen" => broken(s, ROME + Vec2::new(1., -3.), -1.2, [2.5, 1.4, 24.], 3),
            // Only its socket is left.
            _ => s.block(HOLLOW, [ROME.x, ROME.y, 3.6, 2.4], TERRACE, TERRACE + 0.12),
        }
        // It came down across a tomb, towards the west, and lies where it fell.
        broken(s, GREAT + Vec2::new(-3., 0.), PI + 0.12, [3.8, 2.4, 33.], 5);
        s.block(
            HOLLOW,
            [GREAT.x, GREAT.y - 2., 5., 3.],
            TERRACE,
            TERRACE + 0.5,
        );
        rough(s);
        tombs(s);
    });
    for i in 0..9 {
        let p = Vec2::new(-46. + 11.5 * i as f32, -30. + 4. * spread(i));
        s.tree(p, TERRACE, 6. + 4. * spread(i * 3));
    }
}

/// A stone `[wide, deep, high]` cut like a house of `floors` floors, over its base plate.
fn stela(s: &mut Site, [w, d, h]: [f32; 3], floors: usize) {
    let lo = TERRACE;
    let at = |t: f32| 1. - 0.3 * t;
    s.block(PHONOLITE, [0., 0.4, 2.1 * w, 3.4 * d], lo - 0.1, lo + 0.45);
    let top = h - 0.8 * w;
    s.taper(
        PHONOLITE,
        [0., 0., w, d],
        lo,
        lo + top,
        [w * at(1.), d * at(1.)],
    );
    crown(s, [w * at(1.), d * at(1.)], lo + top, 0.8 * w);
    let step = (top - 2.6) / floors as f32;
    for k in 0..floors {
        let y = lo + 2.6 + step * k as f32;
        let f = at((y - lo) / top);
        s.block(
            HOLLOW,
            [0., 0., w * f + 0.05, d * f + 0.05],
            y,
            y + 0.16 * step,
        );
        if !s.near() {
            continue;
        }
        for side in [-1., 1.] {
            for u in [-0.26, 0.26] {
                let p = Vec2::new(u * w * f, side * 0.5 * d * f);
                window(
                    s,
                    p,
                    Vec2::new(0., side),
                    [0.24 * w * f, 0.5 * step],
                    y + 0.3 * step,
                );
            }
            let p = Vec2::new(side * 0.5 * w * f, 0.);
            window(
                s,
                p,
                Vec2::new(side, 0.),
                [0.4 * d * f, 0.5 * step],
                y + 0.3 * step,
            );
            // The ends of beams that were never there.
            for i in 0..s.steps(5, 0, 0) {
                let u = w * f * ((i as f32 + 0.5) / 5. - 0.5);
                s.block(
                    PHONOLITE,
                    [u, side * (0.5 * d * f + 0.06), 0.22, 0.2],
                    y + 0.02,
                    y + 0.13 * step,
                );
            }
        }
    }
    // The door, with its bolt.
    let front = Vec2::new(0., 0.5 * d);
    s.block(HOLLOW, [0., 0.5 * d, 0.44 * w, 0.14], lo + 0.5, lo + 2.3);
    if s.near() {
        s.panel(
            DARK,
            front + Vec2::Y * 0.08,
            Vec2::Y,
            [0.26 * w, 1.3],
            lo + 0.6,
        );
        s.roundel(
            PHONOLITE,
            [0.05 * w, 0.5 * d + 0.12],
            &[(0.12, lo + 1.1), (0.12, lo + 1.3)],
        );
    }
}

fn window(s: &mut Site, p: Vec2, out: Vec2, [w, h]: [f32; 2], y: f32) {
    s.panel(HOLLOW, p - out * 0.01, out, [w, h], y);
    if s.full() {
        let way = out.perp();
        s.block(
            PHONOLITE,
            [
                p.x + out.x * 0.05,
                p.y + out.y * 0.05,
                0.04 + 0.05 * out.x.abs(),
                0.04 + 0.05 * out.y.abs(),
            ],
            y,
            y + 0.8 * h,
        );
        let long = way.abs() * 0.8 * w + out.abs() * 0.1;
        s.block(
            PHONOLITE,
            [p.x + out.x * 0.05, p.y + out.y * 0.05, long.x, long.y],
            y + 0.36 * h,
            y + 0.44 * h,
        );
    }
}

/// The round head.
fn crown(s: &mut Site, [w, d]: [f32; 2], y: f32, h: f32) {
    let n = s.steps(12, 8, 4);
    let line: Vec<Vec2> = (0..=n)
        .map(|i| {
            let a = PI * i as f32 / n as f32;
            Vec2::new(0.5 * w * a.cos(), h * a.sin())
        })
        .collect();
    s.pierced(PHONOLITE, point(Vec2::ZERO, y), Vec2::X, &line, d);
    s.m.collide(Vec3::new(0., y + 0.4 * h, 0.), Vec3::new(w, 0.8 * h, d));
}

/// A stone that broke into `n` lengths when it fell, along the way `turn` points.
fn broken(s: &mut Site, from: Vec2, turn: f32, [w, d, h]: [f32; 3], n: usize) {
    let way = Vec2::from_angle(turn);
    let long = h / n as f32;
    for k in 0..n {
        let mid = from + way * (long * (k as f32 + 0.5) + 0.5 * k as f32);
        let f = 1. - 0.3 * k as f32 / n as f32;
        s.placed(mid, turn + 0.09 * (spread(k * 7) - 0.5), |s| {
            let lo = TERRACE - 0.35;
            s.block(PHONOLITE, [0., 0., long, w * f], lo, lo + d * f + 0.3);
            for i in 0..s.steps(3, 2, 0) {
                let x = long * ((i as f32 + 0.5) / 3. - 0.5);
                s.block(HOLLOW, [x, 0., 0.3, w * f + 0.06], lo, lo + d * f + 0.36);
                if s.full() {
                    for z in [-0.26, 0.26] {
                        s.block(
                            HOLLOW,
                            [x + 0.8, z * w * f, 0.7, 0.2 * w * f],
                            lo + 1.,
                            lo + d * f + 0.34,
                        );
                    }
                }
            }
        });
    }
}

/// Steel that has held the leaning stone since 2008.
fn props(s: &mut Site) {
    for side in [-1., 1.] {
        let foot = EZANA + Vec2::new(4.4 * side, -4.6);
        s.rod(
            STEEL,
            point(foot, TERRACE),
            point(EZANA + Vec2::new(0.9 * side, -0.5), TERRACE + 9.),
            0.11,
        );
    }
    s.rod(
        STEEL,
        point(EZANA + Vec2::new(-1.3, -0.7), TERRACE + 9.),
        point(EZANA + Vec2::new(1.3, -0.7), TERRACE + 9.),
        0.13,
    );
}

/// The other stones: hundreds, most of them never cut.
fn rough(s: &mut Site) {
    let greats = [GREAT, ROME, EZANA];
    for i in 0..56 {
        let p = Vec2::new(
            -49. + 98. * spread(i * 7 + 2),
            -29. + 34. * spread(i * 5 + 1),
        );
        let way = GREAT + Vec2::new(-20., -2.);
        if greats.iter().any(|g| g.distance(p) < 7.)
            || way.distance(p) < 19.
            || p.distance(ROME + Vec2::new(5., -14.)) < 12.
            || p.distance(Vec2::new(6., 15.)) < 13.
        {
            continue;
        }
        let h = 1. + 3.6 * spread(i * 3).powi(2);
        s.placed(p, spread(i) - 0.5, |s| {
            if i % 6 == 4 {
                s.block(GREY, [0., 0., 0.9 * h, 0.6], TERRACE, TERRACE + 0.4);
            } else {
                s.taper(
                    if i % 2 == 0 { GREY } else { PHONOLITE },
                    [0., 0., 0.3 * h, 0.2 * h],
                    TERRACE - 0.2,
                    TERRACE + h,
                    [0.18 * h, 0.12 * h],
                );
            }
        });
    }
}

/// Mouths of tombs in the terrace's front: one is the Tomb of the False Door.
fn tombs(s: &mut Site) {
    for x in [-40., 14., 38.] {
        s.block(WALL, [x, 9.5, 4.4, 0.8], 0., 2.9);
        s.block(PALE, [x, 9.8, 3., 0.7], 2.1, 2.6);
        s.panel(DARK, Vec2::new(x, 10.), Vec2::Y, [1.5, 1.7], 0.3);
    }
}
