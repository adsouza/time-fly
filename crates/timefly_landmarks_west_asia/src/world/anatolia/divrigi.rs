//! Divriği's Great Mosque and hospital, two buildings under one roof, with doorways carved so deep
//! that the stone looks like lace.
use super::*;

const STONE_WARM: Colour = [206, 180, 138];
const LACE: Colour = [222, 200, 160];
const SHADOW: Colour = [142, 112, 78];

/// The building: half its length along local `x` (north is `+`), half its width, the parapet.
const HALF: Vec2 = Vec2::new(31.6, 16.);
const TOP: f32 = 10.6;

pub(super) fn mosque(s: &mut Site) {
    let late = s.phase == Some("minaret");
    s.with_finish(Finish::Stone, |s| {
        s.block(
            STONE_WARM,
            [0., 0., 2. * HALF.x + 0.8, 2. * HALF.y + 0.8],
            0.,
            0.9,
        );
        s.block(STONE_WARM, [0., 0., 2. * HALF.x, 2. * HALF.y], 0.9, TOP);
        // Low humps of the vaults under the flat stone roof.
        s.block(
            PALE,
            [0., 0., 2. * HALF.x - 1.4, 2. * HALF.y - 1.4],
            TOP,
            TOP + 0.25,
        );
        for (x, z) in [(1., -1.), (1., 1.), (-1., -1.), (-1., 1.)] {
            let p = Vec2::new(x * (HALF.x + 0.1), z * (HALF.y + 0.1));
            s.turn(STONE_WARM, p.into(), &[(1.7, 0.), (1.45, TOP + 0.4)]);
        }
        for x in [-8., 8., 20.] {
            s.block(STONE_WARM, [x, HALF.y + 0.4, 2., 1.6], 0., TOP - 1.);
        }
    });
    let bays: Vec<Vec2> = (0..5)
        .flat_map(|i| (0..5).map(move |k| Vec2::new(-1. + 6.6 * i as f32, 6. * (k as f32 - 2.))))
        .collect();
    for (i, p) in bays.into_iter().enumerate() {
        if i != 2 && i != 12 {
            s.roundel(
                PALE,
                p.into(),
                &[(2.2, TOP + 0.2), (1.6, TOP + 0.75), (0., TOP + 1.)],
            );
        }
    }
    s.with_finish(Finish::Stone, |s| {
        // The cone over the mihrab, and the little lantern over the middle bay, once open to snow.
        let at = [-1., 0.];
        castles::round(
            &mut s.m,
            STONE_WARM,
            at.into(),
            &[(4., TOP), (3.8, TOP + 4.2), (4.1, TOP + 4.6)],
            8,
        );
        castles::round(
            &mut s.m,
            LACE,
            at.into(),
            &[(4.1, TOP + 4.6), (0., TOP + 11.4)],
            8,
        );
        let at = [12.2, 0.];
        castles::round(
            &mut s.m,
            STONE_WARM,
            at.into(),
            &[(2.3, TOP), (2.2, TOP + 1.8)],
            8,
        );
        castles::round(
            &mut s.m,
            LACE,
            at.into(),
            &[(2.5, TOP + 1.8), (0., TOP + 4.6)],
            8,
        );
        // The hospital's, over its inner pool.
        let at = [-20., 0.];
        castles::round(
            &mut s.m,
            STONE_WARM,
            at.into(),
            &[(2.6, TOP), (2.5, TOP + 1.4)],
            8,
        );
        castles::round(
            &mut s.m,
            LACE,
            at.into(),
            &[(2.8, TOP + 1.4), (0., TOP + 3.8)],
            8,
        );
    });
    if !late {
        // The first minaret, at the same corner.
        minaret(s, 1.5, 24.);
    } else {
        s.with_finish(Finish::Stone, |s| {
            let p = [HALF.x + 0.4, -HALF.y - 0.4];
            s.turn(
                STONE_WARM,
                p,
                &[(3.6, 0.), (3.3, TOP + 1.), (2.2, TOP + 2.4)],
            );
        });
        minaret(s, 1.6, 30.);
    }
    portal(s, Vec2::new(HALF.x, 0.), Vec2::X, [10.6, 14.5], true);
    portal(s, Vec2::new(12., -HALF.y), Vec2::NEG_Y, [7.4, 11.6], false);
    portal(s, Vec2::new(-20., -HALF.y), Vec2::NEG_Y, [10.4, 14.], true);
    // Few windows: the walls are plain, which sets the doorways off.
    for (x, z) in [
        (-28., -1.),
        (-11., -1.),
        (2., -1.),
        (24., -1.),
        (-26., 1.),
        (-14., 1.),
        (2., 1.),
        (14., 1.),
        (26., 1.),
    ] {
        let at = Vec3::new(x, 5., z * HALF.y);
        s.relief(LACE, at, Vec2::Y * z, &arch(1.7, 2.7, true, 4), 0.1);
        s.relief(
            DARK,
            at + Vec3::Y * 0.3,
            Vec2::Y * z,
            &arch(0.9, 2., true, 4),
            0.14,
        );
    }
}

