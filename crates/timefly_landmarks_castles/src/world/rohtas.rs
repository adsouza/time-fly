//! The south-west corner of Rohtas Fort: a wall ten metres thick from bastion to bastion and the
//! Sohail Gate set back between two of them. Drawn on its surveyed outline; `+x` runs east.
use super::maya::Plan;
use super::*;

const LIME: Colour = [234, 228, 212];
const SHADE: Colour = [46, 38, 34];

const SURVEY: Plan = Plan {
    mid: Vec2::new(-7., 6.),
    yaw: 90.,
};
const STONE: Colour = [158, 132, 108];
const DRESSED: Colour = [186, 160, 128];
const TOP: f32 = 12.6;
/// The gate's middle on the survey, its width, depth and height, and its bearing off east.
const GATE: [f32; 2] = [-11., 7.];
const SIZE: [f32; 3] = [20.7, 15., 21.3];
const TILT: f32 = -5.;

/// The wall west of the gate and east of it: outer faces first, then back along the inside.
const WEST: [&[[f32; 2]]; 2] = [
    &[
        [-116., 145.],
        [-89., 106.],
        [-84., 100.],
        [-88., 98.],
        [-92., 95.],
        [-94., 90.],
        [-93., 85.],
        [-89., 80.],
        [-84., 79.],
        [-79., 79.],
        [-72., 83.],
        [-57., 48.],
        [-37., 2.],
        [-42., 1.],
        [-46., -3.],
        [-49., -7.],
        [-49., -13.],
        [-47., -20.],
        [-41., -25.],
        [-35., -26.],
        [-30., -24.],
        [-26., -21.],
        [-25., -16.],
        [-25., -8.],
        [-26., -1.],
        [-21., 0.],
    ],
    &[
        [-22., 14.],
        [-33., 12.],
        [-59., 73.],
        [-69., 99.],
        [-78., 109.],
        [-104., 147.],
    ],
];
const EAST: [&[[f32; 2]]; 2] = [
    &[
        [-1., 2.],
        [2., 2.],
        [3., -4.],
        [5., -12.],
        [11., -17.],
        [16., -17.],
        [21., -15.],
        [25., -11.],
        [27., -7.],
        [26., -1.],
        [26., 6.],
        [43., 8.],
        [52., -45.],
        [60., -96.],
        [55., -94.],
        [49., -97.],
        [46., -104.],
        [48., -112.],
        [52., -115.],
        [56., -116.],
        [61., -114.],
        [66., -111.],
        [75., -121.],
        [92., -132.],
    ],
    &[
        [94., -124.],
        [65., -95.],
        [62., -81.],
        [63., -46.],
        [58., -10.],
        [57., 19.],
        [-2., 16.],
    ],
];

pub(super) fn walls(s: &mut Site) {
    let phase = s.phase.unwrap_or("now");
    let begun = phase == "begun";
    for (k, [outer, inner]) in [WEST, EAST].into_iter().enumerate() {
        let lay = |p: &[f32; 2]| SURVEY.at(p[0], p[1]);
        let line: Vec<_> = outer.iter().chain(inner).map(lay).collect();
        let top = if begun { 6.4 + 2. * k as f32 } else { TOP };
        s.polygon(STONE, &line, 0., top);
        if begun {
            continue;
        }
        let edge: Vec<_> = outer.iter().map(lay).collect();
        let mid = line.iter().copied().sum::<Vec2>() / line.len() as f32;
        parapet(s, &edge, mid, phase == "now", k);
        // The walk drops by a step along the inside of the wall.
        let back: Vec<_> = inner.iter().map(lay).collect();
        for (i, w) in back.windows(2).enumerate() {
            let out = (w[1] - w[0]).normalize().perp();
            let far = SURVEY.at(-10., 60.);
            let out = if out.dot(far - w[0]) > 0. { out } else { -out };
            let ends = [w[0], w[1]].map(|p| p + out * 1.4);
            if i > 0 && w[0].distance(w[1]) > 8. {
                s.strip(STONE, ends, [0., 0.55 * TOP], 2.8);
            }
        }
    }
    let p = SURVEY.at(GATE[0], GATE[1]);
    s.placed(p, TILT.to_radians(), |s| gate(s, begun, phase == "now"));
}

