//! The Rammelsberg: ore was dug here for more than a thousand years. The mill of 1936 climbs the hill in
//! steps, so that the ore could fall from floor to floor as it was crushed, washed and sorted. `+x` is
//! up the hill.
use super::*;

const WALL: Colour = [186, 156, 120];
const FRAME: Colour = [118, 80, 62];
const STEEL: Colour = [112, 116, 118];
/// The steps: where each starts and ends, its two sides, and how high its eaves are.
const STEPS: [([f32; 4], f32); 6] = [
    ([-47., -30., -42., 47.], 12.),
    ([-30., -14., -42., 47.], 19.),
    ([-14., 2., -38., 24.], 26.),
    ([2., 18., -36., 22.], 33.),
    ([18., 34., -32., 2.], 40.),
    ([34., 50., -30., 0.], 47.),
];

pub(super) fn plant(s: &mut Site) {
    let works = s.phase == Some("work");
    s.with_finish(Finish::Plaster, |s| {
        for (i, (rect, top)) in STEPS.into_iter().enumerate() {
            let below = if i == 0 { 0. } else { STEPS[i - 1].1 };
            step(s, rect, [below, top]);
        }
        head(s);
        lift(s);
    });
    slope(s);
    if works {
        for i in 0..s.steps(7, 5, 3) {
            // Steam from the drying drums.
            let t = i as f32;
            let at = Vec2::new(-22. + 1.6 * t, 40. - 0.6 * t);
            let r = 1. + 0.5 * t;
            let y = 26. + 2.6 * t;
            s.post(
                [214, 214, 210],
                at,
                &[(0., y - r), (r, y), (0., y + r)],
                s.steps(8, 6, 4),
            );
        }
        wagons(s);
    }
    s.post(
        FRAME,
        Vec2::new(-22., 40.),
        &[(1.3, 19.), (1., 25.)],
        s.steps(10, 8, 6),
    );
}

/// One step of the mill: a hall with a roof of slate and a long band of windows over the step below.
fn step(s: &mut Site, [x0, x1, z0, z1]: [f32; 4], [below, top]: [f32; 2]) {
    let (x, z) = (0.5 * (x0 + x1), 0.5 * (z0 + z1));
    let (l, w) = (x1 - x0, z1 - z0);
    s.block(WALL, [x, z, l, w], 0., top);
    s.block(FRAME, [x, z, l + 0.4, w + 0.4], top - 0.7, top);
    // The roof slopes toward the valley.
    let n = s.steps(4, 3, 1);
    for i in 0..n {
        let t = i as f32 / n as f32;
        let cut = l * t;
        s.block(
            SLATE,
            [x + 0.5 * cut, z, l - cut + 0.8, w + 0.9],
            top + 3.6 * t,
            top + 3.6 * (t + 1. / n as f32),
        );
    }
    let count = (w / if s.near() { 3.6 } else { 7.2 }) as usize;
    let rows = if top - below > 11. { 2 } else { 1 };
    for u in bays(w, count) {
        for r in 0..rows {
            let y = top - 5.4 - 4.8 * r as f32;
            let at = Vec3::new(x0, y, z + u);
            pane(s, at, Vec2::NEG_X, [0.62 * w / count as f32, 3.6]);
        }
    }
    for (side, edge) in [(-1., z0), (1., z1)] {
        for u in bays(l, 4) {
            let mut y = top - 5.4;
            while y > 1.5 {
                pane(s, Vec3::new(x + u, y, edge), Vec2::new(0., side), [2.2, 3.]);
                y -= 6.4;
            }
        }
    }
}

fn pane(s: &mut Site, at: Vec3, out: Vec2, [w, h]: [f32; 2]) {
    if s.near() {
        s.square_pane(PLASTER, at - Vec3::Y * 0.12, out, [w + 0.3, h + 0.24]);
    }
    let at = at + point(out * 0.05, 0.);
    s.square_pane(PANE, at, out, [w, h]);
    if s.full() {
        for u in [-0.17, 0.17] {
            let c = at + point(out * 0.05 + out.perp() * u * w, 0.);
            s.square_pane(PLASTER, c, out, [0.09, h]);
        }
        s.square_pane(PLASTER, at + point(out * 0.05, 0.5 * h), out, [w, 0.09]);
    }
}

