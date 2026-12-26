//! Montreal's Biodôme, built as the Olympic velodrome (Roger Taillibert, 1976): a shell of
//! concrete 172 m long and 32 m high, part of a sphere, on four abutments: one at the north-east
//! tip and three across the back. Ribs fan from the tip to the back like the bands of a
//! cyclist's helmet, with acrylic skylights in the lattice between them and walls of glass under
//! its edges (*Informes de la Construcción*, December 1976). The outline is OpenStreetMap's.
//!
//! Local `+x` runs from the middle to the lone abutment.
use super::*;

const CONCRETE: Colour = [222, 220, 212];
const SHADED: Colour = [176, 175, 168];
const SKYLIGHT: Colour = [168, 186, 192];
const GLASS_WALL: Colour = [74, 94, 104];

/// The tip, the abutments' distance back, and the roof's peak.
const TIP_X: f32 = 90.5;
const BACK_X: f32 = -89.5;
const CORNER_X: f32 = -55.0;
const PEAK_Y: f32 = 32.0;
/// The sphere the shell is cut from.
const SPHERE_M: f32 = 142.6;

/// Half the roof's breadth `x` along it.
fn half_width(x: f32) -> f32 {
    const ROWS: [(f32, f32); 11] = [
        (-55.0, 70.5),
        (-46.0, 68.5),
        (-31.0, 67.0),
        (-9.0, 63.5),
        (12.0, 57.5),
        (34.0, 48.5),
        (53.0, 37.0),
        (69.0, 24.0),
        (80.0, 12.5),
        (87.0, 5.5),
        (90.5, 3.5),
    ];
    let k = ROWS.partition_point(|r| r.0 <= x).clamp(1, ROWS.len() - 1);
    let ((a, p), (b, q)) = (ROWS[k - 1], ROWS[k]);
    p + (q - p) * ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// The shell, `t` of the way from the tip to the back on the line `s` across (−1 to 1),
/// `up` off its surface.
fn shell(s: f32, t: f32, up: f32) -> Vec3 {
    let a = s.abs();
    // The back edges draw in a little between their abutments.
    let back = BACK_X + (CORNER_X - BACK_X) * a + 18.0 * a * (1.0 - a);
    let x = TIP_X + (back - TIP_X) * t;
    let z = s * half_width(x);
    let y = (SPHERE_M * SPHERE_M - x * x - z * z).sqrt() - SPHERE_M + PEAK_Y;
    Vec3::new(x, y.max(1.6) + up, z)
}

pub(super) fn biodome(s: &mut Site) {
    let rows = s.steps(26, 14, 8);
    lattice(s, rows);
    ribs(s, rows);
    walls(s);
    for (x, z, l, w) in [
        (TIP_X - 5.0, 0.0, 12.0, 13.0),
        (CORNER_X + 1.0, 66.0, 12.0, 11.0),
        (CORNER_X + 1.0, -66.0, 12.0, 11.0),
        (BACK_X + 6.0, 0.0, 12.0, 14.0),
    ] {
        s.taper(CONCRETE, [x, z, l, w], 0.0, 3.4, [0.72 * l, 0.7 * w]);
    }
}

/// The lines the ribs follow, across one half of the roof: the median's pair, two between, and
/// the edge.
const LINES: [f32; 4] = [0.045, 0.36, 0.68, 1.0];

/// The lattice between the ribs: concrete at both ends, where the load gathers, and a skylight
/// in each bay between.
fn lattice(s: &mut Site, rows: usize) {
    let lit = s.near();
    let mut bands = vec![(-LINES[0], LINES[0], false)];
    for pair in LINES.windows(2) {
        bands.extend([(pair[0], pair[1], true), (-pair[1], -pair[0], true)]);
    }
    for (a, b, glazed) in bands {
        for i in 0..rows {
            let (t0, t1) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
            let q = |up: f32| {
                [
                    shell(a, t0, up),
                    shell(b, t0, up),
                    shell(b, t1, up),
                    shell(a, t1, up),
                ]
            };
            face(s.m.part(CONCRETE), &q(0.0), Vec3::Y);
            face(s.m.part(SHADED), &q(-1.4), Vec3::NEG_Y);
            let mid = shell((a + b) / 2.0, (t0 + t1) / 2.0, 0.0);
            let [lo, hi] = [q(0.0)[0].min(q(0.0)[2]), q(0.0)[0].max(q(0.0)[2])];
            s.m.collide(
                Vec3::new(mid.x, (mid.y - 0.6) / 2.0, mid.z),
                Vec3::new(hi.x - lo.x, mid.y - 0.6, (hi.z - lo.z).max(0.5)),
            );
            if glazed && lit && (0.12..0.9).contains(&((t0 + t1) / 2.0)) {
                skylights(s, [a, b], [t0, t1]);
            }
        }
    }
}

/// The two acrylic bubbles of a bay, either side of the stem of its Y-shaped beam.
fn skylights(s: &mut Site, [a, b]: [f32; 2], [t0, t1]: [f32; 2]) {
    let at = |u: f32, w: f32, up: f32| shell(a + (b - a) * u, t0 + (t1 - t0) * w, up);
    for (u0, u1, lean) in [(0.13, 0.47, 0.12), (0.53, 0.87, -0.12)] {
        let foot = [
            at(u0, 0.16 - lean, 0.12),
            at(u1, 0.16 + lean, 0.12),
            at(u1, 0.84 + lean, 0.12),
            at(u0, 0.84 - lean, 0.12),
        ];
        let (top, sill) = (foot.map(|p| p + Vec3::Y * 0.75), foot);
        let mid = top.iter().sum::<Vec3>() / 4.0;
        let crown = top.map(|p| p.lerp(mid, 0.3));
        let b = s.m.glass_part(SKYLIGHT);
        face(b, &crown, Vec3::Y);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let q = [sill[i], sill[j], crown[j], crown[i]];
            face(b, &q, (q[0] + q[1]) / 2.0 - mid + Vec3::Y * 0.5);
        }
    }
}

