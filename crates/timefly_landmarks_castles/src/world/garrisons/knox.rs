//! The gold vault at Fort Knox: a squat house of granite inside two fences. Its vault stands open
//! for the fly. The front looks along `+z`.
use super::*;
use timefly_landmarks_kit::beckon::WayIn;
use timefly_landmarks_kit::world::masonry::arabia::pane;

const GRANITE: Colour = [206, 200, 188];
const LEDGE: Colour = [188, 182, 170];
const CEMENT: Colour = [162, 160, 154];
const STEEL: Colour = [178, 184, 188];
const WALL: Colour = [214, 216, 214];
const BOLT: Colour = [96, 102, 108];
const GOLD: Colour = [255, 202, 64];
const LAWN: Colour = [104, 138, 70];
const TAR: Colour = [84, 86, 88];

const FLOOR: f32 = 0.6;
/// The ground floor's half size, its roof, and the smaller storey over it.
const HALF: Vec2 = Vec2::new(16., 18.5);
const LOW: f32 = 6.6;
const UPPER: Vec2 = Vec2::new(12., 14.);
const TOP: f32 = 12.8;
/// The vault: its sides, back and front, and its ceiling.
const VAULT: [f32; 3] = [8., -12., 8.];
const CEILING: f32 = 11.4;
const THICK: f32 = 0.64;

pub(super) fn depository(s: &mut Site) {
    grounds(s);
    s.with_finish(Finish::Stone, |s| {
        shell(s);
        for x in [-1., 1.] {
            for z in [-1., 1.] {
                guard_box(s, (HALF + Vec2::splat(1.4)) * Vec2::new(x, z));
            }
        }
    });
    vault(s);
    if s.near() {
        gold(s);
    }
    let [side, back, front] = VAULT;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let (lo, hi) = (at(-side, FLOOR, back), at(side, CEILING, front));
    for z in [-7., 0., 5.] {
        s.m.light(at(0., 8.6, z), 13., [lo, hi]);
    }
    let hall = [at(-HALF.x + 1., FLOOR, front), at(HALF.x - 1., LOW, HALF.y)];
    s.m.light(at(0., 5., 13.), 11., hall);
    s.m.ways_in.push(WayIn {
        at: Vec2::new(0., HALF.y),
        inward: Vec2::NEG_Y,
        y: [FLOOR, FLOOR + 3.6],
    });
}

/// The lawn, the drive, and two rings of fence round them.
fn grounds(s: &mut Site) {
    s.block(LAWN, [0., 0., 140., 140.], 0., 0.55);
    s.block(TAR, [0., 44., 8., 52.], 0.5, 0.62);
    s.block(
        CEMENT,
        [0., 0., 2. * HALF.x + 7., 2. * HALF.y + 7.],
        0.,
        FLOOR,
    );
    let n = 8;
    for (r, high) in [(48., 2.6), (66., 3.)] {
        let corner = |i: usize| r * Vec2::from_angle(TAU * (i as f32 + 0.5) / n as f32);
        for i in 0..n {
            let (a, b) = (corner(i), corner(i + 1));
            // The side across the drive has a gate in it.
            let gate = i == 1;
            let posts = s.steps(12, 6, 2);
            for k in 0..=posts {
                let t = k as f32 / posts as f32;
                let p = a.lerp(b, t);
                if gate && p.x.abs() < 5. {
                    continue;
                }
                let up = Vec3::Y * high;
                s.rod(BOLT, point(p, 0.5), point(p, 0.5) + up, 0.07);
                if k == posts || (gate && a.lerp(b, t + 1. / posts as f32).x.abs() < 5.) {
                    continue;
                }
                let q = a.lerp(b, t + 1. / posts as f32);
                for y in [0.9, 1.7, high + 0.4] {
                    s.rod(BOLT, point(p, y), point(q, y), 0.035);
                }
            }
        }
    }
    for x in [-7., 7.] {
        s.with_finish(Finish::Stone, |s| {
            s.block(GRANITE, [x, 62., 3., 3.], 0.5, 3.6);
            s.block(LEDGE, [x, 62., 3.6, 3.6], 3.6, 3.9);
        });
    }
    s.rod(
        STEEL,
        Vec3::new(11., 0.5, 30.),
        Vec3::new(11., 14.5, 30.),
        0.12,
    );
    const STRIPES: [Colour; 2] = [[178, 42, 52], [236, 232, 222]];
    for i in 0..s.steps(13, 7, 3) {
        let step = 2.2 / s.steps(13, 7, 3) as f32;
        let y = 12.1 + step * i as f32;
        s.block(STRIPES[i % 2], [13.2, 30., 4.2, 0.05], y, y + step);
    }
    s.block([44, 58, 110], [12., 30., 1.8, 0.09], 13.1, 14.3);
}

