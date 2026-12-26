//! Three high places: the Kaas plateau in flower, the last ice near the top of New Guinea, and the
//! tiny wood along the ridge of Mount Hamiguitan.
use super::*;

/// Kaas after the rains: sheets of dark rock with a skin of soil, and flowers in every hollow.
pub(super) fn flowers(s: &mut Site) {
    let half = 58.;
    s.block([126, 130, 78], [0., 0., 2. * half, 2. * half], 0., LOW);
    let blot = |i: usize, r: f32| -> (Vec2, Vec<Vec2>) {
        let p = Vec2::new(spread(i * 19 + 3), spread(i * 31 + 8)) - 0.5;
        let p = p * 2. * (half - r - 1.);
        let ring = (0..14).map(|k| {
            let way = radial(k, 14);
            p + way * r * (0.72 + 0.28 * waves(way * 2.4 + i as f32)) * Vec2::new(1., 0.7)
        });
        (p, ring.collect())
    };
    for i in 0..13 {
        let (_, ring) = blot(i, 7. + 6. * spread(i * 3));
        s.polygon([92, 82, 74], &ring, 0.3, 0.74 + 0.004 * i as f32);
    }
    for i in 13..19 {
        let (_, ring) = blot(i, 3.6 + 2. * spread(i));
        s.polygon(WATER, &ring, 0.3, 0.77 + 0.002 * i as f32);
    }
    // Balsam, pipewort, yellow smithia and bladderwort, each in crowds of its own.
    let kinds: [Colour; 4] = [
        [206, 112, 178],
        [240, 240, 228],
        [236, 200, 60],
        [116, 92, 190],
    ];
    let crowds = 34;
    for i in 0..crowds {
        let r = 5. + 4.5 * spread(i * 5 + 2);
        let (mid, ring) = blot(i + 40, r);
        let c = kinds[i % 4];
        let tint: Colour =
            std::array::from_fn(|k| ((c[k] as u16 * 2 + [104, 124, 66][k] as u16 * 3) / 5) as u8);
        s.polygon(tint, &ring, 0.3, 0.68 + 0.0012 * i as f32);
        for k in 0..s.steps(110, 26, 0) {
            let far = radial(k * 7 + i, 23) * r * 0.86 * spread(k * 13 + i).sqrt();
            let p = mid + far * Vec2::new(1., 0.7);
            let h = [0.34, 0.2, 0.26, 0.16][i % 4] * (0.8 + 0.5 * spread(k * 3 + i));
            flower(s, c, p, h);
        }
    }
    // One thorn bush, bent by the wind.
    for (i, p) in [[-40., 31.], [36., -44.], [47., 22.]]
        .into_iter()
        .enumerate()
    {
        s.forest_tree(p.into(), 0.5, 3.4 - 0.4 * i as f32, i);
    }
}

/// A stalk and an open head, four petals round.
fn flower(s: &mut Site, c: Colour, p: Vec2, h: f32) {
    let head = point(p, 0.7 + h);
    let r = 0.045 + 0.13 * h;
    let ring = |i: usize| head + point(radial(i, 4) * r, 0.3 * r);
    for i in 0..4 {
        for up in [Vec3::Y, Vec3::NEG_Y] {
            face(s.m.part(c), &[head, ring(i), ring(i + 1)], up);
        }
    }
    let wide = Vec3::X * 0.012;
    let foot = point(p, 0.66);
    for out in [Vec3::Z, Vec3::NEG_Z] {
        let stalk = [foot - wide, foot + wide, head + wide, head - wide];
        face(s.m.part([92, 122, 60]), &stalk, out);
    }
}

const MASSIF: Vec2 = Vec2::new(420., 330.);
const CREST: f32 = -165.;
const PEAK: f32 = 259.;

