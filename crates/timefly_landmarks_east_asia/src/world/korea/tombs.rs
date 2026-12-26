//! Kings under grass: Yi Seong-gye, the first of the Joseon kings, under silver grass from the
//! place where he was born, and the lords of Gaya in a line along a ridge. `+z` is south at the
//! king's mound, and `+x` is east on the ridge.
use super::*;

const SILVER: Colour = [168, 156, 108];
const LAWN: Colour = [118, 134, 72];
const HALF: Vec2 = Vec2::new(62., 140.);

/// The slope a king is laid on, `p` from the model's middle: level below, and a shelf above.
fn slope(p: Vec2) -> f32 {
    let side = eased(56., 26., p.x.abs());
    let up = 13. * eased(30., -66., p.y) * side;
    LOW + up
}

pub(super) fn kings_mound(s: &mut Site) {
    s.land(HALF, [36, 76], slope, |p, _| {
        Some(if p.x.abs() < 40. && p.y < 34. {
            LAWN
        } else {
            TURFED
        })
    });
    s.heap(
        HALF,
        5.,
        |p| if slope(p) > LOW + 0.3 { slope(p) } else { 0. },
    );
    let top = slope(Vec2::new(0., -86.));
    // The mound, with a stone skirt of twelve sides and a rail round it.
    let o = Vec2::new(0., -90.);
    s.post(
        GRANITE,
        o,
        &[(6.4, top - 1.), (6.4, top + 1.1), (6.1, top + 1.3)],
        12,
    );
    let n = s.steps(24, 16, 10);
    let dome = [
        (6.3, top + 1.2),
        (6., top + 2.4),
        (4.9, top + 3.9),
        (2.9, top + 5.1),
        (0., top + 5.7),
    ];
    s.post(SILVER, o, &dome, n);
    if s.near() {
        // Its grass has never been cut short, because he asked for that.
        for i in 0..s.steps(150, 60, 0) {
            let a = 2.4 * i as f32;
            let r = 5.9 * spread(i * 7 + 1).sqrt();
            let y = top + 1.6 + 4. * (1. - (r / 6.3).powi(2)).max(0.).sqrt();
            let p = o + Vec2::from_angle(a) * r;
            let blade = Vec3::new(0.3 * a.cos(), 1.1, 0.3 * a.sin());
            s.rod(
                [196, 184, 138],
                point(p, y - 0.3),
                point(p, y) + blade,
                0.06,
            );
        }
    }
    for k in 0..12 {
        let [a, b] = [k, k + 1].map(|k| o + radial(k, 12) * 8.2);
        s.block(GRANITE, [a.x, a.y, 0.4, 0.4], top - 0.4, top + 1.5);
        s.walling(GRANITE, [a, b], 0.22, [top + 0.8, top + 1.05]);
    }
    // Tigers look outward to keep things off; sheep look outward too, and are no help.
    for k in 0..8 {
        let p = o + radial(2 * k + 1, 16) * 10.6;
        beast(s, p, top, k);
    }
    for (a, b) in [
        ((-13., -80.), (-13., -102.)),
        ((-13., -102.), (13., -102.)),
        ((13., -102.), (13., -80.)),
    ] {
        s.walling(
            [176, 146, 116],
            [a.into(), b.into()],
            0.8,
            [top - 1.5, top + 1.9],
        );
        s.walling(TILE, [a.into(), b.into()], 1.3, [top + 1.9, top + 2.3]);
    }
    s.block(GRANITE, [0., -78., 3., 2.], top - 0.6, top + 0.8);
    let lamp = [
        (0.5, top - 0.4),
        (0.35, top + 0.6),
        (0.8, top + 1.3),
        (0.8, top + 2.),
        (1., top + 2.1),
        (0., top + 3.),
    ];
    s.post(GRANITE, Vec2::new(0., -72.), &lamp, 8);
    for (z, hat) in [(-73., 0.4), (-69., 0.7)] {
        for side in [-1., 1.] {
            let p = Vec2::new(side * 8., z);
            let y = slope(p);
            let man = [
                (0.55, y - 0.5),
                (0.5, y + 1.7),
                (0.3, y + 1.9),
                (0.36, y + 2.4),
                (0., y + 2.5 + hat),
            ];
            s.post(GRANITE, p, &man, s.steps(8, 6, 5));
            beast(s, p + Vec2::X * side * 2.6, y, 1);
        }
    }
    offering_hall(s);
    s.pines(HALF - 5., 190, [10., 15.], |p| {
        (p.x.abs() > 44. || p.y < -112.).then(|| slope(p))
    });
}

/// A stone animal on its own slab.
fn beast(s: &mut Site, p: Vec2, y: f32, k: usize) {
    s.block(GRANITE, [p.x, p.y, 1.5, 1.2], y - 0.6, y + 0.2);
    s.block(GRANITE, [p.x, p.y, 1.3, 0.7], y + 0.5, y + 1.2);
    s.block(GRANITE, [p.x, p.y, 1., 0.5], y + 0.1, y + 0.6);
    let side = if k.is_multiple_of(2) { 0.6 } else { -0.6 };
    s.block(GRANITE, [p.x + side, p.y, 0.5, 0.5], y + 1., y + 1.6);
}

