//! The front on Millbank: the steps, six columns under a pediment with Britannia on it between a
//! lion and a unicorn, and a pavilion with a Venetian window at each end.
use super::*;

/// The columns' line, the podium's edge before them, and their foot and head.
const COLUMNS_Z: f32 = 60.6;
const PODIUM: f32 = 61.9;
const HEAD: f32 = 13.4;
/// Half the pediment's width, its foot and its ridge.
const WIDE: f32 = 13.;
const GABLE: [f32; 2] = [15.4, 19.6];
/// Where the steps end on the pavement.
const STEPS: f32 = 68.2;

pub(super) fn draw(s: &mut Site, age: Age) {
    portico(s);
    pavilions(s);
    walls(s, age);
}

fn portico(s: &mut Site) {
    let podium = rect([MID - 14.8, MID + 14.8, FRONT, PODIUM]);
    s.block(BASEMENT, podium, 0., LEVEL);
    let steps = rect([MID - 9.4, MID + 9.4, PODIUM, STEPS - 0.2]);
    let n = s.steps(20, 10, 4);
    for k in 0..n {
        let t = (k + 1) as f32 / (n + 1) as f32;
        let z = STEPS - 0.2 - (STEPS - 0.2 - PODIUM) * k as f32 / n as f32;
        let at = rect([MID - 9.4, MID + 9.4, PODIUM, z]);
        s.block(BASEMENT, at, STREET - 0.1, STREET + (LEVEL - STREET) * t);
    }
    for side in [-1., 1.] {
        let x = MID + side * 11.;
        s.block(BASEMENT, [x, steps[1], 3.2, steps[3]], 0., LEVEL - 0.6);
    }
    let r = 0.62;
    for x in bays(27.6 - 3.6, 6) {
        let c = v2(MID + x, COLUMNS_Z);
        let n = s.steps(14, 9, 5);
        crate::interiors::column(&mut s.m, PORTLAND, c, r, [LEVEL, HEAD], n);
        s.block(PORTLAND, [c.x, c.y, 2.8 * r, 2.8 * r], LEVEL, LEVEL + 0.3);
        if s.full() {
            // Two rings of leaves under the capital's corners.
            for (y, out) in [(HEAD - 1.25, 0.78), (HEAD - 0.8, 0.92)] {
                s.roundel(
                    SHADE,
                    c.into(),
                    &[(r, y), (out, y + 0.34), (r + 0.05, y + 0.4)],
                );
            }
        }
    }
    // The ends of the porch, and the beam over it.
    for side in [-1., 1.] {
        let x = MID + side * 13.4;
        s.block(PORTLAND, [x, 57.2, 2.4, 6.4], LEVEL, HEAD);
    }
    s.block(
        PORTLAND,
        rect([MID - 14.6, MID + 14.6, FRONT, PODIUM - 0.4]),
        HEAD,
        GABLE[0],
    );
    let [y, top] = GABLE;
    let (z0, z1) = (FRONT, PODIUM);
    let slope = |z: f32| [v(MID - WIDE, y, z), v(MID + WIDE, y, z), v(MID, top, z)];
    let part = s.m.part(PORTLAND);
    face(part, &slope(z1), Vec3::Z);
    face(part, &slope(z0), Vec3::NEG_Z);
    for side in [-1., 1.] {
        let foot = MID + side * WIDE;
        let roof = [
            v(foot, y, z0),
            v(foot, y, z1),
            v(MID, top, z1),
            v(MID, top, z0),
        ];
        face(s.m.part(LEAD), &roof, v(side, 2., 0.));
    }
    for k in 0..4 {
        let at = |k: f32| k / 4.;
        let half = WIDE * (1. - at(k as f32 + 0.5));
        let (lo, hi) = (
            y + (top - y) * at(k as f32),
            y + (top - y) * at(k as f32 + 1.),
        );
        s.m.collide(
            v(MID, (lo + hi) / 2., (z0 + z1) / 2.),
            v(2. * half, hi - lo, z1 - z0),
        );
    }
    if s.near() {
        let front = Wall::new([MID, PODIUM - 0.4], [0., 1.], s.lod);
        front.rib(
            s.m.part(SHADE),
            [-14.6, 14.6],
            [GABLE[0] - 0.7, GABLE[0]],
            0.42,
        );
        let face = Wall::new([MID, z1], [0., 1.], s.lod);
        let rake = s.m.part(SHADE);
        for side in [-1., 1.] {
            let (a, b) = (face.point(side * WIDE, y, 0.1), face.point(0., top, 0.1));
            crate::parts::wire(rake, a, b, 0.24);
        }
    }
    let ridge = v(MID, top - 0.2, z1 - 1.2);
    britannia(s, ridge);
    for side in [-1., 1.] {
        beast(s, v(MID + side * 12.6, GABLE[0], z1 - 1.4), side > 0.);
    }
}

