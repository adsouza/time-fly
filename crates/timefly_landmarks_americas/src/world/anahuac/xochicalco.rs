//! Xochicalco's main plaza: the temple with feathered serpents carved round its sloping foot, its
//! twin and the hall on the east. `+x` runs along the bearing of 105 degrees.
use super::*;

const PLAN: Plan = Plan {
    mid: Vec2::new(9., 60.),
    yaw: 105.,
};
const RED: Colour = [170, 72, 52];
const PLUME: Colour = [92, 134, 88];
/// The temple's foot and the top of its slope: length, width and height.
const FOOT: [f32; 2] = [21.6, 20.4];
const HEAD: [f32; 2] = [19.4, 18.2];
const SLOPE: f32 = 2.9;

pub(super) fn plaza(s: &mut Site) {
    let whole = s.phase == Some("whole");
    let burnt = s.phase == Some("bare");
    let wall = if whole { RED } else { GREY };
    s.placed(PLAN.at(-2.3, 54.2), 0., |s| {
        if burnt {
            fallen(s);
        } else {
            temple(s, wall, whole);
        }
    });
    s.placed(PLAN.at(3.8, 81.3), 2_f32.to_radians(), |s| {
        if burnt {
            s.taper(THORN, [0., 0., 25., 20.], 0., 3.4, [15., 11.]);
            s.strewn(GREY, [0., 0., 24., 19.], 0., 16, 1.);
            return;
        }
        s.taper(wall, [0., 0., 23., 19.4], 0., 2.4, [21.4, 17.8]);
        s.block(wall, [0., 0., 21.6, 18.], 2.4, 3.4);
        s.climb(
            wall,
            Vec3::new(-14., 0., 0.),
            Vec3::new(-10.8, 3.4, 0.),
            7.,
            0.,
        );
        if whole {
            shrine(s, wall, [1., 0., 14., 12.], [3.4, 5.]);
        } else {
            s.rooms_left(GREY, [1., 0., 14., 12.], [2, 1], 0.8, [3.4, 0.7]);
        }
    });
    // The long hall down the east side, and the low platform across from it.
    s.placed(PLAN.at(39.5, 52.), 0., |s| {
        s.taper(wall, [0., 0., 22., 94.], 0., 2.2, [21., 93.]);
        if whole {
            s.block(CREAM, [7.8, 0., 1., 90.], 2.2, 6.);
            for i in 0..15 {
                let z = 6. * (i as f32 - 7.);
                s.block(wall, [-6., z, 1.1, 1.1], 2.2, 6.);
            }
            s.block(CREAM, [1., 0., 16.4, 92.], 6., 6.8);
        } else {
            s.rooms_left(GREY, [2., 0., 16., 90.], [2, 9], 0.8, [2.2, 0.8]);
        }
    });
    s.placed(PLAN.at(-50., 33.5), 0., |s| {
        s.taper(wall, [0., 0., 30., 12.], 0., 1.6, [29., 11.]);
        if whole {
            shrine(s, wall, [0., 0., 22., 8.], [1.6, 4.]);
        }
    });
    let p = PLAN.at(-24., 68.);
    s.block(wall, [p.x, p.y, 5., 5.], 0., 0.9);
}

/// A room with a flat roof, its door toward `-x`.
fn shrine(s: &mut Site, c: Colour, at: [f32; 4], [lo, h]: [f32; 2]) {
    let doors = [[2.6, 0.62 * h], [0.; 2], [0.; 2], [0.; 2]];
    s.room(c, at, 0.8, [lo, lo + 0.84 * h], doors);
    let [x, z, l, w] = at;
    s.block(CREAM, [x, z, l + 0.6, w + 0.6], lo + 0.84 * h, lo + h);
}

