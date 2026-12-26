//! The citadel of the Ho: four walls of huge limestone blocks, nearly 900 m a side, raised in
//! three months of 1397 round a capital that lasted ten years. `+x` runs to the east gate and `+z`
//! to the south gate.
use super::*;

/// The wall's outer face, east to west and north to south.
const FACE: Vec2 = Vec2::new(441.7, 435.2);
const HALF: Vec2 = Vec2::new(452., 446.);
const STONE: Colour = [152, 146, 132];
const PALER: Colour = [170, 164, 148];
const DARKER: Colour = [128, 124, 114];
const RICE: Colour = [134, 160, 72];
const RIPE: Colour = [188, 176, 92];
const MUD: Colour = [150, 126, 94];

pub(super) fn walls(s: &mut Site) {
    let held = s.phase == Some("held");
    fields(s, held);
    for k in 0..4 {
        side(s, k, held);
    }
    for k in 0..4 {
        gate(s, k, held);
    }
    if held {
        palace(s);
    } else {
        dragons(s);
    }
}

fn side(s: &mut Site, k: usize, held: bool) {
    let way = radial(k, 4);
    let out = if k.is_multiple_of(2) { FACE.x } else { FACE.y };
    let long = if k.is_multiple_of(2) { FACE.y } else { FACE.x };
    let half_gate = if k == 1 { 17. } else { 8. };
    let high = |u: f32| {
        if held {
            6.4
        } else {
            5.2 + 0.7 * (0.021 * u + k as f32).sin() + 0.4 * (0.083 * u).sin()
        }
    };
    for hand in [-1., 1.] {
        let n = s.steps(56, 28, 9);
        let u = |i: usize| hand * (half_gate + (long - half_gate) * i as f32 / n as f32);
        for i in 0..n {
            let (a, b) = (u(i), u(i + 1));
            let h = high(0.5 * (a + b));
            let size = |l: f32, d: f32| way.perp().abs() * l + way.abs() * d;
            let mid = way * (out - 1.1) + way.perp() * 0.5 * (a + b);
            let q = size((b - a).abs(), 2.2);
            s.block(STONE, [mid.x, mid.y, q.x, q.y], 0., h);
            // Earth heaped up behind the stone: a walk along the top, and a long slope inward.
            for (from, to, top) in [
                (2.2, 7., h - 0.2),
                (7., 13., 0.66 * h),
                (13., 20., 0.33 * h),
            ] {
                let r = way * (out - 0.5 * (from + to)) + way.perp() * 0.5 * (a + b);
                let q = size((b - a).abs(), to - from);
                s.block(TURF, [r.x, r.y, q.x, q.y], 0., top);
            }
            if s.near() {
                // Single blocks that stand out of the face, some of them five metres long.
                for j in 0..s.steps(5, 2, 0) {
                    let seed = i * 11 + j * 5 + k * 131 + if hand > 0. { 61 } else { 0 };
                    let t = (j as f32 + spread(seed)) / 5.;
                    let l = 1.6 + 2.6 * spread(seed + 2);
                    let v = a + (b - a) * t.clamp(0.3, 0.7);
                    let p = way * (out + 0.02) + way.perp() * v;
                    let y = (0.7 + 1.05 * (seed % 5) as f32).min(h - 1.2);
                    let q = size(l, 0.24);
                    let c = if seed.is_multiple_of(2) {
                        PALER
                    } else {
                        DARKER
                    };
                    s.block(c, [p.x, p.y, q.x, q.y], y, y + 1.);
                }
            }
        }
    }
}

/// Each gate, a block of fitted stone with vaults through it: three to the south, one elsewhere.
fn gate(s: &mut Site, k: usize, held: bool) {
    let way = radial(k, 4);
    let out = if k.is_multiple_of(2) { FACE.x } else { FACE.y };
    let (wide, high, openings): (f32, f32, &[[f32; 3]]) = if k == 1 {
        (
            34.8,
            9.5,
            &[[-11., 5.4, 7.2], [0., 5.9, 8.2], [11., 5.4, 7.2]],
        )
    } else {
        (17., 8., &[[0., 5.4, 6.4]])
    };
    let deep = 15.2;
    let p = way * (out + 1.4 - 0.5 * deep);
    s.placed(p, way.to_angle() - 0.5 * PI, |s| {
        // The gateway's openings run along its own `x`.
        s.placed(Vec2::ZERO, 0.5 * PI, |s| {
            s.gateway(STONE, Vec2::ZERO, [0., high], [wide, deep], openings);
        });
        if s.near() {
            for side in [-1., 1.] {
                for &[u, w, tall] in openings {
                    // The wedge stones of the arch, like slices of a grapefruit.
                    let n = 9;
                    for i in 0..n {
                        let a = PI * (i as f32 + 0.5) / n as f32;
                        let r = 0.5 * w + 0.5;
                        let spring = tall - 0.5 * w;
                        let q = Vec3::new(
                            u + r * a.cos(),
                            spring + r * a.sin(),
                            side * (0.5 * deep + 0.04),
                        );
                        let c = if i % 2 == 0 { PALER } else { DARKER };
                        s.m.part(c)
                            .cuboid(q, Vec3::new(0.8, 0.8, 0.16), Quat::IDENTITY);
                    }
                }
            }
        }
        if held {
            // A timber watch hall on top.
            let (l, w) = (0.86 * wide, 9.);
            for i in 0..6 {
                for z in [-1., 1.] {
                    let x = l * (i as f32 / 5. - 0.5) * 0.94;
                    s.block(RED, [x, z * 0.42 * w, 0.5, 0.5], high, high + 4.2);
                }
            }
            s.block(RED, [0., 0., 0.8 * l, 0.5 * w], high, high + 4.);
            s.hip_tiles([0., 0., l + 3., w + 3.], high + 4., 4.);
        } else {
            s.block(TURF, [0., 0., wide - 2., deep - 2.], high, high + 0.3);
        }
    });
}