/// The frame and the wheels that wound the cages up, sticking out of the top roof.
fn head(s: &mut Site) {
    let p = Vec2::new(42., -14.);
    let at = |x: f32, y: f32, z: f32| Vec3::new(p.x + x, y, p.y + z);
    for x in [-3., 3.] {
        for z in [-3., 3.] {
            s.beam(STEEL, at(x, 47., z), at(0.7 * x, 62., 0.7 * z), 0.3);
        }
        s.beam(STEEL, at(x, 55., -2.6), at(0.8 * x, 55., 2.6), 0.2);
        s.beam(STEEL, at(x, 50., -3.), at(0.8 * x, 58., 2.4), 0.16);
    }
    s.block(STEEL, [p.x, p.y, 5.4, 5.4], 61.6, 62.2);
    for z in [-1.4, 1.4] {
        let n = s.steps(20, 12, 8);
        let rim = |i: usize| {
            let v = radial(i % n, n) * 2.4;
            at(v.x, 60. + v.y, z)
        };
        for i in 0..n {
            s.rod(DARK, rim(i), rim(i + 1), 0.16);
            if i % 3 == 0 && s.near() {
                s.rod(DARK, rim(i), at(0., 60., z), 0.08);
            }
        }
    }
}

/// The sloping lift on the north side: one car on rails from the yard to the top.
fn lift(s: &mut Site) {
    let z = -46.;
    let at = |t: f32, up: f32, u: f32| Vec3::new(-46. + 92. * t, 1. + 45. * t + up, z + u);
    for u in [-1.4, 1.4] {
        s.beam(STEEL, at(0., 0., u), at(1., 0., u), 0.22);
    }
    let n = s.steps(16, 8, 4);
    for i in 0..=n {
        let t = i as f32 / n as f32;
        s.beam(FRAME, at(t, -0.2, -1.8), at(t, -0.2, 1.8), 0.16);
        let foot = at(t, 0., 0.);
        s.beam(STEEL, Vec3::new(foot.x, 0., foot.z), foot, 0.24);
    }
    let c = at(0.42, 1.4, 0.);
    s.block([148, 58, 48], [c.x, c.z, 4.4, 2.8], c.y - 1., c.y + 1.7);
    s.square_pane(PANE, c - Vec3::new(2.2, 0., 0.), Vec2::NEG_X, [2., 1.2]);
}

/// Grass banks beside the steps, so that the hill seems to carry the mill.
fn slope(s: &mut Site) {
    for (i, (rect, top)) in STEPS.into_iter().enumerate().skip(1) {
        let [x0, x1, _, z1] = rect;
        let h = 0.42 * top - 4.;
        if z1 > 40. || h < 1. {
            continue;
        }
        let w = 47. - z1;
        let mid = z1 + 0.5 * w;
        s.taper(
            TURF,
            [0.5 * (x0 + x1), mid, x1 - x0, w],
            0.,
            h,
            [x1 - x0 - 1., w - 3.],
        );
        for k in 0..2 {
            let p = Vec2::new(x0 + 5. + 7. * k as f32, mid + 3. * (k as f32 - 0.5));
            s.post(OAK, p, &[(0.3, h), (0.2, h + 3.)], 5);
            s.steep([66, 96, 62], p, [2.6, h + 1.6, h + 10. + (i % 3) as f32], 7);
        }
    }
}

/// Tubs of ore on narrow rails before the mill.
fn wagons(s: &mut Site) {
    let x = -50.;
    for u in [-0.35, 0.35] {
        s.block(STEEL, [x + u, 2., 0.09, 84.], LOW - 0.02, LOW + 0.1);
    }
    s.block(COBBLES, [x, 2., 3., 86.], 0., LOW);
    s.block([196, 160, 60], [x, -18., 1.3, 3.6], LOW + 0.1, LOW + 1.6);
    for i in 0..9 {
        let z = -14. + 2.6 * i as f32;
        s.block([92, 80, 70], [x, z, 1.1, 2.], LOW + 0.3, LOW + 1.3);
        if s.near() {
            s.taper(
                [128, 116, 88],
                [x, z, 1., 1.8],
                LOW + 1.3,
                LOW + 1.7,
                [0.2, 0.6],
            );
        }
    }
}
