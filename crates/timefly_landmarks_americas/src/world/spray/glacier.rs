//! Perito Moreno's ice, which walks to the far shore and leans on it. `+x` is the shore, `-x` is all the
//! rest of the ice, and `y` is measured from the lake.
use super::*;

const ICE: Colour = [206, 226, 236];
const BLUE: Colour = [120, 178, 212];
const LAKE: Colour = [112, 160, 170];
const ROCK: Colour = [122, 112, 102];

pub(super) fn front(s: &mut Site) {
    let phase = s.phase.unwrap_or("walkways");
    s.block(LAKE, [0., 0., 300., 236.], -8., LOW);
    bank(s);
    let reach = if phase == "open" { 26. } else { 74. };
    ice(s, reach);
    match phase {
        "open" => {
            for i in 0..14 {
                let p = Vec2::new(34. + 48. * odd(i), -100. + 200. * odd(i + 30));
                floe(s, p, 2. + 5. * odd(i + 60), i);
            }
        }
        _ => {
            bridge(s, reach);
            for i in 0..8 {
                let p = Vec2::new(30. + 50. * odd(i), 66. + 46. * odd(i + 30));
                floe(s, p, 2. + 3. * odd(i + 60), i);
            }
        }
    }
    if phase == "walkways" {
        walkways(s);
    }
}

/// Pillars of ice in rows, each a different height, with blue in the cracks. The tallest are 74 m.
fn ice(s: &mut Site, reach: f32) {
    let [nx, nz] = if s.near() {
        [15, 20]
    } else {
        [s.steps(15, 10, 6), s.steps(20, 13, 8)]
    };
    s.block(BLUE, [-60., 0., 170., 226.], -4., 44.);
    for i in 0..nx {
        for k in 0..nz {
            let q = i * 31 + k;
            let [dx, dz] = [170. / nx as f32, 226. / nz as f32];
            let x = -145. + dx * (i as f32 + 0.5);
            let z = -113. + dz * (k as f32 + 0.5);
            let far = (x + 145.) / 170.;
            let high = 74. - 14. * odd(q) - 6. * (1. - far) - if q == 151 { 0. } else { 1. };
            s.taper(
                tone(ICE, 9 * (q as i32 % 3) - 10),
                [x, z, 0.97 * dx, 0.97 * dz],
                if i + 1 == nx { -4. } else { 38. },
                high,
                [0.5 * dx, 0.4 * dz],
            );
        }
    }
    s.taper(ICE, [-20., 10., 12., 12.], 40., 74., [3., 3.]);
    // The tongue in the middle that gets across.
    let n = s.steps(5, 4, 3);
    for i in 0..n {
        for k in 0..5 {
            let q = i * 7 + k + 500;
            let dx = (reach - 25.) / n as f32;
            if dx < 4. {
                continue;
            }
            let x = 25. + dx * (i as f32 + 0.5);
            let z = -72. + 18. * k as f32;
            s.taper(
                tone(ICE, 9 * (q as i32 % 3) - 10),
                [x, z, dx, 18.],
                -4.,
                62. - 7. * i as f32 - 8. * odd(q),
                [0.6 * dx, 10.],
            );
        }
    }
}

/// A tunnel that the lake has made under the ice. One day the roof's going to come down, and people sit and
/// wait for it with sandwiches.
fn bridge(s: &mut Site, reach: f32) {
    let n = s.steps(12, 9, 6);
    let [mid, half] = [reach - 4., 25.];
    for i in 0..n {
        let on = |i: usize, r: f32| {
            let a = PI * i as f32 / n as f32;
            Vec3::new(mid - (half + r) * a.cos(), (26. + r) * a.sin(), 0.)
        };
        let [a, b, c, d] = [on(i, 0.), on(i + 1, 0.), on(i + 1, 15.), on(i, 15.)];
        let mut hull = |c0: Colour, q: [Vec3; 4], out: Vec3| {
            face(s.m.part(c0), &q, out);
        };
        let [lo, hi] = [Vec3::Z * 22., Vec3::Z * 48.];
        let up = 0.5 * (c + d) - Vec3::X * mid;
        hull(BLUE, [a + lo, b + lo, b + hi, a + hi], -up);
        hull(ICE, [d + lo, c + lo, c + hi, d + hi], up);
        hull(ICE, [a + hi, b + hi, c + hi, d + hi], Vec3::Z);
        hull(BLUE, [a + lo, b + lo, c + lo, d + lo], Vec3::NEG_Z);
        let least = a.min(b).min(c).min(d);
        let most = a.max(b).max(c).max(d);
        s.m.collide(
            0.5 * (least + most) + Vec3::Z * 35.,
            most - least + Vec3::Z * 26.,
        );
    }
    for i in 0..s.steps(6, 4, 3) {
        let x = mid - 15. + 6. * i as f32;
        s.taper(
            tone(ICE, 6),
            [x, 35., 7., 20.],
            34.,
            47. + 5. * odd(i + 700),
            [3., 12.],
        );
    }
}

fn floe(s: &mut Site, p: Vec2, r: f32, i: usize) {
    s.placed(p, 6. * odd(i + 11), |s| {
        s.taper(
            if i.is_multiple_of(3) { BLUE } else { ICE },
            [0., 0., 2. * r, 1.4 * r],
            -1.,
            LOW + 0.7 * r,
            [0.9 * r, 0.5 * r],
        );
    });
}

/// The land it's walked all this way to.
fn bank(s: &mut Site) {
    for (i, (x, wide, y)) in [(118., 66., 9.), (126., 50., 20.), (133., 36., 34.)]
        .into_iter()
        .enumerate()
    {
        let n = 8;
        for k in 0..n {
            let z = -103. + 206. / (n - 1) as f32 * k as f32;
            let w = wide + 8. * odd(i * 9 + k);
            s.taper(
                if i == 0 {
                    ROCK
                } else {
                    tone([92, 108, 74], 8 * (k as i32 % 2) - 4)
                },
                [150. - 0.5 * w - 0.01 * x, z, w, 31.],
                -4.,
                y + 3. * odd(i * 9 + k + 40),
                [0.76 * w, 26.],
            );
        }
    }
    for i in 0..s.steps(34, 20, 10) {
        let p = Vec2::new(122. + 24. * odd(i + 800), -104. + 208. * odd(i + 900));
        s.boulder(
            [[74, 98, 62], [168, 92, 56]][i % 2],
            p,
            33. + 1.6,
            2.2 + 1.6 * odd(i),
        );
    }
}

/// Metal balconies all down the hill, so that everybody can be at the front.
fn walkways(s: &mut Site) {
    for (k, (x, y)) in [(96., 14.), (107., 25.), (118., 38.)]
        .into_iter()
        .enumerate()
    {
        let l = 120. - 16. * k as f32;
        s.block([150, 156, 158], [x, 0., 3., l], y - 0.3, y);
        for z in 0..s.steps(13, 7, 4) {
            let at = Vec2::new(x, l * (z as f32 / 12. - 0.5));
            s.rod([120, 122, 122], point(at, 0.), point(at, y), 0.14);
        }
        for q in [-1.4, 1.4] {
            s.rod(
                [206, 178, 72],
                Vec3::new(x + q, y + 1.1, -0.5 * l),
                Vec3::new(x + q, y + 1.1, 0.5 * l),
                0.06,
            );
        }
        let all: Vec<(f32, f32)> = (0..10)
            .map(|i| (x - 0.9, 0.9 * l * (odd(i + 50 * k) - 0.5)))
            .collect();
        folk(s, &all, y);
    }
}