/// Great pointed teeth, each as broad as a shield, along the outer edge.
fn parapet(s: &mut Site, edge: &[Vec2], mid: Vec2, worn: bool, k: usize) {
    for (i, w) in edge.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let way = (b - a).normalize();
        let mut inward = way.perp() * 0.7;
        // Inside is toward the wall's own middle on the straights and across the arc on towers.
        let probe = 0.5 * (a + b) + inward * 2.;
        if !within_line(edge, probe, mid) {
            inward = -inward;
        }
        let ends = [a + inward, b + inward];
        let n = ((a.distance(b) / 2.5).round() as usize).max(1);
        s.strip(STONE, ends, [TOP, TOP + 0.9], 1.2);
        for j in 0..n {
            if !s.near() || (worn && spread(i * 7 + j * 3 + k) < 0.12) {
                continue;
            }
            let p = ends[0].lerp(ends[1], (j as f32 + 0.5) / n as f32);
            let half = way * (0.42 * a.distance(b) / n as f32);
            s.strip(STONE, [p - half, p + half], [TOP + 0.9, TOP + 2.1], 0.9);
            if s.full() {
                let half = half * 0.55;
                s.strip(STONE, [p - half, p + half], [TOP + 2.1, TOP + 2.7], 0.9);
            }
        }
    }
}

/// Whether `p` lies on the wall's side of its outer edge, which closes round by `mid`.
fn within_line(edge: &[Vec2], p: Vec2, mid: Vec2) -> bool {
    let mut ring = edge.to_vec();
    ring.push(mid);
    crate::parts::within(&ring, p)
}

fn gate(s: &mut Site, begun: bool, worn: bool) {
    let [w, d, h] = SIZE;
    let top = if begun { 9. } else { h };
    let face = 0.5 * d;
    // A deep outer arch with the lower passage behind it, right through.
    s.bay(
        DRESSED,
        Vec2::new(0., face - 1.8),
        0.,
        [8.6, (top - 1.).min(14.), top],
        [w - 8.6, 3.6],
        true,
    );
    let back = Vec2::new(0., -1.8);
    s.bay(
        DRESSED,
        back,
        0.,
        [4.7, (top - 1.6).min(8.2), top - 0.4],
        [w - 4.7, d - 3.6],
        true,
    );
    if begun {
        // Scaffolds of poles against the unfinished front.
        for i in 0..6 {
            let x = 3.6 * (i as f32 - 2.5);
            let foot = Vec3::new(x, 0., face + 1.6);
            s.beam(TIMBER, foot, foot + Vec3::Y * 12., 0.14);
        }
        for y in [4., 8., 11.4] {
            s.block(TIMBER, [0., face + 1.2, 20., 1.6], y, y + 0.15);
        }
        return;
    }
    for z in [-face + 0.5, face - 0.5] {
        for i in 0..7 {
            if worn && z < 0. && i == 2 {
                continue;
            }
            let x = 2.9 * (i as f32 - 3.);
            s.block(DRESSED, [x, z, 2., 1.], top, top + 1.3);
            s.block(DRESSED, [x, z, 1.1, 1.], top + 1.3, top + 1.9);
        }
    }
    if !s.near() {
        return;
    }
    for side in [-1., 1.] {
        // Balconies on brackets, and flowers carved beside the arch.
        let x = side * 7.2;
        s.block(DRESSED, [x, face + 0.6, 3., 1.3], 11.6, 12.);
        for u in [-1.2, 0., 1.2] {
            s.block(DRESSED, [x + u, face + 1., 0.25, 0.25], 12., 14.6);
            s.block(DRESSED, [x + u, face + 0.3, 0.3, 0.6], 10.8, 11.6);
        }
        s.taper(DRESSED, [x, face + 0.6, 3.6, 1.8], 14.6, 15.5, [2.2, 0.6]);
        let at = Vec3::new(x, 12., face + 0.03);
        s.lights(SHADE, at, Vec2::Y, [1., 1.], [1.2, 2.2]);
        for (y, r) in [(16.4, 0.8), (8.6, 0.6)] {
            let ring: Vec<_> = (0..12)
                .map(|i| radial(i, 12) * if i % 2 == 0 { r } else { 0.7 * r } + Vec2::Y * r)
                .collect();
            let at = Vec3::new(side * 5.4, y - r, face + 0.02);
            s.relief(LIME, at, Vec2::Y, &ring, 0.1);
        }
        for y in [2., 5.6] {
            let at = Vec3::new(x, y, face + 0.02);
            s.lights(SHADE, at, Vec2::Y, [1., 1.], [1.6, 2.4]);
        }
    }
}