/// Britannia with her helmet, trident and shield.
fn britannia(s: &mut Site, at: Vec3) {
    s.block(PORTLAND, [at.x, at.z, 1.8, 1.8], at.y - 1., at.y + 0.9);
    let foot = at + Vec3::Y * 0.9;
    if !s.near() {
        s.block(PORTLAND, [at.x, at.z, 1., 1.], foot.y, foot.y + 3.);
        return;
    }
    statue(s, PORTLAND, foot, PI / 2., 3.);
    let hand = foot + v(-0.95, 0., 0.3);
    s.rod(LEAD, hand, hand + Vec3::Y * 3.1, 0.05);
    for x in [-0.22, 0., 0.22] {
        s.rod(LEAD, hand + v(x, 2.6, 0.), hand + v(x, 3.1, 0.), 0.04);
    }
    s.rod(
        LEAD,
        hand + v(-0.22, 2.6, 0.),
        hand + v(0.22, 2.6, 0.),
        0.04,
    );
    let shield = foot + v(0.7, 0.75, 0.3);
    let disc: Vec<Vec3> = (0..12)
        .map(|k| {
            let r = radial(k, 12) * v2(0.5, 0.72);
            shield + v(r.x, r.y, 0.)
        })
        .collect();
    for out in [Vec3::Z, Vec3::NEG_Z] {
        face(s.m.part(SHADE), &disc, out);
    }
}

/// The lion, or with a horn the unicorn, on the corner of the pediment, facing the river.
fn beast(s: &mut Site, at: Vec3, horned: bool) {
    s.block(PORTLAND, [at.x, at.z, 1.5, 2.6], at.y - 0.4, at.y + 0.5);
    if !s.near() {
        return;
    }
    let st = Stand::new(at + Vec3::Y * 0.5, PI / 2., 1.25);
    let n = s.steps(8, 5, 0);
    let b = s.m.part(PORTLAND);
    let body = [
        (v(-0.85, 0.75, 0.), 0.18, 0.2),
        (v(-0.5, 0.82, 0.), 0.3, 0.32),
        (v(0.2, 0.92, 0.), 0.3, 0.34),
        (v(0.55, 1.05, 0.), 0.26, 0.36),
        (v(0.7, 1.4, 0.), 0.2, 0.24),
    ];
    tube(b, &st, &body, n);
    let mane = if horned { 0.17 } else { 0.36 };
    let head = [
        (v(0.62, 1.42, 0.), mane, mane),
        (v(0.86, 1.6, 0.), mane, mane),
        (v(1.12, 1.52, 0.), 0.15, 0.15),
        (v(1.3, 1.42, 0.), 0.09, 0.1),
    ];
    tube(b, &st, &head, n);
    for (x, z) in [(0.5, -0.2), (0.5, 0.2), (-0.62, -0.2), (-0.62, 0.2)] {
        limb(
            b,
            &st,
            &[v(x, 0.8, z), v(x + 0.06, 0., z)],
            &[0.14, 0.09],
            n,
        );
    }
    let tail = [v(-0.9, 0.8, 0.), v(-1.15, 0.5, 0.), v(-1.05, 0.15, 0.)];
    limb(b, &st, &tail, &[0.06, 0.05, 0.09], n);
    if horned {
        limb(
            b,
            &st,
            &[v(1.02, 1.68, 0.), v(1.35, 2.35, 0.)],
            &[0.05, 0.01],
            n,
        );
    }
    s.m.collide(at + Vec3::Y * 1.5, v(1.2, 2., 2.8));
}

