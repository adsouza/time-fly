//! Pagodas: square storeys that get smaller, each under a wide roof, and a mast of bronze rings.
use super::*;

/// How a pagoda is built.
#[derive(Clone, Copy)]
pub(super) struct Pagoda<'a> {
    pub st: Style,
    /// How wide each storey's walls are, from the ground up.
    pub wide: &'a [f32],
    /// Each storey's height, eaves to eaves.
    pub step: f32,
    /// How far the lowest eaves reach out from the walls.
    pub over: f32,
    /// The height of the mast over the last roof.
    pub mast: f32,
}

impl Site<'_> {
    /// `pagoda` at `p`, its first floor at `lo`.
    pub(super) fn pagoda(&mut self, pagoda: Pagoda, p: Vec2, lo: f32) {
        self.placed(p, 0., |s| storeys(s, pagoda, lo));
    }
}

fn storeys(s: &mut Site, pagoda: Pagoda, lo: f32) {
    let Pagoda {
        st,
        wide,
        step,
        over,
        mast,
    } = pagoda;
    let cover = s.cover(st);
    let mut y = lo;
    for (i, &w) in wide.iter().enumerate() {
        // The ground floor is taller than the ones above it.
        let wall = step * if i == 0 { 0.72 } else { 0.4 };
        let top = y + wall;
        s.shut_room(st, [0., 0., w, w], [y, top], if i == 0 { 5 } else { 3 });
        let deep = 0.24 * step;
        s.block(
            st.post,
            [0., 0., w + 0.5 * over, w + 0.5 * over],
            top,
            top + 0.5 * deep,
        );
        s.block(
            st.post,
            [0., 0., w + over, w + over],
            top + 0.5 * deep,
            top + deep,
        );
        if i > 0 && s.near() {
            let r = w + 1.3;
            for v in [-1., 1.] {
                s.block(st.post, [0., v * 0.5 * r, r, 0.12], y + 0.55, y + 0.68);
                s.block(st.post, [v * 0.5 * r, 0., 0.12, r], y + 0.55, y + 0.68);
            }
        }
        let eaves = top + deep;
        let half = Vec2::splat(0.5 * w + over * (1. - 0.05 * i as f32));
        if i + 1 < wide.len() {
            let next = Vec2::splat(0.5 * wide[i + 1] + 0.3);
            let rise = 0.36 * step;
            roof::skirt(&mut s.m, cover, half, eaves, next, eaves + rise);
            for (share, a, b) in [(0.95, 0., 0.5), (0.7, 0.5, 1.)] {
                let size = 2. * half * share;
                s.m.collide(
                    Vec3::Y * (eaves + 0.5 * (a + b) * rise),
                    Vec3::new(size.x, (b - a) * rise, size.y),
                );
            }
            y = eaves + rise - 0.1;
        } else {
            let rise = 0.62 * step;
            s.hosho(st, Vec2::ZERO, half, 0., [eaves, rise]);
            rings(s, eaves + rise - 0.2, mast + 0.2);
        }
    }
}

/// The mast: a bowl, nine rings, a flame and a jewel.
fn rings(s: &mut Site, lo: f32, h: f32) {
    let bronze = [104, 116, 96];
    let n = s.steps(10, 8, 6);
    s.block(bronze, [0., 0., 0.13 * h, 0.13 * h], lo, lo + 0.07 * h);
    let mast = [
        (0.06 * h, lo + 0.07 * h),
        (0.02 * h, lo + 0.13 * h),
        (0.014 * h, lo + 0.94 * h),
        (0., lo + h),
    ];
    s.post(bronze, Vec2::ZERO, &mast, n);
    for k in 0..s.steps(9, 5, 0) {
        let t = k as f32 / (s.steps(9, 5, 1) - 1) as f32;
        let y = lo + h * (0.2 + 0.48 * t);
        let r = h * (0.062 - 0.024 * t);
        s.post(bronze, Vec2::ZERO, &[(r, y), (r, y + 0.02 * h)], n);
    }
}
