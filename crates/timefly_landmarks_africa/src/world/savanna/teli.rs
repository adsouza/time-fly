//! Teli, under the cliff of Bandiagara. The Tellem put granaries in a long hollow of the rock, the
//! Dogon built a village below and round them, and in the 20th century they moved down to the plain.
//!
//! `+x` is east, `+z` south, away from the cliff. The village stands on the ground as the region
//! draws it.
use super::teli_lie::LIE;
use super::*;

const ROCK: Colour = [186, 142, 106];
const ROCK_DARK: Colour = [150, 110, 84];
const SHADE: Colour = [96, 70, 56];
const EARTH: Colour = [182, 140, 100];

/// The hollow's floor and roof over the foot of the cliff, and the higher, narrower one's.
const LEDGE: [f32; 2] = [24., 38.];
const SLOT: [f32; 2] = [50., 56.];
/// Where the cliff's face, the hollow's back and the cliff's own back stand.
const FACE: f32 = -34.;
const DEEP: f32 = -52.;
const BACK: f32 = -100.;

pub(super) fn village(s: &mut Site) {
    let stage = s.phase.unwrap_or("now");
    let foot = LIE.at(Vec2::new(0., -20.));
    s.with_finish(Finish::Stone, |s| {
        cliff(s, foot);
        talus(s, foot);
    });
    s.with_finish(Finish::Plaster, |s| {
        granaries(s, foot, stage);
        if stage != "tellem" {
            old_village(s, stage);
        }
        if stage == "now" {
            plain(s);
        }
    });
}

/// A wall of rock 100 m high in upright ribs, set back at both ends until the hill takes over.
fn cliff(s: &mut Site, foot: f32) {
    let n = s.steps(26, 20, 13);
    let wide = 156. / n as f32;
    let top = LIE.at(Vec2::new(0., BACK)) + 4.;
    for i in 0..n {
        let x = -78. + wide * (i as f32 + 0.5);
        let end = ((x.abs() - 50.) / 28.).max(0.);
        let front = FACE - 40. * end * end - 3. * spread(i * 7);
        let c = if i % 3 == 0 { ROCK_DARK } else { ROCK };
        let crest = top - 6. * spread(i * 11) - 8. * end;
        let open = x.abs() < 46.;
        let mut rib = |lo: f32, hi: f32, front: f32| {
            let l = front - BACK;
            s.block(c, [x, 0.5 * (front + BACK), wide + 0.1, l], lo, hi);
        };
        if !open {
            rib(0., crest, front);
            continue;
        }
        let bulge = 1.4 * spread(i * 5);
        rib(0., foot + LEDGE[0], FACE + bulge);
        rib(foot + LEDGE[0], foot + LEDGE[1], DEEP);
        rib(foot + LEDGE[1], foot + SLOT[0], front + 2.6);
        let narrow = x.abs() < 30.;
        rib(
            foot + SLOT[0],
            foot + SLOT[1],
            if narrow { DEEP + 11. } else { front + 1. },
        );
        rib(foot + SLOT[1], crest, front + 1.6);
        if s.near() {
            // The back of the hollow is nearly black.
            let at = Vec3::new(x, foot + LEDGE[0], DEEP);
            pane(s, SHADE, at, Vec2::Y, [wide, LEDGE[1] - LEDGE[0]]);
        }
    }
}

/// Fallen blocks at the cliff's foot.
fn talus(s: &mut Site, foot: f32) {
    for i in 0..s.steps(70, 40, 16) {
        let x = -74. + 148. * spread(i * 13 + 1);
        let t = spread(i * 7 + 3);
        let p = Vec2::new(x, FACE + 2. + 22. * t * t);
        let y = LIE.at(p);
        let high = (foot + 8. * (1. - t) * (1. - t) - y).max(0.) + 0.8 + 1.4 * spread(i * 3);
        let r = 2.4 + 3. * spread(i * 5) + 0.3 * high;
        s.placed(p, spread(i) * PI, |s| {
            let c = if i % 2 == 0 { ROCK_DARK } else { ROCK };
            s.taper(
                c,
                [0., 0., 2. * r, 1.5 * r],
                y - 3.,
                y + high,
                [1.1 * r, 0.7 * r],
            );
        });
    }
}

/// Granaries in the hollows: the Tellem's are round, the Dogon's square.
fn granaries(s: &mut Site, foot: f32, stage: &str) {
    let floor = foot + LEDGE[0];
    let n = if stage == "tellem" { 13 } else { 27 };
    for i in 0..n {
        let x = -42. + 84. * (i as f32 + 0.5) / n as f32;
        let z = -40. - 7. * spread(i * 3);
        let h = 4. + 4. * spread(i * 7);
        if stage == "tellem" || i % 4 == 1 {
            let r = 1.2 + 0.4 * spread(i);
            let line = [
                (r, floor),
                (1.1 * r, floor + 0.6 * h),
                (0.6 * r, floor + 0.92 * h),
                (0., floor + h),
            ];
            s.post(EARTH, Vec2::new(x, z), &line, s.steps(12, 8, 5));
        } else {
            let w = 2.3 + 0.7 * spread(i * 5);
            s.taper(EARTH, [x, z, w, w], floor, floor + h, [0.86 * w, 0.86 * w]);
            s.block(
                BANCO_DARK,
                [x, z, 0.95 * w, 0.95 * w],
                floor + h,
                floor + h + 0.25,
            );
        }
        let front = Vec3::new(x, floor + 0.55 * h, z + 1.55);
        pane(s, SHADE, front, Vec2::Y, [0.55, 0.7]);
    }
    let floor = foot + SLOT[0];
    for i in 0..9 {
        let x = -26. + 6.4 * i as f32;
        let r = 1. + 0.3 * spread(i * 3);
        let line = [
            (r, floor),
            (r, floor + 2.4),
            (0.5 * r, floor + 3.4),
            (0., floor + 3.7),
        ];
        s.post(EARTH, Vec2::new(x, -38.6), &line, s.steps(10, 7, 5));
    }
}