/// The two ends of the front, each stepped out under its own pediment, with a Venetian window.
fn pavilions(s: &mut Site) {
    for side in [-1., 1.] {
        let x = MID + side * (HALF - 6.4);
        let at = [x, FRONT + 0.8, 12.8, 1.6];
        s.block(PORTLAND, at, 0., PARAPET + 0.4);
        let front = Wall::new([x, FRONT + 1.6], [0., 1.], s.lod);
        if !s.near() {
            continue;
        }
        let window = Opening::new(0., 2.6, LEVEL + 1.2, LEVEL + 7., Head::Round);
        s.window([PANE, PORTLAND], front, window);
        for u in [-2.6, 2.6] {
            let light = Opening::new(u, 1.3, LEVEL + 1.2, LEVEL + 5.4, Head::Flat);
            s.window([PANE, PORTLAND], front, light);
        }
        for u in [-5.4, -4.2, 4.2, 5.4] {
            front.rib(
                s.m.part(PORTLAND),
                [u - 0.42, u + 0.42],
                [LEVEL + 0.2, EAVES - 1.],
                0.3,
            );
        }
        front.gable(s.m.part(PORTLAND), [0., 12.8], [PARAPET + 0.4, 1.8], 0.);
    }
}

/// The rusticated basement, its windows, the cornice, and pilasters and niches on every side.
fn walls(s: &mut Site, age: Age) {
    if !s.near() {
        return;
    }
    let back = if age == Age::First { OLD_BACK } else { BACK };
    let whole = rect([MID - HALF, MID + HALF, back, FRONT]);
    moulding(s, BASEMENT, whole, [0.2, LEVEL - 0.3], 0.18);
    moulding(s, PORTLAND, whole, [LEVEL - 0.3, LEVEL + 0.02], 0.3);
    moulding(s, SHADE, whole, [EAVES - 0.9, EAVES - 0.5], 0.28);
    moulding(s, PORTLAND, whole, [EAVES - 0.5, EAVES], 0.6);
    let deep = FRONT - back;
    let mid = (FRONT + back) / 2.;
    let mut sides = vec![
        (Wall::new([MID - 22.4, FRONT], [0., 1.], s.lod), 14.6),
        (Wall::new([MID + 22.4, FRONT], [0., 1.], s.lod), 14.6),
        (Wall::new([MID - HALF, mid], [-1., 0.], s.lod), deep - 2.),
        (Wall::new([MID, back], [0., -1.], s.lod), 2. * HALF - 2.),
    ];
    if age != Age::Clore {
        sides.push((Wall::new([MID + HALF, mid], [1., 0.], s.lod), deep - 2.));
    }
    for (side, len) in sides {
        let n = (len / 7.3).round() as usize;
        for u in bays(len, n) {
            let low = Opening::new(u, 1.5, 1.4, 3.2, Head::Flat);
            side.pane(s.m.part(PANE), low, 0.24);
            // Galleries are lit from above: their walls have niches for windows.
            let niche = Opening::new(u, 2., LEVEL + 1.4, LEVEL + 6.4, Head::Round);
            side.pane(s.m.part(SHADE), niche, 0.04);
            if s.full() {
                side.frame(s.m.part(PORTLAND), niche, 0.3, 0.16);
            }
        }
        for k in 0..=n {
            let u = len * (k as f32 / n as f32 - 0.5);
            side.rib(
                s.m.part(PORTLAND),
                [u - 0.45, u + 0.45],
                [LEVEL + 0.1, EAVES - 0.9],
                0.26,
            );
        }
    }
}