impl Site<'_> {
    /// A Vietnamese roof: a hipped skirt under a steeper crown, with its corners turned up.
    pub(super) fn hip_tiles(&mut self, [x, z, l, w]: [f32; 4], eaves: f32, rise: f32) {
        let cap = [l - 0.7 * w, 0.34 * w];
        self.taper(TILE, [x, z, l, w], eaves, eaves + 0.5 * rise, cap);
        let top = [cap[0], 0.05 * w];
        self.taper(
            TILE,
            [x, z, cap[0], cap[1]],
            eaves + 0.5 * rise,
            eaves + rise,
            top,
        );
        if self.near() {
            for (a, b) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let foot = Vec3::new(x + a * 0.47 * l, eaves + 0.05, z + b * 0.47 * w);
                let tip = Vec3::new(x + a * 0.53 * l, eaves + 0.24 * rise, z + b * 0.55 * w);
                self.beam(TILE, foot, tip, 0.03 * w);
            }
        }
    }
}

/// Everything inside the walls and the strip outside them. Rice in squares today.
fn fields(s: &mut Site, held: bool) {
    s.ground(TURF, HALF);
    let road = 0.86;
    s.block(PATH, [0., 0., 8., 2. * HALF.y], LOW, road);
    s.block(PATH, [0., 0., 2. * HALF.x, 6.], LOW, road);
    let cells = 10;
    let step = Vec2::new(82., 81.);
    for i in 0..cells {
        for j in 0..cells {
            let seed = i * 17 + j * 5;
            let p = step * (Vec2::new(i as f32, j as f32) + 0.5 - 0.5 * cells as f32);
            let inner = p.abs().max_element() < 150.;
            if held && inner {
                continue;
            }
            let c = match seed % 7 {
                0 | 3 => RIPE,
                1 if !held => MUD,
                5 if !held => WATER,
                _ => RICE,
            };
            let size = step - 5. - 3. * spread(seed);
            let n = if s.full() { 3 } else { 1 };
            for m in 0..n {
                // Dykes between the paddies show as gaps of grass.
                let w = size.y / n as f32;
                let z = p.y + w * (m as f32 + 0.5 - 0.5 * n as f32);
                s.block(c, [p.x, z, size.x, w - 1.4], LOW, 0.78);
            }
        }
    }
    let trees = if held { 24 } else { 60 };
    s.grove(HALF, trees, |p| {
        let q = p.abs();
        let wall = q.x > FACE.x - 24. || q.y > FACE.y - 24.;
        !wall && q.min_element() > 9. && !(held && q.max_element() < 160.)
    });
}

/// The court of the Ho: halls on terraces along the middle road.
fn palace(s: &mut Site) {
    s.block(PATH, [0., -20., 250., 270.], LOW, 1.);
    for (z, l, w, high) in [
        (70., 44., 17., 5.6),
        (0., 62., 26., 7.),
        (-80., 50., 20., 6.),
    ] {
        s.block(STONE, [0., z, l + 14., w + 12.], 1., 2.6);
        hall(s, [0., z, l, w], 2.6, high);
        for i in 0..5 {
            let y = 1. + 0.32 * (5 - i) as f32;
            s.block(
                PALER,
                [0., z + 0.5 * w + 6.4 + 0.5 * i as f32, 9., 0.6],
                1.,
                y,
            );
        }
    }
    for side in [-1., 1.] {
        for z in [-100., -40., 30.] {
            hall(s, [side * 88., z, 14., 40.], 1., 4.6);
        }
    }
}

/// A timber hall with red columns under a broad roof.
fn hall(s: &mut Site, [x, z, l, w]: [f32; 4], lo: f32, high: f32) {
    let turned = w > l;
    let (a, b) = if turned { (w, l) } else { (l, w) };
    s.placed(Vec2::new(x, z), if turned { 0.5 * PI } else { 0. }, |s| {
        let n = s.steps(8, 5, 3);
        for i in 0..=n {
            for side in [-1., 1.] {
                let u = a * (i as f32 / n as f32 - 0.5) * 0.96;
                s.block(RED, [u, side * 0.46 * b, 0.6, 0.6], lo, lo + high);
            }
        }
        let none = [0.; 2];
        let doors = [none, none, none, [4., 0.7 * high]];
        s.room(
            MUD,
            [0., 0., 0.86 * a, 0.7 * b],
            0.4,
            [lo, lo + high],
            doors,
        );
        s.hip_tiles([0., 0., a + 4., b + 4.], lo + high, 0.42 * b);
    });
}

/// The pair of headless stone dragons that once edged the palace stairs.
fn dragons(s: &mut Site) {
    s.block(PATH, [0., -8., 24., 12.], LOW, 0.95);
    for side in [-1., 1.] {
        let x = side * 3.4;
        let n = s.steps(12, 8, 4);
        for i in 0..n {
            let t = |i: usize| i as f32 / n as f32;
            let at = |t: f32| {
                let y = 1.3 + 0.3 * (4.5 * TAU * t).sin() + 0.5 * (1. - t);
                Vec3::new(x, y, -8. + 3.8 * (t - 0.5))
            };
            s.beam(PALER, at(t(i)), at(t(i + 1)), 0.26);
        }
    }
}