/// The two storeys of granite round the vault.
fn shell(s: &mut Site) {
    let door = 1.5;
    let head = FLOOR + 3.6;
    let wall = |s: &mut Site, half: Vec2, t: f32, [lo, hi]: [f32; 2], open: bool| {
        for side in [-1., 1.] {
            s.block(
                GRANITE,
                [side * (half.x - 0.5 * t), 0., t, 2. * half.y],
                lo,
                hi,
            );
        }
        let long = 2. * (half.x - t);
        s.block(GRANITE, [0., 0.5 * t - half.y, long, t], lo, hi);
        let z = half.y - 0.5 * t;
        if open {
            let l = 0.5 * long - door;
            for side in [-1., 1.] {
                s.block(GRANITE, [side * (door + 0.5 * l), z, l, t], lo, hi);
            }
            s.block(GRANITE, [0., z, 2. * door, t], head, hi);
        } else {
            s.block(GRANITE, [0., z, long, t], lo, hi);
        }
    };
    wall(s, HALF, 1., [FLOOR, LOW - 0.6], true);
    wall(s, UPPER, 1., [LOW, TOP], false);
    // The low roof runs round the vault, which goes up through it.
    let [side, back, front] = VAULT;
    let roof = |s: &mut Site, [x0, x1]: [f32; 2], [z0, z1]: [f32; 2]| {
        let at = [0.5 * (x0 + x1), 0.5 * (z0 + z1), x1 - x0, z1 - z0];
        s.block(LEDGE, at, LOW - 0.6, LOW);
    };
    let out = HALF + Vec2::splat(0.35);
    roof(s, [-out.x, -side], [-out.y, out.y]);
    roof(s, [side, out.x], [-out.y, out.y]);
    roof(s, [-side, side], [-out.y, back]);
    roof(s, [-side, side], [front, out.y]);
    s.block(
        LEDGE,
        [0., 0., 2. * UPPER.x + 0.7, 2. * UPPER.y + 0.7],
        TOP,
        TOP + 0.5,
    );
    // The doorway's frame and the seal over it.
    for x in [-2.1, 2.1] {
        s.block(LEDGE, [x, HALF.y + 0.2, 1., 0.6], FLOOR, head + 0.2);
    }
    s.block(LEDGE, [0., HALF.y + 0.2, 5.6, 0.7], head + 0.2, head + 0.9);
    let seal: Vec<Vec2> = (0..16).map(|i| 0.95 * radial(i, 16)).collect();
    let at = Vec3::new(0., 9.8, UPPER.y);
    s.with_finish(Finish::PaintedSteel, |s| {
        s.relief(GOLD, at, Vec2::Y, &seal, 0.1)
    });
    if !s.near() {
        return;
    }
    for (half, y, high, n) in [(HALF, FLOOR + 1.6, 2., 5), (UPPER, LOW + 2., 2.4, 4)] {
        for out in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let long = 2. * (half * out.perp()).length() - 5.;
            for i in 0..n {
                let u = long * ((i as f32 + 0.5) / n as f32 - 0.5);
                if out == Vec2::Y && y < LOW && u.abs() < 3.2 {
                    continue;
                }
                let at = point(out * half + out.perp() * u, y);
                pane(&mut s.0, NIGHT, at, out, [1.3, high]);
                if s.full() {
                    for k in [-0.4, 0., 0.4] {
                        let bar = at + point(out * 0.12 + out.perp() * k, 0.);
                        s.rod(STEEL, bar, bar + Vec3::Y * high, 0.03);
                    }
                }
            }
        }
    }
}

/// One of the four guard boxes at the corners.
fn guard_box(s: &mut Site, p: Vec2) {
    s.post(GRANITE, p, &[(2., FLOOR), (2., 4.4)], 8);
    s.post(LEDGE, p, &[(2.3, 4.4), (2.3, 4.8), (0., 5.3)], 8);
    for i in 0..8 {
        let out = Vec2::from_angle(TAU * (i as f32 + 0.5) / 8.);
        let at = point(p + out * 2. * (PI / 8.).cos(), 2.5);
        pane(&mut s.0, NIGHT, at, out, [0.7, 0.35]);
    }
}