/// The ribs, standing proud of the lattice, and the deep fascia along the edges.
fn ribs(s: &mut Site, rows: usize) {
    for side in [-1.0_f32, 1.0] {
        for (k, line) in LINES.into_iter().enumerate() {
            let (half, up) = if k == 3 { (1.5, 0.9) } else { (1.0, 0.7) };
            for i in 0..rows {
                let (t0, t1) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
                let (p, q) = (shell(side * line, t0, 0.0), shell(side * line, t1, 0.0));
                rib(s, [p, q], half, [-1.4, up]);
            }
        }
        // The back edges, from the middle abutment out to the corners.
        let n = rows / 2;
        for i in 0..n {
            let at = |i: usize| shell(side * i as f32 / n as f32, 1.0, 0.0);
            rib(s, [at(i), at(i + 1)], 1.3, [-1.4, 0.9]);
        }
    }
}

/// A beam from `p` to `q`, `half` its breadth each side and from `lo` to `hi` about the line.
fn rib(s: &mut Site, [p, q]: [Vec3; 2], half: f32, [lo, hi]: [f32; 2]) {
    let along = (q - p).with_y(0.0).normalize_or_zero();
    let out = Vec3::new(-along.z, 0.0, along.x) * half;
    let b = s.m.part(CONCRETE);
    let quad = |a: Vec3, c: Vec3, y0: f32, y1: f32| {
        let (u, v) = (Vec3::Y * y0, Vec3::Y * y1);
        [p + a + u, q + a + u, q + c + v, p + c + v]
    };
    face(b, &quad(-out, out, hi, hi), Vec3::Y);
    face(b, &quad(-out, out, lo, lo), Vec3::NEG_Y);
    face(b, &quad(out, out, lo, hi), out);
    face(b, &quad(-out, -out, lo, hi), -out);
}

/// The glass walls set back under the edges, on a concrete sill, with their mullions.
fn walls(s: &mut Site) {
    let n = s.steps(30, 16, 8);
    let side = |s: f32, i: usize| shell(0.93 * s, 0.1 + 0.84 * i as f32 / n as f32, -1.2);
    let back = |s: f32, i: usize| shell(s * 0.93 * i as f32 / n as f32, 0.94, -1.2);
    let mut runs: Vec<(Vec3, Vec3)> = Vec::new();
    for k in [-1.0_f32, 1.0] {
        for i in 0..n {
            runs.push((side(k, i), side(k, i + 1)));
            runs.push((back(k, i), back(k, i + 1)));
        }
    }
    for (p, q) in runs {
        let out = (p + q).with_y(0.0) / 2.0;
        let strip = |y: [f32; 2]| {
            [
                p.with_y(y[0]),
                q.with_y(y[0]),
                q.with_y(y[1]),
                p.with_y(y[1]),
            ]
        };
        face(s.m.part(SHADED), &strip([0.0, 1.0]), out);
        face(
            s.m.glass_part(GLASS_WALL),
            &[p.with_y(1.0), q.with_y(1.0), q, p],
            out,
        );
        if s.full() && p.y > 2.0 {
            s.rod(CONCRETE, p.with_y(0.9), p, 0.14);
        }
    }
}
