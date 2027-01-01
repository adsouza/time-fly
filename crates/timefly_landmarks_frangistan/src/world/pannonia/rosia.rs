//! Roșia Montană, where people dug for gold for two thousand years: a Roman gallery, the wooden stamp
//! mills that water drove along every stream, and the gallery and the mill that visitors see now.
//! The rock is behind, at `-z`.
use super::*;

const ROCK: [Colour; 3] = [[150, 138, 120], [132, 122, 108], [116, 130, 84]];
const GRAVEL: Colour = [170, 158, 134];
const WET_WOOD: Colour = [92, 72, 56];

pub(super) fn mine(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    s.block(GRASS, [0., 0., 62., 46.], 0., 0.62);
    s.block(GRAVEL, [0., 7., 50., 14.], 0., LOW + 0.03);
    rock(s);
    match phase {
        "roman" => {
            adit(s, Vec2::new(-6., -3.2), true);
            adit(s, Vec2::new(9., -3.6), true);
            romans(s);
        }
        "quiet" => {
            adit(s, Vec2::new(-6., -3.2), true);
            for i in 0..5 {
                let p = Vec2::new(-16. + 8. * i as f32, 3. + 3. * (i % 3) as f32);
                tree(s, p, 6. + (i % 3) as f32, i);
            }
        }
        "mills" => {
            adit(s, Vec2::new(-14., -3.2), false);
            for (i, x) in [-4., 8., 20.].iter().enumerate() {
                mill(s, Vec2::new(*x, 3.), i);
            }
            channel(s, -10., 26.);
        }
        _ => {
            adit(s, Vec2::new(-6., -3.2), false);
            mill(s, Vec2::new(14., 3.), 0);
            channel(s, 8., 20.);
            house_of_guides(s);
        }
    }
    for (i, p) in [(-27., 12.), (27., 17.), (-24., 18.)].iter().enumerate() {
        tree(s, Vec2::from(*p), 7. + i as f32, i);
    }
}

/// The hillside as a steep bank with grass on its head.
fn rock(s: &mut Site) {
    s.taper(ROCK[1], [0., -13., 58., 18.4], 0., 7.4, [54., 14.]);
    s.taper(ROCK[2], [0., -14.4, 55., 15.], 7.3, 10.4, [44., 7.]);
    let n = s.steps(34, 18, 8);
    for i in 0..n {
        let x = -27. + 54. * i as f32 / n as f32;
        let r = 1. + 0.7 * ((i * 5) % 4) as f32;
        s.boulder(ROCK[i % 2], Vec2::new(x, -4.6 - (i % 3) as f32), 0., r);
    }
}

/// The mouth of a gallery. The Romans cut theirs wider at the foot than at the head.
fn adit(s: &mut Site, p: Vec2, roman: bool) {
    let at = point(p, LOW);
    let [foot, head, high] = if roman {
        [1.1, 0.7, 2.2]
    } else {
        [1., 0.9, 2.3]
    };
    let shape = |k: f32| {
        [
            Vec2::new(-foot - k, 0.),
            Vec2::new(foot + k, 0.),
            Vec2::new(head + k, high + k),
            Vec2::new(-head - k, high + k),
        ]
    };
    let c = if roman { ROCK[0] } else { OAK };
    s.block(ROCK[0], [p.x, p.y - 1.7, 5.4, 3.4], 0., 4.4);
    s.relief(c, at, Vec2::Y, &shape(0.35), 0.16);
    s.relief(DARK, at + Vec3::Z * 0.16, Vec2::Y, &shape(0.), 0.04);
}

fn romans(s: &mut Site) {
    // Baskets of ore, a heap of waste, and huts of logs with roofs of thatch.
    for (i, x) in [-18., 18., 24.].iter().enumerate() {
        let turn = 0.2 * i as f32;
        s.placed(Vec2::new(*x, 9.), turn, |s| {
            s.with_finish(Finish::Timber, |s| {
                long_house(s, [TIMBER, STRAW], [0., 0., 5.4, 4.], [0., 2.8, 2.6], 0.5);
            });
            s.square_pane(DARK, Vec3::new(0., LOW, 2.04), Vec2::Y, [0.9, 1.6]);
        });
    }
    for (i, x) in [-3., -1.8, 5., 12.4].iter().enumerate() {
        let p = Vec2::new(*x, 1.2 + 0.4 * i as f32);
        s.post(STRAW, p, &[(0.3, LOW), (0.42, LOW + 0.6)], 8);
        s.cupola(ROCK[1], p, LOW + 0.5, 0.38, 0.3);
    }
    s.steep(GRAVEL, Vec2::new(1.6, 8.), [3.4, 0., 2.8], 9);
    for (i, x) in [-6., 1., 9.4].iter().enumerate() {
        let c = [[186, 120, 84], [204, 190, 158], [128, 108, 82]][i];
        s.figure(c, Vec2::new(*x, 3.4), LOW, 1.7);
    }
}