fn temple(s: &mut Site, wall: Colour, whole: bool) {
    let ([l, w], [l1, w1]) = (FOOT, HEAD);
    s.taper(wall, [0., 0., l, w], 0., SLOPE, HEAD);
    s.block(wall, [0., 0., l1 + 0.3, w1 + 0.3], SLOPE, 3.9);
    s.taper(
        wall,
        [0., 0., l1 + 0.3, w1 + 0.3],
        3.9,
        4.5,
        [l1 + 1.5, w1 + 1.5],
    );
    s.taper(wall, [0.4, 0., 16.6, 15.4], 4.5, 6.1, [15.4, 14.2]);
    if whole {
        shrine(s, wall, [0.4, 0., 15., 13.8], [6.1, 4.2]);
    } else {
        s.rooms_left(GREY, [0.4, 0., 15., 13.8], [1, 1], 0.9, [6.1, 0.5]);
    }
    s.climb(
        wall,
        Vec3::new(-14.2, 0., 0.),
        Vec3::new(-9.7, 4.5, 0.),
        8.4,
        0.,
    );
    s.climb(
        wall,
        Vec3::new(-9., 4.5, 0.),
        Vec3::new(-7.4, 6.1, 0.),
        5.,
        4.4,
    );
    for k in [-1., 1.] {
        let a = Vec3::new(-14.2, 0., k * 5.);
        s.climb(CREAM, a, Vec3::new(-9.7, 4.5, k * 5.), 1.3, 0.);
    }
    if !s.near() {
        return;
    }
    let (skin, lord) = if whole {
        (PLUME, CREAM)
    } else {
        (WEATHERED, WEATHERED)
    };
    for (out, half, reach) in [
        (Vec2::Y, 0.5 * w, 0.5 * l),
        (Vec2::NEG_Y, 0.5 * w, 0.5 * l),
        (Vec2::X, 0.5 * l, 0.5 * w),
        (Vec2::NEG_X, 0.5 * l, 0.5 * w),
    ] {
        // The stair fills the middle of the west side.
        let inner = if out == Vec2::NEG_X { 6. } else { 0.5 };
        for side in [-1., 1.] {
            serpent(s, [skin, lord], out, half, side, [inner, reach - 1.5]);
        }
    }
}

const WEATHERED: Colour = [204, 196, 172];

/// One feathered serpent along the slope that looks along `out`, from its head by the corner to
/// its tail of plumes, with a seated lord in each upward coil.
fn serpent(
    s: &mut Site,
    [skin, lord]: [Colour; 2],
    out: Vec2,
    half: f32,
    side: f32,
    [a, b]: [f32; 2],
) {
    // The slope leans in by 1.1 m as it climbs.
    let lay = |u: f32, y: f32| {
        point(
            out * (half + 0.06 - 1.1 * y / SLOPE) + out.perp() * side * u,
            y,
        )
    };
    let coils = ((b - a) / 3.4).round().max(1.);
    let n = s.steps(12, 6, 2) * coils as usize;
    let line = |i: usize| {
        let t = i as f32 / n as f32;
        let y = 1.35 + 0.85 * (t * coils * TAU).sin();
        lay(b + (a - b) * t, y)
    };
    for i in 0..n {
        s.rod(skin, line(i), line(i + 1), 0.24);
    }
    let block = |s: &mut Site, c: Colour, u: f32, y: f32, [wide, tall]: [f32; 2]| {
        let p = lay(u, y);
        let size = if out.x == 0. {
            [wide, 0.5]
        } else {
            [0.5, wide]
        };
        s.block(
            c,
            [p.x, p.z, size[0], size[1]],
            y - 0.5 * tall,
            y + 0.5 * tall,
        );
    };
    // The head turns back at the corner with open jaws; the tail ends in plumes.
    block(s, skin, b + 0.3, 1.7, [1.3, 0.5]);
    block(s, skin, b + 0.5, 1.05, [1., 0.3]);
    for k in 0..3 {
        let y = 1.4 + 0.5 * k as f32;
        s.rod(skin, lay(a + 0.5, 1.4), lay(a - 0.4, y), 0.14);
    }
    for k in 0..coils as usize {
        let u = b + (a - b) * (k as f32 + 0.72) / coils;
        block(s, lord, u, 1.35, [0.8, 0.5]);
        block(s, lord, u, 1.85, [0.42, 0.5]);
    }
}

/// The temple shaken down after the fire, its carved stones lying about the foot.
fn fallen(s: &mut Site) {
    s.taper(GREY, [0., 0., FOOT[0], FOOT[1]], 0., 2.2, [19.9, 18.7]);
    s.taper(THORN, [0.6, 0.4, 19., 17.6], 2.2, 4., [9., 8.]);
    s.strewn(WEATHERED, [0., 0., 27., 26.], 0., 34, 1.1);
}