/// A square granary under a pointed hat of straw.
fn granary(s: &mut Site, p: Vec2, seed: usize, hat: bool) {
    let y = LIE.at(p);
    let w = 2. + 0.7 * spread(seed * 3);
    let h = 3.6 + 1.6 * spread(seed * 5);
    s.block(ROCK_DARK, [p.x, p.y, w + 0.3, w + 0.3], y - 2., y + 0.5);
    s.taper(EARTH, [p.x, p.y, w, w], y + 0.5, y + h, [0.9 * w, 0.9 * w]);
    if hat {
        let line = [
            (0.98 * w, y + h - 0.4),
            (0.5 * w, y + h + 1.1),
            (0., y + h + 2.3),
        ];
        s.post(STRAW, p, &line, s.steps(10, 7, 5));
    }
    if s.near() {
        let at = Vec3::new(p.x, y + 0.55 * h, p.y + 0.48 * w);
        pane(s, SHADE, at, Vec2::Y, [0.6, 0.8]);
    }
}

fn house(s: &mut Site, p: Vec2, [l, w]: [f32; 2], seed: usize, share: f32) {
    let y = LIE.at(p);
    let h = (2.8 + 0.6 * spread(seed * 3)) * share;
    s.block(EARTH, [p.x, p.y, l, w], y - 2., y + h);
    if share < 1. || !s.near() {
        return;
    }
    s.room(
        EARTH,
        [p.x, p.y, l, w],
        0.3,
        [y + h, y + h + 0.4],
        [[0.; 2]; 4],
    );
    pane(
        s,
        PALM,
        Vec3::new(p.x, y + 0.3, p.y + 0.5 * w),
        Vec2::Y,
        [0.9, 1.7],
    );
}

/// The village on the scree: whole while people lived here, now mostly walls.
fn old_village(s: &mut Site, stage: &str) {
    let ruin = stage == "now";
    for i in 0..34 {
        let (row, col) = (i / 12, i % 12);
        let p = Vec2::new(
            -52. + 9.2 * col as f32 + 3. * spread(i * 7),
            -10. + 9.5 * row as f32 + 3. * spread(i * 5),
        );
        if i % 3 == 0 {
            if !ruin || i % 2 == 0 {
                granary(s, p, i, !ruin);
            }
        } else {
            let share = if ruin {
                0.25 + 0.4 * spread(i * 11)
            } else {
                1.
            };
            house(s, p, [5. + 1.4 * spread(i), 4.2 + spread(i * 3)], i, share);
        }
    }
}

/// The village of today: yards with a house, two or three granaries, and the low meeting house
/// where nobody can stand up in anger.
fn plain(s: &mut Site) {
    for i in 0..20 {
        let (row, col) = (i / 7, i % 7);
        let p = Vec2::new(
            -62. + 19.5 * col as f32 + 4. * spread(i * 3),
            34. + 21. * row as f32 + 4. * spread(i * 7),
        );
        if p.distance(Vec2::new(0., 54.)) < 9. {
            continue;
        }
        house(s, p, [6.5, 5.], i, 1.);
        granary(s, p + Vec2::new(6., -2.), i, true);
        granary(s, p + Vec2::new(6.4, 3.4), i + 7, true);
        if i % 2 == 0 {
            granary(s, p + Vec2::new(-5.4, 4.6), i + 3, true);
        }
    }
    let y = LIE.at(Vec2::new(0., 54.));
    for i in 0..3 {
        for k in 0..3 {
            let q = [-2.4 + 2.4 * i as f32, 52. + 2. * k as f32];
            s.block(ROCK_DARK, [q[0], q[1], 0.6, 0.6], y - 1., y + 1.2);
        }
    }
    s.block(PALM, [0., 54., 7., 6.], y + 1.2, y + 1.45);
    s.taper(
        STRAW_DARK,
        [0., 54., 7.4, 6.4],
        y + 1.45,
        y + 3.2,
        [6.6, 5.6],
    );
    for (i, [x, z]) in [[-22., 47.], [36., 62.], [58., 30.]]
        .into_iter()
        .enumerate()
    {
        s.tree(
            Vec2::new(x, z),
            LIE.at(Vec2::new(x, z)) - 0.5,
            8. + 2. * i as f32,
        );
    }
}