fn minaret(s: &mut Site, r: f32, h: f32) {
    let p = [HALF.x + 0.4, -HALF.y - 0.4];
    let deck = h - 7.;
    s.with_finish(Finish::Stone, |s| {
        s.turn(
            STONE_WARM,
            p,
            &[
                (r, TOP),
                (0.9 * r, deck - 1.),
                (1.6 * r, deck),
                (1.6 * r, deck + 1.),
            ],
        );
        s.turn(STONE_WARM, p, &[(0.75 * r, deck), (0.72 * r, h - 3.4)]);
    });
    s.turn(SHADOW, p, &[(0.95 * r, h - 3.4), (0., h)]);
}

/// A tall doorway, set in a block that stands out from the wall and over the roof: frames within
/// frames, a pointed arch, and leaves, stars and discs carved almost free of the stone.
fn portal(s: &mut Site, at: Vec2, out: Vec2, [w, h]: [f32; 2], rich: bool) {
    let across = out.perp();
    let deep = 1.6;
    let mid = at + out * (0.5 * deep - 0.6);
    let size = across.abs() * w + out.abs() * (deep + 1.2);
    s.with_finish(Finish::Stone, |s| {
        s.block(STONE_WARM, [mid.x, mid.y, size.x, size.y], 0., h)
    });
    let front = point(at + out * deep, 0.9);
    let n = s.steps(7, 5, 3);
    // Bands of the frame, each a step back from the one outside it.
    for (i, c) in [LACE, SHADOW, LACE, SHADOW].into_iter().enumerate() {
        let i = i as f32;
        let (w, h) = (w - 0.7 - 1.05 * i, h - 1.7 - 0.95 * i);
        let line = [
            Vec2::new(-0.5 * w, 0.),
            Vec2::new(0.5 * w, 0.),
            Vec2::new(0.5 * w, h),
            Vec2::new(-0.5 * w, h),
        ];
        s.relief(c, front, out, &line, 0.06 + 0.05 * i);
    }
    let (w1, h1) = (0.52 * w, 0.66 * h);
    s.relief(LACE, front, out, &arch(w1, h1, true, n), 0.32);
    s.relief(
        SHADOW,
        front,
        out,
        &arch(0.8 * w1, 0.88 * h1, true, n),
        0.36,
    );
    let (dw, dh) = (0.36 * w1.max(5.), 0.4 * h1);
    s.relief(
        DARK,
        front,
        out,
        &arch(dw.max(1.8), dh.max(2.9), false, n),
        0.42,
    );
    if !s.near() {
        return;
    }
    let lay = |u: f32, y: f32, d: f32| front + point(across * u + out * d, y);
    // A disc: a flat eight-sided boss, or a leaf when it is long.
    let boss = |s: &mut Site, u: f32, y: f32, [a, b]: [f32; 2], lean: f32, d: f32| {
        let line: Vec<_> = (0..8)
            .map(|i| Vec2::from_angle(lean).rotate(radial(i, 8) * Vec2::new(a, b)))
            .collect();
        s.relief(LACE, lay(u, y, 0.), out, &line, d);
    };
    for side in [-1., 1.] {
        // Great leaves climb both sides of the door.
        let rows = if rich { 6 } else { 4 };
        for i in 0..rows {
            let y = 1.4 + (h - 4.4) * i as f32 / rows as f32;
            let u = side * 0.36 * w;
            let big = if rich { 0.78 } else { 0.55 };
            boss(s, u, y, [big, 0.42 * big], side * 0.7, 0.62);
            boss(
                s,
                u - side * 0.25 * big,
                y + 0.9,
                [big * 0.8, 0.36 * big],
                PI - side * 0.8,
                0.54,
            );
            if s.full() {
                boss(s, u, y + 0.45, [0.2, 0.2], 0., 0.74);
            }
        }
        // Round shafts at the corners, and a huge disc hanging over each side of the arch.
        let p = at + across * side * 0.5 * w + out * deep;
        s.roundel(
            LACE,
            p.into(),
            &[(0.32, 0.), (0.32, h - 1.2), (0.5, h - 0.6), (0.5, h)],
        );
        if rich {
            boss(s, side * 0.24 * w, 0.72 * h, [1.05, 1.05], 0., 0.66);
            boss(s, side * 0.24 * w, 0.72 * h, [0.55, 0.55], 0.4, 0.8);
        }
    }
    // Stars along the band above the door.
    if s.full() {
        let count = 9;
        for i in 0..count {
            let u = (i as f32 - 0.5 * (count - 1) as f32) * 0.092 * w;
            for lean in [0., 0.785] {
                let r = 0.26;
                let line = [
                    Vec2::new(-r, -r),
                    Vec2::new(r, -r),
                    Vec2::new(r, r),
                    Vec2::new(-r, r),
                ]
                .map(|p| Vec2::from_angle(lean).rotate(p));
                s.relief(LACE, lay(u, h - 2.1, 0.), out, &line, 0.3);
            }
        }
    }
}