/// The mountainside under the ice: a crest along `x` that falls gently to `+z` and sheer behind.
fn mountain(p: Vec2) -> f32 {
    let along = (1. - (p.x.abs() / MASSIF.x).powi(4)).max(0.);
    let z = p.y - CREST - 16. * (0.013 * p.x).sin();
    let fall = if z > 0. {
        1. - eased(-120., 470., z) * 1.09
    } else {
        1. - eased(20., 160., -z)
    };
    let crest = 196. + 14. * (0.021 * p.x + 1.).sin() + 8. * (0.055 * p.x).sin();
    let high = crest * fall.max(0.) * along;
    // Ribs of limestone run down the slope.
    let rib = 7. * (0.05 * p.x + 0.6 * (0.02 * p.y).sin()).sin() + 3. * waves(p * 0.05);
    let edge = (p.abs() / MASSIF).max_element();
    (high + rib * (high / 90.).min(1.) * (1. - eased(0.85, 1., edge))).max(LOW)
}

pub(super) fn glacier(s: &mut Site) {
    s.land(MASSIF, [70, 56], mountain, |p, steep| {
        let bed = (0.22 * mountain(p) + 2.4 * waves(p * 0.021)).sin()
            + 0.5 * (spread(p.dot(Vec2::new(7.3, 3.1)).abs() as usize) - 0.5);
        Some(match (steep > 0.62, bed > 0.25) {
            (true, true) => [138, 134, 126],
            (true, false) => [116, 113, 108],
            (false, true) => [150, 146, 134],
            _ => [128, 126, 116],
        })
    });
    s.heap(MASSIF, 15., mountain);
    // The top stands clear of the ice in every age.
    let top = Vec2::new(118., CREST + 8.);
    s.post(
        [116, 113, 108],
        top,
        &[(34., 150.), (19., 222.), (5., PEAK - 5.), (0., PEAK)],
        s.steps(9, 7, 5),
    );
    // The ice: its middle, how far it reaches each way, and how thick it is.
    let (mid, reach, thick) = match s.phase.unwrap_or("now") {
        "first" => (Vec2::new(-6., 20.), Vec2::new(406., 290.), 46.),
        "climbed" => (Vec2::new(-16., -8.), Vec2::new(384., 236.), 40.),
        "melting" => (Vec2::new(-20., -32.), Vec2::new(350., 176.), 30.),
        _ => (Vec2::new(-46., -84.), Vec2::new(222., 52.), 15.),
    };
    let depth = |p: Vec2| {
        let q = (p - mid) / reach;
        let ragged = 0.1 * (0.045 * p.x).sin() + 0.07 * (0.031 * p.y + 0.09 * p.x).sin();
        let r = q.length() + ragged;
        (r < 1.).then(|| thick * (1. - r * r).max(0.).sqrt())
    };
    let ice = |p: Vec2| mountain(p) + depth(p).unwrap_or(-3.).min(0.6 * mountain(p));
    // Laid about its own middle, so that small ice is drawn as finely as large.
    s.placed(mid, 0., |s| {
        s.land(
            reach,
            [80, 64],
            |p| ice(p + mid),
            |p, steep| {
                let p = p + mid;
                depth(p)?;
                let crack = (0.16 * p.y + 1.1 * (0.02 * p.x).sin()).sin() > 0.93;
                Some(match (crack, steep > 0.5) {
                    (true, _) => [164, 200, 214],
                    (_, true) => [212, 228, 234],
                    _ => [234, 241, 244],
                })
            },
        );
    });
    s.heap(
        MASSIF,
        15.,
        |p| if depth(p).is_some() { ice(p) } else { 0. },
    );
    // Pools of melt water below what is left.
    if s.phase == Some("now") {
        for (x, z, r) in [(-150., 60., 17.), (-60., 96., 24.), (90., 74., 15.)] {
            let p = Vec2::new(x, z);
            let y = mountain(p) + 1.;
            s.post(
                [92, 150, 150],
                p,
                &[(r, y - 14.), (r, y), (0., y)],
                s.steps(14, 10, 7),
            );
        }
    }
}

