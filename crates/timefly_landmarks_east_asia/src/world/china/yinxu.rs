//! The palace of the last Shang kings by the Huan river: thatch, posts and beaten earth, and
//! pits full of questions scratched on bone. `+z` is south.
use super::*;

const EARTH: Colour = [172, 148, 108];
const BEATEN: Colour = [188, 162, 118];
const THATCH: Colour = [158, 132, 84];
const OLD_THATCH: Colour = [138, 116, 76];
const TIMBERS: Colour = [118, 62, 44];
const DAUB: Colour = [206, 184, 146];
const BONE: Colour = [226, 214, 184];
const LAWN: Colour = [118, 128, 76];

pub(super) fn palace(s: &mut Site) {
    match s.phase {
        Some("ruin") => ruin(s),
        phase => {
            let rebuilt = phase == Some("again");
            s.block(
                if rebuilt { LAWN } else { EARTH },
                [0., 0., 92., 72.],
                0.,
                LOW,
            );
            hall(s, [0., -14., 51., 14.5], 1.6);
            if !rebuilt {
                // Two halls more, to make a court.
                for side in [-1., 1.] {
                    s.placed(Vec2::new(side * 36., 12.), 0.5 * PI, |s| {
                        hall(s, [0., 0., 34., 9.], 0.9);
                    });
                }
            } else {
                gardens(s);
            }
            bone_pit(s, Vec2::new(-14., 20.), rebuilt);
            chariot(s, Vec2::new(13., 20.));
            cauldron(s, Vec2::new(0., 4.));
        }
    }
}

/// A hall over `[x, z, l, w]` with two roofs, one over the other, on `up` of beaten earth.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], up: f32) {
    let lo = LOW + up;
    s.taper(BEATEN, [x, z, l + 5., w + 5.], 0., lo, [l + 3.6, w + 3.6]);
    let tall = 0.28 * w;
    let n = (l / 4.6) as usize;
    let room = 0.62;
    s.block(DAUB, [x, z, 0.9 * l, room * w], lo, lo + tall + 0.9);
    if s.near() {
        for i in 0..=n {
            let u = x + l * (i as f32 / n as f32 - 0.5);
            for v in [-1., 1.] {
                let p = Vec2::new(u, z + v * 0.5 * w);
                s.post(
                    TIMBERS,
                    p,
                    &[(0.24, lo), (0.2, lo + tall)],
                    s.steps(7, 5, 4),
                );
            }
            if i < n && i % 2 == 0 {
                let u = u + 0.5 * l / n as f32;
                let at = [u, z + 0.5 * room * w + 0.05, 1.5, 0.16];
                s.block(TIMBERS, at, lo, lo + 0.74 * tall);
            }
        }
        for i in 0..5 {
            let u = x + 0.2 * l * (i as f32 - 2.);
            let front = z + 0.5 * w + 2.4;
            let foot = Vec3::new(u, LOW - 0.1, front + 1.4);
            s.climb(BEATEN, foot, Vec3::new(u, lo, front - 0.6), 1.8, 0.);
        }
    }
    let y = lo + tall;
    let low = [x, z, l + 2.8, w + 2.8];
    s.taper(
        OLD_THATCH,
        low,
        y - 0.5,
        y + 0.32 * w * 0.62,
        [0.9 * l, 0.56 * w],
    );
    s.block(
        TIMBERS,
        [x, z, 0.88 * l, 0.54 * w],
        y + 0.1 * w,
        y + 0.26 * w,
    );
    let high = [x, z, l - 1.2, 0.84 * w];
    s.taper(THATCH, high, y + 0.24 * w, y + 0.62 * w, [0.66 * l, 0.4]);
    s.block(OLD_THATCH, [x, z, 0.67 * l, 0.6], y + 0.6 * w, y + 0.64 * w);
}

/// A round pit with seventeen thousand pieces of turtle shell in it.
fn bone_pit(s: &mut Site, p: Vec2, glazed: bool) {
    let rim = [
        (2.2, 0.),
        (2.3, LOW + 0.24),
        (1.7, LOW + 0.26),
        (1.6, LOW + 0.1),
    ];
    s.post(EARTH, p, &rim, s.steps(16, 10, 6));
    for i in 0..s.steps(46, 20, 0) {
        let a = 2.4 * i as f32;
        let q = p + Vec2::from_angle(a) * 1.35 * (spread(i)).sqrt();
        let y = LOW + 0.1 + 0.1 * spread(i * 3);
        s.block(BONE, [q.x, q.y, 0.26, 0.17], y, y + 0.05);
    }
    if glazed {
        for i in 0..6 {
            let q = p + radial(i, 6) * 3.;
            s.beam(METAL, point(q, LOW), point(q, LOW + 2.6), 0.07);
        }
        let roof = [(3.6, LOW + 2.5), (3.6, LOW + 2.6), (0., LOW + 3.8)];
        s.post(THATCH, p, &roof, 6);
    }
}