/// Below: the red gate with no doors, the way in two heights (the high one is for the ghost), and
/// the hall shaped like a T.
fn offering_hall(s: &mut Site) {
    for x in [-3., 3.] {
        s.post(
            [158, 56, 44],
            Vec2::new(x, 118.),
            &[(0.3, 0.), (0.24, LOW + 8.4)],
            7,
        );
    }
    for y in [6.4, 7.6] {
        s.block(
            [158, 56, 44],
            [0., 118., 7.6, 0.24],
            LOW + y,
            LOW + y + 0.26,
        );
    }
    if s.near() {
        for i in 0..11 {
            let x = 0.6 * i as f32 - 3.;
            s.block([158, 56, 44], [x, 118., 0.12, 0.12], LOW + 6.2, LOW + 8.9);
        }
    }
    s.block(GRANITE, [-0.9, 89.5, 2., 56.], 0., LOW + 0.34);
    s.block(GRANITE, [0.9, 89.5, 1.6, 56.], 0., LOW + 0.16);
    s.block(GRANITE, [0., 51., 14., 9.], 0., LOW + 1.1);
    s.block(GRANITE, [0., 58., 7., 9.], 0., LOW + 1.1);
    s.hall(PAINTED, [0., 50., 9., 5.4], LOW + 1.1, 3, [3.2, 3.2]);
    for z in [55.4, 58.4, 61.4] {
        for x in [-2.2, 2.2] {
            s.block(PAINTED.post, [x, z, 0.36, 0.36], LOW + 1., LOW + 4.3);
        }
    }
    s.placed(Vec2::new(0., 57.8), 0.5 * PI, |s| {
        s.with_finish(Finish::RoofTile, |s| {
            s.gable(TILE, [0., 0., 10., 7.2], LOW + 4.3, 2.4)
        });
    });
    s.block(GRANITE, [15., 53., 5., 5.], 0., LOW + 0.6);
    s.hall(PAINTED, [15., 53., 3.6, 3.6], LOW + 0.6, 3, [2.6, 2.6]);
}

/// Where the ridge of Jisan-dong runs, from its high end down, and each mound on it: how far along,
/// how far to the side, and its radius.
const RIDGE: [Vec2; 6] = [
    Vec2::new(-84., -92.),
    Vec2::new(-50., -58.),
    Vec2::new(-22., -20.),
    Vec2::new(0., 22.),
    Vec2::new(30., 58.),
    Vec2::new(70., 86.),
];
const MOUNDS: [[f32; 3]; 17] = [
    [0.03, 0., 9.],
    [0.13, -1., 12.],
    [0.25, 1., 13.5],
    [0.38, 0., 11.],
    [0.5, -1., 12.5],
    [0.63, 1., 10.],
    [0.75, 0., 8.5],
    [0.87, -1., 7.5],
    [0.19, 21., 5.],
    [0.3, -23., 5.5],
    [0.43, 22., 5.],
    [0.55, -22., 4.5],
    [0.68, 20., 4.5],
    [0.8, 17., 4.],
    [0.35, 32., 3.6],
    [0.6, 33., 3.6],
    [0.7, -21., 4.],
];

/// The point `t` along the ridge, and which way the ridge runs there.
fn along(t: f32) -> (Vec2, Vec2) {
    let u = t.clamp(0., 0.999) * 5.;
    let i = u as usize;
    let (a, b) = (RIDGE[i], RIDGE[i + 1]);
    (a.lerp(b, u - i as f32), (b - a).normalize())
}

const WIDE: Vec2 = Vec2::new(100., 110.);

/// How high the hill is at `p`.
fn hill(p: Vec2) -> f32 {
    let (near, t) = (0..=60)
        .map(|k| k as f32 / 60.)
        .map(|t| (along(t).0.distance(p), t))
        .fold((f32::MAX, 0.), |a, b| if b.0 < a.0 { b } else { a });
    LOW + (44. - 40. * t) * eased(62., 6., near)
}

pub(super) fn ridge_of_mounds(s: &mut Site) {
    s.land(WIDE, [48, 52], hill, |_, _| Some(LAWN));
    s.heap(WIDE, 6., |p| if hill(p) > LOW + 0.3 { hill(p) } else { 0. });
    let c = if s.phase == Some("new") {
        [160, 140, 104]
    } else {
        LAWN.map(|v| v - 6)
    };
    let mut taken = Vec::new();
    for (i, &[t, side, r]) in MOUNDS.iter().enumerate() {
        let (p, way) = along(t);
        let p = p + way.perp() * side;
        let y = hill(p);
        let h = 0.42 * r;
        // A band of earth goes down below the slope on its low side.
        let line = [
            (1.06 * r, y - 5.),
            (r, y - 0.2),
            (0.9 * r, y + 0.42 * h),
            (0.62 * r, y + 0.8 * h),
            (0.3 * r, y + 0.97 * h),
            (0., y + h),
        ];
        let n = s.steps(24, 16, 10);
        s.post(c, p, &line, n);
        if s.phase == Some("new") && i < 8 {
            for k in 0..n {
                let q = p + radial(k, n) * (r + 0.2);
                s.block(GRANITE, [q.x, q.y, 1.2, 1.2], y - 3., y + 0.4);
            }
        }
        taken.push((p, r));
    }
    s.pines(WIDE - 4., 110, [8., 12.], |p| {
        let free = taken.iter().all(|&(q, r)| p.distance(q) > r + 6.);
        let y = hill(p);
        (free && y < LOW + 9.).then_some(y)
    });
}