/// A wood of old trees that reach a person's chest, with pitcher plants under them.
pub(super) fn pygmy_wood(s: &mut Site) {
    let half = Vec2::splat(34.);
    let rise = |p: Vec2| {
        let edge = 1. - eased(0.6, 1., (p.abs() / half).max_element());
        LOW + edge * (1.3 + 0.8 * waves(p * 0.13))
    };
    s.land(half, [44, 44], rise, |p, _| {
        let fleck = spread(p.dot(Vec2::new(73., 31.)).abs() as usize) - 0.5;
        let bare = waves(p * 0.31 + 4.) + 0.7 * fleck > 0.42;
        Some(if bare { [150, 92, 60] } else { [98, 106, 62] })
    });
    s.heap(half, 4., rise);
    let tall = |i: usize| {
        if i == 0 {
            1.9
        } else {
            0.8 + 0.95 * spread(i * 3)
        }
    };
    for i in 0..s.steps(390, 200, 70) {
        let p = (Vec2::new(spread(i * 23 + 1), spread(i * 41 + 6)) - 0.5) * 65.;
        if waves(p * 0.31 + 4.) < 0.42 || i == 0 {
            let q = if i == 0 { Vec2::new(2., 3.) } else { p };
            bonsai(s, q, rise(q), tall(i), i);
        }
    }
    for i in 0..s.steps(56, 30, 0) {
        let p = (Vec2::new(spread(i * 37 + 9), spread(i * 11 + 4)) - 0.5) * 50.;
        for k in 0..4 {
            let q = p + radial(k * 2 + i, 9) * (0.16 + 0.1 * k as f32);
            pitcher(s, q, rise(q), 0.15 + 0.13 * spread(i + k), radial(k + i, 9));
        }
    }
}

/// A crooked trunk under flat pads of leaves.
fn bonsai(s: &mut Site, p: Vec2, lo: f32, h: f32, seed: usize) {
    let lean = radial(seed * 4, 11) * 0.18 * h;
    let knee = point(p + lean, lo + 0.45 * h);
    let r = 0.035 * h + 0.01;
    s.rod(BARK, point(p, lo - 0.1), knee, r);
    s.rod(BARK, knee, point(p, lo + 0.85 * h), 0.7 * r);
    let n = s.steps(6, 5, 4);
    let greens: [Colour; 3] = [[74, 98, 52], [96, 116, 58], [118, 104, 60]];
    for (k, (off, y, wide)) in [(0., 1., 0.42), (1.5, 0.74, 0.3), (-1.2, 0.6, 0.26)]
        .into_iter()
        .take(s.steps(3, 2, 1))
        .enumerate()
    {
        let y = lo + y * h;
        let w = wide * h;
        let pad = [
            (0.4 * w, y - 0.24 * h),
            (w, y - 0.14 * h),
            (0.6 * w, y - 0.03 * h),
            (0., y),
        ];
        s.post(greens[(seed + k) % 3], p + lean * off, &pad, n);
    }
}

/// A jug that a leaf has made, half full, with its lid up.
fn pitcher(s: &mut Site, p: Vec2, lo: f32, h: f32, out: Vec2) {
    let w = 0.28 * h;
    let red: Colour = [150, 52, 44];
    let jug = [
        (0.3 * w, lo),
        (w, lo + 0.35 * h),
        (0.74 * w, lo + 0.72 * h),
        (0.95 * w, lo + 0.8 * h),
        (0.6 * w, lo + 0.78 * h),
        (0., lo + 0.5 * h),
    ];
    s.post([164, 122, 62], p, &jug, s.steps(8, 6, 4));
    let hinge = point(p - out * 0.8 * w, lo + 0.8 * h);
    let side = point(out.perp() * 0.7 * w, 0.);
    let tip = hinge + point(out * 0.7 * w, 0.3 * h);
    for way in [Vec3::Y, Vec3::NEG_Y] {
        face(s.m.part(red), &[hinge - side, hinge + side, tip], way);
    }
}
