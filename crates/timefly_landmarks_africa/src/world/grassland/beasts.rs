//! Everybody with four legs, and two sorts with two.
use super::*;

/// What an animal is like, once you've stopped minding about the details.
#[derive(Clone, Copy)]
pub(in crate::world) struct Beast {
    pub coat: Colour,
    /// How long, how high at the back and how wide.
    pub size: [f32; 3],
    /// How long its horns are, or none.
    pub horns: f32,
}

pub(in crate::world) const KOB: Beast = Beast {
    coat: [186, 122, 70],
    size: [1.2, 0.95, 0.42],
    horns: 0.5,
};
/// A white-eared kob in his best black coat.
pub(in crate::world) const KOB_BLACK: Beast = Beast {
    coat: [74, 60, 54],
    ..KOB
};
pub(in crate::world) const LION: Beast = Beast {
    coat: [206, 166, 102],
    size: [1.5, 0.95, 0.5],
    horns: 0.,
};
pub(in crate::world) const WILDEBEEST: Beast = Beast {
    coat: [92, 90, 94],
    size: [1.8, 1.25, 0.56],
    horns: 0.35,
};
pub(in crate::world) const RHINO: Beast = Beast {
    coat: [134, 128, 122],
    size: [3., 1.6, 1.2],
    horns: 0.,
};

/// One of them, standing at `p` and looking along `turn`. From far away it's only a dot.
pub(in crate::world) fn beast(s: &mut Site, b: Beast, p: Vec2, turn: f32, lo: f32) {
    if !s.full() {
        return;
    }
    let [l, h, w] = b.size;
    let (c, near) = (b.coat, s.near());
    s.placed(p, turn, |s| {
        let belly = lo + if near { 0.46 * h } else { 0.1 };
        s.block(c, [0., 0., l, w], belly, lo + h);
        if !near {
            return;
        }
        for (x, z) in [(-0.42, -0.3), (0.42, -0.3), (0.42, 0.3), (-0.42, 0.3)] {
            s.block(
                c,
                [x * l, z * w, 0.09 * l, 0.24 * w],
                lo - 0.1,
                lo + 0.5 * h,
            );
        }
        s.block(
            c,
            [0.62 * l, 0., 0.36 * l, 0.5 * w],
            lo + 0.84 * h,
            lo + 1.24 * h,
        );
        if b.horns > 0. {
            for z in [-1., 1.] {
                s.rod(
                    [62, 54, 50],
                    Vec3::new(0.56 * l, lo + 1.2 * h, 0.1 * z),
                    Vec3::new(0.46 * l, lo + 1.2 * h + b.horns, 0.24 * z),
                    0.03,
                );
            }
        }
    });
}

/// A rhinoceros: like the others, but with one more thing on the front.
pub(in crate::world) fn rhino(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    beast(s, RHINO, p, turn, lo);
    if s.near() {
        s.placed(p, turn, |s| {
            for (x, h) in [(2.3, 0.7), (1.9, 0.4)] {
                s.taper(
                    [166, 158, 146],
                    [x, 0., 0.24, 0.22],
                    lo + 1.9,
                    lo + 1.95 + h,
                    [0.04, 0.04],
                );
            }
        });
    }
}

/// An elephant `k` of full size.
pub(in crate::world) fn elephant(s: &mut Site, p: Vec2, turn: f32, lo: f32, k: f32) {
    if !s.full() {
        return;
    }
    let c = [138, 128, 122];
    let near = s.near();
    s.placed(p, turn, |s| {
        s.block(
            c,
            [0., 0., 3.8 * k, 2. * k],
            lo + if near { 1.3 * k } else { 0.1 },
            lo + 3.1 * k,
        );
        s.block(
            c,
            [2.3 * k, 0., 1.3 * k, 1.1 * k],
            lo + 2. * k,
            lo + 3.4 * k,
        );
        if !near {
            return;
        }
        for (x, z) in [(-1.4, -0.6), (1.4, -0.6), (1.4, 0.6), (-1.4, 0.6)] {
            s.block(c, [x * k, z * k, 0.7 * k, 0.65 * k], lo - 0.1, lo + 1.5 * k);
        }
        s.beam(
            c,
            Vec3::new(2.8 * k, lo + 2.4 * k, 0.),
            Vec3::new(3.1 * k, lo + 0.4 * k, 0.),
            0.2 * k,
        );
        for z in [-1., 1.] {
            s.block(
                tone(c, -12),
                [1.9 * k, 0.72 * z * k, 0.9 * k, 0.16 * k],
                lo + 1.7 * k,
                lo + 3.2 * k,
            );
            s.rod(
                LIME,
                Vec3::new(2.8 * k, lo + 2.1 * k, 0.36 * z * k),
                Vec3::new(3.6 * k, lo + 1.7 * k, 0.4 * z * k),
                0.08 * k,
            );
        }
    });
}

/// A hippopotamus with most of itself under the water, which is at `lo`.
pub(in crate::world) fn hippo(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [128, 98, 94];
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 2.2, 1.2], lo - 0.2, lo + 0.45);
        s.block(c, [1.7, 0., 1., 0.7], lo - 0.2, lo + 0.4);
        for z in [-0.24, 0.24] {
            s.block(tone(c, -18), [1.35, z, 0.14, 0.12], lo + 0.3, lo + 0.58);
        }
    });
}

/// A crocodile, flat out.
pub(in crate::world) fn croc(s: &mut Site, p: Vec2, turn: f32, lo: f32) {
    if !s.near() {
        return;
    }
    let c = [104, 108, 82];
    s.placed(p, turn, |s| {
        s.taper(c, [0., 0., 1.9, 0.8], lo - 0.1, lo + 0.4, [1.7, 0.4]);
        s.block(c, [1.5, 0., 1.2, 0.4], lo - 0.1, lo + 0.26);
        s.beam(
            c,
            Vec3::new(-0.8, lo + 0.14, 0.),
            Vec3::new(-2.6, lo + 0.05, 0.4),
            0.14,
        );
    });
}

/// A flamingo or a pelican: a body on a stick, or without one.
pub(in crate::world) fn bird(s: &mut Site, c: Colour, p: Vec2, turn: f32, lo: f32, legs: f32) {
    if !s.near() {
        return;
    }
    s.placed(p, turn, |s| {
        s.block(c, [0., 0., 0.62, 0.34], lo + legs, lo + legs + 0.34);
        if legs > 0. {
            s.block(
                [206, 122, 122],
                [0., 0., 0.06, 0.06],
                lo - 0.1,
                lo + legs + 0.1,
            );
        }
        s.rod(
            c,
            Vec3::new(0.26, lo + legs + 0.2, 0.),
            Vec3::new(0.42, lo + 1.5 * legs + 0.72, 0.),
            0.05,
        );
        s.block(
            [226, 164, 92],
            [0.6, 0., 0.42, 0.1],
            lo + 1.5 * legs + 0.6,
            lo + 1.5 * legs + 0.74,
        );
    });
}