const STRAW: Colour = [182, 156, 106];

/// The water comes along the bank in a wooden trough on legs.
fn channel(s: &mut Site, from: f32, to: f32) {
    let [x, l] = [0.5 * (from + to), to - from];
    s.with_finish(Finish::Timber, |s| {
        s.block(WET_WOOD, [x, -1.2, l, 1.], 5.1, 5.3);
        for z in [-1.7, -0.7] {
            s.block(WET_WOOD, [x, z, l, 0.1], 5.2, 5.8);
        }
        let n = (l / 4.) as usize;
        for i in 0..=n {
            let u = from + l * i as f32 / n as f32;
            for z in [-1.8, -0.6] {
                s.block(WET_WOOD, [u, z, 0.2, 0.2], 0., 5.2);
            }
        }
    });
    s.with_finish(Finish::Pond, |s| {
        s.block(WATER, [x, -1.2, l - 0.2, 0.8], 5.3, 5.62);
    });
}

/// A stamp mill: a big wheel turns a long axle, whose pegs lift nine posts and let them fall on the ore.
fn mill(s: &mut Site, p: Vec2, i: usize) {
    s.with_finish(Finish::Timber, |s| {
        let hub = Vec3::new(p.x - 2.6, 2.75, p.y - 1.6);
        waterwheel(s, hub, 2.3);
        s.beam(OAK, hub - Vec3::X * 0.9, hub + Vec3::X * 6.6, 0.24);
        let frame = p.x + 1.4;
        for x in [-2.6, 2.6] {
            s.block(TIMBER, [frame + x, p.y - 1., 0.35, 0.35], 0., 5.);
        }
        for y in [2., 4.] {
            s.block(TIMBER, [frame, p.y - 1., 5.6, 0.3], y, y + 0.25);
        }
        for k in 0..9 {
            let x = frame - 2. + 0.5 * k as f32;
            let up = 0.5 * ((k * 4 + i) % 9) as f32 / 9.;
            s.block(OAK, [x, p.y - 0.7, 0.26, 0.26], LOW + 0.5 + up, 4.1 + up);
            s.block(
                DARK,
                [x, p.y - 0.7, 0.3, 0.3],
                LOW + 0.3 + up,
                LOW + 0.7 + up,
            );
        }
        s.block(WET_WOOD, [frame, p.y - 0.7, 5., 0.9], 0., LOW + 0.36);
        // A roof of shingles on four posts keeps the rain off.
        for x in [-3., 3.] {
            for z in [-2.4, 2.4] {
                s.block(TIMBER, [frame + x, p.y + z, 0.25, 0.25], 0., 5.4);
            }
        }
        s.ridged(SHINGLES, [frame, p.y, 7.4, 6.2], 5.3, 3.);
    });
}

fn waterwheel(s: &mut Site, hub: Vec3, r: f32) {
    let n = 16;
    let step = std::f32::consts::TAU / n as f32;
    let rim = |k: usize, r: f32| {
        let (y, z) = (step * k as f32).sin_cos();
        hub + r * Vec3::new(0., y, z)
    };
    for side in [-0.45, 0.45] {
        let off = Vec3::X * side;
        for k in 0..n {
            s.beam(WET_WOOD, rim(k, r) + off, rim(k + 1, r) + off, 0.11);
            if k % 4 == 0 {
                s.beam(WET_WOOD, hub + off, rim(k, r) + off, 0.09);
            }
        }
    }
    for k in 0..n {
        let [a, b] = [rim(k, r - 0.15), rim(k, r + 0.2)];
        let mid = 0.5 * (a + b);
        s.beam(OAK, mid - Vec3::X * 0.5, mid + Vec3::X * 0.5, 0.13);
    }
}

/// The house where visitors get a helmet and a lamp.
fn house_of_guides(s: &mut Site) {
    long_house(s, [LIME, TILES], [-18., 7., 11., 6.6], [0., 3.6, 3.4], 0.6);
    let v = Vec2::Y;
    for u in [-3.6, 0., 3.6] {
        let at = Vec3::new(-18. + u, 1.6, 10.34);
        if u == 0. {
            s.square_pane(OAK, Vec3::new(-18., LOW, 10.34), v, [1.2, 2.2]);
        } else {
            s.square_pane(PANE, at, v, [1.1, 1.2]);
        }
    }
    for (i, x) in [-9.6, -8.6, -7.6].iter().enumerate() {
        let c = [[196, 84, 62], [74, 110, 150], [222, 178, 74]][i];
        s.figure(c, Vec2::new(*x, 5.), LOW, 1.7);
    }
}