/// A chariot, ready for a journey nobody comes back from.
fn chariot(s: &mut Site, p: Vec2) {
    let y = LOW + 0.72;
    for side in [-1., 1.] {
        let z = p.y + 1.1 * side;
        let n = s.steps(18, 10, 6);
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|k| {
                let w = radial(k, n) * 0.68;
                Vec3::new(p.x + w.x, y + w.y, z)
            });
            s.rod(TIMBERS, a, b, 0.05);
            if i % 2 == 0 && s.near() {
                s.rod(TIMBERS, a, Vec3::new(p.x, y, z), 0.025);
            }
        }
    }
    let at = |x: f32, h: f32, z: f32| Vec3::new(p.x + x, y + h, p.y + z);
    s.rod(TIMBERS, at(0., 0., -1.4), at(0., 0., 1.4), 0.06);
    s.block(TIMBERS, [p.x, p.y, 0.9, 1.3], y + 0.1, y + 0.2);
    for (x, z, l, w) in [
        (0.42, 0., 0.06, 1.3),
        (0., 0.62, 0.9, 0.06),
        (0., -0.62, 0.9, 0.06),
    ] {
        s.block([164, 78, 50], [p.x + x, p.y + z, l, w], y + 0.2, y + 0.62);
    }
    s.rod(TIMBERS, at(0., 0.05, 0.), at(2.7, 0.5, 0.), 0.05);
    s.rod(TIMBERS, at(2.5, 0.48, -0.6), at(2.5, 0.48, 0.6), 0.04);
}

/// The great square cauldron of a queen called Wu, 1.33 m high and 833 kg.
fn cauldron(s: &mut Site, p: Vec2) {
    const BRONZE: Colour = [86, 112, 92];
    let y = LOW + 0.4;
    s.block(GRANITE, [p.x, p.y, 2.2, 1.8], 0., y);
    for (a, b) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        let q = p + Vec2::new(0.44 * a, 0.29 * b);
        s.post(BRONZE, q, &[(0.09, y), (0.1, y + 0.46)], s.steps(8, 6, 4));
    }
    s.block(BRONZE, [p.x, p.y, 1.16, 0.79], y + 0.45, y + 1.05);
    for side in [-1., 1.] {
        s.block(
            BRONZE,
            [p.x + 0.52 * side, p.y, 0.08, 0.4],
            y + 1.05,
            y + 1.33,
        );
    }
}

/// What the place is when the kings have lost: posts burnt off short, and thatch on the floor.
fn ruin(s: &mut Site) {
    s.block(EARTH, [0., 0., 92., 72.], 0., LOW);
    let y = LOW + 1.4;
    s.taper(BEATEN, [0., -14., 56., 19.], 0., y, [51., 14.]);
    for i in 0..12 {
        let u = 4.4 * i as f32 - 24.;
        for v in [-20.5, -7.5] {
            let h = 0.4 + 2.4 * spread(i * 3 + usize::from(v > 0.) * 5);
            s.post([58, 48, 42], Vec2::new(u, v), &[(0.2, y), (0.14, y + h)], 5);
        }
    }
    s.block([96, 82, 62], [6., -14., 22., 6.], y, y + 0.5);
    // One post still stands to its whole height.
    s.post(
        [58, 48, 42],
        Vec2::new(-24., -13.),
        &[(0.22, y), (0.16, y + 3.6)],
        6,
    );
    for side in [-1., 1.] {
        s.taper(
            BEATEN,
            [side * 36., 12., 13., 38.],
            0.,
            LOW + 0.8,
            [10., 35.],
        );
    }
}

fn gardens(s: &mut Site) {
    for i in 0..14 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let p = Vec2::new(side * (30. + 10. * spread(i)), 4.4 * (i / 2) as f32 - 6.);
        s.old_pine(p, LOW - 0.1, 5. + 3. * spread(i + 3), i);
    }
    s.block(GRANITE, [0., 22., 5., 26.], 0., LOW + 0.08);
}
