//! The Gilder Center of 2023 on Columbus Avenue: pale pink granite in soft curves like a canyon's
//! walls, with deep windows of irregular shape. Its inside is not drawn.
use super::*;

const PINK: Colour = [204, 178, 164];
const SHADE: Colour = [170, 146, 134];

/// The front's line in plan at `t` from its south end to its north, `up` from foot to top.
fn front(t: f32, up: f32) -> Vec3 {
    let z = 5.5 - 40.5 * t;
    // Bays swell between hollows; the hollows wander as they rise.
    let sway = (2.6 * PI * t + 1.1 * up).sin();
    let deep = 3.4 * sway * (0.55 + 0.45 * (2.1 * up + 0.6).cos());
    v(-91.5 - deep, 27. * up, z)
}

pub(super) fn draw(s: &mut Site) {
    s.block(PINK, rect([-86., -52., -35., 5.5]), 0., 27.);
    s.roofing(rect([-86., -52., -35., 5.5]), 27.);
    let (rows, cols) = (s.steps(18, 10, 3), s.steps(32, 18, 5));
    s.shell(PINK, rows, cols, |up, t| front(t, up));
    // The ends and the top close the front to the block behind it.
    let b = s.m.part(PINK);
    for k in 0..rows {
        let (y0, y1) = (k as f32 / rows as f32, (k + 1) as f32 / rows as f32);
        for (t, out) in [(0., Vec3::Z), (1., Vec3::NEG_Z)] {
            let (a, c) = (front(t, y0), front(t, y1));
            face(b, &[a, c, c.with_x(-85.), a.with_x(-85.)], out);
        }
    }
    for k in 0..cols {
        let (a, c) = (
            front(k as f32 / cols as f32, 1.),
            front((k + 1) as f32 / cols as f32, 1.),
        );
        face(b, &[a, c, c.with_x(-85.), a.with_x(-85.)], Vec3::Y);
    }
    s.m.collide(v(-88., 13.5, -14.75), v(5., 27., 40.5));
    if s.near() {
        windows(s);
    }
}

/// Windows with round corners, set in the front's hollows, and the wide mouth of the entrance.
fn windows(s: &mut Site) {
    let lens = |s: &mut Site, t: f32, up: f32, wide: f32, high: f32| {
        let n = s.steps(14, 8, 0);
        let ring = |grow: f32, proud: f32| -> Vec<Vec3> {
            (0..n)
                .map(|k| {
                    let (sin, cos) = (TAU * k as f32 / n as f32).sin_cos();
                    let round = |c: f32| c.signum() * c.abs().powf(0.6);
                    let at = front(
                        t + (wide + grow) * round(cos) / 40.5,
                        up + (high + grow) * round(sin) / 27.,
                    );
                    at - Vec3::X * proud
                })
                .collect()
        };
        let mid = front(t, up);
        for (c, grow, proud) in [(SHADE, 0.35, 0.14), (PANE, 0., 0.2)] {
            let edge = ring(grow, proud);
            let hub = mid - Vec3::X * proud;
            for k in 0..n {
                face(s.m.part(c), &[hub, edge[k], edge[(k + 1) % n]], Vec3::NEG_X);
            }
        }
    };
    lens(s, 0.5, 0.13, 4.4, 2.7);
    for (row, up) in [0.36, 0.55, 0.73, 0.89].into_iter().enumerate() {
        for k in 0..6 {
            let t = 0.1 + 0.16 * k as f32 + 0.03 * ((row * 2 + k) % 3) as f32;
            let wide = 1.3 + 0.5 * ((row + k) % 3) as f32;
            lens(s, t, up, wide, 1.5);
        }
    }
    for t in [0.12, 0.24, 0.78, 0.9] {
        lens(s, t, 0.12, 1.4, 1.8);
    }
}