/// The vault of steel and concrete, two storeys high, with its door swung open.
fn vault(s: &mut Site) {
    let [side, back, front] = VAULT;
    let mid = 0.5 * (back + front);
    let deep = front - back;
    let [door, head] = [1.3, FLOOR + 3.2];
    s.with_finish(Finish::Plaster, |s| {
        for x in [-1., 1.] {
            s.block(
                WALL,
                [x * (side + 0.5 * THICK), mid, THICK, deep + 2. * THICK],
                FLOOR,
                CEILING,
            );
            let l = side - door;
            let z = front + 0.5 * THICK;
            s.block(WALL, [x * (door + 0.5 * l), z, l, THICK], FLOOR, CEILING);
        }
        s.block(
            WALL,
            [0., back - 0.5 * THICK, 2. * side, THICK],
            FLOOR,
            CEILING,
        );
        s.block(
            WALL,
            [0., front + 0.5 * THICK, 2. * door, THICK],
            head,
            CEILING,
        );
        s.block(
            CEMENT,
            [0., mid, 2. * side + 1.2, deep + 1.2],
            CEILING,
            TOP - 0.1,
        );
        // Twenty tons of door, half a metre thick, on its hinge at the left.
        let hinge = Vec2::new(-door - 0.1, front + THICK + 0.1);
        s.placed(hinge, 1.95, |s| {
            s.block(STEEL, [1.3, 0., 2.6, 0.53], FLOOR + 0.05, head);
            s.block(BOLT, [1.3, 0., 2.2, 0.75], FLOOR + 0.4, head - 0.4);
            let y = FLOOR + 1.6;
            for out in [-1., 1.] {
                let hub = Vec3::new(1.3, y, 0.62 * out);
                for i in 0..s.steps(12, 8, 0) {
                    let n = s.steps(12, 8, 1);
                    let [a, b] = [i, i + 1].map(|k| hub + (0.5 * radial(k, n)).extend(0.));
                    s.rod(GOLD, a, b, 0.045);
                    if i % 2 == 0 {
                        s.rod(GOLD, hub, a, 0.03);
                    }
                }
            }
            for k in 0..4 {
                let y = FLOOR + 0.5 + 0.75 * k as f32;
                s.block(BOLT, [2.72, 0., 0.3, 0.2], y, y + 0.22);
            }
        });
        // A gallery of steel plates half way up, on three sides.
        let y = FLOOR + 5.2;
        for x in [-1., 1.] {
            s.block(BOLT, [x * (side - 1.4), mid, 2.8, deep], y - 0.2, y);
            for (z0, z1) in [(back + 2.8, front)] {
                let edge = |y: f32, z: f32| Vec3::new(x * (side - 2.8), y, z);
                for up in [0.55, 1.1] {
                    s.rod(GOLD, edge(y + up, z0), edge(y + up, z1), 0.04);
                }
            }
        }
        s.block(BOLT, [0., back + 1.4, 2. * side - 5.6, 2.8], y - 0.2, y);
    });
}

/// Bars of gold in stacks, on the floor and along the gallery.
fn gold(s: &mut Site) {
    let [side, back, front] = VAULT;
    let mut seed = 5;
    s.with_finish(Finish::Matte, |s| {
        let mut stack = |s: &mut Site, p: Vec2, lo: f32, tiers: usize| {
            seed += 7;
            let (long, wide, tall) = (1.5, 1.1, 0.24);
            for t in 0..tiers {
                let y = lo + tall * t as f32;
                // Each layer lies across the one under it, so the bars' ends show.
                let n = if s.full() { 5 } else { 1 };
                for k in 0..n {
                    let u = (k as f32 + 0.5) / n as f32 - 0.5;
                    let (at, size) = if t % 2 == 0 {
                        ([p.x, p.y + u * long], [wide, long / n as f32 - 0.02])
                    } else {
                        ([p.x + u * wide, p.y], [wide / n as f32 - 0.02, long])
                    };
                    let cap = if s.full() {
                        [size[0] - 0.06, size[1] - 0.06]
                    } else {
                        size
                    };
                    s.taper(
                        GOLD,
                        [at[0], at[1], size[0], size[1]],
                        y,
                        y + tall - 0.02,
                        cap,
                    );
                }
            }
        };
        let rows = 9;
        for i in 0..rows {
            let z = back + 1.4 + (front - back - 3.6) * i as f32 / (rows - 1) as f32;
            for x in [-1., 1.] {
                for (k, d) in [1., 2.5, 4.].into_iter().enumerate() {
                    let tiers = 4 + (spread(i * 11 + k * 5) * 5.) as usize;
                    stack(s, Vec2::new(x * (side - d), z), FLOOR, tiers);
                }
                let tiers = 3 + (spread(i * 17 + 3) * 4.) as usize;
                stack(s, Vec2::new(x * (side - 1.), z), FLOOR + 5.2, tiers);
            }
        }
        for i in 0..3 {
            let x = 2. * (i as f32 - 1.);
            stack(s, Vec2::new(x, back + 1.1), FLOOR, 9);
        }
    });
}
